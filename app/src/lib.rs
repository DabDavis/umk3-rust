//! umk3: the game run natively (umk3-port's rewrites, no emulated CPU),
//! in a wgpu window, or headless.
//!
//!   umk3 [play] [--zip umk3.zip[,mk3.zip]] [--prog F] [--gfx F] [--snd F] [--cmos F] [--wide [W:H]] [--exact] [--filter 0|1|2]
//!   umk3 run FRAMES [--wide [W:H]] [--ppm OUT] [--every N] [--wav OUT] [--cmos-init F] [--inputs F] [--poke A=V@F,..]
//!            [--bot [--tower N]]  (P1 played from RAM: always wins; --tower picks the tower)
//!            [--hd K]  (with --ppm/--every: the display list drawn K times larger, OUT.FRAME.hd.ppm)
//!   both: [--patch FILE|blue-subway] (a level editor patch, or a ready-made level)
//!   both: [--vector] (vector mode: traced outlines, smooth insides; window: F8) [--vector-cache DIR] (keep them)
//!
//! The ROM images are the decomp's build/umk3_l12_prog.bin,
//! build/umk3_l12_gfx.bin and build/umk3_snd.bin (tools/prep_rom.py,
//! prep_gfx.py, prep_snd.py); defaults are ../umk3/build/ or $UMK3_PROG /
//! $UMK3_GFX / $UMK3_SND. Without the sound ROM the game runs silent
//! (`--snd none` to choose that). With --cmos F the CMOS
//! (settings, audits, high scores) is loaded from F and saved back to it.
//!
//! Keys (cabinet layout: top row HP BL HK, bottom row LP RN LK):
//!   P1  arrows move    Q HP  W BL  E HK   A LP  S RN  D LK   5 coin  1 start
//!   P2  I J K L move   U HP  O BL  P HK   7 LP  8 RN  9 LK   6 coin  2 start
//!   F2 test   F3 service coin   Tab fast-forward   F7 filter (CRT, off, soft)   F8 vector mode   F9 GPU/CPU drawing   Esc quit

#[cfg(target_os = "android")]
pub mod android;
#[cfg(not(target_arch = "wasm32"))]
mod audio;
pub mod bot;
pub mod gpu;
pub mod hud;
pub mod input;
pub mod listgpu;
#[cfg(not(target_arch = "wasm32"))]
pub mod line;
pub mod lobby;
pub mod net;
#[cfg(not(target_arch = "wasm32"))]
pub mod online;
pub mod sprite;
#[cfg(not(target_arch = "wasm32"))]
pub mod touch;
pub mod vecmode;
pub mod roms;
pub mod script;
#[cfg(not(target_arch = "wasm32"))]
pub mod update;
#[cfg(not(target_arch = "wasm32"))]
mod window;

use std::process::ExitCode;
use umk3_port::native::machine::{Board, Machine, Stop, HEIGHT, WIDTH};

#[derive(Clone)]
pub struct Opts {
    /// The MAME ROM set (comma-separated zips), instead of prog/gfx/snd.
    pub zip: Option<String>,
    pub prog: String,
    pub gfx: String,
    /// The sound ROM ("none": silent).
    pub snd: String,
    /// CMOS loaded at start and saved back.
    pub cmos: Option<String>,
    /// CMOS loaded at start only (headless default: the decomp's play_cmos.bin).
    pub cmos_init: Option<String>,
    /// Wide screen: columns added on each side of the 400 (0: the board's picture).
    pub wide: usize,
    /// Window: start with the CPU's picture (F9 switches).
    pub exact: bool,
    /// Window: the picture filter at start (F7): 0 off, 1 soft, 2 CRT (the default).
    pub filter: u8,
    /// Vector mode at start (see [`vecmode`]).
    pub vector: bool,
    /// Where vector mode keeps its results.
    pub vector_cache: Option<String>,
    /// Online: another server than the usual (checks), and a room to go to.
    pub server: Option<String>,
    pub join: Option<String>,
    /// A level patch (the level editor's: program ROM words) applied to the ROM at start.
    pub patch: Option<String>,
}

/// The display-list preparer with `o`'s vector mode.
#[cfg(not(target_arch = "wasm32"))]
pub fn prep_for(o: &Opts) -> Result<listgpu::Prep, String> {
    let mut prep = listgpu::Prep::default();
    prep.vector = Some(vecmode::VecMode::new(o.vector_cache.as_ref().map(std::path::PathBuf::from)));
    prep.vector_on = o.vector;
    Ok(prep)
}

impl Opts {
    pub fn picture_width(&self) -> usize {
        WIDTH + 2 * self.wide
    }
}

/// `--wide [W:H]` (default 16:9): the margin that makes the picture W:H
/// with the board's pixel shape (400 columns fill 4:3).
fn wide_margin(args: &[String]) -> Result<usize, String> {
    let Some(i) = args.iter().position(|a| a == "--wide") else { return Ok(0) };
    let spec = args.get(i + 1).filter(|s| s.contains(':')).map_or("16:9", |s| s.as_str());
    let (w, h) = spec.split_once(':').ok_or("--wide W:H")?;
    let (w, h): (f64, f64) = (w.parse().map_err(|_| "--wide W:H")?, h.parse().map_err(|_| "--wide W:H")?);
    let cols = WIDTH as f64 * (w / h) / (4.0 / 3.0);
    Ok(((cols - WIDTH as f64) / 2.0).round().max(0.0) as usize)
}

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

