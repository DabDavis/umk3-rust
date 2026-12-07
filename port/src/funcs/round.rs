//! The round timer (fight_start): the fight is live, the clock counts
//! 99 down (a tick every 0Bh frames, 16h in play mode 1) until a fighter's
//! health is 0 or time is up; then the outcome and the draw check.

use crate::ctx::Ctx;
use crate::Func;

use super::process::process_sleep;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF80_D840, fight_start),
    f!(0xFF80_D9F0, timer_digit),
    f!(0xFF80_DBD0, timer_slept),
    f!(0xFF80_DD20, health_outcome),
    f!(0xFF80_DEB0, round_over),
    f!(0xFF9A_F290, set_game_state),
    f!(0xFF9B_26F0, kill_id_100),
    f!(0xFF81_2120, round_draw_check),
    f!(0xFF9A_1170, match_wins_show_c8),
    f!(0xFF9A_11B0, match_wins_show_bb),
];

const FIGHT_LIVE: u32 = 0x0106_2150;
const GAME_STATE: u32 = 0x0106_0960;
const PLAY_MODE: u32 = 0x0106_2FF0;
const TIMER_ONES: u32 = 0x0105_F340;
const TIMER_TENS: u32 = 0x0105_F330;
const P1_HEALTH: u32 = 0x0106_0A60;
const P2_HEALTH: u32 = 0x0106_1610;
const ROUND_NUM: u32 = 0x0106_2290;
/// The timer digits' display objects.
const TIMER_ONES_OBJ: u32 = 0x0105_E9F0;
const TIMER_TENS_OBJ: u32 = 0x0105_EAB0;
const GAME_OVER: u32 = 0xFF81_37E0;

/// A process-stack call (from the round start): the round's clock.
/// Returns A11: 0 P1 won, 1 P2 won, 2 equal health, 3 time up.
pub fn fight_start(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    c.st_(FIGHT_LIVE, 0, c.a[0]);
    c.a[0] = c.ld(GAME_STATE, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return super::jump_ptr(c, 0xFF96_9950);
    }
    c.a[0] = c.movi(2);
    if c.call(set_game_state, 0xFF80_D950) {
        return;
    }
    c.a[9] = c.movk(0xB);
    c.a[0] = c.ld(PLAY_MODE, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        c.a[9] = c.sll(c.a[9], 1);
    }
    c.a[11] = c.movk(9);
    c.a[10] = c.movk(9);
    timer_digit(c);
}

/// Show the clock (A11 A10); under 20: the warning sound; at 00 time is
/// up; else count A9 ticks of 3 frames.
pub fn timer_digit(c: &mut Ctx) {
    c.st_(TIMER_ONES, 0, c.a[10]);
    c.st_(TIMER_TENS, 0, c.a[11]);
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.movi(TIMER_ONES_OBJ);
    if c.call(match_wins_show_c8, 0xFF80_DAC0) {
        return;
    }
    c.cmp(c.a[11], 2);
    if c.c() {
        c.a[0] = c.movi(0x17);
        if c.call(super::sound::sound_call, 0xFF80_DB40) {
            return;
        }
    }
    c.a[0] = c.mov(c.a[10]);
    c.a[0] = c.add(c.a[0], c.a[11]);
    if c.z() {
        c.a[11] = c.clr();
        c.st_(TIMER_ONES, 0, c.a[11]);
        c.st_(TIMER_TENS, 0, c.a[11]);
        c.a[11] = c.movk(3);
        return round_over(c);
    }
    c.a[8] = c.mov(c.a[9]);
    timer_sleep(c);
}

fn timer_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFF80_DBD0);
}

pub fn timer_slept(c: &mut Ctx) {
    c.a[0] = c.ld(P1_HEALTH, 0);
    if c.z() {
        return health_outcome(c);
    }
    c.a[0] = c.ld(P2_HEALTH, 0);
    if c.z() {
        return health_outcome(c);
    }
    c.a[8] = c.a[8].wrapping_sub(1);
    if c.a[8] != 0 {
        return timer_sleep(c);
    }
    c.a[10] = c.dec(c.a[10], 1);
    if !c.cc(crate::ctx::Cc::Mi) {
        return timer_digit(c);
    }
    c.a[10] = c.movk(9);
    c.a[11] = c.dec(c.a[11], 1);
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.movi(TIMER_TENS_OBJ);
    if c.call(match_wins_show_bb, 0xFF80_DD10) {
        return;
    }
    timer_digit(c);
}

