//! Human button attacks: the jab (low punch, FF824760) and the throw
//! test it starts with. The jab's follow-ups (the second jab, the
//! hold-button variants, kode battles) stay in ROM.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFAF_EFE0, do_attack),
    f!(0xFFAF_EE60, do_attack_noanim),
    f!(0xFFAF_EEC0, do_attack_behind),
    f!(0xFFAF_F110, do_attack_check),
    f!(0xFFAF_F1A0, do_attack_slept),
    f!(0xFFB5_3F20, shake_screen),
    f!(0xFFAB_5AF0, projectile_hit),
    f!(0xFFAB_5CC0, opp_is_motaro),
    f!(0xFFAB_5040, opp_jade_glow),
    f!(0xFF9B_94A0, opp_char_word),
    f!(0xFFAB_5E70, opp_proc_flag2),
    f!(0xFF9F_22F0, close_kick),
    f!(0xFF9F_2410, close_kick_done),
    f!(0xFF9F_2590, close_kick_recover),
    f!(0xFF9F_2650, close_hp),
    f!(0xFF9F_27B0, close_hp_anim),
    f!(0xFF9F_2880, close_hp_done),
    f!(0xFF9F_29C0, close_hp_recover),
    f!(0xFF9F_85E0, close_hp_end),
    f!(0xFFAF_0D30, anim_rock),
    f!(0xFFAF_0DF0, anim_rock_half),
    f!(0xFFAF_0E60, anim_rock_back),
    f!(0xFFB4_B4C0, banner_scale_pos),
    f!(0xFF9F_80C0, kombo_press_clear),
    f!(0xFF82_5520, throw_try),
    f!(0xFF82_5780, throw_try_tail),
    f!(0xFF82_4760, human_lp),
    f!(0xFF82_4860, human_lp_swing),
    f!(0xFF82_49E0, human_lp_swung),
    f!(0xFF82_4B30, human_lp_pressed),
    f!(0xFF82_5D90, human_close_kick),
    f!(0xFF82_61A0, human_hk),
    f!(0xFF82_6330, human_lk),
    f!(0xFF82_53F0, human_close_hp),
    f!(0xFF82_3BB0, human_hp),
    f!(0xFF82_3C70, human_hp_swing),
    f!(0xFF82_3DF0, human_hp_swung),
    f!(0xFF82_3F00, human_hp_pressed),
    f!(0xFFAE_FD10, block_close_hp),
    f!(0xFFB4_AD00, fight_banner),
    f!(0xFFB4_AD80, finish_him_banner),
    f!(0xFFB4_AE10, finish_her_banner),
    f!(0xFFB4_AE90, banner_zoom),
    f!(0xFFB4_B180, banner_zoom_step),
    f!(0xFFB4_B300, banner_flash_dark),
    f!(0xFFB4_B3B0, banner_flash_next),
    f!(0xFFB4_B460, banner_done),
];

const KODE_NO_THROWS: u32 = 0x0106_2AE0;
const KODE_BATTLE_ON: u32 = 0x0106_2230;

fn fail(c: &mut Ctx) {
    c.setc(false);
}

/// C set when a throw can start: A7 = its reach; the opponent no boss,
/// throwable (flags bit 3 clear), on the ground, in reach and faced, not
/// already being thrown (action 304h); a CPU one may escape (ROM,
/// throw_escape_chance).
pub fn throw_try(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    super::obj::opp_is_boss(c);
    if c.c() {
        return fail(c);
    }
    c.a[1] = c.ld(KODE_NO_THROWS, 0);
    if !c.z() {
        return fail(c);
    }
    c.a[0] = c.ld(c.a[0] + 0x160, 0);
    if c.btst(c.a[0], 3) {
        return fail(c);
    }
    super::obj::opp_grounded(c);
    if c.c() {
        return fail(c);
    }
    super::obj::x_distance(c);
    c.cmp(c.a[3], c.a[7]);
    if c.cc(Cc::Hi) {
        return fail(c);
    }
    super::obj::facing_opponent(c);
    if !c.c() {
        return fail(c);
    }
    super::obj::opp_action(c);
    c.cmp(c.a[1], 0x304);
    if c.z() {
        return fail(c);
    }
    super::obj::opp_is_human(c);
    if !c.c() {
        c.push(0xFF82_5780);
        c.jump = Some(0xFF82_5A40);
        return;
    }
    throw_try_tail(c);
}

