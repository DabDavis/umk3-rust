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
    f!(0xFFB3_A1B0, char_anim_stub),
    f!(0xFFB3_A060, fighter_stop_jmp2),
    f!(0xFFB2_8E60, cpu_walk_fwd_start),
    f!(0xFFB2_2890, cpu_walk_to),
    f!(0xFFB2_28E0, cpu_walk_loop),
    f!(0xFFB2_2980, cpu_walk_frame),
    f!(0xFFB2_29E0, cpu_walk_reacted),
    f!(0xFFB2_BBF0, cpu_react),
    f!(0xFFB2_2D80, cpu_walk_back_to),
    f!(0xFFB2_2DD0, cpu_walkb_loop),
    f!(0xFFB2_2E70, cpu_walkb_frame),
    f!(0xFFB2_2EB0, cpu_walkb_reacted),
    f!(0xFFB2_8E20, cpu_walk_back_start),
    f!(0xFFB2_8E90, cpu_walk_start_tail),
    f!(0xFF82_1CD0, run_begin),
    f!(0xFFB2_2A40, cpu_run_to),
    f!(0xFFB2_2B10, cpu_run_frame),
    f!(0xFFB2_2BA0, cpu_run_reacted),
    f!(0xFFB2_2F70, cpu_move_end),
    f!(0xFFB2_7B00, cpu_turn_around),
    f!(0xFFB2_7B90, cpu_turned),
    f!(0xFFB2_7BB0, cpu_turn),
    f!(0xFFB2_7D30, cpu_turn_frame),
    f!(0xFFB2_7D50, cpu_turn_reacted),
    f!(0xFFB3_A210, cpu_return),
    f!(0xFFB2_8C30, cpu_stance),
    f!(0xFFB2_4DA0, cpu_stance_wait),
    f!(0xFFB2_4DC0, cpu_stance_loop),
    f!(0xFFB2_4E00, cpu_stance_reacted),
    f!(0xFFB2_4EC0, cpu_stance_slept),
    f!(0xFFB2_4FE0, cpu_wait_until),
    f!(0xFFB2_5000, cpu_wait_loop),
    f!(0xFFB2_5050, cpu_wait_reacted),
    f!(0xFFB2_5070, cpu_wait_tested),
    f!(0xFFB2_5100, cpu_wait_slept),
    f!(0xFFB2_5120, cpu_wait_until_2),
    f!(0xFFB2_5140, cpu_wait2_loop),
    f!(0xFFB2_5190, cpu_wait2_reacted),
    f!(0xFFB2_51B0, cpu_wait2_tested),
    f!(0xFFB2_5240, cpu_wait2_slept),
    f!(0xFFB2_0CB0, cpu_fighter_proc),
    f!(0xFF82_6ED0, char_round_hook),
    f!(0xFFB2_BB30, cpu_proc_init),
    f!(0xFF9B_09B0, wait_fight_start),
    f!(0xFF9B_0A30, wait_fight_slept),
    f!(0xFFB2_0D80, cpu_round_open),
    f!(0xFFB2_6FD0, jump_inline_table),
    f!(0xFFB2_7050, jump_random_inline),
    f!(0xFFB2_10E0, cpu_think),
    f!(0xFFB2_1180, cpu_think_reacted),
    f!(0xFFB2_1230, cpu_think_case),
    f!(0xFFB2_12E0, cpu_think_upright),
    f!(0xFFB2_1300, cpu_think_paused),
    f!(0xFFB2_1340, cpu_think_range),
    f!(0xFFB2_16A0, cpu_mid),
    f!(0xFFB2_17E0, cpu_near),
    f!(0xFFB2_1B50, cpu_close),
    f!(0xFFB2_1C90, cpu_maybe_wait),
    f!(0xFFB2_9730, opp_approaching),
    f!(0xFF9B_1910, fighter_low),
    f!(0xFFB3_9350, cpu_vs_kano_charge),
    f!(0xFFB2_E320, cpu_opp_ninja_run),
    f!(0xFFB2_4270, cpu_jump_far),
    f!(0xFFB2_42E0, cpu_to_neutral_a),
    f!(0xFFB2_6050, cpu_air_crossup_kick),
    f!(0xFFB2_6230, cpu_to_neutral_b),
    f!(0xFFB2_6250, cpu_jump_kick_in_call),
    f!(0xFFB2_62C0, cpu_to_neutral_c),
    f!(0xFFB3_A090, cpu_to_neutral),
    f!(0xFF82_21F0, jump_angled_begin),
    f!(0xFF82_25E0, jump_angled_landed),
    f!(0xFFB2_4600, cpu_jump_params),
    f!(0xFFB2_41C0, cpu_jump_go_none),
    f!(0xFFB2_41D0, cpu_jump_go),
    f!(0xFFB2_4300, cpu_jump_at),
    f!(0xFFB2_43C0, cpu_jump_at_air),
    f!(0xFFB2_4550, cpu_to_neutral_d),
    f!(0xFFB2_6550, cpu_sweep),
    f!(0xFFB2_65C0, cpu_sweep_done),
    f!(0xFFB2_6670, cpu_uppercut),
    f!(0xFFB2_66E0, cpu_to_neutral_e),
    f!(0xFFB2_6700, cpu_hk),
    f!(0xFFB2_6770, cpu_to_neutral_f),
    f!(0xFFB2_6790, cpu_lp),
    f!(0xFFB2_67F0, cpu_hp),
    f!(0xFFB2_68B0, cpu_to_neutral_g),
    f!(0xFFB2_68D0, cpu_attack),
    f!(0xFFB2_6990, cpu_attack_play),
    f!(0xFFB2_6A10, cpu_attack_active),
    f!(0xFFB2_6B20, cpu_attack_slept),
    f!(0xFFB2_6BA0, cpu_attack_active2),
    f!(0xFFB2_6CB0, cpu_attack_slept2),
    f!(0xFFB2_6EC0, cpu_attack_done),
    f!(0xFFB2_2730, cpu_step_in),
    f!(0xFFB2_27E0, cpu_step_in_done),
    f!(0xFFB2_5F00, cpu_walk_in_40),
    f!(0xFFB2_5FB0, cpu_walk_in_40_done),
    f!(0xFFB2_5FE0, cpu_jump_in_crossup),
    f!(0xFFB2_40E0, cpu_jump_go_call),
    f!(0xFFB2_4150, cpu_to_neutral_h),
    f!(0xFFB2_55A0, cpu_air_kick_near80),
    f!(0xFFB2_5700, cpu_to_neutral_i),
    f!(0xFFB2_4710, cpu_jump_back_params),
    f!(0xFFB2_3F80, cpu_jump_back),
    f!(0xFFB2_4170, cpu_jump_back_go),
    f!(0xFFB2_3EF0, cpu_jump_back_do),
    f!(0xFFB2_3F60, cpu_to_neutral_j),
    f!(0xFFB2_5C90, cpu_close_punch),
    f!(0xFFB2_5D80, cpu_to_neutral_k),
    f!(0xFFB2_5DA0, cpu_close_kick),
    f!(0xFFB2_5E50, cpu_to_neutral_l),
    f!(0xFFB2_5E70, cpu_lk),
    f!(0xFFB2_5EE0, cpu_to_neutral_m),
    f!(0xFF9B_19B0, opp_low),
    f!(0xFFB2_95B0, opp_attacking),
    f!(0xFFB2_74D0, cpu_block_hold),
    f!(0xFFB2_7520, cpu_block_slept),
    f!(0xFFB2_4C20, cpu_pause),
    f!(0xFFB2_4D80, cpu_to_neutral_n),
    f!(0xFFB2_30D0, cpu_to_neutral_o),
    f!(0xFFB2_31A0, cpu_to_neutral_p),
    f!(0xFFB2_33D0, cpu_to_neutral_q),
    f!(0xFFB2_34B0, cpu_to_neutral_r),
    f!(0xFFB2_3CA0, cpu_to_neutral_s),
    f!(0xFFB2_5C70, cpu_to_neutral_t),
    f!(0xFFB2_87B0, cpu_to_neutral_u),
    f!(0xFFB2_24C0, cpu_cornered),
    f!(0xFFB2_2FC0, cpu_punish),
    f!(0xFFB2_30F0, cpu_back_off),
    f!(0xFFB2_31C0, cpu_walk_in),
    f!(0xFFB2_3270, cpu_walk_in_done),
    f!(0xFFB2_3290, cpu_jump_in),
    f!(0xFFB2_33F0, cpu_jump_punch_in),
    f!(0xFFB2_34D0, cpu_run_in),
    f!(0xFFB2_3530, cpu_run_in_40),
    f!(0xFFB2_35E0, cpu_run_in_done),
    f!(0xFFB2_3830, cpu_special_try),
    f!(0xFFB2_3890, cpu_special_2),
    f!(0xFFB2_3910, cpu_special_near),
    f!(0xFFB2_3B00, cpu_projectile),
    f!(0xFFB2_3B30, cpu_projectile_go),
    f!(0xFFB2_3C10, cpu_move_3_2b),
    f!(0xFFB2_3CC0, cpu_skill_2plus),
    f!(0xFFB3_9F60, cpu_move_2),
    f!(0xFFB2_5B80, cpu_close_throw),
    f!(0xFFB2_8680, cpu_block_now),
    f!(0xFFB2_8720, cpu_block_now_held),
    f!(0xFFB2_58F0, cpu_stand_up),
    f!(0xFFB2_5A00, cpu_stand_up_1),
    f!(0xFFB2_5A20, cpu_stand_up_1r),
    f!(0xFFB2_5AC0, cpu_stand_up_2),
    f!(0xFFB2_5AE0, cpu_stand_up_2r),
    f!(0xFFB2_5B60, cpu_stand_up_3),
    f!(0xFFB3_7F40, cpu_close_punish),
    f!(0xFFB2_7FB0, cpu_jump_away_or_at),
    f!(0xFFB2_4040, cpu_jump_up_wait),
    f!(0xFFB3_9E70, skill_word),
    f!(0xFF81_6370, cpu_skill_set),
    f!(0xFFB2_8130, cpu_jump_at_then_back),
    f!(0xFFB2_81A0, cpu_jump_at_back),
    f!(0xFF81_6420, cpu_skill_next),
    f!(0xFF81_6230, cpu_level_get),
    f!(0xFFB3_9A00, cpu_answer_chance),
    f!(0xFFB3_90F0, cpu_react_resume),
    f!(0xFFB3_41B0, cpu_vs_615_623),
    f!(0xFFB3_4260, cpu_vs_615_623_walked),
    f!(0xFFB3_4320, cpu_vs_615_623_waited),
    f!(0xFFB3_7DA0, cpu_ans_throw_or_block),
    f!(0xFF81_6330, cpu_skill_add),
    f!(0xFFB2_DAA0, cpu_vs_jump_kicked),
    f!(0xFFB2_5850, cpu_jump_a14),
    f!(0xFFB2_5860, cpu_stand_then_neutral),
    f!(0xFFB2_58D0, cpu_stood_neutral),
    f!(0xFFB3_A180, x_distance_stub),
    f!(0xFFB2_9B50, cpu_rets),
    f!(0xFFB3_97A0, cpu_answer_pick),
    f!(0xFFB3_97C0, cpu_answer_pick_a1),
    f!(0xFFB3_8620, cpu_vs_hp),
    f!(0xFFB3_8650, cpu_vs_lp),
    f!(0xFFB3_8670, cpu_vs_punch),
    f!(0xFFB3_90C0, cpu_react_clear),
    f!(0xFFB3_7D20, cpu_vs_close_attack),
    f!(0xFFB3_1140, cpu_vs_stryker_dbhp),
    f!(0xFFB2_2870, cpu_walk_in_long),
    f!(0xFFB3_9200, cpu_react_wait),
    f!(0xFFB3_9280, cpu_react_wait_loop),
    f!(0xFFB3_92D0, cpu_react_wait_frame),
    f!(0xFFB3_9320, cpu_react_wait_check),
    f!(0xFFB3_9060, cpu_block_if_hit),
    f!(0xFFB2_85D0, cpu_try_uppercut),
    f!(0xFFB2_8580, cpu_try_sweep),
    f!(0xFFB3_A000, attack_test_jmp),
    f!(0xFFB2_9850, opp_attack_test),
    f!(0xFFB2_9B60, cpu_entry_jump),
    f!(0xFFB2_AD00, cpu_finish_close_in),
    f!(0xFFB2_8530, cpu_try_hk),
];

