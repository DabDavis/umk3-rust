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
    f!(0xFF81_22A0, humans_playing),
    f!(0xFF81_2330, count_if_1),
    f!(0xFF99_DE80, round_winner_char2),
    f!(0xFF99_DBC0, round_result_clear),
    f!(0xFF81_68F0, game_vars_reset_quiet),
    f!(0xFF81_0230, finish_him_allowed),
    f!(0xFF81_70A0, vs_kode_clear),
    f!(0xFF81_0E00, stage_next),
    f!(0xFF9A_FB20, fighters_both),
    f!(0xFF81_6E40, finish_banner_pick),
    f!(0xFF81_3FA0, game_vars_reset),
    f!(0xFF81_4420, match_wins_clear),
    f!(0xFF80_F120, round_outcome),
    f!(0xFF99_DDB0, round_winner_char_mode),
    f!(0xFF81_6DD0, both_chars),
    f!(0xFF99_E3A0, winner_text),
    f!(0xFF81_4C40, hist_clear),
    f!(0xFF81_3630, human_side),
    f!(0xFF81_6800, human_char_ptr),
    f!(0xFF81_6700, endurance_next),
    f!(0xFF81_1C10, round_announce),
    f!(0xFF81_1D90, round_announce_shown),
    f!(0xFF81_1DE0, round_announce_done),
    f!(0xFF81_19E0, round_intro_proc),
    f!(0xFF81_1AA0, round_intro_announced),
    f!(0xFF81_1B40, round_intro_fight),
    f!(0xFF81_1BE0, round_intro_done),
    f!(0xFF81_4600, round_start_reset),
    f!(0xFF81_0450, clrc_ret),
    f!(0xFF80_C9C0, endurance_pair_next),
    f!(0xFF81_2390, loser_out),
    f!(0xFF80_C130, round_end_by_health),
    f!(0xFF81_4590, kodes_clear),
    f!(0xFF81_72B0, round_setup_nop),
    f!(0xFF81_7070, word_inc),
    f!(0xFF9A_FDB0, word_inc_at),
    f!(0xFF81_5BA0, match_win_count),
    f!(0xFF80_8420, p1_start),
    f!(0xFF80_8470, p2_start),
    f!(0xFF80_84B0, start_press),
    f!(0xFF81_08B0, vs_kode_check),
    f!(0xFF81_0470, stage_by_chars),
    f!(0xFF81_2DA0, stage_music),
    f!(0xFF80_C0B0, vs_screen_first),
    f!(0xFF80_DF00, round_pstk_ret),
    f!(0xFF81_1E60, match_100_check),
    f!(0xFF81_2040, match_100_realm_done),
    f!(0xFF81_20F0, match_100_ret),
    f!(0xFF80_D0A0, round_setup),
    f!(0xFF80_D1D0, round_setup_video),
    f!(0xFF80_D460, round_setup_koded),
    f!(0xFF80_D510, round_setup_slept),
    f!(0xFF80_D7F0, round_setup_faded),
    f!(0xFF80_9920, match_loop),
    f!(0xFF80_9960, match_switch),
    f!(0xFF80_9A30, normal_match),
    f!(0xFF80_9AA0, normal_match_vs),
    f!(0xFF80_9B10, normal_match_checked),
    f!(0xFF80_9CA0, normal_match_round),
    f!(0xFF80_9CF0, normal_match_char_next),
    f!(0xFF80_9D70, normal_match_partner_in),
    f!(0xFF80_9D80, normal_match_outcome),
    f!(0xFF80_9DF0, normal_match_outcome_done),
    f!(0xFF80_9FE0, normal_match_finished),
    f!(0xFF80_A000, normal_match_result),
    f!(0xFF80_A0B0, normal_match_result_done),
    f!(0xFF99_CC00, round_result),
    f!(0xFF99_CDC0, round_result_texted),
    f!(0xFF99_CED0, round_result_slept),
    f!(0xFF99_CFB0, round_result_sounded),
    f!(0xFF99_D0E0, round_result_flawless),
    f!(0xFF99_D510, round_result_flawless_shown),
    f!(0xFF99_D580, round_result_finisher),
    f!(0xFF99_D740, round_result_finisher_slept),
    f!(0xFF99_D760, round_result_match),
    f!(0xFF99_D880, round_result_frozen),
    f!(0xFF99_D940, round_result_faded),
    f!(0xFF99_D9B0, round_result_cleared),
    f!(0xFF99_DA20, round_result_reset),
    f!(0xFF99_DA50, round_result_ret),
    f!(0xFF99_DA90, round_result_draw),
    f!(0xFF99_DB60, round_result_draw_shown),
    f!(0xFF99_DBB0, round_result_draw_slept),
    f!(0xFF99_E210, stage_sound_send),
    f!(0xFF81_2810, finish_him_start),
    f!(0xFF81_2930, finish_him_start_waited),
    f!(0xFF81_2AB0, finish_him_start_sounded),
    f!(0xFF81_2BE0, finish_him_start_slept),
    f!(0xFF80_F210, round_won_p1),
    f!(0xFF80_F300, round_won_p2),
    f!(0xFF80_F5E0, round_win_tail),
    f!(0xFF80_F420, round_timeout),
    f!(0xFF80_F4F0, round_decide),
    f!(0xFF81_5D40, cpu_skill_update),
    f!(0xFF81_56C0, match_next),
    f!(0xFF80_FD90, both_playing_check),
    f!(0xFF80_FE10, streak_initials_check),
    f!(0xFF82_7270, shang_round_start),
    f!(0xFF80_9270, start_side_new),
    f!(0xFF80_8AE0, start_press_attract),
    f!(0xFF80_8C00, start_press_switch),
    f!(0xFF80_94B0, start_continue_2on2),
    f!(0xFF80_9520, start_continue_2on2_b),
    f!(0xFF80_9570, player_join),
    f!(0xFF80_97E0, player_join_b),
    f!(0xFF80_9800, player_join_c),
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
    if super::mainmenu::practising(c) {
        return timer_sleep(c);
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

/// A0 = how many players are humans (state 1); Z if none.
pub fn humans_playing(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.ld(0x0106_09A0, 0);
    c.call(count_if_1, 0xFF81_2300);
    c.a[1] = c.ld(0x0106_1550, 0);
    count_if_1(c);
}

pub fn count_if_1(c: &mut Ctx) {
    c.cmp(c.a[1], 1);
    if c.z() {
        c.a[0] = c.inc(c.a[0], 1);
    }
    c.a[0] = c.mov(c.a[0]);
}

/// A0 = the round winner's character (round_end 1: player 1), 0Ch for a
/// morphed Shang (A1 its process, state bit 9).
pub fn round_winner_char2(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_0A10, 1);
    c.a[0] = c.ld(0x0106_09D0, 1);
    if c.z() {
        c.a[0] = c.ld(0x0106_0A30, 0);
        c.a[1] = c.ld(0x0106_22A0, 0);
        c.cmp(c.a[1], 1);
        if !c.z() {
            c.a[0] = c.ld(0x0106_15E0, 0);
        }
        return;
    }
    c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    c.a[14] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[14], 1);
    if !c.z() {
        c.a[1] = c.ld(0x0106_15C0, 1);
        c.a[0] = c.ld(0x0106_1580, 1);
        c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    }
    c.a[4] = c.ld(c.a[1] + 0x210, 0);
    if c.btst(c.a[4], 9) {
        c.a[0] = c.movk(0xC);
    }
}

