//! Playing an animation to its end (FF9BB520-FF9BB990): process-stack
//! calls (the caller's resume address is on A12, taken back with EXGPC)
//! that step the A9 script once every A0 frames. Each point where they
//! resume (after process_sleep or anim_step) is its own entry.

use crate::ctx::{Cc, Ctx};
use crate::Func;

use super::anim::anim_step;
use super::process::process_sleep;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9B_B520, anim_play_action),
    f!(0xFF9B_B540, anim_play),
    f!(0xFF9B_B570, anim_play_stepped),
    f!(0xFF9B_B5D0, anim_play_slept),
    f!(0xFF9B_B630, char_anim_alt_pstk),
    f!(0xFF9B_B6A0, char_anim_pstk),
    f!(0xFF9B_B7D0, anim_back_slept),
    f!(0xFF9B_B840, anim_play_n),
    f!(0xFF9B_B8D0, anim_play_n_stepped),
    f!(0xFF9B_B920, anim_play_n_slept),
    f!(0xFFB5_F9C0, anim_play_sleep),
    f!(0xFFB5_FA50, anim_play_sleep_played),
    f!(0xFFB5_FAC0, anim_play_sleep_slept),
];

const ACTION: u32 = 0x1F0;

fn push12(c: &mut Ctx, v: u32) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let a = c.a[12];
    c.wl(a, v);
}
fn pop12(c: &mut Ctx) -> u32 {
    let a = c.a[12];
    c.a[12] = a.wrapping_add(0x20);
    c.rl(a)
}
/// MMFM A12,A7; EXGPC A7 at `at`: back to the process-stack caller.
fn ret12(c: &mut Ctx, at: u32) {
    let r = pop12(c);
    c.a[7] = at + 0x10;
    c.jump = Some(r);
}

/// A1 = the process's new action, then anim_play.
pub fn anim_play_action(c: &mut Ctx) {
    let a13 = c.a[13];
    c.st_(a13 + ACTION, 0, c.a[1]);
    anim_play(c);
}

/// Step A8's A9 script every A0 frames until it ends.
pub fn anim_play(c: &mut Ctx) {
    push12(c, c.a[0]);
    play_loop(c);
}

fn play_loop(c: &mut Ctx) {
    if c.call(anim_step, 0xFF9B_B570) {
        return;
    }
    anim_play_stepped(c);
}

/// Z: the script ended. C: step again now. Else sleep A0 frames.
pub fn anim_play_stepped(c: &mut Ctx) {
    if c.z() {
        c.a[0] = pop12(c);
        return ret12(c, 0xFF9B_B620);
    }
    if c.c() {
        return play_loop(c);
    }
    let a = c.a[12];
    c.a[0] = c.ld(a, 1);
    c.call(process_sleep, 0xFF9B_B5D0);
}

pub fn anim_play_slept(c: &mut Ctx) {
    play_loop(c);
}

/// Play A9's animation (alternate table; A9 negative: the current
/// script) backward, one frame every A0 frames.
pub fn char_anim_alt_pstk(c: &mut Ctx) {
    push12(c, c.a[0]);
    c.a[9] = c.mov(c.a[9]);
    if !c.cc(Cc::Mi) && c.call(super::obj::char_anim_alt, 0xFF9B_B690) {
        return;
    }
    backward(c);
}

pub fn char_anim_pstk(c: &mut Ctx) {
    push12(c, c.a[0]);
    c.a[9] = c.mov(c.a[9]);
    if !c.cc(Cc::Mi) && c.call(super::obj::char_anim, 0xFF9B_B700) {
        return;
    }
    backward(c);
}

/// A10 = the script's start; A9 runs to its 0 end, then back frame by
/// frame.
fn backward(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[9]);
    loop {
        c.a[9] = c.add(c.a[9], 0x20);
        c.a[0] = c.ld(c.a[9], 1);
        if c.a[0] == 0 {
            break;
        }
    }
    back_frame(c);
}

fn back_frame(c: &mut Ctx) {
    c.a[9] = c.a[9].wrapping_sub(0x20);
    let a9 = c.a[9];
    c.a[0] = c.ld(a9, 1);
    if c.call(super::anim::anim_set_frame, 0xFF9B_B790) {
        return;
    }
    let a = c.a[12];
    c.a[0] = c.ld(a, 1);
    c.call(process_sleep, 0xFF9B_B7D0);
}

pub fn anim_back_slept(c: &mut Ctx) {
    c.cmp(c.a[9], c.a[10]);
    if c.a[9] != c.a[10] {
        return back_frame(c);
    }
    c.a[0] = pop12(c);
    ret12(c, 0xFF9B_B830);
}

/// A0 = count:sleep (high word frames between steps, low word steps):
/// step A9's script at most that many times.
pub fn anim_play_n(c: &mut Ctx) {
    push12(c, c.a[10]);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.srl(c.a[1], 16);
    push12(c, c.a[1]);
    c.a[10] = c.mov(c.a[0]);
    c.a[10] = c.sll(c.a[10], 16);
    c.a[10] = c.srl(c.a[10], 16);
    n_loop(c);
}

fn n_loop(c: &mut Ctx) {
    if c.call(anim_step, 0xFF9B_B8D0) {
        return;
    }
    anim_play_n_stepped(c);
}

pub fn anim_play_n_stepped(c: &mut Ctx) {
    if c.z() {
        return n_end(c);
    }
    let a = c.a[12];
    c.a[0] = c.ld(a, 1);
    c.call(process_sleep, 0xFF9B_B920);
}

pub fn anim_play_n_slept(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return n_loop(c);
    }
    n_end(c);
}

fn n_end(c: &mut Ctx) {
    c.a[0] = pop12(c);
    c.a[10] = pop12(c);
    ret12(c, 0xFF9B_B990);
}

/// anim_play at rate A0, sleep A1 frames, anim_play again.
pub fn anim_play_sleep(c: &mut Ctx) {
    super::cpu::mmtm12(c, &[0, 1]);
    super::pstk_call(c, 0xFFB5_F9E0, 0xFF9B_B540);
}

pub fn anim_play_sleep_played(c: &mut Ctx) {
    super::cpu::mmfm12(c, &[0, 1]);
    c.a[10] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[1]);
    c.call(super::process::process_sleep, 0xFFB5_FAC0);
}

pub fn anim_play_sleep_slept(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[10]);
    anim_play(c);
}
