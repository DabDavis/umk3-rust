//! The title screen as pictures for renderers of their own.
//!
//! The title (the skeletons behind the UMK3 logo) is the game's one
//! compressed full-screen picture: bitmap_show decodes it with the CPU
//! straight into VRAM rows, so no blit draws it and the display list
//! alone cannot make it. Once the decoding stops writing, the board takes
//! the shown page as a still ([`Still`]) and, while the page stays exactly
//! that, gives the display list the still as one picture
//! ([`super::list::Pic`]), so vector mode traces it as it does sprites.
//!
//! In wide screen the margins get more of the picture's skeletons
//! ([`margins`]): blocks cut from parts of it that the logo does not
//! cover, laid in a staggered grid (each column half a block down from
//! the next) and joined as in image quilting (Efros and Freeman, 2001):
//! where a block overlaps what is already there (the column before it,
//! the block above it, the picture's own edge columns), it is cut along
//! the path where the two differ least, so the skulls run on without
//! boxes. The margins are the picture's own colour indexes, so its palette
//! (and its fades) colours them, and they are painted into the wide CPU
//! picture too, the same.

use super::list::{Pic, Sprite, NONE};
use super::machine::{HEIGHT, WIDTH};
use std::sync::Arc;

/// Parts of the title picture (x, y, w, h) clear of the logo, the
/// "MIDWAY" and the light rays: skulls and ribs along its top and bottom.
/// At least a block's size (`CW` + `O` by `CH` + `O`).
const POOL: [(i32, i32, i32, i32); 5] = [(0, 0, 96, 56), (290, 0, 110, 56), (210, 0, 80, 56), (0, 198, 80, 56), (220, 198, 80, 56)];
/// A block's step across and down.
const CW: i32 = 56;
const CH: i32 = 40;
/// How far blocks overlap (each other, and the picture's edge).
const O: i32 = 16;

/// FNV-1a over a picture's size and pixels.
pub fn hash(s: &Sprite) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: u8| {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    for b in s.w.to_le_bytes().into_iter().chain(s.h.to_le_bytes()) {
        eat(b);
    }
    for v in &s.px {
        for b in v.to_le_bytes() {
            eat(b);
        }
    }
    h
}

/// The lowest-cost path down `e` (`h` rows of `w`), moving at most a
/// column a row: its column in each row.
fn seam(e: &[i64], w: usize, h: usize) -> Vec<usize> {
    let mut d = e.to_vec();
    for j in 1..h {
        for i in 0..w {
            let lo = i.saturating_sub(1);
            let best = (lo..(i + 2).min(w)).map(|k| d[(j - 1) * w + k]).min().unwrap();
            d[j * w + i] += best;
        }
    }
    let mut path = vec![0; h];
    let last = &d[(h - 1) * w..];
    let mut i = (0..w).min_by_key(|&k| (last[k], k)).unwrap();
    for j in (0..h).rev() {
        path[j] = i;
        if j > 0 {
            let lo = i.saturating_sub(1);
            i = (lo..(i + 2).min(w)).min_by_key(|&k| (d[(j - 1) * w + k], k)).unwrap();
        }
    }
    path
}

/// The title's margins: [`grid_margins`] with blocks from its [`POOL`].
pub fn margins(page: &[u16], palette: &[u16], margin: usize) -> Vec<(i32, i32, Sprite)> {
    let pick = |k: i32, _side: usize, col: i32, row: i32, _x0: i32, _y0: i32| {
        let (sx, sy, _, _) = POOL[k as usize % POOL.len()];
        vec![(sx, sy, (k / POOL.len() as i32 + col + row) % 2 == 1)]
    };
    grid_margins(page, palette, margin, &Grid { cw: CW, ch: CH, o: O, pick: &pick, choose: 1, light: 0 })
}