/// With process flag 0, not with the thrower's back 70h from a wall;
/// a human opponent holding back escapes.
pub fn throw_try_tail(c: &mut Ctx) {
    super::obj::proc_flag0(c);
    if c.c() {
        super::input::edge_distances(c);
        super::obj::opp_is_right(c);
        if !c.c() {
            c.a[5] = c.mov(c.a[6]);
        }
        c.cmp(c.a[5], 0x70);
        if c.c() {
            return fail(c);
        }
    }
    let (s8, s13) = (c.a[8], c.a[13]);
    c.a[8] = c.ld(s13 + 0x140, 1);
    c.a[13] = c.ld(s13 + 0x170, 1);
    super::input::stick_back_held(c);
    c.a[8] = s8;
    c.a[13] = s13;
    let held = c.c();
    c.setc(!held);
}

/// Jab: a throw if close enough (ROM), else animation Fh.
pub fn human_lp(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFF82_4780) {
        return;
    }
    super::obj::set_handler_p(c);
    c.a[7] = c.movi(0x40);
    if c.call(throw_try, 0xFF82_47E0) {
        return;
    }
    if c.c() {
        c.jump = Some(0xFF82_5960);
        return;
    }
    super::input::draw_in_front(c);
    c.a[9] = c.movk(0xF);
    if c.call(super::obj::char_anim, 0xFF82_4860) {
        return;
    }
    human_lp_swing(c);
}

/// The swing: attack 3, its sounds, the animation (action 102h, 3 frames
/// a step; process-stack call).
pub fn human_lp_swing(c: &mut Ctx) {
    super::input::press_last(c);
    c.st_(c.a[13] + 0x270, 1, c.a[0]);
    c.a[0] = c.movk(3);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFF82_4910) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFF82_4940) {
        return;
    }
    c.a[0] = c.movk(3);
    c.a[1] = c.movi(0x102);
    pstk(c, 0xFF82_4970);
    super::play::anim_play_action(c);
}

/// GETPC A7 at `at`; ADDI 60h,A7; MOVE A7,-*A12.
fn pstk(c: &mut Ctx, at: u32) {
    c.a[7] = c.add(at + 0x10, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
}

/// Swung: check the hit, then up to 5 frames for another press.
pub fn human_lp_swung(c: &mut Ctx) {
    c.a[0] = c.ld(KODE_BATTLE_ON, 0);
    if !c.z() {
        c.jump = Some(0xFF82_4FB0);
        return;
    }
    c.a[10] = c.movk(1);
    c.a[11] = c.movk(3);
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::hit::attack_check, 0xFF82_4A80) {
        return;
    }
    if c.c() {
        c.a[11] = c.clr();
        c.a[11] = c.not(c.a[11]);
    }
    c.a[10] = c.movk(5);
    pstk(c, 0xFF82_4AC0);
    super::human::wait_new_press(c);
}

/// Another press (A0 high word: the button): 0 goes on at FF825020, 1 at
/// FF824BB0 (the second swing); none or another: the recovery (FF824FB0).
/// All ROM.
pub fn human_lp_pressed(c: &mut Ctx) {
    if !c.c() {
        c.jump = Some(0xFF82_4FB0);
        return;
    }
    c.a[0] = c.srl(c.a[0], 16);
    c.cmp(c.a[0], 0);
    if c.z() {
        c.jump = Some(0xFF82_5020);
        return;
    }
    c.cmp(c.a[0], 1);
    c.jump = Some(if c.z() { 0xFF82_4BB0 } else { 0xFF82_4FB0 });
}

