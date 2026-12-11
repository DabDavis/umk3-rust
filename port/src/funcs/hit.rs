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
    f!(0xFFAF_F3E0, attack_test),
    f!(0xFFAF_F3C0, attack_check_desc),
    f!(0xFFAF_F950, attack_hit),
    f!(0xFFB0_00B0, damage_player),
    f!(0xFFB0_0290, damage_player_hooked),
    f!(0xFFB0_03E0, damage_char_hook),
    f!(0xFFB0_07A0, damage_3_4),
    f!(0xFF9A_F330, opp_hit_damage_add),
    f!(0xFF82_67E0, opp_handler_p),
    f!(0xFFAF_FD30, opp_proc_restart),
    f!(0xFF9B_8D60, opp_process_set_entry),
    f!(0xFF9B_4FE0, side_health),
    f!(0xFF9A_F4C0, opp_hit_count_inc),
    f!(0xFF9B_2B50, damage_obj),
    f!(0xFF9A_F410, opp_hit_count_dec),
    f!(0xFF9A_F3D0, hit_count_dec),
];

const P1_HEALTH: u32 = 0x0106_0A60;
const P2_HEALTH: u32 = 0x0106_1610;
const P1_OBJ: u32 = 0x0106_09D0;
const P2_OBJ: u32 = 0x0106_1580;
const HIT_REACTIONS: u32 = 0xFFAD_5C40;
const BLOCK_REACTIONS: u32 = 0xFFAE_F440;
/// Bits 0/1: P1/P2 got the "danger" low-health warning.
const DANGER_SHOWN: u32 = 0x0106_2180;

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
    attack_check_b1(c);
}

/// attack_check with B1 = 1.
pub fn attack_test(c: &mut Ctx) {
    c.b[1] = c.movk(1);
    attack_check_b1(c);
}

fn attack_check_b1(c: &mut Ctx) {
    attack_desc(c);
    attack_check_body(c);
}

/// attack_check with B1 = 0 and A0 already the attack's descriptor.
pub fn attack_check_desc(c: &mut Ctx) {
    c.b[1] = c.clr();
    attack_check_body(c);
}

fn attack_check_body(c: &mut Ctx) {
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
    attack_hit(c);
}

/// FFAFFCF0: CLRC; MMFM SP,A0,A10,A11.
fn miss(c: &mut Ctx) {
    c.setc(false);
    c.mmfm_sp(&[0, 10, 11]);
}

/// The attack connected (B1: a crouch block by the CPU, already handled):
/// the opponent's stand handler, its action noted at +360h; blocked: the
/// block reaction and the chip damage (A7 low byte) unless that kills;
/// else the damage (A7 bits 8-15) and the hit reaction (A11 bits 8-15).
/// C set.
pub fn attack_hit(c: &mut Ctx) {
    c.b[1] = c.mov(c.b[1]);
    if !c.z() {
        return hit_done(c);
    }
    opp_handler_p(c);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x170, 1);
    c.mvm(a13 + 0x1F0, c.a[0] + 0x360, 0);
    c.a[5] = c.mov(c.a[6]);
    c.a[6] = c.clr();
    c.a[0] = c.ld(a13 + 0x140, 1);
    c.a[1] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[1], c.a[0]);
    if !c.z() {
        c.a[6] = c.movk(1);
    }
    opp_blocks(c);
    if c.c() {
        c.a[10] = c.mov(c.a[7]);
        c.a[10] = c.sll(c.a[10], 24);
        c.a[10] = c.srl(c.a[10], 24);
        let s8 = c.a[8];
        c.a[8] = c.ld(a13 + 0x140, 1);
        c.a[3] = c.ld(c.a[8] + 0x1F0, 0);
        side_health(c);
        c.a[8] = s8;
        c.a[0] = c.sub(c.a[0], c.a[10]);
        if !c.cc(Cc::Mi) && !c.z() {
            c.b[2] = c.movk(1);
            c.a[11] = c.sll(c.a[11], 24);
            c.a[11] = c.srl(c.a[11], 19);
            c.a[11] = c.add(c.a[11], BLOCK_REACTIONS);
            c.a[7] = c.ld(c.a[11], 1);
            c.a[0] = c.ld(a13 + 0x170, 1);
            if c.call(super::process::process_set_entry, 0xFFB0_0080) {
                return;
            }
            if c.call(damage_player, 0xFFB0_00A0) {
                return;
            }
            return hit_done(c);
        }
    }
    c.a[10] = c.mov(c.a[7]);
    c.a[10] = c.sll(c.a[10], 16);
    c.a[10] = c.srl(c.a[10], 24);
    if c.call(damage_player, 0xFFAF_FB30) {
        return;
    }
    c.a[14] = c.mov(c.a[10]);
    opp_hit_damage_add(c);
    c.a[0] = c.ld(a13 + 0x170, 1);
    c.a[0] = c.ld(c.a[0] + 0x370, 0);
    c.a[2] = c.movi(0xA6);
    c.a[1] = c.ld(P2_HEALTH, 0);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.cmp(c.a[2], c.a[0]);
    if !c.z() {
        c.a[2] = c.mov(c.a[2]);
    }
    c.a[11] = c.sll(c.a[11], 16);
    c.a[11] = c.srl(c.a[11], 24);
    c.a[11] = c.sll(c.a[11], 5);
    c.a[11] = c.add(c.a[11], HIT_REACTIONS);
    c.a[7] = c.ld(c.a[11], 1);
    if c.call(opp_proc_restart, 0xFFAF_FCD0) {
        return;
    }
    hit_done(c);
}

