//! Sprite vectorizing: the outline of a sprite traced as curves, its
//! inside filled from a smooth upscale of the original pixels.
//!
//! Prototype (vector plan step 1). Everything works on straight RGBA so
//! it can run on the pack dumps; palette indexes come later.

use std::path::Path;

pub struct Img {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

impl Img {
    pub fn new(w: u32, h: u32) -> Self {
        Img { w, h, rgba: vec![0; (w * h * 4) as usize] }
    }

    pub fn read(path: &Path) -> Result<Self, String> {
        if path.extension().is_some_and(|e| e == "ppm") {
            // Binary P6, maxval 255.
            let b = std::fs::read(path).map_err(|e| e.to_string())?;
            let mut f = Vec::new();
            let mut i = 0;
            while f.len() < 4 {
                while b[i].is_ascii_whitespace() {
                    i += 1;
                }
                let s = i;
                while !b[i].is_ascii_whitespace() {
                    i += 1;
                }
                f.push(String::from_utf8_lossy(&b[s..i]).to_string());
            }
            let (w, h): (u32, u32) = (f[1].parse().unwrap(), f[2].parse().unwrap());
            let px = &b[i + 1..];
            let rgba = px.chunks_exact(3).take((w * h) as usize).flat_map(|c| [c[0], c[1], c[2], 255]).collect();
            return Ok(Img { w, h, rgba });
        }
        let f = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut d = png::Decoder::new(std::io::BufReader::new(f));
        d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut r = d.read_info().map_err(|e| e.to_string())?;
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
        let n = (info.width * info.height) as usize;
        let rgba = match info.color_type {
            png::ColorType::Rgba => buf[..n * 4].to_vec(),
            png::ColorType::GrayscaleAlpha => buf[..n * 2].chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
            t => return Err(format!("colour type {t:?}")),
        };
        Ok(Img { w: info.width, h: info.height, rgba })
    }

    pub fn write(&self, path: &Path) -> Result<(), String> {
        let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
        let mut e = png::Encoder::new(std::io::BufWriter::new(f), self.w, self.h);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut wr = e.write_header().map_err(|e| e.to_string())?;
        wr.write_image_data(&self.rgba).map_err(|e| e.to_string())
    }

    pub fn alpha(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            0
        } else {
            self.rgba[((y as u32 * self.w + x as u32) * 4 + 3) as usize]
        }
    }

    pub fn inside(&self, x: i32, y: i32) -> bool {
        self.alpha(x, y) >= 128
    }

    /// Nearest-neighbour upscale.
    pub fn nearest(&self, k: u32) -> Img {
        let mut o = Img::new(self.w * k, self.h * k);
        for y in 0..o.h {
            for x in 0..o.w {
                let s = (((y / k) * self.w + x / k) * 4) as usize;
                let d = ((y * o.w + x) * 4) as usize;
                o.rgba[d..d + 4].copy_from_slice(&self.rgba[s..s + 4]);
            }
        }
        o
    }

    /// Side by side, each over a flat background.
    pub fn row(list: &[&Img], bg: [u8; 3], gap: u32) -> Img {
        let w = list.iter().map(|i| i.w).sum::<u32>() + gap * (list.len() as u32 + 1);
        let h = list.iter().map(|i| i.h).max().unwrap_or(0) + gap * 2;
        let mut o = Img::new(w, h);
        for p in o.rgba.chunks_exact_mut(4) {
            p.copy_from_slice(&[bg[0], bg[1], bg[2], 255]);
        }
        let mut ox = gap;
        for i in list {
            for y in 0..i.h {
                for x in 0..i.w {
                    let s = ((y * i.w + x) * 4) as usize;
                    let d = (((y + gap) * w + x + ox) * 4) as usize;
                    let a = i.rgba[s + 3] as u32;
                    for c in 0..3 {
                        o.rgba[d + c] = ((i.rgba[s + c] as u32 * a + o.rgba[d + c] as u32 * (255 - a)) / 255) as u8;
                    }
                }
            }
            ox += i.w + gap;
        }
        o
    }
}

pub type P = (f64, f64);

/// Closed outlines along pixel edges, inside pixels on the right of travel
/// (clockwise on screen for outer edges, the other way round for holes).
/// Pixels touching only at a corner are joined (8-connected inside).
pub fn trace(img: &Img) -> Vec<Vec<(i32, i32)>> {
    use std::collections::HashMap;
    // Directed unit edges keyed by start vertex.
    let mut out: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
    let mut count = 0usize;
    for y in 0..img.h as i32 {
        for x in 0..img.w as i32 {
            if !img.inside(x, y) {
                continue;
            }
            let mut add = |a: (i32, i32), b: (i32, i32)| {
                out.entry(a).or_default().push(b);
                count += 1;
            };
            if !img.inside(x, y - 1) {
                add((x, y), (x + 1, y));
            }
            if !img.inside(x + 1, y) {
                add((x + 1, y), (x + 1, y + 1));
            }
            if !img.inside(x, y + 1) {
                add((x + 1, y + 1), (x, y + 1));
            }
            if !img.inside(x - 1, y) {
                add((x, y + 1), (x, y));
            }
        }
    }
    let mut loops = Vec::new();
    let mut starts: Vec<(i32, i32)> = out.keys().copied().collect();
    starts.sort();
    for s in starts {
        while let Some(next) = out.get_mut(&s).and_then(|v| v.pop()) {
            let mut lp = vec![s];
            let mut prev = s;
            let mut cur = next;
            while cur != s {
                lp.push(cur);
                let d1 = (cur.0 - prev.0, cur.1 - prev.1);
                let v = out.get_mut(&cur).expect("open outline");
                // Two ways on: take the left turn (joins diagonal pixels).
                let i = if v.len() > 1 {
                    v.iter()
                        .position(|n| {
                            let d2 = (n.0 - cur.0, n.1 - cur.1);
                            d1.0 * d2.1 - d1.1 * d2.0 < 0
                        })
                        .unwrap_or(0)
                } else {
                    0
                };
                let n = v.swap_remove(i);
                prev = cur;
                cur = n;
            }
            loops.push(lp);
        }
    }
    loops
}

fn dist_line(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = (dx * dx + dy * dy).sqrt();
    if l < 1e-9 {
        return ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2)).sqrt();
    }
    ((p.0 - a.0) * dy - (p.1 - a.1) * dx).abs() / l
}

/// Straight polygon through the edge midpoints of a pixel outline: each
/// side keeps every midpoint it skips within `tol`.
pub fn polygon(lp: &[(i32, i32)], tol: f64) -> Vec<P> {
    polygon_in(lp, tol, None)
}

