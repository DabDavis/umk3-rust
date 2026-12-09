//! The renderer's blitter work done from the DMA interrupt: the fighters'
//! shadows (FF801480), drawn straight to the blitter line by line.

use crate::ctx::{Cc, Ctx, ST_N};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF80_1480, fighter_shadow),
];

const VIDEO_CONTROL: u32 = 0x01B0_0000;
/// The RAM copy of VIDEO_CONTROL.
const VIDEO_CONTROL_COPY: u32 = 0x0105_BB10;
const SCROLL_X_PX: u32 = 0x0105_DAE0;
const FLOOR_Y: u32 = 0x0105_F460;
/// The blitter's width register (written directly, not through A3-A12).
const DMA_WIDTH: u32 = 0x01A0_0060;
/// A blit part's image that has no shadow.
const NO_SHADOW_IMAGE: u32 = 0x0A17_CE6A;

const OBJ_XPOS_HI: u32 = 0x90;
const OBJ_YPOS_HI: u32 = 0xB0;
const OBJ_FLAGS: u32 = 0x160;
const OBJ_BLIT_PARTS: u32 = 0x1A0;

/// SETF fs,fe,0.
fn setf0(c: &mut Ctx, fs: u32, fe: bool) {
    c.st = (c.st & !0x3f) | (fs & 0x1f) | (fe as u32) << 5;
}

/// MOVE *B0,B3,0 / JRN: wait while the blitter is busy.
fn blit_wait(c: &mut Ctx) {
    loop {
        c.b[3] = c.ld(c.b[0], 0);
        if !c.flag(ST_N) {
            break;
        }
    }
}

/// A8 = a fighter (flags bit 4: has a shadow). Set up by video_init_regs:
/// A3 = the blitter's command register, A6 its y, A7 its x, A12 its
/// source; B0 its status; A5 the screen offset; B1 scroll_y; B7 the
/// shadow's y offset. Each of the fighter's blit parts (70h apart, ended
/// by 0) is squashed to a quarter of its height: one blitter line per
/// 4 source lines, the source stepped past 4 rows of packed pixels each
/// time. Facing (the first part's image address) flips the screen's x
/// draw direction in VIDEO_CONTROL.
pub fn fighter_shadow(c: &mut Ctx) {
    let a8 = c.a[8];
    crate::native::frame::shadow_owner(a8);
    c.a[0] = c.ld(a8.wrapping_add(OBJ_FLAGS), 0);
    if !c.btst(c.a[0], 4) {
        return;
    }
    c.a[9] = c.ld(a8.wrapping_add(OBJ_BLIT_PARTS), 1);
    c.a[2] = c.movi(0x0200_0000);
    c.a[13] = c.clr();
    c.a[0] = c.ld(c.a[9], 1);
    c.cmp(c.a[0], 0x0400_0000);
    if !c.cc(Cc::Lt) {
        c.a[2] = c.neg(c.a[2]);
        c.a[13] = c.movi(0x100);
    }
    c.a[0] = c.ld(VIDEO_CONTROL_COPY, 0);
    c.a[0] = c.and(c.a[0], 0xFFFF_FEFF);
    c.a[0] = c.or(c.a[0], c.a[13]);
    c.st_(VIDEO_CONTROL, 0, c.a[0]);
    c.st_(VIDEO_CONTROL_COPY, 0, c.a[0]);
    c.a[13] = c.ld(a8.wrapping_add(OBJ_YPOS_HI), 0);
    c.a[0] = c.ld(a8.wrapping_add(OBJ_XPOS_HI), 0);
    c.a[0] = c.zext(c.a[0], 0);
    c.a[13] = c.sll(c.a[13], 0x10);
    c.a[0] = c.or(c.a[0], c.a[13]);
    c.a[14] = c.mov(c.b[1]);
    c.a[13] = c.ld(SCROLL_X_PX, 0);
    c.a[13] = c.zext(c.a[13], 0);
    c.a[13] = c.or(c.a[13], c.a[14]);
    c.a[0] = c.subxy(c.a[0], c.a[13]);
    c.b[4] = c.mov(c.a[0]);
    c.a[14] = c.ld(FLOOR_Y, 0);
    c.a[14] = c.sll(c.a[14], 0x10);
    c.a[14] = c.subxy(c.a[14], c.a[13]);
    c.b[2] = c.mov(c.a[14]);
    c.b[2] = c.srl(c.b[2], 0x10);
    c.b[2] = c.add(c.b[2], c.b[7]);
    c.b[2] = c.sll(c.b[2], 0x10);
    loop {
        c.a[10] = c.ld(c.a[9], 1);
        if c.z() {
            return;
        }
        c.cmp(c.a[10], NO_SHADOW_IMAGE);
        if !c.z() {
            shadow_part(c);
        }
        c.a[9] = c.add(c.a[9], 0x70);
    }
}

