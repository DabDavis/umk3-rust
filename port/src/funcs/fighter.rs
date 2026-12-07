//! Fighter helpers: playing a character animation, turning around,
//! letting go of a block.

use super::process::process_sleep;
use super::{pstk_call, pstk_ret};
use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9B_B100, char_anim_play),
    f!(0xFF9B_A120, char_anim_last),
    f!(0xFFAC_A240, turn_around),
    f!(0xFFAC_A3C0, turn_around_back),
    f!(0xFFAC_A420, turn_around_ret),
    f!(0xFFAC_9F70, block_release),
    f!(0xFFAC_A0B0, block_release_2),
    f!(0xFFAC_A140, block_release_ret),
    f!(0xFF9B_B240, char_anim_at),
    f!(0xFF9B_B2C0, char_anim_alt_at),
    f!(0xFF9B_B380, opp_char_anim_at),
    f!(0xFFB0_50B0, stand_on_floor),
    f!(0xFF9A_9950, dark_flash_38),
    Func { addr: 0xFF9B_0310, name: "flags_clr_no_throw?", run: flags_clr_no_throw, cycles: 0 },
    f!(0xFF9B_2240, proc_vars_clear),
    f!(0xFFAB_F4D0, grab_wait_release),
    f!(0xFFAB_F550, grab_wait_release_tick),
    f!(0xFFB4_7C90, health_fill_proc),
    f!(0xFFB4_7E80, health_fill_next),
    f!(0xFFB4_7150, combo_number),
];

const ANIM_PLAY: u32 = 0xFF9B_B540;

/// A9 = rate << 16 | animation: play that animation of the character.
pub fn char_anim_play(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[9]);
    c.a[0] = c.srl(c.a[0], 0x10);
    c.push(c.a[0]);
    c.a[9] = c.zext(c.a[9], 0);
    if c.call(super::obj::char_anim, 0xFF9B_B170) {
        return;
    }
    c.a[0] = c.pop();
    super::play::anim_play(c);
}

/// A9 = the last frame of animation A9.
pub fn char_anim_last(c: &mut Ctx) {
    if c.call(super::obj::char_anim, 0xFF9B_A150) {
        return;
    }
    super::misc::anim_last_frame(c);
}

/// Stop, play the turn animation (3) at the character's rate, wait.
pub fn turn_around(c: &mut Ctx) {
    c.a[9] = c.movk(3);
    if c.call(super::obj::fighter_stop, 0xFFAC_A280) {
        return;
    }
    if c.call(super::obj::set_handler_p, 0xFFAC_A2B0) {
        return;
    }
    if c.call(super::obj::char_anim, 0xFFAC_A2E0) {
        return;
    }
    c.a[0] = c.movi(0xFFAC_A4D0);
    if c.call(super::obj::char_long, 0xFFAC_A340) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    pstk_call(c, 0xFFAC_A350, ANIM_PLAY);
}

pub fn turn_around_back(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[10]);
    c.a[0] = c.srl(c.a[0], 0x10);
    if !c.z() {
        c.call(process_sleep, 0xFFAC_A420);
        return;
    }
    turn_around_ret(c);
}

pub fn turn_around_ret(c: &mut Ctx) {
    pstk_ret(c, 0xFFAC_A440);
}

/// Action 0, step the block animation (0Ch) back two frames, 4 ticks
/// each.
pub fn block_release(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[1]);
    c.a[9] = c.movk(0xC);
    if c.call(char_anim_last, 0xFFAC_9FE0) {
        return;
    }
    c.a[9] = c.sub(c.a[9], 0x20);
    c.a[10] = c.mov(c.a[9]);
    c.a[10] = c.sub(c.a[10], 0x20);
    if c.call(super::anim::anim_step, 0xFFAC_A060) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFAC_A0B0);
}

pub fn block_release_2(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    if c.call(super::anim::anim_step, 0xFFAC_A0F0) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFAC_A140);
}

pub fn block_release_ret(c: &mut Ctx) {
    pstk_ret(c, 0xFFAC_A160);
}

