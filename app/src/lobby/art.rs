//! The lobby's drawing: a picture of the game's size, and what is drawn
//! into it, all from the player's own ROM set as it runs: the game's three
//! fonts, the select screen's faces, the stone of its "ULTIMATE" backdrop,
//! and the portal, which turns behind it all.

use umk3_port::native::{draw, level, list, machine::HEIGHT};

pub const H: i32 = HEIGHT as i32;
pub type Rgb = [u8; 3];

/// The fonts' tables (a glyph's header for each character from '!').
const FONTS: [u32; 3] = [0xFFB6_3650, 0xFFB6_4D90, 0xFFB6_41F0];
const SILVER: u32 = 0xFFDD_7450;
const LIT: u32 = 0xFFA6_53C0;
/// The portal (its sky) and the select screen's lower slab.
const PORTAL: u32 = 0xFFD0_C400;
const SLAB: u32 = 0xFFD0_AC00;
const DRAGON: u32 = 0xFFD5_C5F0;
const FIGHT: u32 = 0xFFD7_91D0;
const NOBODY: u32 = 0xFFD5_C130;

/// The select screen's faces, by the game's fighter numbers.
pub const FACES: [(&str, u32); 22] = [
    ("KANO", 0xFFD5_BC20),
    ("SONYA", 0xFFD5_BB90),
    ("JAX", 0xFFD5_BA70),
    ("NIGHTWOLF", 0xFFD5_BE60),
    ("SUB-ZERO", 0xFFD5_B8C0),
    ("STRYKER", 0xFFD5_B950),
    ("SINDEL", 0xFFD5_B9E0),
    ("SEKTOR", 0xFFD5_BEF0),
    ("CYRAX", 0xFFD5_BCB0),
    ("KUNG LAO", 0xFFD5_BB00),
    ("KABAL", 0xFFD5_BF80),
    ("SHEEVA", 0xFFD5_BDD0),
    ("SHANG TSUNG", 0xFFD5_B830),
    ("LIU KANG", 0xFFD5_BD40),
    ("SMOKE", 0xFFD5_C560),
    ("KITANA", 0xFFD5_D150),
    ("JADE", 0xFFD5_D030),
    ("MILEENA", 0xFFD5_D0C0),
    ("SCORPION", 0xFFD5_D1E0),
    ("REPTILE", 0xFFD5_CF10),
    ("ERMAC", 0xFFD5_CE80),
    ("CLASSIC SUB-ZERO", 0xFFD5_CFA0),
];

/// A picture with holes (alpha 0).
#[derive(Default, Clone)]
pub struct Image {
    pub w: i32,
    pub h: i32,
    px: Vec<[u8; 4]>,
}

impl Image {
    fn at(&self, x: i32, y: i32) -> [u8; 4] {
        self.px[(y * self.w + x) as usize]
    }

    /// Smaller: each pixel the mean of those it stands for.
    pub fn scaled(&self, w: i32, h: i32) -> Image {
        let mut px = Vec::with_capacity((w * h).max(0) as usize);
        for y in 0..h {
            for x in 0..w {
                let (x0, y0) = (x * self.w / w, y * self.h / h);
                let (x1, y1) = (((x + 1) * self.w / w).max(x0 + 1), ((y + 1) * self.h / h).max(y0 + 1));
                let (mut sum, mut n, mut all) = ([0u32; 3], 0, 0);
                for q in (y0..y1).flat_map(|j| (x0..x1).map(move |i| (i, j))).map(|(i, j)| self.at(i, j)) {
                    all += 1;
                    if q[3] != 0 {
                        n += 1;
                        (0..3).for_each(|k| sum[k] += q[k] as u32);
                    }
                }
                px.push(if n * 2 < all { [0; 4] } else { let c = sum.map(|v| (v / n) as u8); [c[0], c[1], c[2], 255] });
            }
        }
        Image { w, h, px }
    }
}

#[derive(Default, Clone)]
struct Glyph {
    w: i32,
    ax: i32,
    ay: i32,
    img: Image,
}

/// The sizes of text.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Font {
    /// 6 x 8, of one colour.
    Small,
    /// The menu's.
    Mid,
    Big,
}

pub struct Art {
    small: Vec<Glyph>,
    /// Mid and Big, silver and lit.
    fonts: [[Vec<Glyph>; 2]; 2],
    pub faces: Vec<Image>,
    pub tiny: Vec<Image>,
    pub nobody: Image,
    pub dragon: Image,
    pub fight: Image,
    stone: Image,
    portal: Image,
}

struct Rom<'a> {
    prog: &'a [u8],
    gfx: &'a [u8],
    scratch: list::Scratch,
}

