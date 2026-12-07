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
