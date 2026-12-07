//! Per-character special moves (the handlers make-specials runs).

#![allow(unused_imports)]
use crate::ctx::{Cc, Ctx};
use crate::Func;

use super::obj::{move_to_opponent, process_must_exist};
use super::process::process_sleep;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFA5_1D10, scorpion_db_hp),
    f!(0xFFA5_2070, scorpion_db_hp_done),
    f!(0xFFA5_26F0, camera_proc_retarget),
    f!(0xFFA5_20D0, scorpion_tele_air),
    f!(0xFFA5_2390, scorpion_tele_hit),
    f!(0xFFA5_2600, scorpion_tele_hit_slept),
    f!(0xFFA5_26D0, scorpion_tele_hit_done),
    f!(0xFFA5_4040, scorpion_tele_blocked),
    f!(0xFFA5_4340, scorpion_tele_blocked_up),
    f!(0xFFAC_CCB0, land_to_neutral),
    f!(0xFFAC_CD20, land_to_neutral_done),
];

/// Scorpion's teleport punch (D B HP): action 215h, a jump through the
/// screen side (air routine scorpion_tele_air), the camera following.
pub fn scorpion_db_hp(c: &mut Ctx) {
    c.a[1] = c.movi(0x215);
    let (a, v) = (c.a[13] + 0x1F0, c.a[1]);
    c.st_(a, 0, v);
    if c.call(super::misc::move_begin_air, 0xFFA5_1D80) {
        return;
    }
    c.a[0] = c.movi(0x0106_2C50);
    if c.call(super::obj::stamp_frame, 0xFFA5_1DE0) {
        return;
    }
    c.a[0] = c.movi(0xC);
    if c.call(super::sound::char_sound, 0xFFA5_1E30) {
        return;
    }
    c.a[7] = c.movi(0xFF94_BA50);
    if c.call(camera_proc_retarget, 0xFFA5_1E80) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA5_1EB0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA5_1EE0) {
        return;
    }
    if c.call(super::obj::flags_set_free_x, 0xFFA5_1F10) {
        return;
    }
    c.a[0] = c.movi(0xA0000);
    c.a[1] = c.movi(0xFFFD_0000);
    c.a[2] = c.movi(0x5000);
    c.a[3] = c.movk(3);
    c.a[9] = c.movi(0x1_0008);
    c.a[6] = c.movi(0xFFA5_20D0);
    super::pstk_call(c, 0xFFA5_2000, 0xFF9B_41F0);
}

pub fn scorpion_db_hp_done(c: &mut Ctx) {
    if c.call(super::obj::flags_clr_20, 0xFFA5_20A0) {
        return;
    }
    super::pstk_ret(c, 0xFFA5_20C0);
}

/// The camera process (6) gets entry A7, following this fighter's
/// opponent (+230h) for this process (+250h).
pub fn camera_proc_retarget(c: &mut Ctx) {
    let v = c.a[7];
    c.push(v);
    c.a[0] = c.movi(6);
    if c.call(process_must_exist, 0xFFA5_2750) {
        return;
    }
    let v = c.rf(c.a[13] + 0x140, 32);
    let a = c.a[0] + 0x230;
    c.wf(a, 32, v);
    let (a, v) = (c.a[0] + 0x250, c.a[13]);
    c.st_(a, 1, v);
    c.mmfm_sp(&[7]);
    super::process::process_set_entry(c);
}

/// Air routine: once past the screen edge it is flying toward, reappear
/// at the other edge and switch to scorpion_tele_hit.
pub fn scorpion_tele_air(c: &mut Ctx) {
    if c.call(super::throw::push_off_3, 0xFFA5_2100) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.a[3] = c.mov(c.a[1]);
    c.a[1] = c.add(c.a[1], 0);
    c.a[3] = c.add(c.a[3], 0x18F);
    c.a[2] = c.ld(c.a[8] + 0x40, 1);
    if c.z() {
        return;
    }
    if !c.cc(Cc::Mi) {
        c.a[1] = c.add(c.a[1], 0x18F);
        c.a[1] = c.sub(c.a[1], 0);
        c.a[3] = c.sub(c.a[3], 0x18F);
        c.a[1] = c.xor(c.a[1], c.a[0]);
        c.a[0] = c.xor(c.a[0], c.a[1]);
        c.a[1] = c.xor(c.a[1], c.a[0]);
    }
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Lt) {
        return;
    }
    let (a, v) = (c.a[8] + 0x90, c.a[3]);
    c.st_(a, 0, v);
    c.a[6] = c.movi(0xFFA5_2390);
    let (a, v) = (c.a[13] + 0x290, c.a[6]);
    c.st_(a, 1, v);
    if c.call(super::obj::flags_clr_20, 0xFFA5_2350) {
        return;
    }
    c.call(super::obj::flags_clr_free_x, 0xFFA5_2380);
}

/// Air routine: the punch (attack 17h) connected: leave the jump; blocked
/// -> scorpion_tele_blocked, else stop, pause and drop.
pub fn scorpion_tele_hit(c: &mut Ctx) {
    if c.call(super::throw::push_off_3, 0xFFA5_23C0) {
        return;
    }
    c.a[0] = c.movi(0x17);
    if c.call(super::hit::attack_check, 0xFFA5_2410) {
        return;
    }
    if !c.c() {
        return;
    }
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    if c.call(super::human::proc_stack_reset, 0xFFA5_24A0) {
        return;
    }
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        c.jump = Some(0xFFA5_4040);
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFA5_2500) {
        return;
    }
    c.a[10] = c.movk(6);
    c.a[11] = c.movi(0x8000);
    if c.call(super::obj::opp_grounded, 0xFFA5_2570) {
        return;
    }
    if c.c() {
        c.a[10] = c.movk(4);
        c.a[11] = c.movi(0xC000);
    }
    c.a[0] = c.mov(c.a[10]);
    c.call(process_sleep, 0xFFA5_2600);
}

pub fn scorpion_tele_hit_slept(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x10000);
    c.a[2] = c.mov(c.a[11]);
    c.a[3] = c.movk(0x1E);
    super::pstk_call(c, 0xFFA5_2660, 0xFF9B_41E0);
}

pub fn scorpion_tele_hit_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}

/// Blocked: action 61Eh, onto the opponent, pushed back 10h, bounce off
/// (animation 1Ah's second part), land.
pub fn scorpion_tele_blocked(c: &mut Ctx) {
    c.a[0] = c.movi(0x61E);
    let (a, v) = (c.a[13] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    if c.call(move_to_opponent, 0xFFA5_40B0) {
        return;
    }
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFEF);
    let (a, v) = (c.a[8] + 0xF0, c.a[4]);
    c.st_(a, 0, v);
    c.a[0] = c.movk(0x10);
    c.a[3] = c.ld(c.a[8] + 0x40, 1);
    if !c.cc(Cc::Mi) {
        c.a[0] = c.neg(c.a[0]);
    }
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFA5_41B0) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA5_41E0) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    if c.call(super::misc::char_anim_jmp, 0xFFA5_4220) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movi(0x10000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(2);
    super::pstk_call(c, 0xFFA5_42D0, 0xFF9B_41E0);
}

pub fn scorpion_tele_blocked_up(c: &mut Ctx) {
    land_to_neutral(c);
}

/// land_begin (process-stack call), then neutral.
pub fn land_to_neutral(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAC_CCB0, 0xFFAC_C720);
}

pub fn land_to_neutral_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}