pub fn cpu_to_neutral_o(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_p(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_q(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_r(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_s(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_t(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_u(c: &mut Ctx) {
    cpu_to_neutral(c);
}

/// Near an edge: run in (with the chance from FFB22550) or walk in.
pub fn cpu_cornered(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB2_2550);
    if c.call(super::misc::cpu_chance, 0xFFB2_2510) {
        return;
    }
    if c.c() {
        return cpu_run_in(c);
    }
    cpu_walk_in(c);
}

/// Just hit by the opponent: near (< 60h) back off; else wait (60h
/// frames) while it is in a hit reaction.
pub fn cpu_punish(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB2_2FE0) {
        return;
    }
    c.cmp(c.a[3], 0x60);
    if c.c() {
        return cpu_back_off(c);
    }
    c.a[11] = c.movi(0xFFB2_94C0);
    c.a[10] = c.movi(0x60);
    pcall(c, 0xFFB2_3060, 0xFFB2_5120);
}

/// Walk back 40h frames, to 80h away.
pub fn cpu_back_off(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0x80);
    pcall(c, 0xFFB2_3130, 0xFFB2_2D80);
}

/// Walk in (up to 1900h frames, to 40h), then cpu_near.
pub fn cpu_walk_in(c: &mut Ctx) {
    c.a[10] = c.movi(0x1900);
    c.a[11] = c.movi(0x40);
    pcall(c, 0xFFB2_3200, 0xFFB2_2890);
}

pub fn cpu_walk_in_done(c: &mut Ctx) {
    cpu_near(c);
}

/// Between B5h and F0h away: jump in (air kick within 80h); else walk in.
pub fn cpu_jump_in(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB2_32B0) {
        return;
    }
    c.cmp(c.a[3], 0xB5);
    if c.c() {
        return cpu_walk_in(c);
    }
    c.cmp(c.a[3], 0xF0);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_walk_in(c);
    }
    if c.call(cpu_jump_params, 0xFFB2_3330) {
        return;
    }
    c.a[6] = c.movi(0xFFB2_55A0);
    pcall(c, 0xFFB2_3360, 0xFFB2_41D0);
}

/// Jump in with cpu_air_punch_near.
pub fn cpu_jump_punch_in(c: &mut Ctx) {
    if c.call(cpu_jump_params, 0xFFB2_3410) {
        return;
    }
    c.a[6] = c.movi(0xFFB2_5420);
    pcall(c, 0xFFB2_3440, 0xFFB2_41D0);
}

/// cpu_skill below 2: jump in; else run in.
pub fn cpu_run_in(c: &mut Ctx) {
    c.a[0] = c.ld(CPU_SKILL, 0);
    c.cmp(c.a[0], 2);
    if c.c() {
        return cpu_jump_in(c);
    }
    cpu_run_in_40(c);
}

pub fn cpu_run_in_40(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0x40);
    pcall(c, 0xFFB2_3570, 0xFFB2_2A40);
}

/// After the run: Kano's charge, opponent down: jump; else a close
/// attack at random (low opponent: close kick).
pub fn cpu_run_in_done(c: &mut Ctx) {
    if c.call(cpu_vs_kano_charge, 0xFFB2_3600) {
        return;
    }
    if c.call(super::obj::opp_grounded, 0xFFB2_3620) {
        return;
    }
    if c.c() {
        return cpu_jump_far(c);
    }
    c.a[0] = c.ld(CPU_SKILL, 0);
    c.cmp(c.a[0], 5);
    if !c.c() {
        c.push(0xFFB2_37C0);
        return jump_random_inline(c);
    }
    if c.call(opp_low, 0xFFB2_36D0) {
        return;
    }
    if c.c() {
        return cpu_close_kick(c);
    }
    c.push(0xFFB2_3710);
    jump_random_inline(c);
}

/// cpu_skill below 3: as cpu_special_near; else cpu_special_2.
pub fn cpu_special_try(c: &mut Ctx) {
    c.a[0] = c.ld(CPU_SKILL, 0);
    c.cmp(c.a[0], 3);
    if c.c() {
        return cpu_special_near(c);
    }
    cpu_special_2(c);
}

/// The char's special (FFB23980 word; negative: none, walk in).
pub fn cpu_special_2(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB2_3980);
    if c.call(super::input::char_word, 0xFFB2_38E0) {
        return;
    }
    if c.cc(crate::ctx::Cc::Mi) {
        return cpu_walk_in(c);
    }
    cpu_move_2(c);
}

/// Within 48h a low kick, else walk in.
pub fn cpu_special_near(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB2_3930) {
        return;
    }
    c.cmp(c.a[3], 0x48);
    if c.c() {
        return cpu_lk(c);
    }
    cpu_walk_in(c);
}

/// cpu_skill 2 up: the char's projectile; else as cpu_special_near.
pub fn cpu_projectile(c: &mut Ctx) {
    if c.call(cpu_skill_2plus, 0xFFB2_3B20) {
        return;
    }
    if !c.c() {
        return cpu_special_near(c);
    }
    cpu_projectile_go(c);
}

const CPU_PROJECTILE_IDS: u32 = 0xFFB2_3D50;
const MOVE_DISPATCH_2: u32 = 0xFFA4_E4D0;
const MOVE_DISPATCH_3: u32 = 0xFFA9_C540;

/// The char's projectile move (cpu_projectile_ids; negative: walk in)
/// through move_dispatch_3, then fighter_neutral.
pub fn cpu_projectile_go(c: &mut Ctx) {
    c.a[0] = c.movi(CPU_PROJECTILE_IDS);
    if c.call(super::input::char_word, 0xFFB2_3B80) {
        return;
    }
    if c.cc(crate::ctx::Cc::Mi) {
        return cpu_walk_in(c);
    }
    c.a[1] = c.movi(0xFF9C_D3D0);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[1]);
    c.wl(a, v);
    super::jump_ptr(c, MOVE_DISPATCH_3);
}

/// move_dispatch_3 move 2Bh.
pub fn cpu_move_3_2b(c: &mut Ctx) {
    c.a[0] = c.movi(0x2B);
    pcall(c, 0xFFB2_3C30, MOVE_DISPATCH_3);
}

/// C: cpu_skill 2 or more.
pub fn cpu_skill_2plus(c: &mut Ctx) {
    c.a[0] = c.ld(CPU_SKILL, 0);
    c.cmp(c.a[0], 2);
    let lo = c.c();
    c.setc(!lo);
}

/// move_dispatch_2 move A0, then fighter_neutral.
pub fn cpu_move_2(c: &mut Ctx) {
    c.a[7] = c.movi(0xFF9C_D3D0);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    super::jump_ptr(c, MOVE_DISPATCH_2);
}