/// Kill the round result's objects and processes (16h, 17h, 100h, 801h).
pub fn round_result_clear(c: &mut Ctx) {
    use super::misc::obj_kill_id;
    use super::process::process_kill_id;
    c.a[0] = c.movi(0x16);
    if c.call(obj_kill_id, 0xFF99_DC10) || c.call(process_kill_id, 0xFF99_DC40) {
        return;
    }
    c.a[0] = c.movi(0x17);
    if c.call(obj_kill_id, 0xFF99_DC90) || c.call(process_kill_id, 0xFF99_DCC0) {
        return;
    }
    c.a[0] = c.movi(0x100);
    if c.call(process_kill_id, 0xFF99_DD10) {
        return;
    }
    c.a[0] = c.movi(0x100);
    if c.call(obj_kill_id, 0xFF99_DD60) {
        return;
    }
    c.a[0] = c.movi(0x801);
    obj_kill_id(c);
}

/// A0 = the tower entry's word for the current fight (10622B0 list,
/// 10622D0 index); a boss entry (bit 7) maps through FFA88960 with
/// A13+190h cleared.
pub fn game_vars_reset_quiet(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_22B0, 1);
    if c.z() {
        return;
    }
    c.a[1] = c.ld(0x0106_22D0, 0);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 0);
    if !c.btst(c.a[0], 7) {
        return;
    }
    c.a[1] = c.clr();
    c.st_(c.a[13] + 0x190, 0, c.a[1]);
    c.a[0] = c.and(c.a[0], 0xFFFF_FF7F);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFA8_8960);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[1] = c.ld(c.a[13] + 0x190, 0);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 0);
}

/// C if FINISH HIM may run: no boss (17h-19h) fighting and time left.
pub fn finish_him_allowed(c: &mut Ctx) {
    use super::obj::eq_either;
    c.a[0] = c.ld(0x0106_15E0, 0);
    c.a[1] = c.ld(0x0106_0A30, 0);
    for (k, ret) in [(0x18, 0xFF81_02E0), (0x19, 0xFF81_0340), (0x17, 0xFF81_03A0)] {
        c.a[2] = c.movi(k);
        if c.call(eq_either, ret) {
            return;
        }
        if c.z() {
            c.setc(false);
            return;
        }
    }
    c.a[0] = c.ld(0x0105_F340, 0);
    c.a[1] = c.ld(0x0105_F330, 0);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.setc(!c.z());
}

/// Clear the VS kode digits.
pub fn vs_kode_clear(c: &mut Ctx) {
    c.a[0] = c.clr();
    for a in (0x0106_2E10..=0x0106_2E60).step_by(0x10) {
        c.st_(a, 0, c.a[0]);
    }
}

/// The next stage of the stage order (a longer list once Mileena,
/// Ermac and classic Sub-Zero are all unlocked), wrapping to the start.
pub fn stage_next(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_3170, 0);
    c.a[0] = c.inc(c.a[0], 1);
    loop {
        c.st_(0x0106_3170, 0, c.a[0]);
        c.a[0] = c.sll(c.a[0], 4);
        c.a[1] = c.movi(0xFF81_1070);
        'u: {
            for a in [0x0106_21E0, 0x0106_21F0, 0x0106_2200] {
                c.a[2] = c.ld(a, 0);
                if c.z() {
                    break 'u;
                }
            }
            c.a[1] = c.movi(0xFF81_1060);
        }
        c.a[0] = c.add(c.a[0], c.a[1]);
        c.cmp(c.a[0], 0xFF81_11A0);
        if c.c() {
            break;
        }
        c.a[0] = c.clr();
    }
    c.a[0] = c.ld(c.a[0], 0);
    c.st_(0x0106_2260, 0, c.a[0]);
}

/// Halve A8's x velocity, or its player's wanted x velocity if A8 is a
/// fighter.
pub fn fighters_both(c: &mut Ctx) {
    use super::sym::*;
    c.a[1] = c.movi(P1_XVEL_WANT);
    c.a[2] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[2]);
    let mut at = c.a[1];
    if !c.z() {
        c.a[1] = c.movi(P2_XVEL_WANT);
        c.a[2] = c.ld(P2_OBJ, 1);
        c.cmp(c.a[8], c.a[2]);
        at = if c.z() { c.a[1] } else { c.a[8] + 0x40 };
    }
    c.a[0] = c.ld(at, 1);
    c.a[0] = c.sra(c.a[0], 1);
    c.st_(at, 1, c.a[0]);
}

/// The FINISH banner kind for the loser: 12h, or 11h unless the winner
/// is character 1, 6, 0Bh, 0Fh, 10h or 11h.
pub fn finish_banner_pick(c: &mut Ctx) {
    c.a[0] = c.movk(0x12);
    c.a[3] = c.ld(0x0106_09D0, 1);
    c.a[4] = c.ld(0x0106_0A60, 0);
    if !c.z() {
        c.a[3] = c.ld(0x0106_1580, 1);
    }
    c.a[3] = c.ld(c.a[3] + 0x1F0, 0);
    let mut hit = false;
    for k in [1, 6, 0xB, 0xF, 0x10, 0x11] {
        c.cmp(c.a[3], k);
        if c.z() {
            hit = true;
            break;
        }
    }
    if !hit {
        c.a[0] = c.movk(0x11);
    }
    super::combo::spawn_misc_proc(c);
}

/// New game: the first stage, match 1, players and counters cleared,
/// then match_wins_clear.
pub fn game_vars_reset(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_FFFF);
    c.st_(0x0106_3170, 0, c.a[0]);
    c.call(stage_next, 0xFF81_4010);
    c.a[0] = c.movk(1);
    c.st_(0x0106_22E0, 0, c.a[0]);
    c.a[0] = c.clr();
    for (a, f) in [
        (0x0106_2740, 0),
        (0x0106_2440, 0),
        (0x0105_F350, 0),
        (0x0106_2100, 0),
        (0x0106_2290, 0),
        (0x0106_22A0, 0),
        (0x010B_A8D0, 0),
        (0x0106_0A40, 1),
        (0x0106_09D0, 1),
        (0x0106_0A10, 1),
        (0x0106_09A0, 0),
        (0x0106_0AA0, 1),
        (0x0106_22F0, 0),
        (0x0106_2310, 0),
        (0x0106_1580, 1),
        (0x0106_15C0, 1),
        (0x0106_15F0, 1),
        (0x0106_1550, 0),
        (0x0106_2300, 0),
        (0x0106_2320, 0),
    ] {
        c.st_(a, f, c.a[0]);
    }
    match_wins_clear(c);
}

/// Round wins cleared; both players' handlers FF823280.
pub fn match_wins_clear(c: &mut Ctx) {
    c.a[0] = c.clr();
    for a in [0x0106_0A90, 0x0106_1640, 0x0106_0A80, 0x0106_1630] {
        c.st_(a, 0, c.a[0]);
    }
    c.a[0] = c.movi(0xFF82_3280);
    c.st_(0x0106_09F0, 1, c.a[0]);
    c.st_(0x0106_15A0, 1, c.a[0]);
}

/// Jump on the round outcome A11 (table FF80F190).
pub fn round_outcome(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFF80_F190);
    c.a[0] = c.ld(c.a[0], 1);
    let to = c.a[0];
    super::jump_ptr(c, to);
}

/// Switch on play_mode (2 cases inline after the call).
pub fn round_winner_char_mode(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(2);
    c.push(0xFF99_DE20);
    super::misc::switch_inline(c);
}

pub fn both_chars(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.ld(0x0106_15E0, 0);
}

/// A8 = the "... WINS" text: by the winner's character, or in play
/// mode 1 one of two fixed texts by round_end.
pub fn winner_text(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_2FF0, 0);
    c.cmp(c.a[1], 1);
    if c.z() {
        c.a[8] = c.movi(0xFF99_E550);
        c.a[0] = c.ld(0x0106_22A0, 0);
        c.cmp(c.a[0], 1);
        if !c.z() {
            c.a[8] = c.movi(0xFF99_E5B0);
        }
        return;
    }
    if c.call(round_winner_char_mode, 0xFF99_E420) {
        return;
    }
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFF99_E610);
    c.a[8] = c.ld(c.a[0], 1);
}