/// How [`grid_margins`] lays its blocks: their step across (`cw`) and
/// down (`ch`), their overlap (`o`), and where each is cut from: `pick`
/// (block number, side: 0 left, 1 right, column out from the page, row,
/// its left column counted in from the screen's outer edge, its top row
/// in the picture; the top row may be negative) gives the sources it may be cut
/// from: their top left in the page and whether flipped. Of several, the
/// one whose overlap differs least from what is there already is taken,
/// or with `choose`, one of the `choose` least, by the block number.
pub struct Grid<'a> {
    pub cw: i32,
    pub ch: i32,
    pub o: i32,
    pub pick: &'a dyn Fn(i32, usize, i32, i32, i32, i32) -> Vec<(i32, i32, bool)>,
    pub choose: usize,
    /// How much a source's light (its pixels' brightness, blurred) is to
    /// be like the light the mirror had there: 0, not at all; negative,
    /// like the page's own edge's light on that row instead (the mirror's
    /// would bring back what the page fades from, as a second spotlight).
    pub light: i64,
}

/// The pictures for both margins of a picture `margin` columns wider each
/// side than `page` (WIDTH x HEIGHT pixels, drawn with `palette`, palette
/// RAM): one a side, each with its top left in the wide picture. Each
/// reaches `o` columns into the page, drawn there only where a block won.
pub fn grid_margins(page: &[u16], palette: &[u16], margin: usize, grid: &Grid) -> Vec<(i32, i32, Sprite)> {
    let (step_x, step_y, o) = (grid.cw, grid.ch, grid.o);
    let m = margin as i32;
    let (w, h) = (WIDTH as i32, HEIGHT as i32);
    let width = w + 2 * m;
    let mut out = Vec::new();
    if m == 0 {
        return out;
    }
    // (Colours as a table: looked up most in picking sources.)
    let tab: Vec<[i64; 3]> = (0..0x8000usize).map(|i| palette.get(i).map_or([0; 3], |&c| [(c >> 10 & 31) as i64, (c >> 5 & 31) as i64, (c & 31) as i64])).collect();
    let rgb = |v: u16| tab[(v & 0x7fff) as usize];
    let diff = |a: u16, b: u16| {
        let (p, q) = (rgb(a), rgb(b));
        (p[0] - q[0]) * (p[0] - q[0]) + (p[1] - q[1]) * (p[1] - q[1]) + (p[2] - q[2]) * (p[2] - q[2])
    };
    let (pw, ph) = (step_x + o, step_y + o);
    // The page's light: brightness sums (and counts) as integral images,
    // for its mean round a point.
    const BLUR: i32 = 8;
    let (iw, ih) = (WIDTH + 1, HEIGHT + 1);
    let (mut ls, mut ln) = (vec![0i64; iw * ih], vec![0i64; iw * ih]);
    for y in 0..HEIGHT {
        let (mut rs, mut rn) = (0, 0);
        for x in 0..WIDTH {
            let v = page[y * WIDTH + x];
            if v != NONE {
                rs += rgb(v).iter().sum::<i64>();
                rn += 1;
            }
            ls[(y + 1) * iw + x + 1] = ls[y * iw + x + 1] + rs;
            ln[(y + 1) * iw + x + 1] = ln[y * iw + x + 1] + rn;
        }
    }
    let lit = |x: i32, y: i32| {
        let (x0, x1) = ((x - BLUR).clamp(0, w) as usize, (x + BLUR + 1).clamp(0, w) as usize);
        let (y0, y1) = ((y - BLUR).clamp(0, h) as usize, (y + BLUR + 1).clamp(0, h) as usize);
        let b = |v: &[i64]| v[y1 * iw + x1] + v[y0 * iw + x0] - v[y0 * iw + x1] - v[y1 * iw + x0];
        let n = b(&ln);
        if n == 0 { 0 } else { b(&ls) * 16 / n }
    };
    // Each side worked out with x counting in from the screen's outer edge
    // (the right side mirrored): the margin, then the page's first o columns.
    let cw = (m + o) as usize;
    for side in 0..2 {
        let mut canvas = vec![NONE; cw * HEIGHT];
        let mut filled = vec![false; cw * HEIGHT];
        let mut mine = vec![false; cw * HEIGHT];
        for y in 0..HEIGHT {
            for x in margin..cw {
                let px = x - margin;
                canvas[y * cw + x] = page[y * WIDTH + if side == 0 { px } else { WIDTH - 1 - px }];
                filled[y * cw + x] = true;
            }
        }
        let mut k = side * 2;
        // (The page's own edge counts as placed, its columns by the margin
        // as the source, so the first blocks do not mirror nor repeat it.)
        let edge_sx = if side == 0 { 0 } else { w - pw };
        let mut placed: Vec<(i32, i32, i32, i32)> = (0..h).step_by(step_y.max(1) as usize).map(|y| (m, y, edge_sx, y)).collect();
        let mut col = 0;
        let mut x0 = m + o - pw;
        while x0 + pw > 0 {
            let mut y0 = if col % 2 == 1 { -step_y / 2 } else { 0 };
            let mut row = 0;
            while y0 < h {
                let cands = (grid.pick)(k, side as usize, col, row, x0, y0);
                let (xa, xb) = (x0.max(0), x0 + pw);
                let (ya, yb) = (y0.max(0), (y0 + ph).min(h));
                let (bw, bh) = ((xb - xa) as usize, (yb - ya) as usize);
                let at = |i: usize, j: usize| (ya as usize + j) * cw + xa as usize + i;
                // (Not cut from by where its neighbours were: one flipped
                // against its neighbour's own source mirrors it.)
                let near = |&&(sx, sy, _): &&(i32, i32, bool)| {
                    !placed.iter().any(|&(px0, py0, psx, psy): &(i32, i32, i32, i32)| {
                        (px0 - x0).abs() <= step_x && (py0 - y0).abs() <= step_y + o && (psx - sx).abs() < pw && (psy - sy).abs() < ph
                    })
                };
                let far: Vec<(i32, i32, bool)> = cands.iter().filter(near).copied().collect();
                let cands = if far.is_empty() { cands } else { far };
                let (sx, sy, flip) = if cands.len() == 1 {
                    cands[0]
                } else {
                    // Each source's difference over what is filled already.
                    let mut cost: Vec<(i64, usize)> = cands
                        .iter()
                        .enumerate()
                        .map(|(n, &(sx, sy, flip))| {
                            let mut e = 0;
                            if grid.light != 0 {
                                // Against the mirror's light, every 8 pixels.
                                for j in (4..bh).step_by(8) {
                                    for i in (4..bw).step_by(8) {
                                        let c = xa + i as i32;
                                        let d = if grid.light > 0 { (m - 1 - c).clamp(0, w - 1) } else { BLUR };
                                        let want = lit(if side == 0 { d } else { w - 1 - d }, ya + j as i32);
                                        let bi = xa - x0 + i as i32;
                                        let si = if flip { pw - 1 - bi } else { bi };
                                        let have = lit(sx + si, sy + ya - y0 + j as i32);
                                        e += grid.light.abs() * (have - want) * (have - want) / 256;
                                    }
                                }
                            }
                            // (Only its overlaps can be filled yet: its
                            // inner columns and its top rows.)
                            let ov = (o as usize).min(bw);
                            let strips = (0..bh).flat_map(|j| (bw - ov..bw).map(move |i| (i, j))).chain((0..(o as usize).min(bh)).flat_map(|j| (0..bw - ov).map(move |i| (i, j))));
                            for (i, j) in strips {
                                {
                                    if filled[at(i, j)] {
                                        let bi = xa - x0 + i as i32;
                                        let si = if flip { pw - 1 - bi } else { bi };
                                        e += diff(page[(sy + ya - y0 + j as i32) as usize * WIDTH + (sx + si) as usize], canvas[at(i, j)]);
                                    }
                                }
                            }
                            (e, n)
                        })
                        .collect();
                    cost.sort();
                    let n = grid.choose.clamp(1, cost.len());
                    cands[cost[(k as usize).wrapping_mul(2654435761) % n].1]
                };
                k += 3;
                placed.push((x0, y0, sx, sy));
                let block = |i: usize, j: usize| {
                    let bi = xa - x0 + i as i32;
                    let si = if flip { pw - 1 - bi } else { bi };
                    page[(sy + ya - y0 + j as i32) as usize * WIDTH + (sx + si) as usize]
                };
                let err = |i: usize, j: usize| if filled[at(i, j)] { diff(block(i, j), canvas[at(i, j)]) } else { 0 };
                let mut take = vec![true; bw * bh];
                // Against what is to its right (inward), down the overlap.
                let ov = (o as usize).min(bw);
                let e: Vec<i64> = (0..bh).flat_map(|j| (bw - ov..bw).map(move |i| (i, j))).map(|(i, j)| err(i, j)).collect();
                for (j, p) in seam(&e, ov, bh).into_iter().enumerate() {
                    for i in bw - ov + p + 1..bw {
                        take[j * bw + i] = false;
                    }
                }
                // Against the block above, across the overlap.
                if y0 > 0 {
                    let n = (o as usize).min(bh);
                    let e: Vec<i64> = (0..bw).flat_map(|i| (0..n).map(move |j| (i, j))).map(|(i, j)| err(i, j)).collect();
                    for (i, p) in seam(&e, n, bw).into_iter().enumerate() {
                        for j in 0..=p {
                            take[j * bw + i] = false;
                        }
                    }
                }
                for j in 0..bh {
                    for i in 0..bw {
                        let a = at(i, j);
                        if take[j * bw + i] || !filled[a] {
                            canvas[a] = block(i, j);
                            filled[a] = true;
                            mine[a] = true;
                        }
                    }
                }
                y0 += step_y;
                row += 1;
            }
            x0 -= step_x;
            col += 1;
        }
        // Back to screen order; the page's columns only where a block won.
        let mut px = vec![NONE; cw * HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..cw {
                if mine[y * cw + x] {
                    px[y * cw + if side == 0 { x } else { cw - 1 - x }] = canvas[y * cw + x];
                }
            }
        }
        let left = if side == 0 { 0 } else { width - cw as i32 };
        out.push((left, 0, Sprite { w: cw as u32, h: HEIGHT as u32, dx: 0, dy: 0, px }));
    }
    out
}