/// FFAFFCD0: SETC; MMFM SP,A0,A10,A11.
fn hit_done(c: &mut Ctx) {
    c.setc(true);
    c.mmfm_sp(&[0, 10, 11]);
}

/// A10 = damage to side A6 (0 P1, 1 P2): the character hook, halved
/// (flags bit 11) or quartered (bit 12, at least 1), off the health
/// (not below 0). C set: no health left (or none before). Else, at 6 or
/// less for the first time, misc process 27h (the danger warning).
pub fn damage_player(c: &mut Ctx) {
    c.a[0] = c.ld(P1_HEALTH, 0);
    if c.z() {
        return c.setc(true);
    }
    c.a[0] = c.ld(P2_HEALTH, 0);
    if c.z() {
        return c.setc(true);
    }
    c.a[7] = c.movi(P1_HEALTH);
    c.a[1] = c.ld(P1_OBJ, 1);
    c.a[2] = c.ld(0x0106_0A30, 0);
    c.a[6] = c.mov(c.a[6]);
    if !c.z() {
        c.a[7] = c.movi(P2_HEALTH);
        c.a[1] = c.ld(P2_OBJ, 1);
        c.a[2] = c.ld(0x0106_15E0, 0);
    }
    if c.call(damage_char_hook, 0xFFB0_0290) {
        return;
    }
    damage_player_hooked(c);
}

pub fn damage_player_hooked(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[1] + 0x160, 0);
    let shift = if c.btst(c.a[1], 12) {
        Some(2)
    } else if c.btst(c.a[1], 11) {
        Some(1)
    } else {
        None
    };
    if let Some(k) = shift {
        c.a[10] = c.sra(c.a[10], k);
        if c.z() {
            c.a[10] = c.movk(1);
        }
    }
    let a7 = c.a[7];
    c.a[1] = c.ld(a7, 0);
    c.a[1] = c.sub(c.a[1], c.a[10]);
    if c.cc(Cc::Mi) {
        c.a[1] = c.clr();
    }
    // (Practice: nobody loses.)
    if c.a[1] == 0 && super::mainmenu::practising(c) {
        c.a[1] = 1;
        c.cmp(c.a[1], 0);
    }
    c.st_(a7, 0, c.a[1]);
    if !c.cc(Cc::P) {
        return c.setc(true);
    }
    c.cmp(c.a[1], 6);
    if c.cc(Cc::Hi) {
        return c.setc(false);
    }
    c.a[5] = c.mov(c.a[6]);
    c.a[5] = c.inc(c.a[5], 1);
    c.a[1] = c.ld(DANGER_SHOWN, 0);
    c.a[1] = c.and(c.a[1], c.a[5]);
    if !c.z() {
        return c.setc(false);
    }
    c.a[1] = c.or(c.a[1], c.a[5]);
    c.st_(DANGER_SHOWN, 0, c.a[1]);
    c.a[0] = c.movi(0x27);
    if c.call(super::combo::spawn_misc_proc, 0xFFB0_0920) {
        return;
    }
    c.st_(c.a[0] + 0x60, 1, c.a[5]);
    c.setc(false);
}

