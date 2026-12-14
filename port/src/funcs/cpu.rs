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
    f!(0xFFB2_9520, opp_finishable),
    f!(0xFFB2_72B0, char_jump_inline),
    f!(0xFFB3_17E0, cpu_vs_projectile),
    f!(0xFFB3_1840, cpu_vs_projectile_by_char),
    f!(0xFFB3_19F0, cpu_vs_projectile_any),
    f!(0xFFB3_1B70, cpu_proj_crouch),
    f!(0xFFB3_1C10, cpu_proj_crouched),
    f!(0xFFB3_1C80, cpu_proj_waited),
    f!(0xFFB3_1CF0, cpu_proj_tracked),
    f!(0xFFB3_1D10, cpu_proj_run_far),
    f!(0xFFB3_1DD0, cpu_proj_ran_far),
    f!(0xFFB3_1DF0, cpu_cond_near_f0),
    f!(0xFFB3_1E80, cpu_proj_run_near),
    f!(0xFFB3_1F40, cpu_proj_ran_near),
    f!(0xFFB3_1F50, cpu_cond_near_b0),
    f!(0xFFB3_35C0, own_projectile_proc),
    f!(0xFFB3_30C0, cpu_wait_projectile),
    f!(0xFFB3_3130, cpu_wait_projectile_slept),
    f!(0xFFB3_3060, cpu_proj_out_check),
    f!(0xFFB3_3300, cpu_projectile_track),
    f!(0xFFB3_3350, cpu_projectile_track_slept),
    f!(0xFFB3_3720, cpu_projectile_mid),
    f!(0xFFB3_3870, cpu_projectile_mid_out),
    f!(0xFFB3_3930, cpu_projectile_mid_done),
    f!(0xFFB3_4480, cpu_sweep_resume),
    f!(0xFFB3_A4D0, cpu_reptile_open),
    f!(0xFFB3_A5D0, cpu_reptile_opened),
    f!(0xFFB3_88E0, cpu_vs_lk),
    f!(0xFFB3_8900, cpu_vs_kick),
    f!(0xFFB2_2C00, cpu_run_until),
    f!(0xFFB2_2CB0, cpu_run_until_slept),
    f!(0xFFB2_2D40, cpu_run_until_cond),
    f!(0xFFB3_4F20, cpu_answer_maybe),
    f!(0xFFB2_E440, cpu_special_28),
    f!(0xFFB2_E4D0, cpu_special_done),
    f!(0xFFB2_E4F0, cpu_special_16),
    f!(0xFFB2_E580, cpu_special_16_done),
    f!(0xFFB2_E5A0, cpu_special_a0),
    f!(0xFFB2_E610, cpu_special_a0_done),
    f!(0xFFB3_88B0, cpu_vs_hk),
    f!(0xFFB3_7B70, cpu_vs_jump_up_attack),
    f!(0xFFB3_4C50, cpu_vs_608_618),
    f!(0xFFB3_4C70, cpu_vs_608_618_go),
    f!(0xFFB3_4D00, cpu_walk_then_uppercut),
    f!(0xFFB3_4DB0, cpu_walk_then_uppercut_2),
    f!(0xFFB3_4E70, cpu_walk_then_uppercut_3),
    f!(0xFFB3_4E90, cpu_cond_opp_low_air),
    f!(0xFFB3_4C20, cpu_vs_602_61d_61e),
    f!(0xFFB3_4C40, cpu_vs_602_61d_61e_go),
    f!(0xFFB3_0400, cpu_vs_605),
    f!(0xFFB3_0420, cpu_run_close_kick),
    f!(0xFFB3_04D0, cpu_run_close_kick_2),
    f!(0xFFB3_6BC0, cpu_vs_dash_attack),
    f!(0xFFB3_5B20, cpu_vs_rising_kick),
    f!(0xFFB3_6AE0, cpu_ans_wait_block),
    f!(0xFFB3_6BA0, cpu_ans_wait_block_2),
    f!(0xFFB2_9920, cpu_cond_opp_special_far),
    f!(0xFFB3_76F0, opp_action_2xx),
    f!(0xFFB3_4A30, cpu_vs_610),
    f!(0xFFB3_4B50, cpu_vs_610_walked),
    f!(0xFFB3_4100, cpu_vs_611_62d),
    f!(0xFFB3_4120, cpu_vs_611_62d_go),
    f!(0xFFB3_04F0, cpu_vs_bflk_dash),
    f!(0xFFB3_23F0, cpu_move_1_1a),
    f!(0xFFB3_2480, cpu_move_1_1a_done),
    f!(0xFFB3_6A80, cpu_vs_liukang_ffhk),
    f!(0xFFB3_0640, cpu_vs_shang_bbf),
    f!(0xFFB3_06A0, cpu_ans_sweep_then),
    f!(0xFFB3_2E70, cpu_crouch_reset),
    f!(0xFFB3_6630, cpu_vs_square_wave),
    f!(0xFFB3_65B0, cpu_vs_scorpion_dbhp),
    f!(0xFFB2_6450, air_cb_cpu_up_kick),
    f!(0xFFB2_62E0, cpu_jump_kick_in),
    f!(0xFFB2_9120, cpu_vs_square_wave_cond),
    f!(0xFFB2_89B0, cpu_block_after_proj),
    f!(0xFFB2_8A70, cpu_block_after_proj_2),
    f!(0xFFB2_8AE0, cpu_block_after_proj_3),
    f!(0xFFB2_8BA0, cpu_block_after_proj_4),
    f!(0xFFB3_83B0, cpu_vs_stun_move),
    f!(0xFFB3_8580, cpu_vs_stun_move_2),
    f!(0xFFB3_85A0, cpu_cond_beyond_a0),
    f!(0xFFB3_8E70, cpu_vs_kano_dfhp_ans),
    f!(0xFFB3_6690, cpu_vs_square_wave_ans),
    f!(0xFFB3_67A0, cpu_vs_square_wave_ans_2),
    f!(0xFFB3_68D0, cpu_vs_square_wave_ans_3),
    f!(0xFFB3_6A00, cpu_vs_square_wave_ans_4),
    f!(0xFFB3_5B80, cpu_vs_rising_kick_ans),
    f!(0xFFB3_5BE0, cpu_wait_opp_attack),
    f!(0xFFB3_5CA0, cpu_wait_opp_attack_2),
    f!(0xFFB3_5D30, cpu_crouch_wait),
    f!(0xFFB3_5D80, cpu_crouch_wait_slept),
    f!(0xFFB3_5E80, cpu_crouch_wait_turned),
    f!(0xFFB3_5F10, cpu_crouch_wait_done),
    f!(0xFFB3_25D0, cpu_vs_reptile_bb_ff),
    f!(0xFFB3_2B70, cpu_vs_reptile_bb_ff_ans),
    f!(0xFFB3_2C30, cpu_run_close_throw),
    f!(0xFFB3_2CE0, cpu_run_close_throw_2),
    f!(0xFFB3_2DE0, cpu_vs_liukang_air_fireball),
    f!(0xFFB3_2F10, cpu_crouch_reset_2),
    f!(0xFFB3_2F80, cpu_crouch_reset_3),
    f!(0xFFB3_3040, cpu_crouch_reset_4),
    f!(0xFFB3_64A0, cpu_vs_tele_upper),
    f!(0xFFB3_6500, cpu_ans_wait_block6),
    f!(0xFFB3_6590, cpu_ans_wait_block6_2),
    f!(0xFFB3_8E10, cpu_vs_kano_dfhp),
    f!(0xFFB2_5280, cpu_wait_proj_out),
    f!(0xFFB3_1240, cpu_vs_subzero_dfhp),
    f!(0xFFB2_9CC0, cpu_finish_him),
    f!(0xFFB2_9CF0, cpu_finish_him_b),
    f!(0xFFB2_9EE0, cpu_fatality_shared),
    f!(0xFFB2_9F50, cpu_fatality_shared_b),
    f!(0xFFB2_A010, cpu_fatality_shared_c),
    f!(0xFFB2_A0C0, cpu_crouch_upper),
    f!(0xFFB2_A150, cpu_crouch_upper_b),
    f!(0xFFB2_A1C0, cpu_crouch_upper_c),
    f!(0xFFB2_A210, cpu_crouch_upper_d),
    f!(0xFFB2_A270, cpu_stage_fatality_try),
    f!(0xFFB2_A2E0, cpu_stage_fatality_try_b),
    f!(0xFFB2_A3A0, cpu_stage_fatality_try_c),
    f!(0xFFB2_A3F0, cpu_babality_try),
    f!(0xFFB2_A4D0, cpu_babality_wait),
    f!(0xFFB2_A510, cpu_friendship_try),
    f!(0xFFB2_A5E0, cpu_friendship_go),
    f!(0xFFB2_A610, cpu_animality_try),
    f!(0xFFB2_A6E0, cpu_animality_try_b),
    f!(0xFFB2_A7A0, cpu_animality_try_c),
    f!(0xFFB2_A800, cpu_finisher_pick),
    f!(0xFFB2_AA50, cpu_fatality_b_wait),
    f!(0xFFB2_AB10, cpu_fatality_b_go),
    f!(0xFFB2_ABF0, cpu_fatality_a_wait),
    f!(0xFFB2_ACB0, cpu_fatality_a_go),
    f!(0xFFB2_ADD0, cpu_finish_walk_in),
    f!(0xFFB2_AE20, cpu_finisher_range),
    f!(0xFFB2_AF80, cpu_finisher_range_b),
    f!(0xFFB2_B010, cpu_finisher_range_c),
    f!(0xFFB2_B070, cpu_walk_till_facing),
    f!(0xFFB2_B160, cpu_walk_till_facing_b),
    f!(0xFFB2_B360, cpu_finisher_back_off),
    f!(0xFFB2_B410, cpu_walk_back_b),
    f!(0xFFB2_BAD0, cpu_finish_victory),
    f!(0xFFB2_6330, cpu_air_kick_near),
    f!(0xFFB3_43F0, cpu_vs_604),
    f!(0xFFB2_5340, cpu_wait_return),
    f!(0xFFB2_5390, cpu_wait_return_b),
    f!(0xFFB3_6D50, cpu_vs_stryker_ffhk),
    f!(0xFFB3_58C0, cpu_vs_sheeva_du_ans),
    f!(0xFFB3_5990, cpu_vs_sheeva_du_ans_b),
    f!(0xFFB3_5A90, cpu_vs_sheeva_du_ans_c),
    f!(0xFFB3_5B00, cpu_vs_sheeva_du_ans_d),
    f!(0xFFB3_5640, cpu_vs_kunglao_du),
    f!(0xFFB3_5770, cpu_vs_kunglao_du_b),
    f!(0xFFB3_6280, cpu_ans_wait_face),
    f!(0xFFB3_6340, cpu_ans_wait_face_b),
    f!(0xFFB3_63F0, cpu_ans_wait_face_c),
    f!(0xFFB3_6480, cpu_ans_wait_face_d),
    f!(0xFFB3_8850, cpu_vs_jax_fflp),
    f!(0xFFB3_8BD0, cpu_vs_kunglao_fdfrn_ans),
    f!(0xFFB3_8CE0, cpu_vs_kunglao_fdfrn_ans_b),
    f!(0xFFB3_8DF0, cpu_vs_kunglao_fdfrn_ans_c),
    f!(0xFFB3_4010, cpu_vs_612),
    f!(0xFFB3_40C0, cpu_vs_612_b),
    f!(0xFFB3_82C0, cpu_vs_stryker_bfhp),
    f!(0xFFB3_8F30, cpu_vs_nightwolf_dfhp),
    f!(0xFFB3_12A0, cpu_vs_subzero_dfhp_ans),
    f!(0xFFB3_1380, cpu_vs_subzero_dfhp_ans_b),
    f!(0xFFB3_7800, cpu_vs_stryker_fblp_ans),
    f!(0xFFB3_8880, cpu_vs_kano_dflp),
    f!(0xFFB3_4F90, cpu_vs_subzero_dblp),
    f!(0xFFB3_24A0, cpu_vs_ermac_bdbhk),
    f!(0xFFB3_3F40, cpu_vs_61c),
    f!(0xFFB3_3F60, cpu_vs_61c_b),
    f!(0xFFB3_1690, cpu_vs_csubzero_dblk),
    f!(0xFFB3_0740, cpu_ans_near_80),
    f!(0xFFB3_1780, cpu_vs_jax_ffbb),
    f!(0xFFB3_3E80, cpu_vs_jax_ffhklk_end),
    f!(0xFFB3_77A0, cpu_vs_stryker_fblp),
    f!(0xFFB3_27F0, cpu_vs_reptile_bb_ff_any),
    f!(0xFFB3_28B0, cpu_block_proj),
    f!(0xFFB3_2950, cpu_block_proj_b),
    f!(0xFFB3_29C0, cpu_block_proj_c),
    f!(0xFFB3_2A80, cpu_block_proj_d),
    f!(0xFFB3_2B50, cpu_vs_reptile_bb_ff_any_b),
    f!(0xFFB3_6C20, cpu_crouch_react),
    f!(0xFFB3_6C90, cpu_crouch_react_b),
    f!(0xFFB3_6D00, cpu_crouch_react_c),
    f!(0xFFB3_6D20, cpu_crouch_react_d),
    f!(0xFFB2_99C0, opp_back_to_edge),
    f!(0xFFB2_90D0, cpu_cond_facing),
    f!(0xFFB2_92C0, cpu_cond_opp_rising),
    f!(0xFFB3_39B0, cpu_projectile_mid_cb),
    f!(0xFFB3_3B70, cpu_proj_geometry),
    f!(0xFFB3_05C0, cpu_vs_cyrax_ffhk),
    f!(0xFFB3_06E0, cpu_vs_liukang_fflp),
    f!(0xFFB3_07C0, cpu_vs_kunglao_bflp),
    f!(0xFFB3_08C0, cpu_vs_cyrax_bblk),
    f!(0xFFB3_0920, cpu_vs_sektor_fdbhp),
    f!(0xFFB3_0C80, cpu_vs_sindel_air_dflk),
    f!(0xFFB3_1040, cpu_vs_stryker_dblp),
    f!(0xFFB3_3CC0, cpu_vs_shang_fbblk),
    f!(0xFFB3_5860, cpu_vs_sheeva_du),
    f!(0xFFB3_5FA0, cpu_vs_kunglao_ud_hk),
    f!(0xFFB3_6220, cpu_vs_cyrax_fdbl),
    f!(0xFFB3_6DD0, cpu_vs_jump_attack),
    f!(0xFFB3_8AD0, cpu_vs_sheeva_bdbhk),
    f!(0xFFB3_8B70, cpu_vs_kunglao_fdfrn),
    f!(0xFFB3_9000, cpu_vs_110),
    f!(0xFFB2_93D0, cpu_cond_opp_above),
    f!(0xFFB3_5550, cpu_vs_subzero_dblp_cond),
    f!(0xFFB3_6140, cpu_vs_kunglao_ud_hk_cond),
    f!(0xFFB3_13A0, cpu_vs_kabal_bbbrn),
    f!(0xFFB3_0820, cpu_vs_kunglao_bflp_ans),
    f!(0xFFB3_5F30, cpu_wait_opp_grounded),
    f!(0xFFB2_91C0, a8_is_boss),
    f!(0xFFB3_53A0, cpu_vs_subzero_dblp_ans),
    f!(0xFFB3_5470, cpu_vs_subzero_dblp_ans_b),
    f!(0xFFB3_5530, cpu_vs_subzero_dblp_ans_c),
    f!(0xFFB3_0980, cpu_vs_sektor_fdbhp_ans),
    f!(0xFFB3_0A70, cpu_vs_sektor_fdbhp_ans_b),
    f!(0xFFB3_0B30, cpu_vs_sektor_fdbhp_ans_c),
    f!(0xFFB3_6000, cpu_vs_kunglao_ud_hk_ans),
    f!(0xFFB3_60C0, cpu_vs_kunglao_ud_hk_ans_b),
    f!(0xFFB3_0B50, cpu_vs_proj_dist),
    f!(0xFFB3_3D40, cpu_vs_614),
    f!(0xFFB3_3D60, cpu_vs_614_b),
    f!(0xFFB3_4340, cpu_vs_ermac_bdbhk_end),
    f!(0xFFB3_8B30, cpu_vs_sheeva_bdbhk_ans),
    f!(0xFFB3_6DB0, cpu_ans_block),
    f!(0xFFB3_6610, cpu_ans_block_2),
    f!(0xFFB3_3E20, cpu_vs_tele_upper_rise),
    f!(0xFFB3_3E40, cpu_vs_tele_upper_rise_b),
    f!(0xFFB3_10A0, cpu_ans_sweep_far),
    f!(0xFFB2_4A00, cpu_walk_back_until),
    f!(0xFFB2_4AF0, cpu_walk_back_until_b),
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
    c.a[0] = skill_ld(c);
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
    c.a[0] = skill_ld(c);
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
    c.a[0] = skill_ld(c);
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
    c.a[0] = skill_ld(c);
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
    c.a[0] = skill_ld(c);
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
    c.a[0] = skill_ld(c);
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

