//! A sprite as vector mode knows it: its colour indexes unflipped and
//! their hash ([`Canon`]), the same whatever palette it is drawn with and
//! whichever way it faces; and the palette as the game loaded it
//! ([`source_palette`]), so results do not depend on fades.

use umk3_port::native::list::{Sprite, NONE};
use umk3_port::native::machine::Board;

/// Palette slots in RAM (palette_get): 40h bits each, +0 the colours'
/// source (a word count, then the colours).
const PALETTE_SLOTS: u32 = 0x0105_BB30;
const SLOT_SIZE: u32 = 0x40;
const SLOTS: u32 = 0x5A;

/// Where each palette slot's colours were loaded from (0: none known): a
/// fade changes the colours, not this; a new screen's palettes do.
pub fn slot_sources(b: &Board) -> Vec<u32> {
    let ram = |a: u32| b.ram.get(((a.wrapping_sub(0x0100_0000)) >> 4) as usize).copied().unwrap_or(0) as u32;
    (0..SLOTS).map(|s| {
        let at = PALETTE_SLOTS + s * SLOT_SIZE;
        ram(at) | ram(at + 0x10) << 16
    }).collect()
}

/// A sprite's colour indexes in a fixed orientation, and their hash.
pub struct Canon {
    pub hash: u64,
    pub w: u32,
    pub h: u32,
    /// Low bytes (colour indexes) or [`NONE`].
    pub px: Vec<u16>,
    /// The palette the sprite is drawn with (high byte of its pixels).
    pub palette: u16,
}

impl Canon {
    /// `s` as drawn by a blit with these flips, turned back unflipped.
    pub fn new(s: &Sprite, xflip: bool, yflip: bool) -> Self {
        let (w, h) = (s.w, s.h);
        let mut px = Vec::with_capacity(s.px.len());
        let mut palette = 0;
        for j in 0..h {
            let sj = if yflip { h - 1 - j } else { j };
            for i in 0..w {
                let si = if xflip { w - 1 - i } else { i };
                let v = s.px[(sj * w + si) as usize];
                if v == NONE {
                    px.push(NONE);
                } else {
                    palette = v & 0x7f00;
                    px.push(v & 0xff);
                }
            }
        }
        // FNV-1a, 64 bits, over the size and the pixels.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |b: u8| {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        };
        for b in w.to_le_bytes().into_iter().chain(h.to_le_bytes()) {
            eat(b);
        }
        for v in &px {
            for b in v.to_le_bytes() {
                eat(b);
            }
        }
        Canon { hash, w, h, px, palette }
    }

}

/// The 256 colours of palette `palette` (high byte) as the game loaded
/// them: its slot's source (ROM or RAM) for as many colours as that
/// holds, palette RAM for the rest (and for slots without a source).
/// Also a key for the source (to cache what was matched against it).
pub fn source_palette(b: &Board, palette: u16) -> ([u16; 256], u64) {
    let row = ((palette >> 8) & 0x7f) as usize;
    let mut out = [0u16; 256];
    out.copy_from_slice(&b.palette[row * 256..row * 256 + 256]);
    let slot = row as u32;
    if slot >= SLOTS {
        return (out, live_key(&out));
    }
    let ram = |a: u32| b.ram.get(((a.wrapping_sub(0x0100_0000)) >> 4) as usize).copied();
    let rd = |a: u32| -> Option<u16> {
        if a >= 0xFF80_0000 {
            b.rom.get(((a - 0xFF80_0000) >> 4) as usize).copied()
        } else if (0x0100_0000..0x0140_0000).contains(&a) {
            ram(a)
        } else {
            None
        }
    };
    let at = PALETTE_SLOTS + slot * SLOT_SIZE;
    let (Some(lo), Some(hi)) = (ram(at), ram(at + 0x10)) else { return (out, live_key(&out)) };
    let src = lo as u32 | (hi as u32) << 16;
    let Some(n) = rd(src) else { return (out, live_key(&out)) };
    let n = (n as usize).min(256);
    for (i, c) in out.iter_mut().enumerate().take(n) {
        match rd(src + 0x10 + 0x10 * i as u32) {
            Some(v) => *c = v,
            None => return (out, live_key(&out)),
        }
    }
    (out, (src as u64) << 8 | n as u64)
}

/// A key for colours read from palette RAM (no fixed source).
fn live_key(p: &[u16; 256]) -> u64 {
    let mut h: u64 = 0x8000_0000_0000_0000;
    for c in p {
        h = (h ^ *c as u64).wrapping_mul(0x0100_0000_01b3) | 0x8000_0000_0000_0000;
    }
    h
}

pub fn rgb(c: u16) -> [u8; 3] {
    let c8 = |v: u16| ((v & 31) << 3 | (v & 31) >> 2) as u8;
    [c8(c >> 10), c8(c >> 5), c8(c)]
}