/// Throw, unless the opponent is a boss or down (then a high punch).
pub fn cpu_close_throw(c: &mut Ctx) {
    if c.call(super::obj::opp_is_boss, 0xFFB2_5BA0) {
        return;
    }
    if c.c() {
        return cpu_hp(c);
    }
    if c.call(super::obj::opp_grounded, 0xFFB2_5BE0) {
        return;
    }
    if c.c() {
        return cpu_hp(c);
    }
    pcall(c, 0xFFB2_5C00, 0xFFAB_6160);
}

/// Face and block, holding it while the opponent attacks (80h frames).
pub fn cpu_block_now(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_86B0) {
        return;
    }
    pcall(c, 0xFFB2_86B0, 0xFFAC_A170);
}

pub fn cpu_block_now_held(c: &mut Ctx) {
    c.a[10] = c.movi(0x80);
    pcall(c, 0xFFB2_8740, 0xFFB2_74D0);
}

/// Get up: action 301h, animation 4: three frames 2 ticks each (cpu_react
/// between).
pub fn cpu_stand_up(c: &mut Ctx) {
    c.a[1] = c.movi(0x301);
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[1]);
    c.a[9] = c.movk(4);
    if c.call(char_anim_stub, 0xFFB2_5960) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x40);
    if c.call(super::anim::anim_step, 0xFFB2_59B0) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFB2_5A00);
}

pub fn cpu_stand_up_1(c: &mut Ctx) {
    react(c, 0xFFB2_5A20, cpu_stand_up_1r);
}

pub fn cpu_stand_up_1r(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    c.a[9] = c.add(c.a[9], 0x20);
    if c.call(super::anim::anim_step, 0xFFB2_5A70) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFB2_5AC0);
}

pub fn cpu_stand_up_2(c: &mut Ctx) {
    react(c, 0xFFB2_5AE0, cpu_stand_up_2r);
}

pub fn cpu_stand_up_2r(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    if c.call(super::anim::anim_step, 0xFFB2_5B10) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFB2_5B60);
}

pub fn cpu_stand_up_3(c: &mut Ctx) {
    cpu_return(c);
}

/// cpu_skill 2 up, A13 turning (action 309h): drop the caller; within
/// 48h throw, else sweep.
pub fn cpu_close_punish(c: &mut Ctx) {
    c.a[0] = c.ld(CPU_SKILL, 0);
    c.cmp(c.a[0], 2);
    if c.c() {
        return;
    }
    c.a[0] = c.ld(c.a[13].wrapping_add(0x1F0), 0);
    c.cmp(c.a[0], 0x309);
    if !c.z() {
        return;
    }
    c.a[0] = c.pop();
    if c.call(super::obj::x_distance, 0xFFB3_8060) {
        return;
    }
    c.cmp(c.a[3], 0x48);
    if c.c() {
        return cpu_close_throw(c);
    }
    cpu_sweep(c);
}

/// Jump back or at-then-back, whichever has more room (by edge
/// distances and side).
pub fn cpu_jump_away_or_at(c: &mut Ctx) {
    if c.call(super::input::edge_distances, 0xFFB2_7FD0) {
        return;
    }
    c.a[2] = c.movi(0xFFB2_3EF0);
    c.a[7] = c.movi(0xFFB2_8130);
    c.cmp(c.a[6], c.a[5]);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[7] = c.movi(0xFFB2_3EF0);
        c.a[2] = c.movi(0xFFB2_8130);
    }
    if c.call(super::obj::opp_is_right, 0xFFB2_80E0) {
        return;
    }
    if !c.c() {
        c.a[7] = c.xor(c.a[7], c.a[2]);
        c.a[2] = c.xor(c.a[2], c.a[7]);
        c.a[7] = c.xor(c.a[7], c.a[2]);
    }
    super::jump_ptr(c, c.a[7]);
}

/// Jump straight up (jump_up_begin, a process-stack call), then FFB39160.
pub fn cpu_jump_up_wait(c: &mut Ctx) {
    c.a[11] = c.clr();
    pcall(c, 0xFFB2_4050, 0xFFAC_C540);
}

pub fn cpu_to_neutral_k(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_l(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_m(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_n(c: &mut Ctx) {
    cpu_to_neutral(c);
}

/// Close: opponent down: low punch; low: close_kick path; else close_hp.
pub fn cpu_close_punch(c: &mut Ctx) {
    if c.call(super::obj::opp_grounded, 0xFFB2_5CB0) {
        return;
    }
    if c.c() {
        return cpu_lp(c);
    }
    if c.call(opp_low, 0xFFB2_5D00) {
        return;
    }
    if c.c() {
        return cpu_close_kick(c);
    }
    pcall(c, 0xFFB2_5D10, 0xFF9F_2650);
}

/// Opponent down: low punch; else close_kick.
pub fn cpu_close_kick(c: &mut Ctx) {
    if c.call(super::obj::opp_grounded, 0xFFB2_5DC0) {
        return;
    }
    if c.c() {
        return cpu_lp(c);
    }
    pcall(c, 0xFFB2_5DE0, 0xFF9F_22F0);
}

pub fn cpu_lk(c: &mut Ctx) {
    pcall(c, 0xFFB2_5E70, 0xFF9D_72D0);
}

/// C: the opponent is low (fighter_low on it).
pub fn opp_low(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13.wrapping_add(0x140), 1);
    c.a[13] = c.ld(a13.wrapping_add(0x170), 1);
    if c.call(fighter_low, 0xFF9B_1A30) {
        return;
    }
    c.mmfm_sp(&[8, 13]);
}

/// C: the opponent's action is an attack (group 1 or 2).
pub fn opp_attacking(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFFB2_95D0) {
        return;
    }
    c.a[1] = c.srl(c.a[1], 8);
    c.a[1] = c.sll(c.a[1], 8);
    c.cmp(c.a[1], 0x100);
    if !c.z() {
        c.cmp(c.a[1], 0x200);
    }
    let z = c.z();
    c.setc(z);
}

/// A process-stack call: hold (block) while the opponent attacks, up to
/// A10 frames.
pub fn cpu_block_hold(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_7520);
}

pub fn cpu_block_slept(c: &mut Ctx) {
    c.a[10] = c.dec(c.a[10], 1);
    if !c.z() {
        if c.call(opp_attacking, 0xFFB2_7560) {
            return;
        }
        if c.c() {
            return cpu_block_hold(c);
        }
    }
    cpu_return(c);
}

/// One of the round's pauses: stance 30h-80h frames.
pub fn cpu_pause(c: &mut Ctx) {
    c.a[0] = c.ld(CPU_PAUSES_LEFT, 0);
    c.a[0] = c.dec(c.a[0], 1);
    c.st_(CPU_PAUSES_LEFT, 0, c.a[0]);
    c.a[0] = c.movi(0x80);
    c.a[1] = c.movi(0x30);
    if c.call(super::random::random_range, 0xFFB2_4D00) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    pcall(c, 0xFFB2_4D10, 0xFFB2_4DA0);
}

pub fn cpu_to_neutral_h(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_i(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_j(c: &mut Ctx) {
    cpu_to_neutral(c);
}

/// Walk in (30h frames, to 4Ah); got there: a close attack at random.
pub fn cpu_step_in(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0x4A);
    pcall(c, 0xFFB2_2770, 0xFFB2_2890);
}

pub fn cpu_step_in_done(c: &mut Ctx) {
    if c.z() {
        return cpu_to_neutral(c);
    }
    c.push(0xFFB2_2820);
    jump_random_inline(c);
}

/// Walk in (40h frames, to 40h); got there: jump in with
/// cpu_air_crossup_kick.
pub fn cpu_walk_in_40(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0x40);
    pcall(c, 0xFFB2_5F40, 0xFFB2_2890);
}

pub fn cpu_walk_in_40_done(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.z() {
        return cpu_to_neutral(c);
    }
    cpu_jump_in_crossup(c);
}

pub fn cpu_jump_in_crossup(c: &mut Ctx) {
    if c.call(cpu_vs_kano_charge, 0xFFB2_6000) {
        return;
    }
    c.a[6] = c.movi(0xFFB2_6050);
    cpu_jump_go_call(c);
}

/// cpu_jump_go as a process-stack call, then fighter_neutral.
pub fn cpu_jump_go_call(c: &mut Ctx) {
    pcall(c, 0xFFB2_40E0, 0xFFB2_41D0);
}

/// Air routine: within 80h, drop three callers and jump_kick.
pub fn cpu_air_kick_near80(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_55D0) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(crate::ctx::Cc::Hi) {
        return;
    }
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    if c.call(super::human::proc_stack_reset, 0xFFB2_5690) {
        return;
    }
    pcall(c, 0xFFB2_5690, 0xFFAC_ADB0);
}

/// cpu_jump_params away from the opponent.
pub fn cpu_jump_back_params(c: &mut Ctx) {
    c.a[11] = c.movi(0x40000);
    c.a[6] = c.movi(0x70000);
    c.a[0] = c.movk(0x1A);
    c.a[1] = c.movk(0x1B);
    if c.call(super::obj::opp_is_right, 0xFFB2_47C0) {
        return;
    }
    if c.c() {
        c.a[11] = c.neg(c.a[11]);
        c.a[6] = c.neg(c.a[6]);
        c.a[1] = c.movk(0x1A);
        c.a[0] = c.movk(0x1B);
    }
}