/// A11 by health: 0 P1 ahead, 1 P2 ahead, 2 equal.
pub fn health_outcome(c: &mut Ctx) {
    c.a[1] = c.ld(P1_HEALTH, 0);
    c.a[2] = c.ld(P2_HEALTH, 0);
    c.cmp(c.a[2], c.a[1]);
    if c.z() {
        c.a[11] = c.movk(2);
    } else {
        c.a[6] = c.movk(1);
        c.cmp(c.a[1], c.a[2]);
        if c.cc(crate::ctx::Cc::Hi) {
            c.a[11] = c.clr();
        } else {
            c.a[11] = c.movk(1);
        }
    }
    round_over(c);
}

/// Kill the id 100h objects and processes, the draw check, return.
pub fn round_over(c: &mut Ctx) {
    if c.call(kill_id_100, 0xFF80_DEE0) {
        return;
    }
    if c.call(round_draw_check, 0xFF80_DF00) {
        return;
    }
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFF80_DF30;
    c.jump = Some(r);
}

/// game_state = A0 unless it is 1.
pub fn set_game_state(c: &mut Ctx) {
    c.a[1] = c.ld(GAME_STATE, 0);
    c.cmp(c.a[1], 1);
    if !c.z() {
        c.st_(GAME_STATE, 0, c.a[0]);
    }
}

/// Kill the objects and processes with id 100h.
pub fn kill_id_100(c: &mut Ctx) {
    c.a[0] = c.movi(0x100);
    if c.call(super::misc::obj_kill_id, 0xFF9B_2740) {
        return;
    }
    c.a[0] = c.movi(0x100);
    super::process::process_kill_id(c);
}

/// Both at full health (14Ch together) or round 5 up: drop the caller,
/// game over.
pub fn round_draw_check(c: &mut Ctx) {
    c.a[0] = c.ld(P1_HEALTH, 0);
    c.a[1] = c.ld(P2_HEALTH, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.cmp(c.a[0], 0x14C);
    if !c.z() {
        c.a[0] = c.ld(ROUND_NUM, 0);
        c.cmp(c.a[0], 5);
        if c.c() {
            return;
        }
    }
    c.a[0] = c.pop();
    if c.call(super::human::proc_stack_reset, 0xFF81_2280) {
        return;
    }
    super::jump_ptr(c, GAME_OVER);
}

/// The digit A1 into the display object at A0 (image from the FF9A2CE0
/// table, palette 700C8h, +2 for a 1).
pub fn match_wins_show_c8(c: &mut Ctx) {
    c.a[5] = c.movi(0x700C8);
    digit_show(c);
}

/// As match_wins_show_c8 with palette 700BBh.
pub fn match_wins_show_bb(c: &mut Ctx) {
    c.a[5] = c.movi(0x700BB);
    digit_show(c);
}

fn digit_show(c: &mut Ctx) {
    c.cmp(c.a[1], 1);
    if c.z() {
        c.a[5] = c.add(c.a[5], 2);
    }
    c.a[1] = c.sll(c.a[1], 5);
    c.a[1] = c.add(c.a[1], 0xFF9A_2CE0);
    c.a[1] = c.ld(c.a[1], 1);
    let a1 = c.a[1];
    c.a[2] = c.ld(a1.wrapping_add(0x40), 1);
    c.a[3] = c.ld(a1, 1);
    c.a[4] = c.ld(a1.wrapping_add(0x60), 0);
    c.a[4] = c.or(c.a[4], 0x8002);
    c.a[4] = c.sll(c.a[4], 16);
    let a0 = c.a[0];
    c.st_(a0.wrapping_add(0x20), 1, c.a[2]);
    c.st_(a0.wrapping_add(0x60), 1, c.a[3]);
    c.st_(a0, 1, c.a[4]);
    c.st_(a0.wrapping_add(0x40), 1, c.a[5]);
}
