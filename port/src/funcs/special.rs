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
    f!(0xFFA5_4720, stryker_ff_hkbl_land),
    f!(0xFFAD_A5F0, stryker_ff_hkbl_victim),
    f!(0xFFAD_A700, stryker_ff_hkbl_victim_2),
    f!(0xFFA5_D330, sindel_bbf_anim),
    f!(0xFFA5_D490, sindel_bbf_fly),
    f!(0xFFA5_D5E0, sindel_bbf_fly_landed),
    f!(0xFFA5_2FD0, stryker_fb_lp),
    f!(0xFFA5_3170, stryker_fb_lp_2),
    f!(0xFFA5_3270, stryker_fb_lp_3),
    f!(0xFFA5_32F0, stryker_fb_lp_4),
    f!(0xFFA5_33F0, stryker_fb_lp_5),
    f!(0xFFAC_55F0, smoke_uu_rnbl),
    f!(0xFFAC_56E0, smoke_uu_rnbl_2),
    f!(0xFFAC_5780, smoke_uu_rnbl_3),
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

/// Air callback: on reaching the ground, A8 placed on it and stopped
/// falling, and the opponent's y speed cleared.
pub fn stryker_ff_hkbl_land(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[1] = c.ld(a8 + 0xB0, 0);
    c.a[0] = c.ld(a13 + 0x200, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(crate::ctx::Cc::Lt) {
        return;
    }
    c.a[1] = c.ld(a13 + 0x140, 1);
    c.st_(a8 + 0xB0, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(a8 + 0x20, 1, c.a[0]);
    let a1 = c.a[1];
    c.st_(a1 + 0x60, 1, c.a[0]);
}

/// The victim of Stryker's flip: flies back, damaged 20h (8 past 3
/// hits), shakes.
pub fn stryker_ff_hkbl_victim(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFF8_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(4);
    super::pstk_call(c, 0xFFAD_A690, 0xFF9B_41E0);
}

pub fn stryker_ff_hkbl_victim_2(c: &mut Ctx) {
    c.a[10] = c.movi(0x20);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x390, 0);
    c.cmp(c.a[0], 3);
    if !c.cc(crate::ctx::Cc::Ls) {
        c.a[10] = c.sra(c.a[10], 2);
    }
    if c.call(super::hit::damage_obj, 0xFFAD_A7B0) {
        return;
    }
    let a13 = c.a[13];
    c.a[1] = c.ld(a13 + 0x370, 0);
    c.a[1] = c.add(c.a[1], c.a[10]);
    c.st_(a13 + 0x370, 0, c.a[1]);
    super::jump_ptr(c, 0xFFAF_1370);
}

/// Sindel's flight animation A0 (alt A0 + 2, kept in 270h) at its rate
/// (table FFA5D440).
pub fn sindel_bbf_anim(c: &mut Ctx) {
    let a0 = c.a[0];
    c.push(a0);
    let a13 = c.a[13];
    c.st_(a13 + 0x270, 0, a0);
    c.a[0] = c.add(c.a[0], 2);
    c.a[9] = c.mov(c.a[0]);
    if c.call(super::misc::char_anim_alt_jmp, 0xFFA5_D3A0) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFFA5_D440);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0, 0);
    super::anim::anim_set_rate(c);
}

/// The flight's end: animation 0, facing, a short hop down, neutral.
pub fn sindel_bbf_fly(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(sindel_bbf_anim, 0xFFA5_D4C0) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_D4F0) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.movi(0xD);
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movk(4);
    super::pstk_call(c, 0xFFA5_D570, 0xFF9B_41E0);
}

pub fn sindel_bbf_fly_landed(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_2200, 0xFFA5_D610) {
        return;
    }
    super::jump_ptr(c, 0xFFAC_CCB0);
}

/// Stryker's baton trip (move 212h): toward 6 px/tick swinging; a
/// connecting hit (17h, B2 clear) holds 6 + 10h ticks, a miss action
/// 614h for 20h.
pub fn stryker_fb_lp(c: &mut Ctx) {
    c.a[1] = c.movi(0x212);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_3020) {
        return;
    }
    c.a[0] = c.movk(3);
    if c.call(super::sound::char_sound, 0xFFA5_3060) {
        return;
    }
    c.a[0] = c.movi(0x6_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA5_30C0) {
        return;
    }
    c.a[9] = c.movk(2);
    if c.call(super::misc::char_anim_alt_jmp, 0xFFA5_30F0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFA5_3100, 0xFF9B_B540);
}

pub fn stryker_fb_lp_2(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFA5_31A0) {
        return;
    }
    c.a[0] = c.movi(0x17);
    if c.call(super::hit::attack_check, 0xFFA5_31F0) {
        return;
    }
    if c.c() {
        c.b[2] = c.mov(c.b[2]);
        if c.z() {
            c.a[0] = c.movi(6);
            c.call(super::process::process_sleep, 0xFFA5_3270);
            return;
        }
    }
    c.a[0] = c.movi(0x614);
    let a13 = c.a[13];
    c.st_(a13 + 0x1F0, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFA5_33A0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.call(super::process::process_sleep, 0xFFA5_33F0);
}

pub fn stryker_fb_lp_3(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_A590, 0xFFA5_32A0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.call(super::process::process_sleep, 0xFFA5_32F0);
}

pub fn stryker_fb_lp_4(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B540);
}

pub fn stryker_fb_lp_5(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Smoke's invisibility toggle: animation Bh, smoke (misc 1Eh), 6
/// ticks, then visible <-> invisible (flags bit 5) with its shadow.
pub fn smoke_uu_rnbl(c: &mut Ctx) {
    if c.call(super::misc::move_begin_jmp, 0xFFAC_5610) {
        return;
    }
    c.a[9] = c.movi(0xB);
    if c.call(super::obj::char_anim_alt, 0xFFAC_5660) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAC_5670, 0xFF9B_B540);
}

pub fn smoke_uu_rnbl_2(c: &mut Ctx) {
    c.a[0] = c.movi(0x1E);
    if c.call(super::combo::spawn_misc_proc, 0xFFAC_5730) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(super::process::process_sleep, 0xFFAC_5780);
}

pub fn smoke_uu_rnbl_3(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[4] = c.ld(a8 + 0x160, 0);
    if c.btst(c.a[4], 5) {
        if c.call(super::obj::flags_clr_20, 0xFFAC_5870) || c.call(super::obj::flags_set_shadow, 0xFFAC_58A0) {
            return;
        }
    } else if c.call(super::obj::flags_no_shadow, 0xFFAC_57F0) || c.call(super::obj::flags_clr_shadow, 0xFFAC_5820) {
        return;
    }
    super::jump_ptr(c, 0xFFAC_9EE0);
}