/// cpu_skill as the CPU plays by it: the options' difficulty (not in the
/// original; never online) takes 3 off it (easy) or adds 3, up to 9
/// (hard). What is kept, and so how the game moves it on, is unchanged.
pub fn skill_ld(c: &mut Ctx) -> u32 {
    let v = c.ld(CPU_SKILL, 0);
    let d = c.mem.menu().map_or(0, |m| if m.versus { 0 } else { m.difficulty });
    if d == 0 || v > 9 {
        return v;
    }
    c.mov(if d < 0 { v.saturating_sub(3) } else { (v + 3).min(9) })
}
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
    c.a[0] = skill_ld(c);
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
    c.a[0] = skill_ld(c);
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
    c.a[14] = skill_ld(c);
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

/// C = the opponent's process (170h) is at FFB5DC70 (its 0E0h code).
pub fn opp_finishable(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x170, 1);
    let a0 = c.a[0];
    c.a[7] = c.ld(a0 + 0xE0, 1);
    c.cmp(c.a[7], 0xFFB5_DC70);
    let z = c.z();
    c.setc(z);
}

/// CALLed with a table after the call (popped): entries of a character
/// word, a long jump (30h each); a negative word ends it, its next long
/// is the default. Jumps for A8's character.
pub fn char_jump_inline(c: &mut Ctx) {
    c.a[0] = c.pop();
    let a8 = c.a[8];
    c.a[1] = c.ld(a8 + 0x1F0, 0);
    loop {
        let a0 = c.a[0];
        c.a[2] = c.ld(a0, 0);
        if c.cc(crate::ctx::Cc::Mi) {
            c.a[0] = c.add(c.a[0], 0x10);
            c.jump = Some(c.a[0]);
            return;
        }
        c.cmp(c.a[2], c.a[1]);
        if c.z() {
            c.a[0] = c.ld(a0 + 0x10, 1);
            c.jump = Some(c.a[0]);
            return;
        }
        c.a[0] = c.add(c.a[0], 0x30);
    }
}

/// An opponent projectile: one of two answers (cpu_answer_pick).
pub fn cpu_vs_projectile(c: &mut Ctx) {
    c.push(0xFFB3_1800);
    cpu_answer_pick(c);
}

/// An opponent projectile: by character (table FFB31860).
pub fn cpu_vs_projectile_by_char(c: &mut Ctx) {
    c.push(0xFFB3_1860);
    char_jump_inline(c);
}

/// Any projectile: against char 8 block after it; under A0h crouch and
/// wait it out; over F0h run in (while beyond F0h), D0h-F0h run in
/// (while beyond B0h and no own projectile); else try a sweep, then by
/// distance (cpu_projectile_mid), then crouch.
pub fn cpu_vs_projectile_any(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x140, 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x1F0, 0);
    c.cmp(c.a[0], 8);
    if c.z() {
        return super::jump_ptr(c, 0xFFB2_89B0);
    }
    if c.call(super::obj::x_distance, 0xFFB3_1AA0) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if c.c() {
        return cpu_proj_crouch(c);
    }
    c.cmp(c.a[3], 0xF0);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_proj_run_far(c);
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_proj_run_near(c);
    }
    if c.call(cpu_try_sweep, 0xFFB3_1B50) || c.call(cpu_projectile_mid, 0xFFB3_1B70) {
        return;
    }
    cpu_proj_crouch(c);
}

pub fn cpu_proj_crouch(c: &mut Ctx) {
    if c.call(super::human::proc_stack_reset, 0xFFB3_1BA0) {
        return;
    }
    pcall(c, 0xFFB3_1BA0, 0xFF82_04B0);
}

pub fn cpu_proj_crouched(c: &mut Ctx) {
    pcall(c, 0xFFB3_1C10, 0xFFB3_30C0);
}

pub fn cpu_proj_waited(c: &mut Ctx) {
    pcall(c, 0xFFB3_1C80, 0xFFB3_3300);
}

pub fn cpu_proj_tracked(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_5860);
}

pub fn cpu_proj_run_far(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0xFFB3_1DF0);
    pcall(c, 0xFFB3_1D60, 0xFFB2_2C00);
}

pub fn cpu_proj_ran_far(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_6250);
}

/// C = within F0h.
pub fn cpu_cond_near_f0(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_1E20) {
        return;
    }
    c.cmp(c.a[3], 0xF0);
    let lo = c.c();
    c.setc(lo);
}

pub fn cpu_proj_run_near(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0xFFB3_1F50);
    pcall(c, 0xFFB3_1ED0, 0xFFB2_2C00);
}

