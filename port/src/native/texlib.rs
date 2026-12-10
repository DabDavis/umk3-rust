//! Texture library: seamless fill for the wide screen's margins, made
//! from a screen's own art (its palette indexes, so its colours are the
//! game's exactly), where mirroring the 4:3 picture leaves holes, repeats
//! or seams.
//!
//! [`quilt`] grows a texture outwards from the picture's edge by image
//! quilting (Efros and Freeman): square patches cut from the picture,
//! each picked for how well it matches what is already there where they
//! overlap (the picture itself, for the first column), from rows near its
//! own (the art's light changes from top to bottom), and joined along the
//! cheapest seam through the overlap. Random among the good matches, so
//! nothing repeats like a tile.

use super::list::NONE;

/// A picture of palette indexes ([`NONE`]: nothing there).
#[derive(Clone)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u16>,
}

impl Image {
    pub fn new(w: usize, h: usize) -> Self {
        Image { w, h, px: vec![NONE; w * h] }
    }

    pub fn at(&self, x: usize, y: usize) -> u16 {
        self.px[y * self.w + x]
    }

    /// Mirrored left to right.
    pub fn flipped(&self) -> Image {
        let mut o = Image::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                o.px[y * self.w + x] = self.px[y * self.w + self.w - 1 - x];
            }
        }
        o
    }
}

/// How far (rows) a patch's source may be from its place, at first.
const ROWS: usize = 48;
/// Matches within this much of the best are as good.
const TOL: f32 = 0.15;
/// The weight of the light a patch should have ([`quilt`]'s guide),
/// against the colour differences where it overlaps (unless given).
pub const LIGHT: f32 = 0.1;
/// A patch's cost near a place already taken from (both within this
/// many pixels): this much more, so nothing repeats.
const NEAR_USED: usize = 16;
const REUSE: f32 = 1.5;
/// Candidates weighed for each patch, at most (a random choice of them).
const BUDGET: usize = 600;

