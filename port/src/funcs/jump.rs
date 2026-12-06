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