/// Which border line of a `w` x `h` picture `p` lies on (0: none).
pub fn border_of(p: P, size: Option<(u32, u32)>) -> u8 {
    let Some((w, h)) = size else { return 0 };
    let e = 1e-6;
    if p.0.abs() < e {
        1
    } else if p.1.abs() < e {
        2
    } else if (p.0 - w as f64).abs() < e {
        3
    } else if (p.1 - h as f64).abs() < e {
        4
    } else {
        0
    }
}

/// polygon(), where the outline runs along the border of a picture of
/// `size`: sides there stay on it (no side mixes border and inside
/// midpoints), so pictures that meet (background tiles, a fighter's
/// parts) meet without a gap.
pub fn polygon_in(lp: &[(i32, i32)], tol: f64, size: Option<(u32, u32)>) -> Vec<P> {
    const MAX_SIDE: usize = 48;
    let n = lp.len();
    let m: Vec<P> = (0..n)
        .map(|i| {
            let a = lp[i];
            let b = lp[(i + 1) % n];
            ((a.0 + b.0) as f64 / 2.0, (a.1 + b.1) as f64 / 2.0)
        })
        .collect();
    if n < 8 {
        return m;
    }
    // reach[i]: how many midpoints the side from i can span.
    let reach: Vec<usize> = (0..n)
        .map(|i| {
            let mut best = 1;
            let bi = border_of(m[i], size);
            // Capped: a long straight run just gets collinear sides.
            for len in 2..n.min(MAX_SIDE) {
                let b = m[(i + len) % n];
                // On a border: every point on it. Inside: no point between on one.
                let mid = border_of(m[(i + len - 1) % n], size);
                if (bi != 0 && (mid != bi || border_of(b, size) != bi)) || (bi == 0 && mid != 0) {
                    break;
                }
                if (1..len).all(|k| dist_line(m[(i + k) % n], m[i], b) <= tol) {
                    best = len;
                } else {
                    break;
                }
            }
            best
        })
        .collect();
    // Greedy from a few starts, keep the one with fewest sides.
    let mut best: Option<Vec<usize>> = None;
    let tries = n.min(24);
    for t in 0..tries {
        let s = t * n / tries;
        let mut v = vec![s];
        let mut walked = 0;
        let mut i = s;
        loop {
            let r = reach[i];
            if walked + r >= n {
                break;
            }
            walked += r;
            i = (i + r) % n;
            v.push(i);
        }
        if best.as_ref().is_none_or(|b| v.len() < b.len()) {
            best = Some(v);
        }
    }
    best.unwrap().into_iter().map(|i| m[i]).collect()
}

/// A polygon made curves: each vertex becomes a quadratic between the
/// midpoints of its sides, unless it turns more than `corner_deg`.
/// Returned flattened.
pub fn curves(poly: &[P], corner_deg: f64, steps: usize) -> Vec<P> {
    curves_in(poly, corner_deg, steps, None)
}

