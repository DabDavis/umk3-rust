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

At this stage the rewrites mirror the original closely. They keep its register usage
and leave every register and flag as it would, so each one can stand in for its ROM
function anywhere. Higher-level rewrites (whole processes, then the main loop) come
next. They will be checked the same way.

## Checking against the original

Clone both repos side by side:

    emu-idea/
      umk3/        UMK3-Arcade-Decomp
      umk3-rust/   this repo

and build the emulator with the `port` feature:

    cargo build --release --features port --manifest-path umk3/rust/umk3/Cargo.toml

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

`UMK3_NATIVE=name,..` limits both commands to some rewrites, `UMK3_NATIVE_SKIP=..`
leaves some out, and `UMK3_NATIVE_SHOW=N` sets how many mismatches to print per
function.

## Status

See `STATUS.md`.

## License

MIT (see LICENSE). Mortal Kombat is a trademark of its owners; this project contains
none of the game's data.