/// Within 4Ah of a grounded opponent: drop the return address, the close
/// kick (ROM, a process-stack call), then back to neutral.
pub fn human_close_kick(c: &mut Ctx) {
    super::obj::x_distance(c);
    c.cmp(c.a[3], 0x4A);
    if c.cc(Cc::Hi) {
        return;
    }
    super::obj::opp_grounded(c);
    if c.c() {
        return;
    }
    c.a[0] = c.pop();
    pstk(c, 0xFF82_5E40);
    c.jump = Some(0xFF9F_22F0);
}

/// HK: back held: the roundhouse; close: the close kick; else the high
/// kick (the moves are ROM, process-stack calls).
pub fn human_hk(c: &mut Ctx) {
    super::obj::set_handler_p(c);
    super::input::stick_back_held(c);
    if c.c() {
        pstk(c, 0xFF82_62A0);
        c.jump = Some(0xFF9D_7210);
        return;
    }
    if c.call(human_close_kick, 0xFF82_6210) {
        return;
    }
    pstk(c, 0xFF82_6210);
    c.jump = Some(0xFF9D_7300);
}

/// LK: close: the close kick; back held: the sweep; else the low kick.
pub fn human_lk(c: &mut Ctx) {
    super::obj::set_handler_p(c);
    if c.call(human_close_kick, 0xFF82_6370) {
        return;
    }
    super::input::stick_back_held(c);
    if c.c() {
        pstk(c, 0xFF82_6430);
        c.jump = Some(0xFF9D_72B0);
        return;
    }
    pstk(c, 0xFF82_63A0);
    c.jump = Some(0xFF9D_72D0);
}

/// Within 4Ah of a grounded opponent: drop the return address, the close
/// high punch (ROM, a process-stack call), then back to neutral.
pub fn human_close_hp(c: &mut Ctx) {
    super::obj::opp_grounded(c);
    if c.c() {
        return;
    }
    super::obj::x_distance(c);
    c.cmp(c.a[3], 0x4A);
    if c.cc(Cc::Hi) {
        return;
    }
    c.a[0] = c.pop();
    pstk(c, 0xFF82_54A0);
    c.jump = Some(0xFF9F_2650);
}

/// High punch: the close one if near, else animation Eh.
pub fn human_hp(c: &mut Ctx) {
    super::obj::set_handler_p(c);
    super::input::draw_in_front(c);
    if c.call(human_close_hp, 0xFF82_3C10) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFF82_3C30) {
        return;
    }
    c.a[9] = c.movk(0xE);
    if c.call(super::obj::char_anim, 0xFF82_3C70) {
        return;
    }
    human_hp_swing(c);
}

/// Attack 2, its sounds, the animation (action 101h, 3 frames a step).
pub fn human_hp_swing(c: &mut Ctx) {
    super::input::press_last(c);
    c.st_(c.a[13] + 0x270, 1, c.a[0]);
    c.a[0] = c.movk(2);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFF82_3D20) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFF82_3D50) {
        return;
    }
    c.a[0] = c.movk(3);
    c.a[1] = c.movi(0x101);
    pstk(c, 0xFF82_3D80);
    super::play::anim_play_action(c);
}

/// Check the hit, then up to 5 frames for another press.
pub fn human_hp_swung(c: &mut Ctx) {
    c.a[0] = c.ld(KODE_BATTLE_ON, 0);
    if !c.z() {
        c.jump = Some(0xFF82_4330);
        return;
    }
    c.a[10] = c.clr();
    c.a[11] = c.movk(2);
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::human::attack_check_mark, 0xFF82_3E80) {
        return;
    }
    c.a[10] = c.movk(5);
    pstk(c, 0xFF82_3E90);
    super::human::wait_new_press(c);
}

