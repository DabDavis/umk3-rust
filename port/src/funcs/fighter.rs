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
    f!(0xFFB0_40D0, char_parts_list),
    f!(0xFFB0_2700, fighter_start_x),
    f!(0xFFAB_5540, spawn_side_proc),
    f!(0xFFAB_EAE0, throw_anim),
    f!(0xFFB0_2880, fighter_shadow_y),
    f!(0xFFB0_4460, fighter_alt_palette),
    f!(0xFFB0_3E50, fighter_obj_make),
    f!(0xFFB0_2670, char_palette_obj),
    f!(0xFF9A_F9D0, obj_a0_shadow_on),
    f!(0xFFB0_22E0, p1_fighter_obj),
    f!(0xFFB0_2490, p2_fighter_obj),
    f!(0xFF9A_F910, both_shadows_on),
    f!(0xFFB0_1AF0, p1_fighter_create),
    f!(0xFFA6_B650, picker_stance_create),
    f!(0xFFAB_60D0, process_die_jmp),
    f!(0xFFAB_5F10, rets_only),
    f!(0xFFAB_5440, z_set_51_a8),
    f!(0xFFB0_0F80, endurance_title_ret),
    f!(0xFFAB_5F20, action_604),
    f!(0xFFB5_F550, stryker_victory),
    f!(0xFFB5_F620, stryker_victory_played),
    f!(0xFFB5_F680, stryker_victory_slept),
    f!(0xFFB5_F750, stryker_victory_next),
    f!(0xFFB5_F810, stryker_victory_done),
    f!(0xFFB5_FE30, victory_idle),
    f!(0xFFB0_1E30, p2_fighter_create),
    f!(0xFFB0_45E0, main_palette_ok),
    f!(0xFFB0_0BA0, fighters_create),
    f!(0xFFB5_D270, round_end_finish_him),
    f!(0xFFB5_E230, round_end_p1_won),
    f!(0xFFB5_E250, round_end_p2_won),
    f!(0xFFB0_7A30, char_palette_set),
    f!(0xFFB5_EEF0, sonya_victory),
    f!(0xFFB5_EFC0, sonya_victory_2),
    f!(0xFFB5_F010, sonya_victory_3),
    f!(0xFFB5_F090, sonya_victory_done),
    f!(0xFFB5_F0B0, sonya_victory_short),
    f!(0xFFB5_F180, sonya_victory_short_done),
    f!(0xFFB5_EBA0, nightwolf_victory),
    f!(0xFFB5_EC40, nightwolf_victory_2),
    f!(0xFFB5_EC90, nightwolf_victory_3),
    f!(0xFFB5_ED50, nightwolf_victory_4),
    f!(0xFFB5_EDD0, nightwolf_victory_done),
    f!(0xFFB5_EDF0, jax_victory),
    f!(0xFFB5_EED0, jax_victory_done),
    f!(0xFFB5_F820, kano_victory),
    f!(0xFF9A_EBA0, opp_anim_step_a10),
    f!(0xFF9B_9210, opp_char_anim_a11),
    f!(0xFFB0_0F90, endurance_title),
    f!(0xFFB0_1170, endurance_title_b),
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

/// A9 = character A9's part list, past the entries of kind 8.
pub fn char_parts_list(c: &mut Ctx) {
    c.a[9] = c.sll(c.a[9], 5);
    c.a[9] = c.add(c.a[9], super::sym::CHAR_ANIMS);
    c.a[9] = c.ld(c.a[9], 1);
    c.a[9] = c.ld(c.a[9], 1);
    loop {
        c.a[0] = c.ld(c.a[9], 1);
        c.cmp(c.a[0], 8);
        if !c.z() {
            break;
        }
        c.a[9] = c.ld(c.a[9] + 0x40, 1);
    }
}

