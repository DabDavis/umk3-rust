//! The CPU opponent (first pieces): its jump stubs and the walk toward
//! the opponent (cpu_walk_to). cpu_react, cpu_think and the moves stay
//! in ROM.

use crate::ctx::Ctx;
use crate::Func;

use super::process::process_sleep;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFB3_9FD0, round_end_jump_jmp),
    f!(0xFFB3_A120, anim_tick_stub),
    f!(0xFFB3_A180, x_distance_stub),
    f!(0xFFB3_A1B0, char_anim_stub),
    f!(0xFFB3_A060, fighter_stop_jmp2),
    f!(0xFFB2_8E60, cpu_walk_fwd_start),
    f!(0xFFB2_2890, cpu_walk_to),
    f!(0xFFB2_28E0, cpu_walk_loop),
    f!(0xFFB2_2980, cpu_walk_frame),
    f!(0xFFB2_29E0, cpu_walk_reacted),
];

pub fn round_end_jump_jmp(c: &mut Ctx) {
    super::human::round_end_jump(c);
}
pub fn anim_tick_stub(c: &mut Ctx) {
    super::anim::anim_tick(c);
}
pub fn x_distance_stub(c: &mut Ctx) {
    super::obj::x_distance(c);
}
pub fn char_anim_stub(c: &mut Ctx) {
    super::obj::char_anim(c);
}
pub fn fighter_stop_jmp2(c: &mut Ctx) {
    super::obj::fighter_stop(c);
}

/// Walk forward: the walk animation, rate and speed.
pub fn cpu_walk_fwd_start(c: &mut Ctx) {
    if c.call(super::human::walk_fwd_params, 0xFFB2_8E90) {
        return;
    }
    c.a[9] = c.mov(c.a[2]);
    if c.call(super::anim::anim_set_rate, 0xFFB2_8ED0) {
        return;
    }
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::obj::set_xvel_want, 0xFFB2_8F10) {
        return;
    }
    char_anim_stub(c);
}

/// A process-stack call: walk toward the opponent for at most A10 frames
/// or until within A11; turned away: turn (ROM, FFB27B00). Each frame
/// the round end, the animation, cpu_react (ROM).
pub fn cpu_walk_to(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_28C0) {
        return;
    }
    if c.call(cpu_walk_fwd_start, 0xFFB2_28E0) {
        return;
    }
    cpu_walk_loop(c);
}

pub fn cpu_walk_loop(c: &mut Ctx) {
    super::obj::facing_opponent(c);
    if !c.c() {
        c.jump = Some(0xFFB2_7B00);
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_2980);
}

pub fn cpu_walk_frame(c: &mut Ctx) {
    if c.call(round_end_jump_jmp, 0xFFB2_29A0) {
        return;
    }
    if c.call(anim_tick_stub, 0xFFB2_29C0) {
        return;
    }
    c.push(0xFFB2_29E0);
    c.jump = Some(0xFFB2_BBF0);
}

pub fn cpu_walk_reacted(c: &mut Ctx) {
    x_distance_stub(c);
    c.cmp(c.a[3], c.a[11]);
    if !c.c() {
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            return cpu_walk_loop(c);
        }
    }
    if c.call(fighter_stop_jmp2, 0xFFB2_2F90) {
        return;
    }
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFFB2_2FC0;
    c.jump = Some(r);
}
