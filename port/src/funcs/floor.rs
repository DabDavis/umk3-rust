//! The floor (FF800000-FF800510): an entry in the display list builder's
//! table. Each frame it scrolls the floor and emits one display-list row
//! per scanline band, each row's x shifted by the floor's slant.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF80_0000, floor_draw),
    f!(0xFF80_0160, floor_rows),
    f!(0xFF96_22E0, floor_hook_std),
];

const FLOOR_ON: u32 = 0x0105_F360;
const FLOOR_SLANT: u32 = 0x0105_F370;
const FLOOR_X: u32 = 0x0105_F390;
const FLOOR_TOP: u32 = 0x0105_F3B0;
const FLOOR_ROWS: u32 = 0x0105_F3C0;
const FLOOR_IMAGE: u32 = 0x0105_F3E0;
const FLOOR_HOOK: u32 = 0x0105_F400;
const FLOOR_SRC: u32 = 0x0105_F420;
const FLOOR_SCROLL: u32 = 0x0105_F440;
const SHAKE_Y: u32 = 0x0105_D8A0;
const FLOOR_HOOK_STD: u32 = 0xFF96_22E0;

/// CALL from the list builder (A1 = the display list, B13 = entries in
/// it, A5 = the screen offset): nothing while the floor is off.
pub fn floor_draw(c: &mut Ctx) {
    c.a[2] = c.ld(FLOOR_ON, 0);
    if c.z() {
        return;
    }
    c.mmtm_sp(&[3, 14]);
    c.a[9] = c.ld(FLOOR_SCROLL, 1);
    let p = c.a[9];
    c.a[9] = c.ld(p, 1);
    c.a[10] = c.ld(FLOOR_X, 1);
    c.a[10] = c.sub(c.a[10], c.a[9]);
    c.st_(FLOOR_X, 1, c.a[10]);
    c.a[0] = c.ld(FLOOR_HOOK, 1);
    if c.a[0] == FLOOR_HOOK_STD {
        floor_hook_std(c);
    } else {
        c.jump = Some(c.a[0]);
    }
}

/// The usual hook: the slant moves by the scroll / 80h.
pub fn floor_hook_std(c: &mut Ctx) {
    c.a[11] = c.ld(FLOOR_SLANT, 1);
    c.a[9] = c.sra(c.a[9], 7);
    c.a[11] = c.sub(c.a[11], c.a[9]);
    c.st_(FLOOR_SLANT, 1, c.a[11]);
    floor_rows(c);
}

/// A10 = x (16.16), A11 = slant per row. One entry of 60h bits per row
/// (image, size 1x1 scaled, A6 constant control, position, source),
/// pushed below A1 as MMTM A1,A2,A3,A6-A9 does.
pub fn floor_rows(c: &mut Ctx) {
    c.st_(FLOOR_SLANT, 1, c.a[11]);
    c.b[4] = c.ld(FLOOR_ROWS, 0);
    c.b[6] = c.ld(FLOOR_TOP, 0);
    c.b[3] = c.ld(SHAKE_Y, 0);
    c.b[6] = c.sub(c.b[6], c.b[3]);
    c.cmp(c.b[6], 0xFE);
    if !c.cc(Cc::Gt) {
        c.b[6] = c.sll(c.b[6], 0x10);
        c.a[8] = c.ld(FLOOR_SRC, 1);
        c.a[2] = c.movi(0x0100_0100);
        c.a[3] = c.ld(FLOOR_IMAGE, 1);
        c.a[6] = c.movi(0x1_0190);
        c.a[9] = c.movi(0xE002_0000);
        c.a[12] = c.movi(0x1C20);
        c.b[2] = c.movi(0x1_0000);
        loop {
            c.a[13] = c.mov(c.b[6]);
            c.a[7] = c.clr();
            c.a[7] = c.movy(c.a[13], c.a[7]);
            c.a[7] = c.addxy(c.a[7], c.a[5]);
            c.b[1] = c.mov(c.a[8]);
            c.a[13] = c.mov(c.a[10]);
            c.a[13] = c.sra(c.a[13], 0x10);
            c.a[13] = c.sll(c.a[13], 1);
            c.a[0] = c.mov(c.a[13]);
            c.a[13] = c.sll(c.a[13], 1);
            c.a[0] = c.add(c.a[0], c.a[13]);
            c.a[8] = c.sub(c.a[8], c.a[0]);
            for r in [2, 3, 6, 7, 8, 9] {
                c.a[1] = c.a[1].wrapping_sub(0x20);
                let (a, v) = (c.a[1], c.a[r]);
                c.wl(a, v);
            }
            crate::native::frame::tag_entry(c.a[1], crate::native::frame::TAG_FLOOR | c.b[4] as u64);
            c.b[13] = c.inc(c.b[13], 1);
            c.a[8] = c.mov(c.b[1]);
            c.a[8] = c.add(c.a[8], c.a[12]);
            c.a[10] = c.add(c.a[10], c.a[11]);
            c.b[6] = c.add(c.b[6], c.b[2]);
            c.b[4] = c.b[4].wrapping_sub(1);
            if c.b[4] == 0 {
                break;
            }
        }
    }
    c.mmfm_sp(&[3, 14]);
}