pub fn cpu_proj_ran_near(c: &mut Ctx) {
    cpu_proj_crouch(c);
}

/// C = within B0h, or my own projectile is out.
pub fn cpu_cond_near_b0(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_1F80) {
        return;
    }
    c.cmp(c.a[3], 0xB0);
    if c.c() {
        return c.setc(true);
    }
    if c.call(own_projectile_proc, 0xFFB3_3970) {
        return;
    }
    let out = !c.z();
    c.setc(out);
}

/// A0 = my projectile's process (id 07xxh of my side, side_word), Z if
/// none.
pub fn own_projectile_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x0800_0700);
    if c.call(super::misc::side_word, 0xFFB3_3620) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x0106_A0A0);
    loop {
        let a0 = c.a[0];
        c.a[0] = c.ld(a0, 1);
        if c.z() {
            return;
        }
        let a0 = c.a[0];
        c.a[2] = c.ld(a0 + 0x20, 0);
        c.a[2] = c.and(c.a[2], 0xFF00);
        c.cmp(c.a[2], c.a[1]);
        if c.z() {
            c.a[0] = c.mov(c.a[0]);
            return;
        }
    }
}

/// Process-stack call: up to 20h frames until my projectile process
/// (0Fxxh class) appears or the opponent is no longer in a 1-FFh action
/// (or 604h).
pub fn cpu_wait_projectile(c: &mut Ctx) {
    c.a[10] = c.movi(0x20);
    wait_projectile_sleep(c);
}

fn wait_projectile_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB3_3130);
}

pub fn cpu_wait_projectile_slept(c: &mut Ctx) {
    'end: {
        c.a[10] = c.dec(c.a[10], 1);
        if c.z() {
            break 'end;
        }
        c.a[0] = c.movi(0x0800_0700);
        if c.call(super::misc::side_word, 0xFFB3_31B0) {
            return;
        }
        c.a[1] = c.movi(0xF00);
        if c.call(super::process::process_find, 0xFFB3_3200) {
            return;
        }
        if !c.z() {
            break 'end;
        }
        if c.call(super::obj::opp_action, 0xFFB3_3240) {
            return;
        }
        c.cmp(c.a[1], 0x604);
        if c.z() {
            break 'end;
        }
        c.a[1] = c.mov(c.a[1]);
        if c.z() {
            break 'end;
        }
        c.cmp(c.a[1], 0xFF);
        if c.cc(crate::ctx::Cc::Hi) {
            break 'end;
        }
        return wait_projectile_sleep(c);
    }
    super::pstk_ret(c, 0xFFB3_32F0);
}

/// C = no projectile of mine is out.
pub fn cpu_proj_out_check(c: &mut Ctx) {
    if c.call(own_projectile_proc, 0xFFB3_3080) {
        return;
    }
    let none = c.z();
    c.setc(none);
}

/// Process-stack call: each frame until my projectile's front passes my
/// x (in its direction), then its action 505h; or it is gone.
pub fn cpu_projectile_track(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB3_3350);
}

pub fn cpu_projectile_track_slept(c: &mut Ctx) {
    if c.call(own_projectile_proc, 0xFFB3_3370) {
        return;
    }
    if !c.z() {
        c.a[7] = c.mov(c.a[0]);
        let a7 = c.a[7];
        c.a[0] = c.ld(a7 + 0x100, 1);
        c.a[5] = c.ld(a7 + 0xC0, 1);
        let (a0, a5) = (c.a[0], c.a[5]);
        c.a[3] = c.ld(a5 + 0x90, 0);
        c.a[2] = c.ld(a0, 0);
        c.a[4] = c.ld(a0 + 0x20, 0);
        c.a[6] = c.ld(a5 + 0xF0, 0);
        if c.btst(c.a[6], 4) {
            c.a[2] = c.neg(c.a[2]);
            c.a[4] = c.neg(c.a[4]);
        }
        c.a[3] = c.add(c.a[3], c.a[2]);
        c.a[3] = c.sub(c.a[3], c.a[4]);
        let a8 = c.a[8];
        c.a[2] = c.ld(a8 + 0x90, 0);
        c.a[6] = c.ld(a5 + 0xF0, 0);
        if c.btst(c.a[6], 4) {
            c.a[2] = c.xor(c.a[2], c.a[3]);
            c.a[3] = c.xor(c.a[3], c.a[2]);
            c.a[2] = c.xor(c.a[2], c.a[3]);
        }
        c.cmp(c.a[2], c.a[3]);
        if c.cc(crate::ctx::Cc::Gt) {
            return cpu_projectile_track(c);
        }
        c.a[1] = c.movi(0x505);
        let a7 = c.a[7];
        c.st_(a7 + 0x1F0, 0, c.a[1]);
    }
    super::pstk_ret(c, 0xFFB3_35B0);
}

/// Within B6h: back to the caller. Else (the caller's return dropped)
/// within F0h jump in (FFB26250); beyond, wait for my projectile to be
/// gone, then up to 20h frames (cpu_projectile_mid_cb), then jump in.
pub fn cpu_projectile_mid(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB3_3740) {
        return;
    }
    c.cmp(c.a[3], 0xB6);
    if c.c() {
        return;
    }
    c.a[0] = c.pop();
    if c.call(x_distance_stub, 0xFFB3_37C0) {
        return;
    }
    c.cmp(c.a[3], 0xF0);
    if c.c() {
        c.jump = Some(0xFFB2_6250);
        return;
    }
    pcall_j(c, 0xFFB3_3800, 0xFFB2_5280);
}

/// pcall that leaves the jump to the dispatcher.
fn pcall_j(c: &mut Ctx, at: u32, to: u32) {
    c.a[7] = c.add(at + 0x10, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    c.jump = Some(to);
}

pub fn cpu_projectile_mid_out(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_39B0);
    c.a[10] = c.movi(0x20);
    pcall(c, 0xFFB3_38C0, 0xFFB2_4FE0);
}

pub fn cpu_projectile_mid_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_6250);
}

/// Try a sweep, else back to cpu_react.
pub fn cpu_sweep_resume(c: &mut Ctx) {
    if c.call(cpu_try_sweep, 0xFFB3_44A0) {
        return;
    }
    cpu_react_resume(c);
}

/// Reptile: 30% of the time move 1Bh (move_dispatch_1), then cpu_think.
pub fn cpu_reptile_open(c: &mut Ctx) {
    c.a[0] = c.movi(0x12C);
    if c.call(super::random::random_permille, 0xFFB3_A520) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFB2_10E0);
    }
    c.a[0] = c.movi(0x1B);
    pcall(c, 0xFFB3_A560, 0xFFAB_F7E0);
}

pub fn cpu_reptile_opened(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_10E0);
}

/// An opponent kick (action A1): if it would hit, one of two answers;
/// else try a sweep.
pub fn cpu_vs_lk(c: &mut Ctx) {
    c.a[1] = c.movi(0x104);
    cpu_vs_kick(c);
}

pub fn cpu_vs_kick(c: &mut Ctx) {
    let a1 = c.a[1];
    c.push(a1);
    if c.call(opp_attack_test, 0xFFB3_8930) {
        return;
    }
    c.a[1] = c.pop();
    if !c.c() {
        if c.call(cpu_try_sweep, 0xFFB3_8AC0) {
            return;
        }
        return cpu_react_resume(c);
    }
    c.push(0xFFB3_8980);
    cpu_answer_pick_a1(c);
}

/// Process-stack call: run at the opponent up to A10 frames (reacting
/// each one) until the condition routine A11 sets C; then stop.
pub fn cpu_run_until(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_1CD0, 0xFFB2_2C30) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFB2_2C60) {
        return;
    }
    run_until_sleep(c);
}

fn run_until_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_2CB0);
}

pub fn cpu_run_until_slept(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_1EC0, 0xFFB2_2CE0)
        || super::call_ptr(c, 0xFFB3_9FD0, 0xFFB2_2D00)
        || super::call_ptr(c, 0xFFB3_A120, 0xFFB2_2D20)
        || super::call_ptr(c, 0xFFB2_BBF0, 0xFFB2_2D40)
    {
        return;
    }
    cpu_run_until_cond(c);
}

pub fn cpu_run_until_cond(c: &mut Ctx) {
    if super::call_ptr(c, c.a[11], 0xFFB2_2D50) {
        return;
    }
    if !c.c() {
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            return run_until_sleep(c);
        }
    }
    if super::call_ptr(c, 0xFFB3_A060, 0xFFB2_2F90) {
        return;
    }
    super::pstk_ret(c, 0xFFB2_2FB0);
}

/// CALLed: by the answer chance go on after the call (popped), else back
/// to the reaction.
pub fn cpu_answer_maybe(c: &mut Ctx) {
    c.a[14] = c.pop();
    if super::call_ptr(c, 0xFFB3_9A00, 0xFFB3_4F60) {
        return;
    }
    if !c.c() {
        c.jump = Some(0xFFB3_90F0);
        return;
    }
    c.jump = Some(c.a[14]);
}

/// Special move 28h (move_dispatch_3), then back to cpu_think's end.
pub fn cpu_special_28(c: &mut Ctx) {
    c.a[0] = c.movi(0x28);
    pcall(c, 0xFFB2_E460, 0xFFA9_C540);
}

pub fn cpu_special_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

pub fn cpu_special_16(c: &mut Ctx) {
    c.a[0] = c.movi(0x16);
    pcall(c, 0xFFB2_E510, 0xFFA9_C540);
}

pub fn cpu_special_16_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// Special move A0.
pub fn cpu_special_a0(c: &mut Ctx) {
    pcall(c, 0xFFB2_E5A0, 0xFFA9_C540);
}

pub fn cpu_special_a0_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

pub fn cpu_vs_hk(c: &mut Ctx) {
    c.a[1] = c.movi(0x103);
    cpu_vs_kick(c);
}

/// An attack from above: within 60h one of two answers, else back to
/// the reaction.
pub fn cpu_vs_jump_up_attack(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_7BA0) {
        return;
    }
    c.cmp(c.a[3], 0x60);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_react_resume(c);
    }
    c.push(0xFFB3_7C00);
    cpu_answer_pick(c);
}

pub fn cpu_vs_dash_attack(c: &mut Ctx) {
    c.push(0xFFB3_6BE0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_rising_kick(c: &mut Ctx) {
    c.push(0xFFB3_5B40);
    cpu_answer_pick(c);
}

/// By the answer chance: beyond B0h a projectile, else a special.
pub fn cpu_vs_608_618(c: &mut Ctx) {
    c.push(0xFFB3_4C70);
    cpu_answer_maybe(c);
}

pub fn cpu_vs_608_618_go(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_4CA0) {
        return;
    }
    c.cmp(c.a[3], 0xB0);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_projectile(c);
    }
    cpu_special_try(c);
}

/// By the answer chance: walk in to 40h, wait for the opponent low in
/// the air, uppercut.
pub fn cpu_vs_602_61d_61e(c: &mut Ctx) {
    c.push(0xFFB3_4C40);
    cpu_answer_maybe(c);
}