/// Clear an input history at A0: its write pointer to the first entry,
/// 28h words zeroed.
pub fn hist_clear(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.add(c.a[1], 0x20);
    let a = c.a[0];
    c.st_(a, 1, c.a[1]);
    c.a[0] = a.wrapping_add(c.fsize(1));
    c.a[1] = c.movi(0x28);
    c.mmtm_sp(&[0, 1, 2]);
    c.a[2] = c.clr();
    loop {
        let a = c.a[0];
        c.st_(a, 0, c.a[2]);
        c.a[0] = a.wrapping_add(c.fsize(0));
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] == 0 {
            break;
        }
    }
    c.mmfm_sp(&[0, 1, 2]);
}

/// A0 = the human player's side (1 or 2: the one in state 1); both
/// humans lock up (fatal_mk_lock 1).
pub fn human_side(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_09A0, 0);
    c.a[2] = c.ld(0x0106_1550, 0);
    c.cmp(c.a[1], 1);
    let two = if c.z() {
        false
    } else {
        c.cmp(c.a[2], 1);
        c.z()
    };
    if two {
        c.cmp(c.a[1], 1);
        if !c.z() {
            c.a[0] = c.movk(2);
            return;
        }
    } else {
        c.cmp(c.a[2], 1);
        if !c.z() {
            c.a[0] = c.movk(1);
            return;
        }
    }
    c.b[0] = c.movi(1);
    super::call_ptr(c, 0xFFB6_12D0, 0xFF81_37E0);
}

/// A6 = the human player's character variable.
pub fn human_char_ptr(c: &mut Ctx) {
    c.pushf(1, c.a[0]);
    if c.call(human_side, 0xFF81_6830) {
        return;
    }
    c.a[6] = c.movi(0x0106_15E0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[6] = c.movi(0x0106_0A30);
    }
    c.mmfm_sp(&[0]);
}

/// The next endurance fighter for the human's side: C at the end of the
/// list (-1); stored in its character variable when a tower is set.
pub fn endurance_next(c: &mut Ctx) {
    if c.call(human_char_ptr, 0xFF81_6720) || c.call(game_vars_reset_quiet, 0xFF81_6740) {
        return;
    }
    c.cmp(c.a[0], 0xFFFF_FFFF);
    if c.z() {
        c.setc(true);
        return;
    }
    c.a[1] = c.ld(0x0106_22B0, 1);
    if !c.z() {
        c.st_(c.a[6], 0, c.a[0]);
    }
    c.setc(false);
}

/// "ROUND n" (its sound for rounds 1-4), 48 frames, removed.
pub fn round_announce(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2290, 0);
    c.cmp(c.a[0], 4);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[0] = c.add(c.a[0], 0x10);
        if c.call(super::sound::sound_call, 0xFF81_1CC0) {
            return;
        }
    }
    c.a[8] = c.movi(0xFF81_7240);
    c.a[9] = c.movi(0x0058_00C8);
    super::pstk_call(c, 0xFF81_1D20, 0xFFB6_2D70);
}

pub fn round_announce_shown(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    c.call(process_sleep, 0xFF81_1DE0);
}

pub fn round_announce_done(c: &mut Ctx) {
    c.a[0] = c.movi(0x801);
    if c.call(super::misc::obj_kill_id, 0xFF81_1E30) {
        return;
    }
    super::pstk_ret(c, 0xFF81_1E50);
}

/// The round intro: misc 13h, the announcement, misc 0Bh (FIGHT), its
/// sound after 16 frames, 32 more.
pub fn round_intro_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x13);
    if c.call(super::combo::spawn_misc_proc, 0xFF81_1A30) {
        return;
    }
    super::pstk_call(c, 0xFF81_1A30, 0xFF81_1C10);
}

pub fn round_intro_announced(c: &mut Ctx) {
    c.a[0] = c.movi(0xB);
    if c.call(super::combo::spawn_misc_proc, 0xFF81_1AF0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.call(process_sleep, 0xFF81_1B40);
}

pub fn round_intro_fight(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::sound::sound_call, 0xFF81_1B90) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.call(process_sleep, 0xFF81_1BE0);
}

pub fn round_intro_done(c: &mut Ctx) {
    super::process::process_die(c);
}

/// A new round: round number on, the 1-3 cycle (1062410), all input
/// histories cleared, bars full, timer 99, the round variables zeroed,
/// the bars' blink process.
pub fn round_start_reset(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2290, 0);
    c.a[0] = c.inc(c.a[0], 1);
    c.st_(0x0106_2290, 0, c.a[0]);
    c.a[0] = c.ld(0x0106_2410, 0);
    c.a[0] = c.inc(c.a[0], 1);
    c.cmp(c.a[0], 4);
    if !c.c() {
        c.a[0] = c.movk(1);
    }
    c.st_(0x0106_2410, 0, c.a[0]);
    c.call(both_chars, 0xFF81_4740);
    for (h, ret) in [
        (0x0106_0AD0, 0xFF81_4790),
        (0x0106_0D70, 0xFF81_47E0),
        (0x0106_1010, 0xFF81_4830),
        (0x0106_12B0, 0xFF81_4880),
        (0x0106_1680, 0xFF81_48D0),
        (0x0106_1920, 0xFF81_4920),
        (0x0106_1BC0, 0xFF81_4970),
        (0x0106_1E60, 0xFF81_49C0),
    ] {
        c.a[0] = c.movi(h);
        c.call(hist_clear, ret);
    }
    if c.call(super::hud::bars_reset, 0xFF81_49F0) {
        return;
    }
    c.a[0] = c.movk(9);
    c.st_(0x0105_F340, 0, c.a[0]);
    c.st_(0x0105_F330, 0, c.a[0]);
    c.a[1] = c.movi(0xFF81_4CD0);
    if c.call(super::misc::zero_words_list, 0xFF81_4AC0) {
        return;
    }
    c.a[1] = c.movi(0xFF81_4F10);
    if c.call(super::misc::zero_longs_list, 0xFF81_4B20) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x0106_2B20);
    loop {
        let a = c.a[1];
        c.st_(a, 0, c.a[0]);
        c.a[1] = a.wrapping_add(c.fsize(0));
        c.cmp(c.a[1], 0x0106_2E10);
        if c.z() {
            break;
        }
    }
    c.a[1] = c.movi(0xA);
    c.a[7] = c.movi(0xFF81_5150);
    c.call(super::process::process_create, 0xFF81_4C30);
}

/// CLRC; RETS.
pub fn clrc_ret(c: &mut Ctx) {
    c.setc(false);
}

/// C if the one human's side (A11: 0 player 1) is up against an
/// endurance pair (the tower entry's bit 7).
pub fn endurance_pair_next(c: &mut Ctx) {
    if c.call(humans_playing, 0xFF80_C9E0) {
        return;
    }
    c.cmp(c.a[0], 1);
    if !c.z() {
        return clrc_ret(c);
    }
    c.a[0] = c.ld(0x0106_22B0, 1);
    if c.z() {
        return clrc_ret(c);
    }
    c.a[1] = c.ld(0x0106_22D0, 0);
    c.a[2] = c.mov(c.a[1]);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 0);
    if !c.btst(c.a[0], 7) {
        return clrc_ret(c);
    }
    c.a[14] = c.clr();
    c.a[3] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[3], 1);
    if !c.z() {
        c.a[14] = c.movk(1);
    }
    c.cmp(c.a[14], c.a[11]);
    if !c.z() {
        return clrc_ret(c);
    }
    c.setc(true);
}

/// The losing side's player, if still playing (state 1), drops to 2.
pub fn loser_out(c: &mut Ctx) {
    c.a[11] = c.movi(0x0106_1550);
    c.a[2] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[2], 1);
    if !c.z() {
        c.a[11] = c.movi(0x0106_09A0);
    }
    c.a[0] = c.ld(c.a[11], 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        c.a[0] = c.movi(2);
        c.st_(c.a[11], 0, c.a[0]);
    }
}