/// A8's start x: 60h (90h for character 18h) in from its side.
pub fn fighter_start_x(c: &mut Ctx) {
    c.a[3] = c.movi(0x60);
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0x18);
    if c.z() {
        c.a[3] = c.add(c.a[3], 0x30);
    }
    c.a[2] = c.ld(0x0105_DAE0, 0);
    c.a[0] = c.ld(super::sym::P1_OBJ, 1);
    c.cmp(c.a[8], c.a[0]);
    if !c.z() {
        c.a[2] = c.add(c.a[2], 0x18F);
        c.a[3] = c.neg(c.a[3]);
    }
    c.a[2] = c.add(c.a[2], c.a[3]);
    c.st_(c.a[8] + 0x90, 0, c.a[2]);
}

/// A process (A7, id by side from 7000800h) sharing A13's opponent, A10
/// in its A10 slot, no attached object.
pub fn spawn_side_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x0700_0800);
    if c.call(super::misc::side_word, 0xFFAB_55A0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    if c.call(super::process::process_create, 0xFFAB_55E0) {
        return;
    }
    let (a0, a13) = (c.a[0], c.a[13]);
    c.mvm(a13 + 0x140, a0 + 0x140, 1);
    c.mvm(a13 + 0x170, a0 + 0x170, 1);
    c.st_(a0 + 0xC0, 1, c.a[10]);
    c.a[1] = c.clr();
    c.st_(a0 + 0x100, 1, c.a[1]);
    c.st_(a13 + 0x190, 1, c.a[1]);
}

/// Throw animation (23h) at rate A0.
pub fn throw_anim(c: &mut Ctx) {
    c.pushf(1, c.a[0]);
    c.a[9] = c.movi(0x23);
    if c.call(super::obj::char_anim, 0xFFAB_EB40) {
        return;
    }
    c.mmfm_sp(&[0]);
    super::play::anim_play(c);
}

/// *A1 = the shadow y word for A0 (table FFB028F0).
pub fn fighter_shadow_y(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFFB0_28F0);
    c.a[0] = c.ld(c.a[0], 0);
    c.st_(c.a[1], 0, c.a[0]);
}

/// The alternate palette (flag 40h on A8, palette per character from
/// FFB04C20); A13+210h bit 5 cleared.
pub fn fighter_alt_palette(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x160, 0);
    c.a[1] = c.or(c.a[1], 0x40);
    c.st_(c.a[8] + 0x160, 0, c.a[1]);
    c.a[0] = c.movi(0xFFB0_4C20);
    if c.call(super::obj::char_long, 0xFFB0_4530) || c.call(super::objfx::obj_set_palette, 0xFFB0_4560) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[0] = c.and(c.a[0], 0xFFFF_FFDF);
    c.st_(c.a[13] + 0x210, 0, c.a[0]);
}

/// Create fighter A0's object from its part list, standing on the
/// floor, with its palette.
pub fn fighter_obj_make(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 7]);
    c.a[9] = c.mov(c.a[0]);
    c.a[5] = c.clr();
    c.a[3] = c.movi(0xFFB0_48E0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], c.a[3]);
    c.mmtm_sp(&[0, 2, 5, 9]);
    if c.call(char_parts_list, 0xFFB0_3F20) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    c.a[7] = c.clr();
    if c.call(super::create::obj_create_parts, 0xFFB0_3F70) {
        return;
    }
    c.mmfm_sp(&[0, 2, 5, 9]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[9]);
    c.a[0] = c.ld(c.a[8] + 0x160, 0);
    c.a[0] = c.or(c.a[0], c.a[5]);
    c.st_(c.a[8] + 0x160, 0, c.a[0]);
    if c.call(super::combo::flags_200_by_char, 0xFFB0_4020) || c.call(stand_on_floor, 0xFFB0_4040) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x210, 0, c.a[0]);
    if c.call(super::combo::fighter_palette, 0xFFB0_40A0) {
        return;
    }
    c.mmfm_sp(&[0, 1, 7]);
}