/// Another press: 1 goes on at FF824480, 0 at FF823F80; none or another:
/// the recovery (FF824330). All ROM.
pub fn human_hp_pressed(c: &mut Ctx) {
    if !c.c() {
        c.jump = Some(0xFF82_4330);
        return;
    }
    c.a[0] = c.srl(c.a[0], 16);
    c.cmp(c.a[0], 1);
    if c.z() {
        c.jump = Some(0xFF82_4480);
        return;
    }
    c.cmp(c.a[0], 0);
    c.jump = Some(if c.z() { 0xFF82_3F80 } else { 0xFF82_4330 });
}

/// A process-stack call: an attack move. move_begin, A9's animation (if
/// not negative), played (anim_play_action, A0 / A1 kept) to its active
/// part; then attack_check with A11 each frame for A10 frames. C: hit.
pub fn do_attack(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    if c.call(super::misc::move_begin, 0xFFAF_F030) {
        return;
    }
    do_attack_anim(c);
}

fn do_attack_anim(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[9]);
    if !c.cc(Cc::Mi) {
        if c.call(super::obj::char_anim, 0xFFAF_F080) {
            return;
        }
    }
    do_attack_play(c);
}

fn do_attack_play(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1]);
    c.a[7] = c.add(0xFFAF_F0B0, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    super::play::anim_play_action(c);
}

/// do_attack without a new animation.
pub fn do_attack_noanim(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    if c.call(super::misc::move_begin, 0xFFAF_EEB0) {
        return;
    }
    do_attack_play(c);
}

/// do_attack drawn behind the opponent.
pub fn do_attack_behind(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    if c.call(super::misc::move_begin, 0xFFAF_EF10) {
        return;
    }
    if c.call(super::input::draw_behind, 0xFFAF_EF40) {
        return;
    }
    do_attack_anim(c);
}

pub fn do_attack_check(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::hit::attack_check, 0xFFAF_F140) {
        return;
    }
    if c.c() {
        c.setc(true);
        return do_attack_end(c);
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAF_F1A0);
}

pub fn do_attack_slept(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return do_attack_check(c);
    }
    c.setc(false);
    do_attack_end(c);
}

fn do_attack_end(c: &mut Ctx) {
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFFAF_F210;
    c.jump = Some(r);
}

/// Shake the screen: process 103h (shake_proc) replaced, A11 = x:y
/// amounts split into A10 (low) and A11 (high).
pub fn shake_screen(c: &mut Ctx) {
    c.push(c.a[10]);
    c.a[10] = c.mov(c.a[11]);
    c.a[11] = c.srl(c.a[11], 16);
    c.a[10] = c.sll(c.a[10], 16);
    c.a[10] = c.srl(c.a[10], 16);
    c.a[0] = c.movi(0x103);
    c.a[7] = c.movi(0xFFB5_4020);
    if c.call(super::misc::process_replace, 0xFFB5_3FF0) {
        return;
    }
    c.a[10] = c.pop();
}

const KOMBO_LOOP: u32 = 0xFF9F_7340;

/// GETPC at `at` + 60h pushed on A12, then `to`.
fn pcall(c: &mut Ctx, at: u32, to: u32) {
    c.a[7] = c.add(at + 0x10, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    super::jump_ptr(c, to);
}

/// The close kick (animation 13h, attack 109h, 1 frame); on a hit the
/// char's kombo (kombo_roots_kick) if any, else action 601h and 15
/// frames; then the recovery.
pub fn close_kick(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFF9F_2320) {
        return;
    }
    c.a[0] = c.movk(1);
    c.a[10] = c.movk(1);
    c.a[1] = c.movi(0x109);
    c.a[9] = c.movi(0x13);
    c.a[11] = c.movi(0xE);
    pcall(c, 0xFF9F_23A0, 0xFFAF_EFE0);
}