/// One blit part (A9; A10 its image): its lines' x from the part's
/// offset (A9+50h), y running down from the floor, all blitted.
fn shadow_part(c: &mut Ctx) {
    let a9 = c.a[9];
    c.a[10] = c.add(c.a[10], c.a[2]);
    c.a[0] = c.mov(c.b[4]);
    c.a[13] = c.ld(a9.wrapping_add(0x50), 1);
    c.a[0] = c.subxy(c.a[0], c.a[13]);
    c.a[13] = c.mov(c.b[2]);
    c.a[13] = c.subxy(c.a[13], c.a[0]);
    c.a[13] = c.srl(c.a[13], 0x10);
    c.a[13] = c.sll(c.a[13], 0xE);
    c.a[14] = c.mov(c.b[2]);
    c.a[14] = c.subxy(c.a[14], c.a[13]);
    c.a[0] = c.movy(c.a[14], c.a[0]);
    c.a[13] = c.ld(a9.wrapping_add(0x30), 0);
    c.a[13] = c.srl(c.a[13], 2);
    c.b[5] = c.mov(c.a[13]);
    c.a[11] = c.ld(a9.wrapping_add(0x20), 0);
    c.st_(DMA_WIDTH, 0, c.a[11]);
    c.a[14] = c.ld(a9.wrapping_add(0x40), 0);
    if c.btst(c.a[14], 4) {
        c.a[0] = c.addxy(c.a[0], c.a[11]);
        c.a[0] = c.dec(c.a[0], 1);
    }
    c.a[1] = c.mov(c.a[14]);
    c.a[4] = c.mov(c.a[14]);
    c.a[1] = c.sll(c.a[1], 0x14);
    c.a[1] = c.srl(c.a[1], 0x1E);
    c.a[4] = c.sll(c.a[4], 0x16);
    c.a[4] = c.srl(c.a[4], 0x1E);
    c.a[14] = c.or(c.a[14], 0x8008);
    c.a[0] = c.addxy(c.a[0], c.a[5]);
    c.st_(c.a[7], 0, c.a[0]);
    c.a[0] = c.srl(c.a[0], 0x10);
    loop {
        blit_wait(c);
        c.a[10] = c.sub(c.a[10], c.a[2]);
        c.st_(c.a[12], 1, c.a[10]);
        c.a[10] = c.add(c.a[10], c.a[2]);
        c.st_(c.a[6], 0, c.a[0]);
        c.st_(c.a[3], 0, c.a[14]);
        c.b[5] = c.b[5].wrapping_sub(1);
        if c.b[5] == 0 {
            break;
        }
        blit_wait(c);
        c.a[0] = c.inc(c.a[0], 1);
        c.b[3] = c.movk(4);
        setf0(c, 8, false);
        // skip 4 rows: each row's first byte packs its left / right
        // zero-pixel skips (scaled by A4 / A1); the row is A11 less
        // those pixels, 6 bits each
        while c.b[3] != 0 {
            c.a[8] = c.ld(c.a[10], 0);
            c.a[10] = c.a[10].wrapping_add(8);
            c.a[13] = c.mov(c.a[8]);
            c.a[13] = c.sll(c.a[13], 0x1C);
            c.a[13] = c.srl(c.a[13], 0x1C);
            c.a[13] = c.sll(c.a[13], c.a[4]);
            c.a[8] = c.srl(c.a[8], 4);
            c.a[8] = c.sll(c.a[8], c.a[1]);
            c.a[13] = c.add(c.a[13], c.a[8]);
            c.a[8] = c.mov(c.a[11]);
            c.a[8] = c.sub(c.a[8], c.a[13]);
            c.a[8] = c.sll(c.a[8], 1);
            c.a[10] = c.add(c.a[10], c.a[8]);
            c.a[8] = c.sll(c.a[8], 1);
            c.a[10] = c.add(c.a[10], c.a[8]);
            c.b[3] = c.b[3].wrapping_sub(1);
        }
        setf0(c, 0x10, true);
    }
    blit_wait(c);
    c.a[0] = c.inc(c.a[0], 1);
    c.st_(c.a[6], 0, c.a[0]);
    c.a[0] = c.dec(c.a[0], 1);
    c.st_(c.a[3], 0, c.a[14]);
}