/// round_end = 2 if player 1 is out of health, else 1.
pub fn round_end_by_health(c: &mut Ctx) {
    c.a[1] = c.movk(2);
    c.a[0] = c.ld(0x0106_0A60, 0);
    if !c.z() {
        c.a[1] = c.movk(1);
    }
    c.st_(0x0106_22A0, 0, c.a[1]);
}

pub fn kodes_clear(c: &mut Ctx) {
    if c.call(vs_kode_clear, 0xFF81_45B0) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2D10, 1, c.a[0]);
}

pub fn round_setup_nop(_c: &mut Ctx) {}

pub fn word_inc(c: &mut Ctx) {
    word_inc_at(c);
}

/// The word at A0 + 1.
pub fn word_inc_at(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[0], 0);
    c.a[1] = c.inc(c.a[1], 1);
    c.st_(c.a[0], 0, c.a[1]);
}

/// The round winner's match wins + 1 if still playing, else cleared.
pub fn match_win_count(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_22F0);
    c.a[1] = c.movi(0x0106_09A0);
    c.a[2] = c.ld(0x0106_22A0, 0);
    c.a[2] = c.dec(c.a[2], 1);
    if !c.z() {
        c.a[0] = c.movi(0x0106_2300);
        c.a[1] = c.movi(0x0106_1550);
    }
    c.a[1] = c.ld(c.a[1], 0);
    c.cmp(c.a[1], 1);
    if c.z() {
        return word_inc(c);
    }
    c.a[1] = c.clr();
    c.st_(c.a[0], 0, c.a[1]);
}

pub fn p1_start(c: &mut Ctx) {
    c.a[2] = c.movi(0x0106_09A0);
    c.a[4] = c.clr();
    start_press(c);
}

pub fn p2_start(c: &mut Ctx) {
    c.a[2] = c.movi(0x0106_1550);
    c.a[4] = c.movk(1);
    start_press(c);
}

/// A start button (player A4, state A2): switch on game_state.
pub fn start_press(c: &mut Ctx) {
    if super::mainmenu::start_leaves(c) {
        return;
    }
    c.a[0] = c.movk(1);
    c.st_(0x0106_21A0, 0, c.a[0]);
    c.a[0] = c.ld(0x0106_0960, 0);
    c.a[1] = c.movi(0x15);
    c.push(0xFF80_8570);
    super::misc::switch_inline(c);
}

/// Process-stack call before round 1: the six VS kode digits (1062E10-60)
/// packed into a 24-bit number, looked up in the kode list (FF8172C0,
/// 0-terminated) -> vs_kode_index (-1 none), digits cleared; then
/// vs_kode_dispatch. Not in game state 1.
pub fn vs_kode_check(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return super::jump_ptr(c, 0xFF80_DF00);
    }
    c.a[5] = c.ld(0x0106_2290, 0);
    c.cmp(c.a[5], 1);
    if !c.z() {
        return super::jump_ptr(c, 0xFF9A_3800);
    }
    c.a[5] = c.clr();
    for (a, sh) in [(0x0106_2E60, 0), (0x0106_2E50, 4), (0x0106_2E40, 8), (0x0106_2E30, 0xC), (0x0106_2E20, 0x10), (0x0106_2E10, 0x14)] {
        c.a[0] = c.ld(a, 0);
        if sh != 0 {
            c.a[0] = c.sll(c.a[0], sh);
        }
        c.a[5] = c.or(c.a[5], c.a[0]);
    }
    c.a[0] = c.clr();
    c.a[0] = c.not(c.a[0]);
    c.st_(0x0106_2AF0, 0, c.a[0]);
    c.a[7] = c.clr();
    c.a[0] = c.movi(0xFF81_72C0);
    let f1 = c.fsize(1);
    loop {
        c.a[1] = c.ld(c.a[0], 1);
        c.a[0] = c.a[0].wrapping_add(f1);
        if c.z() {
            break;
        }
        c.cmp(c.a[5], c.a[1]);
        if c.z() {
            c.st_(0x0106_2AF0, 0, c.a[7]);
            break;
        }
        c.a[7] = c.inc(c.a[7], 1);
    }
    c.a[0] = c.clr();
    for a in [0x0106_2E10, 0x0106_2E20, 0x0106_2E30, 0x0106_2E40, 0x0106_2E50, 0x0106_2E60] {
        c.st_(a, 0, c.a[0]);
    }
    super::jump_ptr(c, 0xFF9A_3800);
}

/// With one human: the stage from the pair of characters (list FF8107C0:
/// char word, stage word; hidden fighters only once unlocked), else the
/// stage stays.
pub fn stage_by_chars(c: &mut Ctx) {
    if c.call(humans_playing, 0xFF81_0490) {
        return;
    }
    c.cmp(c.a[0], 2);
    if c.z() {
        return;
    }
    c.a[11] = c.ld(0x0106_2260, 0);
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.ld(0x0106_15E0, 0);
    c.a[7] = c.movi(0xFF81_07C0);
    let f0 = c.fsize(0);
    'next: loop {
        c.a[2] = c.ld(c.a[7], 0);
        c.a[7] = c.a[7].wrapping_add(f0);
        if c.z() {
            break;
        }
        for (ch, flag) in [(0x14, 0x0106_21F0), (0x11, 0x0106_21E0), (0x15, 0x0106_2200)] {
            c.cmp(c.a[2], ch);
            if c.z() {
                c.a[14] = c.ld(flag, 0);
                if !c.z() {
                    c.a[7] = c.add(c.a[7], 0x10);
                    continue 'next;
                }
            }
        }
        c.a[3] = c.ld(c.a[7], 0);
        c.a[7] = c.a[7].wrapping_add(f0);
        if c.call(super::obj::eq_either, 0xFF81_0740) {
            return;
        }
        if !c.z() {
            continue;
        }
        c.a[11] = c.mov(c.a[3]);
        break;
    }
    c.st_(0x0106_2260, 0, c.a[11]);
}

/// The stage's music (round 1 table FF812F70, else FF813120), unless
/// kode flag 1.
pub fn stage_music(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    if c.call(super::throw::kode_flag_test, 0xFF81_2DF0) {
        return;
    }
    if !c.z() {
        return;
    }
    c.a[1] = c.movi(0xFF81_2F70);
    c.a[0] = c.ld(0x0106_2290, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[1] = c.movi(0xFF81_3120);
    }
    c.a[11] = c.ld(0x0106_2260, 0);
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[3] = c.ld(c.a[0], 0);
    super::jump_ptr(c, 0xFFB5_A110);
}

/// Process-stack call: the VS screen before round 0 only.
pub fn vs_screen_first(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2290, 0);
    if !c.z() {
        return round_pstk_ret(c);
    }
    super::jump_ptr(c, 0xFFA8_9470);
}

pub fn round_pstk_ret(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF80_DF20);
}

/// Process-stack call: with one human, the 100th match (round 0) goes to
/// the hidden realm first (player states kept).
pub fn match_100_check(c: &mut Ctx) {
    if c.call(humans_playing, 0xFF81_1E80) {
        return;
    }
    c.cmp(c.a[0], 2);
    if !c.z() {
        return match_100_ret(c);
    }
    c.a[0] = c.ld(0x0106_22E0, 0);
    c.cmp(c.a[0], 0x64);
    if !c.z() {
        return match_100_ret(c);
    }
    c.a[0] = c.ld(0x0106_2290, 0);
    if !c.z() {
        return match_100_ret(c);
    }
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[1] = c.ld(0x0106_1550, 0);
    // MMTM A12,A0,A1
    for r in [0usize, 1] {
        c.a[12] = c.a[12].wrapping_sub(0x20);
        let (a, v) = (c.a[12], c.a[r]);
        c.wl(a, v);
    }
    super::pstk_call(c, 0xFF81_1FD0, 0xFFAC_CDA0);
}

