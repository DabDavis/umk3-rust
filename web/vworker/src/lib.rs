//! Vector mode's sprites made in a Web Worker, off the game's thread:
//! web/page/vworker.js calls [`make`] for each job the game posts.

use wasm_bindgen::prelude::*;

/// Sprite `idx` (`w` x `h` colour indexes, 0xffff transparent) made HD
/// with palette `pal` (256 RGB triples): its width, height, then the
/// texels ([`umk3_vector::HdTexels`]).
#[wasm_bindgen]
pub fn make(w: u32, h: u32, idx: &[u16], pal: &[u8]) -> Vec<u32> {
    let pal: Vec<[u8; 3]> = pal.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let t = umk3_vector::hd_texels(w, h, idx, &pal);
    let mut out = Vec::with_capacity(2 + t.px.len());
    out.push(t.w);
    out.push(t.h);
    out.extend_from_slice(&t.px);
    out
}
