//! Setting an object's image directly (FF8079C0-FF8080E0): the parts
//! pointer, the flags and the position adjusted so the image stays
//! anchored when it changes or mirrors.

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF80_79C0, image_blit_regs_b),
    f!(0xFF80_7A30, image_blit_regs),
    f!(0xFF80_7AD0, obj_set_image_keep),
    f!(0xFF80_7AF0, obj_set_image),
    f!(0xFF80_7F00, obj_redraw_parts),
    f!(0xFF80_7F70, image_clip_setup),
];

const OFLAGS: u32 = 0xF0;
const BLIT_PARTS: u32 = 0x1A0;
const SAVED: [usize; 8] = [0, 2, 3, 4, 5, 6, 7, 9];

/// A1 = image header: A3 = its +20h long, A4 = A4's low word | its +40h
/// flags, A2 = its +0 long.
pub fn image_blit_regs_b(c: &mut Ctx) {
    let a1 = c.a[1];
    c.a[3] = c.ld(a1 + 0x20, 1);
    c.a[4] = c.zext(c.a[4], 0);
    c.a[2] = c.ld(a1 + 0x40, 0);
    c.a[4] = c.or(c.a[4], c.a[2]);
    c.a[2] = c.ld(a1, 1);
}

/// The same from +40h and +60h.
pub fn image_blit_regs(c: &mut Ctx) {
    let a1 = c.a[1];
    c.a[3] = c.ld(a1 + 0x40, 1);
    c.a[4] = c.zext(c.a[4], 0);
    c.a[2] = c.ld(a1 + 0x60, 0);
    c.a[4] = c.or(c.a[4], c.a[2]);
    c.a[2] = c.ld(a1, 1);
}

/// obj_set_image with A8's own flags.
pub fn obj_set_image_keep(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + OFLAGS, 0);
    obj_set_image(c);
}

/// A8 = object, A1 = image (in ROM; else nothing), A4 = flags (bits 0-6
/// and 15 kept, the image's +60h ORed in). Unchanged: nothing.
pub fn obj_set_image(c: &mut Ctx) {
    c.mmtm_sp(&SAVED);
    c.cmp(c.a[1], 0xFF80_0000);
    if c.c() {
        return c.mmfm_sp(&SAVED);
    }
    c.a[4] = c.and(c.a[4], 0x807F);
    c.a[2] = c.ld(c.a[1] + 0x60, 0);
    c.a[4] = c.or(c.a[4], c.a[2]);
    let a8 = c.a[8];
    c.a[5] = c.ld(a8 + OFLAGS, 0);
    c.a[3] = c.ld(a8 + BLIT_PARTS, 1);
    c.cmp(c.a[3], c.a[1]);
    if c.z() {
        c.a[4] = c.zext(c.a[4], 0);
        c.a[5] = c.zext(c.a[5], 0);
        c.cmp(c.a[5], c.a[4]);
        if c.z() {
            return c.mmfm_sp(&SAVED);
        }
    }
    change(c);
}

/// Redraw A8 with its own image and flags (A4/A5 swapped in: the anchor
/// is recomputed).
pub fn obj_redraw_parts(c: &mut Ctx) {
    c.mmtm_sp(&SAVED);
    let a8 = c.a[8];
    c.a[5] = c.ld(a8 + OFLAGS, 0);
    c.a[3] = c.ld(a8 + BLIT_PARTS, 1);
    change(c);
}

/// FF807C50: A3/A5 = the new image and flags, A1/A4 the old: the
/// position moves by the difference of the two anchors.
fn change(c: &mut Ctx) {
    c.a[5] = c.xor(c.a[5], c.a[4]);
    c.a[4] = c.xor(c.a[4], c.a[5]);
    c.a[5] = c.xor(c.a[5], c.a[4]);
    c.a[3] = c.xor(c.a[3], c.a[1]);
    c.a[1] = c.xor(c.a[1], c.a[3]);
    c.a[3] = c.xor(c.a[3], c.a[1]);
    let a8 = c.a[8];
    c.a[2] = c.ld(a8 + 0x120, 1);
    image_clip_setup(c);
    c.mmtm_sp(&[6, 7]);
    c.a[4] = c.mov(c.a[5]);
    c.a[1] = c.mov(c.a[3]);
    image_blit_regs(c);
    image_clip_setup(c);
    c.mmfm_sp(&[0, 5]);
    c.a[0] = c.sub(c.a[0], c.a[6]);
    c.a[5] = c.sub(c.a[5], c.a[7]);
    c.st_(a8 + 0x120, 1, c.a[2]);
    c.st_(a8 + 0x100, 1, c.a[3]);
    c.st_(a8 + OFLAGS, 0, c.a[4]);
    c.st_(a8 + BLIT_PARTS, 1, c.a[1]);
    c.a[6] = c.ld(a8 + 0xA0, 1);
    c.a[6] = c.add(c.a[6], c.a[5]);
    c.st_(a8 + 0xA0, 1, c.a[6]);
    c.a[7] = c.ld(a8 + 0x80, 1);
    c.a[7] = c.add(c.a[7], c.a[0]);
    c.st_(a8 + 0x80, 1, c.a[7]);
    c.mmfm_sp(&SAVED);
}

/// A1 = image, A2 = size (y:x), A4 = flags: A6 = the x anchor (16.16),
/// A7 = the y anchor, mirrored by flags bits 4 (x) and 5 (y).
pub fn image_clip_setup(c: &mut Ctx) {
    let (s2, s3) = (c.a[2], c.a[3]);
    c.a[6] = c.ld(c.a[1] + 0x20, 1);
    c.a[7] = c.clr();
    c.a[7] = c.movy(c.a[6], c.a[7]);
    c.a[6] = c.sll(c.a[6], 16);
    c.a[2] = c.sub(c.a[2], 0x10001);
    c.a[3] = c.clr();
    c.a[3] = c.movy(c.a[2], c.a[3]);
    c.a[2] = c.sll(c.a[2], 16);
    if c.btst(c.a[4], 4) {
        c.a[6] = c.neg(c.a[6]);
        c.a[6] = c.add(c.a[6], c.a[2]);
    }
    if c.btst(c.a[4], 5) {
        c.a[7] = c.neg(c.a[7]);
        c.a[7] = c.add(c.a[7], c.a[3]);
    }
    c.a[2] = s2;
    c.a[3] = s3;
}
