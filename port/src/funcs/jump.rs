//! A fighter in the air (FF9B41E0-FF9B46F0): fighter_jump starts the arc
//! and runs it, one tick per frame, until the fighter is back at its
//! ground y. It is a process-stack call (the caller's resume address is
//! on A12, taken back with EXGPC), so its frames are separate rewrites:
//! the entry, and each point where it resumes after process_sleep or a
//! ROM call.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9B_41E0, fighter_jump0),
    f!(0xFF9B_41F0, fighter_jump),
    f!(0xFF9B_44F0, fighter_air_wait),
    f!(0xFF9B_4540, fighter_air_frame),
    f!(0xFF9B_4590, fighter_air_after_routine),
    f!(0xFF9B_45E0, fighter_air_after_tick),
    f!(0xFFAC_A970, jump_up_kick),
    f!(0xFFAC_AAD0, jump_attack_go),
    f!(0xFFAC_AB80, jump_attack_go_b),
    f!(0xFFAC_AC10, jump_attack_go_c),
    f!(0xFFAC_AD80, jump_attack_go_d),
    f!(0xFFAC_A810, kunglao_du_attack),
    f!(0xFFAC_B7C0, jump_attack_cpu_wait),
    f!(0xFFAC_B8F0, jump_attack_cpu_wait_b),
    f!(0xFFAC_BB10, jump_attack_cpu_wait_c),
    f!(0xFFAC_BC50, jump_attack_cpu_wait_d),
    f!(0xFFAC_BD20, jump_attack_cpu_wait_e),
    f!(0xFFAC_BDB0, jump_attack_cpu_wait_f),
];

/// "Leave as it is" for each argument of fighter_jump.
const KEEP: u32 = 0xD;
const YVEL: u32 = 0x60;
const GRAVITY: u32 = 0x20;
const YPOS_INT: u32 = 0xB0;
const AIR_ROUTINE: u32 = 0x290;
const GROUND_Y: u32 = 0x200;

/// fighter_jump with no air routine.
pub fn fighter_jump0(c: &mut Ctx) {
    c.a[6] = c.clr();
    fighter_jump(c);
}

/// A0 = backward speed (set_xvel_back), A1 = yvel, A2 = gravity (each Dh:
/// keep), A3 = anim rate (Dh: keep), A9 = animation (high word set: the
/// alternate table; negative: keep the current one), A6 = routine called
/// every frame in the air (0: none).
pub fn fighter_jump(c: &mut Ctx) {
    let a8 = c.a[8];
    c.push(c.a[3]);
    c.cmp(c.a[1], KEEP);
    if c.a[1] != KEEP {
        c.st_(a8 + YVEL, 1, c.a[1]);
    }
    c.cmp(c.a[2], KEEP);
    if c.a[2] != KEEP {
        c.st_(a8 + GRAVITY, 1, c.a[2]);
    }
    c.cmp(c.a[0], KEEP);
    if c.a[0] != KEEP {
        c.call(super::obj::set_xvel_back, 0xFF9B_4300);
    }
    c.a[9] = c.mov(c.a[9]);
    if !c.cc(Cc::Mi) {
        c.a[0] = c.movi(0xFFB0_2AD0);
        c.a[1] = c.mov(c.a[9]);
        c.a[9] = c.zext(c.a[9], 0);
        c.a[1] = c.srl(c.a[1], 16);
        if c.a[1] != 0 {
            c.a[0] = c.movi(0xFFB0_2A90);
            c.call(super::obj::char_anim_alt, 0xFF9B_43D0);
        } else {
            c.call(super::obj::char_anim, 0xFF9B_43D0);
        }
    }
    c.a[0] = c.pop();
    c.cmp(c.a[0], KEEP);
    if c.a[0] != KEEP {
        c.call(super::anim::anim_set_rate, 0xFF9B_4450);
    }
    let a13 = c.a[13];
    c.st_(a13 + AIR_ROUTINE, 1, c.a[6]);
    c.a[1] = c.ld(a8 + YPOS_INT, 0);
    c.a[0] = c.ld(a13 + GROUND_Y, 0);
    c.cmp(c.a[1], c.a[0]);
    if !c.cc(Cc::Lt) {
        c.st_(a8 + YPOS_INT, 0, c.a[0]);
    }
    fighter_air_wait(c);
}

/// Sleep a frame; resume at fighter_air_frame.
pub fn fighter_air_wait(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFF9B_4540);
}

/// Each frame: the air routine (ROM: it may be anything), then the rest.
pub fn fighter_air_frame(c: &mut Ctx) {
    c.a[6] = c.ld(c.a[13] + AIR_ROUTINE, 1);
    if c.a[6] != 0 {
        c.push(c.a[10]);
        c.push(0xFF9B_4590);
        c.jump = Some(c.a[6]);
        return;
    }
    tick(c);
}

/// After the air routine.
pub fn fighter_air_after_routine(c: &mut Ctx) {
    c.a[10] = c.pop();
    tick(c);
}

fn tick(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFF9B_45E0) {
        return;
    }
    fighter_air_after_tick(c);
}

/// Above the ground: another frame. Landed: stop, stand on the ground and
/// return to the caller (process stack).
pub fn fighter_air_after_tick(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[1] = c.ld(a8 + YPOS_INT, 0);
    c.a[0] = c.ld(a13 + GROUND_Y, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Lt) {
        return fighter_air_wait(c);
    }
    c.a[0] = c.clr();
    c.st_(a8 + GRAVITY, 1, 0);
    c.call(super::obj::fighter_stop, 0xFF9B_46A0);
    c.call(super::obj::set_on_ground, 0xFF9B_46D0);
    let a12 = c.a[12];
    let ret = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    // EXGPC A7: A7 = the address after it
    c.a[7] = 0xFF9B_4700;
    c.jump = Some(ret);
}