pub fn match_100_realm_done(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF81_2070) {
        return;
    }
    for r in [1usize, 0] {
        let a = c.a[12];
        c.a[r] = c.rl(a);
        c.a[12] = a.wrapping_add(0x20);
    }
    c.st_(0x0106_09A0, 0, c.a[0]);
    c.st_(0x0106_1550, 0, c.a[1]);
    match_100_ret(c);
}

pub fn match_100_ret(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF81_2110);
}

/// Process-stack call: a round's setup (game state 6, screen and HUD,
/// stage, VS kodes, background, push/camera processes, fighters, music,
/// round intro, fade in), then 40h frames to fight_start.
pub fn round_setup(c: &mut Ctx) {
    if c.call(round_setup_nop, 0xFF80_D0C0) {
        return;
    }
    c.a[0] = c.movi(6);
    if c.call(set_game_state, 0xFF80_D110) {
        return;
    }
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 1);
    if !c.z() && c.call(super::hud::screen_reset_hud, 0xFF80_D1A0) {
        return;
    }
    if super::call_ptr(c, 0xFF80_6050, 0xFF80_D1D0) {
        return;
    }
    round_setup_video(c);
}

pub fn round_setup_video(c: &mut Ctx) {
    if c.call(super::hud::hud_setup, 0xFF80_D200) {
        return;
    }
    c.a[0] = c.movi(0xFFDD_6F30);
    if c.call(super::palette::palette_get, 0xFF80_D260) {
        return;
    }
    c.a[0] = c.movi(0xFF9A_2E20);
    c.st_(0x0105_D850, 1, c.a[0]);
    if c.call(super::obj::frame_task_off, 0xFF80_D2F0)
        || c.call(stage_by_chars, 0xFF80_D310)
        || c.call(round_start_reset, 0xFF80_D330)
        || c.call(super::hud::wins_icons_show, 0xFF80_D360)
        || c.call(super::hud::hud_idle_side, 0xFF80_D390)
        || c.call(super::hud::match_wins_show, 0xFF80_D3C0)
        || c.call(super::hud::hud_show, 0xFF80_D3F0)
    {
        return;
    }
    super::pstk_call(c, 0xFF80_D3F0, 0xFF81_08B0);
}

pub fn round_setup_koded(c: &mut Ctx) {
    c.a[11] = c.ld(0x0106_2260, 0);
    if c.call(super::bg::stage_bg_load, 0xFF80_D4C0) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF80_D510);
}

pub fn round_setup_slept(c: &mut Ctx) {
    c.a[1] = c.movi(9);
    c.a[7] = c.movi(0xFF96_EBE0);
    if c.call(super::process::process_create, 0xFF80_D590) {
        return;
    }
    c.a[1] = c.movi(6);
    c.a[7] = c.movi(0xFF94_8800);
    if c.call(super::process::process_create, 0xFF80_D610)
        || c.call(super::fighter::fighters_create, 0xFF80_D640)
        || c.call(super::fighter::both_shadows_on, 0xFF80_D670)
    {
        return;
    }
    c.a[0] = c.movi(7);
    if c.call(set_game_state, 0xFF80_D6C0) || c.call(stage_music, 0xFF80_D6E0) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF81_19E0);
    if c.call(super::process::process_create, 0xFF80_D760) {
        return;
    }
    c.a[10] = c.movi(0x20);
    super::pstk_call(c, 0xFF80_D780, 0xFF96_BC90);
}

pub fn round_setup_faded(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    c.call(process_sleep, 0xFF80_D840);
}

/// The match loop: nobody playing -> game over; else by play mode
/// (inline switch: normal_match, ...).
pub fn match_loop(c: &mut Ctx) {
    if c.call(humans_playing, 0xFF80_9940) {
        return;
    }
    if c.z() {
        return super::jump_ptr(c, 0xFF81_37E0);
    }
    match_switch(c);
}

pub fn match_switch(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(2);
    c.push(0xFF80_99D0);
    super::misc::switch_inline(c);
}

/// A normal match: VS screen (round 0), the 100th-match check, then per
/// round: setup (two humans: no kodes, game state 7, endurance), the
/// endurance partners, the outcome, FINISH HIM when someone has two
/// wins and time is left, the result; then a match winner (2 wins)
/// goes back to the loop's switch, else on (ROM FF80A170).
pub fn normal_match(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_9A30, 0xFF80_C0B0);
}

pub fn normal_match_vs(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_9AA0, 0xFF81_1E60);
}

pub fn normal_match_checked(c: &mut Ctx) {
    if c.call(humans_playing, 0xFF80_9B30) {
        return;
    }
    if c.z() {
        return super::jump_ptr(c, 0xFF81_37E0);
    }
    c.cmp(c.a[0], 2);
    if !c.z() {
        if c.call(vs_kode_clear, 0xFF80_9BA0) {
            return;
        }
        c.a[0] = c.movi(7);
        c.st_(0x0106_0960, 0, c.a[0]);
        if c.call(endurance_next, 0xFF80_9C10) {
            return;
        }
        if c.c() {
            return super::jump_ptr(c, 0xFF81_37E0);
        }
    }
    super::pstk_call(c, 0xFF80_9C30, 0xFF80_D0A0);
}

pub fn normal_match_round(c: &mut Ctx) {
    if c.call(endurance_pair_next, 0xFF80_9CC0) {
        return;
    }
    if !c.c() {
        return normal_match_outcome(c);
    }
    if super::call_ptr(c, 0xFF80_CBE0, 0xFF80_9CF0) {
        return;
    }
    normal_match_char_next(c);
}

pub fn normal_match_char_next(c: &mut Ctx) {
    if c.cc(crate::ctx::Cc::Mi) {
        return normal_match_outcome(c);
    }
    super::pstk_call(c, 0xFF80_9D00, 0xFF80_C780);
}

pub fn normal_match_partner_in(c: &mut Ctx) {
    normal_match_round(c);
}

pub fn normal_match_outcome(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_9D80, 0xFF80_F120);
}

pub fn normal_match_outcome_done(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A90, 0);
    c.a[1] = c.ld(0x0106_1640, 0);
    c.a[2] = c.movk(2);
    if c.call(super::obj::eq_either, 0xFF80_9E90) {
        return;
    }
    if !c.z() {
        return normal_match_result(c);
    }
    if c.call(match_win_count, 0xFF80_9EC0) || c.call(super::hud::match_wins_show, 0xFF80_9EF0) {
        return;
    }
    c.a[0] = c.ld(0x0105_F340, 0);
    c.a[1] = c.ld(0x0105_F330, 0);
    c.a[1] = c.add(c.a[1], c.a[0]);
    if c.z() {
        return normal_match_result(c);
    }
    super::pstk_call(c, 0xFF80_9F70, 0xFF81_2810);
}

pub fn normal_match_finished(c: &mut Ctx) {
    if c.call(round_end_by_health, 0xFF80_A000) {
        return;
    }
    normal_match_result(c);
}

pub fn normal_match_result(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    c.st_(0x0106_2230, 0, c.a[0]);
    super::pstk_call(c, 0xFF80_A040, 0xFF99_CC00);
}

pub fn normal_match_result_done(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A90, 0);
    c.a[1] = c.ld(0x0106_1640, 0);
    c.a[2] = c.movk(2);
    if c.call(super::obj::eq_either, 0xFF80_A150) {
        return;
    }
    if !c.z() {
        return match_switch(c);
    }
    super::jump_ptr(c, 0xFF80_A170);
}