/// What the board keeps of the title's still picture.
#[derive(Default)]
pub struct Still {
    /// [`super::bitmaps`] when last looked.
    seen: u64,
    /// Frames since bitmap_show began; the still is taken in the first
    /// frame after it in which the CPU wrote nothing into VRAM.
    since: u64,
    /// The still for the latest bitmap_show is taken (or not to be).
    taken: bool,
    /// The page as taken (WIDTH x HEIGHT); empty: none.
    pub page: Vec<u16>,
    /// The page and its margins' patches: left, top in the wide picture.
    pub parts: Vec<(i32, i32, Arc<Sprite>, u64)>,
}

/// Frames after bitmap_show began in which the still may be taken.
const TAKE_WITHIN: u64 = 30;

impl Still {
    /// Whether the still taken is of this [`super::bitmaps`].
    pub fn same(&self, bitmaps: u64) -> bool {
        bitmaps == self.seen && !self.page.is_empty()
    }

    /// Whether [`Still::frame`] with these will look at the page.
    pub fn looks(&self, bitmaps: u64, wrote: bool, skipped: bool) -> bool {
        !(skipped || bitmaps == 0 || wrote) && (bitmaps != self.seen || !self.page.is_empty() || (!self.taken && self.since < TAKE_WITHIN))
    }

