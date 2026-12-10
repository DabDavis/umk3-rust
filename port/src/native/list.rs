//! The shown page as a display list, for renderers that draw it
//! themselves (at any resolution, and between the game's frames).
//!
//! [`Board`](super::machine::Board) keeps, for the page on screen, every
//! blit drawn into it since it was last erased, with each blit's tag
//! (what it draws, the same from frame to frame: see
//! [`frame::tag_entry`](super::frame::tag_entry)). When the page was
//! erased first and nothing but blits drew into it ([`DisplayList::complete`]),
//! the list alone makes the picture.
//!
//! [`decode`] turns one blit into the pixels it draws, with the blitter's
//! own code (`draw`), so flips, scaling, skips and the zero/non-zero pixel
//! operations come out as in the CPU picture.

use super::draw;
use super::frame::Blit;

/// The page's blits since its erase.
#[derive(Default, Clone)]
pub struct DisplayList {
    /// In drawing order; positions in VRAM's (or, wide, the wide
    /// buffer's) columns and rows.
    pub blits: Vec<Blit>,
    /// Each blit's tag (0: none).
    pub tags: Vec<u64>,
    /// How far each blit's object moved on screen this frame, when known
    /// ([`frame::motion`](super::frame::motion)).
    pub motion: Vec<Option<(i16, i16)>>,
    /// The page was erased before the blits.
    pub erased: bool,
    /// Nothing else (the CPU) wrote into the page.
    pub pure: bool,
    /// What the erase filled the page with (a palette index).
    pub blank: u16,
    /// Pictures not drawn by blits, under the blits (the title screen's
    /// still picture and its wide-screen margins: [`super::still`]).
    pub pics: Vec<Pic>,
    /// Its pictures are the page as blits left it, shown again (a held
    /// page taken whole), not something the CPU just wrote (a bitmap).
    pub blitted: bool,
}

/// A picture in the display list that no blit draws: its pixels, and its
/// top left in the list's columns and rows.
#[derive(Clone)]
pub struct Pic {
    pub x: u16,
    pub y: u16,
    pub sprite: std::sync::Arc<Sprite>,
    /// FNV-1a of its size and pixels.
    pub hash: u64,
    /// Unchanged for a while (not a page still being drawn): worth
    /// making smooth.
    pub settled: bool,
}

impl DisplayList {
    /// The list alone makes the page's picture.
    pub fn complete(&self) -> bool {
        self.erased && self.pure
    }

    pub fn push(&mut self, b: Blit, tag: u64) {
        self.push_moving(b, tag, None);
    }

    pub fn push_moving(&mut self, b: Blit, tag: u64, motion: Option<(i16, i16)>) {
        self.blits.push(b);
        self.tags.push(tag);
        self.motion.push(motion);
    }
}

/// Not drawn (in [`Sprite::px`]).
pub const NONE: u16 = 0xffff;

/// A blit's pixels: `w` x `h` palette indexes (or [`NONE`]), the top
/// left (`dx`, `dy`) from the blit's start position.
#[derive(Clone)]
pub struct Sprite {
    pub w: u32,
    pub h: u32,
    pub dx: i32,
    pub dy: i32,
    pub px: Vec<u16>,
}

/// The part of a blit that decides its pixels: everything but where it
/// goes and its clip window.
pub fn key(b: &Blit) -> [u16; 13] {
    use draw::*;
    [
        b[LRSKIP], b[COMMAND] & 0x7fff, b[OFFSETLO], b[OFFSETHI], b[WIDTH], b[HEIGHT], b[PALETTE], b[COLOR], b[SCALE_X],
        b[SCALE_Y], b[CONFIG], 0, 0,
    ]
}

/// Scratch for [`decode`]: 1024 x 512, all [`NONE`] between calls.
pub struct Scratch(Vec<u16>);

impl Default for Scratch {
    fn default() -> Self {
        Scratch(vec![NONE; 1024 * 512])
    }
}