/// Jump back if there is room (70h), else think again.
pub fn cpu_jump_back(c: &mut Ctx) {
    if c.call(super::misc::room_behind, 0xFFB2_3FA0) {
        return;
    }
    c.cmp(c.a[5], 0x70);
    if c.c() {
        if c.call(super::human::proc_stack_reset, 0xFFB2_4020) {
            return;
        }
        return cpu_think_range(c);
    }
    if c.call(cpu_jump_back_params, 0xFFB2_3FF0) {
        return;
    }
    cpu_jump_back_go(c);
}

pub fn cpu_jump_back_go(c: &mut Ctx) {
    c.a[6] = c.clr();
    c.push(c.a[6]);
    if c.call(cpu_jump_back_params, 0xFFB2_41B0) {
        return;
    }
    jump_go_tail(c);
}

pub fn cpu_jump_back_do(c: &mut Ctx) {
    pcall(c, 0xFFB2_3EF0, 0xFFB2_3F80);
}

pub fn cpu_to_neutral_d(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_e(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_f(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_g(c: &mut Ctx) {
    cpu_to_neutral(c);
}

/// An angled jump (A11 x speed toward the opponent, A0 / A1 the air
/// animation by facing, A6 the air routine): animation 39h to its last
/// frame, a sound, action 308h, then fighter_jump (a process-stack
/// call) and the landing (FFACC9F0).
pub fn jump_angled_begin(c: &mut Ctx) {
    c.push(c.a[0]);
    c.a[5] = c.mov(c.a[9]);
    c.a[9] = c.movi(0x39);
    if c.call(super::obj::char_anim, 0xFF82_2260) {
        return;
    }
    c.a[7] = c.mov(c.a[9]);
    if c.call(super::misc::anim_last_frame, 0xFF82_22A0) {
        return;
    }
    c.a[0] = c.movk(1);
    if c.call(super::sound::sound_group_pick, 0xFF82_22E0) {
        return;
    }
    c.a[0] = c.pop();
    c.a[9] = c.mov(c.a[0]);
    c.a[4] = c.ld(c.a[8].wrapping_add(0xF0), 0);
    c.btst(c.a[4], 4);
    if !c.z() {
        c.a[9] = c.mov(c.a[1]);
    }
    if c.call(super::obj::fighter_stop, 0xFF82_2380) {
        return;
    }
    if c.call(super::obj::set_handler_p, 0xFF82_23A0) {
        return;
    }
    c.b[0] = c.movi(0xFF82_33C0);
    if c.call(super::obj::set_side_handler, 0xFF82_23F0) {
        return;
    }
    c.a[0] = c.movi(0x308);
    let a13 = c.a[13];
    c.st_(a13.wrapping_add(0x1F0), 0, c.a[0]);
    c.mvm(c.a[8].wrapping_add(0x90), a13.wrapping_add(0x310), 0);
    if c.call(super::obj::opp_is_right, 0xFF82_2490) {
        return;
    }
    if c.c() {
        c.a[11] = c.neg(c.a[11]);
    }
    c.a[0] = c.mov(c.a[11]);
    c.a[6] = c.movi(0xFF82_2610);
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(3);
    c.a[11] = c.movk(4);
    pcall(c, 0xFF82_2570, 0xFF9B_41F0);
}

pub fn jump_angled_landed(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C9F0);
}

/// A jump toward the opponent: A11 x speed 40000h, A6 70000h, A0 / A1
/// the air animations 1Ah / 1Bh (all mirrored when it is to the left).
pub fn cpu_jump_params(c: &mut Ctx) {
    c.a[11] = c.movi(0x40000);
    c.a[6] = c.movi(0x70000);
    c.a[0] = c.movk(0x1A);
    c.a[1] = c.movk(0x1B);
    if c.call(super::obj::opp_is_right, 0xFFB2_46B0) {
        return;
    }
    if !c.c() {
        c.a[11] = c.neg(c.a[11]);
        c.a[6] = c.neg(c.a[6]);
        c.a[1] = c.movk(0x1A);
        c.a[0] = c.movk(0x1B);
    }
}

pub fn cpu_jump_go_none(c: &mut Ctx) {
    c.a[6] = c.clr();
    cpu_jump_go(c);
}

/// An angled jump at the opponent with air routine A6 (+230h).
pub fn cpu_jump_go(c: &mut Ctx) {
    c.push(c.a[6]);
    if c.call(cpu_jump_params, 0xFFB2_4200) {
        return;
    }
    jump_go_tail(c);
}

fn jump_go_tail(c: &mut Ctx) {
    c.a[6] = c.pop();
    c.st_(c.a[13].wrapping_add(0x230), 1, c.a[6]);
    jump_angled_begin(c);
}

/// Jump at the opponent; from cpu_skill 4 with cpu_jump_at_air.
pub fn cpu_jump_at(c: &mut Ctx) {
    if c.call(cpu_jump_params, 0xFFB2_4320) {
        return;
    }
    c.a[0] = c.ld(CPU_SKILL, 0);
    c.cmp(c.a[0], 4);
    if c.c() {
        return cpu_jump_go_none(c);
    }
    c.a[6] = c.movi(0xFFB2_43C0);
    cpu_jump_go(c);
}

/// Air routine: within A0h of the opponent, drop three callers and
/// jump_punch (opponent grounded) or FFB24570.
pub fn cpu_jump_at_air(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB2_43E0) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if c.cc(crate::ctx::Cc::Hi) {
        return;
    }
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    if c.call(super::human::proc_stack_reset, 0xFFB2_4490) {
        return;
    }
    if c.call(super::obj::opp_grounded, 0xFFB2_44B0) {
        return;
    }
    if c.c() {
        return pcall(c, 0xFFB2_44E0, 0xFFAC_B230);
    }
    super::jump_ptr(c, 0xFFB2_4570);
}

/// do_move_sweep (a process-stack call); then if the opponent was hit,
/// a follow-up at random, else fighter_neutral.
pub fn cpu_sweep(c: &mut Ctx) {
    pcall(c, 0xFFB2_6550, 0xFF9D_72B0);
}

pub fn cpu_sweep_done(c: &mut Ctx) {
    if c.call(super::misc::opp_hit_react, 0xFFB2_65E0) {
        return;
    }
    if !c.c() {
        return cpu_to_neutral(c);
    }
    c.push(0xFFB2_6620);
    jump_random_inline(c);
}

pub fn cpu_uppercut(c: &mut Ctx) {
    pcall(c, 0xFFB2_6670, 0xFF9D_7230);
}

pub fn cpu_hk(c: &mut Ctx) {
    pcall(c, 0xFFB2_6700, 0xFF9D_7300);
}

/// Low punch: animation Fh, active 7 frames.
pub fn cpu_lp(c: &mut Ctx) {
    c.a[0] = c.movk(7);
    c.a[1] = c.movk(2);
    c.a[2] = c.movk(3);
    c.a[9] = c.movi(0xF);
    pcall(c, 0xFFB2_6840, 0xFFB2_68D0);
}

/// High punch: animation Eh.
pub fn cpu_hp(c: &mut Ctx) {
    c.a[0] = c.movk(7);
    c.a[1] = c.movk(2);
    c.a[2] = c.movk(2);
    c.a[9] = c.movi(0xE);
    pcall(c, 0xFFB2_6840, 0xFFB2_68D0);
}

pub fn mmtm12(c: &mut Ctx, regs: &[usize]) {
    for &r in regs {
        c.a[12] = c.a[12].wrapping_sub(0x20);
        let (a, v) = (c.a[12], c.a[r]);
        c.wl(a, v);
    }
}

pub fn mmfm12(c: &mut Ctx, regs: &[usize]) {
    for &r in regs.iter().rev() {
        let a = c.a[12];
        c.a[r] = c.rl(a);
        c.a[12] = a.wrapping_add(0x20);
    }
}

/// A process-stack call: a punch (A9 animation, A0 frames active at A1
/// rate, A2 the attack): play to the active part, check the hit each
/// frame (up to A0 frames), then skip to the recovery and play it.
pub fn cpu_attack(c: &mut Ctx) {
    mmtm12(c, &[2, 3, 4, 9]);
    let a13 = c.a[13];
    c.st_(a13.wrapping_add(0x2A0), 0, c.a[0]);
    c.st_(a13.wrapping_add(0x1D0), 0, c.a[1]);
    if c.call(super::misc::move_begin, 0xFFB2_6960) {
        return;
    }
    c.a[9] = c.ld(c.a[12], 1);
    if c.call(char_anim_stub, 0xFFB2_6990) {
        return;
    }
    cpu_attack_play(c);
}

pub fn cpu_attack_play(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    pcall(c, 0xFFB2_69A0, 0xFF9B_B540);
}

/// attack_check with the attack; no hit or out of frames: skip.
fn attack_frame(c: &mut Ctx, ret: u32, skip: fn(&mut Ctx), sleep_ret: u32) {
    c.a[0] = c.ld(c.a[12].wrapping_add(0x60), 1);
    if c.call(super::hit::attack_check, ret) {
        return;
    }
    if !c.c() {
        return skip(c);
    }
    let a = c.a[13].wrapping_add(0x2A0);
    c.a[0] = c.ld(a, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        return skip(c);
    }
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13].wrapping_add(0x1D0), 0);
    c.call(process_sleep, sleep_ret);
}

pub fn cpu_attack_active(c: &mut Ctx) {
    attack_frame(c, 0xFFB2_6A60, attack_skip2, 0xFFB2_6B20);
}

pub fn cpu_attack_slept(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    pcall(c, 0xFFB2_6B30, 0xFF9B_B540);
}