pub fn close_kick_done(c: &mut Ctx) {
    if !c.c() {
        return close_kick_recover(c);
    }
    c.push(c.st);
    c.a[0] = c.movi(0xFF9F_2EA0);
    if c.call(super::obj::char_long, 0xFF9F_2490) {
        return;
    }
    if !c.z() {
        c.st = c.pop();
        c.a[11] = c.mov(c.a[0]);
        return super::jump_ptr(c, KOMBO_LOOP);
    }
    c.st = c.pop();
    c.a[0] = c.movi(0x601);
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[0]);
    if !c.c() {
        return close_kick_recover(c);
    }
    c.a[0] = c.movi(0xF);
    c.call(super::process::process_sleep, 0xFF9F_2590);
}

pub fn close_kick_recover(c: &mut Ctx) {
    c.a[0] = c.movk(6);
    super::human::anim_play_action0(c);
}

/// The close high punch (the char's animation from FF9F2A20, bit 7: the
/// alternate table; attack 10Ah, 5 frames); on a hit the char's kombo
/// (kombo_roots_hp) if any, else action 60Ah and 10 frames; then the
/// recovery (action 60Ah) and combo_end.
pub fn close_hp(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFF9F_2680) {
        return;
    }
    c.a[11] = c.movi(0xFFB0_2AD0);
    c.a[0] = c.movi(0xFF9F_2A20);
    if c.call(super::input::char_word, 0xFF9F_2710) {
        return;
    }
    c.btst(c.a[0], 7);
    if !c.z() {
        c.a[0] = c.and(c.a[0], 0xFFFF_FF7F);
        c.a[11] = c.movi(0xFFB0_2A90);
    }
    c.a[9] = c.mov(c.a[0]);
    if super::call_ptr(c, c.a[11], 0xFF9F_27B0) {
        return;
    }
    close_hp_anim(c);
}

pub fn close_hp_anim(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    c.a[1] = c.movi(0x10A);
    c.a[10] = c.movk(5);
    c.a[11] = c.movi(0xF);
    pcall(c, 0xFF9F_2810, 0xFFAF_EFE0);
}

pub fn close_hp_done(c: &mut Ctx) {
    if !c.c() {
        return close_hp_recover(c);
    }
    c.a[0] = c.movi(0xFF9F_2BA0);
    if c.call(super::obj::char_long, 0xFF9F_28F0) {
        return;
    }
    if !c.z() {
        c.a[11] = c.mov(c.a[0]);
        return super::jump_ptr(c, KOMBO_LOOP);
    }
    c.a[0] = c.movi(0x60A);
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[0]);
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFF9F_29C0);
}

pub fn close_hp_recover(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    c.a[1] = c.movi(0x60A);
    pcall(c, 0xFF9F_8570, 0xFF9B_B520);
}

pub fn close_hp_end(c: &mut Ctx) {
    if c.call(super::combo::combo_end, 0xFF9F_8610) {
        return;
    }
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFF9F_8640;
    c.jump = Some(r);
}

/// A process-stack call: rock between two frames of A9's animation
/// (A10 times, A11 ticks each), then stop.
pub fn anim_rock(c: &mut Ctx) {
    if c.call(super::obj::char_anim, 0xFFAF_0D60) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    anim_rock_step(c);
}

fn anim_rock_step(c: &mut Ctx) {
    pcall(c, 0xFFAF_0D80, 0xFFAF_0EF0);
}

pub fn anim_rock_half(c: &mut Ctx) {
    pcall(c, 0xFFAF_0DF0, 0xFFAF_0EF0);
}

pub fn anim_rock_back(c: &mut Ctx) {
    c.a[9] = c.sub(c.a[9], 0x40);
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return anim_rock_step(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFAF_0EC0) {
        return;
    }
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFFAF_0EF0;
    c.jump = Some(r);
}