/// curves(), vertices on the border of a picture of `size` kept as corners.
pub fn curves_in(poly: &[P], corner_deg: f64, steps: usize, size: Option<(u32, u32)>) -> Vec<P> {
    let n = poly.len();
    if n < 3 {
        return poly.to_vec();
    }
    let mid = |a: P, b: P| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let cos_lim = corner_deg.to_radians().cos();
    let mut out = Vec::new();
    for i in 0..n {
        let p0 = poly[(i + n - 1) % n];
        let p1 = poly[i];
        let p2 = poly[(i + 1) % n];
        let a = mid(p0, p1);
        let b = mid(p1, p2);
        let (ux, uy) = (p1.0 - p0.0, p1.1 - p0.1);
        let (vx, vy) = (p2.0 - p1.0, p2.1 - p1.1);
        let cos = (ux * vx + uy * vy) / ((ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt()).max(1e-9);
        let on = border_of(p1, size);
        if cos < cos_lim || (on != 0 && (border_of(p0, size) != on || border_of(p2, size) != on)) {
            out.push(a);
            out.push(p1);
        } else {
            for s in 0..steps {
                let t = s as f64 / steps as f64;
                let u = 1.0 - t;
                out.push((u * u * a.0 + 2.0 * u * t * p1.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * p1.1 + t * t * b.1));
            }
        }
    }
    out
}

/// Coverage (0..255) of closed polylines, even-odd, at `k` output pixels
/// per source pixel, `ss`x`ss` samples a pixel.
pub fn fill(loops: &[Vec<P>], w: u32, h: u32, k: u32, ss: u32) -> Vec<u8> {
    let (ow, oh) = (w * k, h * k);
    let mut acc = vec![0u32; (ow * oh) as usize];
    let mut xs: Vec<f64> = Vec::new();
    let kf = k as f64;
    for oy in 0..oh {
        for sy in 0..ss {
            let y = (oy as f64 + (sy as f64 + 0.5) / ss as f64) / kf;
            xs.clear();
            for lp in loops {
                let n = lp.len();
                for i in 0..n {
                    let a = lp[i];
                    let b = lp[(i + 1) % n];
                    if (a.1 <= y) != (b.1 <= y) {
                        xs.push(a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
                    }
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for pair in xs.chunks_exact(2) {
                // Sample columns whose centre lies in [x0, x1).
                let x0 = pair[0] * kf * ss as f64 - 0.5;
                let x1 = pair[1] * kf * ss as f64 - 0.5;
                let c0 = x0.ceil().max(0.0) as i64;
                let c1 = (x1.ceil() as i64).min((ow * ss) as i64);
                for c in c0..c1 {
                    acc[(oy * ow) as usize + (c as u32 / ss) as usize] += 1;
                }
            }
        }
    }
    let full = ss * ss;
    acc.iter().map(|&v| (v * 255 / full) as u8).collect()
}

/// Colours spread outward into transparent pixels, `rings` deep, so
/// smoothing at the edge does not pull in black.
pub fn bleed(img: &Img, rings: u32) -> Vec<[f32; 3]> {
    let (w, h) = (img.w as i32, img.h as i32);
    let mut col: Vec<Option<[f32; 3]>> = (0..(w * h) as usize)
        .map(|i| {
            let p = &img.rgba[i * 4..i * 4 + 4];
            (p[3] >= 128).then(|| [p[0] as f32, p[1] as f32, p[2] as f32])
        })
        .collect();
    for _ in 0..rings {
        let prev = col.clone();
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if prev[i].is_some() {
                    continue;
                }
                let mut s = [0f32; 3];
                let mut n = 0.0;
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    if let Some(c) = prev[(ny * w + nx) as usize] {
                        for j in 0..3 {
                            s[j] += c[j];
                        }
                        n += 1.0;
                    }
                }
                if n > 0.0 {
                    col[i] = Some([s[0] / n, s[1] / n, s[2] / n]);
                }
            }
        }
    }
    col.into_iter().map(|c| c.unwrap_or([0.0; 3])).collect()
}

fn catmull(t: f32) -> [f32; 4] {
    let t2 = t * t;
    let t3 = t2 * t;
    [
        -0.5 * t3 + t2 - 0.5 * t,
        1.5 * t3 - 2.5 * t2 + 1.0,
        -1.5 * t3 + 2.0 * t2 + 0.5 * t,
        0.5 * t3 - 0.5 * t2,
    ]
}

/// Catmull-Rom upscale of a float picture (`ch` channels), edges clamped.
pub fn bicubic(src: &[f32], w: u32, h: u32, ch: usize, k: u32) -> Vec<f32> {
    let (ow, oh) = (w * k, h * k);
    let mut out = vec![0f32; (ow * oh) as usize * ch];
    let at = |x: i32, y: i32, c: usize| {
        let x = x.clamp(0, w as i32 - 1) as u32;
        let y = y.clamp(0, h as i32 - 1) as u32;
        src[(y * w + x) as usize * ch + c]
    };
    for oy in 0..oh {
        let sy = (oy as f32 + 0.5) / k as f32 - 0.5;
        let y0 = sy.floor();
        let wy = catmull(sy - y0);
        for ox in 0..ow {
            let sx = (ox as f32 + 0.5) / k as f32 - 0.5;
            let x0 = sx.floor();
            let wx = catmull(sx - x0);
            for c in 0..ch {
                let mut v = 0.0;
                for j in 0..4 {
                    let mut r = 0.0;
                    for i in 0..4 {
                        r += wx[i] * at(x0 as i32 - 1 + i as i32, y0 as i32 - 1 + j as i32, c);
                    }
                    v += wy[j] * r;
                }
                out[(oy * ow + ox) as usize * ch + c] = v;
            }
        }
    }
    out
}

/// The smooth inside: bled colours upscaled.
pub fn interior(img: &Img, k: u32) -> Vec<f32> {
    let flat: Vec<f32> = bleed(img, 3).into_iter().flatten().collect();
    bicubic(&flat, img.w, img.h, 3, k)
}

pub fn combine(rgb: &[f32], alpha: &[u8], w: u32, h: u32) -> Img {
    let mut o = Img::new(w, h);
    for i in 0..(w * h) as usize {
        for c in 0..3 {
            o.rgba[i * 4 + c] = rgb[i * 3 + c].round().clamp(0.0, 255.0) as u8;
        }
        o.rgba[i * 4 + 3] = alpha[i];
    }
    o
}

/// Hybrid: traced curve outline over the smooth inside.
pub fn hybrid(img: &Img, k: u32, tol: f64, corner_deg: f64) -> (Img, Vec<Vec<P>>) {
    let loops: Vec<Vec<P>> = trace(img).iter().map(|l| curves(&polygon(l, tol), corner_deg, 8)).collect();
    let a = fill(&loops, img.w, img.h, k, 4);
    (combine(&interior(img, k), &a, img.w * k, img.h * k), loops)
}

/// For comparison: the outline as the 0.5 level of bicubic alpha.
pub fn alpha_level(img: &Img, k: u32) -> Img {
    let ss = 4u32;
    let al: Vec<f32> = img.rgba.chunks_exact(4).map(|p| if p[3] >= 128 { 1.0 } else { 0.0 }).collect();
    let big = bicubic(&al, img.w, img.h, 1, k * ss);
    let (ow, oh) = (img.w * k, img.h * k);
    let bw = ow * ss;
    let mut a = vec![0u8; (ow * oh) as usize];
    for y in 0..oh {
        for x in 0..ow {
            let mut n = 0;
            for j in 0..ss {
                for i in 0..ss {
                    if big[((y * ss + j) * bw + x * ss + i) as usize] >= 0.5 {
                        n += 1;
                    }
                }
            }
            a[(y * ow + x) as usize] = (n * 255 / (ss * ss)) as u8;
        }
    }
    combine(&interior(img, k), &a, ow, oh)
}

/// Outlines as an SVG path (for looking at).
pub fn svg(loops: &[Vec<P>], w: u32, h: u32) -> String {
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{}\" height=\"{}\"><path fill-rule=\"evenodd\" fill=\"#000\" d=\"", w * 4, h * 4);
    for lp in loops {
        for (i, p) in lp.iter().enumerate() {
            s += &format!("{}{:.2} {:.2} ", if i == 0 { "M" } else { "L" }, p.0, p.1);
        }
        s += "Z ";
    }
    s + "\"/></svg>\n"
}