pub fn cpu_attack_active2(c: &mut Ctx) {
    attack_frame(c, 0xFFB2_6BF0, attack_skip3, 0xFFB2_6CB0);
}

pub fn cpu_attack_slept2(c: &mut Ctx) {
    cpu_attack_play(c);
}

fn attack_skip2(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[12], 1);
    if c.call(super::obj::char_anim_skip, 0xFFB2_6DE0) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFB2_6E10) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFB2_6E40) {
        return;
    }
    attack_recover(c);
}

fn attack_skip3(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[12], 1);
    if c.call(super::obj::char_anim_skip, 0xFFB2_6D00) {
        return;
    }
    for r in [0xFFB2_6D30, 0xFFB2_6D60, 0xFFB2_6D90] {
        if c.call(super::obj::anim_skip_segment, r) {
            return;
        }
    }
    attack_recover(c);
}

fn attack_recover(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    pcall(c, 0xFFB2_6E50, 0xFF9B_B540);
}

pub fn cpu_attack_done(c: &mut Ctx) {
    mmfm12(c, &[2, 3, 4, 9]);
    cpu_return(c);
}

/// GETPC A7 at `at`; ADDI 60h,A7; MOVE A7,-*A12; then JA `to`: a
/// process-stack call returning at `at` + 70h.
fn pcall(c: &mut Ctx, at: u32, to: u32) {
    c.a[7] = c.add(at + 0x10, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    super::jump_ptr(c, to);
}

const CPU_SKILL: u32 = 0x0106_2270;
const TIMER_TENS: u32 = 0x0105_F330;
const FIGHT_LIVE: u32 = 0x0106_2150;
const CPU_PAUSES_LEFT: u32 = 0x0106_2AD0;
const CPU_CORNERED: u32 = 0xFFB2_24C0;
const CPU_PUNISH: u32 = 0xFFB2_2FC0;
const CPU_PROJECTILE: u32 = 0xFFB2_3B00;
const CPU_RUN_IN: u32 = 0xFFB2_34D0;
const CPU_STAND_UP: u32 = 0xFFB2_58F0;
const CPU_CLOSE_THROW: u32 = 0xFFB2_5B80;
const CPU_NEAR_KANO: u32 = 0xFFB2_3530;
const CPU_AIR_APPROACH: u32 = 0xFFB2_6390;
/// cpu_chance table for answering Kano's charge.
const KANO_CHARGE_CHANCE: u32 = 0xFFB3_9700;

/// JA fighter_neutral (the end of many CPU process-stack calls).
pub fn cpu_to_neutral(c: &mut Ctx) {
    super::human::fighter_neutral(c);
}
pub fn cpu_to_neutral_a(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_b(c: &mut Ctx) {
    cpu_to_neutral(c);
}
pub fn cpu_to_neutral_c(c: &mut Ctx) {
    cpu_to_neutral(c);
}

/// The CPU fighter's process: the char's round hook, init, wait for the
/// fight, then the char's opening (inline table).
pub fn cpu_fighter_proc(c: &mut Ctx) {
    if c.call(char_round_hook, 0xFFB2_0CE0) {
        return;
    }
    if c.call(cpu_proc_init, 0xFFB2_0D10) {
        return;
    }
    pcall(c, 0xFFB2_0D10, 0xFF9B_09B0);
}

/// Jump to the char's round hook (FF826F30 table), if any.
pub fn char_round_hook(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF82_6F30);
    super::misc::char_jump_nz(c);
}

/// Clear bit 0 of +210h; 2 pauses left.
pub fn cpu_proc_init(c: &mut Ctx) {
    let a = c.a[13].wrapping_add(0x210);
    c.a[4] = c.ld(a, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFFE);
    c.st_(a, 0, c.a[4]);
    c.a[0] = c.movk(2);
    c.st_(CPU_PAUSES_LEFT, 0, c.a[0]);
}

/// A process-stack call: stance until fight_live.
pub fn wait_fight_start(c: &mut Ctx) {
    if c.call(super::input::fighter_stance, 0xFF9B_09E0) {
        return;
    }
    wait_fight_loop(c);
}

fn wait_fight_loop(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF9B_0A30);
}

pub fn wait_fight_slept(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFF9B_0A60) {
        return;
    }
    c.a[0] = c.ld(FIGHT_LIVE, 0);
    if c.z() {
        return wait_fight_loop(c);
    }
    pstk_return(c, 0xFF9B_0AC0);
}

pub fn cpu_round_open(c: &mut Ctx) {
    c.push(0xFFB2_0DA0);
    jump_inline_table(c);
}

/// CALLed with a table after the call: jump to its entry for A8's char.
pub fn jump_inline_table(c: &mut Ctx) {
    c.a[0] = c.pop();
    c.a[1] = c.ld(c.a[8].wrapping_add(0x1F0), 0);
    c.a[1] = c.sll(c.a[1], 5);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.a[1] = c.ld(c.a[1], 1);
    super::jump_ptr(c, c.a[1]);
}

/// CALLed with a count and that many code pointers after the call: one
/// at random, as a process-stack call returning to fighter_neutral.
pub fn jump_random_inline(c: &mut Ctx) {
    c.a[0] = c.pop();
    c.a[1] = c.mov(c.a[0]);
    let a1 = c.a[1];
    c.a[0] = c.ld(a1, 0);
    c.a[1] = a1.wrapping_add(c.fsize(0));
    if c.call(super::random::random, 0xFFB2_70C0) {
        return;
    }
    c.a[0] = c.dec(c.a[0], 1);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.a[0] = c.ld(c.a[1], 1);
    c.a[1] = c.movi(0xFF9C_D3D0);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[1]);
    c.wl(a, v);
    super::jump_ptr(c, c.a[0]);
}

/// The CPU's decision: stand up if low, maybe pause, punish a hit,
/// escape a corner, then by distance (close < 45h, near < 78h, mid
/// < F0h, far) a move picked at random.
pub fn cpu_think(c: &mut Ctx) {
    if c.call(super::human::proc_stack_reset, 0xFFB2_1110) {
        return;
    }
    if c.call(super::misc::cpu_reset, 0xFFB2_1130) {
        return;
    }
    if c.call(super::human::round_end_jump, 0xFFB2_1160) {
        return;
    }
    react(c, 0xFFB2_1180, cpu_think_reacted);
}

pub fn cpu_think_reacted(c: &mut Ctx) {
    if c.call(super::input::fighter_stance, 0xFFB2_11B0) {
        return;
    }
    if c.call(super::obj::facing_opponent, 0xFFB2_11E0) {
        return;
    }
    if !c.c() {
        return cpu_turn_around(c);
    }
    c.push(0xFFB2_1220);
    super::animcmd::char_case_inline(c);
}

pub fn cpu_think_case(c: &mut Ctx) {
    if c.call(fighter_low, 0xFFB2_1260) {
        return;
    }
    if c.c() {
        return pcall(c, 0xFFB2_1270, CPU_STAND_UP);
    }
    cpu_think_upright(c);
}

pub fn cpu_think_upright(c: &mut Ctx) {
    if c.call(super::misc::cpu_maybe_pause, 0xFFB2_1300) {
        return;
    }
    cpu_think_paused(c);
}

pub fn cpu_think_paused(c: &mut Ctx) {
    if c.call(super::misc::opp_hit_react, 0xFFB2_1320) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, CPU_PUNISH);
    }
    cpu_think_range(c);
}

pub fn cpu_think_range(c: &mut Ctx) {
    if c.call(super::misc::back_to_edge, 0xFFB2_1360) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, CPU_CORNERED);
    }
    if c.call(x_distance_stub, 0xFFB2_13A0) {
        return;
    }
    c.cmp(c.a[3], 0x45);
    if c.c() {
        return cpu_close(c);
    }
    c.cmp(c.a[3], 0x78);
    if c.c() {
        return cpu_near(c);
    }
    c.cmp(c.a[3], 0xF0);
    if c.c() {
        return cpu_mid(c);
    }
    if c.call(opp_approaching, 0xFFB2_1460) {
        return;
    }
    if c.c() {
        if c.call(super::misc::cpu_vs_air, 0xFFB2_1490) {
            return;
        }
        if c.c() {
            if c.call(cpu_opp_ninja_run, 0xFFB2_1680) {
                return;
            }
            return super::jump_ptr(c, CPU_PROJECTILE);
        }
    }
    if c.call(cpu_maybe_wait, 0xFFB2_14C0) {
        return;
    }
    c.a[0] = c.ld(CPU_SKILL, 0);
    c.cmp(c.a[0], 6);
    c.push(if c.c() { 0xFFB2_1540 } else { 0xFFB2_15F0 });
    jump_random_inline(c);
}

pub fn cpu_mid(c: &mut Ctx) {
    if c.call(super::misc::cpu_vs_air, 0xFFB2_16C0) {
        return;
    }
    if c.c() {
        return cpu_jump_far(c);
    }
    if c.call(cpu_maybe_wait, 0xFFB2_16F0) {
        return;
    }
    c.push(0xFFB2_1710);
    jump_random_inline(c);
}

pub fn cpu_near(c: &mut Ctx) {
    if c.call(super::misc::cpu_vs_air, 0xFFB2_1800) {
        return;
    }
    if c.c() {
        if c.call(opp_approaching, 0xFFB2_1B10) {
            return;
        }
        if c.c() {
            return super::jump_ptr(c, CPU_AIR_APPROACH);
        }
        return cpu_jump_kick_in_call(c);
    }
    if c.call(super::misc::cpu_opp_kano_charge, 0xFFB2_1830) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(KANO_CHARGE_CHANCE);
        if c.call(super::misc::cpu_chance, 0xFFB2_1890) {
            return;
        }
        if c.c() {
            return super::jump_ptr(c, CPU_NEAR_KANO);
        }
    }
    c.a[0] = c.ld(CPU_SKILL, 0);
    c.cmp(c.a[0], 4);
    c.push(if c.cc(crate::ctx::Cc::Hi) { 0xFFB2_1A10 } else { 0xFFB2_1920 });
    jump_random_inline(c);
}

