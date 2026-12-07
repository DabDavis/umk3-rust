//! The tower screen (FFA86430-): the climbing tower's items are chains of
//! objects (a head, then objects linked through +0 that each point at a
//! partner through +20h), placed and scaled every frame as it scrolls.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[f!(0xFFA8_6430, tower_item_place)];

const PARTNER: u32 = 0x20;
const XPOS_INT: u32 = 0x90;
const YPOS_INT: u32 = 0xB0;
const SCALE: u32 = 0x180;
const TOWER_Y: u32 = 0x0106_2ED0;

/// A8 = the chain's head, A1 = its index, A2 = centre x, A9 = scale, A10 =
/// width, A11 = row height. The first object goes at the tower's y less A1
/// rows; the rest stack A11 below each other, each partner offset by
/// 6C00h/scale, 1600h/scale. A chain off screen in x is cut (head's link
/// cleared).
pub fn tower_item_place(c: &mut Ctx) {
    c.mmtm_sp(&[1, 3]);
    c.a[7] = c.mov(c.a[8]);
    let h = c.a[8];
    c.a[8] = c.ld(h, 1);
    if !c.z() {
        place(c);
    }
    c.mmfm_sp(&[1, 3]);
}

fn place(c: &mut Ctx) {
    c.a[14] = c.ld(TOWER_Y, 1);
    c.a[14] = c.sra(c.a[14], 0x10);
    c.a[1] = c.mpys(c.a[11], c.a[1]) as u32;
    c.a[14] = c.sub(c.a[14], c.a[1]);
    let o = c.a[8];
    c.st_(o + YPOS_INT, 0, c.a[14]);
    c.a[14] = c.mov(c.a[2]);
    c.a[1] = c.mov(c.a[10]);
    c.a[1] = c.srl(c.a[1], 1);
    c.a[14] = c.sub(c.a[14], c.a[1]);
    c.st_(o + XPOS_INT, 0, c.a[14]);
    c.cmp(c.a[14], 0x180);
    let off = if c.cc(Cc::Gt) {
        true
    } else {
        c.a[14] = c.add(c.a[14], c.a[10]);
        c.cmp(c.a[14], 0x18);
        c.cc(Cc::Lt)
    };
    if off {
        c.a[0] = c.clr();
        let h = c.a[7];
        c.st_(h, 1, c.a[0]);
        return;
    }
    c.a[0] = c.ld(o + PARTNER, 1);
    loop {
        let (o, p) = (c.a[8], c.a[0]);
        c.st_(o + SCALE, 1, c.a[9]);
        c.st_(p + SCALE, 1, c.a[9]);
        c.a[3] = c.mov(c.a[9]);
        c.a[3] = c.zext(c.a[3], 0);
        c.a[1] = c.movi(0x6C);
        c.a[1] = c.sll(c.a[1], 8);
        c.a[1] = c.divs_odd(c.a[3], c.a[1]);
        c.a[14] = c.ld(o + XPOS_INT, 0);
        c.a[14] = c.add(c.a[14], c.a[1]);
        c.st_(p + XPOS_INT, 0, c.a[14]);
        c.a[1] = c.movk(0x16);
        c.a[1] = c.sll(c.a[1], 8);
        c.a[1] = c.divs_odd(c.a[3], c.a[1]);
        c.a[14] = c.ld(o + YPOS_INT, 0);
        c.a[14] = c.add(c.a[14], c.a[1]);
        c.st_(p + YPOS_INT, 0, c.a[14]);
        c.a[7] = c.mov(c.a[8]);
        c.a[8] = c.ld(o, 1);
        let n = c.a[8];
        c.a[0] = c.ld(n + PARTNER, 1);
        if c.z() {
            return;
        }
        c.mvm(o + XPOS_INT, n + XPOS_INT, 0);
        c.a[14] = c.ld(o + YPOS_INT, 0);
        c.a[14] = c.add(c.a[14], c.a[11]);
        c.st_(n + YPOS_INT, 0, c.a[14]);
    }
}