/// A2 = character: its damage hook (FFB00460; the bosses take 3/4).
pub fn damage_char_hook(c: &mut Ctx) {
    c.a[2] = c.sll(c.a[2], 5);
    c.a[2] = c.add(c.a[2], 0xFFB0_0460);
    c.a[2] = c.ld(c.a[2], 1);
    if c.z() {
        return;
    }
    if c.a[2] == 0xFFB0_07A0 {
        return damage_3_4(c);
    }
    c.jump = Some(c.a[2]);
}

/// A10 = 3/4 of it (halves rounded down separately).
pub fn damage_3_4(c: &mut Ctx) {
    c.a[2] = c.mov(c.a[10]);
    c.a[10] = c.srl(c.a[10], 1);
    c.a[2] = c.srl(c.a[2], 2);
    c.a[10] = c.add(c.a[10], c.a[2]);
}

/// The opponent's combo damage += A14.
pub fn opp_hit_damage_add(c: &mut Ctx) {
    let (s0, s1) = (c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[1] = c.ld(c.a[0] + 0x370, 0);
    c.a[1] = c.add(c.a[1], c.a[14]);
    c.st_(c.a[0] + 0x370, 0, c.a[1]);
    c.a[0] = s0;
    c.a[1] = s1;
}

/// The opponent's stand handler.
pub fn opp_handler_p(c: &mut Ctx) {
    let (s8, sb0) = (c.a[8], c.b[0]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    super::obj::set_handler_p(c);
    c.b[0] = sb0;
    c.a[8] = s8;
}

/// Restart the opponent's process at A7 (its hit reaction): its helper
/// processes (id 300h P1, 301h P2) killed, flag bit 2 set.
pub fn opp_proc_restart(c: &mut Ctx) {
    c.a[0] = c.movi(0x300);
    c.a[1] = c.ld(c.a[13] + 0x170, 1);
    c.a[1] = c.ld(c.a[1] + 0x20, 0);
    c.cmp(c.a[1], 1);
    if !c.z() {
        c.a[0] = c.movi(0x301);
    }
    super::process::process_kill_id(c);
    opp_process_set_entry(c);
    c.a[4] = c.ld(c.a[0] + 0x210, 0);
    c.a[4] = c.or(c.a[4], 4);
    c.st_(c.a[0] + 0x210, 0, c.a[4]);
}

pub fn opp_process_set_entry(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    super::process::process_set_entry(c);
}

/// A0 = A8's side's health.
pub fn side_health(c: &mut Ctx) {
    c.a[0] = c.movi(P1_HEALTH);
    c.a[2] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[2]);
    if !c.z() {
        c.a[0] = c.movi(P2_HEALTH);
    }
    c.a[0] = c.ld(c.a[0], 0);
}

/// Count a hit on the opponent (its byte at +390h).
pub fn opp_hit_count_inc(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[1] = c.ldb(c.a[0] + 0x390);
    c.a[1] = c.inc(c.a[1], 1);
    c.stb(c.a[0] + 0x390, c.a[1]);
    c.mmfm_sp(&[0, 1]);
}

/// Damage the player whose object is A8 (A6 side, A1 = 1 for player 1).
pub fn damage_obj(c: &mut Ctx) {
    c.a[6] = c.clr();
    c.a[1] = c.movk(1);
    c.a[7] = c.ld(super::sym::P1_OBJ, 1);
    c.cmp(c.a[8], c.a[7]);
    if !c.z() {
        c.a[6] = c.movk(1);
        c.a[1] = c.clr();
    }
    damage_player(c);
}

/// Uncount a hit on the opponent (not below 0).
pub fn opp_hit_count_dec(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    hit_count_dec_tail(c);
}

/// Uncount a hit on this fighter.
pub fn hit_count_dec(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.mov(c.a[13]);
    hit_count_dec_tail(c);
}

fn hit_count_dec_tail(c: &mut Ctx) {
    c.a[1] = c.ldb(c.a[0] + 0x390);
    if !c.z() {
        c.a[1] = c.dec(c.a[1], 1);
        c.stb(c.a[0] + 0x390, c.a[1]);
    }
    c.mmfm_sp(&[0, 1]);
}