pub fn cpu_close(c: &mut Ctx) {
    if c.call(super::misc::cpu_vs_air, 0xFFB2_1B70) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, CPU_AIR_APPROACH);
    }
    if c.call(cpu_vs_kano_charge, 0xFFB2_1BA0) {
        return;
    }
    if c.call(cpu_maybe_wait, 0xFFB2_1BC0) {
        return;
    }
    c.push(0xFFB2_1BE0);
    jump_random_inline(c);
}

/// Late in the round (timer tens above 3), with 30% chance: drop the
/// caller and walk back (C0h frames, to D0h away).
pub fn cpu_maybe_wait(c: &mut Ctx) {
    c.a[0] = c.ld(TIMER_TENS, 0);
    c.cmp(c.a[0], 3);
    if c.cc(crate::ctx::Cc::Ls) {
        return;
    }
    c.a[0] = c.movi(0x12C);
    if c.call(super::random::random_permille, 0xFFB2_1D50) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[0] = c.pop();
    c.a[10] = c.movi(0xC0);
    c.a[11] = c.movi(0xD0);
    pcall(c, 0xFFB2_1DD0, 0xFFB2_2D80);
}

/// C: the opponent moves toward A8 (x velocity toward it).
pub fn opp_approaching(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13].wrapping_add(0x140), 1);
    c.a[0] = c.ld(c.a[0].wrapping_add(0x40), 1);
    if c.z() {
        return c.setc(false);
    }
    let pos = c.cc(crate::ctx::Cc::P);
    if c.call(super::obj::opp_is_right, if pos { 0xFFB2_9820 } else { 0xFFB2_97C0 }) {
        return;
    }
    let right = c.c();
    c.setc(right != pos);
}

/// C: A8 is low (height above the floor up to 67h).
pub fn fighter_low(c: &mut Ctx) {
    if c.call(super::human::obj_height, 0xFF9B_1940) {
        return;
    }
    c.cmp(c.a[1], 0x67);
    let hi = c.cc(crate::ctx::Cc::Hi);
    c.setc(!hi);
}

/// Opponent Kano charging: with the chance, drop the caller and throw.
pub fn cpu_vs_kano_charge(c: &mut Ctx) {
    if c.call(super::misc::cpu_opp_kano_charge, 0xFFB3_9370) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[0] = c.movi(KANO_CHARGE_CHANCE);
    if c.call(super::misc::cpu_chance, 0xFFB3_93D0) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[0] = c.pop();
    super::jump_ptr(c, CPU_CLOSE_THROW);
}

/// Opponent a ninja (11h/12h/14h): drop the caller and run in.
pub fn cpu_opp_ninja_run(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13].wrapping_add(0x140), 1);
    c.a[0] = c.ld(c.a[0].wrapping_add(0x1F0), 0);
    for k in [0x12, 0x14, 0x11] {
        c.cmp(c.a[0], k);
        if c.z() {
            c.a[0] = c.pop();
            return super::jump_ptr(c, CPU_RUN_IN);
        }
    }
}

/// cpu_jump_at as a process-stack call, then fighter_neutral.
pub fn cpu_jump_far(c: &mut Ctx) {
    pcall(c, 0xFFB2_4270, 0xFFB2_4300);
}

/// In the air moving toward the opponent (or it is behind): drop three
/// callers, reset the process stack and jump_kick; else return.
pub fn cpu_air_crossup_kick(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[1] = c.ld(a8.wrapping_add(0x90), 0);
    c.a[2] = c.ld(c.a[13].wrapping_add(0x140), 1);
    c.a[2] = c.ld(c.a[2].wrapping_add(0x90), 0);
    c.a[3] = c.ld(a8.wrapping_add(0x40), 1);
    if !c.cc(crate::ctx::Cc::P) {
        c.a[2] = c.xor(c.a[2], c.a[1]);
        c.a[1] = c.xor(c.a[1], c.a[2]);
        c.a[2] = c.xor(c.a[2], c.a[1]);
    }
    c.cmp(c.a[1], c.a[2]);
    if c.cc(crate::ctx::Cc::Lt) {
        return;
    }
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    if c.call(super::human::proc_stack_reset, 0xFFB2_61C0) {
        return;
    }
    pcall(c, 0xFFB2_61C0, 0xFFAC_ADB0);
}

/// cpu_jump_kick_in as a process-stack call, then fighter_neutral.
pub fn cpu_jump_kick_in_call(c: &mut Ctx) {
    pcall(c, 0xFFB2_6250, 0xFFB2_62E0);
}

/// CALLR cpu_react coming back at `ret`, then `next` (the code there).
fn react(c: &mut Ctx, ret: u32, next: fn(&mut Ctx)) {
    if c.call(cpu_react, ret) {
        return;
    }
    next(c);
}

const ROUND_END: u32 = 0x0106_22A0;
/// Per char: a table by opponent action high byte of lists by low byte.
const CPU_REACT_TABLE: u32 = 0xFFB2_BF20;

/// The CPU's reaction to a new opponent action: when the opponent's
/// action changes (and the round is on), the handler for it (per char,
/// by action) if any. A handler takes over: the return address goes to
/// +100h, A10/A11 to +120h/+2D0h. Else returns.
pub fn cpu_react(c: &mut Ctx) {
    c.a[0] = c.ld(ROUND_END, 0);
    if !c.z() {
        return;
    }
    if c.call(super::obj::opp_action, 0xFFB2_BC50) {
        return;
    }
    if c.z() {
        return;
    }
    let a13 = c.a[13];
    c.a[0] = c.ld(a13.wrapping_add(0x160), 0);
    c.cmp(c.a[1], c.a[0]);
    if c.z() {
        return;
    }
    c.st_(a13.wrapping_add(0x160), 0, c.a[1]);
    c.a[2] = c.mov(c.a[1]);
    c.a[2] = c.srl(c.a[2], 8);
    c.a[2] = c.sll(c.a[2], 5);
    c.a[0] = c.ld(c.a[8].wrapping_add(0x1F0), 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], CPU_REACT_TABLE);
    c.a[3] = c.ld(c.a[0], 1);
    c.a[2] = c.add(c.a[2], c.a[3]);
    c.a[2] = c.ld(c.a[2], 1);
    if c.z() {
        return;
    }
    c.a[1] = c.and(c.a[1], 0xFF);
    c.a[1] = c.sll(c.a[1], 5);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.a[1] = c.ld(c.a[1], 1);
    if c.z() {
        return;
    }
    c.push(c.a[1]);
    if c.call(super::combo::fighter_palette, 0xFFB2_BE40) {
        return;
    }
    c.a[3] = c.ld(c.a[8].wrapping_add(0x1F0), 0);
    c.a[1] = c.pop();
    c.a[0] = c.pop();
    let a13 = c.a[13];
    c.st_(a13.wrapping_add(0x100), 1, c.a[0]);
    c.st_(a13.wrapping_add(0x120), 1, c.a[10]);
    c.st_(a13.wrapping_add(0x2D0), 1, c.a[11]);
    super::jump_ptr(c, c.a[1]);
}

/// MMFM A12,A7; EXGPC A7 at `at`: return to the process-stack caller.
fn pstk_return(c: &mut Ctx, at: u32) {
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = at + 0x10;
    c.jump = Some(r);
}

/// Process-stack return (MMFM A12,A7; EXGPC A7).
pub fn cpu_return(c: &mut Ctx) {
    pstk_return(c, 0xFFB3_A230);
}

/// Stop and return to the process-stack caller.
pub fn cpu_move_end(c: &mut Ctx) {
    if c.call(fighter_stop_jmp2, 0xFFB2_2F90) {
        return;
    }
    pstk_return(c, 0xFFB2_2FB0);
}

/// Walk back: walk_back_params, then as the forward walk.
pub fn cpu_walk_back_start(c: &mut Ctx) {
    if c.call(super::human::walk_back_params, 0xFFB2_8E50) {
        return;
    }
    cpu_walk_start_tail(c);
}

pub fn cpu_walk_start_tail(c: &mut Ctx) {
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

/// A process-stack call: walk away from the opponent for at most A10
/// frames or until farther than A11; turned away: turn; near an edge
/// (< 50h): cpu_cornered (ROM).
pub fn cpu_walk_back_to(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_2DB0) {
        return;
    }
    if c.call(cpu_walk_back_start, 0xFFB2_2DD0) {
        return;
    }
    cpu_walkb_loop(c);
}

pub fn cpu_walkb_loop(c: &mut Ctx) {
    super::obj::facing_opponent(c);
    if !c.c() {
        return cpu_turn_around(c);
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_2E70);
}

pub fn cpu_walkb_frame(c: &mut Ctx) {
    if c.call(anim_tick_stub, 0xFFB2_2E90) {
        return;
    }
    react(c, 0xFFB2_2EB0, cpu_walkb_reacted);
}

pub fn cpu_walkb_reacted(c: &mut Ctx) {
    if c.call(super::misc::nearest_edge, 0xFFB2_2ED0) {
        return;
    }
    c.cmp(c.a[5], 0x50);
    if c.c() {
        c.jump = Some(0xFFB2_24C0);
        return;
    }
    x_distance_stub(c);
    c.cmp(c.a[3], c.a[11]);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            return cpu_walkb_loop(c);
        }
    }
    cpu_move_end(c);
}