pub fn cpu_vs_602_61d_61e_go(c: &mut Ctx) {
    cpu_walk_then_uppercut(c);
}

pub fn cpu_walk_then_uppercut(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0x40);
    pcall(c, 0xFFB3_4D40, 0xFFB2_2890);
}

pub fn cpu_walk_then_uppercut_2(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0xFFB3_4E90);
    pcall(c, 0xFFB3_4E00, 0xFFB2_4FE0);
}

pub fn cpu_walk_then_uppercut_3(c: &mut Ctx) {
    cpu_uppercut(c);
}

/// Condition: C = the opponent at most 40h up.
pub fn cpu_cond_opp_low_air(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_8FC0, 0xFFB3_4EC0) {
        return;
    }
    c.cmp(c.a[0], 0x40);
    let hi = c.cc(crate::ctx::Cc::Hi);
    c.setc(!hi);
}

/// Try an uppercut, else run in to 40h and kick close.
pub fn cpu_vs_605(c: &mut Ctx) {
    if c.call(cpu_try_uppercut, 0xFFB3_0420) {
        return;
    }
    cpu_run_close_kick(c);
}

pub fn cpu_run_close_kick(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0x40);
    pcall(c, 0xFFB3_0460, 0xFFB2_2A40);
}

pub fn cpu_run_close_kick_2(c: &mut Ctx) {
    cpu_close_kick(c);
}

/// Wait (30h) for the opponent's 2xx action from 70h away, then block.
pub fn cpu_ans_wait_block(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB2_9920);
    c.a[10] = c.movi(0x30);
    pcall(c, 0xFFB3_6B30, 0xFFB2_4FE0);
}

pub fn cpu_ans_wait_block_2(c: &mut Ctx) {
    cpu_block_now(c);
}

/// Condition: C = the opponent in a 2xx action at 70h or more.
pub fn cpu_cond_opp_special_far(c: &mut Ctx) {
    if c.call(opp_action_2xx, 0xFFB2_9940) {
        return;
    }
    if !c.c() {
        return c.setc(true);
    }
    if c.call(super::obj::x_distance, 0xFFB2_9980) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    let lo = c.c();
    c.setc(lo);
}

/// C = the opponent's action is 2xx.
pub fn opp_action_2xx(c: &mut Ctx) {
    if c.call(super::misc::opp_action_stub, 0xFFB3_7710) {
        return;
    }
    c.a[1] = c.srl(c.a[1], 8);
    c.a[1] = c.sll(c.a[1], 8);
    c.cmp(c.a[1], 0x200);
    let eq = c.z();
    c.setc(eq);
}

/// Action 610h: from 70h on run in (cpu_run_in_40); closer walk in to
/// 40h, then a grounded opponent is closed in on, one under 10h up
/// uppercut, else the air approach.
pub fn cpu_vs_610(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB3_4A50) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if !c.c() {
        return cpu_run_in_40(c);
    }
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0x40);
    pcall(c, 0xFFB3_4AE0, 0xFFB2_2890);
}

pub fn cpu_vs_610_walked(c: &mut Ctx) {
    if c.call(super::obj::opp_grounded_jmp, 0xFFB3_4B70) {
        return;
    }
    if !c.c() {
        return cpu_close(c);
    }
    if super::call_ptr(c, 0xFF9B_8FC0, 0xFFB3_4BC0) {
        return;
    }
    c.cmp(c.a[0], 0x10);
    if c.c() {
        return cpu_uppercut(c);
    }
    super::jump_ptr(c, CPU_AIR_APPROACH);
}

/// By the answer chance: beyond D0h a projectile, else jump-kick in.
pub fn cpu_vs_611_62d(c: &mut Ctx) {
    c.push(0xFFB3_4120);
    cpu_answer_maybe(c);
}

pub fn cpu_vs_611_62d_go(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_4150) {
        return;
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_projectile(c);
    }
    cpu_jump_kick_in_call(c);
}

/// A dash (213h): blocked if it hit before or by the answer chance.
pub fn cpu_vs_bflk_dash(c: &mut Ctx) {
    c.a[1] = c.movi(0x213);
    if c.call(super::misc::hit_repeats, 0xFFB3_0530) {
        return;
    }
    c.a[3] = c.mov(c.a[3]);
    if !c.z() {
        return cpu_block_now(c);
    }
    if c.call(cpu_answer_chance, 0xFFB3_05A0) {
        return;
    }
    if c.c() {
        return cpu_block_now(c);
    }
    cpu_react_resume(c);
}

/// Move 1Ah (move_dispatch_1), then run in.
pub fn cpu_move_1_1a(c: &mut Ctx) {
    c.a[0] = c.movi(0x1A);
    pcall(c, 0xFFB3_2410, 0xFFAB_F7E0);
}

pub fn cpu_move_1_1a_done(c: &mut Ctx) {
    cpu_run_in_40(c);
}

pub fn cpu_vs_liukang_ffhk(c: &mut Ctx) {
    c.push(0xFFB3_6AA0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_shang_bbf(c: &mut Ctx) {
    c.push(0xFFB3_0660);
    cpu_answer_pick(c);
}

pub fn cpu_vs_square_wave(c: &mut Ctx) {
    c.push(0xFFB3_6650);
    cpu_answer_pick(c);
}

pub fn cpu_vs_scorpion_dbhp(c: &mut Ctx) {
    c.push(0xFFB3_65D0);
    cpu_answer_pick(c);
}

/// Try a sweep, else crouch.
pub fn cpu_ans_sweep_then(c: &mut Ctx) {
    if c.call(cpu_try_sweep, 0xFFB3_06C0) {
        return;
    }
    cpu_crouch_reset(c);
}

/// The process stack reset, then crouch (crouch_begin).
pub fn cpu_crouch_reset(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_2200, 0xFFB3_2EA0) {
        return;
    }
    pcall(c, 0xFFB3_2EA0, 0xFF82_04B0);
}

/// Air callback: within 90h the jump becomes an up kick (both returns
/// dropped, the process stack reset).
pub fn air_cb_cpu_up_kick(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_6480) {
        return;
    }
    c.cmp(c.a[3], 0x90);
    if c.cc(crate::ctx::Cc::Hi) {
        return;
    }
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    if c.call(super::misc::proc_stack_reset_jmp, 0xFFB2_6510) {
        return;
    }
    super::jump_ptr(c, 0xFFAC_A970);
}

pub fn cpu_jump_kick_in(c: &mut Ctx) {
    c.a[6] = c.movi(0xFFB2_6330);
    super::jump_ptr(c, 0xFFB2_40E0);
}

/// Condition: C = the opponent moving down (y speed > 0).
pub fn cpu_vs_square_wave_cond(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x140, 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x60, 1);
    let up = !c.cc(crate::ctx::Cc::P);
    c.setc(!up);
}

/// Wait (30h) for the projectile to pass, block, wait (50h) more, then
/// neutral.
pub fn cpu_block_after_proj(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_3060);
    c.a[10] = c.movi(0x30);
    pcall(c, 0xFFB2_8A00, 0xFFB2_5120);
}

pub fn cpu_block_after_proj_2(c: &mut Ctx) {
    pcall(c, 0xFFB2_8A70, 0xFFAC_A170);
}

pub fn cpu_block_after_proj_3(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_3060);
    c.a[10] = c.movi(0x50);
    pcall(c, 0xFFB2_8B30, 0xFFB2_5340);
}

pub fn cpu_block_after_proj_4(c: &mut Ctx) {
    cpu_to_neutral(c);
}

/// A stunning move: by chance FFB39AF0 answer: beyond A0h a
/// projectile, under 80h a sweep, else back off (40h) until beyond A0h
/// and throw one.
pub fn cpu_vs_stun_move(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB3_9AF0);
    if c.call(super::misc::cpu_chance, 0xFFB3_8400) {
        return;
    }
    if !c.c() {
        return cpu_react_resume(c);
    }
    if c.call(x_distance_stub, 0xFFB3_8440) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_projectile_go(c);
    }
    c.cmp(c.a[3], 0x80);
    if c.c() {
        return cpu_sweep(c);
    }
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0xFFB3_85A0);
    pcall(c, 0xFFB3_8510, 0xFFB2_4A00);
}

pub fn cpu_vs_stun_move_2(c: &mut Ctx) {
    cpu_projectile_go(c);
}

/// Condition: C = beyond A0h.
pub fn cpu_cond_beyond_a0(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB3_85C0) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    let hi = c.cc(crate::ctx::Cc::Hi);
    c.setc(hi);
}

/// Under 90h block; else by the answer chance a projectile, or FFB35BE0.
pub fn cpu_vs_kano_dfhp_ans(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB3_8E90) {
        return;
    }
    c.cmp(c.a[3], 0x90);
    if c.c() {
        return cpu_block_now(c);
    }
    if c.call(cpu_answer_chance, 0xFFB3_8EF0) {
        return;
    }
    if c.c() {
        return cpu_projectile(c);
    }
    super::jump_ptr(c, 0xFFB3_5BE0);
}

/// Within FCh wait (40h) to face and turn; beyond wait for the opponent
/// coming down, then beyond 50h a projectile, else wait for it rising
/// and uppercut (near a wall) or HK.
pub fn cpu_vs_square_wave_ans(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB3_66B0) {
        return;
    }
    c.cmp(c.a[3], 0xFC);
    if c.cc(crate::ctx::Cc::Hi) {
        c.a[10] = c.movi(0x40);
        c.a[11] = c.movi(0xFFB2_9120);
        return pcall(c, 0xFFB3_6860, 0xFFB2_4FE0);
    }
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0xFFB2_90D0);
    pcall(c, 0xFFB3_6730, 0xFFB2_4FE0);
}

pub fn cpu_vs_square_wave_ans_2(c: &mut Ctx) {
    pcall(c, 0xFFB3_67A0, 0xFFB2_7BB0);
}

pub fn cpu_vs_square_wave_ans_3(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB3_68F0) {
        return;
    }
    c.cmp(c.a[3], 0x50);
    if !c.c() {
        return cpu_projectile(c);
    }
    c.a[11] = c.movi(0xFFB2_92C0);
    c.a[10] = c.movi(0x40);
    pcall(c, 0xFFB3_6990, 0xFFB2_4FE0);
}

pub fn cpu_vs_square_wave_ans_4(c: &mut Ctx) {
    if c.call(super::misc::nearest_edge, 0xFFB3_6A20) {
        return;
    }
    c.cmp(c.a[5], 0x50);
    if c.c() {
        return cpu_uppercut(c);
    }
    cpu_hk(c);
}

/// Within 70h crouch and wait out the attack (block if turned away);
/// else wait (40h) for the opponent's attack, then neutral.
pub fn cpu_vs_rising_kick_ans(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_5BB0) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.c() {
        return pcall(c, 0xFFB3_5CC0, 0xFF82_04B0);
    }
    cpu_wait_opp_attack(c);
}

