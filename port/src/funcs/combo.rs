//! The end of a combo (combo_end, FF9AECE0): the hit-count display for 2+
//! hits, then the fighter's attack state cleared.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9A_ECE0, combo_end),
    f!(0xFF9A_EF90, combo_end_tail),
    f!(0xFFB3_B6C0, spawn_misc_proc),
    f!(0xFFB0_41B0, flags_200_by_char),
    f!(0xFFB0_4340, fighter_palette),
];

const HIT_COUNT: u32 = 0x390;
const HIT_DAMAGE: u32 = 0x370;

/// A0 = misc process number: create it (class 100h) from the table at
/// FFB3B760; A0 = it.
pub fn spawn_misc_proc(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFB3_B760);
    c.a[1] = c.movi(0x100);
    c.a[7] = c.ld(c.a[0], 1);
    super::process::process_create(c);
}

/// Characters from 0Bh on get flags bit 9 (flags_set_200), the others
/// lose it.
pub fn flags_200_by_char(c: &mut Ctx) {
    c.a[14] = c.movi(0xFF9B_00D0);
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0xB);
    if !c.c() {
        c.a[14] = c.movi(0xFF9B_0130);
        return super::obj::flags_set_200(c);
    }
    super::obj::flags_clr_200(c);
}

/// A palette change pending (+210h bit 5): the main or alternate palette
/// (ROM, FFB04380).
pub fn fighter_palette(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    if c.btst(c.a[0], 5) {
        c.jump = Some(0xFFB0_4380);
    }
}

/// 2+ hits: misc process Dh shows the count (+60h) and the damage in
/// percent of a full bar (A6h, +80h). Then hits, blocks, damage, action
/// and attack are cleared.
pub fn combo_end(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[5] = c.ldb(a13 + HIT_COUNT);
    c.cmp(c.a[5], 2);
    if !c.cc(Cc::Lt) {
        c.a[0] = c.movi(0xD);
        if c.call(spawn_misc_proc, 0xFF9A_ED80) {
            return;
        }
        c.st_(c.a[0] + 0x60, 1, c.a[5]);
        c.a[1] = c.ld(a13 + HIT_DAMAGE, 0);
        c.a[7] = c.movi(0xA6);
        c.a[1] = c.sll(c.a[1], 16);
        c.a[1] = c.divs_odd(c.a[7], c.a[1]);
        c.a[3] = c.movi(0x64);
        c.a[1] = c.mpys(c.a[3], c.a[1]) as u32;
        c.a[1] = c.srl(c.a[1], 16);
        c.st_(c.a[0] + 0x80, 1, c.a[1]);
    }
    c.a[0] = c.clr();
    c.stb(a13 + HIT_COUNT, 0);
    c.stb(a13 + 0x388, 0);
    c.stb(a13 + 0x380, 0);
    c.st_(a13 + HIT_DAMAGE, 0, 0);
    c.st_(a13 + 0x1F0, 0, 0);
    c.st_(a13 + 0x350, 0, 0);
    if c.call(flags_200_by_char, 0xFF9A_EF60) {
        return;
    }
    if c.call(fighter_palette, 0xFF9A_EF90) {
        return;
    }
    combo_end_tail(c);
}

/// The attached object gone; flags bits 2, 3, 8, 10-12 off, bit 4 on
/// unless bit 5; oflags bit 5 off; process flags bits 1-4 off.
pub fn combo_end_tail(c: &mut Ctx) {
    super::obj::delete_attached_obj(c);
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[4] = c.ld(a8 + 0x160, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FEF3);
    c.a[4] = c.and(c.a[4], 0xFFFF_E3FF);
    if !c.btst(c.a[4], 5) {
        c.a[4] = c.or(c.a[4], 0x10);
    }
    c.st_(a8 + 0x160, 0, c.a[4]);
    c.a[4] = c.ld(a8 + 0xF0, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFDF);
    c.st_(a8 + 0xF0, 0, c.a[4]);
    c.a[4] = c.ld(a13 + 0x210, 0);
    for m in [0xFFFF_FFEF, 0xFFFF_FFFB, 0xFFFF_FFF7, 0xFFFF_FFFD] {
        c.a[4] = c.and(c.a[4], m);
    }
    c.st_(a13 + 0x210, 0, c.a[4]);
}
