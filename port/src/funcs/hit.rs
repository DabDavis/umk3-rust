//! Hit detection helpers: object bounding boxes from the blit parts,
//! attack descriptors, blocking.
//!
//! Blit parts (A8.blit_parts, filled by anim_set_frame): 70h bits each,
//! +20h width, +30h height, +50h x offset, +60h y offset (from the
//! object's integer position); a 0 long ends the list.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9B_D210, obj_top_y),
    f!(0xFF9B_D380, obj_bottom_y),
    f!(0xFF9B_D500, obj_left_x),
    f!(0xFF9B_D670, obj_right_x),
    f!(0xFFAF_23D0, attack_desc),
    f!(0xFFB0_09A0, hit_motaro_check),
    f!(0xFF9B_10B0, opp_blocks),
    f!(0xFF82_3120, bl_held),
    f!(0xFFAF_F400, attack_check),
];

/// attack_check after a hit (ROM: the reaction, damage, blocking).
const ATTACK_HIT: u32 = 0xFFAF_F950;

const PART: u32 = 0x70;
const ATTACK_LISTS: u32 = 0xFFAF_2480;
const KODE_NO_BLOCKING: u32 = 0x0106_2B00;
/// IN0 (P1 low byte, P2 bits 8-14) and IN1, active low.
const IN0: u32 = 0x0187_FF80;

/// A0 = the topmost y of A8's parts.
pub fn obj_top_y(c: &mut Ctx) {
    let s = c.a;
    let a8 = c.a[8];
    c.a[1] = c.ld(a8 + 0xB0, 0);
    c.a[7] = c.ld(a8 + 0x1A0, 1);
    c.a[0] = c.movi(0xFFFF);
    loop {
        c.a[2] = c.ld(c.a[7] + 0x60, 0);
        c.a[3] = c.mov(c.a[1]);
        c.a[3] = c.sub(c.a[3], c.a[2]);
        c.cmp(c.a[3], c.a[0]);
        if !c.cc(Cc::Ge) {
            c.a[0] = c.mov(c.a[3]);
        }
        c.a[7] = c.add(c.a[7], PART);
        c.a[2] = c.ld(c.a[7], 1);
        if c.a[2] == 0 {
            break;
        }
    }
    for r in [1, 2, 3, 7] {
        c.a[r] = s[r];
    }
}

/// A1 = the lowest bottom y of A8's parts.
pub fn obj_bottom_y(c: &mut Ctx) {
    let s = c.a;
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0xB0, 0);
    c.a[7] = c.ld(a8 + 0x1A0, 1);
    c.a[1] = c.clr();
    loop {
        c.a[2] = c.ld(c.a[7] + 0x60, 0);
        c.a[3] = c.mov(c.a[0]);
        c.a[3] = c.sub(c.a[3], c.a[2]);
        c.a[2] = c.ld(c.a[7] + 0x30, 0);
        c.a[3] = c.add(c.a[3], c.a[2]);
        c.cmp(c.a[3], c.a[1]);
        if !c.cc(Cc::Le) {
            c.a[1] = c.mov(c.a[3]);
        }
        c.a[7] = c.add(c.a[7], PART);
        c.a[2] = c.ld(c.a[7], 1);
        if c.a[2] == 0 {
            break;
        }
    }
    for r in [0, 2, 3, 7] {
        c.a[r] = s[r];
    }
}

/// A2 = the leftmost x of A8's parts.
pub fn obj_left_x(c: &mut Ctx) {
    let s = c.a;
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x90, 0);
    c.a[7] = c.ld(a8 + 0x1A0, 1);
    c.a[2] = c.movi(0xFFFF);
    loop {
        c.a[4] = c.ld(c.a[7] + 0x50, 0);
        c.a[3] = c.mov(c.a[0]);
        c.a[3] = c.sub(c.a[3], c.a[4]);
        c.cmp(c.a[3], c.a[2]);
        if !c.cc(Cc::Ge) {
            c.a[2] = c.mov(c.a[3]);
        }
        c.a[7] = c.add(c.a[7], PART);
        c.a[4] = c.ld(c.a[7], 1);
        if c.a[4] == 0 {
            break;
        }
    }
    for r in [0, 1, 3, 4, 7] {
        c.a[r] = s[r];
    }
}

