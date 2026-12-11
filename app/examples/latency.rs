//! Input to picture, in game frames: the same run with and without a press
//! (read by frame F), and the first frame whose picture differs. 0: the
//! picture that frame F itself hands over.
//!   latency INPUTS MARGIN F[,F..] [POKES]

use umk3::{script, Opts};

fn run(inputs: &str, pokes: &str, margin: usize, press: Option<(u64, usize, u16)>, end: u64, from: u64) -> Vec<u64> {
    let b = |f: &str| format!("../umk3/build/{f}");
    let o = Opts { zip: None, prog: b("umk3_l12_prog.bin"), gfx: b("umk3_l12_gfx.bin"), snd: "none".into(), cmos: None, cmos_init: Some(b("play_cmos.bin")), wide: margin, exact: false, filter: 0, vector: false, vector_cache: None, patch: None, server: None, join: None };
    let mut m = umk3::load(&o).unwrap();
    m.board.lists = true;
    m.board.early = std::env::var_os("UMK3_LATE").is_none();
    let mut s = script::Script::load(inputs).unwrap();
    let mut pk = script::parse_pokes(pokes).unwrap();
    let (mut hashes, mut ports) = (vec![], [0xffffu16; 3]);
    let mut pic = vec![0u8; m.board.picture_width() * 254 * 4];
    for f in 0..end {
        script::apply_pokes(&mut m.board, &mut pk, f);
        if let Some(p) = s.at(f) {
            ports = p;
        }
        let mut p = ports;
        if let Some((at, port, mask)) = press {
            if (at..at + 4).contains(&f) {
                p[port] &= !mask;
            }
        }
        (m.board.ports[0], m.board.ports[1], m.board.ports[3]) = (p[0], p[1], p[2]);
        m.run_frame().unwrap();
        if f >= from {
            m.board.scanout(&mut pic);
            hashes.push(pic.iter().fold(0xcbf29ce484222325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x100000001b3)));
        }
    }
    hashes
}

fn main() {
    umk3::quiet_panics();
    let a: Vec<String> = std::env::args().collect();
    let margin = a[2].parse().unwrap();
    let pokes = a.get(4).map_or("", |s| s);
    for f in a[3].split(',').map(|f| f.parse::<u64>().unwrap()) {
        let base = run(&a[1], pokes, margin, None, f + 12, f);
        for (name, port, mask) in [("HP", 0, 0x10), ("LK", 1, 2), ("block", 0, 0x20), ("left", 0, 4), ("right", 0, 8), ("up", 0, 1), ("down", 0, 2)] {
            let r = run(&a[1], pokes, margin, Some((f, port, mask)), f + 12, f);
            let d = base.iter().zip(&r).position(|(x, y)| x != y);
            println!("press {name} at {f}: picture changes after {d:?} more frames");
        }
    }
}