pub fn cpu_wait_opp_attack(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB2_95B0);
    c.a[10] = c.movi(0x40);
    pcall(c, 0xFFB3_5C30, 0xFFB2_5120);
}

pub fn cpu_wait_opp_attack_2(c: &mut Ctx) {
    cpu_to_neutral(c);
}

pub fn cpu_crouch_wait(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFB3_5D80);
}

pub fn cpu_crouch_wait_slept(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB3_5DB0) {
        return;
    }
    if !c.c() {
        return pcall(c, 0xFFB3_5E10, 0xFFAC_A450);
    }
    if c.call(opp_attacking, 0xFFB3_5DE0) {
        return;
    }
    if !c.c() {
        return cpu_to_neutral(c);
    }
    cpu_crouch_wait(c);
}

pub fn cpu_crouch_wait_turned(c: &mut Ctx) {
    c.a[10] = c.movi(0x80);
    pcall(c, 0xFFB3_5EA0, 0xFFB2_74D0);
}

pub fn cpu_crouch_wait_done(c: &mut Ctx) {
    cpu_to_neutral(c);
}

/// Reptile's dash: by chance FFB39A50 answer by character (inline
/// table after the call).
pub fn cpu_vs_reptile_bb_ff(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB3_9A50);
    if c.call(super::misc::cpu_chance, 0xFFB3_2620) {
        return;
    }
    if !c.c() {
        return cpu_react_resume(c);
    }
    c.push(0xFFB3_2660);
    char_jump_inline(c);
}

/// Under B0h run in and throw; beyond F0h special 2; else FFB328B0.
pub fn cpu_vs_reptile_bb_ff_ans(c: &mut Ctx) {
    if c.call(x_distance_stub, 0xFFB3_2B90) {
        return;
    }
    c.cmp(c.a[3], 0xB0);
    if c.c() {
        return cpu_run_close_throw(c);
    }
    if c.call(x_distance_stub, 0xFFB3_2BE0) {
        return;
    }
    c.cmp(c.a[3], 0xF0);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_special_2(c);
    }
    super::jump_ptr(c, 0xFFB3_28B0);
}

pub fn cpu_run_close_throw(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0x40);
    pcall(c, 0xFFB3_2C70, 0xFFB2_2A40);
}

pub fn cpu_run_close_throw_2(c: &mut Ctx) {
    cpu_close_throw(c);
}

/// Liu Kang's air fireball: high (over 18h) a projectile back, else
/// crouch under it.
pub fn cpu_vs_liukang_air_fireball(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_8FC0, 0xFFB3_2E10) {
        return;
    }
    c.cmp(c.a[0], 0x18);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_projectile_go(c);
    }
    cpu_proj_crouch(c);
}

/// Crouched: wait for the projectile, then (50h) for it to leave, then
/// stand.
pub fn cpu_crouch_reset_2(c: &mut Ctx) {
    pcall(c, 0xFFB3_2F10, 0xFFB3_30C0);
}

pub fn cpu_crouch_reset_3(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_3060);
    c.a[10] = c.movi(0x50);
    pcall(c, 0xFFB3_2FD0, 0xFFB2_5340);
}

pub fn cpu_crouch_reset_4(c: &mut Ctx) {
    cpu_stand_then_neutral(c);
}

pub fn cpu_vs_tele_upper(c: &mut Ctx) {
    c.push(0xFFB3_64C0);
    cpu_answer_pick(c);
}

/// 6 ticks in stance, then block.
pub fn cpu_ans_wait_block6(c: &mut Ctx) {
    c.a[10] = c.movi(6);
    pcall(c, 0xFFB3_6520, 0xFFB2_4DA0);
}

pub fn cpu_ans_wait_block6_2(c: &mut Ctx) {
    cpu_block_now(c);
}

pub fn cpu_vs_kano_dfhp(c: &mut Ctx) {
    c.push(0xFFB3_8E30);
    cpu_answer_pick(c);
}

/// Wait (50h) for the projectile to be out.
pub fn cpu_wait_proj_out(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_3060);
    c.a[10] = c.movi(0x50);
    cpu_wait_until_2(c);
}

pub fn cpu_vs_subzero_dfhp(c: &mut Ctx) {
    c.push(0xFFB3_1260);
    cpu_answer_pick(c);
}

const OPP_FINISHABLE: u32 = 0xFFB2_9520;
const FIN_WAIT_UNTIL: u32 = 0xFFB2_4FE0;

/// Finish him: Motaro and Kahn have their own (inline table), others
/// go on at cpu_finish_him_b.
pub fn cpu_finish_him(c: &mut Ctx) {
    c.push(0xFFB2_9CE0);
    super::animcmd::char_case_inline(c);
}

/// Finishers off or a CMOS count says so: the stage-less path; every
/// 0Ah-th (CMOS 2Bh): a real finisher pick; else 1/2 a chance of a stage
/// fatality on the stages that have one.
pub fn cpu_finish_him_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_21C0, 0);
    if !c.z() {
        return cpu_fatality_shared(c);
    }
    c.a[0] = c.movi(0x2B);
    c.a[2] = c.movk(0xA);
    if super::call_ptr(c, 0xFF9A_F580, 0xFFB2_9D90) {
        return;
    }
    if c.c() {
        return cpu_finisher_pick(c);
    }
    c.a[0] = c.movi(0x1F4);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB2_9E00) {
        return;
    }
    if !c.c() {
        return cpu_fatality_shared(c);
    }
    c.a[1] = c.ld(0x0106_2260, 0);
    if c.z() {
        return cpu_stage_fatality_try(c);
    }
    for k in [0xA, 7, 0xC] {
        c.cmp(c.a[1], k);
        if c.z() {
            return cpu_stage_fatality_try(c);
        }
    }
    cpu_fatality_shared(c);
}

/// Close in, wait for the opponent to be finishable, then a random move.
pub fn cpu_fatality_shared(c: &mut Ctx) {
    pcall(c, 0xFFB2_9EE0, 0xFFB2_AD00);
}

pub fn cpu_fatality_shared_b(c: &mut Ctx) {
    c.a[11] = c.movi(OPP_FINISHABLE);
    c.a[10] = c.movi(0x40);
    pcall(c, 0xFFB2_9FA0, FIN_WAIT_UNTIL);
}

pub fn cpu_fatality_shared_c(c: &mut Ctx) {
    if !c.c() {
        return cpu_finish_victory(c);
    }
    c.push(0xFFB2_A050);
    jump_random_inline(c);
}

/// Stance 10h frames, crouch, 8 frames, then an uppercut if the
/// opponent is still finishable.
pub fn cpu_crouch_upper(c: &mut Ctx) {
    c.a[10] = c.movi(0x10);
    pcall(c, 0xFFB2_A0E0, 0xFFB2_4DA0);
}

pub fn cpu_crouch_upper_b(c: &mut Ctx) {
    pcall(c, 0xFFB2_A150, 0xFF82_04B0);
}

pub fn cpu_crouch_upper_c(c: &mut Ctx) {
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFB2_A210);
}

pub fn cpu_crouch_upper_d(c: &mut Ctx) {
    if c.call(opp_finishable, 0xFFB2_A230) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFB3_A090);
    }
    cpu_uppercut(c);
}

pub fn cpu_stage_fatality_try(c: &mut Ctx) {
    pcall(c, 0xFFB2_A270, 0xFFB2_AD00);
}

pub fn cpu_stage_fatality_try_b(c: &mut Ctx) {
    c.a[11] = c.movi(OPP_FINISHABLE);
    c.a[10] = c.movi(0x40);
    pcall(c, 0xFFB2_A330, FIN_WAIT_UNTIL);
}

pub fn cpu_stage_fatality_try_c(c: &mut Ctx) {
    if !c.c() {
        return cpu_finish_victory(c);
    }
    super::jump_ptr(c, 0xFFA2_7F70);
}

/// Face, stance 40h frames, then a babality.
pub fn cpu_babality_try(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFB2_A420) || c.call(cpu_stance, 0xFFB2_A440) {
        return;
    }
    c.a[10] = c.movi(0x40);
    cpu_babality_tick(c);
}

fn cpu_babality_tick(c: &mut Ctx) {
    if c.call(anim_tick_stub, 0xFFB2_A480) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_A4D0);
}

pub fn cpu_babality_wait(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cpu_babality_tick(c);
    }
    super::jump_ptr(c, 0xFFAC_1550);
}

/// Into the character's friendship range, then the friendship.
pub fn cpu_friendship_try(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB2_B4C0);
    if super::call_ptr(c, 0xFF9B_3F50, 0xFFB2_A570) {
        return;
    }
    pcall(c, 0xFFB2_A570, 0xFFB2_AE20);
}

pub fn cpu_friendship_go(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA3_F5B0);
}

/// Into animality range, wait till finishable, the animality.
pub fn cpu_animality_try(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB2_B650);
    if super::call_ptr(c, 0xFF9B_3F50, 0xFFB2_A670) {
        return;
    }
    pcall(c, 0xFFB2_A670, 0xFFB2_AE20);
}

pub fn cpu_animality_try_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(OPP_FINISHABLE);
    pcall(c, 0xFFB2_A730, FIN_WAIT_UNTIL);
}

pub fn cpu_animality_try_c(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.z() {
        return cpu_finish_victory(c);
    }
    super::jump_ptr(c, 0xFFA2_C8D0);
}

/// Every C8h-th (CMOS 30h): babality or friendship by the seed's sign;
/// 1 in 20: animality; else one of the character's two fatalities, each
/// from its range (char_long FFB2B7D0: high word, low word).
pub fn cpu_finisher_pick(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    c.a[2] = c.movi(0xC8);
    if super::call_ptr(c, 0xFF9A_F580, 0xFFB2_A870) {
        return;
    }
    if c.c() {
        c.a[0] = c.ld(0x0105_B950, 1);
        if c.cc(crate::ctx::Cc::Mi) {
            return cpu_babality_try(c);
        }
        return cpu_friendship_try(c);
    }
    c.a[0] = c.movi(0x32);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB2_A920) {
        return;
    }
    if c.c() {
        return cpu_animality_try(c);
    }
    c.a[0] = c.movi(0xFFB2_B7D0);
    if super::call_ptr(c, 0xFF9B_3E60, 0xFFB2_A990) {
        return;
    }
    c.a[5] = c.ld(0x0105_B950, 1);
    if c.cc(crate::ctx::Cc::Mi) {
        c.a[0] = c.zext(c.a[0], 0);
        return pcall(c, 0xFFB2_AB80, 0xFFB2_AE20);
    }
    c.a[0] = c.srl(c.a[0], 0x10);
    pcall(c, 0xFFB2_A9E0, 0xFFB2_AE20);
}