/// A3 = the rightmost x of A8's parts.
pub fn obj_right_x(c: &mut Ctx) {
    let s = c.a;
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x90, 0);
    c.a[7] = c.ld(a8 + 0x1A0, 1);
    c.a[3] = c.movi(0xFFFF_EC78);
    loop {
        c.a[2] = c.ld(c.a[7] + 0x50, 0);
        c.a[4] = c.mov(c.a[0]);
        c.a[4] = c.sub(c.a[4], c.a[2]);
        c.a[2] = c.ld(c.a[7] + 0x20, 0);
        c.a[4] = c.add(c.a[4], c.a[2]);
        c.cmp(c.a[4], c.a[3]);
        if !c.cc(Cc::Le) {
            c.a[3] = c.mov(c.a[4]);
        }
        c.a[7] = c.add(c.a[7], PART);
        c.a[2] = c.ld(c.a[7], 1);
        if c.a[2] == 0 {
            break;
        }
    }
    for r in [0, 1, 2, 4, 7] {
        c.a[r] = s[r];
    }
}

/// A0 = attack id, A8 = attacker: A0 = its descriptor (attack_lists).
pub fn attack_desc(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[1] = c.sll(c.a[1], 5);
    c.a[1] = c.add(c.a[1], ATTACK_LISTS);
    c.a[1] = c.ld(c.a[1], 1);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 1);
}

/// attack_check's victim box A0-A3 (top, bottom, left, right), A4 = its
/// width, A10 = the victim: with A6 bit 0, Motaro's box is shrunk
/// vertically by 1/8 and moved 25h toward his back; every box is narrowed
/// by 3/8 of its width on each side.
pub fn hit_motaro_check(c: &mut Ctx) {
    if !c.btst(c.a[6], 0) {
        return;
    }
    let a10 = c.a[10];
    c.a[14] = c.ld(a10 + 0x1F0, 0);
    c.cmp(c.a[14], 0x18);
    if c.a[14] == 0x18 {
        c.a[5] = c.mov(c.a[1]);
        c.a[5] = c.sub(c.a[5], c.a[0]);
        c.a[5] = c.abs(c.a[5]);
        c.a[5] = c.sra(c.a[5], 3);
        c.a[0] = c.add(c.a[0], c.a[5]);
        c.a[1] = c.sub(c.a[1], c.a[5]);
        c.a[5] = c.movi(0x25);
        c.a[14] = c.ld(a10 + 0xF0, 0);
        if c.btst(c.a[14], 4) {
            c.a[5] = c.neg(c.a[5]);
        }
        c.a[2] = c.add(c.a[2], c.a[5]);
        c.a[3] = c.add(c.a[3], c.a[5]);
    }
    let s7 = c.a[7];
    c.a[7] = c.mov(c.a[4]);
    c.a[7] = c.srl(c.a[7], 3);
    c.a[4] = c.srl(c.a[4], 2);
    c.a[4] = c.add(c.a[4], c.a[7]);
    c.a[2] = c.add(c.a[2], c.a[4]);
    c.a[3] = c.sub(c.a[3], c.a[4]);
    c.a[7] = s7;
}

/// C set when the opponent blocks this attack (A5 bit 1: unblockable
/// low?): a CPU opponent in its block action (700h, 701h crouching), a
/// human one standing and holding BL. B1 = 1 for a crouch block (CPU) or
/// a human not holding down (stick bit 1).
pub fn opp_blocks(c: &mut Ctx) {
    c.b[1] = c.clr();
    c.a[0] = c.ld(KODE_NO_BLOCKING, 0);
    if c.a[0] != 0 {
        return c.setc(false);
    }
    super::obj::opp_is_human(c);
    if !c.c() {
        c.a[1] = c.ld(c.a[0] + 0x1F0, 0);
        c.cmp(c.a[1], 0x700);
        if c.a[1] == 0x700 {
            return c.setc(true);
        }
        c.cmp(c.a[1], 0x701);
        if c.a[1] == 0x701 {
            c.b[1] = c.movk(1);
            return c.setc(true);
        }
        return c.setc(false);
    }
    super::obj::opp_grounded(c);
    if c.c() {
        return c.setc(false);
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x160, 0);
    if c.btst(c.a[0], 2) {
        return c.setc(false);
    }
    let s13 = c.a[13];
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    bl_held(c);
    c.a[13] = s13;
    if !c.c() {
        return c.setc(false);
    }
    c.a[10] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[10] + 0x100, 1);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[0] = c.not(c.a[0]);
    if c.btst(c.a[0], 1) {
        c.b[1] = c.movk(1);
        return c.setc(true);
    }
    let low = c.btst(c.a[5], 1);
    c.setc(!low);
}