impl Rom<'_> {
    fn w(&self, a: u32) -> u32 {
        let o = (a.wrapping_sub(0xFF80_0000) >> 3) as usize;
        self.prog.get(o..o + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as u32)
    }
    fn l(&self, a: u32) -> u32 {
        self.w(a) | self.w(a + 16) << 16
    }
    fn colour(&self, palette: u32, n: u32) -> [u8; 4] {
        if n >= self.w(palette) {
            return [0, 0, 0, 255];
        }
        let c = self.w(palette + 0x10 + n * 0x10);
        let c8 = |v: u32| ((v & 31) << 3 | (v & 31) >> 2) as u8;
        [c8(c >> 10), c8(c >> 5), c8(c), 255]
    }
    /// The image of header `a`, in `palette`'s colours, or its own.
    fn image(&mut self, a: u32, palette: Option<u32>) -> Image {
        let (w, h) = (self.w(a) as i32, self.w(a + 0x10) as i32);
        if !(1..=512).contains(&w) || !(1..=256).contains(&h) {
            return Image::default();
        }
        let palette = palette.unwrap_or_else(|| self.l(a + 0x70));
        let mut b = [0u16; 18];
        b[draw::COMMAND] = self.w(a + 0x60) as u16 & 0xff80 | 2;
        b[draw::OFFSETLO] = self.w(a + 0x40) as u16;
        b[draw::OFFSETHI] = self.w(a + 0x50) as u16;
        (b[draw::WIDTH], b[draw::HEIGHT]) = (w as u16, h as u16);
        (b[draw::SCALE_X], b[draw::SCALE_Y]) = (0x100, 0x100);
        b[draw::CONFIG] = 0x30;
        let mut px = vec![[0; 4]; (w * h) as usize];
        if let Some(s) = list::decode(&b, self.gfx, &mut self.scratch) {
            for (i, &v) in s.px.iter().enumerate().filter(|p| *p.1 != list::NONE) {
                let (x, y) = (i as i32 % s.w as i32 + s.dx, i as i32 / s.w as i32 + s.dy);
                if x < w && y < h {
                    px[(y * w + x) as usize] = self.colour(palette, v as u32 & 0xff);
                }
            }
        }
        Image { w, h, px }
    }
    fn font(&mut self, table: u32, palette: Option<u32>) -> Vec<Glyph> {
        (0..0x5A)
            .map(|n| {
                let a = self.l(table + n * 0x20);
                if a < 0xFF80_0000 || self.w(a) > 40 || self.w(a + 0x10) > 40 {
                    return Glyph::default();
                }
                let at = |a: u32, rom: &Self| rom.w(a) as u16 as i16 as i32;
                let (ax, ay) = (at(a + 0x20, self), at(a + 0x30, self));
                Glyph { w: self.w(a) as i32, ax, ay, img: self.image(a, Some(palette.unwrap_or(SILVER))) }
            })
            .collect()
    }
    fn module(&self, module: u32) -> Image {
        let Some(p) = level::draw_module(self.prog, self.gfx, module) else { return Image::default() };
        Image { w: p.w as i32, h: p.h as i32, px: p.rgba.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect() }
    }
}

impl Art {
    /// From the program ROM (as the board has it) and the graphics ROM.
    pub fn new(rom: &[u16], gfx: &[u8]) -> Art {
        let prog: Vec<u8> = rom.iter().flat_map(|w| w.to_le_bytes()).collect();
        let mut r = Rom { prog: &prog, gfx, scratch: Default::default() };
        let faces: Vec<Image> = FACES.iter().map(|f| r.image(f.1, None)).collect();
        // The plain of the slab's left hollow.
        let slab = r.module(SLAB);
        let (sw, sh) = (150, 64);
        let mut stone = Image { w: sw, h: sh, px: vec![[40, 42, 56, 255]; (sw * sh) as usize] };
        if slab.w >= 180 && slab.h >= 125 {
            for y in 0..sh {
                for x in 0..sw {
                    stone.px[(y * sw + x) as usize] = slab.at(27 + x, 58 + y);
                }
            }
        }
        let mut portal = r.module(PORTAL);
        for p in &mut portal.px {
            *p = [p[0], p[1], p[2], 255].map(|v| (v as u32 * 6 / 10) as u8);
        }
        Art {
            small: r.font(FONTS[0], None),
            fonts: [FONTS[1], FONTS[2]].map(|f| [r.font(f, Some(SILVER)), r.font(f, Some(LIT))]),
            tiny: faces.iter().map(|f| f.scaled(18, 22)).collect(),
            faces,
            nobody: r.image(NOBODY, None),
            dragon: r.image(DRAGON, None).scaled(32, 28),
            fight: r.image(FIGHT, None),
            stone,
            portal,
        }
    }