/// Directional cubic convolution (Zhou, Shen, Zeng 2012) 2x: new pixels
/// are interpolated along the direction with the smaller gradient, so
/// diagonal edges inside the sprite stay straight. `src` is RGB. Output
/// index g sits at source position g/2.
pub fn dcci2(src: &[f32], w: u32, h: u32) -> Vec<f32> {
    const PAD: i32 = 3;
    const EDGE_SUM: f32 = 600.0;
    const DIR_RATIO: f32 = 2.5;
    let (pw, ph) = (w as i32 + 2 * PAD, h as i32 + 2 * PAD);
    let (gw, gh) = (pw * 2 - 1, ph * 2 - 1);
    let mut g = vec![0f32; (gw * gh) as usize * 3];
    for y in 0..ph {
        for x in 0..pw {
            let sx = (x - PAD).clamp(0, w as i32 - 1);
            let sy = (y - PAD).clamp(0, h as i32 - 1);
            let s = (sy * w as i32 + sx) as usize * 3;
            let d = ((y * 2) * gw + x * 2) as usize * 3;
            g[d..d + 3].copy_from_slice(&src[s..s + 3]);
        }
    }
    let lumas = |g: &[f32]| -> Vec<f32> { g.chunks_exact(3).map(|p| 0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]).collect() };
    let luma = |l: &[f32], x: i32, y: i32| l[(y.clamp(0, gh - 1) * gw + x.clamp(0, gw - 1)) as usize];
    let mut lt = lumas(&g);
    let px = |g: &[f32], x: i32, y: i32| {
        let x = x.clamp(0, gw - 1);
        let y = y.clamp(0, gh - 1);
        let i = (y * gw + x) as usize * 3;
        [g[i], g[i + 1], g[i + 2]]
    };
    let cubic = |a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3]| {
        let mut o = [0f32; 3];
        for j in 0..3 {
            o[j] = (-a[j] + 9.0 * b[j] + 9.0 * c[j] - d[j]) / 16.0;
        }
        o
    };
    let blend = |pa: [f32; 3], da: f32, pb: [f32; 3], db: f32| {
        // pa runs along the direction whose gradient is da.
        // Only a strong edge that runs one way picks a side; grain is
        // blended (picking there paints worms).
        let strong = da.max(db) > EDGE_SUM;
        if strong && (1.0 + da) / (1.0 + db) > DIR_RATIO {
            pb
        } else if strong && (1.0 + db) / (1.0 + da) > DIR_RATIO {
            pa
        } else {
            let wa = 1.0 / (1.0 + (da / EDGE_SUM).powi(2));
            let wb = 1.0 / (1.0 + (db / EDGE_SUM).powi(2));
            let mut o = [0f32; 3];
            for j in 0..3 {
                o[j] = (wa * pa[j] + wb * pb[j]) / (wa + wb);
            }
            o
        }
    };
    // Step 1: centres of four originals (odd, odd).
    let mut fill: Vec<(usize, [f32; 3])> = Vec::new();
    for y in (1..gh - 1).step_by(2) {
        for x in (1..gw - 1).step_by(2) {
            // Originals at x-3, x-1, x+1, x+3 (likewise y).
            let mut d45 = 0.0; // along up-right
            let mut d135 = 0.0; // along down-right
            for j in [-3, -1, 1, 3] {
                for i in [-3, -1, 1] {
                    if j > -3 {
                        d45 += (luma(&lt, x + i, y + j) - luma(&lt, x + i + 2, y + j - 2)).abs();
                    }
                    if j < 3 {
                        d135 += (luma(&lt, x + i, y + j) - luma(&lt, x + i + 2, y + j + 2)).abs();
                    }
                }
            }
            let p45 = cubic(px(&g, x - 3, y + 3), px(&g, x - 1, y + 1), px(&g, x + 1, y - 1), px(&g, x + 3, y - 3));
            let p135 = cubic(px(&g, x - 3, y - 3), px(&g, x - 1, y - 1), px(&g, x + 1, y + 1), px(&g, x + 3, y + 3));
            fill.push(((y * gw + x) as usize, blend(p45, d45, p135, d135)));
        }
    }
    for (i, c) in fill.drain(..) {
        g[i * 3..i * 3 + 3].copy_from_slice(&c);
    }
    lt = lumas(&g);
    // Step 2: the rest; neighbours at distance 1 and 3 along the axes are filled.
    for y in 0..gh {
        for x in 0..gw {
            if (x + y) % 2 == 0 {
                continue;
            }
            let mut dh = 0.0;
            let mut dv = 0.0;
            for (oa, ob) in [(-3, -1), (-1, 1), (1, 3)] {
                for r in [-2, 0, 2] {
                    dh += (luma(&lt, x + oa, y + r) - luma(&lt, x + ob, y + r)).abs();
                    dv += (luma(&lt, x + r, y + oa) - luma(&lt, x + r, y + ob)).abs();
                }
            }
            for (oa, ob) in [(-2, 0), (0, 2)] {
                for r in [-1, 1] {
                    dh += (luma(&lt, x + oa, y + r) - luma(&lt, x + ob, y + r)).abs();
                    dv += (luma(&lt, x + r, y + oa) - luma(&lt, x + r, y + ob)).abs();
                }
            }
            let ph_ = cubic(px(&g, x - 3, y), px(&g, x - 1, y), px(&g, x + 1, y), px(&g, x + 3, y));
            let pv = cubic(px(&g, x, y - 3), px(&g, x, y - 1), px(&g, x, y + 1), px(&g, x, y + 3));
            fill.push(((y * gw + x) as usize, blend(ph_, dh, pv, dv)));
        }
    }
    for (i, c) in fill.drain(..) {
        g[i * 3..i * 3 + 3].copy_from_slice(&c);
    }
    // Crop the padding: keep g from 2*PAD, size 2w x 2h (last column/row
    // reaches the padding, which is filled).
    let (ow, oh) = (w as i32 * 2, h as i32 * 2);
    let mut o = vec![0f32; (ow * oh) as usize * 3];
    for y in 0..oh {
        for x in 0..ow {
            let s = ((y + 2 * PAD) * gw + x + 2 * PAD) as usize * 3;
            let d = (y * ow + x) as usize * 3;
            o[d..d + 3].copy_from_slice(&g[s..s + 3]);
        }
    }
    o
}

/// The inside at 4x by two DCCI passes. Output pixel o lands on DCCI index
/// o - 1.5; taken as o - 1 (1/8 source pixel off).
pub fn interior_dcci4(img: &Img) -> Vec<f32> {
    let flat: Vec<f32> = bleed(img, 3).into_iter().flatten().collect();
    let a = dcci2(&flat, img.w, img.h);
    let b = dcci2(&a, img.w * 2, img.h * 2);
    let (bw, bh) = (img.w as i32 * 4, img.h as i32 * 4);
    let mut o = vec![0f32; (bw * bh) as usize * 3];
    for y in 0..bh {
        for x in 0..bw {
            let s = ((y - 1).max(0) * bw + (x - 1).max(0)) as usize * 3;
            let d = (y * bw + x) as usize * 3;
            o[d..d + 3].copy_from_slice(&b[s..s + 3]);
        }
    }
    o
}

pub fn hybrid_dcci(img: &Img, loops: &[Vec<P>]) -> Img {
    let a = fill(loops, img.w, img.h, 4, 4);
    combine(&interior_dcci4(img), &a, img.w * 4, img.h * 4)
}

/// One HD texel as palette indexes: colour = mix(pal[a], pal[b], t/15),
/// coverage `cov`/31. Fits the 32-bit atlas texel with 7 palette bits.
#[derive(Clone, Copy, Default)]
pub struct Texel {
    pub a: u16,
    pub b: u16,
    pub t: u8,
    pub cov: u8,
}