pub fn load(o: &Opts) -> Result<Machine, String> {
    let roms = load_roms(o)?;
    let cmos = o.cmos.as_ref().or(o.cmos_init.as_ref()).and_then(|p| std::fs::read(p).ok());
    Ok(machine(roms, o.wide, cmos.as_deref()))
}

/// The ROM images: from --zip's sets, else the files; --patch applied.
fn load_roms(o: &Opts) -> Result<roms::Roms, String> {
    let mut r = load_roms_unpatched(o)?;
    if let Some(p) = &o.patch {
        // (A ready-made level by name: --patch blue-subway.)
        let preset = umk3_port::native::level::PRESETS.iter().any(|(k, _, _)| k == p) && !std::path::Path::new(p).exists();
        let text = if preset { format!("preset {p}") } else { std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))? };
        let n = umk3_port::native::level::apply_patch(&mut r.prog, &text).map_err(|e| format!("{p}: {e}"))?;
        eprintln!("{p}: {n} program ROM words patched");
    }
    Ok(r)
}

fn load_roms_unpatched(o: &Opts) -> Result<roms::Roms, String> {
    Ok(if let Some(z) = &o.zip {
        let data: Vec<Vec<u8>> = z.split(',').map(|p| std::fs::read(p).map_err(|e| format!("{p}: {e}"))).collect::<Result<_, _>>()?;
        let mut r = roms::from_zips(&data.iter().map(Vec::as_slice).collect::<Vec<_>>())?;
        if o.snd == "none" {
            r.snd = None;
        }
        r
    } else {
        let prog = std::fs::read(&o.prog).map_err(|e| format!("{}: {e}", o.prog))?;
        let gfx = std::fs::read(&o.gfx).map_err(|e| format!("{}: {e}", o.gfx))?;
        let snd = (o.snd != "none").then(|| std::fs::read(&o.snd).map_err(|e| eprintln!("{}: {e} (no sound)", o.snd)).ok()).flatten();
        roms::Roms { prog, gfx, snd }
    })
}

/// The machine from the ROM images: `wide` columns each side (0: 4:3),
/// the CMOS from `cmos` (little-endian words) if given.
pub fn machine(roms: roms::Roms, wide: usize, cmos: Option<&[u8]>) -> Machine {
    let mut board = Board::new(&roms.prog, roms.gfx);
    if wide > 0 {
        board.wide = Some(umk3_port::native::machine::Wide::new(wide));
    }
    if let Some(rom) = roms.snd {
        board.sound.dcs = Some(Box::new(umk3_port::native::dcs::Dcs::new(rom)));
    }
    if let Some(d) = cmos {
        for (w, c) in board.cmos.iter_mut().zip(d.chunks_exact(2)) {
            *w = u16::from_le_bytes([c[0], c[1]]);
        }
    }
    Machine::new(board)
}

/// The panic hook that keeps quiet about the panics the machine expects.
pub fn quiet_panics() {
    // run_frame stops a run from inside a rewrite with panic!("stopped")
    // (window closed, frame limit): not worth a message.
    let hook = std::panic::take_hook();
    // The wide-screen pass gives up (wide pass: ...) when the stage's
    // tables are not usable: the frame then just has no extra scenery.
    std::panic::set_hook(Box::new(move |i| {
        let p = i.payload();
        let msg = p.downcast_ref::<&str>().copied().or(p.downcast_ref::<String>().map(String::as_str)).unwrap_or("");
        if msg != "stopped" && !msg.starts_with("wide pass") {
            hook(i)
        }
    }));
}

/// The credits (CMOS byte 1401AA0h) raised to `n`, the coin bytes'
/// checksum (seven bytes from there, summed, complemented: 1401B10h)
/// rewritten; nothing if that checksum is bad (the game is to reset them).
pub fn credits_top_up(cmos: &mut [u16], n: u16) {
    let at = |a: u32| ((a - 0x0140_0000) >> 4) as usize;
    let Some(sum_at) = Some(at(0x0140_1B10)).filter(|&i| i < cmos.len()) else { return };
    let sum = |c: &[u16]| !(0..7).fold(0u16, |s, i| s.wrapping_add(c[at(0x0140_1AA0) + i] & 0xff)) & 0xff;
    if sum(cmos) != cmos[sum_at] & 0xff || cmos[at(0x0140_1AA0)] & 0xff >= n {
        return;
    }
    let i = at(0x0140_1AA0);
    cmos[i] = (cmos[i] & 0xff00) | n;
    cmos[sum_at] = (cmos[sum_at] & 0xff00) | sum(cmos);
}

pub fn save_cmos(m: &Machine, o: &Opts) {
    save_cmos_board(&m.board, o)
}

pub fn save_cmos_board(b: &Board, o: &Opts) {
    if let Some(p) = &o.cmos {
        let d: Vec<u8> = b.cmos.iter().flat_map(|w| w.to_le_bytes()).collect();
        if let Err(e) = std::fs::write(p, d) {
            eprintln!("{p}: {e}");
        }
    }
}