    fn glyphs(&self, f: Font, lit: bool) -> &[Glyph] {
        match f {
            Font::Small => &self.small,
            Font::Mid => &self.fonts[0][lit as usize],
            Font::Big => &self.fonts[1][lit as usize],
        }
    }

    /// How far a character takes the text on.
    fn advance(&self, f: Font, ch: u8) -> i32 {
        let g = self.glyphs(f, false);
        let (space, more) = match f {
            Font::Small => (4, 1),
            Font::Mid => (5, -1),
            Font::Big => (9, -1),
        };
        match ch.checked_sub(0x21).and_then(|n| g.get(n as usize)).filter(|g| g.w > 0) {
            Some(g) => g.w + more,
            None => space,
        }
    }

    pub fn width(&self, f: Font, s: &str) -> i32 {
        s.bytes().map(|b| self.advance(f, b)).sum()
    }

    /// `s` cut to `w`, with two dots if it had to be.
    pub fn cut(&self, f: Font, s: &str, w: i32) -> String {
        if self.width(f, s) <= w {
            return s.into();
        }
        let mut t: String = s.into();
        while !t.is_empty() && self.width(f, &t) + self.width(f, "..") > w {
            t.pop();
        }
        t + ".."
    }

    /// `s` in lines of at most `w`.
    pub fn wrap(&self, f: Font, s: &str, w: i32) -> Vec<String> {
        let mut out = vec![String::new()];
        for word in s.split(' ').filter(|w| !w.is_empty()) {
            let last = out.last_mut().unwrap();
            let with = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
            if self.width(f, &with) <= w {
                *last = with;
                continue;
            }
            if !last.is_empty() {
                out.push(String::new());
            }
            // (A word longer than a line is broken.)
            for ch in word.chars() {
                let last = out.last_mut().unwrap();
                last.push(ch);
                if self.width(f, last) > w {
                    last.pop();
                    out.push(ch.to_string());
                }
            }
        }
        out
    }
}

/// The picture being drawn.
pub struct Canvas {
    pub w: i32,
    pub px: Vec<u8>,
}

impl Canvas {
    pub fn new(w: usize) -> Canvas {
        Canvas { w: w as i32, px: vec![255; w * HEIGHT * 4] }
    }

    fn put(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && x < self.w && y < H {
            let o = ((y * self.w + x) * 4) as usize;
            self.px[o..o + 3].copy_from_slice(&c);
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for j in y..y + h {
            for i in x..x + w {
                self.put(i, j, c);
            }
        }
    }

    /// A frame `t` thick, inside the rectangle.
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, t: i32, c: Rgb) {
        self.rect(x, y, w, t, c);
        self.rect(x, y + h - t, w, t, c);
        self.rect(x, y, t, h, c);
        self.rect(x + w - t, y, t, h, c);
    }

    /// The portal, turned by `turn` (radians), over all of it.
    pub fn portal(&mut self, a: &Art, turn: f32) {
        let p = &a.portal;
        if p.w < 400 || p.h < 250 {
            return self.px.chunks_exact_mut(4).for_each(|c| c[..3].copy_from_slice(&[12, 8, 30]));
        }
        // (The picture's hole is at 204, 142; the farthest corner keeps inside.)
        let (cx, cy, rx, ry) = (204.0, 142.0, 194.0 * 0.7, 112.0 * 0.7);
        let (s, c) = turn.sin_cos();
        let (kx, ky) = (2.0 / self.w as f32, 2.0 / H as f32);
        for y in 0..H {
            let v = y as f32 * ky - 1.0;
            let mut u = -1.0;
            for x in 0..self.w {
                let i = (cx + (c * u - s * v) * rx) as i32;
                let j = (cy + (s * u + c * v) * ry) as i32;
                let q = p.px[(j.clamp(0, p.h - 1) * p.w + i.clamp(0, p.w - 1)) as usize];
                let o = ((y * self.w + x) * 4) as usize;
                self.px[o..o + 3].copy_from_slice(&q[..3]);
                u += kx;
            }
        }
    }

    /// Stone, its light at `k` of 256; `alpha` of 256 over what is there.
    pub fn stone(&mut self, a: &Art, x: i32, y: i32, w: i32, h: i32, k: u32, alpha: u32) {
        let s = &a.stone;
        // (Mirrored at each edge, so that it has no seams.)
        let fold = |v: i32, n: i32| { let m = v.rem_euclid(2 * n); if m < n { m } else { 2 * n - 1 - m } };
        for j in y.max(0)..(y + h).min(H) {
            for i in x.max(0)..(x + w).min(self.w) {
                let q = s.at(fold(i, s.w), fold(j, s.h));
                let o = ((j * self.w + i) * 4) as usize;
                for n in 0..3 {
                    let c = (q[n] as u32 * k / 256).min(255);
                    self.px[o + n] = ((c * alpha + self.px[o + n] as u32 * (256 - alpha)) / 256) as u8;
                }
            }
        }
    }