    /// A frame went by: `bitmaps` is [`super::bitmaps`], `wrote` whether
    /// the CPU wrote into VRAM in it, `skipped` whether a coin cut the
    /// decoding short, `page` reads the shown page's 4:3 picture. True if
    /// the still is on screen (the page is exactly it).
    pub fn frame(&mut self, bitmaps: u64, wrote: bool, skipped: bool, margin: usize, palette: &[u16], page: impl FnOnce() -> Vec<u16>) -> bool {
        if skipped || bitmaps == 0 {
            self.taken = true;
            self.drop_still();
            return false;
        }
        if bitmaps != self.seen {
            self.seen = bitmaps;
            self.since = 0;
            self.taken = false;
            self.drop_still();
        }
        self.since = self.since.saturating_add(1);
        if wrote {
            // (Taken too early, mid-decode: taken again once it stops.)
            if self.since < TAKE_WITHIN && !self.page.is_empty() {
                self.taken = false;
            }
            self.drop_still();
            return false;
        }
        if !self.taken && self.since < TAKE_WITHIN {
            self.taken = true;
            self.page = page();
            let mut s = Sprite { w: WIDTH as u32, h: HEIGHT as u32, dx: 0, dy: 0, px: self.page.clone() };
            let hs = hash(&s);
            s.px.shrink_to_fit();
            self.parts.push((margin as i32, 0, Arc::new(s), hs));
            for (x, y, s) in margins(&self.page, palette, margin) {
                let hs = hash(&s);
                self.parts.push((x, y, Arc::new(s), hs));
            }
            return true;
        }
        if self.page.is_empty() {
            return false;
        }
        if page() != self.page {
            self.drop_still();
            return false;
        }
        true
    }