/// C set when the side of process A13 (id 1: P1) holds BL.
pub fn bl_held(c: &mut Ctx) {
    c.a[0] = c.ld(IN0, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[1] = c.ld(c.a[13] + 0x20, 0);
    c.cmp(c.a[1], 1);
    let m = if c.a[1] == 1 { 0x20 } else { 0x2000 };
    c.a[0] = c.and(c.a[0], m);
    let held = c.a[0] != 0;
    c.setc(held);
}

/// A0 = attack id, A8 = attacker, A13 = its process: does the attack's
/// box (descriptor: x, y offsets and far corner, reaction, damage, flags)
/// overlap the opponent's (narrowed by hit_motaro_check)? No: C clear.
/// Yes: the rest is ROM (FFAFF950: reaction, damage, C set).
pub fn attack_check(c: &mut Ctx) {
    c.b[1] = c.clr();
    attack_desc(c);
    c.mmtm_sp(&[0, 10, 11]);
    c.b[2] = c.clr();
    let a13 = c.a[13];
    c.a[1] = c.ld(a13 + 0x140, 1);
    c.a[1] = c.ld(c.a[1] + 0x160, 0);
    if c.btst(c.a[1], 8) {
        return miss(c);
    }
    let f0 = c.fsize(0);
    let next = |c: &mut Ctx| {
        let v = c.ld(c.a[0], 0);
        c.a[0] = c.a[0].wrapping_add(f0);
        v
    };
    c.a[1] = next(c);
    c.a[2] = next(c);
    c.a[3] = next(c);
    c.a[4] = next(c);
    c.a[11] = next(c);
    c.a[7] = next(c);
    c.a[5] = next(c);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[5]);
    c.wl(a, v);
    c.a[1] = c.neg(c.a[1]);
    let a8 = c.a[8];
    c.a[5] = c.ld(a8 + 0xF0, 0);
    if !c.btst(c.a[5], 4) {
        c.a[1] = c.neg(c.a[1]);
        c.a[1] = c.sub(c.a[1], c.a[3]);
    }
    // MMTM SP,A1-A3 ... MMFM SP,A1-A3 around these loads
    c.mmtm_sp(&[1, 2, 3]);
    c.a[5] = c.ld(a8 + 0xB0, 0);
    c.a[6] = c.ld(a8 + 0x90, 0);
    c.mmfm_sp(&[1, 2, 3]);
    c.a[1] = c.add(c.a[1], c.a[6]);
    c.a[2] = c.add(c.a[2], c.a[5]);
    c.a[3] = c.add(c.a[3], c.a[1]);
    c.a[4] = c.add(c.a[4], c.a[2]);
    c.a[2] = c.sll(c.a[2], 16);
    c.a[1] = c.movy(c.a[2], c.a[1]);
    c.a[4] = c.sll(c.a[4], 16);
    c.a[3] = c.movy(c.a[4], c.a[3]);
    c.mmtm_sp(&[1, 3]);
    c.a[10] = c.ld(a13 + 0x140, 1);
    c.mmtm_sp(&[7, 8]);
    c.a[8] = c.mov(c.a[10]);
    obj_top_y(c);
    obj_bottom_y(c);
    obj_left_x(c);
    obj_right_x(c);
    c.mmfm_sp(&[7, 8]);
    c.a[4] = c.mov(c.a[3]);
    c.a[4] = c.sub(c.a[4], c.a[2]);
    c.a[4] = c.abs(c.a[4]);
    let a = c.a[12];
    c.a[6] = c.rl(a);
    c.a[12] = c.a[12].wrapping_add(0x20);
    hit_motaro_check(c);
    c.a[0] = c.sll(c.a[0], 16);
    c.a[2] = c.movy(c.a[0], c.a[2]);
    c.a[1] = c.sll(c.a[1], 16);
    c.a[3] = c.movy(c.a[1], c.a[3]);
    c.mmfm_sp(&[4, 5]);
    c.cmpxy(c.a[2], c.a[5]);
    if !c.c() || !c.cc(Cc::Vs) {
        return miss(c);
    }
    c.cmpxy(c.a[3], c.a[4]);
    if c.cc(Cc::Lt) || c.cc(Cc::Ls) {
        return miss(c);
    }
    c.jump = Some(ATTACK_HIT);
}

/// FFAFFCF0: CLRC; MMFM SP,A0,A10,A11.
fn miss(c: &mut Ctx) {
    c.setc(false);
    c.mmfm_sp(&[0, 10, 11]);
}