    /// A raised slab.
    pub fn slab(&mut self, a: &Art, x: i32, y: i32, w: i32, h: i32, lit: bool) {
        self.stone(a, x, y, w, h, if lit { 470 } else { 340 }, 256);
        self.edges(x, y, w, h, [142, 146, 176], [18, 18, 28]);
    }

    /// Two-pixel edges: those the light falls on (top, left) and the others.
    fn edges(&mut self, x: i32, y: i32, w: i32, h: i32, light: Rgb, dark: Rgb) {
        for t in 0..2 {
            let dim = |c: Rgb| if t == 0 { c } else { c.map(|v| (v as u32 * 2 / 3) as u8) };
            self.rect(x + t, y + t, w - 2 * t, 1, dim(light));
            self.rect(x + t, y + t, 1, h - 2 * t, dim(light));
            self.rect(x + t, y + h - 1 - t, w - 2 * t, 1, dark);
            self.rect(x + w - 1 - t, y + t, 1, h - 2 * t, dark);
        }
    }

    /// A window: a slab with a hollow in it, its title on the slab.
    pub fn window(&mut self, a: &Art, x: i32, y: i32, w: i32, h: i32, title: &str) {
        let top = if title.is_empty() { 5 } else { 17 };
        self.stone(a, x, y, w, top, 320, 256);
        self.stone(a, x, y + h - 5, w, 5, 320, 256);
        self.stone(a, x, y, 5, h, 320, 256);
        self.stone(a, x + w - 5, y, 5, h, 320, 256);
        self.edges(x, y, w, h, [130, 134, 164], [16, 16, 26]);
        let (hx, hy, hw, hh) = (x + 5, y + top, w - 10, h - top - 5);
        self.stone(a, hx, hy, hw, hh, 110, 226);
        self.edges(hx, hy, hw, hh, [10, 10, 18], [112, 116, 146]);
        if !title.is_empty() {
            self.text(a, Font::Mid, x + 9, y + 3, title, true);
        }
    }

    /// A button or a card: what the cursor is on has a red frame.
    pub fn card(&mut self, a: &Art, x: i32, y: i32, w: i32, h: i32, on: bool) {
        self.slab(a, x, y, w, h, on);
        if on {
            self.frame(x - 1, y - 1, w + 2, h + 2, 2, [224, 24, 16]);
        }
    }

    pub fn image(&mut self, m: &Image, x: i32, y: i32) {
        for j in 0..m.h {
            for i in 0..m.w {
                let q = m.at(i, j);
                if q[3] != 0 {
                    self.put(x + i, y + j, [q[0], q[1], q[2]]);
                }
            }
        }
    }

    /// Mid or big text in the game's own colours.
    pub fn text(&mut self, a: &Art, f: Font, x: i32, y: i32, s: &str, lit: bool) {
        let mut x = x;
        for b in s.bytes() {
            if let Some(g) = b.checked_sub(0x21).and_then(|n| a.glyphs(f, lit).get(n as usize)) {
                self.image(&g.img, x - g.ax, y - g.ay);
            }
            x += a.advance(f, b);
        }
    }

    pub fn text_mid(&mut self, a: &Art, f: Font, x: i32, w: i32, y: i32, s: &str, lit: bool) {
        self.text(a, f, x + (w - a.width(f, s)) / 2, y, s, lit);
    }

    /// Small text, of colour `c`, with a shadow.
    pub fn small(&mut self, a: &Art, x: i32, y: i32, s: &str, c: Rgb) {
        for (dx, dy, c) in [(1, 1, [0, 0, 0]), (0, 0, c)] {
            let mut x = x + dx;
            for b in s.bytes() {
                if let Some(g) = b.checked_sub(0x21).and_then(|n| a.small.get(n as usize)) {
                    for (i, q) in g.img.px.iter().enumerate().filter(|q| q.1[3] != 0) {
                        let _ = q;
                        self.put(x - g.ax + i as i32 % g.img.w, y + dy - g.ay + i as i32 / g.img.w, c);
                    }
                }
                x += a.advance(Font::Small, b);
            }
        }
    }

    pub fn small_mid(&mut self, a: &Art, x: i32, w: i32, y: i32, s: &str, c: Rgb) {
        self.small(a, x + (w - a.width(Font::Small, s)) / 2, y, s, c);
    }

    pub fn small_right(&mut self, a: &Art, x: i32, y: i32, s: &str, c: Rgb) {
        self.small(a, x - a.width(Font::Small, s), y, s, c);
    }
}