/// A8's palette: the character's (A0 table) palette, allocated.
pub fn char_palette_obj(c: &mut Ctx) {
    if c.call(super::obj::char_long, 0xFFB0_26A0) || c.call(super::palette::palette_get, 0xFFB0_26D0) {
        return;
    }
    c.st_(c.a[8] + 0x140, 1, c.a[0]);
}

/// Shadow flag (10h) on A0.
pub fn obj_a0_shadow_on(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[0] + 0x160, 0);
    c.a[1] = c.or(c.a[1], 0x10);
    c.st_(c.a[0] + 0x160, 0, c.a[1]);
}

/// Player 1's fighter object (side 1, z 50h) at its start, standing.
pub fn p1_fighter_obj(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.movk(1);
    c.a[2] = c.clr();
    c.a[6] = c.movi(0x0105_F4C0);
    if c.call(fighter_obj_make, 0xFFB0_2380) {
        return;
    }
    c.st_(super::sym::P1_OBJ, 1, c.a[8]);
    c.a[0] = c.movi(1);
    c.st_(c.a[8] + 0x1C0, 0, c.a[0]);
    c.a[0] = c.movi(0x50);
    c.st_(c.a[8] + 0xC0, 1, c.a[0]);
    if c.call(fighter_start_x, 0xFFB0_2450) {
        return;
    }
    c.a[9] = c.clr();
    super::anim::char_anim_step(c);
}

/// Player 2's (side 2, z 4Fh), facing left.
pub fn p2_fighter_obj(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_15E0, 0);
    c.a[1] = c.movk(1);
    c.a[2] = c.movk(1);
    c.a[6] = c.movi(0x0105_F9C0);
    if c.call(fighter_obj_make, 0xFFB0_2530) {
        return;
    }
    c.st_(super::sym::P2_OBJ, 1, c.a[8]);
    c.a[0] = c.movi(2);
    c.st_(c.a[8] + 0x1C0, 0, c.a[0]);
    c.a[0] = c.movi(0x4F);
    c.st_(c.a[8] + 0xC0, 1, c.a[0]);
    if c.call(fighter_start_x, 0xFFB0_2600) {
        return;
    }
    c.a[9] = c.clr();
    if c.call(super::anim::char_anim_step, 0xFFB0_2640) {
        return;
    }
    super::obj::obj_flip_x(c);
}

/// Shadows on (105F350) for both fighters.
pub fn both_shadows_on(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    c.st_(0x0105_F350, 0, c.a[0]);
    c.a[0] = c.ld(super::sym::P1_OBJ, 1);
    c.call(obj_a0_shadow_on, 0xFF9A_F9A0);
    c.a[0] = c.ld(super::sym::P2_OBJ, 1);
    obj_a0_shadow_on(c);
}

/// Player 1's fighter: its object, its process (human or CPU), the
/// switch ports, its palette, on the object list.
pub fn p1_fighter_create(c: &mut Ctx) {
    if c.call(p1_fighter_obj, 0xFFB0_1B10) {
        return;
    }
    c.a[1] = c.movi(1);
    c.a[7] = c.movi(0xFFB2_0CB0);
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        c.a[7] = c.movi(0xFF81_F160);
    }
    if c.call(super::process::process_create, 0xFFB0_1C20) {
        return;
    }
    c.st_(0x0106_0A10, 1, c.a[0]);
    let a8 = c.a[8];
    let a0 = c.a[0];
    c.mvm(a8 + 0xB0, a0 + 0x200, 0);
    c.st_(a0 + 0xC0, 1, a8);
    if c.call(proc_vars_clear, 0xFFB0_1CD0) {
        return;
    }
    let a0 = c.a[0];
    c.mvm(a8 + 0xB0, a0 + 0x200, 0);
    c.a[1] = c.movi(0x0187_FF80);
    c.st_(a0 + 0x100, 1, c.a[1]);
    c.a[1] = c.movi(0x0187_FFA1);
    c.st_(a0 + 0x120, 1, c.a[1]);
    c.a[0] = c.movi(0xFFB0_48E0);
    if c.call(char_palette_obj, 0xFFB0_1DF0) {
        return;
    }
    c.call(super::objlist::obj_insert_a8, 0xFFB0_1E20);
}