pub fn report(stop: &Stop, frame: u64) {
    let name = |a: u32| format!("{a:08X}");
    match stop {
        Stop::NoRewrite { pc, from } => {
            eprintln!("frame {frame}: no rewrite at {}", name(*pc));
            eprintln!("  after: {}", from.iter().rev().take(12).map(|&a| name(a)).collect::<Vec<_>>().join(" < "));
        }
        Stop::Panic { pc, msg, from } => {
            eprintln!("frame {frame}: {} panicked: {msg}", name(*pc));
            eprintln!("  after: {}", from.iter().rev().take(12).map(|&a| name(a)).collect::<Vec<_>>().join(" < "));
        }
        Stop::Runaway { pc, from } => {
            eprintln!("frame {frame}: runaway at {}", name(*pc));
            eprintln!("  after: {}", from.iter().rev().take(12).map(|&a| name(a)).collect::<Vec<_>>().join(" < "));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn ppm(m: &mut Machine, path: &str) {
    let w = m.board.picture_width();
    let mut rgba = vec![0u8; w * HEIGHT * 4];
    m.board.scanout(&mut rgba);
    let mut out = format!("P6\n{w} {HEIGHT}\n255\n").into_bytes();
    for p in rgba.chunks(4) {
        out.extend_from_slice(&p[..3]);
    }
    std::fs::write(path, out).unwrap_or_else(|e| eprintln!("{path}: {e}"));
}

/// 16-bit mono WAV at the DCS sample rate.
#[cfg(not(target_arch = "wasm32"))]
fn wav(samples: &[i16], path: &str) {
    let rate = umk3_port::native::dcs::SAMPLE_RATE;
    let len = samples.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + len as usize);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + len).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    for v in [16u32.to_le_bytes(), [1, 0, 1, 0], rate.to_le_bytes(), (rate * 2).to_le_bytes(), [2, 0, 16, 0]] {
        w.extend_from_slice(&v);
    }
    w.extend_from_slice(b"data");
    w.extend_from_slice(&len.to_le_bytes());
    for v in samples {
        w.extend_from_slice(&v.to_le_bytes());
    }
    std::fs::write(path, w).unwrap_or_else(|e| eprintln!("{path}: {e}"));
}

#[cfg(not(target_arch = "wasm32"))]
fn headless(o: &Opts, frames: u64, ppm_out: Option<String>, every: u64, args: &[String]) -> ExitCode {
    let inputs = match arg(args, "--inputs").map(|p| script::Script::load(&p)).transpose() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut pokes = match script::parse_pokes(&arg(args, "--poke").unwrap_or_default()) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut m = match load(o) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let t = std::time::Instant::now();
    let mut code = ExitCode::SUCCESS;
    // UMK3_LISTCHECK=1: each --every frame, the display list drawn on the
    // CPU (listgpu::raster) against the picture: differing pixels.
    let listcheck = std::env::var_os("UMK3_LISTCHECK").is_some();
    let mut prep = match prep_for(o) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut atlas = Vec::new();
    // --hd K (with --ppm, --every): the display list drawn K times larger
    // (OUT.FRAME.hd.ppm), vector mode's pictures in it.
    let hd: u32 = arg(args, "--hd").and_then(|v| v.parse().ok()).unwrap_or(0);
    // UMK3_FROM=F: --every's frames only from frame F on.
    let from: u64 = std::env::var("UMK3_FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let listmode = prep.vector_on || hd > 0;
    // Headless: vector results made at once (no plain first frames).
    // (UMK3_VECASYNC=1: made on a thread as in the window.)
    if let Some(v) = prep.vector.as_mut() {
        v.sync = std::env::var_os("UMK3_VECASYNC").is_none();
    }
    m.board.lists = listcheck || listmode;
    // UMK3_LAZY=1: the picture drawn only when looked at, as in the window.
    m.board.set_lazy(std::env::var_os("UMK3_LAZY").is_some());
    // UMK3_EARLY=1: the picture as the window shows it (Board::early).
    m.board.early = std::env::var_os("UMK3_EARLY").is_some();
    // UMK3_GPUCHECK=1 (with UMK3_LISTCHECK): the same through wgpu, offscreen.
    let gpucheck = std::env::var_os("UMK3_GPUCHECK").is_some();
    let t0check = std::env::var_os("UMK3_T0CHECK").is_some();
    let mut prev_pic: Option<Vec<u8>> = None;
    let mut prev_quads: Option<Vec<listgpu::Quad>> = None;
    let mut gpu = None;
    let mut all_ups: Vec<listgpu::Upload> = Vec::new();
    // Inputs take effect once their frame has gone by, whether the frame
    // ended between rewrites or inside one (on_inner_frame).
    let inputs = std::rc::Rc::new(std::cell::RefCell::new(inputs));
    let feed = {
        let inputs = inputs.clone();
        move |done: u64, ports: &mut [u16; 4]| {
            if let Some([a, b, c]) = inputs.borrow_mut().as_mut().and_then(|s| s.at(done)) {
                (ports[0], ports[1], ports[3]) = (a, b, c);
            }
        }
    };
    // --bot: P1 played from RAM (bot.rs), each frame after the inputs.
    let bot = args.iter().any(|a| a == "--bot").then(|| {
        let tower = arg(args, "--tower").and_then(|t| t.parse().ok()).unwrap_or(0);
        std::rc::Rc::new(std::cell::RefCell::new(bot::Bot::new(tower)))
    });
    let feed2 = feed.clone();
    let bot2 = bot.clone();
    m.board.on_inner_frame = Some(Box::new(move |b| {
        feed2(b.frames - 1, &mut b.ports);
        if let Some(bt) = &bot2 {
            let done = b.frames - 1;
            bt.borrow_mut().frame(b, done);
        }
        b.frames < frames
    }));
    while m.board.frames < frames {
        let f = m.board.frames;
        script::apply_pokes(&mut m.board, &mut pokes, f);
        if let Err(s) = m.run_frame() {
            if !matches!(&s, Stop::Panic { msg, .. } if msg == "stopped") {
                report(&s, m.board.frames);
                code = ExitCode::FAILURE;
            }
            break;
        }
        // UMK3_RAMDUMP=FRAME:FILE: RAM (4 MiB words, little-endian) after that frame.
        if let Some((n, p)) = std::env::var("UMK3_RAMDUMP").ok().and_then(|v| v.split_once(':').map(|(a, b)| (a.parse::<u64>().ok(), b.to_string()))) {
            if n == Some(f) {
                let d: Vec<u8> = m.board.ram.iter().flat_map(|w| w.to_le_bytes()).collect();
                std::fs::write(&p, d).unwrap_or_else(|e| eprintln!("{p}: {e}"));
                let d: Vec<u8> = m.board.palette.iter().flat_map(|w| w.to_le_bytes()).collect();
                std::fs::write(format!("{p}.pal"), d).unwrap_or_else(|e| eprintln!("{p}.pal: {e}"));
            }
        }
        if listcheck {
            let mut ups = Vec::new();
            let fd = prep.prepare(&m.board, &mut ups);
            if gpucheck {
                if ups.iter().any(|u| matches!(u, listgpu::Upload::Reset)) {
                    all_ups.clear();
                }
                for u in &ups {
                    if let listgpu::Upload::Rect { x, y, w, h, px } = u {
                        all_ups.push(listgpu::Upload::Rect { x: *x, y: *y, w: *w, h: *h, px: px.clone() });
                    }
                }
            }
            if let (Some(fd), true) = (fd, every > 0 && f % every == 0 && f >= from) {
                let w = m.board.picture_width();
                let mut a = vec![0u8; w * HEIGHT * 4];
                let mut b = vec![0u8; w * HEIGHT * 4];
                m.board.scanout(&mut a);
                listgpu::raster(&fd, &mut atlas, &ups, &mut b);
                let n = a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x != y).count();
                println!("listcheck frame {f}: {} quads, {n} pixels differ", fd.quads.len());
                // UMK3_LISTPPM=PREFIX: both pictures of a frame that differs.
                if let (Some(p), true) = (std::env::var_os("UMK3_LISTPPM"), n > 0) {
                    for (s, px) in [("cpu", &a), ("list", &b)] {
                        let mut d = format!("P6\n{w} {HEIGHT}\n255\n").into_bytes();
                        d.extend(px.chunks(4).flat_map(|c| [c[0], c[1], c[2]]));
                        let path = format!("{}.{f}.{s}.ppm", p.to_string_lossy());
                        std::fs::write(&path, d).unwrap_or_else(|e| eprintln!("{path}: {e}"));
                    }
                }
                // UMK3_LISTDUMP=FRAME: that frame's blits (tag, position, size).
                if std::env::var("UMK3_LISTDUMP").ok().and_then(|v| v.parse::<u64>().ok()) == Some(f) {
                    let l = m.board.display_list().unwrap_or_default();
                    for (b, t) in l.blits.iter().zip(&l.tags) {
                        println!("  blit {t:016X} x {} y {} w {} h {} cmd {:04X} regs {:04X?}", b[4] & 0x3ff, b[5] & 0x1ff, b[6], b[7], b[1], b);
                    }
                }
                // UMK3_T0CHECK=1 (with --every 1): this frame's list moved
                // back by its motion against the previous frame's picture
                // (unmoved / by motion / by the tags' old positions).
                if t0check {
                    if let (Some(pp), Some(pq)) = (&prev_pic, &prev_quads) {
                        let mut pos: std::collections::HashMap<u64, listgpu::Quad> = Default::default();
                        for q in pq.iter().filter(|q| q.tag != 0) {
                            pos.entry(q.tag).or_insert(*q);
                        }
                        let mut res = Vec::new();
                        for mode in 0..3 {
                            let mut g = listgpu::FrameData { n: fd.n, quads: fd.quads.clone(), palette: fd.palette.clone(), blank: fd.blank, blank_x: fd.blank_x, width: fd.width, glow: fd.glow, still: fd.still };
                            let off = fd.offsets(pq);
                            for q in g.quads.iter_mut() {
                                if q.tag == 0 || mode == 0 {
                                    continue;
                                }
                                let d = if mode == 1 {
                                    off.get(&q.tag).copied().unwrap_or((0.0, 0.0))
                                } else {
                                    match pos.get(&q.tag) {
                                        Some(p) if (q.x - p.x).abs() <= 64.0 && (q.y - p.y).abs() <= 64.0 => (p.x - q.x, p.y - q.y),
                                        _ => (0.0, 0.0),
                                    }
                                };
                                q.x += d.0;
                                q.y += d.1;
                            }
                            let mut c = vec![0u8; w * HEIGHT * 4];
                            listgpu::raster(&g, &mut atlas, &[], &mut c);
                            res.push(pp.chunks(4).zip(c.chunks(4)).filter(|(x, y)| x != y).count());
                        }
                        println!("t0check frame {f}: {} {} {}", res[0], res[1], res[2]);
                        // UMK3_THALF=1 (with --ppm): the window's picture half-way
                        // from the previous frame (OUT.FRAME.half.ppm).
                        if let (Some(p), true) = (&ppm_out, std::env::var_os("UMK3_THALF").is_some()) {
                            let off = fd.offsets(pq);
                            let mut g = listgpu::FrameData { n: fd.n, quads: fd.quads.clone(), palette: fd.palette.clone(), blank: fd.blank, blank_x: fd.blank_x, width: fd.width, glow: fd.glow, still: fd.still };
                            for q in g.quads.iter_mut() {
                                let d = off.get(&q.tag).copied().unwrap_or((0.0, 0.0));
                                q.x = (q.x + d.0 * 0.5).floor();
                                q.y = (q.y + d.1 * 0.5).floor();
                            }
                            let mut c = vec![0u8; w * HEIGHT * 4];
                            listgpu::raster(&g, &mut atlas, &[], &mut c);
                            let mut out = format!("P6\n{w} {HEIGHT}\n255\n").into_bytes();
                            for px in c.chunks(4) {
                                out.extend_from_slice(&px[..3]);
                            }
                            std::fs::write(format!("{p}.{f:06}.half.ppm"), out).ok();
                        }
                    }
                    // UMK3_GAPCHECK=1: pixels of the half-way picture where
                    // the erase colour shows through but the frame covers
                    // them (seams between sprites that move differently).
                    if let (Some(pq), true) = (&prev_quads, std::env::var_os("UMK3_GAPCHECK").is_some()) {
                        let off = fd.offsets(pq);
                        let shown = |quads: Vec<listgpu::Quad>, atlas: &mut Vec<u32>| {
                            let mut v = Vec::new();
                            for blank in [fd.blank, fd.blank ^ 1] {
                                let g = listgpu::FrameData { n: fd.n, quads: quads.clone(), palette: fd.palette.clone(), blank, blank_x: fd.blank_x, width: fd.width, glow: fd.glow, still: fd.still };
                                let mut c = vec![0u8; w * HEIGHT * 4];
                                listgpu::raster(&g, atlas, &[], &mut c);
                                v.push(c);
                            }
                            (v[0].chunks(4).zip(v[1].chunks(4)).map(|(x, y)| x != y).collect::<Vec<bool>>(), v.swap_remove(0))
                        };
                        // UMK3_PARTCHECK=1: objects whose parts would move apart.
                        if std::env::var_os("UMK3_PARTCHECK").is_some() {
                            let mut objs: std::collections::BTreeMap<u64, Vec<&listgpu::Quad>> = Default::default();
                            for q in fd.quads.iter().filter(|q| (q.tag >> 32) & 0xFF_FFFF > 0x1_0000 && (q.tag >> 32) & 0xFF_0000 != 0xD0_0000) {
                                objs.entry((q.tag >> 32) & 0xFF_FFFF).or_default().push(q);
                            }
                            for (o, qs) in objs {
                                let d = |q: &&listgpu::Quad| off.get(&q.tag).copied().unwrap_or_default();
                                if qs.iter().any(|q| d(q) != d(&qs[0])) {
                                    println!("partcheck frame {f}: object {o:06X}");
                                    for q in &qs {
                                        println!("    {:016X} at {},{} size {}x{} motion {:?} off {:?}", q.tag, q.x, q.y, q.w, q.h, q.motion, d(q));
                                    }
                                }
                            }
                        }
                        // UMK3_SHADOWDUMP=1: each frame's shadow offsets.
                        if std::env::var_os("UMK3_SHADOWDUMP").is_some() {
                            let mut v: Vec<String> = fd.quads.iter().filter(|q| (q.tag >> 32) & 0xFF_FFFF == 0xD0_0000).map(|q| { let d = off.get(&q.tag).copied().unwrap_or_default(); format!("{:X}:{},{}", q.tag as u32, d.0, d.1) }).collect();
                            v.dedup();
                            println!("shadows {f}: {}", v.join(" "));
                        }
                        if std::env::var("UMK3_GAPDUMP").ok().and_then(|v| v.parse::<u64>().ok()) == Some(f) {
                            for q in &fd.quads {
                                let d = off.get(&q.tag).copied().unwrap_or((0.0, 0.0));
                                println!("  quad {:016X} x {} y {} w {} h {} a {},{} motion {:?} back {:?}", q.tag, q.x, q.y, q.w, q.h, q.ax, q.ay, q.motion, d);
                            }
                        }
                        // Whole pixels (the CPU raster rounds positions).
                        let off2 = off.iter().map(|(k, d)| (*k, ((d.0 * 0.5).floor(), (d.1 * 0.5).floor()))).collect();
                        let half = listgpu::between(&fd.quads, &off2, 1.0);
                        let (bh, pic) = shown(half, &mut atlas);
                        let (bc, _) = shown(fd.quads.clone(), &mut atlas);
                        let n = bh.iter().zip(&bc).filter(|(h, c)| **h && !**c).count();
                        if n > 0 {
                            println!("gapcheck frame {f}: {n}");
                            if let Some(p) = &ppm_out {
                                let mut out = format!("P6\n{w} {HEIGHT}\n255\n").into_bytes();
                                for (i, px) in pic.chunks(4).enumerate() {
                                    out.extend_from_slice(if bh[i] && !bc[i] { &[255, 0, 255] } else { &px[..3] });
                                }
                                std::fs::write(format!("{p}.{f:06}.gap.ppm"), out).ok();
                            }
                        }
                    }
                    prev_pic = Some(a.clone());
                    prev_quads = Some(fd.quads.clone());
                }
                if gpucheck {
                    let fd2 = listgpu::FrameData { n: fd.n, quads: fd.quads.clone(), palette: fd.palette.clone(), blank: fd.blank, blank_x: fd.blank_x, width: fd.width, glow: fd.glow, still: fd.still };
                    match listgpu::offscreen(fd2, std::mem::take(&mut all_ups), &mut gpu) {
                        Ok(g) => {
                            let n = a.chunks(4).zip(g.chunks(4)).filter(|(x, y)| x != y).count();
                            println!("gpucheck frame {f}: {n} pixels differ");
                            if let Some(p) = &ppm_out {
                                let mut out = format!("P6\n{w} {HEIGHT}\n255\n").into_bytes();
                                for px in g.chunks(4) {
                                    out.extend_from_slice(&px[..3]);
                                }
                                std::fs::write(format!("{p}.{f:06}.gpu.ppm"), out).ok();
                            }
                        }
                        Err(e) => println!("gpucheck: {e}"),
                    }
                }
                if let Some(p) = &ppm_out {
                    let mut out = format!("P6\n{w} {HEIGHT}\n255\n").into_bytes();
                    for px in b.chunks(4) {
                        out.extend_from_slice(&px[..3]);
                    }
                    std::fs::write(format!("{p}.{f:06}.list.ppm"), out).ok();
                }
            } else {
                listgpu::raster_atlas_only(&mut atlas, &ups);
            }
        } else if listmode {
            let mut ups = Vec::new();
            let fd = prep.prepare(&m.board, &mut ups);
            match (fd, &ppm_out) {
                (Some(fd), Some(p)) if hd > 0 && every > 0 && f % every == 0 && f >= from => {
                    let (w, h) = (fd.width as usize * hd as usize, HEIGHT * hd as usize);
                    let mut c = vec![0u8; w * h * 4];
                    listgpu::raster_k(&fd, &mut atlas, &ups, hd, &mut c);
                    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
                    for px in c.chunks(4) {
                        out.extend_from_slice(&px[..3]);
                    }
                    std::fs::write(format!("{p}.{f:06}.hd.ppm"), out).ok();
                }
                _ => listgpu::raster_atlas_only(&mut atlas, &ups),
            }
        }
        if let (Some(p), true) = (&ppm_out, every > 0 && f % every == 0 && f >= from) {
            ppm(&mut m, &format!("{p}.{f:06}.ppm"));
        }
        feed(m.board.frames - 1, &mut m.board.ports);
        if let Some(bt) = &bot {
            let done = m.board.frames - 1;
            bt.borrow_mut().frame(&mut m.board, done);
        }
    }
    let b = &m.board;
    println!(
        "{} interrupts, {} rewrites run, {:.2} s, pc {:08X}, frame_task missing {:08X?}",
        b.irqs.get(),
        m.steps,
        t.elapsed().as_secs_f64(),
        m.pc,
        b.frame_missing
    );
    println!("sound commands: {}, samples: {}", b.sound.commands.len(), b.sound.samples.len());
    if listmode {
        println!("atlas resets: {}, sprites evicted: {}, texels uploaded: {}M", prep.resets, prep.evicted, prep.uploaded >> 20);
    }
    if let Some(p) = arg(args, "--sndlog") {
        let t: String = b.sound.log.iter().map(|(f, b)| format!("{f} {b:02X}\n")).collect();
        std::fs::write(&p, t).unwrap_or_else(|e| eprintln!("{p}: {e}"));
    }
    if let Some(p) = arg(args, "--wav") {
        wav(&b.sound.samples, &p);
    }
    if let Some(p) = &ppm_out {
        ppm(&mut m, &format!("{p}.ppm"));
    }
    save_cmos(&m, o);
    code
}

/// A file among the player's settings (its directory is made).
#[cfg(not(target_arch = "wasm32"))]
pub fn config(file: &str) -> Option<std::path::PathBuf> {
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    let dir = var("UMK3_CONFIG").or_else(|| {
        let dir = var("XDG_CONFIG_HOME").or_else(|| var("APPDATA")).or_else(|| var("HOME").map(|h| h.join(".config")))?;
        Some(dir.join("umk3-rust"))
    })?;
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join(file))
}