/// Centre a banner scaled by A9 (x scale low word, y high): x = C7h -
/// (A11 / sx) / 2, y = 4Eh - (A10 / sy) / 2.
pub fn banner_scale_pos(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[11]);
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.zext(c.a[3], 0);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
    c.a[2] = c.movi(0xC7);
    c.a[1] = c.srl(c.a[1], 1);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.st_(c.a[8].wrapping_add(0x90), 0, c.a[2]);
    c.a[1] = c.mov(c.a[10]);
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.srl(c.a[3], 16);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
    c.a[2] = c.movi(0x4E);
    c.a[1] = c.srl(c.a[1], 1);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.st_(c.a[8].wrapping_add(0xB0), 0, c.a[2]);
}

/// Clear A8's player's six kombo press words (1062590, 10h apart, P2
/// at +10h).
pub fn kombo_press_clear(c: &mut Ctx) {
    c.a[3] = c.movk(0x10);
    c.a[1] = c.movi(0x0106_2590);
    c.a[0] = c.ld(0x0106_09D0, 1);
    c.cmp(c.a[8], c.a[0]);
    if !c.z() {
        c.a[1] = c.add(c.a[1], c.a[3]);
    }
    c.a[2] = c.clr();
    for _ in 0..5 {
        c.st_(c.a[1], 0, c.a[2]);
        c.a[1] = c.a[1].wrapping_add(c.fsize(0));
        c.a[1] = c.add(c.a[1], c.a[3]);
    }
    c.st_(c.a[1], 0, c.a[2]);
}

/// A projectile's hit check: never on Motaro (reflects) or a glowing
/// Jade (immune); else attack_check.
pub fn projectile_hit(c: &mut Ctx) {
    if c.call(opp_is_motaro, 0xFFAB_5B10) {
        return;
    }
    if c.c() {
        return c.setc(false);
    }
    c.push(c.a[0]);
    if c.call(opp_jade_glow, 0xFFAB_5B50) {
        return;
    }
    c.a[0] = c.pop();
    if c.c() {
        return c.setc(false);
    }
    super::hit::attack_check(c);
}

/// C: the opponent is Motaro (18h).
pub fn opp_is_motaro(c: &mut Ctx) {
    c.push(c.a[14]);
    c.a[14] = c.ld(c.a[13].wrapping_add(0x140), 1);
    c.a[14] = c.ld(c.a[14].wrapping_add(0x1F0), 0);
    c.cmp(c.a[14], 0x18);
    c.a[14] = c.pop();
    let z = c.z();
    c.setc(z);
}

/// C: the opponent is Jade (10h) with her glow process (id 11Fh,
/// attached to her) running.
pub fn opp_jade_glow(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[13].wrapping_add(0x140), 1);
    c.a[2] = c.ld(c.a[1].wrapping_add(0x1F0), 0);
    c.cmp(c.a[2], 0x10);
    if !c.z() {
        return c.setc(false);
    }
    c.a[0] = c.ld(0x0106_A0A0, 1);
    loop {
        c.a[3] = c.ld(c.a[0].wrapping_add(0x20), 0);
        c.cmp(c.a[3], 0x11F);
        if c.z() {
            c.a[3] = c.ld(c.a[0].wrapping_add(0xC0), 1);
            c.cmp(c.a[1], c.a[3]);
            if c.z() {
                return c.setc(true);
            }
        }
        c.a[0] = c.ld(c.a[0], 1);
        if c.z() {
            return c.setc(false);
        }
    }
}

/// char_word for the opponent.
pub fn opp_char_word(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13.wrapping_add(0x140), 1);
    c.a[13] = c.ld(a13.wrapping_add(0x170), 1);
    if c.call(super::input::char_word, 0xFF9B_9530) {
        return;
    }
    c.mmfm_sp(&[8, 13]);
}

/// C: the opponent's process has bit 2 of +210h.
pub fn opp_proc_flag2(c: &mut Ctx) {
    c.a[14] = c.ld(c.a[13].wrapping_add(0x170), 1);
    c.a[14] = c.ld(c.a[14].wrapping_add(0x210), 0);
    c.btst(c.a[14], 2);
    let z = c.z();
    c.setc(!z);
}