pub fn cpu_fatality_b_wait(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(OPP_FINISHABLE);
    pcall(c, 0xFFB2_AAA0, FIN_WAIT_UNTIL);
}

pub fn cpu_fatality_b_go(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.z() {
        return cpu_finish_victory(c);
    }
    super::jump_ptr(c, 0xFF9F_86D0);
}

pub fn cpu_fatality_a_wait(c: &mut Ctx) {
    c.a[11] = c.movi(OPP_FINISHABLE);
    c.a[10] = c.movi(0x40);
    pcall(c, 0xFFB2_AC40, FIN_WAIT_UNTIL);
}

pub fn cpu_fatality_a_go(c: &mut Ctx) {
    if !c.c() {
        return cpu_finish_victory(c);
    }
    super::jump_ptr(c, 0xFF9F_8640);
}

/// Back from cpu_jump_at in cpu_finish_close_in: walk in.
pub fn cpu_finish_walk_in(c: &mut Ctx) {
    c.a[11] = c.movi(0x40);
    super::jump_ptr(c, 0xFFB2_2870);
}

/// A process-stack call: get to distance A0 (walk/jump in when farther,
/// back off when nearer), then return; the round over meanwhile: victory.
pub fn cpu_finisher_range(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[0]);
    if c.call(super::obj::x_distance, 0xFFB2_AE60) {
        return;
    }
    c.cmp(c.a[0], c.a[3]);
    if !c.c() {
        return cpu_finisher_back_off(c);
    }
    if c.call(super::obj::x_distance, 0xFFB2_AEE0) {
        return;
    }
    c.cmp(c.a[3], 0x100);
    if c.c() {
        return cpu_finisher_range_b(c);
    }
    pcall(c, 0xFFB2_AF10, 0xFFB2_4300);
}

pub fn cpu_finisher_range_b(c: &mut Ctx) {
    c.a[10] = c.movi(0xC0);
    pcall(c, 0xFFB2_AFA0, 0xFFB2_B070);
}

pub fn cpu_finisher_range_c(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.z() {
        return cpu_finish_victory(c);
    }
    super::pstk_ret(c, 0xFFB2_B060);
}

/// Walk forward (A10 frames at most) till within A11, turning if passed.
pub fn cpu_walk_till_facing(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFB2_B0A0) || super::call_ptr(c, 0xFFB2_8E60, 0xFFB2_B0C0) {
        return;
    }
    cpu_walk_till_facing_loop(c);
}

fn cpu_walk_till_facing_loop(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB2_B0F0) {
        return;
    }
    if !c.c() {
        return cpu_turn_around(c);
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_B160);
}

pub fn cpu_walk_till_facing_b(c: &mut Ctx) {
    if c.call(round_end_jump_jmp, 0xFFB2_B180)
        || c.call(anim_tick_stub, 0xFFB2_B1A0)
        || super::call_ptr(c, 0xFFB3_A180, 0xFFB2_B1C0)
    {
        return;
    }
    c.cmp(c.a[3], c.a[11]);
    if c.c() {
        return cpu_move_end(c);
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cpu_walk_till_facing_loop(c);
    }
    cpu_move_end(c);
}

/// Too close: back off (jump back when 100h or more off), till at A11.
pub fn cpu_finisher_back_off(c: &mut Ctx) {
    c.a[10] = c.movi(0x80);
    if c.call(super::misc::back_to_edge, 0xFFB2_B260) {
        return;
    }
    if c.c() {
        return cpu_finish_victory(c);
    }
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB2_B2A0) {
        return;
    }
    c.a[3] = c.sub(c.a[3], c.a[11]);
    c.a[3] = c.abs(c.a[3]);
    c.cmp(c.a[3], 0x100);
    if !c.c() {
        return pcall(c, 0xFFB2_B2F0, 0xFFB2_3F80);
    }
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFB2_B3A0) || super::call_ptr(c, 0xFFB2_8E20, 0xFFB2_B3C0) {
        return;
    }
    cpu_walk_back_tick(c);
}

fn cpu_walk_back_tick(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_B410);
}

pub fn cpu_walk_back_b(c: &mut Ctx) {
    if c.call(anim_tick_stub, 0xFFB2_B430) || super::call_ptr(c, 0xFFB3_A180, 0xFFB2_B450) {
        return;
    }
    c.cmp(c.a[3], c.a[11]);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_move_end(c);
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cpu_walk_back_tick(c);
    }
    let a12 = c.a[12];
    c.a[0] = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    cpu_finish_victory(c);
}

/// The process stack reset, then the victory pose.
pub fn cpu_finish_victory(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_2200, 0xFFB2_BB00) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_E460);
}

/// Air callback: within 70h of the opponent the jump becomes a jump kick
/// (the callback's returns dropped, the process stack reset).
pub fn cpu_air_kick_near(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB2_6350) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if !c.c() {
        return;
    }
    for _ in 0..3 {
        c.a[0] = c.pop();
    }
    if c.call(super::misc::proc_stack_reset_jmp, 0xFFB2_61C0) {
        return;
    }
    pcall(c, 0xFFB2_61C0, 0xFFAC_ADB0);
}

/// Answer (chance): within A0h one from the inline table, else a sweep.
pub fn cpu_vs_604(c: &mut Ctx) {
    if c.call(cpu_answer_chance, 0xFFB3_4410) {
        return;
    }
    if !c.c() {
        return cpu_react_resume(c);
    }
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB3_4450) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if !c.c() {
        return cpu_sweep_resume(c);
    }
    c.push(0xFFB3_44E0);
    jump_inline_table(c);
}

/// Each frame for A10 frames: the test A11; true (C): back to the
/// caller (cpu_return).
pub fn cpu_wait_return(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_5390);
}

pub fn cpu_wait_return_b(c: &mut Ctx) {
    c.push(c.a[10]);
    if super::call_ptr(c, c.a[11], 0xFFB2_53B0) {
        return;
    }
    c.a[10] = c.pop();
    if c.c() {
        return super::jump_ptr(c, 0xFFB3_A210);
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cpu_wait_return(c);
    }
    super::jump_ptr(c, 0xFFB3_A210);
}

pub fn cpu_vs_stryker_ffhk(c: &mut Ctx) {
    c.push(0xFFB3_6D70);
    cpu_answer_pick(c);
}

/// Run in for 10h frames, stop, turn, wait for the opponent to land, then
/// FFB23530.
pub fn cpu_vs_sheeva_du_ans(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_1CD0, 0xFFB3_58F0) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFB3_5920) {
        return;
    }
    c.a[10] = c.movi(0x10);
    sheeva_ans_sleep(c);
}

fn sheeva_ans_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB3_5990);
}

pub fn cpu_vs_sheeva_du_ans_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_1EC0, 0xFFB3_59C0) || c.call(anim_tick_stub, 0xFFB3_59E0) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return sheeva_ans_sleep(c);
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFB3_5A20) {
        return;
    }
    pcall(c, 0xFFB3_5A20, 0xFFB2_7BB0);
}

pub fn cpu_vs_sheeva_du_ans_c(c: &mut Ctx) {
    pcall(c, 0xFFB3_5A90, 0xFFB3_5F30);
}

pub fn cpu_vs_sheeva_du_ans_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_3530);
}

/// Answer (chance FFB39AF0): wait (50h) for the opponent to be above;
/// within 70h and skill over 4: uppercut, else FFB25E70.
pub fn cpu_vs_kunglao_du(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB3_9AF0);
    if super::call_ptr(c, 0xFFB2_6F00, 0xFFB3_5690) {
        return;
    }
    if !c.c() {
        return cpu_react_resume(c);
    }
    c.a[11] = c.movi(0xFFB2_93D0);
    c.a[10] = c.movi(0x50);
    pcall(c, 0xFFB3_5700, 0xFFB2_4FE0);
}

pub fn cpu_vs_kunglao_du_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB3_5790) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(crate::ctx::Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_5E70);
    }
    c.a[0] = skill_ld(c);
    c.cmp(c.a[0], 4);
    if c.cc(crate::ctx::Cc::Hi) {
        return cpu_uppercut(c);
    }
    super::jump_ptr(c, 0xFFB2_5E70);
}

/// Wait (10h) till facing, turn if not, stance 10h frames, high kick.
pub fn cpu_ans_wait_face(c: &mut Ctx) {
    c.a[10] = c.movi(0x10);
    c.a[11] = c.movi(0xFFB2_90D0);
    pcall(c, 0xFFB3_62D0, 0xFFB2_4FE0);
}

pub fn cpu_ans_wait_face_b(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB3_6370) {
        return;
    }
    if c.c() {
        return cpu_ans_wait_face_c(c);
    }
    pcall(c, 0xFFB3_6380, 0xFFB2_7BB0);
}

pub fn cpu_ans_wait_face_c(c: &mut Ctx) {
    c.a[10] = c.movi(0x10);
    pcall(c, 0xFFB3_6410, 0xFFB2_4DA0);
}

pub fn cpu_ans_wait_face_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_6700);
}

pub fn cpu_vs_jax_fflp(c: &mut Ctx) {
    c.a[1] = c.movi(0x112);
    super::jump_ptr(c, 0xFFB3_8900);
}

/// Skill 3 or less: walk in (C0h, to 70h) and try a sweep; then a
/// projectile, after 20h frames of stance unless within 46h.
pub fn cpu_vs_kunglao_fdfrn_ans(c: &mut Ctx) {
    c.a[0] = skill_ld(c);
    c.cmp(c.a[0], 3);
    if c.cc(crate::ctx::Cc::Hi) {
        return kunglao_fdfrn_proj(c);
    }
    c.a[10] = c.movi(0xC0);
    c.a[11] = c.movi(0x70);
    pcall(c, 0xFFB3_8C70, 0xFFB2_2890);
}

pub fn cpu_vs_kunglao_fdfrn_ans_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_8580, 0xFFB3_8D00) {
        return;
    }
    kunglao_fdfrn_proj(c);
}

fn kunglao_fdfrn_proj(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB3_8D20) {
        return;
    }
    c.cmp(c.a[3], 0x46);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_3B00);
    }
    c.a[10] = c.movi(0x20);
    pcall(c, 0xFFB3_8D80, 0xFFB2_4DA0);
}

pub fn cpu_vs_kunglao_fdfrn_ans_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_3B00);
}

/// Walk in (30h, to 48h), try an uppercut, else LP.
pub fn cpu_vs_612(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0x48);
    pcall(c, 0xFFB3_4050, 0xFFB2_2890);
}

pub fn cpu_vs_612_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_85D0, 0xFFB3_40E0) {
        return;
    }
    super::jump_ptr(c, 0xFFB2_6790);
}

/// Answer (chance FFB39AF0): beyond D0h a projectile, else block.
pub fn cpu_vs_stryker_bfhp(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB3_9AF0);
    if super::call_ptr(c, 0xFFB2_6F00, 0xFFB3_8310) {
        return;
    }
    if !c.c() {
        return cpu_react_resume(c);
    }
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB3_8350) {
        return;
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(crate::ctx::Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_3B30);
    }
    super::jump_ptr(c, 0xFFB2_8680);
}