/// A picker's fighter A9 standing at x A1 (scrolled), in its palette.
pub fn picker_stance_create(c: &mut Ctx) {
    c.pushf(1, c.a[1]);
    c.a[11] = c.mov(c.a[9]);
    if c.call(char_parts_list, 0xFFA6_B6A0) || c.call(super::create::proc_obj_create, 0xFFA6_B6D0) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    c.st_(c.a[8] + 0x20, 1, c.a[10]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[11]);
    if c.call(stand_on_floor, 0xFFA6_B750) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[0] = c.or(c.a[0], 0x20);
    c.st_(c.a[13] + 0x210, 0, c.a[0]);
    if c.call(super::combo::fighter_palette, 0xFFA6_B870) {
        return;
    }
    c.call(super::objlist::obj_insert_a8, 0xFFA6_B8A0);
}

pub fn process_die_jmp(c: &mut Ctx) {
    super::process::process_die(c);
}

/// A bare RETS.
pub fn rets_only(_c: &mut Ctx) {}

pub fn z_set_51_a8(c: &mut Ctx) {
    c.a[0] = c.movi(0x51);
    c.st_(c.a[8] + 0xC0, 1, c.a[0]);
}

pub fn endurance_title_ret(_c: &mut Ctx) {}

pub fn action_604(c: &mut Ctx) {
    c.a[0] = c.movi(0x604);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
}

/// Stryker's victory: animation 0Dh, three more swings, the attached
/// object deleted, idle.
pub fn stryker_victory(c: &mut Ctx) {
    c.a[9] = c.movi(0xD);
    if c.call(super::obj::char_anim, 0xFFB5_F5A0) {
        return;
    }
    c.a[0] = c.movk(6);
    super::pstk_call(c, 0xFFB5_F5B0, 0xFF9B_B540);
}

pub fn stryker_victory_played(c: &mut Ctx) {
    c.a[11] = c.movk(3);
    stryker_victory_wait(c);
}

fn stryker_victory_wait(c: &mut Ctx) {
    c.a[0] = c.movi(6);
    c.call(super::process::process_sleep, 0xFFB5_F680);
}

pub fn stryker_victory_slept(c: &mut Ctx) {
    c.a[9] = c.movi(0xD);
    if c.call(super::obj::char_anim_skip, 0xFFB5_F6D0) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFB5_F6E0, 0xFF9B_B540);
}

pub fn stryker_victory_next(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return stryker_victory_wait(c);
    }
    if c.call(super::obj::delete_attached_obj, 0xFFB5_F790) {
        return;
    }
    c.a[0] = c.movk(6);
    super::pstk_call(c, 0xFFB5_F7A0, 0xFF9B_B540);
}

pub fn stryker_victory_done(c: &mut Ctx) {
    victory_idle(c);
}

pub fn victory_idle(c: &mut Ctx) {
    super::process::process_idle(c);
}

