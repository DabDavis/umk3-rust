//! Online play without a network: two machines (one wide with display
//! lists, one as the board) played at random through a line with delay,
//! jitter and loss. Every checksum must agree.
//! UMK3_NETPIC=N: every Nth frame's picture, where its guess was right,
//! against a machine that never went back.
//! UMK3_TEAMS=1: two on two, a player for each fighter; UMK3_SEATS=1101:
//!   the places with a player (an empty one's mate plays both fighters).
//!   netcheck [FRAMES] [ONE_WAY_MS] [JITTER_MS] [LOSS_%] [SEED] [DRIFT_%]
use std::time::Instant;
use umk3::{net, Opts};
use umk3_port::native::machine::{Machine, FRAME_SECONDS};

struct Side {
    m: Machine,
    s: net::Session,
    held: u16,
    inbox: Vec<(f64, Vec<u8>)>,
    due: f64,
    cost: Vec<f64>,
}

fn main() {
    umk3::quiet_panics();
    let a: Vec<f64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let g = |i: usize, d: f64| a.get(i).copied().unwrap_or(d);
    let (frames, way, jit, loss, seed, drift) = (g(0, 3000.0) as i64, g(1, 60.0), g(2, 20.0), g(3, 2.0), g(4, 1.0) as u64, g(5, 0.3));
    let mut x = seed * 2 + 1;
    let mut rnd = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 11) as f64 / (1u64 << 53) as f64
    };
    let nth: i64 = std::env::var("UMK3_NETPIC").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let teams = std::env::var_os("UMK3_TEAMS").is_some();
    let np = if teams { 4 } else { 2 };
    let seats = std::env::var("UMK3_SEATS").unwrap_or_default();
    let here: Vec<bool> = (0..np).map(|i| seats.as_bytes().get(i) != Some(&b'0')).collect();
    let mk = |wide: usize, me: usize| {
        let b = |f: &str| format!("../umk3/build/{f}");
        let o = Opts { zip: None, prog: b("umk3_l12_prog.bin"), gfx: b("umk3_l12_gfx.bin"), snd: b("umk3_snd.bin"), cmos: None, cmos_init: None, wide, exact: false, filter: 0, vector: false, vector_cache: None, patch: None, server: None, join: None };
        let mut main = umk3::load(&o).unwrap();
        main.board.lists = wide > 0;
        main.board.early = true;
        let dcs = main.board.sound.dcs.take();
        let mut m = main.board.lend();
        m.board.set_lazy(wide > 0);
        let t = Instant::now();
        let mut boot = net::Boot::new(&mut m, seed as u32, if teams { 2 } else { 0 });
        boot.seats(&here);
        let mut s = loop {
            if let Some(s) = boot.step(&mut m, me).unwrap() {
                break s;
            }
        };
        println!("side {me}: boot {:.2} s, {} frames", t.elapsed().as_secs_f64(), m.board.frames);
        s.dcs = dcs;
        Side { m, s, held: 0, inbox: vec![], due: 0.0, cost: vec![] }
    };
    let mut sides: Vec<Side> = (0..np).map(|me| mk(if me == 0 { 67 } else { 0 }, me)).collect();
    let mut oracle = (nth > 0).then(|| mk(67, 0).m);
    let mut odone = 0usize;
    let mut reads: Vec<Vec<u16>> = vec![vec![0; 2]; np];
    let mut pics: std::collections::HashMap<usize, (u16, u64, Vec<u8>)> = Default::default();
    let (mut pn, mut pbad) = (0, 0);
    let pic = |m: &mut Machine| {
        let mut v = vec![0; m.board.picture_width() * umk3_port::native::machine::HEIGHT * 4];
        m.board.scanout(&mut v);
        v
    };
    let mut over = vec![None; np];
    let mut tape = vec![];
    let mut drove = [0u64; 4];
    let (mut now, mut states, mut shown) = (0.0, [(0u64, 0u64); 32], -1i32);
    while sides.iter().enumerate().any(|(n, s)| here[n] && s.s.stats.frame < frames) {
        now += 1.0;
        for n in (0..np).filter(|&n| here[n]) {
            let side = &mut sides[n];
            side.inbox.retain(|(t, p)| {
                if *t <= now {
                    side.s.receive(p, now);
                }
                *t > now
            });
            if now < side.due {
                continue;
            }
            if over.iter().zip(&here).all(|(o, h)| o.is_some() || !h) {
                break;
            }
            side.due += FRAME_SECONDS * 1000.0 * if n > 0 { 1.0 + n as f64 * drift / 100.0 } else { 1.0 };
            let t = Instant::now();
            let mut held = side.held;
            let r = side.s.step(&mut side.m, now, &mut || {
                if rnd() < 0.2 {
                    held = (1u16 << (rnd() * 10.0) as u32) | (1u16 << (rnd() * 4.0) as u32);
                }
                if rnd() < 0.1 {
                    held = 0;
                }
                reads[n].push(held & (0x3ff | umk3::input::START));
                held
            });
            side.held = held;
            side.cost.push(t.elapsed().as_secs_f64() * 1000.0);
            match r {
                Ok(net::Step::Ran) => {
                    let f = side.s.stats.frame as usize - 1;
                    if n == 0 && nth > 0 && f as i64 % nth == 0 {
                        pics.insert(f, (side.s.guessed(), side.s.stats.rollbacks, pic(&mut side.m)));
                    }
                    // UMK3_NETPPM=PREFIX: side 0's picture every 50 frames.
                    if let (0, 0, Some(pre)) = (n, f % 50, std::env::var_os("UMK3_NETPPM")) {
                        let v = pic(&mut side.m);
                        let mut d = format!("P6\n{} {}\n255\n", side.m.board.picture_width(), umk3_port::native::machine::HEIGHT).into_bytes();
                        d.extend(v.chunks(4).flat_map(|c| [c[0], c[1], c[2]]));
                        std::fs::write(format!("{}{f:06}.ppm", pre.to_string_lossy()), d).unwrap();
                    }
                    drove[n] += side.s.driving() as u64;
                    let gs = side.m.board.game_state() as usize & 31;
                    if n == 0 {
                        states[gs].0 += 1;
                        states[gs].1 += side.m.board.whole() as u64;
                        if gs as i32 != shown {
                            shown = gs as i32;
                            println!("frame {}: game_state {gs:X}, mode {}, whole {}", side.s.stats.frame, side.m.board.ram[0x62FF0 >> 4], side.m.board.whole());
                        }
                    }
                }
                Ok(net::Step::Over(won)) => {
                    println!("side {n}: over at frame {}, won by {won}", side.s.stats.frame);
                    over[n] = Some(won);
                    side.s.stats.frame = frames;
                }
                Ok(_) => {}
                Err(e) => {
                    println!("side {n} stopped at frame {}: {e:?}", side.s.stats.frame);
                    std::process::exit(1);
                }
            }
            side.m.board.sound.samples.clear();
            if n == 0 {
                tape.extend(side.s.tape(over[0].is_some()));
            }
            let p = side.s.packet();
            for o in (0..np).filter(|o| *o != n) {
                if rnd() * 100.0 >= loss {
                    let at = now + way + rnd() * jit;
                    sides[o].inbox.push((at, p.clone()));
                }
            }
        }
        while let Some(o) = oracle.as_mut().filter(|_| odone < reads[0].len().min(reads[1].len())) {
            let p = umk3::input::ports(reads[0][odone], reads[1][odone], false, false);
            (o.board.ports[0], o.board.ports[1], o.board.ports[3]) = (p[0], p[1], p[2]);
            // (Only as far as side 0 is.)
            if odone as i64 >= sides[0].s.stats.frame {
                break;
            }
            o.run_frame().unwrap();
            if let Some((g, rb, v)) = pics.remove(&odone).filter(|p| p.0 == reads[1][odone]) {
                pn += 1;
                let w = pic(o);
                let d = v.chunks(4).zip(w.chunks(4)).filter(|(a, b)| a != b).count();
                // (A wrong guess a few frames back shows here too: told apart by the count going on.)
                if d > 0 {
                    pbad += 1;
                    println!("picture of frame {odone}: {d} pixels differ (guess {g:X}, {rb} rollbacks, state {:X}, whole {})", o.board.game_state(), o.board.whole());
                }
            }
            odone += 1;
        }
        if let Some(f) = sides.iter().find_map(|s| s.s.desync) {
            println!("OUT OF STEP at frame {f}");
            std::process::exit(1);
        }
    }
    // Someone who watched: the same end, at the same frame.
    if over[0].is_some() {
        let side = mk(0, 0);
        let (mut m, mut w) = (side.m, net::Watch::new(side.s));
        for p in &tape {
            w.receive(p);
        }
        w.finish();
        let t = Instant::now();
        let end = loop {
            match w.step(&mut m, || true).unwrap() {
                net::Step::Over(won) => break Some(won),
                net::Step::Waited => break None,
                net::Step::Ran => m.board.sound.samples.clear(),
            }
        };
        println!("watched: {} messages, torn {}, over at frame {}: {end:?}, {:.1} s", tape.len(), w.torn, w.frame(), t.elapsed().as_secs_f64());
    }
    for (n, s) in sides.iter_mut().enumerate().filter(|(n, _)| here[*n]) {
        s.cost.sort_by(f64::total_cmp);
        let c = |q: f64| s.cost[((s.cost.len() - 1) as f64 * q) as usize];
        println!("side {n}: {:?}; step ms median {:.2} 99% {:.2} max {:.2}", s.s.stats, c(0.5), c(0.99), c(1.0));
    }
    println!("frames each had the controls: {drove:?}");
    println!("pictures: {pn} looked at, {pbad} differ");
    println!("clock: {:.1} s for {} frames ({:.1} s at full speed)", now / 1000.0, frames, frames as f64 * FRAME_SECONDS);
    for (n, s) in states.iter().enumerate().filter(|s| s.1.0 > 0) {
        println!("  state {n:X}: {} frames, {} whole", s.0, s.1);
    }
}
