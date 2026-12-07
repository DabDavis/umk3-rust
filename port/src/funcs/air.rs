//! Attacks in the air: the jump kick and jump punch, and the air-attack
//! loop they share (jump_attack_air, FFACBF70). What follows a hit or a
//! miss (the hit stamp, the landing) stays in ROM.

use crate::ctx::{Cc, Ctx};
use crate::Func;

use super::process::process_sleep;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF82_64C0, human_jump_kick),
    f!(0xFF82_6570, human_jump_punch),
    f!(0xFFAC_ADB0, jump_kick),
    f!(0xFFAC_AFE0, jump_kick_done),
    f!(0xFFAC_B230, jump_punch),
    f!(0xFFAC_B460, jump_punch_done),
    f!(0xFFAC_BF70, jump_attack_air),
    f!(0xFFAC_C050, jump_attack_wait),
    f!(0xFFAC_C0A0, jump_attack_frame),
    f!(0xFFAC_C460, jump_attack_landed),
    f!(0xFFAC_C480, jump_kick_land_wait),
    f!(0xFFAC_C510, jump_kick_land_slept),
    f!(0xFFAC_B6D0, jump_attack_hit_stamp),
];

/// GETPC A7 at `at`; ADDI 60h,A7; MOVE A7,-*A12.
fn pstk(c: &mut Ctx, at: u32) {
    c.a[7] = c.add(at + 0x10, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
}

/// MMFM A12,A7; EXGPC A7 at `at`.
fn ret12(c: &mut Ctx, at: u32) {
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = at + 0x10;
    c.jump = Some(r);
}

/// The human handlers: a process-stack call, then back to neutral.
pub fn human_jump_kick(c: &mut Ctx) {
    super::obj::set_handler_p(c);
    pstk(c, 0xFF82_64E0);
    jump_kick(c);
}

pub fn human_jump_punch(c: &mut Ctx) {
    super::obj::set_handler_p(c);
    pstk(c, 0xFF82_6590);
    jump_punch(c);
}

/// (attack, action, animation) and the ROM addresses of the setup's
/// calls' returns and of its process-stack call.
fn jump_attack(c: &mut Ctx, attack: u32, action: u32, anim: u32, rets: [u32; 4]) {
    if c.call(super::obj::face_opponent, rets[0]) {
        return;
    }
    if c.call(super::sound::attack_sound, rets[1]) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, rets[2]) {
        return;
    }
    c.a[0] = c.movi(attack);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movi(action);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(attack);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(3);
    c.a[9] = c.movi(anim);
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(4);
    pstk(c, rets[3]);
    jump_attack_air(c);
}

/// Attack Bh, action 200h, animation 19h.
pub fn jump_kick(c: &mut Ctx) {
    jump_attack(c, 0xB, 0x200, 0x19, [0xFFAC_ADE0, 0xFFAC_AE10, 0xFFAC_AE50, 0xFFAC_AF70]);
}

/// Attack Ch, action 201h, animation 18h.
pub fn jump_punch(c: &mut Ctx) {
    jump_attack(c, 0xC, 0x201, 0x18, [0xFFAC_B260, 0xFFAC_B290, 0xFFAC_B2D0, 0xFFAC_B3F0]);
}

/// Hit (C): ROM FFACAFF0; landed without one: ROM FFACC9F0.
pub fn jump_kick_done(c: &mut Ctx) {
    c.jump = Some(if c.c() { 0xFFAC_AFF0 } else { 0xFFAC_C9F0 });
}

pub fn jump_punch_done(c: &mut Ctx) {
    c.jump = Some(if c.c() { 0xFFAC_B470 } else { 0xFFAC_B660 });
}

/// A process-stack call. A0 = attack, A1 = frames it is live, A2 = anim
/// rate, A3 = gravity, A4 = the most hits the opponent may have taken in
/// the air for it to count, A9 = animation. Each frame once the animation
/// holds: attack_check; a hit: C set. Live time over: the attack's last
/// frame, action 50Ah, the plain air loop (ROM's fighter_air_wait), C
/// clear on landing. Landed first: stop, C clear.
pub fn jump_attack_air(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.st_(a8 + 0x20, 1, c.a[3]);
    c.st_(a13 + 0x230, 0, c.a[1]);
    c.st_(a13 + 0x250, 0, c.a[4]);
    c.a[11] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[2]);
    if c.call(super::anim::anim_set_rate, 0xFFAC_C020) {
        return;
    }
    if c.call(super::obj::char_anim, 0xFFAC_C050) {
        return;
    }
    jump_attack_wait(c);
}

pub fn jump_attack_wait(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAC_C0A0);
}

pub fn jump_attack_frame(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAC_C0D0) {
        return;
    }
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[0] = c.ld(c.a[9], 1);
    if c.z() {
        c.a[4] = c.ld(a13 + 0x250, 0);
        c.a[0] = c.ld(a13 + 0x170, 1);
        c.a[0] = c.ldb(c.a[0] + 0x380);
        c.cmp(c.a[4], c.a[0]);
        if !c.cc(Cc::Le) {
            c.a[0] = c.mov(c.a[11]);
            if c.call(super::hit::attack_check, 0xFFAC_C1B0) {
                return;
            }
            if c.c() {
                c.setc(true);
                return ret12(c, 0xFFAC_C350);
            }
        }
        c.a[0] = c.ld(a13 + 0x230, 0);
        c.a[0] = c.dec(c.a[0], 1);
        c.st_(a13 + 0x230, 0, c.a[0]);
        if c.z() {
            c.a[9] = c.add(c.a[9], 0x20);
            c.a[0] = c.movi(0x50A);
            c.st_(a13 + 0x1F0, 0, c.a[0]);
            c.a[0] = c.clr();
            c.st_(a13 + 0x290, 1, 0);
            pstk(c, 0xFFAC_C3F0);
            return super::jump::fighter_air_wait(c);
        }
    }
    c.a[0] = c.ld(a8 + 0x60, 1);
    if c.cc(Cc::Mi) {
        return jump_attack_wait(c);
    }
    c.a[2] = c.ld(a8 + 0xB0, 0);
    c.a[0] = c.ld(a13 + 0x200, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Lt) {
        return jump_attack_wait(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFAC_C2E0) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFAC_C310) {
        return;
    }
    jump_attack_landed(c);
}

/// FFACC460: CLRC, back to the caller.
pub fn jump_attack_landed(c: &mut Ctx) {
    c.setc(false);
    ret12(c, 0xFFAC_C350);
}

/// Landed from a jump kick: stop, wait A0 frames, back to the caller.
pub fn jump_kick_land_wait(c: &mut Ctx) {
    c.pushf(1, c.a[0]);
    if c.call(super::obj::fighter_stop, 0xFFAC_C4C0) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.call(process_sleep, 0xFFAC_C510);
}

pub fn jump_kick_land_slept(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAC_C530);
}

/// If the jump attack hit (B2), stamp the hit on the opponent.
pub fn jump_attack_hit_stamp(c: &mut Ctx) {
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        c.a[0] = c.movi(0xFFAC_B760);
        c.call(super::misc::call_as_opponent, 0xFFAC_B750);
    }
}