/// Player 2's fighter: object, process (human or CPU), +200h ground y,
/// stick/button addresses (187FF88/187FF99), p2_proc, palette (the
/// alternate one, flags 40h, when both sides are the same character).
pub fn p2_fighter_create(c: &mut Ctx) {
    if c.call(p2_fighter_obj, 0xFFB0_1E60) {
        return;
    }
    c.a[1] = c.movi(2);
    c.a[7] = c.movi(0xFFB2_0CB0);
    c.a[0] = c.ld(0x0106_1550, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        c.a[7] = c.movi(0xFF81_F160);
    }
    if c.call(super::process::process_create, 0xFFB0_1F70) {
        return;
    }
    let a8 = c.a[8];
    let a0 = c.a[0];
    c.mvm(a8 + 0xB0, a0 + 0x200, 0);
    c.st_(a0 + 0xC0, 1, a8);
    if c.call(proc_vars_clear, 0xFFB0_1FF0) {
        return;
    }
    let a0 = c.a[0];
    c.mvm(a8 + 0xB0, a0 + 0x200, 0);
    c.a[1] = c.movi(0x0187_FF88);
    c.st_(a0 + 0x100, 1, c.a[1]);
    c.a[1] = c.movi(0x0187_FF99);
    c.st_(a0 + 0x120, 1, c.a[1]);
    c.st_(0x0106_15C0, 1, a0);
    c.a[0] = c.movi(0xFFB0_48E0);
    c.a[4] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[4], 4);
    if !c.z() {
        let v = c.a[0];
        c.push(v);
        if c.call(main_palette_ok, 0xFFB0_21B0) {
            return;
        }
        c.mmfm_sp(&[0]);
        if !c.c() {
            c.a[0] = c.ld(c.a[8] + 0x160, 0);
            c.a[0] = c.or(c.a[0], 0x40);
            let (a, v) = (c.a[8] + 0x160, c.a[0]);
            c.st_(a, 0, v);
            c.a[0] = c.movi(0xFFB0_4C20);
        }
    }
    if c.call(char_palette_obj, 0xFFB0_22A0) {
        return;
    }
    c.call(super::objlist::obj_insert_a8, 0xFFB0_22D0);
}

/// C set when A8 may use its main palette; clear when it must take the
/// alternate (both sides the same character, A8 being player 2; char 0Ch
/// compares by A8's own char).
pub fn main_palette_ok(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.ld(0x0106_15E0, 0);
    c.a[2] = c.ld(0x0106_09D0, 1);
    c.cmp(c.a[2], c.a[8]);
    if !c.z() {
        c.a[1] = c.xor(c.a[1], c.a[0]);
        c.a[0] = c.xor(c.a[0], c.a[1]);
        c.a[1] = c.xor(c.a[1], c.a[0]);
    }
    let same;
    c.cmp(c.a[1], 0xC);
    if c.z() {
        c.cmp(c.a[1], c.a[0]);
        if c.z() {
            c.a[2] = c.ld(0x0106_1580, 1);
            c.cmp(c.a[8], c.a[2]);
            same = c.z();
        } else {
            same = false;
        }
    } else {
        c.cmp(c.a[0], 0xC);
        if c.z() {
            c.a[2] = c.ld(c.a[8] + 0x1F0, 0);
            c.cmp(c.a[2], 0xC);
            if c.z() {
                same = false;
            } else {
                c.cmp(c.a[1], c.a[2]);
                same = c.z();
            }
        } else {
            c.cmp(c.a[1], c.a[0]);
            if !c.z() {
                same = false;
            } else {
                c.a[2] = c.ld(0x0106_1580, 1);
                c.cmp(c.a[8], c.a[2]);
                same = c.z();
            }
        }
    }
    c.setc(!same);
}

/// Both fighters (shadow y first; which is created first by the random
/// seed's sign), each other's opponent process/object, then by play mode
/// (inline switch).
pub fn fighters_create(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.movi(0x0105_F310);
    if c.call(fighter_shadow_y, 0xFFB0_0C20) {
        return;
    }
    c.a[0] = c.ld(0x0106_15E0, 0);
    c.a[1] = c.movi(0x0105_F320);
    if c.call(fighter_shadow_y, 0xFFB0_0CA0) {
        return;
    }
    c.a[0] = c.ld(0x0105_B950, 1);
    if c.cc(crate::ctx::Cc::Mi) {
        if c.call(p1_fighter_create, 0xFFB0_0D50) || c.call(p2_fighter_create, 0xFFB0_0D70) {
            return;
        }
    } else if c.call(p2_fighter_create, 0xFFB0_0D00) || c.call(p1_fighter_create, 0xFFB0_0D20) {
        return;
    }
    c.a[8] = c.ld(0x0106_09D0, 1);
    c.a[9] = c.ld(0x0106_1580, 1);
    c.a[0] = c.ld(0x0106_0A10, 1);
    c.a[1] = c.ld(0x0106_15C0, 1);
    let (a0, a1) = (c.a[0], c.a[1]);
    c.st_(a1 + 0x170, 1, a0);
    c.st_(a0 + 0x170, 1, a1);
    c.st_(a1 + 0x140, 1, c.a[8]);
    c.st_(a0 + 0x140, 1, c.a[9]);
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(2);
    c.push(0xFFB0_0F20);
    super::misc::switch_inline(c);
}

