//! Board::early against the old order: RAM the same after the run, and
//! each early picture against the old order's one (or two, when ahead)
//! frames later.
//!   earlycheck INPUTS MARGIN FRAMES [POKES] [--bot [TOWER]]

use std::collections::VecDeque;
use umk3::{bot, script, Opts};
use umk3_port::native::machine::{Machine, HEIGHT};

struct Run {
    m: Machine,
    s: script::Script,
    pk: Vec<script::Poke>,
    bot: Option<bot::Bot>,
    ports: [u16; 3],
    fed: [u16; 4],
    /// RAM words the bot wrote.
    pokes: Vec<(usize, u16)>,
}

impl Run {
    fn step(&mut self, f: u64, feed: Option<[u16; 4]>) -> Result<(), String> {
        script::apply_pokes(&mut self.m.board, &mut self.pk, f);
        if let Some(p) = self.s.at(f) {
            self.ports = p;
        }
        let p = self.ports;
        (self.m.board.ports[0], self.m.board.ports[1], self.m.board.ports[3]) = (p[0], p[1], p[2]);
        if let (Some(b), true) = (&mut self.bot, f > 0 && feed.is_none()) {
            let was = self.m.board.ram.clone();
            b.frame(&mut self.m.board, f);
            self.pokes = was.iter().zip(&self.m.board.ram).enumerate().filter(|(_, (x, y))| x != y).map(|(i, (_, y))| (i, *y)).collect();
        }
        // (The bot plays the old order; its inputs go to both.)
        match feed {
            Some(p) => self.m.board.ports = p,
            None => self.fed = self.m.board.ports,
        }
        self.m.run_frame().map_err(|e| format!("{e:?}"))
    }
    fn pic(&mut self) -> Vec<u8> {
        let mut v = vec![0; self.m.board.picture_width() * HEIGHT * 4];
        // (Palette indexes, not colours: when a fade's step shows differs.)
        let n = self.m.board.palette.len();
        let pal = std::mem::replace(&mut self.m.board.palette, (0..n).map(|i| i as u16).collect());
        self.m.board.scanout(&mut v);
        self.m.board.palette = pal;
        v
    }
}

fn main() {
    umk3::quiet_panics();
    let a: Vec<String> = std::env::args().collect();
    let (margin, frames): (usize, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let pokes = a.get(4).filter(|s| s.contains('=')).map_or("", |s| s);
    let tower = a.iter().position(|s| s == "--bot").map(|i| a.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(0));
    let dump = std::env::var("UMK3_DUMP").ok();
    let mk = |early: bool| {
        let b = |f: &str| format!("../umk3/build/{f}");
        let o = Opts { zip: None, prog: b("umk3_l12_prog.bin"), gfx: b("umk3_l12_gfx.bin"), snd: "none".into(), cmos: None, cmos_init: Some(b("play_cmos.bin")), wide: margin, exact: false, filter: 0, vector: false, vector_cache: None, patch: None, server: None, join: None };
        let mut m = umk3::load(&o).unwrap();
        m.board.lists = true;
        m.board.early = early;
        // (Past the limit on one frame's accesses, as in the window.)
        m.board.on_inner_frame = Some(Box::new(|_| true));
        Run { m, s: script::Script::load(&a[1]).unwrap(), pk: script::parse_pokes(pokes).unwrap(), bot: tower.map(bot::Bot::new), ports: [0xffff; 3], fed: [0xffff; 4], pokes: vec![] }
    };
    let (mut old, mut new) = (mk(false), mk(true));
    let mut dumps = 0;
    let mut q: VecDeque<(u64, bool, Vec<u8>)> = VecDeque::new();
    let (mut n, mut ahead, mut bad, mut switches, mut was) = (0, 0, 0, 0, false);
    for f in 0..frames {
        if f + 1 == frames {
            new.m.board.early = false; // (no drawing after the last: RAM compares)
        }
        let r = old.step(f, None);
        for &(i, v) in &old.pokes {
            new.m.board.ram[i] = v;
        }
        let r2 = new.step(f, Some(old.fed));
        if r.is_err() || r2.is_err() {
            println!("frame {f}: old {r:?} early {r2:?}");
            break;
        }
        let p = old.pic();
        // An early picture from frame g is due in the old order at g + 1 (+ 1 if ahead).
        while let Some((g, ah, _)) = q.front() {
            let due = g + 1 + *ah as u64;
            if due > f {
                break;
            }
            let (g, ah, e) = q.pop_front().unwrap();
            let d = p.chunks(4).zip(e.chunks(4)).filter(|(x, y)| x != y).count();
            n += 1;
            if d > 0 && due == f {
                bad += 1;
                println!("early frame {g} (ahead {ah}): {d} pixels differ from the old order's frame {f}");
                if let (Some(dir), true) = (&dump, dumps < 40) {
                    dumps += 1;
                    for (s, px) in [("old", &p), ("early", &e)] {
                        let mut v = format!("P6\n{} {HEIGHT}\n255\n", px.len() / 4 / HEIGHT).into_bytes();
                        v.extend(px.chunks(4).flat_map(|c| [c[0], c[1], c[2]]));
                        std::fs::write(format!("{dir}/{g:06}.{s}.ppm"), v).unwrap();
                    }
                }
            }
        }
        let ah = new.m.board.ahead();
        ahead += ah as u64;
        if ah != was {
            switches += 1;
            println!("frame {f}: ahead {ah}");
            was = ah;
        }
        let e = new.pic();
        q.push_back((f, ah, e));
    }
    let ram = old.m.board.ram.iter().zip(&new.m.board.ram).filter(|(x, y)| x != y).count();
    let cmos = old.m.board.cmos.iter().zip(&new.m.board.cmos).filter(|(x, y)| x != y).count();
    println!("{frames} frames: {n} pictures checked, {ahead} ahead, {switches} switches, {bad} differ; RAM words that differ {ram}, CMOS {cmos}");
}