/// Encodes a k-times picture (`rgb` floats, coverage 0..255) against the
/// source's indexes `idx` (w x h, `None` transparent) and palette `pal`:
/// each texel picks the pair of indexes found in its 4x4 source
/// neighbourhood whose mix comes nearest.
pub fn encode(rgb: &[f32], cov: &[u8], idx: &[Option<u16>], pal: &[[f32; 3]], w: u32, h: u32, k: u32) -> Vec<Texel> {
    let (ow, oh) = (w * k, h * k);
    let mut out = vec![Texel::default(); (ow * oh) as usize];
    let mut cand: Vec<u16> = Vec::with_capacity(16);
    for oy in 0..oh {
        for ox in 0..ow {
            let o = (oy * ow + ox) as usize;
            let c5 = ((cov[o] as u32 * 31 + 127) / 255) as u8;
            if c5 == 0 {
                continue;
            }
            let sx = ((ox as f32 + 0.5) / k as f32 - 0.5).floor() as i32;
            let sy = ((oy as f32 + 0.5) / k as f32 - 0.5).floor() as i32;
            cand.clear();
            for j in -1..3 {
                for i in -1..3 {
                    let (x, y) = (sx + i, sy + j);
                    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                        continue;
                    }
                    if let Some(v) = idx[(y as u32 * w + x as u32) as usize] {
                        if !cand.contains(&v) {
                            cand.push(v);
                        }
                    }
                }
            }
            if cand.is_empty() {
                // Coverage reaching past every opaque neighbour: nearest overall.
                cand.extend(0..pal.len() as u16);
            }
            let c = [rgb[o * 3], rgb[o * 3 + 1], rgb[o * 3 + 2]];
            let err = |p: [f32; 3]| 2.0 * (p[0] - c[0]).powi(2) + 4.0 * (p[1] - c[1]).powi(2) + 3.0 * (p[2] - c[2]).powi(2);
            let mut best = (f32::MAX, Texel::default());
            for (n, &a) in cand.iter().enumerate() {
                for &b in &cand[n..] {
                    let (pa, pb) = (pal[a as usize], pal[b as usize]);
                    // Best t by projection, rounded to 1/15.
                    let d = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
                    let dd = 2.0 * d[0] * d[0] + 4.0 * d[1] * d[1] + 3.0 * d[2] * d[2];
                    let t = if dd > 0.0 {
                        ((2.0 * d[0] * (c[0] - pa[0]) + 4.0 * d[1] * (c[1] - pa[1]) + 3.0 * d[2] * (c[2] - pa[2])) / dd).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let t = (t * 15.0).round();
                    let f = t / 15.0;
                    let e = err([pa[0] + d[0] * f, pa[1] + d[1] * f, pa[2] + d[2] * f]);
                    if e < best.0 {
                        best = (e, Texel { a, b, t: t as u8, cov: c5 });
                    }
                }
            }
            out[o] = best.1;
        }
    }
    out
}

/// encode(), the pair data built once per source cell (same result).
pub fn encode_fast(rgb: &[f32], cov: &[u8], idx: &[Option<u16>], pal: &[[f32; 3]], w: u32, h: u32, k: u32) -> Vec<Texel> {
    let (ow, oh) = (w * k, h * k);
    let mut out = vec![Texel::default(); (ow * oh) as usize];
    let cell = |o: u32| ((o as f32 + 0.5) / k as f32 - 0.5).floor() as i32;
    let cands_at = |sx: i32, sy: i32| -> Vec<(u16, [f32; 3])> {
        let mut cand: Vec<u16> = Vec::with_capacity(16);
        for j in -1..3 {
            for i in -1..3 {
                let (x, y) = (sx + i, sy + j);
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                if let Some(v) = idx[(y as u32 * w + x as u32) as usize] {
                    if !cand.contains(&v) {
                        cand.push(v);
                    }
                }
            }
        }
        if cand.is_empty() {
            cand.extend(0..pal.len() as u16);
        }
        cand.iter().map(|&i| (i, pal[i as usize])).collect()
    };
    let mut row_cells: Vec<Option<()>> = Vec::new();
    let mut cands: Vec<Vec<(u16, [f32; 3])>> = Vec::new();
    const NEAR: usize = 2;
    let near = |cd: &[(u16, [f32; 3])], c: [f32; 3]| -> [u16; NEAR] {
        let mut top = [(f32::MAX, u16::MAX); NEAR];
        for &(i, p) in cd {
            let e = 2.0 * (p[0] - c[0]).powi(2) + 4.0 * (p[1] - c[1]).powi(2) + 3.0 * (p[2] - c[2]).powi(2);
            if e < top[NEAR - 1].0 {
                top[NEAR - 1] = (e, i);
                top.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            }
        }
        top.map(|t| t.1)
    };
    let mut row_sy = i32::MIN;
    for oy in 0..oh {
        let sy = cell(oy);
        if sy != row_sy {
            row_sy = sy;
            row_cells.clear();
            row_cells.resize_with(w as usize + 2, || None);
            cands.clear();
            cands.resize_with(w as usize + 2, Vec::new);
        }
        for ox in 0..ow {
            let o = (oy * ow + ox) as usize;
            let c5 = ((cov[o] as u32 * 31 + 127) / 255) as u8;
            if c5 == 0 {
                continue;
            }
            let sx = cell(ox);
            if row_cells[(sx + 1) as usize].is_none() {
                cands[(sx + 1) as usize] = cands_at(sx, sy);
                row_cells[(sx + 1) as usize] = Some(());
            }
            let c = [rgb[o * 3], rgb[o * 3 + 1], rgb[o * 3 + 2]];
            let mut best = (f32::MAX, Texel::default());
            // Pairs with an end among the NEAR nearest candidates.
            let cd = &cands[(sx + 1) as usize];
            let ends = near(cd, c);
            'scan: for &a in ends.iter().filter(|&&a| a != u16::MAX) {
                let pa = pal[a as usize];
                let e0 = [c[0] - pa[0], c[1] - pa[1], c[2] - pa[2]];
                for &(b, pb) in cd {
                    let d = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
                    let dd = 2.0 * d[0] * d[0] + 4.0 * d[1] * d[1] + 3.0 * d[2] * d[2];
                    let t = if dd > 0.0 { ((2.0 * d[0] * e0[0] + 4.0 * d[1] * e0[1] + 3.0 * d[2] * e0[2]) / dd).clamp(0.0, 1.0) } else { 0.0 };
                    let t = (t * 15.0).round();
                    let f = t / 15.0;
                    let r = [e0[0] - d[0] * f, e0[1] - d[1] * f, e0[2] - d[2] * f];
                    let e = 2.0 * r[0] * r[0] + 4.0 * r[1] * r[1] + 3.0 * r[2] * r[2];
                    if e < best.0 {
                        best = (e, Texel { a, b, t: t as u8, cov: c5 });
                        if e < 0.25 {
                            break 'scan;
                        }
                    }
                }
            }
            out[o] = best.1;
        }
    }
    out
}

pub fn decode(tx: &[Texel], pal: &[[f32; 3]], w: u32, h: u32) -> Img {
    let mut o = Img::new(w, h);
    for (i, t) in tx.iter().enumerate() {
        let f = t.t as f32 / 15.0;
        for c in 0..3 {
            let v = pal[t.a as usize][c] * (1.0 - f) + pal[t.b as usize][c] * f;
            o.rgba[i * 4 + c] = v.round() as u8;
        }
        o.rgba[i * 4 + 3] = ((t.cov as u32 * 255) / 31) as u8;
    }
    o
}

/// A dump's colours as a palette (the sprite is indexed, so exact).
pub fn indexed(img: &Img) -> (Vec<Option<u16>>, Vec<[f32; 3]>) {
    let mut pal: Vec<[u8; 3]> = Vec::new();
    let idx = img
        .rgba
        .chunks_exact(4)
        .map(|p| {
            if p[3] < 128 {
                return None;
            }
            let c = [p[0], p[1], p[2]];
            let i = pal.iter().position(|q| *q == c).unwrap_or_else(|| {
                pal.push(c);
                pal.len() - 1
            });
            Some(i as u16)
        })
        .collect();
    (idx, pal.into_iter().map(|c| c.map(|v| v as f32)).collect())
}