/// Straight-up jump kick: action 10Bh, face, attack sound, attack 0Ah,
/// animation 17h.
pub fn jump_up_kick(c: &mut Ctx) {
    c.a[0] = c.movi(0x10B);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFAC_A9E0) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAC_AA20) || super::call_ptr(c, 0xFFB5_83F0, 0xFFAC_AA50) {
        return;
    }
    c.a[0] = c.movi(0xA);
    let a = c.a[13] + 0x350;
    c.st_(a, 0, c.a[0]);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(3);
    c.a[9] = c.movi(0x17);
    jump_attack_go(c);
}

/// The air attack (jump_attack_air, A3 8000h, A4 4); landed (no C): land;
/// else the CPU waits 8, then action 609h, the next animation (A9+20h),
/// no air routine, gravity E000h, down to the floor, land.
pub fn jump_attack_go(c: &mut Ctx) {
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(4);
    super::pstk_call(c, 0xFFAC_AB10, 0xFFAC_BF70);
}

pub fn jump_attack_go_b(c: &mut Ctx) {
    if !c.c() {
        return jump_attack_go_d(c);
    }
    c.a[0] = c.movk(8);
    super::pstk_call(c, 0xFFAC_ABA0, 0xFFAC_B7C0);
}

pub fn jump_attack_go_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x609);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[1] = c.clr();
    c.a[0] = c.movk(3);
    c.a[3] = c.clr();
    let a = c.a[13] + 0x290;
    c.st_(a, 1, c.a[3]);
    c.a[3] = c.movi(0xE000);
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[3]);
    super::pstk_call(c, 0xFFAC_AD10, 0xFF9B_44F0);
}

pub fn jump_attack_go_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);
}

/// Kung Lao's dive kick: action 10Ch, attack 9, animation 18h.
pub fn kunglao_du_attack(c: &mut Ctx) {
    c.a[0] = c.movi(0x10C);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFAC_A880) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAC_A8C0) || super::call_ptr(c, 0xFFB5_83F0, 0xFFAC_A8F0) {
        return;
    }
    c.a[0] = c.movk(9);
    let a = c.a[13] + 0x350;
    c.st_(a, 0, c.a[0]);
    c.a[1] = c.movk(0xF);
    c.a[2] = c.movk(3);
    c.a[9] = c.movi(0x18);
    jump_attack_go(c);
}

/// After an air hit: stop, wait A0 frames (4 less per check); the
/// opponent on the ground: back; a player still in the air can follow
/// with HP (close_hp) or a kick (close_kick) when pressed meanwhile.
pub fn jump_attack_cpu_wait(c: &mut Ctx) {
    c.a[1] = c.mov(c.b[2]);
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[1]);
    c.push(c.a[0]);
    if super::call_ptr(c, 0xFF82_2B40, 0xFFAC_B830) || super::call_ptr(c, 0xFF9F_80C0, 0xFFAC_B860) {
        return;
    }
    c.a[10] = c.pop();
    let a = c.a[13] + 0x1E0;
    c.st_(a, 0, c.a[10]);
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFFAC_B8F0);
}

pub fn jump_attack_cpu_wait_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1400, 0xFFAC_B920) {
        return;
    }
    if c.c() {
        c.a[10] = c.sub(c.a[10], 4);
        if c.cc(crate::ctx::Cc::Mi) {
            c.a[10] = c.movk(1);
        }
        c.a[0] = c.mov(c.a[10]);
        c.call(super::process::process_sleep, 0xFFAC_BDB0);
        return;
    }
    if super::call_ptr(c, 0xFF9B_15F0, 0xFFAC_B960) {
        return;
    }
    if !c.c() {
        return jaw_grab(c, 0xFFAC_BBC0, 0xFFAC_BBE0, 0xFF9F_2650);
    }
    c.a[3] = c.movk(0x10);
    c.a[11] = c.movi(0x0106_2590);
    c.a[10] = c.movi(0x0106_25F0);
    c.a[0] = c.ld(super::sym::P1_OBJ, 1);
    c.cmp(c.a[8], c.a[0]);
    if !c.z() {
        c.a[10] = c.add(c.a[10], c.a[3]);
        c.a[11] = c.add(c.a[11], c.a[3]);
    }
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.sub(c.a[0], 4);
    if c.cc(crate::ctx::Cc::Mi) {
        c.a[0] = c.movk(1);
    }
    jaw_tick(c);
}

fn jaw_tick(c: &mut Ctx) {
    let a = c.a[13] + 0x1E0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_BB10);
}

fn jaw_grab(c: &mut Ctx, ret: u32, at: u32, to: u32) {
    if super::call_ptr(c, 0xFFAC_BDE0, ret) {
        return;
    }
    let a12 = c.a[12];
    c.a[0] = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    super::pstk_call(c, at, to);
}

pub fn jump_attack_cpu_wait_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[11], 0);
    if !c.z() {
        return jaw_grab(c, 0xFFAC_BBC0, 0xFFAC_BBE0, 0xFF9F_2650);
    }
    c.a[0] = c.ld(c.a[10], 0);
    if !c.z() {
        return jaw_grab(c, 0xFFAC_BC90, 0xFFAC_BCB0, 0xFF9F_22F0);
    }
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return jaw_tick(c);
    }
    super::jump_ptr(c, 0xFFAC_75D0);
}

pub fn jump_attack_cpu_wait_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_9EE0);
}

pub fn jump_attack_cpu_wait_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_9EE0);
}

pub fn jump_attack_cpu_wait_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAC_BDD0);
}