/// Says why the game cannot go on: in the terminal, and in a box when
/// there may be none.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn complain(why: &str) {
    eprintln!("{why}");
    #[cfg(target_os = "android")]
    android::fatal(why);
    #[cfg(not(target_os = "android"))]
    complain_box(why);
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn complain_box(why: &str) {
    use std::io::IsTerminal;
    if !std::io::stderr().is_terminal() && std::env::var_os("UMK3_NODIALOG").is_none() {
        rfd::MessageDialog::new().set_title("UMK3").set_description(why).set_level(rfd::MessageLevel::Error).show();
    }
}

#[cfg(target_os = "android")]
fn find_zip() -> Result<String, String> {
    Err("no ROM set".into())
}

/// Whether `z` (comma-separated zips) holds the ROM set.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn rom_ok(z: &str) -> Result<(), String> {
    let data: Vec<Vec<u8>> = z.split(',').map(|p| std::fs::read(p).map_err(|e| format!("{p}: {e}"))).collect::<Result<_, _>>()?;
    roms::from_zips(&data.iter().map(Vec::as_slice).collect::<Vec<_>>()).map(drop)
}

/// The ROM set, when none is named: umk3.zip (and mk3.zip, of a split set)
/// beside the program, here, or where it was last time; else the player
/// is asked.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn find_zip() -> Result<String, String> {
    let good = rom_ok;
    let kept = config("rom.txt");
    let mut tries: Vec<String> = kept.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).map(|s| s.trim().to_string()).into_iter().collect();
    let mut dirs = vec![];
    if let Ok(exe) = std::env::current_exe() {
        // (A Mac's program is three directories down in its bundle.)
        dirs.extend(exe.ancestors().skip(1).take(if cfg!(target_os = "macos") { 4 } else { 1 }).map(|d| d.to_path_buf()));
    }
    dirs.extend(std::env::current_dir());
    dirs.extend(kept.as_ref().and_then(|p| p.parent()).map(|d| d.to_path_buf()));
    for d in dirs {
        let at = |f: &str| Some(d.join(f)).filter(|p| p.exists()).map(|p| p.to_string_lossy().into_owned());
        if let Some(u) = at("umk3.zip") {
            tries.push(u.clone());
            tries.extend(at("mk3.zip").map(|m| format!("{u},{m}")));
        }
    }
    if let Some(z) = tries.into_iter().find(|z| good(z).is_ok()) {
        return Ok(z);
    }
    if std::env::var_os("UMK3_NODIALOG").is_some() {
        return Err("no ROM set: umk3 --zip umk3.zip".into());
    }
    rfd::MessageDialog::new()
        .set_title("UMK3")
        .set_description("The game needs your own MAME ROM set of Ultimate Mortal Kombat 3 (umk3.zip): choose it next. Of a split set, choose umk3.zip and mk3.zip together.")
        .show();
    loop {
        let Some(files) = rfd::FileDialog::new().set_title("Your umk3.zip").add_filter("ROM set", &["zip"]).pick_files() else {
            return Err("no ROM set was chosen".into());
        };
        let z = files.iter().map(|f| f.to_string_lossy().into_owned()).collect::<Vec<_>>().join(",");
        match good(&z) {
            Ok(()) => {
                if let Some(p) = &kept {
                    let _ = std::fs::write(p, &z);
                }
                return Ok(z);
            }
            Err(e) => drop(rfd::MessageDialog::new().set_title("UMK3").set_description(format!("That is not the set: {e}")).set_level(rfd::MessageLevel::Error).show()),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
const HELP: &str = "umk3 [OPTIONS]             the game, in a window
umk3 run FRAMES [OPTIONS]  without one
umk3 level [ID]            the stages' layers

  --zip umk3.zip     your ROM set (umk3.zip,mk3.zip of a split one)
  --wide W:H         the picture's shape (a window: 16:9 unless said; 4:3 is the arcade's)
  --filter N         0 off, 1 smooth, 2 arcade CRT (F7 in the game)
  --vector           vector mode (F8)
  --join CODE        to a room of the online lobby
  --cmos FILE        where the settings and scores are kept
  --version";

/// The command line (main.rs).
#[cfg(not(target_arch = "wasm32"))]
pub fn cli() -> ExitCode {
    quiet_panics();
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--version") {
        println!("umk3 {} {}-{}", env!("CARGO_PKG_VERSION"), net::VERSION, umk3_port::GAME);
        return ExitCode::SUCCESS;
    }
    let build = |f: &str| format!("../umk3/build/{f}");
    let o = Opts {
        prog: arg(&args, "--prog").or(std::env::var("UMK3_PROG").ok()).unwrap_or(build("umk3_l12_prog.bin")),
        gfx: arg(&args, "--gfx").or(std::env::var("UMK3_GFX").ok()).unwrap_or(build("umk3_l12_gfx.bin")),
        zip: arg(&args, "--zip").or(std::env::var("UMK3_ZIP").ok()),
        snd: arg(&args, "--snd").or(std::env::var("UMK3_SND").ok()).unwrap_or(build("umk3_snd.bin")),
        cmos: arg(&args, "--cmos"),
        cmos_init: None,
        exact: args.iter().any(|a| a == "--exact"),
        filter: arg(&args, "--filter").and_then(|s| s.parse().ok()).unwrap_or(2),
        vector: args.iter().any(|a| a == "--vector"),
        vector_cache: arg(&args, "--vector-cache"),
        patch: arg(&args, "--patch"),
        server: arg(&args, "--server"),
        join: arg(&args, "--join").map(|c| c.to_uppercase()),
        wide: match wide_margin(&args) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        },
    };
    match args.get(1).map(String::as_str) {
        Some("run") => {
            // A blank CMOS stops at "factory settings restored" until a button is pressed.
            let o = Opts { cmos_init: Some(arg(&args, "--cmos-init").unwrap_or(build("play_cmos.bin"))), ..o };
            let frames = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(600);
            let every = arg(&args, "--every").and_then(|s| s.parse().ok()).unwrap_or(0);
            headless(&o, frames, arg(&args, "--ppm"), every, &args)
        }
        Some("level") => level(&o, &args),
        _ => {
            // (A newer program from the release, put in this one's place
            // meanwhile: started once the window closes, when asked for.)
            update::start();
            let mut o = o;
            // (Dropped on the program: umk3 FILE.zip.)
            let dropped: Vec<&str> = args[1..].iter().map(String::as_str).take_while(|a| a.to_lowercase().ends_with(".zip")).collect();
            if o.zip.is_none() && !dropped.is_empty() {
                o.zip = Some(dropped.join(","));
            }
            if o.zip.is_none() && !std::path::Path::new(&o.prog).exists() {
                match find_zip() {
                    Ok(z) => o.zip = Some(z),
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            if !args.iter().any(|a| a == "--wide") {
                o.wide = wide_margin(&["--wide".into()]).unwrap_or(0);
            }
            o.cmos = o.cmos.or_else(|| config("cmos.bin").map(|p| p.to_string_lossy().into_owned()));
            let code = window::play(o);
            update::relaunch_if_requested(&args);
            code
        }
    }
}

/// The Android app's run (android.rs): the window's, with its settings in
/// the app's files; the ROM set kept from the last time ($UMK3_ZIP in a
/// debug build's start), else asked for once the window is up.
#[cfg(target_os = "android")]
pub fn play_android() -> ExitCode {
    let zip = std::env::var("UMK3_ZIP")
        .ok()
        .filter(|z| !z.is_empty())
        .or_else(|| config("rom.txt").and_then(|p| std::fs::read_to_string(p).ok()).map(|s| s.trim().to_string()))
        .filter(|z| rom_ok(z).is_ok());
    let o = Opts {
        zip,
        prog: String::new(),
        gfx: String::new(),
        snd: String::new(),
        cmos: config("cmos.bin").map(|p| p.to_string_lossy().into_owned()),
        cmos_init: None,
        wide: wide_margin(&["--wide".into()]).unwrap_or(0),
        exact: false,
        filter: 2,
        vector: false,
        vector_cache: None,
        server: None,
        join: None,
        patch: None,
    };
    window::play(o)
}

/// `umk3 level [ID] [--out DIR]`: the stages' layers from the ROMs (the
/// level viewer's pictures): a line per layer, and with --out each layer
/// as DIR/ID.SLOT.MODULE.ppm.
fn level(o: &Opts, args: &[String]) -> ExitCode {
    use umk3_port::native::level;
    let roms = match load_roms(o) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let only = args.get(2).and_then(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok());
    let out = arg(args, "--out").map(std::path::PathBuf::from);
    for st in level::stages(&roms.prog).into_iter().filter(|s| only.is_none_or(|i| i == s.id)) {
        println!(
            "{:02X} {} (header {:08X}), camera {} in {}..{} at y {}, fighters' ratio {:.3}",
            st.id,
            level::stage_name(st.id),
            st.header,
            st.camera,
            st.world.0,
            st.world.1,
            st.camera_y,
            st.world_ratio as f64 / 65536.0
        );
        for l in &st.layers {
            let t = std::time::Instant::now();
            let Some(p) = level::draw_module(&roms.prog, &roms.gfx, l.module) else {
                println!("   slot {} module {:08X}: nothing drawn", l.slot, l.module);
                continue;
            };
            println!(
                "   slot {} module {:08X} at {},{}: {}x{} from {},{}, {} blocks, scroll {} ratio {:.3} ({:?})",
                l.slot,
                l.module,
                l.x,
                l.y,
                p.w,
                p.h,
                p.x0,
                p.y0,
                p.blocks,
                l.scroll,
                l.ratio as f64 / 65536.0,
                t.elapsed()
            );
            if let Some(d) = &out {
                let _ = std::fs::create_dir_all(d);
                let mut f = format!("P6\n{} {}\n255\n", p.w, p.h).into_bytes();
                // (Empty: a dark grey.)
                for px in p.rgba.chunks(4) {
                    f.extend_from_slice(if px[3] == 0 { &[40, 40, 40] } else { &px[..3] });
                }
                let _ = std::fs::write(d.join(format!("{:02X}.{}.{:08X}.ppm", st.id, l.slot, l.module)), f);
            }
        }
    }
    ExitCode::SUCCESS
}