/// Process-stack call: a round's result (game state 5): "X WINS" (or the
/// draw text), the winner's name sound, FLAWLESS VICTORY (winner at full
/// health A6h), the finisher's banner; at a match win (2 wins) the
/// screen freezes, fades and clears.
pub fn round_result(c: &mut Ctx) {
    c.a[0] = c.movi(5);
    c.st_(0x0106_0960, 0, c.a[0]);
    if c.call(round_result_clear, 0xFF99_CC70) {
        return;
    }
    c.a[0] = c.ld(0x0106_0A60, 0);
    c.a[1] = c.ld(0x0106_1610, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.z() {
        return round_result_draw(c);
    }
    if c.call(winner_text, 0xFF99_CD20) {
        return;
    }
    c.a[9] = c.movi(0x38_00C8);
    super::pstk_call(c, 0xFF99_CD50, 0xFFB6_2D70);
}

pub fn round_result_texted(c: &mut Ctx) {
    c.a[0] = c.movi(0x0105_DC30);
    c.a[1] = c.movi(0x801);
    c.a[2] = c.movi(0x100);
    if c.call(super::objlist::obj_side_change, 0xFF99_CE60) || c.call(stage_sound_send, 0xFF99_CE80) {
        return;
    }
    c.a[0] = c.movi(0x28);
    c.call(process_sleep, 0xFF99_CED0);
}

pub fn round_result_slept(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFB5_7C30);
    if c.call(round_winner_char_mode, 0xFF99_CF20) {
        return;
    }
    c.cmp(c.a[0], 0x19);
    if !c.z() {
        c.a[5] = c.movi(0xFFB5_8650);
    }
    c.a[0] = c.add(c.a[0], 0x3F);
    if super::call_ptr(c, c.a[5], 0xFF99_CFB0) {
        return;
    }
    round_result_sounded(c);
}

pub fn round_result_sounded(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A60, 0);
    c.a[1] = c.ld(0x0106_1610, 0);
    c.a[2] = c.movi(0xA6);
    if c.call(super::obj::eq_either, 0xFF99_D060) {
        return;
    }
    if c.z() {
        c.a[0] = c.movi(0x72);
        if c.call(super::sound::sound_call, 0xFF99_D0C0) {
            return;
        }
    }
    c.call(super::hud::winner_hud_wait, 0xFF99_D0E0);
}

pub fn round_result_flawless(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[1] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[1], 1);
    if !c.z() {
        c.a[0] = c.ld(0x0106_1550, 0);
    }
    c.cmp(c.a[0], 1);
    if !c.z() {
        return round_result_finisher(c);
    }
    c.a[3] = c.ld(0x0106_0A60, 0);
    c.a[4] = c.movi(0x0106_0A80);
    c.a[5] = c.movi(0x0106_1630);
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[3] = c.ld(0x0106_1610, 0);
        c.a[4] = c.movi(0x0106_1630);
        c.a[5] = c.movi(0x0106_0A80);
    }
    c.a[0] = c.clr();
    c.a[0] = c.not(c.a[0]);
    let (a, v) = (c.a[5], c.a[0]);
    c.st_(a, 0, v);
    c.cmp(c.a[3], 0xA6);
    if !c.z() {
        return round_result_finisher(c);
    }
    c.a[0] = c.movk(1);
    let (a, v) = (c.a[4], c.a[0]);
    c.st_(a, 0, v);
    c.a[8] = c.movi(0xFF99_F680);
    c.a[9] = c.movi(0x60_00C8);
    super::pstk_call(c, 0xFF99_D4A0, 0xFFB6_2FE0);
}

pub fn round_result_flawless_shown(c: &mut Ctx) {
    c.a[0] = c.movi(0x61);
    if c.call(super::sound::sound_call, 0xFF99_D560) {
        return;
    }
    c.call(super::hud::winner_hud_wait, 0xFF99_D580);
}

pub fn round_result_finisher(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2130, 0);
    if c.z() {
        return round_result_match(c);
    }
    c.a[0] = c.movi(0x801);
    if c.call(super::misc::obj_kill_id, 0xFF99_D610) {
        return;
    }
    c.a[0] = c.ld(0x0106_2730, 0);
    if c.z() {
        c.a[0] = c.movk(1);
    }
    c.a[0] = c.dec(c.a[0], 1);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFF99_E330);
    c.a[0] = c.ld(c.a[0], 0);
    if c.call(super::combo::spawn_misc_proc, 0xFF99_D6F0) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFF99_D740);
}

pub fn round_result_finisher_slept(c: &mut Ctx) {
    c.call(super::hud::winner_hud_wait, 0xFF99_D760);
}

pub fn round_result_match(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A90, 0);
    c.a[1] = c.ld(0x0106_1640, 0);
    c.a[2] = c.movk(2);
    if c.call(super::obj::eq_either, 0xFF99_D800) {
        return;
    }
    if c.z() {
        return round_result_ret(c);
    }
    super::pstk_call(c, 0xFF99_D810, 0xFF9B_1D20);
}

pub fn round_result_frozen(c: &mut Ctx) {
    if c.call(super::misc::process_kill_transient, 0xFF99_D8B0) {
        return;
    }
    c.a[10] = c.movi(0x20);
    super::pstk_call(c, 0xFF99_D8D0, 0xFF96_BB30);
}

pub fn round_result_faded(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2120, 0, c.a[0]);
    if super::call_ptr(c, 0xFF96_AEB0, 0xFF99_D9B0) {
        return;
    }
    round_result_cleared(c);
}

pub fn round_result_cleared(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    c.st_(0x0106_2160, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_6510, 0xFF99_DA20) {
        return;
    }
    round_result_reset(c);
}

pub fn round_result_reset(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF96_AEB0, 0xFF99_DA50) {
        return;
    }
    round_result_ret(c);
}

pub fn round_result_ret(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF99_DA70);
}

pub fn round_result_draw(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF99_F650);
    c.a[9] = c.movi(0x58_00C8);
    super::pstk_call(c, 0xFF99_DAF0, 0xFFB6_2D70);
}

pub fn round_result_draw_shown(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    c.call(process_sleep, 0xFF99_DBB0);
}

pub fn round_result_draw_slept(c: &mut Ctx) {
    round_result_match(c);
}

/// The stage's sound (table FF813480), unless finisher kind FFFFh.
pub fn stage_sound_send(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2130, 0);
    c.cmp(c.a[0], 0xFFFF_FFFF);
    if c.z() {
        return;
    }
    c.a[3] = c.ld(0x0106_2260, 0);
    c.a[3] = c.sll(c.a[3], 4);
    c.a[3] = c.add(c.a[3], 0xFF81_3480);
    c.a[3] = c.ld(c.a[3], 0);
    super::call_ptr(c, 0xFFB5_A110, 0xFF99_E320);
}

/// Process-stack call: if a finisher is allowed, round_end 3, the FINISH
/// HIM banner, 28h frames, the stage's finish-him sound (none in a kode
/// battle), 80h frames, then up to 200h frames until a finisher starts.
pub fn finish_him_start(c: &mut Ctx) {
    if c.call(finish_him_allowed, 0xFF81_2830) {
        return;
    }
    if !c.c() {
        return super::pstk_ret(c, 0xFF81_2C70);
    }
    c.a[0] = c.movk(3);
    c.st_(0x0106_22A0, 0, c.a[0]);
    if c.call(finish_banner_pick, 0xFF81_28A0) {
        return;
    }
    c.a[11] = c.movi(0x28);
    super::pstk_call(c, 0xFF81_28C0, 0xFF81_2C80);
}

pub fn finish_him_start_waited(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2230, 0);
    if !c.z() {
        return super::pstk_ret(c, 0xFF81_2C70);
    }
    c.a[3] = c.ld(0x0106_2260, 0);
    c.a[3] = c.sll(c.a[3], 4);
    c.a[3] = c.add(c.a[3], 0xFF81_32D0);
    let a3 = c.a[3];
    c.a[3] = c.ld(a3, 0);
    if super::call_ptr(c, 0xFFB5_A110, 0xFF81_2A20) {
        return;
    }
    c.a[11] = c.movi(0x80);
    super::pstk_call(c, 0xFF81_2A40, 0xFF81_2C80);
}