    fn drop_still(&mut self) {
        self.page.clear();
        self.parts.clear();
    }

    /// The parts as display list pictures, the wide picture's top left at
    /// (`c0`, `row0`) in the list's columns and rows.
    pub fn pics(&self, c0: u32, row0: u32) -> Vec<Pic> {
        self.parts
            .iter()
            .map(|(x, y, s, hs)| Pic {
                x: ((c0 as i32 + x) & 0x3ff) as u16,
                y: ((row0 as i32 + y) & 0x1ff) as u16,
                sprite: s.clone(),
                hash: *hs,
                settled: true,
            })
            .collect()
    }
}

/// A picture of several palettes as one picture per palette (each only
/// its palette's pixels, cut to where they are), in palette order: each
/// can be made smooth with its own colours.
pub fn layers(p: &Pic) -> Vec<Pic> {
    let s = &p.sprite;
    let mut boxes: std::collections::BTreeMap<u16, (u32, u32, u32, u32)> = Default::default();
    for y in 0..s.h {
        for x in 0..s.w {
            let v = s.px[(y * s.w + x) as usize];
            if v != NONE {
                let b = boxes.entry(v & 0x7f00).or_insert((x, y, x, y));
                *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            }
        }
    }
    boxes
        .into_iter()
        .map(|(pal, (x0, y0, x1, y1))| {
            let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
            let mut px = vec![NONE; (w * h) as usize];
            for y in 0..h {
                for x in 0..w {
                    let v = s.px[((y0 + y) * s.w + x0 + x) as usize];
                    if v != NONE && v & 0x7f00 == pal {
                        px[(y * w + x) as usize] = v;
                    }
                }
            }
            let sprite = Sprite { w, h, dx: 0, dy: 0, px };
            let hash = hash(&sprite);
            Pic { x: ((p.x as u32 + x0) & 0x3ff) as u16, y: ((p.y as u32 + y0) & 0x1ff) as u16, sprite: Arc::new(sprite), hash, settled: true }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The margins are covered: no pixel of them is left undrawn, at
    /// any margin.
    #[test]
    fn margins_cover() {
        let page: Vec<u16> = (0..WIDTH * HEIGHT).map(|i| (i % 251) as u16).collect();
        let palette: Vec<u16> = (0..0x8000u32).map(|i| (i.wrapping_mul(2654435761) >> 17) as u16).collect();
        for margin in [1usize, 30, 67, 150, 300] {
            let width = WIDTH + 2 * margin;
            let mut pic = vec![NONE; width * HEIGHT];
            for (x, y, s) in margins(&page, &palette, margin) {
                for j in 0..s.h as i32 {
                    for i in 0..s.w as i32 {
                        let v = s.px[(j * s.w as i32 + i) as usize];
                        if v != NONE {
                            pic[(y + j) as usize * width + (x + i) as usize] = v;
                        }
                    }
                }
            }
            for y in 0..HEIGHT {
                for x in (0..margin).chain(width - margin..width) {
                    assert!(pic[y * width + x] != NONE, "margin {margin}: ({x}, {y}) undrawn");
                }
            }
        }
    }
}
