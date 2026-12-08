//! umk3: the game run natively (umk3-port's rewrites, no emulated CPU),
//! in a wgpu window, or headless.
//!
//!   umk3 [play] [--prog F] [--gfx F] [--cmos F]
//!   umk3 run FRAMES [--ppm OUT] [--every N] [--cmos-init F] [--inputs F] [--poke A=V@F,..]
//!
//! The ROM images are the decomp's build/umk3_l12_prog.bin and
//! build/umk3_l12_gfx.bin (tools/prep_rom.py, prep_gfx.py); defaults are
//! ../umk3/build/ or $UMK3_PROG / $UMK3_GFX. With --cmos F the CMOS
//! (settings, audits, high scores) is loaded from F and saved back to it.
//!
//! Keys (cabinet layout: top row HP BL HK, bottom row LP RN LK):
//!   P1  arrows move    Q HP  W BL  E HK   A LP  S RN  D LK   5 coin  1 start
//!   P2  I J K L move   U HP  O BL  P HK   7 LP  8 RN  9 LK   6 coin  2 start
//!   F2 test   F3 service coin   Tab fast-forward   Esc quit

mod input;
mod script;
mod window;

use std::process::ExitCode;
use umk3_port::native::machine::{Board, Machine, Stop, HEIGHT, WIDTH};

pub struct Opts {
    pub prog: String,
    pub gfx: String,
    /// CMOS loaded at start and saved back.
    pub cmos: Option<String>,
    /// CMOS loaded at start only (headless default: the decomp's play_cmos.bin).
    pub cmos_init: Option<String>,
}

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

pub fn load(o: &Opts) -> Result<Machine, String> {
    let prog = std::fs::read(&o.prog).map_err(|e| format!("{}: {e}", o.prog))?;
    let gfx = std::fs::read(&o.gfx).map_err(|e| format!("{}: {e}", o.gfx))?;
    let mut board = Board::new(&prog, gfx);
    if let Some(p) = o.cmos.as_ref().or(o.cmos_init.as_ref()) {
        if let Ok(d) = std::fs::read(p) {
            for (w, c) in board.cmos.iter_mut().zip(d.chunks(2)) {
                *w = u16::from_le_bytes([c[0], c[1]]);
            }
        }
    }
    Ok(Machine::new(board))
}

pub fn save_cmos(m: &Machine, o: &Opts) {
    if let Some(p) = &o.cmos {
        let d: Vec<u8> = m.board.cmos.iter().flat_map(|w| w.to_le_bytes()).collect();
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

fn ppm(m: &Machine, path: &str) {
    let mut rgba = vec![0u8; WIDTH * HEIGHT * 4];
    m.board.scanout(&mut rgba);
    let mut out = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
    for p in rgba.chunks(4) {
        out.extend_from_slice(&p[..3]);
    }
    std::fs::write(path, out).unwrap_or_else(|e| eprintln!("{path}: {e}"));
}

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
    let mut feed2 = feed.clone();
    m.board.on_inner_frame = Some(Box::new(move |n, ports| {
        feed2(n - 1, ports);
        n < frames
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
        if let (Some(p), true) = (&ppm_out, every > 0 && f % every == 0) {
            ppm(&m, &format!("{p}.{f:06}.ppm"));
        }
        feed(m.board.frames - 1, &mut m.board.ports);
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
    println!("sound commands: {}", b.sound.commands.len());
    if let Some(p) = &ppm_out {
        ppm(&m, &format!("{p}.ppm"));
    }
    save_cmos(&m, o);
    code
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let build = |f: &str| format!("../umk3/build/{f}");
    let o = Opts {
        prog: arg(&args, "--prog").or(std::env::var("UMK3_PROG").ok()).unwrap_or(build("umk3_l12_prog.bin")),
        gfx: arg(&args, "--gfx").or(std::env::var("UMK3_GFX").ok()).unwrap_or(build("umk3_l12_gfx.bin")),
        cmos: arg(&args, "--cmos"),
        cmos_init: None,
    };
    match args.get(1).map(String::as_str) {
        Some("run") => {
            // A blank CMOS stops at "factory settings restored" until a button is pressed.
            let o = Opts { cmos_init: Some(arg(&args, "--cmos-init").unwrap_or(build("play_cmos.bin"))), ..o };
            let frames = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(600);
            let every = arg(&args, "--every").and_then(|s| s.parse().ok()).unwrap_or(0);
            headless(&o, frames, arg(&args, "--ppm"), every, &args)
        }
        _ => window::play(o),
    }
}