/// A9 = frame << 11 | animation: step to that frame of the character's
/// animation.
pub fn char_anim_at(c: &mut Ctx) {
    anim_at(c, super::obj::char_anim, 0xFF9B_B2B0);
}

/// char_anim_at with the alternate animation table.
pub fn char_anim_alt_at(c: &mut Ctx) {
    anim_at(c, super::obj::char_anim_alt, 0xFF9B_B330);
}

fn anim_at(c: &mut Ctx, f: fn(&mut Ctx), ret: u32) {
    c.a[0] = c.mov(c.a[9]);
    c.a[0] = c.srl(c.a[0], 0xB);
    c.push(c.a[0]);
    c.a[9] = c.zext(c.a[9], 0);
    if c.call(f, ret) {
        return;
    }
    c.a[0] = c.pop();
    c.a[9] = c.add(c.a[9], c.a[0]);
    super::anim::anim_step(c);
}

/// char_anim_at on the opponent.
pub fn opp_char_anim_at(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13.wrapping_add(0x140), 1);
    c.a[13] = c.ld(a13.wrapping_add(0x170), 1);
    if c.call(char_anim_at, 0xFF9B_B400) {
        return;
    }
    c.mmfm_sp(&[8, 9, 13]);
}

/// Put A8 on the floor by its character's height table (FFB05190).
pub fn stand_on_floor(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[0] = c.ld(a8.wrapping_add(0x1F0), 0);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFFB0_5190);
    c.a[0] = c.ld(c.a[0], 0);
    c.a[1] = c.ld(super::sym::FLOOR_Y, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.st_(a8.wrapping_add(0xB0), 0, c.a[1]);
}

/// Screen darkening = 38h.
pub fn dark_flash_38(c: &mut Ctx) {
    c.push(c.a[14]);
    c.a[14] = c.movi(0x38);
    c.st_(0x0106_2FC0, 0, c.a[14]);
    c.a[14] = c.pop();
}

/// Clear A8's flag 8.
pub fn flags_clr_no_throw(c: &mut Ctx) {
    let a = c.a[8].wrapping_add(0x160);
    c.a[4] = c.ld(a, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFF7);
    c.st_(a, 0, c.a[4]);
}

/// Zero the bytes of process A0 from +100h to +3A0h.
pub fn proc_vars_clear(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2]);
    c.a[1] = c.clr();
    c.a[2] = c.mov(c.a[0]);
    c.a[0] = c.add(c.a[0], 0x100);
    c.a[2] = c.add(c.a[2], 0x3A0);
    loop {
        c.stb(c.a[0], c.a[1]);
        c.a[0] = c.a[0].wrapping_add(8);
        c.cmp(c.a[0], c.a[2]);
        if c.c() {
            break;
        }
    }
    c.mmfm_sp(&[0, 1, 2]);
}

/// Darken, then wait while the opponent's action is A11; then onto the
/// ground and on at FF9CD3D0.
pub fn grab_wait_release(c: &mut Ctx) {
    if c.call(dark_flash_38, 0xFFAB_F500) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAB_F550);
}

pub fn grab_wait_release_tick(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13.wrapping_add(0x170), 1);
    c.a[0] = c.ld(c.a[0].wrapping_add(0x1F0), 0);
    c.cmp(c.a[0], c.a[11]);
    if c.z() {
        c.a[0] = c.movi(1);
        c.call(process_sleep, 0xFFAB_F550);
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFAB_F5E0) {
        return;
    }
    super::jump_ptr(c, 0xFF9C_D3D0);
}

/// Process 11Ah: both health bars full (FFFFh), and fill the drawn bars
/// 2 a tick from 4 to A6h.
pub fn health_fill_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x11A);
    c.st_(c.a[13].wrapping_add(0x20), 0, c.a[0]);
    c.a[0] = c.movi(0xFFFF_FFFF);
    c.st_(0x0106_0A60, 0, c.a[0]);
    c.st_(0x0106_1610, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0105_EC90, 0, c.a[0]);
    c.st_(0x0105_EBD0, 0, c.a[0]);
    c.a[10] = c.movi(0xA6);
    c.a[11] = c.movi(0xA6);
    c.a[8] = c.movk(4);
    health_fill_tick(c);
}