/// The pixels `b` draws (unclipped), or None if it draws none.
pub fn decode(b: &Blit, gfx: &[u8], scratch: &mut Scratch) -> Option<Sprite> {
    use draw::*;
    let mut r = *b;
    let xflip = r[COMMAND] & 0x10 != 0;
    let yflip = r[COMMAND] & 0x20 != 0;
    // Start at the corner the blit grows away from; no clipping.
    let (x0, y0) = (if xflip { 1023 } else { 0 }, if yflip { 511 } else { 0 });
    r[XSTART] = x0;
    r[YSTART] = y0;
    r[LEFTCLIP] = 0;
    r[RIGHTCLIP] = 0x3ff;
    r[TOPCLIP] = 0;
    r[BOTCLIP] = 0x1ff;
    r[COMMAND] |= 0x8000;
    draw::execute_to(&r, gfx, &mut scratch.0, 1024);
    // The drawn extent: at most the scaled size, and the scratch.
    let step = |s: u16| if s == 0 { 0x100 } else { s as u32 };
    let w = (((r[WIDTH] as u32 & 0x3ff) << 8) / step(r[SCALE_X]) + 2).min(1024);
    let h = (((r[HEIGHT] as u32 & 0x3ff) << 8) / step(r[SCALE_Y]) + 2).min(512);
    let rows = |j: u32| if yflip { 511 - j } else { j } as usize;
    let (mut xl, mut xh, mut yl, mut yh) = (u32::MAX, 0, u32::MAX, 0);
    // (The columns it may have drawn, as one run left to right.)
    let run = if xflip { 1024 - w as usize..1024 } else { 0..w as usize };
    for j in 0..h {
        let row = &scratch.0[rows(j) * 1024..][run.clone()];
        let Some(a) = row.iter().position(|&v| v != NONE) else { continue };
        let b = row.iter().rposition(|&v| v != NONE).unwrap_or(a);
        let (lo, hi) = if xflip { (w - 1 - b as u32, w - 1 - a as u32) } else { (a as u32, b as u32) };
        xl = xl.min(lo);
        xh = xh.max(hi);
        yl = yl.min(j);
        yh = yh.max(j);
    }
    if xl == u32::MAX {
        return None;
    }
    // Copied out in screen order (left to right, top to bottom).
    let (sw, sh) = (xh - xl + 1, yh - yl + 1);
    let (left, top) = (if xflip { 1023 - xh } else { xl }, if yflip { 511 - yh } else { yl });
    let mut px = Vec::with_capacity((sw * sh) as usize);
    for y in top..top + sh {
        px.extend_from_slice(&scratch.0[y as usize * 1024 + left as usize..][..sw as usize]);
    }
    for y in top..top + sh {
        scratch.0[y as usize * 1024 + left as usize..][..sw as usize].fill(NONE);
    }
    let dx = left as i32 - x0 as i32;
    let dy = top as i32 - y0 as i32;
    Some(Sprite { w: sw, h: sh, dx, dy, px })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A decoded sprite placed at the blit's position gives what the blit
    /// draws into VRAM.
    #[test]
    fn decode_matches_draw() {
        let mut seed = 0x1234_5678u32;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let gfx: Vec<u8> = (0..65536).map(|_| rnd() as u8).collect();
        let mut scratch = Scratch::default();
        for _ in 0..300 {
            let mut b = [0u16; 18];
            use draw::*;
            b[COMMAND] = 0x8000 | ((rnd() as u16 & 7) << 12) | (rnd() as u16 & 0x3f) | 2;
            b[OFFSETLO] = rnd() as u16;
            b[WIDTH] = 1 + (rnd() % 60) as u16;
            b[HEIGHT] = 1 + (rnd() % 40) as u16;
            b[XSTART] = 100 + (rnd() % 200) as u16;
            b[YSTART] = 100 + (rnd() % 200) as u16;
            b[PALETTE] = 0x0300;
            b[RIGHTCLIP] = 0x3ff;
            b[BOTCLIP] = 0x1ff;
            if rnd() % 4 == 0 {
                b[SCALE_X] = 0x80 + (rnd() % 0x100) as u16;
                b[SCALE_Y] = 0x80 + (rnd() % 0x100) as u16;
            }
            let mut want = vec![NONE; 512 * 1024];
            draw::execute_to(&b, &gfx, &mut want, 1024);
            let mut got = vec![NONE; 512 * 1024];
            if let Some(s) = decode(&b, &gfx, &mut scratch) {
                for y in 0..s.h as i32 {
                    for x in 0..s.w as i32 {
                        let v = s.px[(y * s.w as i32 + x) as usize];
                        if v != NONE {
                            let (px, py) = (b[XSTART] as i32 + s.dx + x, b[YSTART] as i32 + s.dy + y);
                            got[py as usize * 1024 + px as usize] = v;
                        }
                    }
                }
            }
            assert!(want == got, "blit {b:04X?}");
            assert!(scratch.0.iter().all(|&v| v == NONE));
        }
    }
}