pub fn psnr(a: &Img, b: &Img) -> f64 {
    let mut s = 0.0;
    let mut n = 0.0;
    for (p, q) in a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)) {
        if p[3] == 0 && q[3] == 0 {
            continue;
        }
        for c in 0..3 {
            s += ((p[c] as f64 * p[3] as f64 - q[c] as f64 * q[3] as f64) / 255.0).powi(2);
            n += 1.0;
        }
    }
    10.0 * (255.0f64 * 255.0 / (s / n)).log10()
}

/// How noisy the outline is around each source pixel, 0 (clean edge or no
/// edge) to 1 (dither): inside/outside changes between neighbours in a
/// 5x5 window. A straight or curved edge crosses about 5 of them.
pub fn roughness(img: &Img, lo: f32, hi: f32) -> Vec<f32> {
    let (w, h) = (img.w as i32, img.h as i32);
    // t[y][x]: changes to the right of and below pixel (x, y).
    let mut t = vec![0u8; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let i = img.inside(x, y);
            t[(y * w + x) as usize] = (i != img.inside(x + 1, y)) as u8 + (i != img.inside(x, y + 1)) as u8;
        }
    }
    let mut out = vec![0f32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let mut n = 0u32;
            for j in (y - 2).max(0)..(y + 3).min(h) {
                for i in (x - 2).max(0)..(x + 3).min(w) {
                    n += t[(j * w + i) as usize] as u32;
                }
            }
            let v = ((n as f32 - lo) / (hi - lo)).clamp(0.0, 1.0);
            out[(y * w + x) as usize] = v * v * (3.0 - 2.0 * v);
        }
    }
    out
}

/// Alpha blurred (3x3 binomial, twice): dither read as how see-through it is.
pub fn soft_alpha(img: &Img) -> Vec<f32> {
    let (w, h) = (img.w as i32, img.h as i32);
    let mut a: Vec<f32> = (0..w * h).map(|i| img.inside(i % w, i / w) as u8 as f32).collect();
    for _ in 0..2 {
        let at = |a: &[f32], x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { 0.0 } else { a[(y * w + x) as usize] };
        let mut b = vec![0f32; a.len()];
        for y in 0..h {
            for x in 0..w {
                let mut s = 0.0;
                for (j, wj) in [(-1, 1.0), (0, 2.0), (1, 1.0)] {
                    for (i, wi) in [(-1, 1.0), (0, 2.0), (1, 1.0)] {
                        s += wj * wi * at(&a, x + i, y + j);
                    }
                }
                b[(y * w + x) as usize] = s / 16.0;
            }
        }
        a = b;
    }
    a
}

