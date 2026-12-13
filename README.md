# umk3-rust

The game code of Ultimate Mortal Kombat 3 (arcade, rev 1.2), being rewritten in Rust
one ROM function at a time.

This repo is the port. The reverse engineering lives in
[UMK3-Arcade-Decomp](https://github.com/DabDavis/UMK3-Arcade-Decomp): its annotated
listing, its symbols and its cycle-exact Wolf-unit emulator. The emulator is also the
test bench here: every rewritten function is checked against the original code while
the game runs.

No ROM data is in this repo, and none may be added. Rewritten code reads its tables
from the program ROM at run time, through the same memory interface the original uses.

## How it works

`port/` (crate `umk3-port`) has no dependencies. Each rewrite is a `Func`:

- the entry address of the ROM function and its decomp name;
- a Rust body that does what the TMS34010 code does from that entry up to its final
  `RETS`;
- the average cycle count of the original (charged when the rewrite replaces it).

A body works on a `Ctx`: registers A0-A14, B0-B14, SP and ST, plus memory through the
`Mem` trait (bit addresses, 16-bit words, the CPU's I/O registers included). The
helpers in `ctx.rs` reproduce the CPU's field moves and status flags, because callers
test flags: C from `opp_is_right`, Z from `obj_alloc`, and so on.

No time passes inside a rewrite, so code that waits for the blitter (polling its
status register) gets the original's reads back under `natcheck`, and when it
replaces the ROM code the running blit is finished at once.

At this stage the rewrites mirror the original closely. They keep its register usage
and leave every register and flag as it would, so each one can stand in for its ROM
function anywhere.

### Porting piecewise

A rewrite does not have to cover a whole ROM routine. A `Func` can start at any
address the CPU reaches (a label, the address after a call), and a body can end in a
jump (`c.jump = Some(pc)`) instead of a return. That makes three patterns:

- **Calling another rewrite**: `c.call(f, ret)` pushes the ROM return address and runs
  `f`. If `f` ended in a jump into ROM, the caller returns at once, and the ROM code
  later returns to `ret`. `ret` is then registered as its own `Func` (a continuation)
  that does the rest of the caller.
- **Calling ROM code**: push the return address and jump; the return address is a
  continuation, as above.
- **Jumps that come back**: when a callee leaves by a jump (a tail jump to another
  entry, or an inline-table picker that pops its return address and jumps to it),
  `c.call` follows the jumps and returns through the registered entries itself, while
  the return address is still on the stack and the same process runs, and the caller
  goes on when control comes back to `ret`. A process switch, a display interrupt or
  the main loop's idle wait hands control back to the trampoline.
- **Processes**: `process_sleep` saves A7-A12 and jumps to the next process, so each
  point where a process resumes after sleeping is an entry. Process-stack calls (the
  `GETPC A7 / ADDI 60h,A7 / MOVE A7,-*A12` pattern, back with `EXGPC`) are pushed and
  popped by hand.

So far this covers: the main loop and process dispatcher, object lists, animation,
palettes and palette fades, sound calls, CMOS and audits, background streaming
(blocks spawned and culled as the window scrolls) and the stages' layer scrolls,
the floor's display-list rows, the camera, fighter pushing, button and stick
events (each press's process, its gates and history), a human fighter's stand,
walk, crouch, jumps and basic attacks, close attacks, hit detection with blocking
and damage, projectiles' hit checks, combo ends, hit and block reactions, object
creation, the animation script's commands, blood and other effect processes, the
special-move input scan (and every character's button handlers that start it),
the fighters' shadows (drawn straight to the blitter), the round clock, HUD pieces
(health bar blink, combo counter, timer digits), the tower screen's projection,
the compressed MIDWAY PRESENTS picture, the CPU opponent's decisions
(cpu_think by distance, its reactions to the opponent's moves, walking, running,
jumping, attacking, blocking) and its normal attacks, throws, Scorpion's spear,
the coin switches' debounce, text widths and number formatting, the HUD's fixed
blits, the text formatter, round announcements and the FIGHT/FINISH HIM banners,
screen fades, the select screen's fighters and the tower climb, coins and credits,
each character's throws, the CPU's answer picking, and pieces of the mode select
and tower screens. Since then the rest of the game code that any recorded run
reaches has been drafted with `tools/asm2rs.py` (a translator from the decomp's
listing into this style) and checked the same way: every fatality, animality,
friendship, babality and stage fatality, the kombat kodes, Shao Kahn and Motaro,
the stages' set-up and animations, the attract mode, the 2-on-2 and tournament
flow, the hidden shooter game, and the operator test menus and diagnostics. What is
left in ROM is the renderer (its blit queue is fed to the blitter by the DMA
interrupt), the interrupt handlers, the power-up reset, the diagnostics that draw
pixels themselves, and code no run reaches. With the `port` feature, `umk3 run ...
--bot --native --recomp` plays a whole tower, Motaro included, on the rewrites.

## Display

The window (`umk3`, or `umk3 play`) runs the game on its own thread at the
board's 54.7 Hz and draws at the display's refresh rate, at the window's
resolution:

- **Display list on the GPU.** Each frame's blits (the shown page's, with
  what each one draws: an object and its part, a floor row, a shadow) are
  kept by `port/src/native/list.rs`. `app/src/listgpu.rs` decodes each
  distinct blit once into an atlas texture (palette indexes, with the
  blitter's own code, so flips, scaling and transparency are as drawn;
  packed with `etagere`, and when it is full the sprites drawn longest ago
  make room) and draws the frame as quads, looking the palette up per pixel. At 1:1 it is
  pixel for pixel the CPU picture (`UMK3_LISTCHECK=1 UMK3_GPUCHECK=1 umk3 run
  N --every K` compares both, the second offscreen through wgpu).
- **Smooth motion.** Between two game frames, each tagged sprite is drawn
  between its two positions by how far the display is between them (one
  game frame of delay; jumps over 64 pixels are not smoothed). The game's
  timing is untouched.
- **Wide screen** (`--wide`, 16:9; `--wide 21:9` etc.). The board's pixels
  are not square (400 columns fill a 4:3 tube), so 16:9 is 534 columns: 67
  more each side. Each frame, before the real drawing, a throwaway pass on a
  copy-on-write view of RAM streams the background layers' blocks with a
  window that much wider and runs the object walk with a wider clip; its
  blits make the wide picture, and its writes are dropped. The game itself
  is not changed: every decomp input script makes the same sound log wide
  and not. Where a background layer's art ends in the margins (far layers
  are often exactly 400 pixels wide and never scroll), its blocks near that
  end are drawn again mirrored, so the sides show scenery rather than black,
  without stretching. The mirror's axis may sit up to 40 columns inside the
  art, where the art is plainest, with the art past it cut off, so features
  near the crease don't show twinned (`UMK3_EDGECUT=N` columns, 0 = at the
  art's end). The margins also get the erase (backdrop) colour, and
  screen-wide colour fills (the AAMA advisory's gradient) are drawn wide.
  Still pictures made for the 4:3 screen's top corners (the VS screen's
  dragon spotlights) are moved out to the wide screen's corners. A layer is
  only mirrored where its art really ends (no more of its blocks within 256
  columns past the end), so spaced scenery such as the lava stage's pillars
  does not get mirror copies that the real next pillar then replaces.
  `UMK3_NOMIRROR=1` turns the mirroring off. Screens drawn for 400
  columns without layers still leave black at the sides.
  The title screen (the skeleton pile, a compressed picture the CPU writes
  straight into VRAM) gets more skeletons in its margins: blocks cut from
  the parts of the picture the logo does not cover, in a staggered grid,
  joined to each other and to the picture's edge along the path where
  they differ least (image quilting), so the pile runs on without boxes
  or mirror twins. They are the picture's own colour indexes, so its
  fades apply. The finished page is also given to the display list as a
  picture of its own (`port/src/native/still.rs`), so the title is drawn
  by the GPU path and vector mode smooths it and its margins, in 4:3 too.
- **Picture filter** (`--filter 0|1|2`, F7 in the window and the browser):
  a CRT (2, the default: scanlines, an aperture grille, a glow around what
  is bright), off, or bilinear. The list is drawn offscreen at a whole number
  of times the picture and averaged over one game pixel's width, a row a line,
  which is bilinear sampling wherever smooth motion has put each sprite. Scanlines fade out
  below 3.5 screen pixels a line. Vector mode takes only the CRT.
- **Vector mode** (`--vector`, F8 in the window and the browser). Each
  sprite, the first time it is drawn, is made smooth on a worker thread
  from the player's own ROM (crate `vector/`; nothing is shipped): its
  outline traced as curves, softened where it is dither, over an
  edge-directed 4x upscale of its inside. The result is stored as palette
  index pairs with a mix and a distance to the outline, so fades and
  palette swaps still apply, and the shader cuts the outline at the
  window's own resolution (crisp at any size). Outline along a sprite's
  border stays on it, so background tiles meet without seams. An object
  drawn in parts (a fighter's frame is two or three blits) is made as one
  picture of its parts together, so its smoothing runs across where they
  meet instead of stopping at each part's edge. Results are kept per sprite in memory and, with
  `--vector-cache DIR`, on disk; the plain sprite shows until its result is in.

Screens drawn once and then held (the AAMA advisory, the winning streaks,
the biographies, a fight's last frames) are lists too: each VRAM page keeps
its list from frame to frame, the blits drawn into it added (blits go to the
page their clip window is on). Where the CPU wrote into a page, the page as
it is becomes a picture under the blits that follow; once it has stayed the
same for a few frames, vector mode smooths it a palette at a time. Only for
a frame in which the CPU writes into the page on screen after the display
interrupt does the window show the CPU picture.
F9 switches to the CPU picture (`--exact` starts with it), F8 vector mode, F7 the picture filter, Tab fast-forwards.

Controls. Keyboard P1: arrows, Q HP, W block, E HK, A LP, S run, D LK, 1 start,
5 coin; P2: IJKL, U O P, 7 8 9, 2 start, 6 coin; F2 test, F3 a bug report or feature request (opens the page), F4 service, Esc quits.
Game controllers (gilrs; the first connected plays P1, the second P2): d-pad or
left stick, X HP, A LP, Y HK, B LK (Xbox layout), LB/LT run, RB/RT block, Start, Back/Select coin. All but the stick can be changed in the game: mode select, down,
Options, Controls (kept in `~/.config/umk3-rust/controls.txt`, or `UMK3_CONTROLS`). `cargo run --release -p umk3 --example pads` lists
the controllers gilrs sees.

`umk3 run FRAMES --bot [--tower N]` plays headless with P1 driven from RAM (a port of
the decomp's bot: it blocks, uppercuts, throws and always wins); on each of the four
towers it beats Shao Kahn natively within 100000 frames.

The native machine's beam position (what the game's random numbers read)
counts the game code's memory accesses only, not the interrupt's drawing,
so how the picture is made never changes the game.

## Playing it: the dev builds

https://github.com/DabDavis/umk3-rust/releases has the window version for
Linux, Windows and macOS. Nothing of the game is in it: it asks for your own MAME ROM
set (`umk3.zip`; of a split set also `mk3.zip`) the first time, or takes one put
beside the program or dropped on it. Settings are kept in
`~/.config/umk3-rust` (Windows: `%APPDATA%\umk3-rust`).

Online is in the mode select: the same lobby and rooms as in the browser, and
browser and window players fight each other (`app/src/online.rs`,
`app/src/line.rs`: the server's WebSocket, and WebRTC straight to the other
player). A room's Kombat can be one on one, two on two, or two on two in teams: four players,
each with the fighter they picked (`driver` in `app/src/net.rs`).
Both need the same game: `umk3 --version` ends in a digest of its source
(`port/build.rs`). `--join CODE` goes to a room, F11 is full screen,
Escape (twice) leaves a match.

They are built by `.github/workflows/release.yml` from a tag (`dev-*` or `v*`).

What is new goes into `app/news.json` (the newest first, a number up; `native` once
a release has it): players are told after an update, and, while they run an
older build, that there is one.

## In the browser

`web/` builds the same game for the browser (https://texturepacks.art/umk3/): the
player picks their own MAME `umk3.zip` in the page, the wasm reads it there
(`app/src/roms.rs`, chips found by CRC, so a split set with `mk3.zip` works too)
and nothing of the game is on the server. The CMOS is kept in localStorage,
sound goes through an AudioWorklet, drawing is wgpu on WebGL2. `umk3 --zip
umk3.zip` starts the native window from the zip the same way.

    web/build.sh    # web/dist: index.html + v/<build>/ (nightly + wasm-bindgen-cli)
    web/deploy.sh   # rsync to the host (UMK3_WEB_DEST)

The game catches panics (a rewrite that gives up, the wide-screen pass), and
the stable wasm std is built panic=abort, so the wasm is built with nightly
`-Zbuild-std` and WebAssembly exception handling (browsers from 2025 on).
wasm-bindgen then wants unwind-safe closures, which winit's web backend and
wgpu's WebGPU backend do not have: the page has its own canvas, keyboard and
requestAnimationFrame loop (`web/src/lib.rs`), and wgpu runs on WebGL2.
A blank CMOS (a new browser) stops at the boot check's "any button" inside one
frame, where no key can arrive; the page presses one for it.

## On Android

(Not yet run on a device: the APK builds, installs and loads the ROM set in the
emulator, whose unaccelerated run was too slow to show a frame.)

`android/build.sh` makes an APK (Android 8.0 and later; arm64-v8a for phones and
tablets, x86_64 for the emulator and Chromebooks), with the SDK's own tools and no
Gradle, as the EQOA client's does. The game is the window version built as the
library Android's NativeActivity loads (`cargo build -p umk3 --example umk3-android
--features android`, `app/src/android_main.rs`); `android/java/.../UmkActivity.java`
is the activity, and `app/src/android.rs` its other half over JNI:

- The ROM set: picked the first time in Android's own file picker (both files of a
  split set at once), copied into the app's files and kept there. Nothing of the
  game is in the APK.
- Input: the activity takes every event (winit's Android backend would take a
  controller's sticks for touches). Touches drive the on-screen controls
  (`app/src/touch.rs`: a stick, the cabinet's two rows of buttons, COIN and START,
  drawn translucent over the picture by `Gpu::screen_overlay`), and are the lobby's
  pointer. Controllers play as on the other platforms (the first P1, the second P2),
  and a keyboard's keys are the window version's. The controls hide while a pad or
  a keyboard is used, and come back at a touch. Back twice quits.
- In the back the game waits (the drawing thread ends with the surface and starts
  again when the app comes back; the sprites are sent again), except in an online
  match, which goes on.
- Settings, scores and the ROM set's copy are in the app's own files; logcat's tag
  is `umk3`.

arm64 builds always have NEON, and the compiler's vectorised loops use it. The APK is
signed with the key at `~/.config/umk3-android/umk3.jks` (made the first time,
its password beside it): an update installs over an older APK only with the same key,
so keep it. `android/deploy.sh` puts the APK beside the browser page
(https://texturepacks.art/umk3/umk3-android.apk), which links it. A debug build (`--debug`) takes `UMK3_*` settings from the start's
extras: `adb shell am start -n io.github.dabdavis.umk3/.UmkActivity -e UMK3_ZIP
/data/local/tmp/umk3.zip`.

## Sound

The DCS sound board's program (ADSP-2105 code: the sound ROM's boot page 1 and the
two overlays it loads into program RAM) is translated to Rust by `tools/adsp2rs.py`
into `port/src/native/dcs_prog.rs`: one function over its basic blocks, each
instruction written out on the board state in `port/src/native/dcs.rs` (whose
arithmetic follows MAME's ADSP-21xx core, BSD-3-Clause, Aaron Giles). Nothing is
interpreted. The program decodes half of its 480-sample DAC buffer, then spins until
the DAC has left the other half; those spins are where the translated code returns.
The host plays the half the DAC is in and resumes it, one frame's worth (571 samples
at 31250 Hz) per display interrupt. A byte from the main CPU runs the IRQ2 handler at
once. `tools/adsp2dis.py` disassembles the program.

`umk3 run N --wav OUT` writes the sound of a headless run, and the window plays it
through cpal. The sound ROM is the decomp's `build/umk3_snd.bin` (`--snd F`,
`--snd none` for silence).

## Checking against the original

Clone both repos side by side:

    emu-idea/
      umk3/        UMK3-Arcade-Decomp
      umk3-rust/   this repo

and build the emulator with the rewrites linked in (the decomp's `rust/umk3-native`
package; the decomp's own build does not need this repo):

    cd umk3
    cargo build --release --manifest-path rust/umk3-native/Cargo.toml --target-dir target

    # every rewrite next to the original (interpreter), here through a bot-played tower
    umk3 natcheck build/umk3_l12_prog.bin 600000000 --cmos build/mame/cmos.bin \
        --gfx build/umk3_l12_gfx.bin --snd build/umk3_snd.bin --pic build/umk3_pic.bin --bot

    # play with the rewrites instead of the ROM code
    umk3 run ... --recomp --native

`natcheck` runs the original from each rewritten function's entry to its return. It
logs RAM writes (with the old word) and I/O register reads. Then it runs the rewrite
on the entry state and compares A/B registers, SP, ST and every RAM word either one
wrote. Writes below the entry SP (stack scratch) are not compared, nor are words an
interrupt wrote. When an interrupt came in during the call, the B registers are not
compared (the display interrupt keeps state there) and mismatches are counted apart,
in the `irq` column.

Before the original runs, a dry run of the rewrite (the probe) finds where it will
leave (its return or jump, and SP), so the check knows when the original is done. The
probe reads RAM, ROM and the input ports as they are; other hardware reads as FFFF.
A check whose original never reaches that exit is counted as `lost` (usually an
interrupt changed the path), and so is one where the rewrite, run again on the
original's reads, leaves somewhere else than the probe did: the probe read the beam
position (random numbers) at another time and took the other branch, and the
original only reached the probe's exit later, by another path. A call still running
after 2M instructions is dropped as lost (`UMK3_NATIVE_MAXSTEPS=N` raises that, e.g.
for the picture decoder's one 8M-instruction call).

`UMK3_NATIVE=name,..` limits both commands to some rewrites, `UMK3_NATIVE_SKIP=..`
leaves some out, `UMK3_NATIVE_SHOW=N` sets how many mismatches to print per
function, and `UMK3_NATIVE_LOST=1` prints the lost checks. `UMK3_NATIVE_CYCLES_OUT=F`
writes each rewrite's average cycle count, and `UMK3_NATIVE_CYCLES=F` makes replace
mode charge those.

`tools/status.py NATCHECK_OUTPUT > STATUS.md` writes the status table.

`umk3 dcscheck build/umk3_snd.bin LATCHLOG` checks the sound board: the translated
program and the decomp's ADSP-2105 interpreter, driven the same way by the command
bytes of a latch log (`UMK3_LATCHLOG=F umk3 run ... --snd ...` writes one), are
compared in full (registers, stacks, all RAM, samples) after every command and every
half buffer.

## Status

See `STATUS.md`.

## License

MIT (see LICENSE). Mortal Kombat is a trademark of its owners; this project contains
none of the game's data.