/// A blocked close high punch shakes the screen (40004h).
pub fn block_close_hp(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0004);
    if c.call(shake_screen, 0xFFAE_FD70) {
        return;
    }
    super::normals::block_kombo_b(c);
}

/// "FIGHT": no sound.
pub fn fight_banner(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[5] = c.movi(0xFFD7_91D0);
    c.a[9] = c.movi(0xFFB4_B610);
    banner_zoom(c);
}

pub fn finish_him_banner(c: &mut Ctx) {
    c.a[0] = c.movi(0x15);
    c.a[5] = c.movi(0xFFD7_9260);
    c.a[9] = c.movi(0xFFB4_B850);
    banner_zoom(c);
}

pub fn finish_her_banner(c: &mut Ctx) {
    c.a[0] = c.movi(0x16);
    c.a[5] = c.movi(0xFFD7_92F0);
    c.a[9] = c.movi(0xFFB4_BA90);
    banner_zoom(c);
}

/// Banner image A5 (sound A0, then animation A9) zoomed in from 3x to
/// full size at the screen center, flashed 6 times, animated, deleted.
pub fn banner_zoom(c: &mut Ctx) {
    let a13 = c.a[13];
    c.st_(a13 + 0x230, 1, c.a[9]);
    c.st_(a13 + 0x250, 0, c.a[0]);
    c.a[0] = c.movi(0x102);
    c.st_(a13 + 0x20, 0, c.a[0]);
    let a5 = c.a[5];
    c.a[11] = c.ld(a5, 0);
    c.a[11] = c.sll(c.a[11], 8);
    c.a[10] = c.ld(a5 + 0x10, 0);
    c.a[10] = c.sll(c.a[10], 8);
    if c.call(super::create::obj_create_flag1, 0xFFB4_AFA0) {
        return;
    }
    c.a[0] = c.movi(0x48);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objfx::obj_center_x, 0xFFB4_B010) {
        return;
    }
    c.a[9] = c.movi(0x0300_0300);
    c.st_(c.a[8] + 0x180, 1, c.a[9]);
    if c.call(super::objlist::obj_insert_a8, 0xFFB4_B090) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    if !c.z() && c.call(super::sound::sound_call, 0xFFB4_B0F0) {
        return;
    }
    banner_zoom_frame(c);
}

fn banner_zoom_frame(c: &mut Ctx) {
    c.st_(c.a[8] + 0x180, 1, c.a[9]);
    if c.call(banner_scale_pos, 0xFFB4_B130) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFB4_B180);
}

pub fn banner_zoom_step(c: &mut Ctx) {
    c.a[9] = c.sub(c.a[9], 0x0020_0020);
    c.cmp(c.a[9], 0x0100_0100);
    if !c.z() {
        return banner_zoom_frame(c);
    }
    c.st_(c.a[8] + 0x180, 1, c.a[9]);
    if c.call(super::objfx::obj_center_x, 0xFFB4_B240) {
        return;
    }
    c.a[9] = c.movk(6);
    banner_flash(c);
}

fn banner_flash(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFDC_80E0);
    if c.call(super::objfx::obj_set_palette, 0xFFB4_B2B0) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFFB4_B300);
}

pub fn banner_flash_dark(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFDC_7ED0);
    if c.call(super::objfx::obj_set_palette, 0xFFB4_B360) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFFB4_B3B0);
}

pub fn banner_flash_next(c: &mut Ctx) {
    c.a[9] = c.a[9].wrapping_sub(1);
    if c.a[9] != 0 {
        return banner_flash(c);
    }
    c.a[0] = c.movk(3);
    c.a[9] = c.ld(c.a[13] + 0x230, 1);
    super::pstk_call(c, 0xFFB4_B3F0, 0xFF9B_BDE0);
}

pub fn banner_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFB4_B4A0) {
        return;
    }
    super::misc::die_jmp(c);
}