/// Start running: animation 46h, rate 3, speed 80000h, a sound (group 7).
pub fn run_begin(c: &mut Ctx) {
    c.a[9] = c.movi(0x46);
    if c.call(super::obj::char_anim, 0xFF82_1D20) {
        return;
    }
    c.a[0] = c.movk(3);
    if c.call(super::anim::anim_set_rate, 0xFF82_1D60) {
        return;
    }
    c.a[0] = c.movi(0x80000);
    if c.call(super::obj::set_xvel_toward, 0xFF82_1DC0) {
        return;
    }
    c.a[0] = c.movk(7);
    super::sound::sound_group_pick(c);
}

/// A process-stack call: run at the opponent for at most A10 frames or
/// until within A11, using the run meter.
pub fn cpu_run_to(c: &mut Ctx) {
    if c.call(run_begin, 0xFFB2_2A70) {
        return;
    }
    cpu_run_loop(c);
}

fn cpu_run_loop(c: &mut Ctx) {
    super::obj::facing_opponent(c);
    if !c.c() {
        return cpu_turn_around(c);
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_2B10);
}

pub fn cpu_run_frame(c: &mut Ctx) {
    if c.call(super::input::run_meter_use, 0xFFB2_2B40) {
        return;
    }
    if c.call(round_end_jump_jmp, 0xFFB2_2B60) {
        return;
    }
    if c.call(anim_tick_stub, 0xFFB2_2B80) {
        return;
    }
    react(c, 0xFFB2_2BA0, cpu_run_reacted);
}

pub fn cpu_run_reacted(c: &mut Ctx) {
    x_distance_stub(c);
    c.cmp(c.a[3], c.a[11]);
    if !c.c() {
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            return cpu_run_loop(c);
        }
    }
    cpu_move_end(c);
}

/// Facing away: reset the process stack, turn (a process-stack call),
/// then fighter_neutral.
pub fn cpu_turn_around(c: &mut Ctx) {
    if c.call(super::human::proc_stack_reset, 0xFFB2_7B20) {
        return;
    }
    pcall(c, 0xFFB2_7B20, 0xFFB2_7BB0);
}

pub fn cpu_turned(c: &mut Ctx) {
    super::human::fighter_neutral(c);
}

/// A process-stack call: if facing away, stop and play the turn
/// (animation 3) to its end, with cpu_react each frame.
pub fn cpu_turn(c: &mut Ctx) {
    super::obj::facing_opponent(c);
    if c.c() {
        return cpu_return(c);
    }
    if c.call(fighter_stop_jmp2, 0xFFB2_7C20) {
        return;
    }
    c.a[9] = c.movk(3);
    if c.call(char_anim_stub, 0xFFB2_7C50) {
        return;
    }
    c.a[0] = c.movi(0xFFAC_A4D0);
    if c.call(super::obj::char_long, 0xFFB2_7CB0) {
        return;
    }
    if c.call(super::anim::anim_set_rate, 0xFFB2_7CE0) {
        return;
    }
    cpu_turn_loop(c);
}

fn cpu_turn_loop(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_7D30);
}

pub fn cpu_turn_frame(c: &mut Ctx) {
    react(c, 0xFFB2_7D50, cpu_turn_reacted);
}

pub fn cpu_turn_reacted(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB2_7D80) {
        return;
    }
    c.a[0] = c.ld(c.a[9], 1);
    if !c.z() {
        return cpu_turn_loop(c);
    }
    cpu_return(c);
}

/// Stop, stance (fighter_stance with A9 kept in A5), one anim_step; then
/// A9 = the stance frame A5 was at if it is within the stance script
/// (after its 8 markers, before its end 1).
pub fn cpu_stance(c: &mut Ctx) {
    if c.call(fighter_stop_jmp2, 0xFFB2_8C50) {
        return;
    }
    c.a[5] = c.mov(c.a[9]);
    if c.call(super::input::fighter_stance, 0xFFB2_8C90) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFB2_8CC0) {
        return;
    }
    c.a[9] = c.sub(c.a[9], 0x20);
    loop {
        c.a[4] = c.ld(c.a[9], 1);
        c.cmp(c.a[4], 8);
        if !c.z() {
            break;
        }
        c.a[9] = c.add(c.a[9], 0xA0);
    }
    c.a[4] = c.mov(c.a[9]);
    loop {
        let a4 = c.a[4];
        c.a[1] = c.ld(a4, 1);
        c.a[4] = a4.wrapping_add(c.field(1).0);
        c.cmp(c.a[1], 1);
        if c.z() {
            break;
        }
    }
    c.a[4] = c.sub(c.a[4], 0x40);
    c.cmp(c.a[5], c.a[9]);
    if c.c() {
        return;
    }
    c.cmp(c.a[5], c.a[4]);
    if c.cc(crate::ctx::Cc::Hi) {
        return;
    }
    c.a[9] = c.mov(c.a[5]);
}

/// A process-stack call: stance for A10 frames with cpu_react; turned
/// away: turn.
pub fn cpu_stance_wait(c: &mut Ctx) {
    if c.call(cpu_stance, 0xFFB2_4DC0) {
        return;
    }
    cpu_stance_loop(c);
}

pub fn cpu_stance_loop(c: &mut Ctx) {
    if c.call(anim_tick_stub, 0xFFB2_4DE0) {
        return;
    }
    react(c, 0xFFB2_4E00, cpu_stance_reacted);
}

pub fn cpu_stance_reacted(c: &mut Ctx) {
    if c.call(round_end_jump_jmp, 0xFFB2_4E20) {
        return;
    }
    super::obj::facing_opponent(c);
    if !c.c() {
        return cpu_turn_around(c);
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_4EC0);
}

pub fn cpu_stance_slept(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cpu_stance_loop(c);
    }
    cpu_return(c);
}

/// A process-stack call: stance up to A10 frames with cpu_react, until
/// the test at A11 sets C (returns C set; timed out: C clear).
pub fn cpu_wait_until(c: &mut Ctx) {
    if c.call(cpu_stance, 0xFFB2_5000) {
        return;
    }
    cpu_wait_loop(c);
}

pub fn cpu_wait_loop(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB2_5030) {
        return;
    }
    react(c, 0xFFB2_5050, cpu_wait_reacted);
}

pub fn cpu_wait_reacted(c: &mut Ctx) {
    c.push(c.a[10]);
    if super::call_ptr(c, c.a[11], 0xFFB2_5070) {
        return;
    }
    cpu_wait_tested(c);
}

pub fn cpu_wait_tested(c: &mut Ctx) {
    c.a[10] = c.pop();
    if c.c() {
        return cpu_return(c);
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_5100);
}

pub fn cpu_wait_slept(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cpu_wait_loop(c);
    }
    c.setc(false);
    cpu_return(c);
}

/// As cpu_wait_until, until the test at A11 clears C (returns C clear).
pub fn cpu_wait_until_2(c: &mut Ctx) {
    if c.call(cpu_stance, 0xFFB2_5140) {
        return;
    }
    cpu_wait2_loop(c);
}

pub fn cpu_wait2_loop(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB2_5170) {
        return;
    }
    react(c, 0xFFB2_5190, cpu_wait2_reacted);
}

pub fn cpu_wait2_reacted(c: &mut Ctx) {
    c.push(c.a[10]);
    if super::call_ptr(c, c.a[11], 0xFFB2_51B0) {
        return;
    }
    cpu_wait2_tested(c);
}

pub fn cpu_wait2_tested(c: &mut Ctx) {
    c.a[10] = c.pop();
    if !c.c() {
        return cpu_return(c);
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_5240);
}

pub fn cpu_wait2_slept(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cpu_wait2_loop(c);
    }
    c.setc(false);
    cpu_return(c);
}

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
    cpu_walk_start_tail(c);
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
        return cpu_turn_around(c);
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
    react(c, 0xFFB2_29E0, cpu_walk_reacted);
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
    cpu_move_end(c);
}

/// A0 = the word for the CPU skill in the table A0 (16 bits per level).
pub fn skill_word(c: &mut Ctx) {
    c.a[14] = c.ld(0x0106_2270, 0);
    c.a[14] = c.sll(c.a[14], 4);
    c.a[14] = c.add(c.a[14], c.a[0]);
    c.a[0] = c.ld(c.a[14], 0);
}

/// cpu_skill = A0 clamped to 0-9.
pub fn cpu_skill_set(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[0]);
    if c.flag(crate::ctx::ST_N) {
        c.a[0] = c.clr();
    }
    c.cmp(c.a[0], 9);
    if !c.cc(crate::ctx::Cc::Ls) {
        c.a[0] = c.movk(9);
    }
    c.st_(0x0106_2270, 0, c.a[0]);
}

/// Jump at the opponent, then (unless the round ended) jump back.
pub fn cpu_jump_at_then_back(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_8130, 0xFFB2_4300);
}

pub fn cpu_jump_at_back(c: &mut Ctx) {
    if c.call(super::human::round_end_jump, 0xFFB2_81D0) {
        return;
    }
    cpu_jump_back_do(c);
}