fn health_fill_tick(c: &mut Ctx) {
    if c.call(super::misc::health_fill_step, 0xFFB4_7E30) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB4_7E80);
}

pub fn health_fill_next(c: &mut Ctx) {
    c.a[8] = c.add(c.a[8], 2);
    c.cmp(c.a[8], 0xA6);
    if c.c() {
        return health_fill_tick(c);
    }
    if c.call(super::misc::health_fill_step, 0xFFB4_7EE0) {
        return;
    }
    super::process::process_die(c);
}

/// The combo count A11 (at most 99) as digit objects flying off the
/// screen side A13+230h names, x offset by A6.
pub fn combo_number(c: &mut Ctx) {
    c.push(c.a[6]);
    c.a[10] = c.ld(super::sym::OBJ_FREE, 1);
    c.a[1] = c.mov(c.a[11]);
    c.cmp(c.a[1], 0x64);
    if !c.c() {
        c.a[1] = c.movi(0x63);
    }
    c.a[3] = c.mov(c.a[1]);
    c.a[7] = c.movk(0xA);
    c.a[3] = c.divs_odd(c.a[7], c.a[3]);
    if !c.z() {
        c.a[7] = c.mov(c.a[3]);
        if c.call(super::hud::combo_digit, 0xFFB4_7260) {
            return;
        }
        c.a[10] = c.mov(c.a[8]);
    }
    c.a[2] = c.movk(0xA);
    c.a[3] = c.mpys(c.a[2], c.a[3]) as u32;
    c.a[1] = c.sub(c.a[1], c.a[3]);
    c.a[3] = c.mov(c.a[1]);
    if c.call(super::hud::combo_digit, 0xFFB4_72D0) {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    if c.call(super::create::obj_create_at, 0xFFB4_7310) {
        return;
    }
    let (a8, a9, a10) = (c.a[8], c.a[9], c.a[10]);
    c.a[0] = c.movi(0x117);
    for o in [a8, a9, a10] {
        c.st_(o.wrapping_add(0x1C0), 0, c.a[0]);
    }
    c.a[3] = c.movi(0xF_0000);
    c.a[0] = c.ld(a8.wrapping_add(0x120), 0);
    c.a[0] = c.neg(c.a[0]);
    c.a[2] = c.ld(c.a[13].wrapping_add(0x230), 0);
    c.cmp(c.a[2], 2);
    if !c.z() {
        c.a[0] = c.movi(0x18F);
        c.a[3] = c.neg(c.a[3]);
    }
    c.st_(a8.wrapping_add(0x90), 0, c.a[0]);
    c.a[1] = c.ld(a9.wrapping_add(0x120), 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[6] = c.pop();
    c.a[0] = c.sub(c.a[0], c.a[6]);
    c.st_(a9.wrapping_add(0x90), 0, c.a[0]);
    c.cmp(a9, a10);
    if !c.z() {
        c.a[1] = c.ld(a10.wrapping_add(0x120), 0);
        c.a[0] = c.sub(c.a[0], c.a[1]);
        c.st_(a10.wrapping_add(0x90), 0, c.a[0]);
    }
    for d in [0x40, 0x20] {
        for o in [a8, a9, a10] {
            c.st_(o.wrapping_add(d), 1, c.a[3]);
        }
    }
    for (o, ret) in [(a8, 0xFFB4_7680), (a9, 0xFFB4_76C0)] {
        c.a[0] = c.mov(o);
        if c.call(super::objlist::obj_insert, ret) {
            return;
        }
    }
    c.cmp(a9, a10);
    if !c.z() {
        c.a[0] = c.mov(a10);
        c.call(super::objlist::obj_insert, 0xFFB4_7720);
    }
}