/// Fills `canvas` from column `from` to its right edge (every row) with
/// patches of `src` (and of it mirrored left to right); columns before
/// `from` are what it continues (its pixels are matched but not changed;
/// where they are [`NONE`], filled too, as far as patches reach). `guide`: the light each canvas pixel should
/// have (the sum of its colour's three 5-bit channels; NaN: any), matched
/// by each patch's mean. `palette` gives the colours; `seed` the picks;
/// `p` the patches' size (smaller where the art's plain parts are narrow);
/// `light_w` how much the light counts ([`LIGHT`] usually).
pub fn quilt(src: &Image, canvas: &mut Image, from: usize, guide: &[f32], palette: &[u16], seed: u64, p: usize, light_w: f32) {
    // (How much of a patch overlaps what is there.)
    let o = (p * 2 / 5).max(4);
    let rgb = |v: u16| -> [i32; 3] {
        let k = palette[(v & 0x7fff) as usize];
        [(k >> 10 & 31) as i32, (k >> 5 & 31) as i32, (k & 31) as i32]
    };
    // The source and, a patch's width of nothing apart, it mirrored.
    let src = {
        let f = src.flipped();
        let mut both = Image::new(src.w * 2 + p, src.h);
        for y in 0..src.h {
            both.px[y * both.w..][..src.w].copy_from_slice(&src.px[y * src.w..][..src.w]);
            both.px[y * both.w + src.w + p..][..src.w].copy_from_slice(&f.px[y * src.w..][..src.w]);
        }
        both
    };
    let src = &src;
    let (sw, sh) = (src.w, src.h);
    if sw < p || sh < p || canvas.h < p {
        return;
    }
    let scol: Vec<[i32; 3]> = src.px.iter().map(|&v| if v == NONE { [0; 3] } else { rgb(v) }).collect();
    // (As 16 bits, for the comparing.)
    let narrow = |c: [i32; 3]| [c[0] as i16, c[1] as i16, c[2] as i16, 0];
    let snarrow: Vec<[i16; 4]> = scol.iter().map(|&c| narrow(c)).collect();
    // Patches with nothing missing: an integral image of the holes.
    let mut holes = vec![0u32; (sw + 1) * (sh + 1)];
    for y in 0..sh {
        let mut row = 0;
        for x in 0..sw {
            row += (src.at(x, y) == NONE) as u32;
            holes[(y + 1) * (sw + 1) + x + 1] = holes[y * (sw + 1) + x + 1] + row;
        }
    }
    let whole = |x: usize, y: usize| {
        let at = |x: usize, y: usize| holes[y * (sw + 1) + x];
        at(x + p, y + p) + at(x, y) == at(x + p, y) + at(x, y + p)
    };
    // Each whole patch's mean light (an integral image of it).
    let mut lsum = vec![0u64; (sw + 1) * (sh + 1)];
    for y in 0..sh {
        let mut row = 0u64;
        for x in 0..sw {
            let c = scol[y * sw + x];
            row += (c[0] + c[1] + c[2]) as u64;
            lsum[(y + 1) * (sw + 1) + x + 1] = lsum[y * (sw + 1) + x + 1] + row;
        }
    }
    let mut cands: Vec<(usize, usize, f32)> = vec![];
    for y in (0..=sh - p).step_by(2) {
        for x in (0..=sw - p).step_by(2) {
            if whole(x, y) {
                let at = |x: usize, y: usize| lsum[y * (sw + 1) + x];
                let l = at(x + p, y + p) + at(x, y) - at(x + p, y) - at(x, y + p);
                cands.push((x, y, l as f32 / (p * p) as f32));
            }
        }
    }
    if cands.is_empty() {
        return;
    }
    let mut rng = seed | 1;
    let mut rand = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    // Grown on a canvas a patch wider, cut to size after.
    let (cw, ch) = (canvas.w + p, canvas.h);
    let mut px = vec![NONE; cw * ch];
    let mut col = vec![[0i32; 3]; cw * ch];
    let mut known = vec![false; cw * ch];
    for y in 0..ch {
        for x in 0..from.min(canvas.w) {
            let v = canvas.at(x, y);
            px[y * cw + x] = v;
            if v != NONE {
                col[y * cw + x] = rgb(v);
                known[y * cw + x] = true;
            }
        }
    }
    let step = p - o;
    let mut ys: Vec<usize> = (0..).map(|k| k * step).take_while(|&y| y + p < ch).collect();
    ys.push(ch - p);
    let x_start = from.saturating_sub(o);
    let mut x = x_start;
    // (Where a patch's corner would be near one already taken.)
    let mut used = vec![false; sw * sh];
    while x < canvas.w {
        for &y in &ys {
            // The light wanted here: the guide's mean over the patch.
            let (mut gs, mut gn) = (0f32, 0f32);
            for j in 0..p {
                for i in 0..p {
                    if x + i < canvas.w {
                        let g = guide[(y + j) * canvas.w + x + i];
                        if !g.is_nan() {
                            gs += g;
                            gn += 1.0;
                        }
                    }
                }
            }
            let want = (gn > 0.0).then(|| gs / gn);
            // The cost of a candidate: squared colour difference over the
            // pixels already there, given up once past `limit`.
            // (Over the pixels already there, listed once: their colour,
            // and where in a patch they are.)
            // (In runs along the rows: where in a patch, and how many.)
            let mut pts: Vec<[i16; 4]> = vec![];
            let mut runs: Vec<(usize, usize)> = vec![];
            for j in 0..p {
                let mut last = p;
                for i in 0..p {
                    let r = (y + j) * cw + x + i;
                    if known[r] {
                        match runs.last_mut() {
                            Some(n) if last + 1 == i => n.1 += 1,
                            _ => runs.push((j * sw + i, 1)),
                        }
                        last = i;
                        pts.push(narrow(col[r]));
                    }
                }
            }
            let cost = |(sx, sy): (usize, usize), limit: i64| -> i64 {
                let base = sy * sw + sx;
                let mut c = 0i64;
                let mut pts = &pts[..];
                for &(o, n) in &runs {
                    let (a, rest) = pts.split_at(n);
                    pts = rest;
                    let mut s = 0i32;
                    for (a, b) in a.as_flattened().iter().zip(snarrow[base + o..][..n].as_flattened()) {
                        let d = a - b;
                        s += d as i32 * d as i32;
                    }
                    c += s as i64;
                    if c > limit {
                        return c;
                    }
                }
                c
            };
            let mut near = ROWS;
            let mut scored: Vec<(i64, (usize, usize))> = vec![];
            while scored.is_empty() {
                let mut best = i64::MAX;
                // Up to BUDGET of them, at random.
                // (They are in their rows' order.)
                let rows = cands.partition_point(|c| c.1 + near < y)..cands.partition_point(|c| c.1 <= y + near);
                let mut pool: Vec<&(usize, usize, f32)> = cands[rows].iter().collect();
                if pool.len() > BUDGET {
                    for k in 0..BUDGET {
                        let j = k + (rand() % (pool.len() - k) as u64) as usize;
                        pool.swap(k, j);
                    }
                    pool.truncate(BUDGET);
                }
                for &&(cx, cy, cl) in &pool {
                    let light = want.map_or(0, |w| (light_w * (p * p) as f32 * (cl - w) * (cl - w)) as i64);
                    let again = used[cy * sw + cx];
                    let scale = if again { REUSE } else { 1.0 };
                    let limit = if best == i64::MAX { i64::MAX } else { best + (best as f32 * TOL) as i64 + 1 };
                    if (light as f32 * scale) as i64 > limit {
                        continue;
                    }
                    let c = ((cost((cx, cy), limit) + light) as f32 * scale) as i64;
                    if c <= limit {
                        best = best.min(c);
                        scored.push((c, (cx, cy)));
                    }
                }
                if near > sh {
                    break;
                }
                near *= 2;
            }
            let Some(best) = scored.iter().map(|s| s.0).min() else { continue };
            let good: Vec<(usize, usize)> = scored.iter().filter(|s| s.0 <= best + (best as f32 * TOL) as i64).map(|s| s.1).collect();
            let (sx, sy) = good[(rand() % good.len() as u64) as usize];
            for uy in sy.saturating_sub(NEAR_USED - 1)..(sy + NEAR_USED).min(sh) {
                used[uy * sw..][sx.saturating_sub(NEAR_USED - 1)..(sx + NEAR_USED).min(sw)].fill(true);
            }
            // The seam: through the left overlap top to bottom, and the
            // top overlap left to right, each the cheapest path through
            // the differences; the patch is taken right of and below them.
            let err = |i: usize, j: usize| -> i64 {
                let r = (y + j) * cw + x + i;
                if !known[r] {
                    return 0;
                }
                let (a, b) = (col[r], scol[(sy + j) * sw + sx + i]);
                let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) as i64
            };
            let path = |vertical: bool| -> Vec<usize> {
                // Along the overlap: for each step, the offset across it.
                let e = |a: usize, k: usize| if vertical { err(k, a) } else { err(a, k) };
                let mut acc = vec![vec![0i64; o]; p];
                let mut from_k = vec![vec![0usize; o]; p];
                for a in 0..p {
                    for k in 0..o {
                        let mut m = (0, 0);
                        if a > 0 {
                            m = (acc[a - 1][k], k);
                            if k > 0 && acc[a - 1][k - 1] < m.0 {
                                m = (acc[a - 1][k - 1], k - 1);
                            }
                            if k + 1 < o && acc[a - 1][k + 1] < m.0 {
                                m = (acc[a - 1][k + 1], k + 1);
                            }
                        }
                        acc[a][k] = m.0 + e(a, k);
                        from_k[a][k] = m.1;
                    }
                }
                let mut k = (0..o).min_by_key(|&k| acc[p - 1][k]).unwrap_or(0);
                let mut out = vec![0; p];
                for a in (0..p).rev() {
                    out[a] = k;
                    k = from_k[a][k];
                }
                out
            };
            let left = (0..p).any(|j| (0..o).any(|i| known[(y + j) * cw + x + i]));
            let top = (0..p).any(|i| (0..o).any(|j| known[(y + j) * cw + x + i]));
            let vcut = if left { path(true) } else { vec![0; p] };
            let hcut = if top { path(false) } else { vec![0; p] };
            for j in 0..p {
                for i in 0..p {
                    let r = (y + j) * cw + x + i;
                    // Keep what is there left of or above the seam (and
                    // the picture itself, always).
                    if known[r] && (i < vcut[j] || j < hcut[i] || x + i < from) {
                        continue;
                    }
                    let s = (sy + j) * sw + sx + i;
                    px[r] = src.px[s];
                    col[r] = scol[s];
                    known[r] = true;
                }
            }
        }
        x += step;
    }
    // (And where there was nothing before `from`: filled too.)
    for y in 0..canvas.h {
        for x in 0..canvas.w {
            if x >= from || canvas.px[y * canvas.w + x] == NONE {
                canvas.px[y * canvas.w + x] = px[y * cw + x];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pixel of the filled part comes from the source, the part
    /// before `from` stays as it was, and nothing is left unfilled.
    #[test]
    fn quilt_fills_from_source() {
        let mut seed = 0x9e37_79b9u32;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let palette: Vec<u16> = (0..0x8000).map(|i| (i * 37) as u16 & 0x7fff).collect();
        let mut src = Image::new(120, 90);
        for v in src.px.iter_mut() {
            *v = 0x2300 | (rnd() % 200 + 1) as u16;
        }
        let mut canvas = Image::new(100, 90);
        for y in 0..90 {
            for x in 0..40 {
                canvas.px[y * 100 + x] = src.at(x + 10, y);
            }
        }
        let before = canvas.clone();
        quilt(&src, &mut canvas, 40, &vec![f32::NAN; 100 * 90], &palette, 7, 20, LIGHT);
        for y in 0..90 {
            for x in 0..100 {
                let v = canvas.at(x, y);
                if x < 40 {
                    assert_eq!(v, before.at(x, y));
                    continue;
                } else {
                    assert_ne!(v, NONE, "unfilled at {x},{y}");
                    assert!(src.px.contains(&v));
                }
            }
        }
    }
}