/// After a one-player match: the human won (round_end = its side) moves
/// the tower on (10622D0), else counts a loss (1062740).
pub fn cpu_skill_next(c: &mut Ctx) {
    if c.call(super::round::humans_playing, 0xFF81_6450) {
        return;
    }
    c.cmp(c.a[0], 2);
    if c.z() {
        return;
    }
    c.a[1] = c.movk(1);
    c.a[3] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[3], 1);
    if !c.z() {
        c.a[1] = c.movk(2);
    }
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[0], c.a[1]);
    let at = if c.z() { 0x0106_22D0 } else { 0x0106_2740 };
    c.a[0] = c.ld(at, 0);
    c.a[0] = c.inc(c.a[0], 1);
    c.st_(at, 0, c.a[0]);
}

/// A1 = cpu_level (1 if out of range).
pub fn cpu_level_get(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_2FB0, 0);
    c.cmp(c.a[1], 4);
    if !c.c() {
        c.a[1] = c.movk(1);
    }
}

pub fn cpu_answer_chance(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB3_9AF0);
    super::misc::cpu_chance(c);
}

/// Back to the CPU reaction in progress: A10, A11 and the routine from
/// the process (+120h, +2D0h, +100h).
pub fn cpu_react_resume(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[10] = c.ld(a13 + 0x120, 1);
    c.a[11] = c.ld(a13 + 0x2D0, 1);
    c.a[0] = c.ld(a13 + 0x100, 1);
    let to = c.a[0];
    super::jump_ptr(c, to);
}

/// Answer to actions 615h-623h: walk in to 45h, wait (up to 30h) for the
/// opponent to land, a close punch.
pub fn cpu_vs_615_623(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0x45);
    super::pstk_call(c, 0xFFB3_41F0, 0xFFB2_2890);
}

pub fn cpu_vs_615_623_walked(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0xFFB2_9490);
    super::pstk_call(c, 0xFFB3_42B0, 0xFFB2_5120);
}

pub fn cpu_vs_615_623_waited(c: &mut Ctx) {
    cpu_close_punch(c);
}

/// By chance a throw when close (under 4Ah), else block.
pub fn cpu_ans_throw_or_block(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB3_7EA0);
    if c.call(super::misc::cpu_chance, 0xFFB3_7DF0) {
        return;
    }
    if !c.c() {
        return cpu_block_now(c);
    }
    if c.call(super::obj::x_distance, 0xFFB3_7E40) {
        return;
    }
    c.cmp(c.a[3], 0x4A);
    if c.c() {
        return cpu_close_throw(c);
    }
    cpu_block_now(c);
}

pub fn cpu_skill_add(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2270, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    cpu_skill_set(c);
}

/// Answer a jump kick by chance, per character (table after the call).
pub fn cpu_vs_jump_kicked(c: &mut Ctx) {
    if c.call(cpu_answer_chance, 0xFFB2_DAC0) {
        return;
    }
    if !c.c() {
        return cpu_react_resume(c);
    }
    c.push(0xFFB2_DB00);
    jump_inline_table(c);
}

pub fn cpu_jump_a14(c: &mut Ctx) {
    let to = c.a[14];
    super::jump_ptr(c, to);
}

pub fn cpu_stand_then_neutral(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_5860, 0xFFB2_58F0);
}

pub fn cpu_stood_neutral(c: &mut Ctx) {
    cpu_to_neutral(c);
}

pub fn cpu_rets(_c: &mut Ctx) {}

/// CALLed with two answers after the call: the opponent's action, then
/// cpu_answer_pick_a1.
pub fn cpu_answer_pick(c: &mut Ctx) {
    if c.call(super::misc::opp_action_stub, 0xFFB3_97C0) {
        return;
    }
    cpu_answer_pick_a1(c);
}

/// Two answers after the call (popped): the second if the hit repeats
/// (A7, at most 3) reach the skill's count, else by skill chances the
/// first, the second, or no answer (back to the reaction).
pub fn cpu_answer_pick_a1(c: &mut Ctx) {
    c.a[2] = c.pop();
    c.cmp(c.a[7], 3);
    if !c.cc(crate::ctx::Cc::Ls) {
        c.a[7] = c.movk(3);
    }
    if c.call(super::misc::hit_repeats, 0xFFB3_9840) {
        return;
    }
    c.a[0] = c.movi(0xFFB3_9C30);
    if c.call(skill_word, 0xFFB3_9890) {
        return;
    }
    c.cmp(c.a[3], c.a[0]);
    let second = if !c.c() {
        true
    } else {
        c.a[0] = c.movi(0xFFB3_9B90);
        if c.call(skill_word, 0xFFB3_9900) || c.call(super::random::random_permille, 0xFFB3_9930) {
            return;
        }
        if !c.c() {
            return cpu_react_resume(c);
        }
        c.a[0] = c.movi(0xFFB3_9AF0);
        if c.call(super::misc::cpu_chance, 0xFFB3_99B0) {
            return;
        }
        c.c()
    };
    if second {
        c.a[2] = c.add(c.a[2], 0x20);
    }
    c.a[2] = c.ld(c.a[2], 1);
    let to = c.a[2];
    super::jump_ptr(c, to);
}

pub fn cpu_vs_hp(c: &mut Ctx) {
    c.a[1] = c.movi(0x101);
    cpu_vs_punch(c);
}

pub fn cpu_vs_lp(c: &mut Ctx) {
    c.a[1] = c.movi(0x102);
    cpu_vs_punch(c);
}

/// A punch within 60h: answer with a sweep (either pick).
pub fn cpu_vs_punch(c: &mut Ctx) {
    let a1 = c.a[1];
    c.push(a1);
    if c.call(x_distance_stub, 0xFFB3_86A0) {
        return;
    }
    c.a[1] = c.pop();
    c.cmp(c.a[3], 0x60);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_react_clear(c);
    }
    c.push(0xFFB3_8720);
    cpu_answer_pick_a1(c);
}

pub fn cpu_react_clear(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x160, 0, c.a[0]);
    cpu_react_resume(c);
}

/// A close attack: punished (skill 2+, recovering from 309h), else one
/// of two answers.
pub fn cpu_vs_close_attack(c: &mut Ctx) {
    if c.call(cpu_close_punish, 0xFFB3_7D40) {
        return;
    }
    c.push(0xFFB3_7D60);
    cpu_answer_pick(c);
}

pub fn cpu_vs_stryker_dbhp(c: &mut Ctx) {
    c.push(0xFFB3_1160);
    cpu_answer_pick(c);
}

/// Walk in for up to 7D00h frames.
pub fn cpu_walk_in_long(c: &mut Ctx) {
    c.a[10] = c.movi(0x7D00);
    cpu_walk_to(c);
}

/// A process-stack call (A0 = animation rate): cpu_react each frame while
/// the animation runs (*A9 not 0), then back.
pub fn cpu_react_wait(c: &mut Ctx) {
    c.a[11] = c.clr();
    let (a, v) = (c.a[13] + 0x160, c.a[11]);
    c.st_(a, 0, v);
    let a12 = c.a[12];
    c.a[11] = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    if c.call(super::anim::anim_set_rate, 0xFFB3_9280) {
        return;
    }
    cpu_react_wait_loop(c);
}

pub fn cpu_react_wait_loop(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB3_92D0);
}

pub fn cpu_react_wait_frame(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB3_9300) {
        return;
    }
    if !super::call_ptr(c, 0xFFB2_BBF0, 0xFFB3_9320) {
        cpu_react_wait_check(c);
    }
}

pub fn cpu_react_wait_check(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[9], 1);
    if !c.z() {
        return cpu_react_wait_loop(c);
    }
    super::jump_ptr(c, c.a[11]);
}

/// The opponent's attack would hit: block now; else FFB35BE0 (ROM).
pub fn cpu_block_if_hit(c: &mut Ctx) {
    if c.call(opp_attack_test, 0xFFB3_9080) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFB3_5BE0);
    }
    super::jump_ptr(c, 0xFFB2_8680);
}

/// Uppercut (attack 8) if it would hit: drop the caller and go.
pub fn cpu_try_uppercut(c: &mut Ctx) {
    c.a[0] = c.movk(8);
    c.a[10] = c.movi(0xFFB2_6670);
    cpu_try_attack(c);
}

/// Sweep (attack 4) if it would hit.
pub fn cpu_try_sweep(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    c.a[10] = c.movi(0xFFB2_6550);
    cpu_try_attack(c);
}

fn cpu_try_attack(c: &mut Ctx) {
    if c.call(attack_test_jmp, 0xFFB2_8630) {
        return;
    }
    if !c.c() {
        return;
    }
    c.mmfm_sp(&[0]);
    c.jump = Some(c.a[10]);
}

pub fn attack_test_jmp(c: &mut Ctx) {
    super::hit::attack_test(c);
}

/// Would the opponent's current attack (+350h) hit me? (attack_test from
/// its side.)
pub fn opp_attack_test(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[13] + 0x350, 0);
    if c.call(attack_test_jmp, 0xFFB2_98F0) {
        return;
    }
    c.mmfm_sp(&[8, 13]);
}

/// JUMP through table FFB29BC0 by A0.
pub fn cpu_entry_jump(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFB2_9BC0);
    c.a[0] = c.ld(c.a[0], 1);
    super::jump_ptr(c, c.a[0]);
}

/// Far (>= 100h): jump at the opponent; else walk in (40h frames).
pub fn cpu_finish_close_in(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_AD30) {
        return;
    }
    c.cmp(c.a[3], 0x100);
    if c.c() {
        c.a[11] = c.movi(0x40);
        return super::jump_ptr(c, 0xFFB2_2870);
    }
    super::pstk_call(c, 0xFFB2_AD60, 0xFFB2_4300);
}

/// High kick (attack 0) if it would hit.
pub fn cpu_try_hk(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[10] = c.movi(0xFFB2_6700);
    cpu_try_attack(c);
}