/// The opponent's attack would hit: one of the inline answers.
pub fn cpu_vs_nightwolf_dfhp(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_9850, 0xFFB3_8F50) {
        return;
    }
    if !c.c() {
        return cpu_react_resume(c);
    }
    c.push(0xFFB3_8F80);
    cpu_answer_pick(c);
}

/// Try a sweep; wait (30h) for the projectile to pass, run in.
pub fn cpu_vs_subzero_dfhp_ans(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_8580, 0xFFB3_12C0) {
        return;
    }
    c.a[11] = c.movi(0xFFB3_3060);
    c.a[10] = c.movi(0x30);
    pcall(c, 0xFFB3_1310, 0xFFB2_5120);
}

pub fn cpu_vs_subzero_dfhp_ans_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_34D0);
}

fn xd(c: &mut Ctx, ret: u32) -> bool {
    super::call_ptr(c, 0xFFB3_A180, ret)
}

/// Within 80h FFB25FE0; skill 2 or more and beyond D0h a projectile;
/// else block.
pub fn cpu_vs_stryker_fblp_ans(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_3CC0, 0xFFB3_7820) {
        return;
    }
    let skilled = c.c();
    if xd(c, if skilled { 0xFFB3_78D0 } else { 0xFFB3_7850 }) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_5FE0);
    }
    if skilled {
        c.cmp(c.a[3], 0xD0);
        if c.cc(crate::ctx::Cc::Hi) {
            return super::jump_ptr(c, 0xFFB2_3B00);
        }
    }
    super::jump_ptr(c, 0xFFB2_8680);
}

pub fn cpu_vs_kano_dflp(c: &mut Ctx) {
    c.a[1] = c.movi(0x111);
    super::jump_ptr(c, 0xFFB3_8900);
}

/// Skill under 3 needs the chance (FFB39AF0); then the inline table.
pub fn cpu_vs_subzero_dblp(c: &mut Ctx) {
    c.a[0] = skill_ld(c);
    c.cmp(c.a[0], 3);
    if c.c() {
        c.a[0] = c.movi(0xFFB3_9AF0);
        if super::call_ptr(c, 0xFFB2_6F00, 0xFFB3_5040) {
            return;
        }
        if !c.c() {
            return cpu_react_resume(c);
        }
    }
    c.push(0xFFB3_5080);
    jump_inline_table(c);
}

fn chance_or_resume(c: &mut Ctx, table: u32, ret: u32) -> bool {
    c.a[0] = c.movi(table);
    if super::call_ptr(c, 0xFFB2_6F00, ret) {
        return true;
    }
    if !c.c() {
        cpu_react_resume(c);
        return true;
    }
    false
}

/// Chance (FFB39A50): within 70h run in, beyond F0h a projectile, else block.
pub fn cpu_vs_ermac_bdbhk(c: &mut Ctx) {
    if chance_or_resume(c, 0xFFB3_9A50, 0xFFB3_24F0) || xd(c, 0xFFB3_2530) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_34D0);
    }
    c.cmp(c.a[3], 0xF0);
    if c.cc(crate::ctx::Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_3B30);
    }
    super::jump_ptr(c, 0xFFB2_8680);
}

/// cpu_answer_maybe, then an uppercut, a sweep or a random answer.
pub fn cpu_vs_61c(c: &mut Ctx) {
    c.push(0xFFB3_3F60);
    super::jump_ptr(c, 0xFFB3_4F20);
}

pub fn cpu_vs_61c_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_85D0, 0xFFB3_3F80) || super::call_ptr(c, 0xFFB2_8580, 0xFFB3_3FA0) {
        return;
    }
    c.push(0xFFB3_3FC0);
    jump_random_inline(c);
}

/// Chance (FFB39A50): within 70h run in, else hold the range.
pub fn cpu_vs_csubzero_dblk(c: &mut Ctx) {
    if chance_or_resume(c, 0xFFB3_9A50, 0xFFB3_16E0) || xd(c, 0xFFB3_1720) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_34D0);
    }
    super::jump_ptr(c, 0xFFB2_1E50);
}

pub fn cpu_ans_near_80(c: &mut Ctx) {
    if xd(c, 0xFFB3_0760) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_5FE0);
    }
    super::jump_ptr(c, 0xFFB2_6250);
}

pub fn cpu_vs_jax_ffbb(c: &mut Ctx) {
    c.push(0xFFB3_17A0);
    cpu_answer_pick(c);
}

/// Answer chance: beyond 56h run in, else a close kick.
pub fn cpu_vs_jax_ffhklk_end(c: &mut Ctx) {
    if c.call(cpu_answer_chance, 0xFFB3_3EA0) {
        return;
    }
    if !c.c() {
        return cpu_react_resume(c);
    }
    if xd(c, 0xFFB3_3EE0) {
        return;
    }
    c.cmp(c.a[3], 0x56);
    if c.cc(crate::ctx::Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_34D0);
    }
    super::jump_ptr(c, 0xFFB2_5DA0);
}

pub fn cpu_vs_stryker_fblp(c: &mut Ctx) {
    c.push(0xFFB3_77C0);
    cpu_answer_pick(c);
}

/// Against Reptile's slow ball: beyond F0h run to D0h then FFB26250;
/// under B0h FFB32C30; beyond E0h FFB26250; else face and block it.
pub fn cpu_vs_reptile_bb_ff_any(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB3_2810) {
        return;
    }
    c.cmp(c.a[3], 0xF0);
    if c.cc(crate::ctx::Cc::Hi) {
        c.a[10] = c.movi(0x40);
        c.a[11] = c.movi(0xD0);
        return pcall(c, 0xFFB3_2AE0, 0xFFB2_2A40);
    }
    c.cmp(c.a[3], 0xB0);
    if c.c() {
        return super::jump_ptr(c, 0xFFB3_2C30);
    }
    c.cmp(c.a[3], 0xE0);
    if c.cc(crate::ctx::Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_6250);
    }
    cpu_block_proj(c);
}

/// Face, block, wait for the projectile, then up to 50h frames till it
/// is out (cpu_proj_out_check).
pub fn cpu_block_proj(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFB3_28E0) {
        return;
    }
    pcall(c, 0xFFB3_28E0, 0xFFAC_A170);
}

pub fn cpu_block_proj_b(c: &mut Ctx) {
    pcall(c, 0xFFB3_2950, 0xFFB3_30C0);
}

pub fn cpu_block_proj_c(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_3060);
    c.a[10] = c.movi(0x50);
    pcall(c, 0xFFB3_2A10, 0xFFB2_5340);
}

pub fn cpu_block_proj_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

pub fn cpu_vs_reptile_bb_ff_any_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_6250);
}

/// Crouch, then 40h frames of cpu_react.
pub fn cpu_crouch_react(c: &mut Ctx) {
    pcall(c, 0xFFB3_6C20, 0xFF82_04B0);
}

pub fn cpu_crouch_react_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    crouch_react_sleep(c);
}

fn crouch_react_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB3_6D00);
}

pub fn cpu_crouch_react_c(c: &mut Ctx) {
    if c.call(cpu_react, 0xFFB3_6D20) {
        return;
    }
    cpu_crouch_react_d(c);
}

pub fn cpu_crouch_react_d(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return crouch_react_sleep(c);
    }
    super::jump_ptr(c, 0xFFB3_A090);
}

/// back_to_edge for the opponent.
pub fn opp_back_to_edge(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    if c.call(super::misc::back_to_edge, 0xFFB2_9A40) {
        return;
    }
    super::jump_ptr(c, 0xFFB2_98F0);
}

/// CPU wait condition: facing the opponent.
pub fn cpu_cond_facing(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9B_1650);
    if super::call_ptr(c, c.a[0], 0xFFB2_9AA0) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// CPU wait condition: the opponent rising (y velocity not negative)