/// Round end for a fighter (A13) not yet handled (210h bit 1): if it
/// has no fewer wins than the other side, it is marked (210h bit 1) and,
/// without proc flag 0 as a human, stands (human_stand), else the CPU's
/// finish-him entry; the other side goes to FFB5D810. The caller's
/// return is dropped.
pub fn round_end_finish_him(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[4] = c.ld(a13 + 0x210, 0);
    if c.btst(c.a[4], 1) {
        return;
    }
    c.a[1] = c.pop();
    c.a[0] = c.ld(0x0106_0A90, 0);
    c.a[1] = c.ld(0x0106_1640, 0);
    c.a[2] = c.ld(a13 + 0x20, 0);
    c.cmp(c.a[2], 1);
    if !c.z() {
        c.a[1] = c.xor(c.a[1], c.a[0]);
        c.a[0] = c.xor(c.a[0], c.a[1]);
        c.a[1] = c.xor(c.a[1], c.a[0]);
    }
    c.cmp(c.a[0], c.a[1]);
    if c.c() {
        c.jump = Some(0xFFB5_D810);
        return;
    }
    c.a[4] = c.ld(a13 + 0x210, 0);
    c.a[4] = c.or(c.a[4], 2);
    c.st_(a13 + 0x210, 0, c.a[4]);
    if c.call(super::obj::proc_flag0, 0xFFB5_D480) {
        return;
    }
    if c.c() {
        c.jump = Some(0xFF81_F920);
        return;
    }
    c.a[0] = c.clr();
    c.jump = Some(0xFFB2_9B60);
}

/// Round end with side A2 the winner: the caller's return dropped; the
/// winner poses (victory_pose), the loser collapses.
pub fn round_end_p1_won(c: &mut Ctx) {
    c.a[2] = c.movk(1);
    round_end_won(c);
}

pub fn round_end_p2_won(c: &mut Ctx) {
    c.a[2] = c.movk(2);
    round_end_won(c);
}

fn round_end_won(c: &mut Ctx) {
    c.a[3] = c.pop();
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x20, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.z() {
        c.jump = Some(0xFFB5_E460);
        return;
    }
    if c.call(super::obj::set_handler_p, 0xFFB5_E2F0) {
        return;
    }
    c.jump = Some(0xFFB5_FB00);
}

/// A8's palette from its character's long in FFB07AB0 (palette_temp).
pub fn char_palette_set(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB0_7AB0);
    if c.call(super::obj::char_long, 0xFFB0_7A90) {
        return;
    }
    super::animcmd::palette_temp(c);
}

/// Victory poses: animation Dh played in parts, then victory_idle.
pub fn sonya_victory(c: &mut Ctx) {
    c.a[9] = c.movi(0xD);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFB5_EF40) {
        return;
    }
    c.a[0] = c.movk(5);
    super::pstk_call(c, 0xFFB5_EF50, 0xFF9B_B540);
}

pub fn sonya_victory_2(c: &mut Ctx) {
    c.a[0] = c.movi(0xC);
    c.call(process_sleep, 0xFFB5_F010);
}

pub fn sonya_victory_3(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFB5_F020, 0xFF9B_B540);
}

pub fn sonya_victory_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_FE30);
}

pub fn sonya_victory_short(c: &mut Ctx) {
    c.a[9] = c.movi(0xD);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFB5_F100) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFB5_F110, 0xFF9B_B540);
}

pub fn sonya_victory_short_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_FE30);
}

pub fn nightwolf_victory(c: &mut Ctx) {
    c.a[9] = c.movi(0x5_000D);
    super::pstk_call(c, 0xFFB5_EBD0, 0xFF9B_B100);
}