pub fn finish_him_start_sounded(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A10, 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x1F0, 0);
    c.a[1] = c.ld(0x0106_15C0, 1);
    let a1 = c.a[1];
    c.a[1] = c.ld(a1 + 0x1F0, 0);
    c.a[11] = c.mov(c.a[11]);
    if c.z() {
        return super::pstk_ret(c, 0xFF81_2C70);
    }
    c.a[11] = c.movi(0x200);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF81_2BE0);
}

pub fn finish_him_start_slept(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2130, 0);
    c.cmp(c.a[0], 0xFFFF_FFFF);
    if !c.z() {
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            c.a[0] = c.movi(1);
            c.call(process_sleep, 0xFF81_2BE0);
            return;
        }
    }
    super::pstk_ret(c, 0xFF81_2C70);
}

/// Round outcome (process stack): p1 won (round_end 1, its wins and
/// rounds-won counters up).
pub fn round_won_p1(c: &mut Ctx) {
    round_won(c, 1, 0x0106_0A90, 0x0106_2310, 0xFF80_F2A0, 0xFF80_F2F0)
}

pub fn round_won_p2(c: &mut Ctx) {
    round_won(c, 2, 0x0106_1640, 0x0106_2320, 0xFF80_F390, 0xFF80_F3E0)
}

fn round_won(c: &mut Ctx, side: u32, wins: u32, rounds: u32, r1: u32, r2: u32) {
    c.a[1] = c.movk(side);
    c.st_(0x0106_22A0, 0, c.a[1]);
    c.a[0] = c.movi(wins);
    if c.call(word_inc, r1) {
        return;
    }
    c.a[0] = c.movi(rounds);
    if c.call(word_inc, r2) {
        return;
    }
    round_win_tail(c);
}

/// The win icons; if the winner has 2 wins as the only human against a
/// CPU (state 1) in a tower whose next fight is the end (FFFF), the
/// tower is beaten (FF80F960); else back to the caller.
pub fn round_win_tail(c: &mut Ctx) {
    if c.call(super::hud::wins_icons_show, 0xFF80_F610) {
        return;
    }
    c.a[1] = c.ld(0x0106_15E0, 0);
    c.a[2] = c.ld(0x0106_0A90, 0);
    c.a[3] = c.movi(0x0106_09A0);
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[1] = c.ld(0x0106_0A30, 0);
        c.a[2] = c.ld(0x0106_1640, 0);
        c.a[3] = c.movi(0x0106_1550);
    }
    'out: {
        c.cmp(c.a[2], 2);
        if !c.z() {
            break 'out;
        }
        let a3 = c.a[3];
        c.a[3] = c.ld(a3, 0);
        c.cmp(c.a[3], 1);
        if !c.z() {
            break 'out;
        }
        if c.call(humans_playing, 0xFF80_F820) {
            return;
        }
        c.cmp(c.a[0], 2);
        if c.z() {
            break 'out;
        }
        c.a[0] = c.ld(0x0106_22B0, 1);
        if c.z() {
            break 'out;
        }
        c.a[1] = c.ld(0x0106_22D0, 0);
        c.a[1] = c.inc(c.a[1], 1);
        c.a[1] = c.sll(c.a[1], 4);
        c.a[0] = c.add(c.a[0], c.a[1]);
        c.a[0] = c.ld(c.a[0], 0);
        c.cmp(c.a[0], 0xFFFF_FFFF);
        if c.z() {
            c.jump = Some(0xFF80_F960);
            return;
        }
    }
    super::pstk_ret(c, 0xFF80_F950);
}

/// Time ran out: the caller's return dropped, 1062230 set, TIME IS UP
/// (process stack), then round_decide.
pub fn round_timeout(c: &mut Ctx) {
    let a12 = c.a[12];
    c.a[0] = c.ld(a12, 1);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[0] = c.movk(1);
    c.st_(0x0106_2230, 0, c.a[0]);
    super::pstk_call(c, 0xFF80_F480, 0xFF81_24D0);
}

/// health_outcome returning to FF809D80 (FF80B6E0 in play mode 2).
pub fn round_decide(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF80_9D80);
    c.a[1] = c.ld(0x0106_2FF0, 0);
    c.cmp(c.a[1], 2);
    if c.z() {
        c.a[0] = c.movi(0xFF80_B6E0);
    }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a12, a0) = (c.a[12], c.a[0]);
    c.wl(a12, a0);
    super::jump_ptr(c, 0xFF80_DD20);
}

/// After a match against the CPU: a human (state 1) winner raises the
/// human streak and the CPU skill (by level, 9 after 3 wins); a loser
/// lowers them (skill 0 after 3 losses); then capped by the level's
/// maximum. Two humans: FF8171D0.
pub fn cpu_skill_update(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_09A0);
    c.a[5] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[5], 1);
    if !c.z() {
        c.a[0] = c.movi(0x0106_1550);
    }
    let a0 = c.a[0];
    c.a[0] = c.ld(a0, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[0] = c.ld(0x0106_2280, 0);
        c.a[0] = c.dec(c.a[0], 1);
        c.st_(0x0106_2280, 0, c.a[0]);
        c.cmp(c.a[0], 0xFFFF_FFFD);
        if c.cc(crate::ctx::Cc::Gt) {
            c.a[1] = c.movi(0xFFFF_FFFF);
            if super::call_ptr(c, 0xFF81_6330, 0xFF81_6220) {
                return;
            }
        } else {
            c.a[0] = c.clr();
            if super::call_ptr(c, 0xFF81_6370, 0xFF81_61D0) {
                return;
            }
        }
        return skill_cap(c);
    }
    if c.call(humans_playing, 0xFF81_5E70) {
        return;
    }
    c.cmp(c.a[0], 2);
    if c.z() {
        return super::jump_ptr(c, 0xFF81_71D0);
    }
    c.a[0] = c.ld(0x0106_2280, 0);
    c.a[0] = c.inc(c.a[0], 1);
    c.st_(0x0106_2280, 0, c.a[0]);
    c.cmp(c.a[0], 3);
    if !c.cc(crate::ctx::Cc::Lt) {
        c.a[0] = c.movk(9);
        super::call_ptr(c, 0xFF81_6370, 0xFF81_60F0);
        return;
    }
    if super::call_ptr(c, 0xFF81_6230, 0xFF81_5F90) {
        return;
    }
    c.a[1] = c.sll(c.a[1], 4);
    c.a[1] = c.add(c.a[1], 0xFF81_62F0);
    let a1 = c.a[1];
    c.a[1] = c.ld(a1, 0);
    if super::call_ptr(c, 0xFF81_6330, 0xFF81_6000) {
        return;
    }
    skill_cap(c);
}

fn skill_cap(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2270, 0);
    if super::call_ptr(c, 0xFF81_6230, 0xFF81_6050) {
        return;
    }
    c.a[1] = c.sll(c.a[1], 4);
    c.a[1] = c.add(c.a[1], 0xFF81_62B0);
    let a1 = c.a[1];
    c.a[1] = c.ld(a1, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.c() {
        c.a[0] = c.mov(c.a[1]);
    }
    super::call_ptr(c, 0xFF81_6370, 0xFF81_60F0);
}