/// within 50h above their ground.
pub fn cpu_cond_opp_rising(c: &mut Ctx) {
    c.a[7] = c.movi(0x50);
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[0] + 0x60, 1);
    if c.cc(crate::ctx::Cc::Mi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    c.a[2] = c.ld(c.a[13] + 0x170, 1);
    c.a[1] = c.ld(c.a[0] + 0xB0, 0);
    c.a[2] = c.ld(c.a[2] + 0x200, 0);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.cmp(c.a[2], c.a[7]);
    if c.cc(crate::ctx::Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// CPU vs a projectile mid-flight: its distance to the CPU against C0h
/// (90h unless the opponent's action is 12h/Eh/16h).
pub fn cpu_projectile_mid_cb(c: &mut Ctx) {
    if c.call(cpu_proj_geometry, 0xFFB3_39D0) {
        return;
    }
    c.a[5] = c.movi(0xC0);
    c.a[2] = c.ld(c.a[13] + 0x140, 1);
    c.a[2] = c.ld(c.a[2] + 0x1F0, 0);
    let mut keep = false;
    for k in [0x12, 0xE, 0x16] {
        c.cmp(c.a[2], k);
        if c.z() {
            keep = true;
            break;
        }
    }
    if !keep {
        c.a[5] = c.movi(0x90);
    }
    c.a[2] = c.ld(c.a[8] + 0x90, 0);
    c.a[3] = c.sub(c.a[3], c.a[2]);
    c.a[3] = c.abs(c.a[3]);
    c.cmp(c.a[3], c.a[5]);
    if c.cc(crate::ctx::Cc::Hi) {
        super::jump_ptr(c, 0xFFB2_9B20)
    } else {
        super::jump_ptr(c, 0xFFB2_9B40)
    }
}

/// Own projectile's x (A3) plus its frame's box offsets (A2, A4;
/// negated when flipped).
pub fn cpu_proj_geometry(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_35C0, 0xFFB3_3B90) {
        return;
    }
    c.a[7] = c.mov(c.a[0]);
    c.a[0] = c.ld(c.a[7] + 0x100, 1);
    c.a[5] = c.ld(c.a[7] + 0xC0, 1);
    c.a[3] = c.ld(c.a[5] + 0x90, 0);
    c.a[2] = c.ld(c.a[0], 0);
    c.a[4] = c.ld(c.a[0] + 0x20, 0);
    c.a[6] = c.ld(c.a[5] + 0xF0, 0);
    c.btst(c.a[6], 4);
    if !c.z() {
        c.a[2] = c.neg(c.a[2]);
        c.a[4] = c.neg(c.a[4]);
    }
    c.a[3] = c.add(c.a[3], c.a[2]);
    c.a[3] = c.add(c.a[3], c.a[4]);
}

/// CPU answers: CALLR cpu_answer_pick with the answer table after it.
pub fn cpu_vs_cyrax_ffhk(c: &mut Ctx) {
    c.push(0xFFB3_05E0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_liukang_fflp(c: &mut Ctx) {
    c.push(0xFFB3_0700);
    cpu_answer_pick(c);
}

pub fn cpu_vs_kunglao_bflp(c: &mut Ctx) {
    c.push(0xFFB3_07E0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_cyrax_bblk(c: &mut Ctx) {
    c.push(0xFFB3_08E0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_sektor_fdbhp(c: &mut Ctx) {
    c.push(0xFFB3_0940);
    cpu_answer_pick(c);
}

pub fn cpu_vs_sindel_air_dflk(c: &mut Ctx) {
    c.push(0xFFB3_0CA0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_stryker_dblp(c: &mut Ctx) {
    c.push(0xFFB3_1060);
    cpu_answer_pick(c);
}

pub fn cpu_vs_shang_fbblk(c: &mut Ctx) {
    c.push(0xFFB3_3CE0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_sheeva_du(c: &mut Ctx) {
    c.push(0xFFB3_5880);
    cpu_answer_pick(c);
}

pub fn cpu_vs_kunglao_ud_hk(c: &mut Ctx) {
    c.push(0xFFB3_5FC0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_cyrax_fdbl(c: &mut Ctx) {
    c.push(0xFFB3_6240);
    cpu_answer_pick(c);
}

pub fn cpu_vs_jump_attack(c: &mut Ctx) {
    c.push(0xFFB3_6DF0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_sheeva_bdbhk(c: &mut Ctx) {
    c.push(0xFFB3_8AF0);
    cpu_answer_pick(c);
}

pub fn cpu_vs_kunglao_fdfrn(c: &mut Ctx) {
    c.push(0xFFB3_8B90);
    cpu_answer_pick(c);
}

pub fn cpu_vs_110(c: &mut Ctx) {
    c.push(0xFFB3_9020);
    cpu_answer_pick(c);
}

/// CPU condition: the opponent is above its process's 200h height
/// (false when its y is negative).
pub fn cpu_cond_opp_above(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[0] + 0xB0, 0);
    if c.cc(crate::ctx::Cc::Mi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    c.a[1] = c.ld(c.a[1] + 0x200, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(crate::ctx::Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_9B40);
    }
    super::jump_ptr(c, 0xFFB2_9B20)
}

/// CPU condition: Sub-Zero's ice ball process (2050204h, by side) exists.
pub fn cpu_vs_subzero_dblp_cond(c: &mut Ctx) {
    c.a[0] = c.movi(0x0205_0204);
    if super::call_ptr(c, 0xFF9B_8320, 0xFFB3_55B0) {
        return;
    }
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if super::call_ptr(c, 0xFF96_A170, 0xFFB3_5600) {
        return;
    }
    if c.z() {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40)
}

/// CPU condition: not (opponent in action 20Ch within 70h).
pub fn cpu_vs_kunglao_ud_hk_cond(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_A0F0, 0xFFB3_6160) {
        return;
    }
    c.cmp(c.a[1], 0x20C);
    if !c.z() {
        return super::jump_ptr(c, 0xFFB2_9B40);
    }
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB3_61C0) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_9B40);
    }
    super::jump_ptr(c, 0xFFB2_9B20)
}

/// CPU vs Kabal's spin: by distance, run in (< D0h), jump kick (< F0h)
/// or the far projectile answer.
pub fn cpu_vs_kabal_bbbrn(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB3_13C0) {
        return;
    }
    c.cmp(c.a[3], 0xD0);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_3530);
    }
    c.cmp(c.a[3], 0xF0);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_6250);
    }
    super::jump_ptr(c, 0xFFB3_1D10)
}

/// CPU vs Kung Lao's hat: try a sweep, else block when within C0h.
pub fn cpu_vs_kunglao_bflp_ans(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_8580, 0xFFB3_0840) || super::call_ptr(c, 0xFFB3_A180, 0xFFB3_0860) {
        return;
    }
    c.cmp(c.a[3], 0xC0);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_89B0);
    }
    super::jump_ptr(c, 0xFFB3_3800)
}

/// Wait up to 40h frames for the opponent to land.
pub fn cpu_wait_opp_grounded(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF9B_1400);
    c.a[10] = c.movi(0x40);
    super::jump_ptr(c, 0xFFB2_5120);
}

/// opp_is_boss for the object A8.
pub fn a8_is_boss(c: &mut Ctx) {
    c.a[14] = c.mov(c.a[8]);
    super::jump_ptr(c, 0xFFB2_9200);
}

/// CPU vs Sub-Zero's ice ball: its own projectile if it has one (the
/// move from cpu_projectile_ids), then wait up to 80h frames for the
/// ball to be gone, then run in.
pub fn cpu_vs_subzero_dblp_ans(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB2_3D50);
    if super::call_ptr(c, 0xFFB3_A150, 0xFFB3_53F0) {
        return;
    }
    if c.cc(crate::ctx::Cc::Mi) {
        return cpu_vs_subzero_dblp_ans_b(c);
    }
    pcall(c, 0xFFB3_5400, 0xFFA9_C540);
}

pub fn cpu_vs_subzero_dblp_ans_b(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_5550);
    c.a[10] = c.movi(0x80);
    pcall(c, 0xFFB3_54C0, 0xFFB2_5120);
}

pub fn cpu_vs_subzero_dblp_ans_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_3530);
}

/// CPU vs Sektor's teleport punch: try a sweep; within E0h run in;
/// else wait for its projectile to leave, then up to 70h frames for
/// own projectile to get within 70h, then run in.
pub fn cpu_vs_sektor_fdbhp_ans(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_8580, 0xFFB3_09A0) || super::call_ptr(c, 0xFFB3_A180, 0xFFB3_09C0) {
        return;
    }
    c.cmp(c.a[3], 0xE0);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_34D0);
    }
    pcall(c, 0xFFB3_0A00, 0xFFB2_5280);
}

pub fn cpu_vs_sektor_fdbhp_ans_b(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_0B50);
    c.a[10] = c.movi(0x70);
    pcall(c, 0xFFB3_0AC0, 0xFFB2_4FE0);
}

pub fn cpu_vs_sektor_fdbhp_ans_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_34D0);
}

/// CPU vs Kung Lao's spin: wait up to 30h frames (cpu_vs_kunglao_ud_hk_cond),
/// then block if it is still action 20Ch, else neutral.
pub fn cpu_vs_kunglao_ud_hk_ans(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_6140);
    c.a[10] = c.movi(0x30);
    pcall(c, 0xFFB3_6050, 0xFFB2_4FE0);
}

pub fn cpu_vs_kunglao_ud_hk_ans_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_A0F0, 0xFFB3_60E0) {
        return;
    }
    c.cmp(c.a[1], 0x20C);
    if !c.z() {
        return super::jump_ptr(c, 0xFFB3_A090);
    }
    super::jump_ptr(c, 0xFFB2_8680)
}

/// CPU condition: own projectile (if any) within 70h.
pub fn cpu_vs_proj_dist(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_35C0, 0xFFB3_0B80) {
        return;
    }
    if c.z() {
        return super::jump_ptr(c, 0xFFB2_9B40);
    }
    c.a[1] = c.ld(c.a[0] + 0xC0, 1);
    c.a[1] = c.ld(c.a[1] + 0x90, 0);
    c.a[2] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.sub(c.a[1], c.a[2]);
    c.a[1] = c.abs(c.a[1]);
    c.cmp(c.a[1], 0x70);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_9B40);
    }
    super::jump_ptr(c, 0xFFB2_9B20)
}

/// By the answer chance: uppercut, sweep, beyond 90h a projectile.
pub fn cpu_vs_614(c: &mut Ctx) {
    c.push(0xFFB3_3D60);
    cpu_answer_maybe(c);
}

pub fn cpu_vs_614_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_85D0, 0xFFB3_3D80)
        || super::call_ptr(c, 0xFFB2_8580, 0xFFB3_3DA0)
        || super::call_ptr(c, 0xFFB3_A180, 0xFFB3_3DC0)
    {
        return;
    }
    c.cmp(c.a[3], 0x90);
    if c.cc(crate::ctx::Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_3B00);
    }
    super::jump_ptr(c, 0xFFB3_A090)
}

/// After Ermac's slam: by the answer chance, within A0h FFB344C0, else
/// run in.
pub fn cpu_vs_ermac_bdbhk_end(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_9A00, 0xFFB3_4360) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFB3_90F0);
    }
    if super::call_ptr(c, 0xFFB3_A180, 0xFFB3_43A0) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if c.c() {
        return super::jump_ptr(c, 0xFFB3_44C0);
    }
    super::jump_ptr(c, 0xFFB2_34D0)
}

pub fn cpu_vs_sheeva_bdbhk_ans(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_8530, 0xFFB3_8B50) {
        return;
    }
    super::jump_ptr(c, 0xFFB2_4040);
}

pub fn cpu_ans_block(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_8680);
}

pub fn cpu_ans_block_2(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_8680);
}

/// By the answer chance: uppercut, else high kick.
pub fn cpu_vs_tele_upper_rise(c: &mut Ctx) {
    c.push(0xFFB3_3E40);
    cpu_answer_maybe(c);
}

pub fn cpu_vs_tele_upper_rise_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_85D0, 0xFFB3_3E60) {
        return;
    }
    super::jump_ptr(c, 0xFFB2_6700);
}

/// Try a sweep; within B0h crouch (FFB31B70), else jump kick in.
pub fn cpu_ans_sweep_far(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_8580, 0xFFB3_10C0) || super::call_ptr(c, 0xFFB3_A180, 0xFFB3_10E0) {
        return;
    }
    c.cmp(c.a[3], 0xB0);
    if c.c() {
        return super::jump_ptr(c, 0xFFB3_1B70);
    }
    super::jump_ptr(c, 0xFFB2_6250)
}

/// Walk back up to A10 frames until the condition A11 holds (then
/// cpu_return); turn around when not facing, cornered within 50h.
pub fn cpu_walk_back_until(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFB2_4A30) || super::call_ptr(c, 0xFFB2_8E20, 0xFFB2_4A50) {
        return;
    }
    walk_back_step(c);
}

/// FFB24A50
fn walk_back_step(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1650, 0xFFB2_4A80) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFB2_7B00);
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB2_4AF0);
}

pub fn cpu_walk_back_until_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB3_A120, 0xFFB2_4B10)
        || super::call_ptr(c, 0xFFB2_BBF0, 0xFFB2_4B30)
        || super::call_ptr(c, 0xFFB2_8F30, 0xFFB2_4B50)
    {
        return;
    }
    c.cmp(c.a[5], 0x50);
    if c.c() {
        return super::jump_ptr(c, 0xFFB2_24C0);
    }
    c.push(c.a[10]);
    if super::call_ptr(c, c.a[11], 0xFFB2_4BB0) {
        return;
    }
    c.a[10] = c.pop();
    if c.c() {
        return super::jump_ptr(c, 0xFFB3_A210);
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return walk_back_step(c);
    }
    super::jump_ptr(c, 0xFFB3_A210)
}