pub fn nightwolf_victory_2(c: &mut Ctx) {
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFB5_EC90);
}

pub fn nightwolf_victory_3(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_A5F0, 0xFFB5_ECD0) || super::call_ptr(c, 0xFF9B_A590, 0xFFB5_ED00) {
        return;
    }
    c.a[0] = c.movi(9);
    c.call(process_sleep, 0xFFB5_ED50);
}

pub fn nightwolf_victory_4(c: &mut Ctx) {
    c.a[0] = c.movk(6);
    super::pstk_call(c, 0xFFB5_ED60, 0xFF9B_B540);
}

pub fn nightwolf_victory_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_FE30);
}

pub fn jax_victory(c: &mut Ctx) {
    c.a[9] = c.movi(0xD);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFB5_EE40) {
        return;
    }
    c.a[0] = c.movk(6);
    c.a[1] = c.movk(0xC);
    super::pstk_call(c, 0xFFB5_EE60, 0xFFB5_F9C0);
}

pub fn jax_victory_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_FE30);
}

pub fn kano_victory(c: &mut Ctx) {
    c.a[10] = c.movk(4);
    super::jump_ptr(c, 0xFFB5_F8E0);
}

/// anim_step for the opponent's object A10 (A11 the script, kept).
pub fn opp_anim_step_a10(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9, 13]);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    c.a[9] = c.mov(c.a[11]);
    c.a[8] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFF9A_EC30) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.mmfm_sp(&[8, 9, 13]);
}

/// opp_char_anim with the anim number in A11 (kept), A10 = opponent.
pub fn opp_char_anim_a11(c: &mut Ctx) {
    c.push(c.a[9]);
    c.a[9] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFF9B_92C0, 0xFF9B_9260) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[9] = c.pop();
}

/// Endurance (one human): the next pair's title, the partner taking
/// over walks in from the side (its x moved 10h).
pub fn endurance_title(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF81_22A0, 0xFFB0_0FC0) {
        return;
    }
    if c.z() {
        return;
    }
    c.cmp(c.a[0], 2);
    if c.z() {
        return;
    }
    if super::call_ptr(c, 0xFF81_3630, 0xFFB0_1030) {
        return;
    }
    c.a[11] = c.mov(c.a[0]);
    c.a[11] = c.dec(c.a[11], 1);
    if super::call_ptr(c, 0xFF80_C9C0, 0xFFB0_1080) {
        return;
    }
    if !c.c() {
        return;
    }
    c.push(c.a[0]);
    c.a[8] = c.movi(0xFFB0_19D0);
    c.a[9] = c.movi(0xED_00C8);
    pstk_call(c, 0xFFB0_1100, 0xFFB6_2FE0);
}

pub fn endurance_title_b(c: &mut Ctx) {
    c.a[0] = c.pop();
    c.a[0] = c.and(c.a[0], 0xFFFF_FF7F);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFA8_8960);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[1] = c.ld(c.a[13] + 0x190, 0);
    c.a[1] = c.inc(c.a[1], 1);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[9] = c.ld(c.a[0], 0);
    c.a[6] = c.movi(0xFFFF_FFF0);
    c.a[7] = c.ld(super::sym::P2_OBJ, 1);
    c.a[14] = c.movi(0xFFB0_15C0);
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[6] = c.neg(c.a[6]);
        c.a[7] = c.ld(super::sym::P1_OBJ, 1);
        c.a[14] = c.movi(0xFFB0_16C0);
    }
    c.mmtm_sp(&[6, 7]);
    if super::call_ptr(c, c.a[14], 0xFFB0_13F0) {
        return;
    }
    c.mmfm_sp(&[6, 7]);
    let a7 = c.a[7];
    c.a[0] = c.ld(a7 + 0x90, 0);
    c.a[0] = c.add(c.a[0], c.a[6]);
    c.st_(a7 + 0x90, 0, c.a[0]);
}