/// fill() with an active edge list (same samples, same result).
pub fn fill_fast(loops: &[Vec<P>], w: u32, h: u32, k: u32, ss: u32) -> Vec<u8> {
    let (ow, oh) = (w * k, h * k);
    let kf = k as f64;
    // (y0, y1, x at y0, dx/dy), y0 < y1; a sample row y counts an edge when
    // y0 <= y < y1 (the same rule as fill()'s (a.1 <= y) != (b.1 <= y)).
    let mut edges: Vec<(f64, f64, f64, f64)> = Vec::new();
    for lp in loops {
        let n = lp.len();
        for i in 0..n {
            let (a, b) = (lp[i], lp[(i + 1) % n]);
            if a.1 == b.1 {
                continue;
            }
            let (p, q) = if a.1 < b.1 { (a, b) } else { (b, a) };
            edges.push((p.1, q.1, p.0, (q.0 - p.0) / (q.1 - p.1)));
        }
    }
    edges.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut acc = vec![0u32; (ow * oh) as usize];
    let mut active: Vec<usize> = Vec::new();
    let mut next = 0;
    let mut xs: Vec<f64> = Vec::new();
    let cols = (ow * ss) as i64;
    let xscale = kf * ss as f64;
    for oy in 0..oh {
        let row = &mut acc[(oy * ow) as usize..((oy + 1) * ow) as usize];
        for sy in 0..ss {
            let y = (oy as f64 + (sy as f64 + 0.5) / ss as f64) / kf;
            while next < edges.len() && edges[next].0 <= y {
                active.push(next);
                next += 1;
            }
            active.retain(|&e| edges[e].1 > y);
            xs.clear();
            for &e in &active {
                let (y0, _, x0, d) = edges[e];
                xs.push(x0 + (y - y0) * d);
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for pair in xs.chunks_exact(2) {
                let c0 = (pair[0] * xscale - 0.5).ceil().max(0.0) as i64;
                let c1 = ((pair[1] * xscale - 0.5).ceil() as i64).min(cols);
                if c1 <= c0 {
                    continue;
                }
                // Whole output pixels in the middle at once.
                let (p0, p1) = (c0 / ss as i64, (c1 - 1) / ss as i64);
                if p0 == p1 {
                    row[p0 as usize] += (c1 - c0) as u32;
                } else {
                    row[p0 as usize] += (ss as i64 * (p0 + 1) - c0) as u32;
                    for p in p0 + 1..p1 {
                        row[p as usize] += ss;
                    }
                    row[p1 as usize] += (c1 - ss as i64 * p1) as u32;
                }
            }
        }
    }
    let full = ss * ss;
    acc.iter().map(|&v| (v * 255 / full) as u8).collect()
}

/// Bilinear upscale of one channel, pixel centres aligned like bicubic().
pub fn bilinear1(src: &[f32], w: u32, h: u32, k: u32) -> Vec<f32> {
    let (ow, oh) = (w * k, h * k);
    let mut o = vec![0f32; (ow * oh) as usize];
    let at = |x: i32, y: i32| src[(y.clamp(0, h as i32 - 1) as u32 * w + x.clamp(0, w as i32 - 1) as u32) as usize];
    for oy in 0..oh {
        let sy = (oy as f32 + 0.5) / k as f32 - 0.5;
        let y0 = sy.floor();
        let fy = sy - y0;
        for ox in 0..ow {
            let sx = (ox as f32 + 0.5) / k as f32 - 0.5;
            let x0 = sx.floor();
            let fx = sx - x0;
            let (x0, y0) = (x0 as i32, y0 as i32);
            let top = at(x0, y0) * (1.0 - fx) + at(x0 + 1, y0) * fx;
            let bot = at(x0, y0 + 1) * (1.0 - fx) + at(x0 + 1, y0 + 1) * fx;
            o[(oy * ow + ox) as usize] = top * (1.0 - fy) + bot * fy;
        }
    }
    o
}

pub struct Vectorized {
    pub w: u32,
    pub h: u32,
    pub rgb: Vec<f32>,
    pub cov: Vec<u8>,
    pub loops: Vec<Vec<P>>,
    /// Stage times: trace, fill, rough, inside.
    pub times: [std::time::Duration; 4],
}

/// The whole 4x pipeline: traced outline, softened where it is dither,
/// over the DCCI inside.
pub fn vectorize(img: &Img) -> Vectorized {
    let k = 4;
    let t0 = std::time::Instant::now();
    let loops: Vec<Vec<P>> = trace(img).iter().map(|l| curves(&polygon(l, 0.5), 70.0, 8)).collect();
    let t1 = std::time::Instant::now();
    let mut cov = fill_fast(&loops, img.w, img.h, k, 4);
    let t2 = std::time::Instant::now();
    let r = roughness(img, 8.0, 16.0);
    if r.iter().any(|&v| v > 0.0) {
        soften(&mut cov, &r, &soft_alpha(img), img.w, img.h, k);
    }
    let t3 = std::time::Instant::now();
    let rgb = interior_dcci4(img);
    let t4 = std::time::Instant::now();
    Vectorized { w: img.w * k, h: img.h * k, rgb, cov, loops, times: [t1 - t0, t2 - t1, t3 - t2, t4 - t3] }
}

/// Mixes the soft alpha into the coverage by roughness (bilinear), only
/// at output pixels with roughness around them.
fn soften(cov: &mut [u8], r: &[f32], soft: &[f32], w: u32, h: u32, k: u32) {
    let (w, h) = (w as i32, h as i32);
    let ow = w as usize * k as usize;
    let at = |v: &[f32], x: i32, y: i32| v[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize];
    for oy in 0..h * k as i32 {
        let sy = (oy as f32 + 0.5) / k as f32 - 0.5;
        let y0 = sy.floor();
        let fy = sy - y0;
        let y0 = y0 as i32;
        let wy = catmull(fy);
        for ox in 0..w * k as i32 {
            let sx = (ox as f32 + 0.5) / k as f32 - 0.5;
            let x0 = sx.floor();
            let fx = sx - x0;
            let x0 = x0 as i32;
            let (a, b, c, d) = (at(r, x0, y0), at(r, x0 + 1, y0), at(r, x0, y0 + 1), at(r, x0 + 1, y0 + 1));
            if a + b + c + d == 0.0 {
                continue;
            }
            let f = ((a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy).clamp(0.0, 1.0);
            let wx = catmull(fx);
            let mut s = 0.0;
            for j in 0..4 {
                let mut row = 0.0;
                for i in 0..4 {
                    row += wx[i] * at(soft, x0 - 1 + i as i32, y0 - 1 + j as i32);
                }
                s += wy[j] * row;
            }
            let s = s.clamp(0.0, 1.0) * 255.0;
            let o = oy as usize * ow + ox as usize;
            cov[o] = (cov[o] as f32 * (1.0 - f) + s * f).round() as u8;
        }
    }
}

/// HD texels per source pixel.
pub const K: u32 = 4;
/// Edge distances are kept within this many texels.
pub const RANGE: f32 = 4.0;
/// Levels of a texel's mix between its two colours.
pub const MIX: u32 = 63;

/// A sprite made HD: `w` x `h` texels (K times the sprite), each
/// `a | b << 8 | t << 16 | d << 22`: the colour is palette `a` mixed
/// toward palette `b` by t/63; d (10 bits) is the signed distance to the
/// outline, (d/1023 - 0.5) * 2 * RANGE texels, inside positive, 0 for a
/// texel with no colour (far outside). The renderer cuts the outline
/// from the distance at whatever size it draws.
pub struct HdTexels {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u32>,
}

/// Distance from `p` to segment a-b.
fn dist_seg(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

/// Signed distance (texels, inside positive, within RANGE) to the
/// outlines, at each texel centre of the K-times picture. Outline
/// along the picture's border is not an edge (background tiles meet
/// there).
pub fn distances(loops: &[Vec<P>], w: u32, h: u32) -> Vec<f32> {
    let (ow, oh) = (w * K, h * K);
    let inside = fill_fast(loops, w, h, K, 1);
    let mut d = vec![RANGE; (ow * oh) as usize];
    let kf = K as f64;
    let r = RANGE as f64;
    let on_border = |a: P, b: P| {
        let e = 1e-6;
        (a.0.abs() < e && b.0.abs() < e)
            || (a.1.abs() < e && b.1.abs() < e)
            || ((a.0 - w as f64).abs() < e && (b.0 - w as f64).abs() < e)
            || ((a.1 - h as f64).abs() < e && (b.1 - h as f64).abs() < e)
    };
    for lp in loops {
        let n = lp.len();
        for i in 0..n {
            let (a, b) = (lp[i], lp[(i + 1) % n]);
            if on_border(a, b) {
                continue;
            }
            // In texel units: texel (x, y) has its centre at (x + 0.5, y + 0.5).
            let (a, b) = ((a.0 * kf, a.1 * kf), (b.0 * kf, b.1 * kf));
            let x0 = ((a.0.min(b.0) - r - 0.5).floor().max(0.0)) as u32;
            let x1 = ((a.0.max(b.0) + r).ceil().min(ow as f64 - 1.0)).max(0.0) as u32;
            let y0 = ((a.1.min(b.1) - r - 0.5).floor().max(0.0)) as u32;
            let y1 = ((a.1.max(b.1) + r).ceil().min(oh as f64 - 1.0)).max(0.0) as u32;
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let v = dist_seg((x as f64 + 0.5, y as f64 + 0.5), a, b) as f32;
                    let o = (y * ow + x) as usize;
                    if v < d[o] {
                        d[o] = v;
                    }
                }
            }
        }
    }
    for (v, c) in d.iter_mut().zip(&inside) {
        if *c < 128 {
            *v = -*v;
        }
    }
    d
}

/// Makes sprite `idx` (`w` x `h` colour indexes, 0xffff transparent)
/// HD, its colours from `pal`.
pub fn hd_texels(w: u32, h: u32, idx: &[u16], pal: &[[u8; 3]]) -> HdTexels {
    let mut img = Img::new(w, h);
    for (i, &v) in idx.iter().enumerate() {
        if v != 0xffff {
            let c = pal[(v & 0xff) as usize];
            img.rgba[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    let size = Some((w, h));
    let loops: Vec<Vec<P>> = trace(&img).iter().map(|l| curves_in(&polygon_in(l, 0.5, size), 70.0, 8, size)).collect();
    let mut d = distances(&loops, w, h);
    // Dither: a soft alpha read as a distance (at one texel a screen
    // pixel it is the coverage).
    let r = roughness(&img, 8.0, 16.0);
    if r.iter().any(|&v| v > 0.0) {
        let soft = soft_alpha(&img);
        let mut cov = vec![0u8; d.len()];
        let mut flag = vec![0u8; d.len()];
        // soften() into a blank coverage gives f * s; into full gives f*s + (1-f)*255.
        soften(&mut cov, &r, &soft, w, h, K);
        flag.iter_mut().for_each(|v| *v = 255);
        soften(&mut flag, &r, &soft, w, h, K);
        for i in 0..d.len() {
            let fs = cov[i] as f32 / 255.0; // f * s
            let f = 1.0 - (flag[i] as f32 / 255.0 - fs); // 1 - (1 - f)
            if f > 0.0 {
                let s = if f > 1e-3 { fs / f } else { 0.0 };
                d[i] = d[i] * (1.0 - f) + (s - 0.5) * f;
            }
        }
    }
    let rgb = interior_dcci4(&img);
    let palf: Vec<[f32; 3]> = pal.iter().map(|c| c.map(|v| v as f32)).collect();
    let (ow, oh) = (w * K, h * K);
    let mut px = vec![0u32; (ow * oh) as usize];
    let cell = |o: u32| ((o as f32 + 0.5) / K as f32 - 0.5).floor() as i32;
    let cands_at = |sx: i32, sy: i32| -> Vec<u8> {
        let mut c: Vec<u8> = Vec::with_capacity(16);
        for j in -1..3 {
            for i in -1..3 {
                let (x, y) = (sx + i, sy + j);
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                let v = idx[(y as u32 * w + x as u32) as usize];
                if v != 0xffff && !c.contains(&(v as u8)) {
                    c.push(v as u8);
                }
            }
        }
        c
    };
    let err = |p: [f32; 3], c: [f32; 3]| 2.0 * (p[0] - c[0]).powi(2) + 4.0 * (p[1] - c[1]).powi(2) + 3.0 * (p[2] - c[2]).powi(2);
    let mut row: Vec<Option<Vec<u8>>> = Vec::new();
    let mut row_sy = i32::MIN;
    for oy in 0..oh {
        let sy = cell(oy);
        if sy != row_sy {
            row_sy = sy;
            row.clear();
            row.resize_with(w as usize + 2, || None);
        }
        for ox in 0..ow {
            let o = (oy * ow + ox) as usize;
            if d[o] <= -RANGE + 1e-3 {
                continue;
            }
            let sx = cell(ox);
            let cd = row[(sx + 1) as usize].get_or_insert_with(|| cands_at(sx, sy));
            if cd.is_empty() {
                continue;
            }
            let c = [rgb[o * 3], rgb[o * 3 + 1], rgb[o * 3 + 2]];
            // The two nearest colours as one end, any candidate as the other.
            let mut near = [(f32::MAX, cd[0]); 2];
            for &i in cd.iter() {
                let e = err(palf[i as usize], c);
                if e < near[1].0 {
                    near[1] = (e, i);
                    if near[1].0 < near[0].0 {
                        near.swap(0, 1);
                    }
                }
            }
            let mut best = (near[0].0, near[0].1, near[0].1, 0u32);
            'scan: for &(_, a) in &near {
                let pa = palf[a as usize];
                let e0 = [c[0] - pa[0], c[1] - pa[1], c[2] - pa[2]];
                for &b in cd.iter() {
                    let pb = palf[b as usize];
                    let dv = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
                    let dd = 2.0 * dv[0] * dv[0] + 4.0 * dv[1] * dv[1] + 3.0 * dv[2] * dv[2];
                    if dd <= 0.0 {
                        continue;
                    }
                    let t = ((2.0 * dv[0] * e0[0] + 4.0 * dv[1] * e0[1] + 3.0 * dv[2] * e0[2]) / dd).clamp(0.0, 1.0);
                    let t = (t * MIX as f32).round();
                    let f = t / MIX as f32;
                    let e = err([pa[0] + dv[0] * f, pa[1] + dv[1] * f, pa[2] + dv[2] * f], c);
                    if e < best.0 {
                        best = (e, a, b, t as u32);
                        if e < 0.25 {
                            break 'scan;
                        }
                    }
                }
            }
            let dq = (((d[o] / RANGE).clamp(-1.0, 1.0) * 0.5 + 0.5) * 1023.0).round().clamp(1.0, 1023.0) as u32;
            px[o] = best.1 as u32 | (best.2 as u32) << 8 | best.3 << 16 | dq << 22;
        }
    }
    HdTexels { w: ow, h: oh, px }
}

/// What the renderer makes of texels `px` (`w` x `h`) at `scale` screen
/// pixels per texel: RGBA, for checking.
pub fn hd_render(t: &HdTexels, pal: &[[u8; 3]], scale: f32) -> Img {
    let (ow, oh) = ((t.w as f32 * scale) as u32, (t.h as f32 * scale) as u32);
    let mut o = Img::new(ow, oh);
    for y in 0..oh {
        for x in 0..ow {
            let tc = ((x as f32 + 0.5) / scale - 0.5, (y as f32 + 0.5) / scale - 0.5);
            if let Some((c, a)) = sample(t, pal, tc, 1.0 / scale) {
                let i = ((y * ow + x) * 4) as usize;
                o.rgba[i..i + 4].copy_from_slice(&[c[0].round() as u8, c[1].round() as u8, c[2].round() as u8, (a * 255.0).round() as u8]);
            }
        }
    }
    o
}

/// The shader's sampling: texel coordinate `tc` (centres at integers),
/// `fw` texels per screen pixel. Colour (0..255) and coverage.
pub fn sample(t: &HdTexels, pal: &[[u8; 3]], tc: (f32, f32), fw: f32) -> Option<([f32; 3], f32)> {
    let (bx, by) = (tc.0.floor(), tc.1.floor());
    let (fx, fy) = (tc.0 - bx, tc.1 - by);
    let mut col = [0f32; 3];
    let (mut ws, mut d) = (0f32, 0f32);
    for (dx, dy, wt) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
        let x = (bx as i32 + dx).clamp(0, t.w as i32 - 1) as u32;
        let y = (by as i32 + dy).clamp(0, t.h as i32 - 1) as u32;
        let v = t.px[(y * t.w + x) as usize];
        let dq = v >> 22;
        d += wt * (dq as f32 / 1023.0 - 0.5) * 2.0 * RANGE;
        if dq > 0 {
            let (a, b, m) = (pal[(v & 255) as usize], pal[((v >> 8) & 255) as usize], ((v >> 16) & 63) as f32 / MIX as f32);
            for c in 0..3 {
                col[c] += wt * (a[c] as f32 * (1.0 - m) + b[c] as f32 * m);
            }
            ws += wt;
        }
    }
    let cov = (d / fw.max(1e-3) + 0.5).clamp(0.0, 1.0);
    if cov <= 0.0 || ws <= 0.0 {
        return None;
    }
    Some((col.map(|v| v / ws), cov))
}