/// The next match: next stage, match count up, round/mercy state and
/// wins cleared, objects 801h killed, CPU skill moved on; the match
/// counter stat (2Ch) past the adjustment's limit resets the streak
/// table and the stats.
pub fn match_next(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF81_0E00, 0xFF81_56E0) {
        return;
    }
    c.a[2] = c.ld(0x0106_22E0, 0);
    c.a[2] = c.inc(c.a[2], 1);
    c.st_(0x0106_22E0, 0, c.a[2]);
    c.a[0] = c.clr();
    for a in [0x0106_2290, 0x0106_2410, 0x0106_2B10] {
        c.st_(a, 0, c.a[0]);
    }
    c.a[0] = c.movi(0x801);
    if super::call_ptr(c, 0xFF9B_6B70, 0xFF81_5840) {
        return;
    }
    c.a[0] = c.clr();
    for a in [0x0106_0A90, 0x0106_1640, 0x0106_0A80, 0x0106_1630] {
        c.st_(a, 0, c.a[0]);
    }
    if super::call_ptr(c, 0xFF81_6420, 0xFF81_5930) || c.call(cpu_skill_update, 0xFF81_5950) {
        return;
    }
    c.a[0] = c.movi(0xD);
    if c.call(super::cmos::adj_get, 0xFF81_59A0) {
        return;
    }
    c.a[0] = c.dec(c.a[0], 1);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFF81_5B50);
    let a0 = c.a[0];
    c.a[3] = c.ld(a0, 0);
    c.a[0] = c.movi(0x2C);
    if super::call_ptr(c, 0xFFB9_0750, 0xFF81_5A50) {
        return;
    }
    c.a[0] = c.movi(0x2C);
    if super::call_ptr(c, 0xFFB9_0260, 0xFF81_5AA0) {
        return;
    }
    c.cmp(c.a[3], c.a[1]);
    if c.cc(crate::ctx::Cc::Hi) {
        return;
    }
    if super::call_ptr(c, 0xFFB6_B300, 0xFF81_5AF0) {
        return;
    }
    c.a[0] = c.movi(0x2C);
    super::call_ptr(c, 0xFFB9_07D0, 0xFF81_5B40);
}

/// Process-stack call: with both sides in the game, streak_initials_check.
pub fn both_playing_check(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_09A0, 0);
    if !c.z() {
        c.a[0] = c.ld(0x0106_1550, 0);
        if !c.z() {
            return streak_initials_check(c);
        }
    }
    super::pstk_ret(c, 0xFF81_0220);
}

/// Process-stack call: a winning human (state 1, not against another
/// human) whose match wins make the streak table enters initials (side
/// at 210h, wins at 1B0h).
pub fn streak_initials_check(c: &mut Ctx) {
    'end: {
        c.a[0] = c.ld(0x0106_09A0, 0);
        c.a[1] = c.ld(0x0106_1550, 0);
        c.a[5] = c.mov(c.a[1]);
        c.a[5] = c.add(c.a[5], c.a[0]);
        if c.z() {
            break 'end;
        }
        c.a[0] = c.ld(0x0106_09A0, 0);
        c.cmp(c.a[0], 1);
        let mut p1 = true;
        if c.z() {
            c.a[0] = c.ld(0x0106_1550, 0);
            c.cmp(c.a[0], 2);
            if c.z() {
                p1 = false;
            }
        }
        if p1 {
            c.a[0] = c.ld(0x0106_22F0, 0);
            if super::call_ptr(c, 0xFFB6_A7B0, 0xFF80_FFC0) {
                return;
            }
            if c.c() {
                c.a[7] = c.clr();
                c.a[6] = c.ld(0x0106_22F0, 0);
                return enter_initials(c);
            }
        }
        c.a[0] = c.ld(0x0106_1550, 0);
        c.cmp(c.a[0], 1);
        if c.z() {
            c.a[0] = c.ld(0x0106_09A0, 0);
            c.cmp(c.a[0], 2);
            if c.z() {
                break 'end;
            }
        }
        c.a[0] = c.ld(0x0106_2300, 0);
        if super::call_ptr(c, 0xFFB6_A7B0, 0xFF81_00F0) {
            return;
        }
        if !c.c() {
            break 'end;
        }
        c.a[7] = c.movk(1);
        c.a[6] = c.ld(0x0106_2300, 0);
        return enter_initials(c);
    }
    super::pstk_ret(c, 0xFF81_0220);
}

fn enter_initials(c: &mut Ctx) {
    let a13 = c.a[13];
    c.st_(a13 + 0x210, 0, c.a[7]);
    c.st_(a13 + 0x1B0, 1, c.a[6]);
    super::jump_ptr(c, 0xFFB6_5C30);
}

/// Shang Tsung's round start: flag 200h in his process (210h).
pub fn shang_round_start(c: &mut Ctx) {
    let a = c.a[13] + 0x210;
    c.a[4] = c.ld(a, 0);
    c.a[4] = c.or(c.a[4], 0x200);
    c.st_(a, 0, c.a[4]);
}

/// A new player joins (a short start, else nothing): in game state 4
/// FFA67A30, else FF809570.
pub fn start_side_new(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_86F0, 0xFF80_92A0) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFF96_9950);
    }
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 4);
    if c.z() {
        return super::jump_ptr(c, 0xFFA6_7A30);
    }
    super::jump_ptr(c, 0xFF80_9570)
}

/// Start pressed in attract: credits taken, the screen reset, the game
/// variables reset, then by the side's state.
pub fn start_press_attract(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_86F0, 0xFF80_8B10) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFF96_9950);
    }
    c.mmtm_sp(&[2, 4]);
    if super::call_ptr(c, 0xFF9B_6460, 0xFF80_8B90) || super::call_ptr(c, 0xFF9B_26A0, 0xFF80_8BC0) {
        return;
    }
    c.mmfm_sp(&[2, 4]);
    if super::call_ptr(c, 0xFF81_3FA0, 0xFF80_8C00) {
        return;
    }
    start_press_switch(c)
}

pub fn start_press_switch(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[2], 0);
    c.a[1] = c.movk(5);
    c.push(0xFF80_8C50);
    super::misc::switch_inline(c);
}

/// Start in a 2-on-2 continue: credits enough, else FF811BE0; the side
/// (A2) in state 2, then joins.
pub fn start_continue_2on2(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_89F0, 0xFF80_94E0) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFF81_1BE0);
    }
    c.mmtm_sp(&[2, 4]);
    start_continue_2on2_b(c)
}

pub fn start_continue_2on2_b(c: &mut Ctx) {
    c.mmfm_sp(&[2, 4]);
    c.a[0] = c.movk(2);
    let a2 = c.a[2];
    c.st_(a2, 0, c.a[0]);
    player_join(c)
}

/// A player joins (A4: 0 p1, else p2): match wins and rounds cleared,
/// the HUD side idle, the mode select (a process-stack call, A2/A4 kept
/// on the process stack), then the fighter select.
pub fn player_join(c: &mut Ctx) {
    c.a[0] = c.movi(5);
    let a = c.a[13] + 0x20;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x0106_22F0);
    c.a[1] = c.movi(0x0106_2310);
    c.a[2] = c.movi(0x0106_09A0);
    c.mov(c.a[4]);
    if !c.z() {
        c.a[0] = c.movi(0x0106_2300);
        c.a[1] = c.movi(0x0106_2320);
        c.a[2] = c.movi(0x0106_1550);
    }
    c.a[3] = c.clr();
    let (a0, a1) = (c.a[0], c.a[1]);
    c.st_(a0, 0, c.a[3]);
    c.st_(a1, 0, c.a[3]);
    if super::call_ptr(c, 0xFF9A_2560, 0xFF80_9750) {
        return;
    }
    for r in [2, 4] {
        c.a[12] = c.a[12].wrapping_sub(0x20);
        let (a, v) = (c.a[12], c.a[r]);
        c.wl(a, v);
    }
    super::pstk_call(c, 0xFF80_9770, 0xFFA6_14D0);
}

pub fn player_join_b(c: &mut Ctx) {
    for r in [4, 2] {
        let a12 = c.a[12];
        c.a[r] = c.rl(a12);
        c.a[12] = a12.wrapping_add(0x20);
    }
    player_join_c(c)
}

pub fn player_join_c(c: &mut Ctx) {
    c.a[0] = c.movi(5);
    let a = c.a[13] + 0x20;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(4);
    c.st_(0x0106_0960, 0, c.a[0]);
    if super::call_ptr(c, 0xFF81_4590, 0xFF80_98B0) {
        return;
    }
    super::pstk_call(c, 0xFF80_98B0, 0xFFA6_7C20);
}
