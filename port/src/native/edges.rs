//! Where each fight stage's background layers are carried on past their
//! art, for the wide picture: worked out once from the ROM, a fixed
//! column of the layer. The layer with its ends mirrored there is one
//! still picture that only scrolls; nothing about it depends on where
//! the screen is, so it cannot slide, jump or change as the camera moves.

use super::level;
use std::collections::HashMap;

/// A layer's ends are carried on though the 4:3 picture shows up to this
/// many empty columns past them (the desert clouds'); art ending further
/// in is a thing that stands there (a tower, a moon), left as it is.
const INSET: i32 = 20;
/// Columns looked at by a mirror column.
const NEAR: i32 = 20;

/// Mirror columns picked by hand: module, left, column.
const BY_HAND: &[(u32, bool, i32)] = &[
    // Pit 3's back wall: its upper rows stop short of its end, and showed
    // black between the two.
    (0xFFD0_8880, false, 704),
];

/// Ends where the layer's front piece stops but its wall goes on behind:
/// module, and the wall's first and last + 1 columns, mirrored there
/// (only the blocks between them, and no narrow ones: a torch is one of
/// a kind), behind the layer.
const WALLS: &[(u32, [i32; 2])] = &[
    // Kahn's Tower: the wall past the statues' ledges.
    (0xFFD0_9E60, [105, 910]),
];

pub fn wall(module: u32) -> Option<[i32; 2]> {
    WALLS.iter().find(|w| w.0 == module).map(|w| w.1)
}

#[derive(Default)]
pub struct Edges {
    /// The fight stages' layers, with how far each scrolls (columns at
    /// the 4:3 picture's left edge, least and most).
    layers: Option<HashMap<u32, (level::Layer, i32, i32, i32)>>,
    prog: Vec<u8>,
    made: HashMap<u32, [Option<i32>; 2]>,
}

impl Edges {
    /// The mirror columns of `module`'s left and right ends, in its own
    /// columns (the left's: the first column kept; the right's: one past
    /// the last); None: the end is not carried on. None for a module that
    /// is no fight stage's layer. `cut`: how much art a mirror column may
    /// give up (only art the 4:3 picture never shows).
    pub fn get(&mut self, module: u32, rom: &[u16], gfx: &[u8], cut: i32) -> Option<[Option<i32>; 2]> {
        if self.layers.is_none() {
            self.prog = rom.iter().flat_map(|w| w.to_le_bytes()).collect();
            let mut m = HashMap::new();
            for st in level::stages(&self.prog) {
                if !(st.id <= 0xE || st.id == 0x10) || st.world_ratio == 0 {
                    continue;
                }
                for l in st.layers {
                    let at = |c: i32| l.scroll + ((c - st.camera) as i64 * l.ratio as i64 / st.world_ratio as i64) as i32;
                    let (a, b) = (at(st.world.0), at(st.world.1));
                    m.insert(l.module, (l, a.min(b), a.max(b), st.camera_y));
                }
            }
            self.layers = Some(m);
        }
        let (l, s0, s1, cam_y) = self.layers.as_ref().unwrap().get(&module)?.clone();
        if let Some(&v) = self.made.get(&module) {
            return Some(v);
        }
        let v = ends(&self.prog, gfx, &l, s0, s1, cam_y, cut);
        if super::env_flag!("UMK3_EDGEDBG").is_some() {
            eprintln!("edges: slot {} {module:08X} scrolls {s0}..{s1}: {v:?}", l.slot);
        }
        self.made.insert(module, v);
        Some(v)
    }
}

fn ends(prog: &[u8], gfx: &[u8], l: &level::Layer, s0: i32, s1: i32, cam_y: i32, cut: i32) -> [Option<i32>; 2] {
    let Some(p) = level::draw_module(prog, gfx, l.module) else { return [None; 2] };
    // The rows on screen with the camera at rest.
    let (y0, y1) = ((cam_y - l.y - p.y0).clamp(0, p.h as i32), (cam_y - l.y - p.y0 + super::machine::HEIGHT as i32).clamp(0, p.h as i32));
    let px = |x: i32, y: i32| -> Option<[i32; 3]> {
        let x = x - p.x0;
        if x < 0 || x >= p.w as i32 {
            return None;
        }
        let o = (y as usize * p.w + x as usize) * 4;
        (p.rgba[o + 3] != 0).then(|| [0, 1, 2].map(|k| p.rgba[o + k] as i32 >> 3))
    };
    let used = |x: i32| (y0..y1).any(|y| px(x, y).is_some());
    let cols = p.x0..p.x0 + p.w as i32;
    let (Some(first), Some(last)) = (cols.clone().find(|&x| used(x)), cols.rev().find(|&x| used(x))) else { return [None; 2] };
    // The stretches of columns drawn on those rows.
    let mut runs: Vec<(i32, i32)> = vec![];
    for x in (first..=last).filter(|&x| used(x)) {
        match runs.last_mut() {
            Some(r) if x == r.1 => r.1 += 1,
            _ => runs.push((x, x + 1)),
        }
    }
    let n = runs.len();
    let gap = |left: bool| {
        // (An end stretch longer than that is no pillar.)
        let end = |r: (i32, i32)| r.1 - r.0 <= 256;
        (n >= 2 && end(runs[if left { 0 } else { n - 1 }]))
            .then(|| if left { runs[1].0 - runs[0].1 } else { runs[n - 1].0 - runs[n - 2].1 })
            .filter(|g| (8..=256).contains(g))
    };
    [true, false].map(|left| {
        if let Some(x) = BY_HAND.iter().find(|h| h.0 == l.module && h.1 == left) {
            return Some(x.2);
        }
        // Columns of art past the 4:3 picture with the camera at its end.
        let spare = if left { s0 - (l.x + first) } else { l.x + last + 1 - (s1 + super::machine::WIDTH as i32) };
        if spare < -INSET {
            return None;
        }
        let e = if left { first } else { last + 1 };
        // Spaced pillars: the last one whole, its twin as far off as the
        // one before it is.
        if let Some(g) = gap(left) {
            return Some(if left { e - g / 2 } else { e + g / 2 });
        }
        // Column j in from the end, d cut.
        let at = |j: i32| if left { e + j } else { e - 1 - j };
        let rows: Vec<i32> = (y0..y1).filter(|&y| (0..cut + NEAR).any(|j| px(at(j), y).is_some())).collect();
        let n = rows.len().max(1) as i64;
        let score = |d: i32| {
            // Change across the columns by the mirror (nearer ones count
            // more), rows empty at it, and the columns cut.
            let mut s = 0i64;
            for j in 0..NEAR {
                for &y in &rows {
                    s += (NEAR - j) as i64
                        * match (px(at(d + j), y), px(at(d + j + 1), y)) {
                            (Some(a), Some(b)) => (0..3).map(|c| (a[c] - b[c]).abs() as i64).sum(),
                            (None, None) => 0,
                            _ => 30,
                        };
                }
            }
            let holes = rows.iter().filter(|&&y| px(at(d), y).is_none() && (1..NEAR).any(|j| px(at(d + j), y).is_some())).count() as i64;
            s * 16 / n + d as i64 * 12 + holes * 8000 / n
        };
        let d = (0..=cut.min(spare.max(0))).min_by_key(|&d| score(d)).unwrap_or(0);
        Some(if left { e + d } else { e - d })
    })
}
