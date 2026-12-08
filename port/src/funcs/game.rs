//! Gameplay odds and ends: CPU answers, reactions, per-character moves, partners, menus.
//! (Drafted by tools/asm2rs.py from the disassembly, then checked with natcheck.)

#![allow(unused_imports)]
use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFA5_75F0, liukang_lk_hold_air),
    f!(0xFFA5_7CD0, liukang_lk_hold_air_b),
    f!(0xFFA5_8130, liukang_lk_hold_air_c),
    f!(0xFFA5_82C0, liukang_lk_hold_air_d),
    f!(0xFFA5_8490, liukang_lk_hold_air_e),
    f!(0xFFAB_9AF0, jax_throw),
    f!(0xFFAB_9BF0, jax_throw_b),
    f!(0xFFAB_9C40, jax_throw_c),
    f!(0xFFAB_9DB0, jax_throw_d),
    f!(0xFFAB_A0C0, jax_throw_e),
    f!(0xFFAB_A190, jax_throw_f),
    f!(0xFFAB_A210, jax_throw_g),
    f!(0xFFAB_A290, jax_throw_h),
    f!(0xFFAB_A410, jax_throw_i),
    f!(0xFFAB_A4C0, jax_throw_j),
    f!(0xFFAB_A5A0, jax_throw_k),
    f!(0xFFAC_4730, sonya_leg_grab),
    f!(0xFFAC_48B0, sonya_leg_grab_b),
    f!(0xFFAC_4930, sonya_leg_grab_c),
    f!(0xFFAC_4E50, sonya_leg_grab_d),
    f!(0xFFAC_4ED0, sonya_leg_grab_e),
    f!(0xFFAC_4FB0, sonya_leg_grab_f),
    f!(0xFFAC_50C0, sonya_leg_grab_g),
    f!(0xFFAC_51B0, sonya_leg_grab_h),
    f!(0xFFAC_5230, sonya_leg_grab_i),
    f!(0xFFB5_C5A0, partner_entry_proc),
    f!(0xFFAB_D520, jax_backbreaker),
    f!(0xFFAB_DB30, jax_backbreaker_b),
    f!(0xFFAB_DC60, jax_backbreaker_c),
    f!(0xFFAB_DF60, jax_backbreaker_d),
    f!(0xFFAB_E090, jax_backbreaker_e),
    f!(0xFFAB_E190, jax_backbreaker_f),
    f!(0xFFA7_2890, random_select_proc),
    f!(0xFFA7_2C20, random_select_proc_b),
    f!(0xFFA7_2C90, random_select_proc_c),
    f!(0xFFA7_3040, random_select_proc_d),
    f!(0xFFA7_32B0, random_select_proc_e),
    f!(0xFFA6_27A0, mode_confirm_2on2),
    f!(0xFFA6_2870, mode_confirm_2on2_b),
    f!(0xFFA6_2980, mode_confirm_2on2_c),
    f!(0xFFA6_29A0, mode_confirm_2on2_d),
    f!(0xFFA6_2FE0, mode_confirm_2on2_e),
    f!(0xFFA6_3060, mode_confirm_2on2_f),
    f!(0xFFA6_30C0, mode_confirm_2on2_g),
    f!(0xFFA6_3130, mode_confirm_2on2_h),
    f!(0xFFA8_26A0, tower_climb),
    f!(0xFFA8_2D20, tower_climb_b),
    f!(0xFFA8_2E40, tower_climb_c),
    f!(0xFFA8_2F50, tower_climb_d),
    f!(0xFFB5_D500, unref_level_arrive),
    f!(0xFFB5_D740, unref_level_arrive_b),
    f!(0xFFB5_D810, unref_level_arrive_c),
    f!(0xFFB5_DC70, unref_level_arrive_d),
    f!(0xFF81_11A0, unref_entered_tournament),
    f!(0xFF81_12D0, unref_entered_tournament_b),
    f!(0xFF81_14D0, unref_entered_tournament_c),
    f!(0xFFAB_BB10, cyrax_throw),
    f!(0xFFA5_A120, cyrax_bl_air),
    f!(0xFFA5_A2A0, cyrax_bl_air_b),
    f!(0xFFA5_A360, cyrax_bl_air_c),
    f!(0xFFA5_A780, cyrax_bl_air_d),
    f!(0xFF80_E900, partner_enter),
    f!(0xFFA9_DD80, mileena_sais),
    f!(0xFFA9_DEF0, mileena_sais_b),
    f!(0xFFA9_DF70, mileena_sais_c),
    f!(0xFFA9_E080, mileena_sais_d),
    f!(0xFFA9_E1E0, mileena_sais_e),
    f!(0xFFA9_E260, mileena_sais_f),
    f!(0xFFA9_E330, mileena_sais_g),
    f!(0xFFA9_E3B0, mileena_sais_h),
    f!(0xFFA5_F0F0, kano_cannonball),
    f!(0xFFA5_F380, kano_cannonball_b),
    f!(0xFFA5_F6F0, kano_cannonball_c),
    f!(0xFFAA_BFD0, cyrax_bomb_bounce),
    f!(0xFFAA_C040, cyrax_bomb_bounce_b),
    f!(0xFFAA_C250, cyrax_bomb_bounce_c),
    f!(0xFFAA_C2F0, cyrax_bomb_bounce_d),
    f!(0xFFAA_C510, cyrax_bomb_bounce_e),
    f!(0xFFB6_0030, partner_exit_right),
    f!(0xFFB6_0060, partner_exit_right_b),
    f!(0xFFB6_0120, partner_exit_right_c),
    f!(0xFFB6_02F0, partner_exit_right_d),
    f!(0xFFB9_49D0, unref_price_text),
    f!(0xFFB9_4DD0, unref_price_text_b),
    f!(0xFFAC_58C0, jax_lk_hold),
    f!(0xFFAC_59C0, jax_lk_hold_b),
    f!(0xFFAC_5A10, jax_lk_hold_c),
    f!(0xFFAC_5B20, jax_lk_hold_d),
    f!(0xFFAC_5DE0, jax_lk_hold_e),
    f!(0xFFAA_B6E0, cyrax_ff_hk),
    f!(0xFFAA_B710, cyrax_ff_hk_b),
    f!(0xFFAA_B7D0, cyrax_ff_hk_c),
    f!(0xFFAA_BBD0, cyrax_ff_hk_d),
    f!(0xFFB3_BE00, throw_praise),
    f!(0xFFB3_BE90, throw_praise_b),
    f!(0xFFB3_C090, throw_praise_c),
    f!(0xFFB3_C2D0, throw_praise_d),
    f!(0xFFAA_E5D0, unref_move3_08_proj_proc),
    f!(0xFFAA_E6F0, unref_move3_08_proj_proc_b),
    f!(0xFFAA_E7C0, unref_move3_08_proj_proc_c),
    f!(0xFFAA_E890, unref_move3_08_proj_proc_d),
    f!(0xFFAA_EAE0, unref_move3_08_proj_proc_e),
    f!(0xFFB2_DEA0, cpu_vs_jump_in),
    f!(0xFFAB_82E0, cyrax_air_throw),
    f!(0xFFAB_83E0, cyrax_air_throw_b),
    f!(0xFFAB_8460, cyrax_air_throw_c),
    f!(0xFFAA_D4E0, sindel_df_lk),
    f!(0xFFAA_D660, sindel_df_lk_b),
    f!(0xFFAA_D7F0, sindel_df_lk_c),
    f!(0xFFAA_D8A0, sindel_df_lk_d),
    f!(0xFFAA_D9A0, sindel_df_lk_proc),
    f!(0xFFAA_DAB0, sindel_df_lk_proc_b),
    f!(0xFFAA_DB20, sindel_df_lk_proc_c),
    f!(0xFFAA_DBB0, sindel_df_lk_proc_d),
    f!(0xFFAA_DC70, sindel_df_lk_proc_e),
    f!(0xFFAA_DDB0, sindel_df_lk_proc_f),
    f!(0xFFA7_4420, unref_winner_medal),
    f!(0xFFA0_05E0, scorpion_fat_b_anim),
    f!(0xFFA0_06C0, scorpion_fat_b_anim_b),
    f!(0xFFA0_09D0, scorpion_fat_b_anim_c),
    f!(0xFF82_7870, human_smoke_morph),
    f!(0xFF82_7960, human_smoke_morph_b),
    f!(0xFF82_7C20, human_smoke_morph_c),
    f!(0xFF82_7CC0, human_smoke_morph_d),
    f!(0xFF82_7D10, human_smoke_morph_e),
    f!(0xFFB2_EB10, cpu_air_default),
    f!(0xFFB2_EBC0, cpu_air_default_b),
    f!(0xFFB2_EBE0, cpu_air_default_c),
    f!(0xFFB2_ED80, cpu_air_default_d),
    f!(0xFFB2_EEC0, cpu_air_default_e),
    f!(0xFFB3_6E30, cpu_ans_121),
    f!(0xFFB3_7150, cpu_ans_121_b),
    f!(0xFF80_CCF0, unref_fight_list),
    f!(0xFF80_CE90, unref_fight_list_b),
    f!(0xFF80_CF00, unref_fight_list_c),
    f!(0xFF80_CFC0, unref_fight_list_d),
    f!(0xFF80_D090, unref_fight_list_e),
    f!(0xFFA0_0230, reptile_fat_a_parts),
    f!(0xFFA9_E430, mileena_sais_proc2),
    f!(0xFFA9_E470, mileena_sais_proc2_b),
    f!(0xFFA9_E6D0, mileena_sais_proc2_c),
    f!(0xFFA9_E7D0, mileena_sais_proc2_d),
    f!(0xFF95_BC40, unref_portal_block_zoom),
    f!(0xFF9F_F850, reptile_fat_a_body),
    f!(0xFF9F_FBA0, reptile_fat_a_body_b),
    f!(0xFFAA_E0D0, sindel_df_lk_window),
    f!(0xFFAA_E1B0, sindel_df_lk_window_b),
    f!(0xFFAA_E1F0, sindel_df_lk_window_c),
    f!(0xFFA6_9410, team_select),
    f!(0xFFA0_0A00, reptile_fat_anim),
    f!(0xFFA0_0AE0, reptile_fat_anim_b),
    f!(0xFFA0_0D40, reptile_fat_anim_c),
    f!(0xFFAB_B210, subzero_throw),
    f!(0xFFAB_B2B0, subzero_throw_b),
    f!(0xFFAB_B300, subzero_throw_c),
    f!(0xFFAB_B380, subzero_throw_d),
    f!(0xFFAB_B450, subzero_throw_e),
    f!(0xFFAB_B4F0, subzero_throw_f),
    f!(0xFFAB_B570, subzero_throw_g),
    f!(0xFFAB_7AA0, smoke_throw),
    f!(0xFFAB_7B50, smoke_throw_b),
    f!(0xFFAB_7BA0, smoke_throw_c),
    f!(0xFFAB_7C40, smoke_throw_d),
    f!(0xFFAB_7CE0, smoke_throw_e),
    f!(0xFFAB_7DD0, smoke_throw_f),
    f!(0xFFAD_3A40, unref_realm_spawner_proc),
    f!(0xFFAD_3C30, unref_realm_spawner_proc_b),
    f!(0xFFAD_3CE0, unref_realm_spawner_proc_c),
    f!(0xFFAD_3D90, unref_realm_spawner_proc_d),
    f!(0xFFAB_7E00, kano_throw),
    f!(0xFFAB_7EA0, kano_throw_b),
    f!(0xFFAB_7EF0, kano_throw_c),
    f!(0xFFAB_7F90, kano_throw_d),
    f!(0xFFAB_8060, kano_throw_e),
    f!(0xFFAB_80E0, kano_throw_f),
    f!(0xFFAC_5250, sonya_leg_grab_victim),
    f!(0xFFAC_55C0, sonya_leg_grab_victim_b),
    f!(0xFFAB_C380, sektor_throw),
    f!(0xFFAB_C460, sektor_throw_b),
    f!(0xFFAB_C4E0, sektor_throw_c),
    f!(0xFFAB_C5A0, sektor_throw_d),
    f!(0xFF9A_8A40, randper_proc),
    f!(0xFF9A_8A90, randper_proc_b),
    f!(0xFF9A_8C40, randper_proc_c),
    f!(0xFFAB_87C0, scorpion_air_throw),
    f!(0xFFAB_8970, scorpion_air_throw_b),
    f!(0xFFAB_8AC0, scorpion_air_throw_c),
    f!(0xFF9B_EB00, unref_busorez_scene),
    f!(0xFF9B_EBC0, unref_busorez_scene_b),
    f!(0xFF9B_EC40, unref_busorez_scene_c),
    f!(0xFF9B_ED40, unref_busorez_scene_d),
    f!(0xFF9B_EDC0, unref_busorez_scene_e),
    f!(0xFF9B_EEC0, unref_busorez_scene_f),
    f!(0xFFAE_71B0, react_kombo_16),
    f!(0xFFAE_71E0, react_kombo_16_b),
    f!(0xFFAE_74F0, react_kombo_16_c),
    f!(0xFFAB_9180, liukang_throw),
    f!(0xFFAB_9220, liukang_throw_b),
    f!(0xFFAB_9270, liukang_throw_c),
    f!(0xFFAB_9310, liukang_throw_d),
    f!(0xFFAB_93B0, liukang_throw_e),
    f!(0xFFAB_9430, liukang_throw_f),
    f!(0xFFAB_9810, sonya_throw),
    f!(0xFFAB_98B0, sonya_throw_b),
    f!(0xFFAB_9900, sonya_throw_c),
    f!(0xFFAB_99A0, sonya_throw_d),
    f!(0xFFAB_9A40, sonya_throw_e),
    f!(0xFFAB_9AC0, sonya_throw_f),
    f!(0xFFAB_B5A0, stryker_throw),
    f!(0xFFAB_B640, stryker_throw_b),
    f!(0xFFAB_B690, stryker_throw_c),
    f!(0xFFAB_B730, stryker_throw_d),
    f!(0xFFAB_B7D0, stryker_throw_e),
    f!(0xFFAB_B850, stryker_throw_f),
    f!(0xFFAB_C930, throw_leap_land),
    f!(0xFFAB_CCD0, throw_leap_land_b),
    f!(0xFF9A_8DB0, randper_pick),
    f!(0xFF9D_6270, cyrax_hk),
    f!(0xFFAA_DDC0, sindel_air_fb_floor),
    f!(0xFFAA_DF40, sindel_air_fb_floor_b),
    f!(0xFFAA_E0A0, sindel_air_fb_floor_c),
    f!(0xFFAB_8B20, kano_air_throw),
    f!(0xFFAB_8C20, kano_air_throw_b),
    f!(0xFFAB_8CA0, kano_air_throw_c),
    f!(0xFFAB_8D40, kano_air_throw_d),
    f!(0xFFAB_8E40, kano_air_throw_e),
    f!(0xFFAE_1FC0, unref_belltower_fly_up),
    f!(0xFFA0_5D80, smoke_fat_a_fall),
    f!(0xFFA0_5DA0, smoke_fat_a_fall_b),
    f!(0xFFA0_5DF0, smoke_fat_a_fall_c),
    f!(0xFFAB_74F0, kunglao_throw),
    f!(0xFFAB_7590, kunglao_throw_b),
    f!(0xFFAB_7650, kunglao_throw_c),
    f!(0xFFAB_7790, kunglao_throw_d),
    f!(0xFF80_8EE0, random_select_2on2),
    f!(0xFF80_8FF0, random_select_2on2_b),
    f!(0xFFAD_E410, react_kombo_19),
    f!(0xFFAD_E730, react_kombo_19_b),
    f!(0xFFB4_C060, proj_hit_shake),
    f!(0xFFB4_C350, proj_hit_shake_b),
    f!(0xFF81_24D0, time_is_up),
    f!(0xFF81_2740, time_is_up_b),
    f!(0xFF81_2790, time_is_up_c),
    f!(0xFFAB_77C0, smoke_air_throw),
    f!(0xFFAB_78F0, smoke_air_throw_b),
    f!(0xFFAB_7940, smoke_air_throw_c),
    f!(0xFFAB_79E0, smoke_air_throw_d),
    f!(0xFFAB_7A80, smoke_air_throw_e),
    f!(0xFFAE_6200, react_kombo_12),
    f!(0xFFAE_6430, react_kombo_12_b),
    f!(0xFFAE_64C0, react_kombo_12_c),
    f!(0xFFAE_6E20, react_kombo_15),
    f!(0xFFAE_7100, react_kombo_15_b),
    f!(0xFFAB_8E70, kano_air_throw_fly),
    f!(0xFFAB_8F80, kano_air_throw_fly_b),
    f!(0xFFAB_9150, kano_air_throw_fly_c),
    f!(0xFFB8_63E0, unref_ejb_cast_smoke),
    f!(0xFFB8_6400, unref_ejb_cast_smoke_b),
    f!(0xFFB8_6590, unref_ejb_cast_smoke_c),
    f!(0xFFB8_6600, unref_ejb_cast_smoke_d),
    f!(0xFFB8_6670, unref_ejb_cast_smoke_e),
    f!(0xFFB8_66E0, unref_ejb_cast_smoke_f),
    f!(0xFF80_AD00, team_next_p1),
    f!(0xFF80_AD90, team_next_p1_b),
    f!(0xFF80_AED0, team_next_p1_c),
    f!(0xFF80_AF40, team_next_p1_d),
    f!(0xFFA0_59C0, smoke_fat_a_piece),
    f!(0xFFA0_5BE0, smoke_fat_a_piece_b),
    f!(0xFFA0_5C30, smoke_fat_a_piece_c),
    f!(0xFFA0_5C80, smoke_fat_a_piece_d),
    f!(0xFFAD_E750, react_kombo_17),
    f!(0xFFAD_D2D0, react_crouch_lp),
    f!(0xFFAD_D550, react_crouch_lp_b),
    f!(0xFFAD_D7E0, react_crouch_hk),
    f!(0xFFAD_DA60, react_crouch_hk_b),
    f!(0xFFAD_DB10, react_crouch_lk),
    f!(0xFFAD_DD90, react_crouch_lk_b),
    f!(0xFFAE_A780, react_roundhouse),
    f!(0xFFAE_AA30, react_roundhouse_b),
    f!(0xFFB9_47B0, custom_msg_read),
    f!(0xFFAB_B880, sindel_throw),
    f!(0xFFAB_B960, sindel_throw_b),
    f!(0xFFAB_B9B0, sindel_throw_c),
    f!(0xFFAB_BA30, sindel_throw_d),
    f!(0xFFAB_BAD0, sindel_throw_e),
    f!(0xFFA5_7360, liukang_lk_hold),
    f!(0xFFA5_75C0, liukang_lk_hold_b),
    f!(0xFF82_28A0, run_tap_count),
    f!(0xFF82_2A10, run_tap_count_b),
    f!(0xFF82_2B20, run_tap_count_c),
    f!(0xFFAD_E180, react_cyrax_bomb),
    f!(0xFFAD_E3F0, react_cyrax_bomb_b),
    f!(0xFFB2_F250, cpu_air_sheeva),
    f!(0xFFB2_F310, cpu_air_sheeva_b),
    f!(0xFF80_C780, endurance_partner_in),
    f!(0xFF80_C920, endurance_partner_in_b),
    f!(0xFF80_C990, endurance_partner_in_c),
    f!(0xFF82_0C10, human_crouch_hk),
    f!(0xFF95_8330, unref_portal_spark),
    f!(0xFF95_84E0, unref_portal_spark_b),
    f!(0xFFAE_F8E0, block_boss),
    f!(0xFFAE_FAD0, block_boss_b),
    f!(0xFFAA_BCF0, cyrax_bomb_aim),
    f!(0xFFAA_BD10, cyrax_bomb_aim_b),
    f!(0xFFAA_BEA0, cyrax_bomb_aim_c),
    f!(0xFFAA_BEF0, cyrax_bomb_aim_d),
    f!(0xFFB3_0170, cpu_vs_jump_kicked_mileena),
    f!(0xFFB3_0200, cpu_vs_jump_kicked_mileena_b),
    f!(0xFF80_A970, team_round_first),
    f!(0xFF80_AAB0, team_round_first_b),
    f!(0xFF80_AB20, team_round_first_c),
    f!(0xFFB2_FB70, cpu_air_subzero),
    f!(0xFFB2_FBF0, cpu_air_subzero_b),
    f!(0xFFB0_1790, fighter_obj_at),
    f!(0xFFAB_A5D0, jax_throw_slam),
    f!(0xFFB9_45F0, custom_msg_count),
    f!(0xFFB6_8C40, unref_streaks_screen),
    f!(0xFFB6_8DE0, unref_streaks_screen_b),
    f!(0xFF9A_34C0, hud_names_redraw),
    f!(0xFFB0_1470, two_on_two_title),
    f!(0xFFA8_5DF0, tower_pick_image),
    f!(0xFF80_8830, start_press_fight),
    f!(0xFFA6_3210, mode_side_controls),
    f!(0xFFAB_F1B0, air_throw_begin),
    f!(0xFFB2_87D0, cpu_crouch_block_now),
    f!(0xFFB2_8900, cpu_crouch_block_now_b),
    f!(0xFFB2_8990, cpu_crouch_block_now_c),
    f!(0xFFB5_0E30, piece_land_vanish),
    f!(0xFFB5_0FD0, piece_land_vanish_b),
    f!(0xFFAE_BD80, react_knock_shake),
    f!(0xFFAE_BF80, react_knock_shake_b),
    f!(0xFF96_C050, fade_in_proc),
    f!(0xFF96_C150, fade_in_proc_b),
    f!(0xFFB9_3E40, custom_msg_line),
    f!(0xFFB9_3FB0, custom_msg_line_b),
    f!(0xFFB1_C1D0, cpu_far_ahead),
    f!(0xFFB3_0CE0, cpu_vs_sindel_air_dflk_ans),
    f!(0xFFB3_0E20, cpu_vs_sindel_air_dflk_ans_b),
    f!(0xFFB3_0EA0, cpu_vs_sindel_air_dflk_ans_c),
    f!(0xFFB3_0F50, cpu_vs_sindel_air_dflk_ans_d),
    f!(0xFFB3_1020, cpu_vs_sindel_air_dflk_ans_e),
    f!(0xFFAA_82F0, liukang_air_fireball),
    f!(0xFFAA_8440, liukang_air_fireball_b),
    f!(0xFFAD_D600, react_crouch_lp_knock),
    f!(0xFFAD_D7C0, react_crouch_lp_knock_b),
    f!(0xFFB2_4820, cpu_walk_turn),
    f!(0xFFB2_4910, cpu_walk_turn_b),
    f!(0xFFB2_4970, cpu_walk_turn_c),
    f!(0xFFB3_80C0, cpu_vs_sweep),
    f!(0xFFB3_8240, cpu_vs_sweep_b),
    f!(0xFFAB_8110, kano_throw_victim),
    f!(0xFFAB_8210, kano_throw_victim_b),
    f!(0xFFAB_A780, jax_throw_hits),
    f!(0xFFAB_A7B0, jax_throw_hits_b),
    f!(0xFFB2_F820, cpu_cond_opp_low_falling),
    f!(0xFFB4_5090, misc_explode),
    f!(0xFFB4_5240, misc_explode_b),
    f!(0xFF80_B070, team_round_timeout),
    f!(0xFF80_B130, team_round_timeout_b),
    f!(0xFF80_B1C0, team_round_timeout_c),
    f!(0xFF9C_0FD0, unref_screen_blank),
    f!(0xFF9C_11C0, unref_screen_blank_b),
    f!(0xFF9C_12D0, unref_screen_blank_c),
    f!(0xFFBB_8330, adj1_text_ptr),
    f!(0xFF9D_5D10, cyrax_lp),
    f!(0xFFAE_F740, block_uppercut),
    f!(0xFFAA_E440, unref_move3_08_proj),
    f!(0xFFAA_E530, unref_move3_08_proj_b),
    f!(0xFFB3_48E0, cpu_vs_bombed),
    f!(0xFFB3_49D0, cpu_vs_bombed_b),
    f!(0xFFAB_D380, subzero_throw_victim),
    f!(0xFFAB_D4A0, subzero_throw_victim_b),
    f!(0xFF80_CBE0, endurance_char_next),
    f!(0xFFAB_AE00, shang_throw),
    f!(0xFFAB_AEA0, shang_throw_b),
    f!(0xFFAB_AEF0, shang_throw_c),
    f!(0xFFB3_7A10, cpu_ans_crouch_block),
    f!(0xFFB3_7A80, cpu_ans_crouch_block_b),
    f!(0xFFB3_7B10, cpu_ans_crouch_block_c),
    f!(0xFF9A_D300, side_drop),
    f!(0xFF9A_D380, side_drop_b),
    f!(0xFFB9_20C0, unref_coin_meter_tick),
    f!(0xFFB9_20E0, unref_coin_meter_tick_b),
    f!(0xFFB3_0000, cpu_air_kano),
    f!(0xFFB3_00C0, cpu_air_kano_b),
    f!(0xFFB3_0150, cpu_air_kano_c),
    f!(0xFFB2_81F0, cpu_crouch_block),
    f!(0xFFB2_8260, cpu_crouch_block_b),
    f!(0xFFB2_82F0, cpu_crouch_block_c),
    f!(0xFFB2_0A60, cpu_level_long),
    f!(0xFFB2_0AD0, cpu_level_long_b),
    f!(0xFFB2_0B00, cpu_level_long_c),
    f!(0xFFB2_0B30, cpu_level_long_d),
    f!(0xFFB2_0B60, cpu_level_long_e),
    f!(0xFFB5_3D80, screen_flash),
    f!(0xFFB5_3E90, screen_flash_b),
    f!(0xFFAF_04A0, block_high_punch),
    f!(0xFFAE_D050, react_kano_df_lplk),
    f!(0xFFAE_D180, react_kano_df_lplk_b),
    f!(0xFFAA_C5A0, cyrax_aim_xvel),
    f!(0xFF95_81A0, unref_portal_block_start),
    f!(0xFFAF_0050, block_crouch_low),
    f!(0xFFAF_01A0, block_crouch_hk),
    f!(0xFFB2_8310, cpu_crouch_block_upper),
    f!(0xFFB2_8380, cpu_crouch_block_upper_b),
    f!(0xFFB2_8410, cpu_crouch_block_upper_c),
    f!(0xFF80_A7C0, team_round_second),
    f!(0xFF9F_F760, reptile_fat_obj_play),
    f!(0xFF9F_F820, reptile_fat_obj_play_b),
    f!(0xFF9A_DFC0, proc_clear_vars),
    f!(0xFFB5_F860, unref_victory_anim_d),
    f!(0xFFAB_E860, jax_backbreaker_opp_proc),
    f!(0xFFAB_E980, jax_backbreaker_opp_proc_b),
    f!(0xFFA5_C160, unref_move2_0b_air),
    f!(0xFFAD_1520, unref_realm_spawner),
    f!(0xFF9F_E2D0, scorpion_fat_b_victim),
    f!(0xFF9F_E3C0, scorpion_fat_b_victim_b),
    f!(0xFFA0_0020, reptile_fat_obj),
    f!(0xFF80_E830, partner_wait),
    f!(0xFF80_E8A0, partner_wait_b),
    f!(0xFFAB_C290, cyrax_throw_carry),
    f!(0xFFB2_8430, cpu_crouch_now),
    f!(0xFFB9_7820, coin_units_clear),
    f!(0xFFB8_5220, ejb_penacho_miller),
    f!(0xFFB8_5320, ejb_penacho_miller_b),
    f!(0xFF9A_A440, game_vars_reset_keep),
    f!(0xFFAE_65E0, react_kombo_18),
    f!(0xFF9F_83C0, close_hp_half_dmg_3),
    f!(0xFF9F_8490, close_hp_half_dmg_3_b),
    f!(0xFFB8_E650, unref_sabotage_same_char),
    f!(0xFFB8_E720, unref_sabotage_same_char_b),
    f!(0xFFB8_E3F0, unref_sabotage_both_dead),
    f!(0xFFB3_8760, cpu_vs_roundhouse),
    f!(0xFFA6_73E0, mode_pick_2on2),
    f!(0xFFAE_EBA0, opp_hit_history_add),
    f!(0xFFB2_F4D0, air_cb_cpu_proj),
    f!(0xFF9B_50B0, side_wins),
    f!(0xFFAB_A900, jax_throw_side_btn),
    f!(0xFFAD_B2E0, liukang_lk_hold_drop),
    f!(0xFFB8_E2A0, unref_sabotage),
    f!(0xFFB2_F5C0, cpu_air_cyrax),
    f!(0xFFB2_F680, cpu_air_cyrax_b),
    f!(0xFFB2_FAC0, cpu_air_stryker),
    f!(0xFFB2_FB50, cpu_air_stryker_b),
    f!(0xFFB3_20C0, cpu_shang_fbblk),
    f!(0xFFB3_2150, cpu_shang_fbblk_b),
    f!(0xFFB3_2170, cpu_stryker_bfhp),
    f!(0xFFB3_21F0, cpu_stryker_bfhp_b),
    f!(0xFFB3_2210, cpu_kano_dfhplk),
    f!(0xFFB3_2290, cpu_kano_dfhplk_b),
    f!(0xFFB3_22B0, cpu_ermac_bdbhk),
    f!(0xFFB3_2330, cpu_ermac_bdbhk_b),
    f!(0xFFAB_1FE0, subzero_dfb_hp),
    f!(0xFFAB_2010, subzero_dfb_hp_b),
    f!(0xFF9B_35B0, partner_obj_remove),
    f!(0xFF80_8DE0, random_select_normal),
    f!(0xFFBB_8270, adj1_apply),
    f!(0xFFAB_CFA0, sheeva_throw_hit),
    f!(0xFFAB_5780, unref_move_to_opp_nudge),
    f!(0xFFB2_F740, cpu_air_kunglao),
    f!(0xFFB2_F800, cpu_air_kunglao_b),
    f!(0xFFB2_FDE0, cpu_air_jax),
    f!(0xFFB2_FEA0, cpu_air_jax_b),
    f!(0xFFB2_FF70, cpu_air_jax_c),
    f!(0xFFB0_16C0, partner_out_left),
    f!(0xFF99_E120, round_winner_char),
    f!(0xFFB3_2020, cpu_move_1_4),
    f!(0xFFB3_20A0, cpu_move_1_4_b),
    f!(0xFFB3_2350, cpu_move_2_a),
    f!(0xFFB3_23D0, cpu_move_2_a_b),
    f!(0xFFA0_00F0, char_anim_alt_as),
    f!(0xFFA0_5CE0, smoke_fat_a_bounce),
    f!(0xFFA0_5D70, smoke_fat_a_bounce_b),
    f!(0xFFA3_ED20, sound_3a),
    f!(0xFFA3_ED70, sound_3a_b),
    f!(0xFFB5_6740, opp_sound_group),
    f!(0xFFB2_09F0, cpu_level_word),
    f!(0xFFAE_7120, react_boss_blood),
    f!(0xFF9B_5180, opp_wins),
    f!(0xFF9B_9170, opp_set_xvel_back),
    f!(0xFF81_6650, endurance_clear),
    f!(0xFF99_2040, obj_to_view_centre),
    f!(0xFF99_29E0, objs_list1_yvel),
    f!(0xFF9B_C3B0, opp_anim_step_only),
    f!(0xFF9B_4F60, opp_health),
    f!(0xFFB3_4820, cpu_move_1_1),
    f!(0xFFB3_4890, cpu_move_1_1_b),
    f!(0xFFAA_BF50, cyrax_bounce_half),
    f!(0xFFAB_E9A0, jax_backbreaker_victim_anim),
    f!(0xFFB2_EEE0, cpu_cond_opp_slow_y),
    f!(0xFFB2_F030, cpu_air_shang_nightwolf),
    f!(0xFFB2_F0A0, cpu_air_shang_nightwolf_b),
    f!(0xFFB2_F0C0, cpu_air_shang_sonya),
    f!(0xFFB2_F130, cpu_air_shang_sonya_b),
    f!(0xFFB2_F150, cpu_air_shang_kabal),
    f!(0xFFB2_F1C0, cpu_air_shang_kabal_b),
    f!(0xFFB2_F1D0, cpu_air_shang_sindel),
    f!(0xFFB2_F240, cpu_air_shang_sindel_b),
    f!(0xFFB2_F6A0, cpu_cond_opp_slow_y_1),
    f!(0xFFB3_7C40, cpu_vs_crouch_attack),
    f!(0xFFB1_E370, cpu_far_chance),
    f!(0xFFAA_4560, proj_cb_motaro),
    f!(0xFF96_C590, palette_fade_set),
    f!(0xFFA5_84C0, liukang_lk_hold_hit),
    f!(0xFF80_9430, start_continue_normal),
    f!(0xFF9B_40D0, opp_is_left),
    f!(0xFFAB_5710, unref_move_to_opp_keep_y),
    f!(0xFF95_8110, unref_portal_spark_start),
    f!(0xFFB8_E4F0, unref_sabotage_p1_dead),
    f!(0xFFB8_E570, unref_sabotage_p2_dead),
    f!(0xFFB2_FA40, cpu_cond_within_b0),
    f!(0xFFB2_FD60, cpu_cond_within_70),
    f!(0xFFB3_0380, cpu_cond_within_80),
    f!(0xFF80_AC60, team_next_p2),
    f!(0xFFB2_9080, opp_yvel),
    f!(0xFFB2_FF90, cpu_cond_opp_falling),
    f!(0xFFB6_C2E0, text_draw_0),
    f!(0xFFB6_C330, text_draw_1),
    f!(0xFFB6_C380, text_draw_2),
    f!(0xFF96_C1E0, palette_fade_ramp),
    f!(0xFFB3_7970, cpu_vs_uppercut),
    f!(0xFFB6_C670, text_draw_38001),
    f!(0xFF80_8D10, start_random_select),
    f!(0xFF80_9360, start_continue),
    f!(0xFFAA_BCB0, cyrax_bomb_aim_half),
    f!(0xFFAB_E800, jax_backbreaker_opp_yvel),
    f!(0xFFA9_E3E0, mileena_sais_proc),
    f!(0xFFB6_C4B0, text_draw_30001_dup),
    f!(0xFFB8_E5F0, unref_sabotage_sleep),
    f!(0xFF80_A6B0, two_on_two_start),
    f!(0xFFAE_E600, react_history_add),
    f!(0xFFB3_47E0, cpu_sonya_leg_grab),
    f!(0xFF9B_2C10, unref_obj_must_find),
    f!(0xFF9B_2CD0, unref_obj_must_find_b),
    f!(0xFF9B_36A0, proc_obj_idle),
    f!(0xFFAB_C910, jax_throw_victim),
    f!(0xFFB3_48B0, cpu_vs_jump_kicked_liukang),
    f!(0xFFAD_4960, obj_set_image_keep2),
    f!(0xFFAE_B2E0, block_uppercut_proc),
    f!(0xFFAB_6100, air_throw),
    f!(0xFFAA_B6A0, cyrax_bb_hk),
    f!(0xFFB8_6220, unref_ejb_cast_kano),
    f!(0xFFAD_0F10, unref_realm_scale_one),
    f!(0xFF80_F3F0, round_outcome_ret),
    f!(0xFFB5_FFF0, partner_exit_left),
    f!(0xFFA2_7F10, char_sound_stub2),
    f!(0xFFA6_1400, move_begin_jmp2),
    f!(0xFFB2_0BC0, round_end_jump_stub),
    f!(0xFFB2_0BF0, anim_tick_stub2),
    f!(0xFFB2_0C20, cpu_react_stub),
    f!(0xFFB2_0C80, char_sound_jmp3),
    f!(0xFFA2_7E50, opp_set_idle),
    f!(0xFFB3_3D20, cpu_vs_throw_leap_land),
    f!(0xFFB2_EF80, cpu_air_shang),
    f!(0xFFB3_82A0, cpu_vs_sweep_ans),
    f!(0xFF80_B050, team_round_draw),
];

/// the per-frame air routine: after 6 frames attack_check 12h each frame; on a hit
pub fn liukang_lk_hold_air(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[11]);
    if c.cc(Cc::Eq) {
        return liukang_lk_hold_air_7640(c);
    }
    c.a[11] = c.sub(c.a[11], 0x1);
}

fn liukang_lk_hold_air_7640(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    if c.call(super::hit::attack_check, 0xFFA5_7690) {
        return;
    }
    if c.cc(Cc::Hs) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    c.a[0] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    if c.call(super::obj::fighter_stop, 0xFFA5_7740) {
        return;
    }
    if c.call(super::misc::dark_flash, 0xFFA5_7770) {
        return;
    }
    c.b[2] = c.mov(c.b[2]);
    if c.cc(Cc::Ne) {
        return liukang_lk_hold_air_8320(c);
    }
    c.a[0] = c.movi(0x20D);
    if super::call_ptr(c, 0xFFAE_EBA0, 0xFFA5_77F0) {  // opp_hit_history_add
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::obj::flags_clr_20, 0xFFA5_7840) {
        return;
    }
    c.a[7] = c.movi(0xFFA5_84C0);
    if c.call(super::throw::opp_set_entry, 0xFFA5_78A0) {
        return;
    }
    if c.call(super::obj::opp_facing_me, 0xFFA5_78D0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return liukang_lk_hold_air_7960(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::obj::obj_flip_x, 0xFFA5_7940) {
        return;
    }
    c.mmfm_sp(&[8]);
    liukang_lk_hold_air_7960(c);
}

fn liukang_lk_hold_air_7960(c: &mut Ctx) {
    if c.call(super::obj::opp_grounded, 0xFFA5_7990) {
        return;
    }
    if c.cc(Cc::Hs) {
        return liukang_lk_hold_air_7a80(c);
    }
    if c.call(super::obj::x_distance, 0xFFA5_79D0) {
        return;
    }
    c.cmp(c.a[3], 0x30);
    if c.cc(Cc::Hi) {
        return liukang_lk_hold_air_7b30(c);
    }
    c.a[7] = c.ld(c.a[10] + 0xB0, 0);
    if c.call(super::obj::opp_to_me_flip, 0xFFA5_7A50) {
        return;
    }
    c.st_(c.a[10] + 0xB0, 0, c.a[7]);
    liukang_lk_hold_air_7ae0(c);
}

fn liukang_lk_hold_air_7a80(c: &mut Ctx) {
    if c.call(super::obj::opp_to_me_flip, 0xFFA5_7AB0) {
        return;
    }
    if c.call(super::misc::opp_set_on_ground, 0xFFA5_7AE0) {
        return;
    }
    liukang_lk_hold_air_7ae0(c);
}

fn liukang_lk_hold_air_7ae0(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_FFE0);
    if c.call(super::obj::opp_nudge_x, 0xFFA5_7B30) {
        return;
    }
    liukang_lk_hold_air_7b30(c);
}

fn liukang_lk_hold_air_7b30(c: &mut Ctx) {
    c.a[9] = c.movi(0x20);
    if c.call(super::throw::opp_char_anim, 0xFFA5_7B80) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA5_7BB0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[0] = c.movi(0xFFFB_0000);
    if c.call(super::obj::set_xvel_back, 0xFFA5_7C20) {
        return;
    }
    c.a[0] = c.movi(0x0005_0000);
    if super::call_ptr(c, 0xFF9B_9170, 0xFFA5_7C80) {  // opp_set_xvel_back
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_7CD0) {
        return;
    }
    liukang_lk_hold_air_b(c);
}

pub fn liukang_lk_hold_air_b(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[9] = c.movk(0x2);
    if c.call(super::misc::char_anim_alt_jmp, 0xFFA5_7D20) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFA5_7D60) {
        return;
    }
    c.a[0] = c.movk(0x8);
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
    c.a[0] = c.movi(0x30);
    liukang_lk_hold_air_7db0(c);
}

fn liukang_lk_hold_air_7db0(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[0]);
    if c.call(super::anim::anim_tick, 0xFFA5_7E00) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return liukang_lk_hold_air_7e80(c);
    }
    if c.call(super::sound::hit_sound_hard, 0xFFA5_7E70) {
        return;
    }
    c.a[0] = c.movk(0x8);
    liukang_lk_hold_air_7e80(c);
}

fn liukang_lk_hold_air_7e80(c: &mut Ctx) {
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Ne) {
        return liukang_lk_hold_air_8000(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[11]);
    c.a[11] = c.movi(0x0003_0003);
    if c.call(super::attack::shake_screen, 0xFFA5_7F60) {
        return;
    }
    c.mmfm_sp(&[11]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFF9B_C3B0, 0xFFA5_7FD0) {  // opp_anim_step_only
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.mmfm_sp(&[9]);
    liukang_lk_hold_air_8000(c);
}

fn liukang_lk_hold_air_8000(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x40, 1);
    if c.cc(Cc::Ne) {
        return liukang_lk_hold_air_80e0(c);
    }
    if c.call(super::obj::x_distance, 0xFFA5_8080) {
        return;
    }
    c.cmp(c.a[3], 0x30);
    if c.cc(Cc::Hi) {
        return liukang_lk_hold_air_80e0(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFA5_80E0) {
        return;
    }
    liukang_lk_hold_air_80e0(c);
}

fn liukang_lk_hold_air_80e0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_8130) {
        return;
    }
    liukang_lk_hold_air_c(c);
}

pub fn liukang_lk_hold_air_c(c: &mut Ctx) {
    if c.call(super::throw::push_off_3, 0xFFA5_8160) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return liukang_lk_hold_air_7db0(c);
    }
    c.a[7] = c.movi(0xFFAD_B2E0);
    if c.call(super::throw::opp_set_entry, 0xFFA5_8200) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.clr();
    c.a[2] = c.movi(0x4000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFA5_8250, 0xFF9B_41E0);  // fighter_jump0
}

pub fn liukang_lk_hold_air_d(c: &mut Ctx) {
    if c.call(super::input::run_meter_empty, 0xFFA5_82F0) {
        return;
    }
    super::jump_ptr(c, 0xFFA6_13D0);
}

fn liukang_lk_hold_air_8320(c: &mut Ctx) {
    c.a[0] = c.movi(0x61D);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movi(0x0001_0002);
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0xFFFB_0000);
    c.a[2] = c.movi(0x4000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFA5_8420, 0xFF9B_41E0);  // fighter_jump0
}

pub fn liukang_lk_hold_air_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_CCB0);
}

/// (throw_begin, the opponent flags_set_cam_ground, throw_anim, ...)
pub fn jax_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_9B10) {
        return;
    }
    c.a[0] = c.movi(0xFF9B_07D0);
    if c.call(super::misc::call_as_opponent, 0xFFAB_9B70) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_9B80, 0xFFAB_EAE0);  // throw_anim
}

pub fn jax_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_9C40) {
        return;
    }
    jax_throw_c(c);
}

pub fn jax_throw_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_A900, 0xFFAB_9C60) {  // jax_throw_side_btn
        return;
    }
    c.st_(c.a[13] + 0x230, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
    c.a[0] = c.movk(0x4);
    c.st_(c.a[13] + 0x270, 0, c.a[0]);
    if c.call(super::throw::throw_sound_4, 0xFFAB_9D00) {
        return;
    }
    jax_throw_9d00(c);
}

fn jax_throw_9d00(c: &mut Ctx) {
    if c.call(super::misc::anim_step_both, 0xFFAB_9D30) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_9D40, 0xFFAB_A780);  // jax_throw_hits
}

pub fn jax_throw_d(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 1);
    if c.cc(Cc::Ne) {
        return jax_throw_9d00(c);
    }
    c.a[0] = c.movk(0x5);
    if c.call(super::sound::char_sound, 0xFFAB_9E10) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFAB_9E50) {  // opp_sound_group
        return;
    }
    c.a[11] = c.movi(0x0009_0009);
    if c.call(super::attack::shake_screen, 0xFFAB_9EB0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.a[14] = c.mov(c.a[0]);
    if c.call(super::hit::opp_hit_damage_add, 0xFFAB_9F10) {
        return;
    }
    if c.call(super::obj::damage_opponent, 0xFFAB_9F40) {
        return;
    }
    if c.call(super::hit::opp_hit_count_inc, 0xFFAB_9F70) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAB_9FA0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return jax_throw_9fe0(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    if c.cc(Cc::Ne) {
        return jax_throw_a420(c);
    }
    jax_throw_9fe0(c);
}

fn jax_throw_9fe0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x270, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return jax_throw_a420(c);
    }
    c.st_(c.a[13] + 0x270, 0, c.a[0]);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_A050, 0xFFAB_A780);  // jax_throw_hits
}

pub fn jax_throw_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    c.st_(0x0106_2140, 0, c.a[0]);
    c.a[5] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_A120, 0xFFAB_A5D0);  // jax_throw_slam
}

pub fn jax_throw_f(c: &mut Ctx) {
    c.a[5] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_A1A0, 0xFFAB_A5D0);  // jax_throw_slam
}

pub fn jax_throw_g(c: &mut Ctx) {
    c.a[5] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_A220, 0xFFAB_A5D0);  // jax_throw_slam
}

pub fn jax_throw_h(c: &mut Ctx) {
    if c.call(super::obj::obj_flip_x, 0xFFAB_A2C0) {
        return;
    }
    c.a[1] = c.clr();
    c.a[0] = c.movi(0xFFFF_FFF1);
    if c.call(super::obj::obj_nudge, 0xFFAB_A320) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::obj::obj_flip_x, 0xFFAB_A370) {
        return;
    }
    c.mmfm_sp(&[8]);
    c.a[5] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_A3A0, 0xFFAB_A5D0);  // jax_throw_slam
}

pub fn jax_throw_i(c: &mut Ctx) {
    jax_throw_9d00(c);
}

fn jax_throw_a420(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_C910);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_A470) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFAB_A4C0) {
        return;
    }
    jax_throw_j(c);
}

pub fn jax_throw_j(c: &mut Ctx) {
    c.a[14] = c.movk(0x3);
    c.a[9] = c.movi(0x23);
    if c.call(super::throw::char_anim_segment, 0xFFAB_A520) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFAB_A530, 0xFF9B_B540);  // anim_play
}

pub fn jax_throw_k(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_A5C0);
}

/// Sonya's leg grab (move_table_1 9; the attract demo's Sonya): action 110h, attack 10h,
pub fn sonya_leg_grab(c: &mut Ctx) {
    c.a[1] = c.movi(0x110);
    if c.call(super::moves::move_begin_action_jmp, 0xFFAC_4770) {
        return;
    }
    if c.call(super::misc::swing_sound_big, 0xFFAC_47A0) {
        return;
    }
    c.a[0] = c.movk(0x10);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim_alt, 0xFFAC_4810) {
        return;
    }
    c.a[0] = c.movi(0x0002_0003);
    super::pstk_call(c, 0xFFAC_4840, 0xFF9B_B840);  // anim_play_n
}

pub fn sonya_leg_grab_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    super::pstk_call(c, 0xFFAC_48C0, 0xFF9B_B540);  // anim_play
}

pub fn sonya_leg_grab_c(c: &mut Ctx) {
    if c.call(super::obj::opp_is_boss, 0xFFAC_4960) {
        return;
    }
    if c.cc(Cc::Lo) {
        return sonya_leg_grab_5030(c);
    }
    c.a[0] = c.movk(0x10);
    if c.call(super::hit::attack_check, 0xFFAC_49B0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return sonya_leg_grab_5030(c);
    }
    c.a[0] = c.movi(0x608);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xFF9B_05D0);
    if c.call(super::misc::call_as_opponent, 0xFFAC_4A60) {
        return;
    }
    c.b[2] = c.mov(c.b[2]);
    if c.cc(Cc::Ne) {
        return sonya_leg_grab_4fd0(c);
    }
    c.a[0] = c.movi(0x110);
    if super::call_ptr(c, 0xFFAE_EBA0, 0xFFAC_4AD0) {  // opp_hit_history_add
        return;
    }
    c.a[0] = c.movi(0xFF9B_3FB0);
    if c.call(super::misc::call_as_opponent, 0xFFAC_4B30) {
        return;
    }
    if c.call(super::sound::pick_random_inline2b, 0xFFAC_4B60) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFAC_4BA0) {  // opp_sound_group
        return;
    }
    c.a[0] = c.movi(0x60);
    c.st_(0x0106_2140, 0, c.a[0]);
    c.a[0] = c.movi(0x110);
    if c.call(super::throw::throw_grab_start, 0xFFAC_4C40) {
        return;
    }
    if c.call(super::hit::opp_hit_count_inc, 0xFFAC_4C70) {
        return;
    }
    c.a[9] = c.movi(0x3E);
    if c.call(super::throw::opp_char_anim, 0xFFAC_4CC0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim_alt, 0xFFAC_4D30) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFAC_4D60) {
        return;
    }
    if c.call(super::misc::anim_step_both, 0xFFAC_4D90) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x5);
    super::pstk_call(c, 0xFFAC_4DE0, 0xFF9B_8780);  // opp_shake
}

pub fn sonya_leg_grab_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_4E60, 0xFF9B_C550);  // anim_play_c
}

pub fn sonya_leg_grab_e(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAC_5250);
    if c.call(super::throw::opp_set_entry, 0xFFAC_4F30) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFAC_4F40, 0xFF9B_B540);  // anim_play
}

pub fn sonya_leg_grab_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_9EE0);
}

fn sonya_leg_grab_4fd0(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFAC_5000) {
        return;
    }
    c.a[0] = c.movi(0x18);
    sonya_leg_grab_5050(c);
}

fn sonya_leg_grab_5030(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    sonya_leg_grab_5050(c);
}

fn sonya_leg_grab_5050(c: &mut Ctx) {
    c.a[1] = c.movi(0x608);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::process::process_sleep, 0xFFAC_50C0) {
        return;
    }
    sonya_leg_grab_g(c);
}

pub fn sonya_leg_grab_g(c: &mut Ctx) {
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim_alt, 0xFFAC_5100) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFAC_5130) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFAC_5140, 0xFF9B_B540);  // anim_play
}

pub fn sonya_leg_grab_h(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFAC_51C0, 0xFF9B_B540);  // anim_play
}

pub fn sonya_leg_grab_i(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_9EE0);
}

/// alternate palette if the opponent is the same char, the name call (char + 28h), jumps in
pub fn partner_entry_proc(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 1, c.a[10]);
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    if c.cc(Cc::Eq) {
        return partner_entry_proc_c720(c);
    }
    c.a[14] = c.movi(0xFFB0_4340);
    c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Ne) {
        return partner_entry_proc_c710(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[4] = c.ld(c.a[0] + 0x160, 0);
    c.btst(c.a[4], 0x6);
    if c.cc(Cc::Ne) {
        return partner_entry_proc_c710(c);
    }
    c.a[14] = c.movi(0xFFB0_4460);
    partner_entry_proc_c710(c);
}

fn partner_entry_proc_c710(c: &mut Ctx) {
    if super::call_ptr(c, c.a[14], 0xFFB5_C720) {
        return;
    }
    partner_entry_proc_c720(c);
}

fn partner_entry_proc_c720(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[0] = c.add(c.a[0], 0x28);
    if c.call(super::sound::sound_call, 0xFFB5_C790) {
        return;
    }
    let src = c.a[8] + 0xB0;
    let dst = c.a[13] + 0x200;
    c.mvm(src, dst, 0);
    c.a[9] = c.movi(0x1A);
    if c.call(super::obj::char_anim, 0xFFB5_C810) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[6] = c.clr();
    c.a[10] = c.movi(0x8000);
    super::pstk_call(c, 0xFFB5_C890, 0xFF9B_48E0);  // fighter_fall
}

/// Jax BL in the air near an airborne opponent (MOVI A7 at FF9D45E0): action 403h (seen: moves/jax_backbreaker)
pub fn jax_backbreaker(c: &mut Ctx) {
    if c.call(super::misc::move_begin_air, 0xFFAB_D550) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFAB_D580) {
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFAB_D5B0) {
        return;
    }
    c.a[0] = c.movi(0xFF9B_05D0);
    if c.call(super::misc::call_as_opponent, 0xFFAB_D610) {
        return;
    }
    c.a[0] = c.movi(0xFF9B_0250);
    if c.call(super::misc::call_as_opponent, 0xFFAB_D670) {
        return;
    }
    if c.call(super::obj::flags_clr_shadow, 0xFFAB_D6A0) {
        return;
    }
    c.a[0] = c.movi(0x38);
    c.st_(0x0106_2140, 0, c.a[0]);
    c.a[7] = c.movi(0xFFAB_F4D0);
    if c.call(super::throw::throw_hold_victim, 0xFFAB_D750) {
        return;
    }
    c.a[0] = c.movi(0x403);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[1] = c.ld(c.a[13] + 0x170, 1);
    c.st_(c.a[1] + 0x60, 1, c.a[0]);
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::char_sound, 0xFFAB_D810) {
        return;
    }
    if c.call(super::input::draw_in_front, 0xFFAB_D840) {
        return;
    }
    c.a[9] = c.movk(0x5);
    if c.call(super::obj::char_anim_alt, 0xFFAB_D880) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAB_D8B0) {
        return;
    }
    c.a[0] = c.movi(0x0);
    c.a[1] = c.movi(0x0);
    if c.call(super::obj::obj_nudge, 0xFFAB_D920) {
        return;
    }
    c.a[0] = c.movi(0xFFB0_4340);
    if c.call(super::misc::call_as_opponent, 0xFFAB_D980) {
        return;
    }
    c.a[0] = c.movi(0xFFAB_E9A0);
    if c.call(super::misc::call_as_opponent, 0xFFAB_D9E0) {
        return;
    }
    if c.call(super::obj::opp_to_me, 0xFFAB_DA10) {
        return;
    }
    c.a[0] = c.movi(0xFFAB_E1C0);
    if c.call(super::obj::opp_char_long, 0xFFAB_DA70) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 0x10);
    c.a[0] = c.sll(c.a[0], 0x10);
    c.a[0] = c.sra(c.a[0], 0x10);
    if c.call(super::obj::opp_nudge, 0xFFAB_DAE0) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFAB_DB30) {
        return;
    }
    jax_backbreaker_b(c);
}

pub fn jax_backbreaker_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x0002_0000);
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movi(0xFFF);
    c.a[6] = c.movi(0xFFAB_E800);
    super::pstk_call(c, 0xFFAB_DBF0, 0xFF9B_41F0);  // fighter_jump
}

pub fn jax_backbreaker_c(c: &mut Ctx) {
    if c.call(super::obj::opp_stop, 0xFFAB_DC90) {
        return;
    }
    c.a[9] = c.movk(0x5);
    if c.call(super::obj::char_anim_alt, 0xFFAB_DCD0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    if c.call(super::anim::anim_step, 0xFFAB_DD20) {
        return;
    }
    c.a[0] = c.movi(0xFFAB_E4E0);
    if c.call(super::obj::opp_char_long, 0xFFAB_DD80) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 0x10);
    c.a[0] = c.sll(c.a[0], 0x10);
    c.a[0] = c.sra(c.a[0], 0x10);
    if c.call(super::obj::opp_nudge, 0xFFAB_DDF0) {
        return;
    }
    c.a[9] = c.movk(0x6);
    if c.call(super::obj::char_anim_alt, 0xFFAB_DE30) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[9] = c.add(c.a[9], c.a[0]);
    c.st_(c.a[13] + 0x2B0, 1, c.a[9]);
    c.a[0] = c.movi(0xFF9B_A590);
    if c.call(super::misc::call_as_opponent, 0xFFAB_DF10) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_DF60) {
        return;
    }
    jax_backbreaker_d(c);
}

pub fn jax_backbreaker_d(c: &mut Ctx) {
    c.a[0] = c.movk(0xB);
    if c.call(super::sound::char_sound, 0xFFAB_DFA0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFAB_DFE0) {  // opp_sound_group
        return;
    }
    c.a[11] = c.movi(0x0005_0005);
    if c.call(super::attack::shake_screen, 0xFFAB_E040) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_E090) {
        return;
    }
    jax_backbreaker_e(c);
}

pub fn jax_backbreaker_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x1A);
    if c.call(super::obj::damage_opponent, 0xFFAB_E0E0) {
        return;
    }
    c.a[7] = c.movi(0xFFAB_E860);
    if c.call(super::throw::opp_set_entry, 0xFFAB_E140) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::process::process_sleep, 0xFFAB_E190) {
        return;
    }
    jax_backbreaker_f(c);
}

pub fn jax_backbreaker_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF82_0420);  // stand_up
}

/// START with UP held in fighter select (random_select_normal / _2on2: the side's picker process at
pub fn random_select_proc(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0x5);
    if c.call(super::process::process_find, 0xFFA7_2900) {
        return;
    }
    if c.cc(Cc::Eq) {
        return random_select_proc_29b0(c);
    }
    c.a[1] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[1], 0xFFA6_8710);
    if c.cc(Cc::Ne) {
        return random_select_proc_29b0(c);
    }
    c.a[1] = c.movi(0x140);
    c.st_(c.a[0] + 0x60, 1, c.a[1]);
    random_select_proc_29b0(c);
}

fn random_select_proc_29b0(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0x1C);
    if c.call(super::process::process_find, 0xFFA7_2A20) {
        return;
    }
    if c.cc(Cc::Ne) {
        return random_select_proc_2ae0(c);
    }
    c.a[11] = c.movi(0xFFA6_AF80);
    c.a[1] = c.movi(0x1C);
    c.a[7] = c.movi(0xFF9B_77F0);
    if c.call(super::process::process_create, 0xFFA7_2AE0) {
        return;
    }
    random_select_proc_2ae0(c);
}

fn random_select_proc_2ae0(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    c.a[8] = c.movi(0xFFA7_32C0);
    c.a[1] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[1] = c.ld(c.a[1], 0);
    c.cmp(c.a[1], 0xF);
    if c.cc(Cc::Eq) {
        return random_select_proc_2bb0(c);
    }
    c.a[8] = c.movi(0xFFA7_3400);
    random_select_proc_2bb0(c);
}

fn random_select_proc_2bb0(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA7_2BB0, 0xFFB7_1690);  // text_block_print
}

pub fn random_select_proc_b(c: &mut Ctx) {
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA7_2C90) {
        return;
    }
    random_select_proc_c(c);
}

pub fn random_select_proc_c(c: &mut Ctx) {
    loop {
        c.a[0] = c.movk(0x16);
        if super::call_ptr(c, 0xFF96_A630, 0xFFA7_2CD0) {  // random
            return;
        }
        c.a[0] = c.sub(c.a[0], 0x1);
        c.cmp(c.a[0], 0x11);
        if c.cc(Cc::Ne) {
            return random_select_proc_2d50(c);
        }
        c.a[1] = c.ld(0x0106_21E0, 0);
        if c.cc(Cc::Eq) {
            continue;
        }
        return random_select_proc_2d50(c);
    }
}

fn random_select_proc_2d50(c: &mut Ctx) {
    c.cmp(c.a[0], 0x14);
    if c.cc(Cc::Ne) {
        return random_select_proc_2dc0(c);
    }
    c.a[1] = c.ld(0x0106_21F0, 0);
    if c.cc(Cc::Eq) {
        return random_select_proc_c(c);
    }
    random_select_proc_2dc0(c);
}

fn random_select_proc_2dc0(c: &mut Ctx) {
    c.cmp(c.a[0], 0x15);
    if c.cc(Cc::Ne) {
        return random_select_proc_2e30(c);
    }
    c.a[1] = c.ld(0x0106_2200, 0);
    if c.cc(Cc::Eq) {
        return random_select_proc_c(c);
    }
    random_select_proc_2e30(c);
}

fn random_select_proc_2e30(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[2] = c.movi(0xFFA7_3540);
    c.a[1] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[1] = c.ld(c.a[1], 0);
    c.cmp(c.a[1], 0xF);
    if c.cc(Cc::Eq) {
        return random_select_proc_2f00(c);
    }
    c.a[2] = c.movi(0xFFA7_3800);
    random_select_proc_2f00(c);
}

fn random_select_proc_2f00(c: &mut Ctx) {
    c.a[0] = c.add(c.a[0], c.a[2]);
    c.a[11] = c.ld(c.a[0], 1);
    random_select_proc_2f20(c);
}

fn random_select_proc_2f20(c: &mut Ctx) {
    c.a[0] = c.ldb(c.a[11]);
    if c.cc(Cc::Eq) {
        return random_select_proc_2ff0(c);
    }
    c.a[11] = c.add(c.a[11], 0x8);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return random_select_proc_30d0(c);
    }
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Eq) {
        return random_select_proc_3060(c);
    }
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Eq) {
        return random_select_proc_3140(c);
    }
    random_select_proc_31b0(c);
}

fn random_select_proc_2ff0(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFA7_3040) {
        return;
    }
    random_select_proc_d(c);
}

pub fn random_select_proc_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_CD30);
}

fn random_select_proc_3060(c: &mut Ctx) {
    c.a[2] = c.movi(0xFFA6_EF10);
    c.a[3] = c.clr();
    c.a[4] = c.movi(0x37);
    random_select_proc_3210(c);
}

fn random_select_proc_30d0(c: &mut Ctx) {
    c.a[2] = c.movi(0xFFA6_EDB0);
    c.a[3] = c.clr();
    c.a[4] = c.movi(0xFFFF_FFC9);
    random_select_proc_3210(c);
}

fn random_select_proc_3140(c: &mut Ctx) {
    c.a[2] = c.movi(0xFFA6_F070);
    c.a[3] = c.movi(0xFFFF_FFCF);
    c.a[4] = c.clr();
    random_select_proc_3210(c);
}

fn random_select_proc_31b0(c: &mut Ctx) {
    c.a[2] = c.movi(0xFFA6_F1D0);
    c.a[3] = c.movi(0x31);
    c.a[4] = c.clr();
    random_select_proc_3210(c);
}

fn random_select_proc_3210(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[1] = c.ld(c.a[1], 0);
    if c.call(super::menu::picker_move_to, 0xFFA7_3260) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFA7_32B0) {
        return;
    }
    random_select_proc_e(c);
}

pub fn random_select_proc_e(c: &mut Ctx) {
    random_select_proc_2f20(c);
}

/// play_mode 1: both sides playing -> FFA62480, else credits_vs_start (FFA623B0, play_mode 2)
pub fn mode_confirm_2on2(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[1] = c.ld(0x0106_1550, 0);
    c.a[2] = c.movi(0x1);
    if c.call(super::obj::eq_either, 0xFFA6_2850) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFA6_2480);
    }
    super::jump_ptr(c, 0xFFA6_23B0);  // mode_cost_x8
}

pub fn mode_confirm_2on2_b(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFDD_7450);
    if c.call(super::menu::mode_set_palette, 0xFFA6_28C0) {
        return;
    }
    c.a[11] = c.add(c.a[11], 0x1);
    c.a[1] = c.movi(0xFFA6_53C0);
    if c.call(super::menu::mode_set_palette, 0xFFA6_2920) {
        return;
    }
    c.a[0] = c.movi(0x82);
    if c.call(super::finish::mode_cursor_move, 0xFFA6_2960) {
        return;
    }
    super::jump_ptr(c, 0xFFA6_18C0);
}

pub fn mode_confirm_2on2_c(c: &mut Ctx) {
    c.a[9] = c.movk(0x1);
    mode_confirm_2on2_29b0(c);
}

pub fn mode_confirm_2on2_d(c: &mut Ctx) {
    c.a[9] = c.clr();
    mode_confirm_2on2_29b0(c);
}

fn mode_confirm_2on2_29b0(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFB9_86F0);
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[9] = c.mov(c.a[9]);
    if c.cc(Cc::Eq) {
        return mode_confirm_2on2_2a60(c);
    }
    c.a[0] = c.ld(0x0106_1550, 0);
    mode_confirm_2on2_2a60(c);
}

fn mode_confirm_2on2_2a60(c: &mut Ctx) {
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Ne) {
        return mode_confirm_2on2_2ac0(c);
    }
    c.a[7] = c.movi(0xFFB9_8870);
    mode_confirm_2on2_2ac0(c);
}

fn mode_confirm_2on2_2ac0(c: &mut Ctx) {
    if super::call_ptr(c, c.a[7], 0xFFA6_2AD0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFA6_18D0);
    }
    mode_confirm_2on2_2af0(c);
}

fn mode_confirm_2on2_2af0(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[10] = c.ld(0x0106_2FF0, 0);
    c.st_(0x0106_2FF0, 0, c.a[11]);
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.add(c.a[0], 0x31);
    if c.call(super::stats::cmos_stat_inc, 0xFFA6_2BC0) {
        return;
    }
    if c.call(super::misc::process_kill_transient, 0xFFA6_2BF0) {
        return;
    }
    c.a[0] = c.movi(0x808);
    if c.call(super::misc::obj_kill_id, 0xFFA6_2C40) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2100, 0, c.a[0]);
    c.a[0] = c.movi(0x6F);
    if c.call(super::sound::sound_call, 0xFFA6_2CD0) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFA6_7240);
    c.a[0] = c.ld(c.a[0], 1);
    if super::call_ptr(c, c.a[0], 0xFFA6_2D70) {
        return;
    }
    c.a[1] = c.movi(0x28);
    c.a[7] = c.movi(0xFFA6_3B70);
    if c.call(super::process::process_create, 0xFFA6_2DF0) {
        return;
    }
    c.a[1] = c.movi(0x28);
    c.a[7] = c.movi(0xFFA6_3740);
    if c.call(super::process::process_create, 0xFFA6_2E70) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[0] = c.movi(0x0106_09A0);
    c.a[9] = c.mov(c.a[9]);
    if c.cc(Cc::Eq) {
        return mode_confirm_2on2_2f10(c);
    }
    c.a[0] = c.movi(0x0106_1550);
    mode_confirm_2on2_2f10(c);
}

fn mode_confirm_2on2_2f10(c: &mut Ctx) {
    c.a[1] = c.movi(0x3);
    c.st_(c.a[0], 0, c.a[1]);
    c.a[10] = c.movk(0x8);
    mode_confirm_2on2_2f50(c);
}

fn mode_confirm_2on2_2f50(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFFF_FFFA);
    if c.call(super::menu::mode_slide, 0xFFA6_2F90) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA6_2FE0) {
        return;
    }
    mode_confirm_2on2_e(c);
}

pub fn mode_confirm_2on2_e(c: &mut Ctx) {
    c.a[1] = c.movk(0x6);
    if c.call(super::menu::mode_slide, 0xFFA6_3010) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA6_3060) {
        return;
    }
    mode_confirm_2on2_f(c);
}

pub fn mode_confirm_2on2_f(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return mode_confirm_2on2_2f50(c);
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA6_30C0) {
        return;
    }
    mode_confirm_2on2_g(c);
}

pub fn mode_confirm_2on2_g(c: &mut Ctx) {
    if c.call(super::misc::process_kill_transient, 0xFFA6_30F0) {
        return;
    }
    c.a[10] = c.clr();
    super::pstk_ret(c, 0xFFA6_3120);
}

pub fn mode_confirm_2on2_h(c: &mut Ctx) {
    c.a[9] = c.clr();
    if c.call(super::hud::credits_short_start, 0xFFA6_3170) {
        return;
    }
    if c.cc(Cc::Hs) {
        return mode_confirm_2on2_2af0(c);
    }
    if c.call(super::hud::screen_reset_hud, 0xFFA6_31B0) {
        return;
    }
    if c.call(super::human::proc_stack_reset, 0xFFA6_31E0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_D800);
}

/// cpu_level picks the tower: table FFA82F70, 40h bits per tower
pub fn tower_climb(c: &mut Ctx) {
    c.a[11] = c.ld(0x0106_2FB0, 0);
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 0x6);
    c.a[0] = c.add(c.a[0], 0xFFA8_2F70);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[14] = c.ld(a, 0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[10] = c.ld(a, 0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[1] = c.ld(a, 1);
    if c.call(super::tower::tower_column, 0xFFA8_2770) {
        return;
    }
    c.a[0] = c.movi(0x0100_0100);
    c.st_(0x0106_2EB0, 1, c.a[0]);
    c.a[11] = c.ld(0x0106_2FB0, 0);
    c.a[1] = c.mov(c.a[11]);
    c.a[1] = c.sll(c.a[1], 0x6);
    c.a[1] = c.add(c.a[1], 0xFFA8_2F70);
    c.a[1] = c.ld(c.a[1] + 0x10, 0);
    c.a[3] = c.movi(0x60);
    c.a[1] = c.mpys(c.a[3], c.a[1]) as u32;
    c.a[1] = c.neg(c.a[1]);
    c.a[1] = c.add(c.a[1], 0xA0);
    c.st_(0x0106_2EE0, 0, c.a[1]);
    c.a[1] = c.ld(0x0106_22D0, 0);
    if c.cc(Cc::Ne) {
        return tower_climb_2970(c);
    }
    c.a[1] = c.movi(0x5F);
    tower_climb_29a0(c);
}

fn tower_climb_2970(c: &mut Ctx) {
    c.a[3] = c.movi(0x60);
    c.a[1] = c.mpys(c.a[3], c.a[1]) as u32;
    tower_climb_29a0(c);
}

fn tower_climb_29a0(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2EE0, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(0x0106_2EE0, 0, c.a[0]);
    c.a[0] = c.movi(0x00C7_0000);
    c.st_(0x0106_2F10, 1, c.a[0]);
    c.a[0] = c.movi(0xFFA8_6040);
    c.st_(0x0105_D850, 1, c.a[0]);
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.neg(c.a[0]);
    c.a[0] = c.add(c.a[0], 0x0105_DBF0);
    c.a[1] = c.ld(c.a[0], 1);
    c.a[0] = c.clr();
    tower_climb_2b50(c);
}

fn tower_climb_2b50(c: &mut Ctx) {
    loop {
        c.st_(c.a[1] + 0x60, 1, c.a[0]);
        c.a[1] = c.ld(c.a[1], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.st_(0x0106_2170, 0, c.a[0]);
        if c.call(super::tower::tower_player_portrait, 0xFFA8_2BE0) {
            return;
        }
        c.a[4] = c.movi(0x00B4_0088);
        if c.call(super::create::obj_create_at, 0xFFA8_2C40) {
            return;
        }
        if c.call(super::objlist::obj_insert_a8_list1, 0xFFA8_2C70) {
            return;
        }
        c.a[9] = c.mov(c.a[8]);
        if c.call(super::tower::tower_frame_box, 0xFFA8_2CA0) {
            return;
        }
        if c.call(super::objlist::obj_insert_a8_list1, 0xFFA8_2CD0) {
            return;
        }
        c.a[0] = c.movi(0x12);
        if c.call(super::process::process_sleep, 0xFFA8_2D20) {
            return;
        }
        return tower_climb_b(c);
    }
}

pub fn tower_climb_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_22D0, 0);
    if c.cc(Cc::Eq) {
        return tower_climb_2f00(c);
    }
    c.a[10] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.movi(0xFFFD_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.st_(c.a[9] + 0x60, 1, c.a[0]);
    tower_climb_2df0(c);
}

fn tower_climb_2df0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA8_2E40) {
        return;
    }
    tower_climb_c(c);
}

pub fn tower_climb_c(c: &mut Ctx) {
    c.a[5] = c.ld(c.a[8] + 0xB0, 0);
    c.a[5] = c.sub(c.a[5], c.a[10]);
    c.a[5] = c.abs(c.a[5]);
    c.cmp(c.a[5], 0x60);
    if c.cc(Cc::Lo) {
        return tower_climb_2df0(c);
    }
    c.a[0] = c.clr();
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.st_(c.a[9] + 0x60, 1, c.a[0]);
    tower_climb_2f00(c);
}

fn tower_climb_2f00(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA8_2F50) {
        return;
    }
    tower_climb_d(c);
}

pub fn tower_climb_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA8_39E0);
}

pub fn unref_level_arrive(c: &mut Ctx) {
    if c.call(super::obj::flags_set_unhittable, 0xFFB5_D530) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFB5_D560) {
        return;
    }
    if c.call(super::fighter::stand_on_floor, 0xFFB5_D590) {
        return;
    }
    c.a[7] = c.movi(0x61);
    if c.call(super::input::edge_distances, 0xFFB5_D5E0) {
        return;
    }
    c.cmp(c.a[6], c.a[5]);
    if c.cc(Cc::Hi) {
        return unref_level_arrive_d610(c);
    }
    c.a[7] = c.neg(c.a[7]);
    unref_level_arrive_d610(c);
}

fn unref_level_arrive_d610(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.add(c.a[0], c.a[7]);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.movi(0xFF9A_F790);
    if c.call(super::misc::call_as_opponent, 0xFFB5_D6C0) {
        return;
    }
    if c.call(super::hud::hud_redraw, 0xFFB5_D6F0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFB5_D740) {
        return;
    }
    unref_level_arrive_b(c);
}

pub fn unref_level_arrive_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[0] = c.add(c.a[0], 0x28);
    if c.call(super::sound::sound_call, 0xFFB5_D7B0) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFB5_D7E0) {
        return;
    }
    super::jump_ptr(c, 0xFFAE_58F0);  // level_attacker_drop
}

pub fn unref_level_arrive_c(c: &mut Ctx) {
    if c.call(super::obj::set_handler_p, 0xFFB5_D840) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFB5_D870) {
        return;
    }
    if c.call(super::misc::hit_count_clear, 0xFFB5_D8A0) {
        return;
    }
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Ne) {
        return unref_level_arrive_da10(c);
    }
    c.a[4] = c.ld(c.a[8] + 0x160, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFF7);
    c.st_(c.a[8] + 0x160, 0, c.a[4]);
    c.a[4] = c.ld(c.a[13] + 0x210, 0);
    c.a[4] = c.or(c.a[4], 0x8);
    c.st_(c.a[13] + 0x210, 0, c.a[4]);
    if c.call(super::obj::flags_set_4, 0xFFB5_DA10) {
        return;
    }
    unref_level_arrive_da10(c);
}

fn unref_level_arrive_da10(c: &mut Ctx) {
    if c.call(super::cpu::fighter_low, 0xFFB5_DA40) {
        return;
    }
    if c.cc(Cc::Hs) {
        return unref_level_arrive_daf0(c);
    }
    c.a[9] = c.movi(0x0004_0021);
    super::pstk_call(c, 0xFFB5_DA80, 0xFF9B_B100);  // char_anim_play
}

fn unref_level_arrive_daf0(c: &mut Ctx) {
    c.a[1] = c.movi(0x400);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[0] = c.movk(0x6);
    if c.call(super::anim::anim_set_rate, 0xFFB5_DB70) {
        return;
    }
    c.a[9] = c.movi(0x25);
    if c.call(super::obj::char_anim, 0xFFB5_DBC0) {
        return;
    }
    c.a[0] = c.movi(0xFFB5_DD60);
    if c.call(super::misc::char_jump_nz, 0xFFB5_DC20) {
        return;
    }
    unref_level_arrive_dc20(c);
}

fn unref_level_arrive_dc20(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB5_DC70) {
        return;
    }
    unref_level_arrive_d(c);
}

pub fn unref_level_arrive_d(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB5_DCA0) {
        return;
    }
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Eq) {
        return unref_level_arrive_dc20(c);
    }
    c.a[0] = c.ld(0x0106_2130, 0);
    if c.cc(Cc::Ne) {
        return unref_level_arrive_dc20(c);
    }
    super::jump_ptr(c, 0xFFB5_FB00);  // fighter_collapse
}

pub fn unref_entered_tournament(c: &mut Ctx) {
    c.a[0] = c.movi(0xE);
    c.st_(0x0106_0960, 0, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2110, 0, c.a[0]);
    if c.call(super::misc::process_kill_transient, 0xFF81_1260) {
        return;
    }
    super::pstk_call(c, 0xFF81_1260, 0xFF9B_1D20);  // screen_freeze_clear
}

pub fn unref_entered_tournament_b(c: &mut Ctx) {
    if c.call(super::obj::frame_task_on, 0xFF81_1300) {
        return;
    }
    c.a[3] = c.movi(0x33);
    if c.call(super::boot::sound_send, 0xFF81_1350) {
        return;
    }
    c.a[14] = c.movi(0xFF80_FB20);
    c.a[0] = c.ld(0x0106_09A0, 0);
    if c.cc(Cc::Eq) {
        return unref_entered_tournament_13f0(c);
    }
    c.a[14] = c.movi(0xFF80_FC58);
    unref_entered_tournament_13f0(c);
}

fn unref_entered_tournament_13f0(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF80_FA50);
    if c.call(super::text::text_block_load, 0xFF81_1450) {
        return;
    }
    c.a[8] = c.mov(c.a[14]);
    super::pstk_call(c, 0xFF81_1460, 0xFFB6_C200);  // text_print
}

pub fn unref_entered_tournament_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xD0D);
    c.a[3] = c.movi(0x0040_0122);
    if c.call(super::create::box_obj_create, 0xFF81_1550) {
        return;
    }
    if c.call(super::obj::flags_set_1, 0xFF81_1580) {
        return;
    }
    c.a[4] = c.movi(0x0036_0038);
    if c.call(super::obj::obj_set_xy, 0xFF81_15E0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFF81_1640) {
        return;
    }
    c.a[0] = c.movi(0xC0C);
    c.a[3] = c.movi(0x0044_0126);
    if c.call(super::create::box_obj_create, 0xFF81_16C0) {
        return;
    }
    if c.call(super::obj::flags_set_1, 0xFF81_16F0) {
        return;
    }
    c.a[4] = c.movi(0x0034_0036);
    if c.call(super::obj::obj_set_xy, 0xFF81_1750) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFF81_17B0) {
        return;
    }
    c.a[11] = c.movi(0xFF81_3F00);
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9B_77F0);
    if c.call(super::process::process_create, 0xFF81_1860) {
        return;
    }
    c.a[11] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x32);
    if c.call(super::process::process_sleep, 0xFF81_18C0) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::process::process_kill, 0xFF81_1900) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFF81_1950) {
        return;
    }
    if c.call(super::hud::screen_reset_hud, 0xFF81_1980) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFF81_19B0) {
        return;
    }
    super::pstk_ret(c, 0xFF81_19D0);
}

/// throw_begin, throw_anim, then throw_leap
pub fn cyrax_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_BB30) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_BB40, 0xFFAB_EAE0);  // throw_anim
}

/// cyrax_bl's second check (height 30h; move_table_2 9): move_begin_air, action 209h; D F +BL on the ground with the opponent in the air (rising, or 30h+ above its ground) (seen: moves/cyrax_bl_air)
pub fn cyrax_bl_air(c: &mut Ctx) {
    c.a[1] = c.movi(0x209);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::misc::move_begin_air, 0xFFA5_A190) {
        return;
    }
    c.a[0] = c.movi(0x23);
    if c.call(super::sound::char_sound, 0xFFA5_A1E0) {
        return;
    }
    c.a[9] = c.movk(0x6);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA5_A220) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA5_A250) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA5_A2A0) {
        return;
    }
    cyrax_bl_air_b(c);
}

pub fn cyrax_bl_air_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFA5_A2E0) {
        return;
    }
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[11] = c.movk(0x6);
    cyrax_bl_air_a310(c);
}

fn cyrax_bl_air_a310(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_A360) {
        return;
    }
    cyrax_bl_air_c(c);
}

pub fn cyrax_bl_air_c(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA5_A390) {
        return;
    }
    c.a[2] = c.ld(c.a[8] + 0x90, 0);
    c.a[4] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(c.a[10] + 0x90, 0);
    c.a[3] = c.ld(c.a[10] + 0xB0, 0);
    c.a[1] = c.sub(c.a[1], c.a[2]);
    c.a[3] = c.sub(c.a[3], c.a[4]);
    c.a[1] = c.sll(c.a[1], 0x10);
    c.a[3] = c.sll(c.a[3], 0x10);
    c.a[7] = c.mov(c.a[1]);
    c.a[14] = c.mov(c.a[3]);
    if c.call(super::misc::approx_dist, 0xFFA5_A4A0) {
        return;
    }
    c.a[14] = c.sra(c.a[14], 0x10);
    c.a[1] = c.divs_odd(c.a[14], c.a[1]);
    c.a[3] = c.divs_odd(c.a[14], c.a[3]);
    c.a[5] = c.movk(0xC);
    c.a[1] = c.mpys(c.a[5], c.a[1]) as u32;
    c.a[3] = c.mpys(c.a[5], c.a[3]) as u32;
    c.st_(c.a[8] + 0x40, 1, c.a[1]);
    c.st_(c.a[8] + 0x60, 1, c.a[3]);
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::obj::set_xvel_want, 0xFFA5_A580) {
        return;
    }
    if c.call(super::obj::opp_grounded, 0xFFA5_A5B0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return cyrax_bl_air_a640(c);
    }
    if c.call(super::obj::x_distance, 0xFFA5_A5F0) {
        return;
    }
    c.cmp(c.a[3], 0x45);
    if c.cc(Cc::Hi) {
        return cyrax_bl_air_a310(c);
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return cyrax_bl_air_a310(c);
    }
    cyrax_bl_air_a640(c);
}

fn cyrax_bl_air_a640(c: &mut Ctx) {
    c.a[9] = c.movi(0x19);
    if c.call(super::fighter::char_anim_at, 0xFFA5_A690) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.mov(c.a[0]);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFA5_A710, 0xFF9B_41E0);  // fighter_jump0
}

pub fn cyrax_bl_air_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);  // land_begin
}

/// A5 = char, A1 = the beaten fighter's proc: new fighter at the far edge from the opponent,
pub fn partner_enter(c: &mut Ctx) {
    c.mmtm_sp(&[1, 9]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[9] = c.mov(c.a[5]);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFFB0_1790, 0xFF80_E980) {  // fighter_obj_at
        return;
    }
    c.a[11] = c.movi(0x0002_8000);
    c.a[10] = c.ld(0x0105_DAE0, 0);
    c.mmfm_sp(&[1]);
    c.a[0] = c.movi(0x4);
    if c.call(super::throw::kode_flag_test, 0xFF80_EA50) {
        return;
    }
    if c.cc(Cc::Eq) {
        return partner_enter_eb50(c);
    }
    c.mmtm_sp(&[1, 10]);
    c.st_(c.a[13] + 0x170, 1, c.a[1]);
    let src = c.a[1] + 0xC0;
    let dst = c.a[13] + 0x140;
    c.mvm(src, dst, 1);
    c.a[7] = c.movi(0xFFA0_3450);
    if c.call(super::throw::opp_set_entry, 0xFF80_EB30) {
        return;
    }
    c.mmfm_sp(&[1, 10]);
    partner_enter_eb50(c);
}

fn partner_enter_eb50(c: &mut Ctx) {
    c.a[5] = c.ld(c.a[1] + 0x140, 1);
    c.a[5] = c.ld(c.a[5] + 0x90, 0);
    c.a[6] = c.ld(0x0105_DAE0, 0);
    c.a[5] = c.sub(c.a[5], c.a[6]);
    c.cmp(c.a[5], 0xC7);
    if c.cc(Cc::Hi) {
        return partner_enter_ec60(c);
    }
    c.a[10] = c.add(c.a[10], 0x18F);
    if c.call(super::obj::obj_flip_x, 0xFF80_EC50) {
        return;
    }
    c.a[11] = c.neg(c.a[11]);
    partner_enter_ec60(c);
}

fn partner_enter_ec60(c: &mut Ctx) {
    c.st_(c.a[8] + 0x90, 0, c.a[10]);
    c.st_(c.a[8] + 0x40, 1, c.a[11]);
    c.a[1] = c.movi(0x26);
    c.a[7] = c.movi(0xFFB5_C5A0);
    if c.call(super::process::process_create, 0xFF80_ED20) {
        return;
    }
    c.mmtm_sp(&[0, 13]);
    c.a[13] = c.mov(c.a[0]);
    if super::call_ptr(c, 0xFF9A_DFC0, 0xFF80_ED80) {  // proc_clear_vars
        return;
    }
    c.mmfm_sp(&[0, 13]);
    c.a[10] = c.mov(c.a[0]);
    c.a[4] = c.clr();
    c.st_(c.a[10] + 0x190, 1, c.a[4]);
    c.a[4] = c.ld(c.a[10] + 0x210, 0);
    c.a[4] = c.or(c.a[4], 0x100);
    c.st_(c.a[10] + 0x210, 0, c.a[4]);
    c.mmfm_sp(&[1, 9]);
    let src = c.a[1] + 0x140;
    let dst = c.a[10] + 0x140;
    c.mvm(src, dst, 1);
    let src = c.a[1] + 0x170;
    let dst = c.a[10] + 0x170;
    c.mvm(src, dst, 1);
    let src = c.a[1] + 0x100;
    let dst = c.a[10] + 0x100;
    c.mvm(src, dst, 1);
    let src = c.a[1] + 0x120;
    let dst = c.a[10] + 0x120;
    c.mvm(src, dst, 1);
    c.a[4] = c.ld(c.a[1] + 0x210, 0);
    c.a[4] = c.or(c.a[4], 0x40);
    c.st_(c.a[1] + 0x210, 0, c.a[4]);
    c.a[3] = c.ld(c.a[1] + 0xC0, 1);
    let src = c.a[3] + 0x1C0;
    let dst = c.a[8] + 0x1C0;
    c.mvm(src, dst, 0);
    c.st_(c.a[10] + 0x80, 1, c.a[1]);
    c.st_(c.a[10] + 0x60, 1, c.a[3]);
}

/// Mileena HP held and released (move_table_3 29h; the sais); action 24h then 604h, attack 17h (seen: moves/mileena_sais, HP held 200 frames); released in the air:
pub fn mileena_sais(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    if c.call(super::sound::char_sound, 0xFFA9_DDC0) {
        return;
    }
    if c.call(super::obj::fighter_grounded, 0xFFA9_DDF0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return mileena_sais_e0a0(c);
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x24);
    if c.call(super::proj::move_begin_action_flip, 0xFFA9_DE50) {
        return;
    }
    c.a[9] = c.movi(0x14);
    if c.call(super::fighter::char_anim_alt_at, 0xFFA9_DEA0) {
        return;
    }
    c.a[0] = c.movi(0x7);
    if c.call(super::process::process_sleep, 0xFFA9_DEF0) {
        return;
    }
    mileena_sais_b(c);
}

pub fn mileena_sais_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA9_DF00, 0xFF9B_B540);  // anim_play
}

pub fn mileena_sais_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA9_E430);
    if c.call(super::fighter::spawn_side_proc, 0xFFA9_DFD0) {
        return;
    }
    c.st_(c.a[0] + 0xC0, 1, c.a[8]);
    c.a[0] = c.movi(0x604);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x25);
    if c.call(super::process::process_sleep, 0xFFA9_E080) {
        return;
    }
    mileena_sais_d(c);
}

pub fn mileena_sais_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_60A0);
}

fn mileena_sais_e0a0(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x25);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::proj::move_begin_air_flip, 0xFFA9_E110) {
        return;
    }
    c.a[9] = c.movi(0x14);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA9_E160) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA9_E190) {
        return;
    }
    c.a[0] = c.movi(0x5);
    if c.call(super::process::process_sleep, 0xFFA9_E1E0) {
        return;
    }
    mileena_sais_e(c);
}

pub fn mileena_sais_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA9_E1F0, 0xFF9B_B540);  // anim_play
}

pub fn mileena_sais_f(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA9_E3E0);
    if c.call(super::fighter::spawn_side_proc, 0xFFA9_E2C0) {
        return;
    }
    c.st_(c.a[0] + 0xC0, 1, c.a[8]);
    c.a[0] = c.movi(0x5);
    if c.call(super::process::process_sleep, 0xFFA9_E330) {
        return;
    }
    mileena_sais_g(c);
}

pub fn mileena_sais_g(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA9_E340, 0xFF9B_B540);  // anim_play
}

pub fn mileena_sais_h(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_8500);
}

/// Kano: LK held 40h+ frames and released (kano_lk_up -> stub FF9D74D0 -> move_table_2 0):
pub fn kano_cannonball(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA6_1400, 0xFFA5_F110) {  // move_begin_jmp2
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::sound::char_sound_jmp, 0xFFA5_F140) {
        return;
    }
    if c.call(super::obj::flags_set_8, 0xFFA5_F170) {
        return;
    }
    c.a[0] = c.movi(0x20B);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x000A_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA5_F210) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x10);
    if c.call(super::obj::obj_nudge, 0xFFA5_F270) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    if c.call(super::misc::char_anim_jmp, 0xFFA5_F2B0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFA5_F310) {
        return;
    }
    c.a[11] = c.movi(0x1A);
    kano_cannonball_f330(c);
}

fn kano_cannonball_f330(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_F380) {
        return;
    }
    kano_cannonball_b(c);
}

pub fn kano_cannonball_b(c: &mut Ctx) {
    c.cmp(c.a[11], 0x14);
    if c.cc(Cc::Hi) {
        return kano_cannonball_f410(c);
    }
    c.a[0] = c.movi(0x13);
    if c.call(super::hit::attack_check, 0xFFA5_F400) {
        return;
    }
    if c.cc(Cc::Lo) {
        return kano_cannonball_f4d0(c);
    }
    kano_cannonball_f410(c);
}

fn kano_cannonball_f410(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA5_F440) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return kano_cannonball_f330(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFA5_F480) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFA5_F4B0) {
        return;
    }
    super::jump_ptr(c, 0xFFA6_13D0);
}

fn kano_cannonball_f4d0(c: &mut Ctx) {
    c.a[0] = c.movi(0x602);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x0007_0008);
    if c.call(super::sound::sound_call_half, 0xFFA5_F570) {
        return;
    }
    c.a[0] = c.movi(0x0005_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.b[2] = c.mov(c.b[2]);
    if c.cc(Cc::Eq) {
        return kano_cannonball_f650(c);
    }
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    kano_cannonball_f650(c);
}

fn kano_cannonball_f650(c: &mut Ctx) {
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x2);
    super::pstk_call(c, 0xFFA5_F680, 0xFF9B_41E0);  // fighter_jump0
}

pub fn kano_cannonball_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);  // land_begin
}

/// the bomb: each frame anim_tick, yvel += 0.8 until it lands (bounce sound 8 / 9 in turn); A11 >= 0:
pub fn cyrax_bomb_bounce(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    cyrax_bomb_bounce_bff0(c);
}

fn cyrax_bomb_bounce_bff0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_C040) {
        return;
    }
    cyrax_bomb_bounce_b(c);
}

pub fn cyrax_bomb_bounce_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_C070) {
        return;
    }
    c.a[11] = c.sub(c.a[11], 0x1);
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x8000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    if c.cc(Cc::Mi) {
        return cyrax_bomb_bounce_bff0(c);
    }
    c.a[5] = c.ld(c.a[8] + 0xB0, 0);
    c.a[6] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[5], c.a[6]);
    if c.cc(Cc::Lt) {
        return cyrax_bomb_bounce_bff0(c);
    }
    c.a[0] = c.movk(0x8);
    c.a[2] = c.ld(c.a[13] + 0x230, 0);
    c.a[2] = c.xor(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return cyrax_bomb_bounce_c1e0(c);
    }
    c.a[0] = c.movk(0x9);
    cyrax_bomb_bounce_c1e0(c);
}

fn cyrax_bomb_bounce_c1e0(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[2]);
    if c.call(super::misc::char_sound_stub, 0xFFAA_C220) {
        return;
    }
    c.a[11] = c.mov(c.a[11]);
    if c.cc(Cc::Mi) {
        return cyrax_bomb_bounce_c(c);
    }
    c.jump = Some(c.a[10]);
}

pub fn cyrax_bomb_bounce_c(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFAA_C280) {
        return;
    }
    c.a[11] = c.movi(0x40);
    cyrax_bomb_bounce_c2a0(c);
}

fn cyrax_bomb_bounce_c2a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_C2F0) {
        return;
    }
    cyrax_bomb_bounce_d(c);
}

pub fn cyrax_bomb_bounce_d(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_C320) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return cyrax_bomb_bounce_c2a0(c);
    }
    c.a[0] = c.ld(0x0106_2130, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFAB_60D0);
    }
    if c.call(super::obj::opp_is_boss, 0xFFAA_C3B0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
    }
    c.a[0] = c.movk(0xA);
    if c.call(super::combo::spawn_misc_proc, 0xFFAA_C410) {
        return;
    }
    c.a[0] = c.movk(0xA);
    if c.call(super::misc::char_sound_stub, 0xFFAA_C440) {
        return;
    }
    if c.call(super::obj::flags_no_shadow, 0xFFAA_C470) {
        return;
    }
    c.a[0] = c.movi(0x8);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    c.a[11] = c.movk(0x5);
    cyrax_bomb_bounce_c4c0(c);
}

fn cyrax_bomb_bounce_c4c0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_C510) {
        return;
    }
    cyrax_bomb_bounce_e(c);
}

pub fn cyrax_bomb_bounce_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x15);
    if c.call(super::hit::attack_check, 0xFFAA_C550) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return cyrax_bomb_bounce_c4c0(c);
    }
    super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
}

/// +5
pub fn partner_exit_right(c: &mut Ctx) {
    c.a[11] = c.movi(0x0005_0000);
    partner_exit_right_b(c);
}

pub fn partner_exit_right_b(c: &mut Ctx) {
    c.st_(c.a[13] + 0x140, 1, c.a[0]);
    if c.call(super::input::fighter_stance, 0xFFB6_00B0) {
        return;
    }
    c.a[10] = c.movi(0x40);
    partner_exit_right_00d0(c);
}

fn partner_exit_right_00d0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB6_0120) {
        return;
    }
    partner_exit_right_c(c);
}

pub fn partner_exit_right_c(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB6_0150) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return partner_exit_right_00d0(c);
    }
    c.st_(c.a[8] + 0x40, 1, c.a[11]);
    let src = c.a[8] + 0xB0;
    let dst = c.a[13] + 0x200;
    c.mvm(src, dst, 0);
    c.a[9] = c.movi(0x1B);
    if c.call(super::obj::char_anim, 0xFFB6_0200) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[6] = c.clr();
    c.a[10] = c.movi(0x8000);
    super::pstk_call(c, 0xFFB6_0280, 0xFF9B_48E0);  // fighter_fall
}

pub fn partner_exit_right_d(c: &mut Ctx) {
    c.a[2] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_35B0, 0xFFB6_0330) {  // partner_obj_remove
        return;
    }
    c.a[0] = c.movi(0x801);
    if c.call(super::misc::obj_kill_id, 0xFFB6_0380) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn unref_price_text(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 6]);
    c.a[2] = c.clr();
    c.a[0] = c.movi(0x12);
    if c.call(super::cmos::adj_get, 0xFFB9_4A50) {
        return;
    }
    if c.cc(Cc::Ne) {
        return unref_price_text_4e50(c);
    }
    c.a[0] = c.movi(0x11);
    if c.call(super::cmos::adj_get, 0xFFB9_4AB0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return unref_price_text_4b20(c);
    }
    c.a[1] = c.mov(c.a[0]);
    if c.call(super::misc::credits_get_checked, 0xFFB9_4AF0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return unref_price_text_4b20(c);
    }
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Hs) {
        return unref_price_text_4e50(c);
    }
    unref_price_text_4b20(c);
}

fn unref_price_text_4b20(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::cmos::adj_get, 0xFFB9_4B70) {
        return;
    }
    if super::call_ptr(c, 0xFFBB_8270, 0xFFB9_4BA0) {  // adj1_apply
        return;
    }
    c.a[2] = c.ld(c.a[6] + 0x190, 1);
    if c.cc(Cc::Eq) {
        return unref_price_text_4e50(c);
    }
    c.a[8] = c.movi(0xFFB9_44D0);
    if c.call(super::text::text_block_load, 0xFFB9_4C30) {
        return;
    }
    c.mmtm_sp(&[0, 1, 2]);
    c.a[0] = c.clr();
    unref_price_text_4c60(c);
}

fn unref_price_text_4c60(c: &mut Ctx) {
    loop {
        let a = c.a[2];
        c.a[2] = c.a[2].wrapping_add(c.fsize(1));
        c.a[1] = c.ld(a, 1);
        if c.cc(Cc::Eq) {
            return unref_price_text_4ca0(c);
        }
        c.a[0] = c.add(c.a[0], 0x1);
        continue;
    }
}

fn unref_price_text_4ca0(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 0x4);
    c.a[0] = c.add(c.a[0], 0xFFB9_4590);
    c.a[9] = c.ld(c.a[0], 0);
    c.a[9] = c.sll(c.a[9], 0x10);
    c.a[9] = c.add(c.a[9], 0xC3);
    c.mmfm_sp(&[0, 1, 2]);
    unref_price_text_4d40(c);
}

fn unref_price_text_4d40(c: &mut Ctx) {
    let a = c.a[2];
    c.a[2] = c.a[2].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return unref_price_text_4e30(c);
    }
    super::pstk_call(c, 0xFFB9_4D60, 0xFFB6_C200);  // text_print
}

pub fn unref_price_text_b(c: &mut Ctx) {
    c.a[9] = c.srl(c.a[9], 0x10);
    c.a[9] = c.sll(c.a[9], 0x10);
    c.a[9] = c.add(c.a[9], 0x000F_00C2);
    unref_price_text_4d40(c);
}

fn unref_price_text_4e30(c: &mut Ctx) {
    c.a[2] = c.movk(0x1);
    unref_price_text_4e60(c);
}

fn unref_price_text_4e50(c: &mut Ctx) {
    c.a[2] = c.clr();
    unref_price_text_4e60(c);
}

fn unref_price_text_4e60(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 6]);
}

/// jax_lk_up's release check (move_table_1 7): action 113h; then 604h (seen: moves/jax_lk_hold, LK held 250 frames)
pub fn jax_lk_hold(c: &mut Ctx) {
    c.a[1] = c.movi(0x113);
    if c.call(super::moves::move_begin_action_jmp, 0xFFAC_5900) {
        return;
    }
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim_alt, 0xFFAC_5940) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_5950, 0xFF9B_B540);  // anim_play
}

pub fn jax_lk_hold_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFAC_5A10) {
        return;
    }
    jax_lk_hold_c(c);
}

pub fn jax_lk_hold_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::sound::sound_call, 0xFFAC_5A60) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_5AA0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAC_5AB0, 0xFF9B_B540);  // anim_play
}

pub fn jax_lk_hold_d(c: &mut Ctx) {
    c.mmtm_sp(&[10, 11]);
    if c.call(super::obj::opp_grounded, 0xFFAC_5B70) {
        return;
    }
    if c.cc(Cc::Lo) {
        return jax_lk_hold_5c70(c);
    }
    if c.call(super::obj::opp_is_boss, 0xFFAC_5BB0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return jax_lk_hold_5c70(c);
    }
    c.a[0] = c.movi(0x15);
    if c.call(super::obj::damage_opponent, 0xFFAC_5C10) {
        return;
    }
    c.a[7] = c.movi(0xFFAE_CE30);
    if c.call(super::throw::opp_set_entry, 0xFFAC_5C70) {
        return;
    }
    jax_lk_hold_5c70(c);
}

fn jax_lk_hold_5c70(c: &mut Ctx) {
    c.a[11] = c.movi(0x0009_000E);
    if c.call(super::attack::shake_screen, 0xFFAC_5CD0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::moves::char_sound_jmp2, 0xFFAC_5D00) {
        return;
    }
    c.mmfm_sp(&[10, 11]);
    c.a[1] = c.movi(0x604);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAC_5D70, 0xFF9B_B540);  // anim_play
}

pub fn jax_lk_hold_e(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFAC_5E10) {
        return;
    }
    super::jump_ptr(c, 0xFF82_0420);  // stand_up
}

/// Cyrax F F +HK with LK held (cyrax_hk's inline check FF9D97F0, move_table_3 0Fh): the far
pub fn cyrax_ff_hk(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFAA_BCF0);
    cyrax_ff_hk_b(c);
}

pub fn cyrax_ff_hk_b(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0xD);
    if c.call(super::proj::move_begin_action_flip, 0xFFAA_B760) {
        return;
    }
    super::pstk_call(c, 0xFFAA_B760, 0xFFAB_17D0);  // alt_anim0_rate4
}

pub fn cyrax_ff_hk_c(c: &mut Ctx) {
    c.a[3] = c.clr();
    c.a[0] = c.ld(0x0106_A0A0, 1);
    cyrax_ff_hk_b810(c);
}

fn cyrax_ff_hk_b810(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[0] + 0x20, 0);
    c.cmp(c.a[1], 0x20);
    if c.cc(Cc::Ne) {
        return cyrax_ff_hk_b870(c);
    }
    c.a[3] = c.add(c.a[3], 0x1);
    cyrax_ff_hk_b870(c);
}

fn cyrax_ff_hk_b870(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[0], 1);
    if c.cc(Cc::Ne) {
        return cyrax_ff_hk_b810(c);
    }
    c.cmp(c.a[3], 0x2);
    if c.cc(Cc::Hs) {
        return cyrax_ff_hk_bc00(c);
    }
    c.a[0] = c.movi(0x0700_0800);
    if c.call(super::misc::side_word, 0xFFAA_B920) {
        return;
    }
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_find, 0xFFAA_B970) {
        return;
    }
    if c.cc(Cc::Ne) {
        return cyrax_ff_hk_bc00(c);
    }
    c.mmtm_sp(&[9, 11]);
    c.a[9] = c.movk(0x4);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_B9D0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if c.call(super::spear::attached_obj_create, 0xFFAA_BA00) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objlist::obj_insert, 0xFFAA_BA40) {
        return;
    }
    c.mmfm_sp(&[9, 11]);
    c.a[5] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_97E0, 0xFFAA_BAA0) {  // z_set_51_a5
        return;
    }
    c.a[5] = c.mov(c.a[10]);
    c.a[0] = c.movi(0x0);
    c.a[1] = c.movi(0x28);
    if c.call(super::spear::obj_nudge_a5, 0xFFAA_BB20) {
        return;
    }
    c.a[7] = c.mov(c.a[11]);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_BB50) {
        return;
    }
    if c.call(super::fighter::action_604, 0xFFAA_BB80) {
        return;
    }
    c.a[0] = c.movi(0x16);
    if c.call(super::process::process_sleep, 0xFFAA_BBD0) {
        return;
    }
    cyrax_ff_hk_d(c);
}

pub fn cyrax_ff_hk_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_18B0);  // alt_anim0_play4
}

fn cyrax_ff_hk_bc00(c: &mut Ctx) {
    if c.call(super::fighter::action_604, 0xFFAA_BC30) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFAA_BC80) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_18B0);  // alt_anim0_play4
}

/// misc_proc_table 32h (throw_begin, with kode flag 2: kode 010010; seen moves/throw_praise): after 45h frames a random "OUTSTANDING THROW !" / "SUPERB THROW !" ... with its sound, 40h frames
pub fn throw_praise(c: &mut Ctx) {
    c.a[0] = c.movi(0x208);
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    c.a[0] = c.movi(0x45);
    if c.call(super::process::process_sleep, 0xFFB3_BE90) {
        return;
    }
    throw_praise_b(c);
}

pub fn throw_praise_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB3_BED0) {  // random
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[0] = c.sll(c.a[0], 0x6);
    c.a[0] = c.add(c.a[0], 0xFFB3_C350);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    if c.call(super::sound::sound_call, 0xFFB3_BF70) {
        return;
    }
    c.a[6] = c.ld(0x0105_DC30, 1);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[6]);
    c.a[0] = c.clr();
    c.st_(0x0105_DC30, 1, c.a[0]);
    c.a[9] = c.movi(0x00ED_00C8);
    super::pstk_call(c, 0xFFB3_C020, 0xFFB6_2FE0);  // text_style_c
}

pub fn throw_praise_c(c: &mut Ctx) {
    c.a[3] = c.ld(0x0105_DC30, 1);
    c.mmfm_sp(&[6]);
    c.st_(0x0105_DC30, 1, c.a[6]);
    c.a[0] = c.movi(0x208);
    c.a[1] = c.movi(0x1000);
    c.a[4] = c.mov(c.a[3]);
    throw_praise_c160(c);
}

fn throw_praise_c160(c: &mut Ctx) {
    loop {
        c.st_(c.a[4] + 0x1C0, 0, c.a[0]);
        c.st_(c.a[4] + 0xD0, 0, c.a[1]);
        c.a[5] = c.mov(c.a[4]);
        c.a[4] = c.ld(c.a[4], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[1] = c.clr();
        c.a[0] = c.ld(0x0105_DC10, 1);
        c.st_(0x0105_DC10, 1, c.a[1]);
        c.st_(c.a[5], 1, c.a[0]);
        c.st_(0x0105_DC10, 1, c.a[3]);
        c.a[0] = c.movi(0x40);
        if c.call(super::process::process_sleep, 0xFFB3_C2D0) {
            return;
        }
        return throw_praise_d(c);
    }
}

pub fn throw_praise_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x208);
    if c.call(super::misc::obj_kill_id, 0xFFB3_C320) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// its projectile: anim 24h, projectile_hit 13h / 14h / 14h, then 10.0 forward, projectile_fly 12h
pub fn unref_move3_08_proj_proc(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    if c.call(super::obj::char_anim_skip, 0xFFAA_E620) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_E650) {
        return;
    }
    c.a[0] = c.movi(0x13);
    if c.call(super::attack::projectile_hit, 0xFFAA_E690) {
        return;
    }
    if c.cc(Cc::Lo) {
        return unref_move3_08_proj_proc_e980(c);
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAA_E6F0) {
        return;
    }
    unref_move3_08_proj_proc_b(c);
}

pub fn unref_move3_08_proj_proc_b(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFAA_E720) {
        return;
    }
    c.a[0] = c.movi(0x14);
    if c.call(super::attack::projectile_hit, 0xFFAA_E760) {
        return;
    }
    if c.cc(Cc::Lo) {
        return unref_move3_08_proj_proc_e980(c);
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAA_E7C0) {
        return;
    }
    unref_move3_08_proj_proc_c(c);
}

pub fn unref_move3_08_proj_proc_c(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFAA_E7F0) {
        return;
    }
    c.a[0] = c.movi(0x14);
    if c.call(super::attack::projectile_hit, 0xFFAA_E830) {
        return;
    }
    if c.cc(Cc::Lo) {
        return unref_move3_08_proj_proc_e980(c);
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAA_E890) {
        return;
    }
    unref_move3_08_proj_proc_d(c);
}

pub fn unref_move3_08_proj_proc_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x000A_0000);
    c.a[1] = c.movk(0x4);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_E8F0) {
        return;
    }
    c.a[11] = c.movi(0x12);
    super::pstk_call(c, 0xFFAA_E910, 0xFFAB_4A20);  // projectile_fly
}

fn unref_move3_08_proj_proc_e980(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFAA_E9B0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF06);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFFAB_5710, 0xFFAA_EA00) {  // unref_move_to_opp_keep_y
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x3);
    if c.call(super::throw::char_anim_segment, 0xFFAA_EA60) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAA_EA70, 0xFF9B_B540);  // anim_play
}

pub fn unref_move3_08_proj_proc_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
}

/// 308h (angled jump)
pub fn cpu_vs_jump_in(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2270, 0);
    if c.cc(Cc::Eq) {
        return cpu_vs_jump_in_df40(c);
    }
    c.a[0] = c.ld(0x0106_2BD0, 0);
    c.cmp(c.a[0], 0xA);
    if c.cc(Cc::Hi) {
        return cpu_vs_jump_in_dfb0(c);
    }
    cpu_vs_jump_in_df40(c);
}

fn cpu_vs_jump_in_df40(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB2_DE00);
    if c.call(super::misc::cpu_chance, 0xFFB2_DF90) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
    }
    cpu_vs_jump_in_dfb0(c);
}

fn cpu_vs_jump_in_dfb0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x40, 1);
    if c.cc(Cc::Eq) {
        return cpu_vs_jump_in_e130(c);
    }
    if c.call(super::cpu::opp_approaching, 0xFFB2_E030) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_E630);  // cpu_vs_rising_jump
    }
    if c.call(super::cpu::opp_back_to_edge, 0xFFB2_E060) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_EBE0);
    }
    if c.call(super::obj::x_distance, 0xFFB2_E0A0) {
        return;
    }
    c.cmp(c.a[3], 0x60);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_33F0);  // cpu_jump_punch_in
    }
    c.cmp(c.a[3], 0xB0);
    if c.cc(Cc::Lo) {
        return cpu_vs_jump_in_e180(c);
    }
    super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
}

fn cpu_vs_jump_in_e130(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x160, 0, c.a[0]);
    super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
}

fn cpu_vs_jump_in_e180(c: &mut Ctx) {
    if c.call(super::cpu::cpu_opp_ninja_run, 0xFFB2_E1A0) {
        return;
    }
    c.a[0] = c.movk(0x6);
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[1], 0x4);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB2_E5A0);
    }
    c.a[0] = c.movk(0x19);
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[1], 0x5);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB2_E5A0);
    }
    c.a[0] = c.movk(0x16);
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[1], 0xD);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB2_E4F0);
    }
    super::jump_ptr(c, 0xFFB2_3B00);  // cpu_projectile
}

/// Cyrax LP during his cyrax_bl_air leap, within 30h / 50h of the opponent (cyrax_lp): air_throw_begin,
pub fn cyrax_air_throw(c: &mut Ctx) {
    c.a[9] = c.movk(0x6);
    c.a[11] = c.movi(0x41);
    if super::call_ptr(c, 0xFFAB_F1B0, 0xFFAB_8330) {  // air_throw_begin
        return;
    }
    if c.call(super::obj::opp_to_me_flip, 0xFFAB_8360) {
        return;
    }
    if c.call(super::misc::anim_step_both, 0xFFAB_8390) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFAB_83E0) {
        return;
    }
    cyrax_air_throw_b(c);
}

pub fn cyrax_air_throw_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_83F0, 0xFF9B_C550);  // anim_play_c
}

pub fn cyrax_air_throw_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_CFA0);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_84B0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFAB_8500) {
        return;
    }
    super::proj::air_move_drop(c);
}

/// Sindel D F +LK (move_table_3 Dh), actions -; only in the air: action Bh, the air fireball (seen: moves/sindel_air)
pub fn sindel_df_lk(c: &mut Ctx) {
    let src = c.a[13] + 0x1F0;
    let dst = c.a[13] + 0x2B0;
    c.mvm(src, dst, 0);
    c.a[10] = c.clr();
    if c.call(super::proj::move_begin_air_flip, 0xFFAA_D540) {
        return;
    }
    c.a[1] = c.movi(0xB);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[0] = c.movk(0x2);
    if c.call(super::misc::char_sound_stub, 0xFFAA_D5B0) {
        return;
    }
    c.a[9] = c.movk(0x7);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_D5E0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAA_D5F0, 0xFF9B_B540);  // anim_play
}

pub fn sindel_df_lk_b(c: &mut Ctx) {
    c.a[11] = c.ld(c.a[13] + 0x190, 1);
    c.a[7] = c.movi(0xFFAA_D9A0);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_D6D0) {
        return;
    }
    c.st_(c.a[13] + 0x190, 1, c.a[11]);
    c.a[0] = c.movi(0x0106_2B80);
    if c.call(super::obj::stamp_frame, 0xFFAA_D750) {
        return;
    }
    if c.call(super::fighter::action_604, 0xFFAA_D770) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFAA_D780, 0xFF9B_B540);  // anim_play
}

pub fn sindel_df_lk_c(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFAA_D820) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAA_D830, 0xFF9B_B540);  // anim_play
}

pub fn sindel_df_lk_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x0001_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x2B0, 0);
    c.cmp(c.a[0], 0x203);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFAC_CBD0);
    }
    c.a[0] = c.movk(0xB);
    super::jump_ptr(c, 0xFFA4_E4D0);  // move_dispatch_2
}

/// MOVI A7 at FFAAD680 (CALLR  spawn_side_proc MOVE   A11,*A13(190h),1)
pub fn sindel_df_lk_proc(c: &mut Ctx) {
    if c.call(super::proj::attack_obj_3f, 0xFFAA_D9C0) {
        return;
    }
    c.a[8] = c.mov(c.a[10]);
    c.a[9] = c.movi(0x3F);
    if c.call(super::obj::char_anim, 0xFFAA_DA20) {
        return;
    }
    c.a[11] = c.movi(0x12);
    super::pstk_call(c, 0xFFAA_DA40, 0xFFAA_E0D0);  // sindel_df_lk_window
}

pub fn sindel_df_lk_proc_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAA_DAB0, 0xFFAA_E0D0);  // sindel_df_lk_window
}

pub fn sindel_df_lk_proc_c(c: &mut Ctx) {
    c.a[11] = c.movi(0x13);
    super::pstk_call(c, 0xFFAA_DB40, 0xFFAA_E0D0);  // sindel_df_lk_window
}

pub fn sindel_df_lk_proc_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    c.a[1] = c.mov(c.a[0]);
    if c.call(super::obj::obj_nudge, 0xFFAA_DC00) {
        return;
    }
    super::pstk_call(c, 0xFFAA_DC00, 0xFFAA_E0D0);  // sindel_df_lk_window
}

pub fn sindel_df_lk_proc_e(c: &mut Ctx) {
    c.a[11] = c.movi(0x14);
    c.a[0] = c.movi(0x0008_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[1] = c.movk(0x4);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_DD10) {
        return;
    }
    c.a[6] = c.movi(0xFFAA_DDC0);
    super::pstk_call(c, 0xFFAA_DD40, 0xFFAB_4A30);  // projectile_fly_with
}

pub fn sindel_df_lk_proc_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAA_E1F0);
}

pub fn unref_winner_medal(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_22A0, 0);
    if c.cc(Cc::Eq) {
        return unref_winner_medal_4980(c);
    }
    c.a[7] = c.movi(0x0106_09A0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return unref_winner_medal_44f0(c);
    }
    c.a[7] = c.movi(0x0106_1550);
    unref_winner_medal_44f0(c);
}

fn unref_winner_medal_44f0(c: &mut Ctx) {
    c.a[7] = c.ld(c.a[7], 0);
    c.cmp(c.a[7], 0x1);
    if c.cc(Cc::Ne) {
        return unref_winner_medal_4980(c);
    }
    c.a[4] = c.movi(0x0010_000D);
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return unref_winner_medal_45f0(c);
    }
    c.a[4] = c.movi(0x0010_0153);
    unref_winner_medal_45f0(c);
}

fn unref_winner_medal_45f0(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD5_C5F0);
    if c.call(super::create::obj_create_at, 0xFFA7_4650) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA7_4680) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA7_4BE0);
    if c.call(super::process::process_create, 0xFFA7_4700) {
        return;
    }
    c.a[6] = c.movi(0x22);
    c.a[8] = c.movi(0xFFA7_49B0);
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.a[7] = c.movi(0x0106_22F0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return unref_winner_medal_4830(c);
    }
    c.a[7] = c.movi(0x0106_2300);
    c.a[6] = c.movi(0x16C);
    unref_winner_medal_4830(c);
}

fn unref_winner_medal_4830(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[7], 0);
    c.st_(0x0106_2240, 1, c.a[0]);
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Hs) {
        return unref_winner_medal_48d0(c);
    }
    c.a[8] = c.movi(0xFFA7_4AD0);
    unref_winner_medal_48d0(c);
}

fn unref_winner_medal_48d0(c: &mut Ctx) {
    if c.call(super::text::text_block_load, 0xFFA7_4900) {
        return;
    }
    c.a[9] = c.movx(c.a[6], c.a[9]);
    super::pstk_call(c, 0xFFA7_4910, 0xFFB6_C200);  // text_print
}

fn unref_winner_medal_4980(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA7_49A0);
}

/// scorpion_fatality_b: alt anims, anim_play_n 50002h, an object (alt anim 0Eh)
pub fn scorpion_fat_b_anim(c: &mut Ctx) {
    c.a[9] = c.movk(0xD);
    if c.call(super::obj::char_anim_alt, 0xFFA0_0620) {
        return;
    }
    c.a[0] = c.movi(0x0005_0002);
    super::pstk_call(c, 0xFFA0_0650, 0xFF9B_B840);  // anim_play_n
}

pub fn scorpion_fat_b_anim_b(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[9] = c.movi(0xE);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA0_0730) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFFA0_0770) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA0_07C0) {
        return;
    }
    c.a[0] = c.movi(0x64);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.a[0] = c.movi(0xFFFF_FFF8);
    c.a[1] = c.movi(0xFFFF_FFF4);
    if c.call(super::obj::obj_nudge, 0xFFA0_0870) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_08A0) {
        return;
    }
    c.st_(c.a[13] + 0x250, 1, c.a[8]);
    c.st_(c.a[8] + 0x20, 1, c.a[9]);
    c.mmfm_sp(&[8, 9]);
    c.a[0] = c.movi(0x0005_0002);
    c.a[0] = c.movi(0x0005_0004);
    super::pstk_call(c, 0xFFA0_0960, 0xFF9B_B840);  // anim_play_n
}

pub fn scorpion_fat_b_anim_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA0_09F0);
}

/// spawn_misc_proc 1Eh, sounds 81h and 36h, char = 16h (fighter and p1/p2_char),
pub fn human_smoke_morph(c: &mut Ctx) {
    c.a[0] = c.movi(0x1E);
    if c.call(super::combo::spawn_misc_proc, 0xFF82_78C0) {
        return;
    }
    c.a[0] = c.movi(0x81);
    if c.call(super::sound::sound_call, 0xFF82_7910) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFF82_7960) {
        return;
    }
    human_smoke_morph_b(c);
}

pub fn human_smoke_morph_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x36);
    if c.call(super::sound::sound_call, 0xFF82_79B0) {
        return;
    }
    c.a[0] = c.movk(0x16);
    c.a[2] = c.movi(0x0106_0A30);
    c.a[1] = c.ld(0x0106_09D0, 1);
    c.cmp(c.a[8], c.a[1]);
    if c.cc(Cc::Eq) {
        return human_smoke_morph_7a70(c);
    }
    c.a[2] = c.movi(0x0106_15E0);
    human_smoke_morph_7a70(c);
}

fn human_smoke_morph_7a70(c: &mut Ctx) {
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    c.st_(c.a[2], 0, c.a[0]);
    if c.call(super::fighter::char_palette_set, 0xFF82_7AD0) {
        return;
    }
    if c.call(super::combo::fighter_palette, 0xFF82_7B00) {
        return;
    }
    if c.call(super::fighter::stand_on_floor, 0xFF82_7B30) {
        return;
    }
    if c.call(super::combo::flags_200_by_char, 0xFF82_7B60) {
        return;
    }
    let src = c.a[8] + 0xB0;
    let dst = c.a[13] + 0x200;
    c.mvm(src, dst, 0);
    c.a[9] = c.clr();
    if c.call(super::fighter::char_anim_at, 0xFF82_7BD0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF82_7C20) {
        return;
    }
    human_smoke_morph_c(c);
}

pub fn human_smoke_morph_c(c: &mut Ctx) {
    c.a[9] = c.movi(0x0005_000D);
    super::pstk_call(c, 0xFF82_7C50, 0xFF9B_B100);  // char_anim_play
}

pub fn human_smoke_morph_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFF82_7D10) {
        return;
    }
    human_smoke_morph_e(c);
}

pub fn human_smoke_morph_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_F7A0);
}

/// Kitana and on
pub fn cpu_air_default(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0x70);
    super::pstk_call(c, 0xFFB2_EB50, 0xFFB2_2A40);  // cpu_run_to
}

pub fn cpu_air_default_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_6390);
}

pub fn cpu_air_default_c(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_EC10) {
        return;
    }
    c.cmp(c.a[3], 0x48);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_6670);  // cpu_uppercut
    }
    c.cmp(c.a[3], 0x88);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_33F0);  // cpu_jump_punch_in
    }
    c.cmp(c.a[3], 0xC0);
    if c.cc(Cc::Hi) {
        return cpu_air_default_eda0(c);
    }
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0xFFB2_EEE0);
    super::pstk_call(c, 0xFFB2_ED10, 0xFFB2_4FE0);  // cpu_wait_until
}

pub fn cpu_air_default_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_3B00);  // cpu_projectile
}

fn cpu_air_default_eda0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F4);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB2_EDF0) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_3B00);  // cpu_projectile
    }
    c.a[10] = c.movi(0x80);
    c.a[11] = c.movi(0xA0);
    super::pstk_call(c, 0xFFB2_EE50, 0xFFB2_2890);  // cpu_walk_to
}

pub fn cpu_air_default_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// cpu_vs_jump_attack answer: opponent coming / within 40h / attacking -> cpu_block_now, else cpu_projectile_go; airborne low opponent -> FFB372E0
pub fn cpu_ans_121(c: &mut Ctx) {
    if c.call(super::cpu::opp_approaching, 0xFFB3_6E50) {
        return;
    }
    if c.cc(Cc::Lo) {
        return cpu_ans_121_6f30(c);
    }
    if c.call(super::obj::x_distance, 0xFFB3_6E90) {
        return;
    }
    c.cmp(c.a[3], 0x40);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
    }
    if c.call(super::cpu::opp_attack_test, 0xFFB3_6EF0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_3B30);  // cpu_projectile_go
    }
    super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
}

fn cpu_ans_121_6f30(c: &mut Ctx) {
    if c.call(super::cpu::opp_attack_test, 0xFFB3_6F50) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
    }
    if c.call(super::obj::x_distance, 0xFFB3_6FA0) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x60, 1);
    if c.cc(Cc::Mi) {
        return super::jump_ptr(c, 0xFFB3_72E0);
    }
    if c.call(super::normals::opp_height, 0xFFB3_7060) {
        return;
    }
    c.cmp(c.a[0], 0x28);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB3_72E0);
    }
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0xFFB3_7210);
    super::pstk_call(c, 0xFFB3_70E0, 0xFFB2_4FE0);  // cpu_wait_until
}

pub fn cpu_ans_121_b(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_7170) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB3_A090);
    }
    if c.call(super::obj::opp_grounded_jmp, 0xFFB3_71D0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB3_A090);
    }
    super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
}

pub fn unref_fight_list(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.cc(Cc::Mi) {
        return super::jump_ptr(c, 0xFF80_DF00);
    }
    c.st_(0x0106_0A30, 0, c.a[0]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    c.st_(0x0106_15E0, 0, c.a[0]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[11]);
    c.a[0] = c.clr();
    c.st_(0x0106_2290, 0, c.a[0]);
    c.a[0] = c.not(c.a[0]);
    c.st_(0x0106_2AF0, 0, c.a[0]);
    super::pstk_call(c, 0xFF80_CE20, 0xFF80_D0A0);  // round_setup
}

pub fn unref_fight_list_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_CE90, 0xFF80_F120);  // round_outcome
}

pub fn unref_fight_list_c(c: &mut Ctx) {
    if c.call(super::round::match_win_count, 0xFF80_CF20) {
        return;
    }
    if c.call(super::hud::match_wins_show, 0xFF80_CF50) {
        return;
    }
    super::pstk_call(c, 0xFF80_CF50, 0xFF81_2810);  // finish_him_start
}

pub fn unref_fight_list_d(c: &mut Ctx) {
    if c.call(super::round::round_end_by_health, 0xFF80_CFE0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2230, 0, c.a[0]);
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x60);
    if c.call(super::process::process_sleep, 0xFF80_D090) {
        return;
    }
    unref_fight_list_e(c);
}

pub fn unref_fight_list_e(c: &mut Ctx) {
    unref_fight_list(c);
}

/// reptile_fatality_a's process: moved to the opponent (-C8h, flipped), objects from the char's list FF8C3F00 chained from obj_free (shake_obj) ...
pub fn reptile_fat_a_parts(c: &mut Ctx) {
    c.a[11] = c.ld(c.a[8] + 0xB0, 0);
    if c.call(super::obj::move_to_opponent, 0xFFA0_0280) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA0_02B0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF38);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFA0_0310) {
        return;
    }
    c.st_(c.a[8] + 0xB0, 0, c.a[11]);
    c.a[10] = c.mov(c.a[8]);
    if c.call(super::obj::flags_no_shadow, 0xFFA0_0370) {
        return;
    }
    c.a[0] = c.movi(0xFF8C_3F00);
    if c.call(super::obj::char_long, 0xFFA0_03D0) {
        return;
    }
    c.a[11] = c.ld(0x0106_08C0, 1);
    c.st_(c.a[13] + 0x230, 1, c.a[11]);
    c.a[9] = c.mov(c.a[11]);
    c.a[11] = c.movk(0xA);
    reptile_fat_a_parts_0440(c);
}

fn reptile_fat_a_parts_0440(c: &mut Ctx) {
    loop {
        let a = c.a[0];
        c.a[0] = c.a[0].wrapping_add(c.fsize(1));
        c.a[5] = c.ld(a, 1);
        if c.cc(Cc::Eq) {
            return super::jump_ptr(c, 0xFFA2_7EE0);
        }
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[0]);
        if c.call(super::create::obj_create, 0xFFA0_04B0) {
            return;
        }
        c.st_(c.a[9] + 0x20, 1, c.a[8]);
        c.a[9] = c.mov(c.a[8]);
        c.a[1] = c.mov(c.a[10]);
        c.a[0] = c.mov(c.a[8]);
        if c.call(super::objfx::obj_align_to, 0xFFA0_0530) {
            return;
        }
        if super::call_ptr(c, 0xFFA1_1D80, 0xFFA0_0550) {  // finisher_obj_palette
            return;
        }
        c.st_(c.a[8] + 0xC0, 1, c.a[11]);
        if c.call(super::objlist::obj_insert_a8, 0xFFA0_05A0) {
            return;
        }
        c.a[11] = c.sub(c.a[11], 0x1);
        c.mmfm_sp(&[0]);
        continue;
    }
}

/// MOVI A7 at FFA9DF70 (CALLA  spawn_side_proc MOVE   A8,*A0(C0h),1)
pub fn mileena_sais_proc2(c: &mut Ctx) {
    c.a[0] = c.movi(0x3A);
    c.a[1] = c.movi(0x16);
    mileena_sais_proc2_b(c);
}

pub fn mileena_sais_proc2_b(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[9] = c.movi(0x15);
    if c.call(super::obj::char_anim_alt, 0xFFA9_E4E0) {
        return;
    }
    if c.call(super::spear::attached_obj_create, 0xFFA9_E510) {
        return;
    }
    c.mmfm_sp(&[0, 1]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::obj::obj_nudge, 0xFFA9_E570) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objlist::obj_insert, 0xFFA9_E5B0) {
        return;
    }
    c.a[0] = c.movi(0x000B_0000);
    c.a[1] = c.movk(0x4);
    if c.call(super::objfx::set_xvel_forward, 0xFFA9_E620) {
        return;
    }
    c.a[1] = c.movk(0x3);
    c.a[11] = c.movi(0x17);
    c.a[10] = c.movk(0x3);
    super::pstk_call(c, 0xFFA9_E660, 0xFFAB_4A20);  // projectile_fly
}

pub fn mileena_sais_proc2_c(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFA9_E700) {
        return;
    }
    c.a[9] = c.movi(0x15);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA9_E750) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA9_E760, 0xFF9B_B540);  // anim_play
}

pub fn mileena_sais_proc2_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
}

/// (was graveyard_scale_obj; process 100h from unref_portal_block_start) the stone tower block (FFCE4A70, empty portrait window) zooms from the portal centre (scale 3.0 -> 1.0, 8/frame), holds 40h frames, back, repeat; scale A9, x / y from A5 (<< 8), scale 3000300h ...
pub fn unref_portal_block_zoom(c: &mut Ctx) {
    c.st_(c.a[8] + 0x180, 1, c.a[9]);
    c.a[11] = c.ld(c.a[5], 0);
    c.a[11] = c.sll(c.a[11], 0x8);
    c.a[10] = c.ld(c.a[5] + 0x10, 0);
    c.a[10] = c.sll(c.a[10], 0x8);
    c.a[9] = c.movi(0x0300_0300);
    if super::call_ptr(c, 0xFF95_C060, 0xFF95_BD10) {  // scale_center_pos
        return;
    }
    unref_portal_block_zoom_bd10(c);
}

fn unref_portal_block_zoom_bd10(c: &mut Ctx) {
    loop {
        c.st_(c.a[8] + 0x180, 1, c.a[9]);
        if super::call_ptr(c, 0xFF95_C060, 0xFF95_BD50) {  // scale_center_pos
            return;
        }
        c.a[0] = c.movi(0x1);
        if c.call(super::process::process_sleep, 0xFF95_BDA0) {
            return;
        }
        c.a[9] = c.sub(c.a[9], 0x0008_0008);
        c.cmp(c.a[9], 0x0100_0100);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.st_(c.a[8] + 0x180, 1, c.a[9]);
        if c.call(super::objfx::obj_center_x, 0xFF95_BE60) {
            return;
        }
        c.a[0] = c.movi(0x40);
        if c.call(super::process::process_sleep, 0xFF95_BEB0) {
            return;
        }
        c.a[9] = c.movi(0x0100_0100);
        return unref_portal_block_zoom_bee0(c);
    }
}

fn unref_portal_block_zoom_bee0(c: &mut Ctx) {
    loop {
        c.st_(c.a[8] + 0x180, 1, c.a[9]);
        if super::call_ptr(c, 0xFF95_C060, 0xFF95_BF20) {  // scale_center_pos
            return;
        }
        c.a[0] = c.movi(0x1);
        if c.call(super::process::process_sleep, 0xFF95_BF70) {
            return;
        }
        c.a[9] = c.add(c.a[9], 0x0008_0008);
        c.cmp(c.a[9], 0x0300_0300);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.st_(c.a[8] + 0x180, 1, c.a[9]);
        c.a[0] = c.movi(0x40);
        if c.call(super::process::process_sleep, 0xFF95_C050) {
            return;
        }
        return unref_portal_block_zoom_bd10(c);
    }
}

/// reptile_fatality_a: sound 25h, fat_anim_step_follow / fat_obj_step frames
pub fn reptile_fat_a_body(c: &mut Ctx) {
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFF9F_F8A0) {
        return;
    }
    if super::call_ptr(c, 0xFF9F_FD80, 0xFF9F_F8C0) {  // fat_anim_step_follow
        return;
    }
    c.a[11] = c.movk(0x5);
    reptile_fat_a_body_f8d0(c);
}

fn reptile_fat_a_body_f8d0(c: &mut Ctx) {
    loop {
        if super::call_ptr(c, 0xFF9F_FD80, 0xFF9F_F8F0) {  // fat_anim_step_follow
            return;
        }
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            continue;
        }
        if c.call(super::finish::fat_obj_step, 0xFF9F_F920) {
            return;
        }
        if super::call_ptr(c, 0xFF9F_FD80, 0xFF9F_F940) {  // fat_anim_step_follow
            return;
        }
        if c.call(super::finish::fat_obj_step, 0xFF9F_F960) {
            return;
        }
        if super::call_ptr(c, 0xFF9F_FD80, 0xFF9F_F980) {  // fat_anim_step_follow
            return;
        }
        if c.call(super::finish::fat_obj_step, 0xFF9F_F9A0) {
            return;
        }
        if super::call_ptr(c, 0xFF9F_FD80, 0xFF9F_F9C0) {  // fat_anim_step_follow
            return;
        }
        if c.call(super::finish::fat_obj_step, 0xFF9F_F9E0) {
            return;
        }
        if super::call_ptr(c, 0xFF9F_FD80, 0xFF9F_FA00) {  // fat_anim_step_follow
            return;
        }
        c.a[0] = c.movi(0x24);
        if c.call(super::sound::sound_call, 0xFF9F_FA50) {
            return;
        }
        if c.call(super::finish::opp_sound_group_9, 0xFF9F_FA70) {
            return;
        }
        c.a[0] = c.mov(c.a[10]);
        c.a[10] = c.ld(c.a[10] + 0x20, 1);
        if c.call(super::obj::obj_delete, 0xFF9F_FAD0) {
            return;
        }
        c.a[0] = c.ld(c.a[13] + 0x270, 1);
        let src = c.a[0] + 0xB0;
        let dst = c.a[0] + 0x20;
        c.mvm(src, dst, 0);
        c.a[1] = c.movi(0x5000);
        c.st_(c.a[0] + 0xB0, 0, c.a[1]);
        c.a[11] = c.movk(0x7);
        return reptile_fat_a_body_fb70(c);
    }
}

fn reptile_fat_a_body_fb70(c: &mut Ctx) {
    loop {
        if c.call(super::finish::reptile_fat_obj_step2, 0xFF9F_FB90) {
            return;
        }
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            continue;
        }
        return reptile_fat_a_body_b(c);
    }
}

pub fn reptile_fat_a_body_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF9F_FBC0);
}

/// anim_step, then 4 frames of attack_check A11 (hit -> FFAAE1F0)
pub fn sindel_df_lk_window(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFAA_E100) {
        return;
    }
    c.a[10] = c.movk(0x4);
    sindel_df_lk_window_e110(c);
}

fn sindel_df_lk_window_e110(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::hit::attack_check, 0xFFAA_E150) {
        return;
    }
    if c.cc(Cc::Lo) {
        return sindel_df_lk_window_c(c);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_E1B0) {
        return;
    }
    sindel_df_lk_window_b(c);
}

pub fn sindel_df_lk_window_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return sindel_df_lk_window_e110(c);
    }
    super::pstk_ret(c, 0xFFAA_E1E0);
}

pub fn sindel_df_lk_window_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    c.b[2] = c.mov(c.b[2]);
    if c.cc(Cc::Eq) {
        return sindel_df_lk_window_e230(c);
    }
    c.a[0] = c.movk(0x4);
    sindel_df_lk_window_e230(c);
}

fn sindel_df_lk_window_e230(c: &mut Ctx) {
    if c.call(super::misc::char_sound_stub, 0xFFAA_E250) {
        return;
    }
    if c.call(super::human::proc_stack_reset, 0xFFAA_E280) {
        return;
    }
    if c.call(super::hit::obj_bottom_y, 0xFFAA_E2B0) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[5] = c.movi(0xFF9B_D670);
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Eq) {
        return sindel_df_lk_window_e360(c);
    }
    c.a[5] = c.movi(0xFFAB_5340);
    sindel_df_lk_window_e360(c);
}

fn sindel_df_lk_window_e360(c: &mut Ctx) {
    if super::call_ptr(c, c.a[5], 0xFFAA_E370) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0x90, 0, c.a[3]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FF80);
    c.a[1] = c.mov(c.a[0]);
    if c.call(super::obj::obj_nudge, 0xFFAA_E430) {
        return;
    }
    super::jump_ptr(c, 0xFFAA_DF40);
}

/// 2 on 2 select (game_state 4): both sides playing, four team_picker processes (ids Bh-Eh)
pub fn team_select(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    c.st_(0x0106_09A0, 0, c.a[0]);
    c.st_(0x0106_1550, 0, c.a[0]);
    c.a[7] = c.movi(0xFFA6_BA00);
    c.a[0] = c.movi(0xB);
    c.a[6] = c.movi(0xFFA6_E0F0);
    c.a[5] = c.movi(0x0106_09A0);
    c.a[4] = c.clr();
    if c.call(super::menu::team_slot_join, 0xFFA6_9570) {
        return;
    }
    c.a[7] = c.movi(0xFFA6_BA00);
    c.a[0] = c.movi(0xC);
    c.a[6] = c.movi(0xFFA6_E250);
    c.a[5] = c.movi(0x0106_09A0);
    c.a[4] = c.clr();
    if c.call(super::menu::team_slot_join, 0xFFA6_9650) {
        return;
    }
    c.a[7] = c.movi(0xFFA6_BA00);
    c.a[0] = c.movi(0xD);
    c.a[6] = c.movi(0xFFA6_E3B0);
    c.a[5] = c.movi(0x0106_1550);
    c.a[4] = c.movk(0x1);
    if c.call(super::menu::team_slot_join, 0xFFA6_9730) {
        return;
    }
    c.a[7] = c.movi(0xFFA6_BA00);
    c.a[0] = c.movi(0xE);
    c.a[6] = c.movi(0xFFA6_E510);
    c.a[5] = c.movi(0x0106_1550);
    c.a[4] = c.movk(0x1);
    if c.call(super::menu::team_slot_join, 0xFFA6_9810) {
        return;
    }
}

/// reptile fatalities: alt anim, anim_play_n 50002h
pub fn reptile_fat_anim(c: &mut Ctx) {
    c.a[9] = c.movk(0xD);
    if c.call(super::obj::char_anim_alt, 0xFFA0_0A40) {
        return;
    }
    c.a[0] = c.movi(0x0005_0002);
    super::pstk_call(c, 0xFFA0_0A70, 0xFF9B_B840);  // anim_play_n
}

pub fn reptile_fat_anim_b(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.st_(c.a[13] + 0x230, 1, c.a[8]);
    c.a[11] = c.mov(c.a[8]);
    c.a[9] = c.movi(0x11);
    if super::call_ptr(c, 0xFFA0_0020, 0xFFA0_0B70) {  // reptile_fat_obj
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFE7);
    c.a[1] = c.movi(0xFFFF_FFFE);
    if c.call(super::obj::obj_nudge, 0xFFA0_0BE0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_0C10) {
        return;
    }
    c.st_(c.a[13] + 0x250, 1, c.a[8]);
    c.st_(c.a[8] + 0x20, 1, c.a[9]);
    c.mmfm_sp(&[8, 9]);
    c.a[0] = c.movi(0x0005_0002);
    c.a[0] = c.movi(0x0005_0004);
    super::pstk_call(c, 0xFFA0_0CD0, 0xFF9B_B840);  // anim_play_n
}

pub fn reptile_fat_anim_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA0_0D60);
}

/// also throw_table's Kahn entry
pub fn subzero_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_B230) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_B240, 0xFFAB_EAE0);  // throw_anim
}

pub fn subzero_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_B300) {
        return;
    }
    subzero_throw_c(c);
}

pub fn subzero_throw_c(c: &mut Ctx) {
    if c.call(super::misc::anim_step_both, 0xFFAB_B330) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFAB_B380) {
        return;
    }
    subzero_throw_d(c);
}

pub fn subzero_throw_d(c: &mut Ctx) {
    if c.call(super::input::draw_behind, 0xFFAB_B3B0) {
        return;
    }
    if c.call(super::throw::throw_sound_4, 0xFFAB_B3D0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_B3E0, 0xFF9B_C550);  // anim_play_c
}

pub fn subzero_throw_e(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_D380);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_B4A0) {
        return;
    }
    c.a[0] = c.movi(0xC);
    if c.call(super::process::process_sleep, 0xFFAB_B4F0) {
        return;
    }
    subzero_throw_f(c);
}

pub fn subzero_throw_f(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFAB_B520) {
        return;
    }
    c.a[0] = c.movi(0x5);
    if c.call(super::process::process_sleep, 0xFFAB_B570) {
        return;
    }
    subzero_throw_g(c);
}

pub fn subzero_throw_g(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_B590);
}

pub fn smoke_throw(c: &mut Ctx) {
    c.a[9] = c.movk(0x6);
    if c.call(super::throw::throw_begin, 0xFFAB_7AD0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_7AE0, 0xFFAB_EAE0);  // throw_anim
}

pub fn smoke_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_7BA0) {
        return;
    }
    smoke_throw_c(c);
}

pub fn smoke_throw_c(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_4, 0xFFAB_7BC0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_7BD0, 0xFF9B_C550);  // anim_play_c
}

pub fn smoke_throw_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_D050);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_7C90) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFAB_7CE0) {
        return;
    }
    smoke_throw_e(c);
}

pub fn smoke_throw_e(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAB_7D10) {
        return;
    }
    c.a[9] = c.clr();
    if c.call(super::fighter::char_anim_at, 0xFFAB_7D50) {
        return;
    }
    if c.call(super::fighter::stand_on_floor, 0xFFAB_7D80) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAB_7DD0) {
        return;
    }
    smoke_throw_f(c);
}

pub fn smoke_throw_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_7DF0);
}

/// created only by unref_realm_spawner (1-2 every 320h frames)
pub fn unref_realm_spawner_proc(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD6_9010);
    if c.call(super::create::obj_create_flag1, 0xFFAD_3AA0) {
        return;
    }
    c.a[0] = c.movi(0x190);
    if super::call_ptr(c, 0xFF96_A630, 0xFFAD_3AF0) {  // random
        return;
    }
    c.a[4] = c.movi(0x001E_0000);
    c.a[4] = c.movx(c.a[0], c.a[4]);
    if c.call(super::obj::obj_set_xy, 0xFFAD_3B60) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFAD_3B90) {
        return;
    }
    unref_realm_spawner_proc_3b90(c);
}

fn unref_realm_spawner_proc_3b90(c: &mut Ctx) {
    c.a[10] = c.movi(0xFFAD_3DE0);
    super::pstk_call(c, 0xFFAD_3BC0, 0xFFAD_0F10);  // unref_realm_scale_one
}

pub fn unref_realm_spawner_proc_b(c: &mut Ctx) {
    if c.cc(Cc::Lo) {
        return unref_realm_spawner_proc_3db0(c);
    }
    c.a[10] = c.movi(0xFFAD_3E60);
    super::pstk_call(c, 0xFFAD_3C70, 0xFFAD_0F10);  // unref_realm_scale_one
}

pub fn unref_realm_spawner_proc_c(c: &mut Ctx) {
    if c.cc(Cc::Lo) {
        return unref_realm_spawner_proc_3db0(c);
    }
    c.a[10] = c.movi(0xFFAD_3EE0);
    super::pstk_call(c, 0xFFAD_3D20, 0xFFAD_0F10);  // unref_realm_scale_one
}

pub fn unref_realm_spawner_proc_d(c: &mut Ctx) {
    if c.cc(Cc::Lo) {
        return unref_realm_spawner_proc_3db0(c);
    }
    unref_realm_spawner_proc_3b90(c);
}

fn unref_realm_spawner_proc_3db0(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn kano_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_7E20) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_7E30, 0xFFAB_EAE0);  // throw_anim
}

pub fn kano_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_7EF0) {
        return;
    }
    kano_throw_c(c);
}

pub fn kano_throw_c(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_4, 0xFFAB_7F10) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_7F20, 0xFF9B_C550);  // anim_play_c
}

pub fn kano_throw_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_8110);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_7FE0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAB_8010) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFAB_8060) {
        return;
    }
    kano_throw_e(c);
}

pub fn kano_throw_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFAB_8070, 0xFF9B_B540);  // anim_play
}

pub fn kano_throw_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_8100);
}

/// sonya_leg_grab's process (as the victim): action 506h, on the ground, char anim 1Eh, a sound, shake, 23h damage (/4 after 3 hits), fighter_jump0 (3.0, -6.0) ...
pub fn sonya_leg_grab_victim(c: &mut Ctx) {
    c.a[0] = c.movi(0x506);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    if c.call(super::obj::set_on_ground, 0xFFAC_52C0) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAC_5310) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAC_5340) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAC_5380) {
        return;
    }
    if c.call(super::react::shake_6_6, 0xFFAC_53B0) {
        return;
    }
    c.a[10] = c.movi(0x23);
    c.a[0] = c.ld(c.a[13] + 0x390, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Ls) {
        return sonya_leg_grab_victim_5430(c);
    }
    c.a[10] = c.sra(c.a[10], 0x2);
    sonya_leg_grab_victim_5430(c);
}

fn sonya_leg_grab_victim_5430(c: &mut Ctx) {
    if c.call(super::hit::damage_obj, 0xFFAC_5460) {
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x370, 0);
    c.a[1] = c.add(c.a[1], c.a[10]);
    c.st_(c.a[13] + 0x370, 0, c.a[1]);
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_5550, 0xFF9B_41E0);  // fighter_jump0
}

pub fn sonya_leg_grab_victim_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

pub fn sektor_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_C3A0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::char_sound, 0xFFAB_C3E0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    super::pstk_call(c, 0xFFAB_C3F0, 0xFFAB_EAE0);  // throw_anim
}

pub fn sektor_throw_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_C470, 0xFF9B_B540);  // anim_play
}

pub fn sektor_throw_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::sound::char_sound, 0xFFAB_C520) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_C530, 0xFF9B_C550);  // anim_play_c
}

pub fn sektor_throw_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_D050);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_C5F0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::char_sound, 0xFFAB_C630) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

/// while both are alive (and no kode battle): a grounded, idle fighter morphs
pub fn randper_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF9A_8A90) {
        return;
    }
    randper_proc_b(c);
}

pub fn randper_proc_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2150, 0);
    if c.cc(Cc::Eq) {
        return randper_proc(c);
    }
    c.a[0] = c.movk(0x8);
    c.st_(c.a[13] + 0x230, 0, c.a[0]);
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
    randper_proc_8b20(c);
}

fn randper_proc_8b20(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A60, 0);
    if c.cc(Cc::Eq) {
        return randper_proc(c);
    }
    c.a[0] = c.ld(0x0106_1610, 0);
    if c.cc(Cc::Eq) {
        return randper_proc(c);
    }
    c.a[0] = c.ld(0x0106_2230, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF9A_6420);
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFF9A_8C40) {
        return;
    }
    randper_proc_c(c);
}

pub fn randper_proc_c(c: &mut Ctx) {
    c.a[8] = c.ld(0x0106_09D0, 1);
    c.a[5] = c.ld(0x0106_0A10, 1);
    c.a[11] = c.mov(c.a[13]);
    c.a[11] = c.add(c.a[11], 0x230);
    if super::call_ptr(c, 0xFF9A_8DB0, 0xFF9A_8CF0) {  // randper_pick
        return;
    }
    c.a[8] = c.ld(0x0106_1580, 1);
    c.a[5] = c.ld(0x0106_15C0, 1);
    c.a[11] = c.mov(c.a[13]);
    c.a[11] = c.add(c.a[11], 0x250);
    if super::call_ptr(c, 0xFF9A_8DB0, 0xFF9A_8DA0) {  // randper_pick
        return;
    }
    randper_proc_8b20(c);
}

/// also human Smoke's; BL in the air near an airborne opponent: action 504h (seen: moves/scorpion_air_throw)
pub fn scorpion_air_throw(c: &mut Ctx) {
    c.a[9] = c.movk(0xA);
    c.a[11] = c.movi(0x38);
    if super::call_ptr(c, 0xFFAB_F1B0, 0xFFAB_8810) {  // air_throw_begin
        return;
    }
    if c.call(super::throw::throw_sound_4, 0xFFAB_8830) {
        return;
    }
    if c.call(super::obj::opp_to_me_flip, 0xFFAB_8860) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFAB_8890) {
        return;
    }
    c.a[0] = c.movi(0x4000);
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    c.st_(c.a[10] + 0x20, 1, c.a[0]);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_8900, 0xFF9B_C550);  // anim_play_c
}

pub fn scorpion_air_throw_b(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_C670);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_89C0) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x0001_8000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFAB_8A50, 0xFF9B_41E0);  // fighter_jump0
}

pub fn scorpion_air_throw_c(c: &mut Ctx) {
    c.a[9] = c.movi(0x0003_0021);
    super::jump_ptr(c, 0xFF9B_B100);  // char_anim_play
}

pub fn unref_busorez_scene(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF9B_EB30) {
        return;
    }
    c.a[11] = c.movk(0x10);
    if c.call(super::bg::stage_bg_load, 0xFF9B_EB70) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFF9B_EBC0) {
        return;
    }
    unref_busorez_scene_b(c);
}

pub fn unref_busorez_scene_b(c: &mut Ctx) {
    if c.call(super::layers::layers_right_2, 0xFF9B_EBF0) {
        return;
    }
    unref_busorez_scene_ebf0(c);
}

fn unref_busorez_scene_ebf0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9B_EC40) {
        return;
    }
    unref_busorez_scene_c(c);
}

pub fn unref_busorez_scene_c(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[1] = c.ld(0x0105_F490, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Gt) {
        return unref_busorez_scene_ebf0(c);
    }
    if c.call(super::camera::camera_speeds_clear, 0xFF9B_ECF0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFF9B_ED40) {
        return;
    }
    unref_busorez_scene_d(c);
}

pub fn unref_busorez_scene_d(c: &mut Ctx) {
    if c.call(super::layers::layers_left_2, 0xFF9B_ED70) {
        return;
    }
    unref_busorez_scene_ed70(c);
}

fn unref_busorez_scene_ed70(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9B_EDC0) {
        return;
    }
    unref_busorez_scene_e(c);
}

pub fn unref_busorez_scene_e(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[1] = c.ld(0x0105_F480, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Lt) {
        return unref_busorez_scene_ed70(c);
    }
    if c.call(super::camera::camera_speeds_clear, 0xFF9B_EE70) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFF9B_EEC0) {
        return;
    }
    unref_busorez_scene_f(c);
}

pub fn unref_busorez_scene_f(c: &mut Ctx) {
    unref_busorez_scene_b(c);
}

/// reaction_table 16h = hit reaction 14h: a kombo string hit (combo_descs FFAFE240 entries 4 14; ran in make pcs runs, 13h-16h in the attract demo)
pub fn react_kombo_16(c: &mut Ctx) {
    if c.call(super::obj::flags_set_half_damage, 0xFFAE_71E0) {
        return;
    }
    react_kombo_16_b(c);
}

pub fn react_kombo_16_b(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.movk(0x9);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_7230) {
        return;
    }
    if c.call(super::obj::flags_set_4, 0xFFAE_7260) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_72A0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_72E0) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_7310) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::combo::spawn_misc_proc, 0xFFAE_7360) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFAE_73C0) {
        return;
    }
    c.a[0] = c.movi(0x000A_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_7480, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_kombo_16_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

pub fn liukang_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_91A0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_91B0, 0xFFAB_EAE0);  // throw_anim
}

pub fn liukang_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_9270) {
        return;
    }
    liukang_throw_c(c);
}

pub fn liukang_throw_c(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_4, 0xFFAB_9290) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_92A0, 0xFF9B_C550);  // anim_play_c
}

pub fn liukang_throw_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_C760);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_9360) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFAB_93B0) {
        return;
    }
    liukang_throw_e(c);
}

pub fn liukang_throw_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_93C0, 0xFF9B_B540);  // anim_play
}

pub fn liukang_throw_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_9450);
}

pub fn sonya_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_9830) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_9840, 0xFFAB_EAE0);  // throw_anim
}

pub fn sonya_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_9900) {
        return;
    }
    sonya_throw_c(c);
}

pub fn sonya_throw_c(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_4, 0xFFAB_9920) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_9930, 0xFF9B_C550);  // anim_play_c
}

pub fn sonya_throw_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_C760);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_99F0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFAB_9A40) {
        return;
    }
    sonya_throw_e(c);
}

pub fn sonya_throw_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFAB_9A50, 0xFF9B_B540);  // anim_play
}

pub fn sonya_throw_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_9AE0);
}

pub fn stryker_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_B5C0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_B5D0, 0xFFAB_EAE0);  // throw_anim
}

pub fn stryker_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAB_B690) {
        return;
    }
    stryker_throw_c(c);
}

pub fn stryker_throw_c(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_4, 0xFFAB_B6B0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_B6C0, 0xFF9B_C550);  // anim_play_c
}

pub fn stryker_throw_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_D050);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_B780) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFAB_B7D0) {
        return;
    }
    stryker_throw_e(c);
}

pub fn stryker_throw_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFAB_B7E0, 0xFF9B_B540);  // anim_play
}

pub fn stryker_throw_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_B870);
}

/// the victim lands: anim 1Eh, shake, half damage flag, action 62Eh, damage_obj 1Ah
pub fn throw_leap_land(c: &mut Ctx) {
    if c.call(super::obj::set_on_ground, 0xFFAB_C960) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAB_C9B0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAB_C9E0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAB_CA20) {
        return;
    }
    if c.call(super::misc::thud_sound, 0xFFAB_CA50) {
        return;
    }
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFAB_CAB0) {
        return;
    }
    if c.call(super::obj::flags_set_half_damage, 0xFFAB_CAE0) {
        return;
    }
    c.a[0] = c.movi(0x62E);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[10] = c.movi(0x1A);
    c.st_(c.a[13] + 0x370, 0, c.a[10]);
    if c.call(super::hit::damage_obj, 0xFFAB_CB90) {
        return;
    }
    if c.call(super::misc::hit_count_inc, 0xFFAB_CBC0) {
        return;
    }
    c.a[0] = c.movi(0xFFFD_0000);
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_CC60, 0xFF9B_41E0);  // fighter_jump0
}

pub fn throw_leap_land_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// randper_proc: grounded fighter -> process_set_entry, random 40h..140h frames
pub fn randper_pick(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[13]);
    c.a[0] = c.ld(c.a[11], 0);
    if c.cc(Cc::Eq) {
        return randper_pick_8e30(c);
    }
    c.a[0] = c.sub(c.a[0], 0x2);
    if c.cc(Cc::Pl) {
        return randper_pick_8e10(c);
    }
    c.a[0] = c.clr();
    randper_pick_8e10(c);
}

fn randper_pick_8e10(c: &mut Ctx) {
    c.st_(c.a[11], 0, c.a[0]);
    if c.cc(Cc::Ne) {
        return randper_pick_8fd0(c);
    }
    randper_pick_8e30(c);
}

fn randper_pick_8e30(c: &mut Ctx) {
    c.a[13] = c.mov(c.a[5]);
    if c.call(super::obj::fighter_grounded, 0xFF9A_8E70) {
        return;
    }
    if c.cc(Cc::Lo) {
        return randper_pick_8fd0(c);
    }
    c.a[4] = c.ld(c.a[13] + 0x210, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Ne) {
        return randper_pick_8fd0(c);
    }
    c.btst(c.a[4], 0x2);
    if c.cc(Cc::Ne) {
        return randper_pick_8fd0(c);
    }
    c.a[0] = c.mov(c.a[13]);
    c.a[7] = c.movi(0xFF81_F420);
    if c.call(super::process::process_set_entry, 0xFF9A_8F50) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[0] = c.movi(0x40);
    if super::call_ptr(c, 0xFF9A_F680, 0xFF9A_8FC0) {  // random_range
        return;
    }
    c.st_(c.a[11], 0, c.a[0]);
    randper_pick_8fd0(c);
}

fn randper_pick_8fd0(c: &mut Ctx) {
    c.mmfm_sp(&[13]);
}

pub fn cyrax_hk(c: &mut Ctx) {
    c.a[0] = c.movi(0x0002_0040);
    c.a[1] = c.movi(0x0020_4000);
    if c.call(super::moves::buttons_held_exactly, 0xFF9D_62F0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    if c.call(super::obj::opp_hit_count, 0xFF9D_6330) {
        return;
    }
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Ge) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    if c.call(super::obj::opp_action, 0xFF9D_63A0) {
        return;
    }
    c.cmp(c.a[1], 0x607);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    c.a[14] = c.movi(0xFF9D_7BE0);
    c.a[0] = c.movi(0x0002_0040);
    c.a[1] = c.movi(0x0020_4000);
    c.a[11] = c.movi(0xFF9D_97F0);
    if c.call(super::moves::match_input_seq, 0xFF9D_64C0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return cyrax_hk_65d0(c);
    }
    c.a[14] = c.movi(0xFF9D_7C00);
    c.a[0] = c.movi(0x0002_0040);
    c.a[1] = c.movi(0x0020_4000);
    c.a[11] = c.movi(0xFF9D_9720);
    if c.call(super::moves::match_input_seq, 0xFF9D_65B0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    cyrax_hk_65d0(c);
}

fn cyrax_hk_65d0(c: &mut Ctx) {
    c.a[6] = c.clr();
    c.a[7] = c.mov(c.a[14]);
    if c.call(super::moves::release_check, 0xFF9D_6610) {
        return;
    }
    super::jump_ptr(c, 0xFF9D_6660);  // sektor_lp
}

/// sindel_df_lk_proc's A6: once within 88h of floor_y, clamp there, proc_stack_reset, char sound 3 ...
pub fn sindel_air_fb_floor(c: &mut Ctx) {
    c.a[5] = c.movi(0x88);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(0x0105_F460, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.cmp(c.a[1], c.a[5]);
    if c.cc(Cc::Hi) {
        return;
    }
    c.a[1] = c.ld(0x0105_F460, 0);
    c.a[1] = c.sub(c.a[1], c.a[5]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.mmfm_sp(&[0]);
    if c.call(super::human::proc_stack_reset, 0xFFAA_DF10) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_DF40) {
        return;
    }
    sindel_air_fb_floor_b(c);
}

pub fn sindel_air_fb_floor_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0008);
    if c.call(super::attack::shake_screen, 0xFFAA_DFA0) {
        return;
    }
    if c.call(super::obj::obj_stop, 0xFFAA_DFD0) {
        return;
    }
    c.a[9] = c.movi(0x3F);
    if c.call(super::obj::char_anim_skip, 0xFFAA_E020) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAA_E030, 0xFF9B_B540);  // anim_play
}

pub fn sindel_air_fb_floor_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
}

/// Kano BL in the air near an airborne opponent: action 504h (throw_grab_start) (seen: tools/inputs/moves/kano_air_throw)
pub fn kano_air_throw(c: &mut Ctx) {
    c.a[9] = c.clr();
    c.a[11] = c.movi(0x3D);
    if super::call_ptr(c, 0xFFAB_F1B0, 0xFFAB_8B70) {  // air_throw_begin
        return;
    }
    if c.call(super::obj::opp_to_me_flip, 0xFFAB_8BA0) {
        return;
    }
    if c.call(super::misc::anim_step_both, 0xFFAB_8BD0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFAB_8C20) {
        return;
    }
    kano_air_throw_b(c);
}

pub fn kano_air_throw_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_8C30, 0xFF9B_C550);  // anim_play_c
}

pub fn kano_air_throw_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_8E70);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_8CF0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFAB_8D40) {
        return;
    }
    kano_air_throw_d(c);
}

pub fn kano_air_throw_d(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x0001_8000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFAB_8DD0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn kano_air_throw_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);  // land_begin
}

pub fn unref_belltower_fly_up(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9B_0250);
    if c.call(super::misc::call_as_opponent, 0xFFAE_2020) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(0x0015_0000);
    c.st_(0x0105_D870, 1, c.a[0]);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0xFF95_6FE0);
    if c.call(super::bg::bg_stream, 0xFFAE_2130) {
        return;
    }
    c.a[5] = c.ld(0x0105_D8A0, 0);
    c.a[0] = c.ld(c.a[13] + 0x2B0, 0);
    c.a[5] = c.add(c.a[5], c.a[0]);
    c.st_(0x0105_D8A0, 0, c.a[5]);
    c.a[10] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFCE_4EF0);
    if c.call(super::create::obj_create, 0xFFAE_2230) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFD0);
    c.a[1] = c.movi(0x40);
    if c.call(super::finish::unref_obj_at_a10_plus, 0xFFAE_2290) {
        return;
    }
    c.a[5] = c.movi(0xFFCE_4F80);
    if c.call(super::create::obj_create, 0xFFAE_22F0) {
        return;
    }
    c.a[0] = c.movi(0x30);
    c.a[1] = c.movi(0x40);
    if c.call(super::finish::unref_obj_at_a10_plus, 0xFFAE_2350) {
        return;
    }
}

/// (loop) anim_tick, gravity 8000h until ground_y, then a sound (8/9 alternating) and xvel halved; returns by JUMP A10
pub fn smoke_fat_a_fall(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    smoke_fat_a_fall_b(c);
}

pub fn smoke_fat_a_fall_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_5DF0) {
        return;
    }
    smoke_fat_a_fall_c(c);
}

pub fn smoke_fat_a_fall_c(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA0_5E20) {
        return;
    }
    c.a[11] = c.sub(c.a[11], 0x1);
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x8000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    if c.cc(Cc::Mi) {
        return smoke_fat_a_fall_b(c);
    }
    c.a[5] = c.ld(c.a[8] + 0xB0, 0);
    c.a[6] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[5], c.a[6]);
    if c.cc(Cc::Lt) {
        return smoke_fat_a_fall_b(c);
    }
    c.a[0] = c.movk(0x8);
    c.a[2] = c.ld(c.a[13] + 0x230, 0);
    c.a[2] = c.xor(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return smoke_fat_a_fall_5f90(c);
    }
    c.a[0] = c.movk(0x9);
    smoke_fat_a_fall_5f90(c);
}

fn smoke_fat_a_fall_5f90(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[2]);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_5FD0) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.sra(c.a[0], 0x1);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.jump = Some(c.a[10]);
}

pub fn kunglao_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_7510) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_7520, 0xFFAB_EAE0);  // throw_anim
}

pub fn kunglao_throw_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    if c.call(super::sound::char_sound, 0xFFAB_75D0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_75E0, 0xFF9B_C550);  // anim_play_c
}

pub fn kunglao_throw_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_D050);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_76A0) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.movi(0xD);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_7720, 0xFF9B_41E0);  // fighter_jump0
}

pub fn kunglao_throw_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);  // land_begin
}

/// (was start_side_3_2on2) the two picker ids of each side (Bh / Ch, Dh / Eh)
pub fn random_select_2on2(c: &mut Ctx) {
    c.a[5] = c.movk(0x1);
    c.a[6] = c.movk(0xF);
    c.a[0] = c.movi(0xB);
    c.a[14] = c.movi(0xC);
    c.cmp(c.a[2], 0x0106_09A0);
    if c.cc(Cc::Eq) {
        return random_select_2on2_b(c);
    }
    c.a[5] = c.movi(0x100);
    c.a[6] = c.movk(0x12);
    c.a[0] = c.movi(0xD);
    c.a[14] = c.movi(0xE);
    random_select_2on2_b(c);
}

pub fn random_select_2on2_b(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_find, 0xFF80_9040) {
        return;
    }
    if c.cc(Cc::Ne) {
        return random_select_2on2_90d0(c);
    }
    c.a[0] = c.mov(c.a[14]);
    if c.cc(Cc::Eq) {
        return random_select_2on2_9240(c);
    }
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_find, 0xFF80_90C0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return random_select_2on2_9240(c);
    }
    random_select_2on2_90d0(c);
}

fn random_select_2on2_90d0(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[1], 0xFFA6_C7C0);
    if c.cc(Cc::Ne) {
        return random_select_2on2_9240(c);
    }
    c.a[1] = c.ld(c.a[0] + 0x2D0, 1);
    c.a[1] = c.ld(c.a[1], 0);
    c.cmp(c.a[6], c.a[1]);
    if c.cc(Cc::Ne) {
        return random_select_2on2_9240(c);
    }
    c.a[2] = c.ld(0x0187_FF80, 1);
    c.a[2] = c.not(c.a[2]);
    c.a[2] = c.and(c.a[2], c.a[5]);
    if c.cc(Cc::Eq) {
        return random_select_2on2_9240(c);
    }
    c.a[7] = c.movi(0xFFA7_2890);
    if c.call(super::process::process_set_entry, 0xFF80_9240) {
        return;
    }
    random_select_2on2_9240(c);
}

fn random_select_2on2_9240(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// reaction_table 19h = hit reaction 17h: a kombo string hit (combo_descs FFAFE240 entries 9: Sheeva's
pub fn react_kombo_19(c: &mut Ctx) {
    if c.call(super::obj::flags_set_half_damage, 0xFFAD_E440) {
        return;
    }
    c.a[6] = c.movk(0x4);
    c.a[5] = c.clr();
    c.a[7] = c.movi(0xFFAE_B2B0);
    if c.call(super::react::hit_react_begin, 0xFFAD_E4B0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFAD_E4F0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_E550) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAD_E580) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_E5C0) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::combo::spawn_misc_proc, 0xFFAD_E610) {
        return;
    }
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0xFFF4_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_E6C0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_kombo_19_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

/// 0Ah: object 114h with shake 80008h
pub fn proj_hit_shake(c: &mut Ctx) {
    c.a[0] = c.movi(0x114);
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFB4_C100) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.movi(0xFFB4_C380);
    if c.call(super::create::proc_obj_create, 0xFFB4_C170) {
        return;
    }
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    if c.call(super::obj::z_set_51, 0xFFB4_C1C0) {
        return;
    }
    c.a[11] = c.mov(c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::animcmd::obj_copy_pos, 0xFFB4_C220) {
        return;
    }
    c.a[8] = c.mov(c.a[11]);
    c.a[0] = c.movi(0x0);
    c.a[1] = c.movi(0xA);
    if c.call(super::obj::obj_nudge, 0xFFB4_C2A0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFB4_C2D0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB4_C2E0, 0xFF9B_B540);  // anim_play
}

pub fn proj_hit_shake_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
}

/// sounds stopped, freeze (1062170 = 1, 1062110 = 1), camera stopped, transient processes
pub fn time_is_up(c: &mut Ctx) {
    c.a[3] = c.clr();
    if c.call(super::boot::sound_send, 0xFF81_2510) {
        return;
    }
    c.a[3] = c.movi(0x21B);
    if c.call(super::boot::sound_send, 0xFF81_2560) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2170, 1, c.a[0]);
    c.st_(0x0106_2110, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0105_D870, 1, c.a[0]);
    if c.call(super::camera::camera_speeds_clear, 0xFF81_2640) {
        return;
    }
    if c.call(super::misc::process_kill_transient, 0xFF81_2670) {
        return;
    }
    c.a[8] = c.movi(0xFF81_71E0);
    c.a[9] = c.movi(0x0038_00C8);
    super::pstk_call(c, 0xFF81_26D0, 0xFFB6_2D70);  // text_style_a
}

pub fn time_is_up_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x50);
    if c.call(super::process::process_sleep, 0xFF81_2790) {
        return;
    }
    time_is_up_c(c);
}

pub fn time_is_up_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x100);
    if c.call(super::misc::obj_kill_id, 0xFF81_27E0) {
        return;
    }
    super::pstk_ret(c, 0xFF81_2800);
}

/// Smoke BL in the air near an airborne opponent: action 504h (seen: moves/smoke_air_throw)
pub fn smoke_air_throw(c: &mut Ctx) {
    c.a[9] = c.movk(0x6);
    c.a[11] = c.movi(0x34);
    if super::call_ptr(c, 0xFFAB_F1B0, 0xFFAB_7810) {  // air_throw_begin
        return;
    }
    c.a[0] = c.movi(0xFF9B_3FB0);
    if c.call(super::misc::call_as_opponent, 0xFFAB_7870) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_7880, 0xFFAB_EAE0);  // throw_anim
}

pub fn smoke_air_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_7940) {
        return;
    }
    smoke_air_throw_c(c);
}

pub fn smoke_air_throw_c(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_4, 0xFFAB_7960) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_7970, 0xFF9B_C550);  // anim_play_c
}

pub fn smoke_air_throw_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_D050);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_7A30) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFAB_7A80) {
        return;
    }
    smoke_air_throw_e(c);
}

pub fn smoke_air_throw_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_8630);  // boss_grab_victim
}

/// reaction_table 12h = hit reaction 10h: a kombo string hit (combo_descs FFAFE240 entries 0 A E F 10; ran in make pcs runs, 13h-16h in the attract demo)
pub fn react_kombo_12(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_6240) {
        return;
    }
    if c.call(super::sound::sound_2_shake, 0xFFAE_6260) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BD80);
    c.a[7] = c.clr();
    c.a[6] = c.movk(0x5);
    if c.call(super::react::hit_react_begin, 0xFFAE_62D0) {
        return;
    }
    if c.call(super::obj::flags_set_4, 0xFFAE_6300) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_6330) {
        return;
    }
    c.a[9] = c.movi(0x1C);
    if c.call(super::obj::char_anim, 0xFFAE_6380) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x60);
    if c.call(super::anim::anim_step, 0xFFAE_63E0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAE_6430) {
        return;
    }
    react_kombo_12_b(c);
}

pub fn react_kombo_12_b(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAE_6450, 0xFF9B_B540);  // anim_play
}

pub fn react_kombo_12_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_2300);
}

/// reaction_table 15h = hit reaction 13h: a kombo string hit (combo_descs FFAFE240 entries 3 13; ran in make pcs runs, 13h-16h in the attract demo)
pub fn react_kombo_15(c: &mut Ctx) {
    if c.call(super::sound::sound_2_shake, 0xFFAE_6E40) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BD80);
    c.a[7] = c.clr();
    c.a[6] = c.movk(0x9);
    if c.call(super::react::hit_react_begin, 0xFFAE_6EB0) {
        return;
    }
    if c.call(super::obj::flags_set_4, 0xFFAE_6EE0) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_6F10) {
        return;
    }
    if c.call(super::obj::flags_set_half_damage, 0xFFAE_6F40) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_6F80) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::combo::spawn_misc_proc, 0xFFAE_6FD0) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_7090, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_kombo_15_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// obj_move_set 6.0, 3.0, 0.8, 4 ...
pub fn kano_air_throw_fly(c: &mut Ctx) {
    c.a[0] = c.movi(0x0006_0000);
    c.a[1] = c.movi(0x0003_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_8F10, 0xFF9B_41E0);  // fighter_jump0
}

pub fn kano_air_throw_fly_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAB_8FC0) {
        return;
    }
    if c.call(super::react::shake_6_6, 0xFFAB_8FF0) {
        return;
    }
    c.a[10] = c.movi(0x10);
    if c.call(super::hit::damage_obj, 0xFFAB_9040) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_90E0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn kano_air_throw_fly_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// EJB cast menu item Eh: show that character (cast_of_characters)
pub fn unref_ejb_cast_smoke(c: &mut Ctx) {
    c.a[0] = c.movk(0xE);
    unref_ejb_cast_smoke_b(c);
}

pub fn unref_ejb_cast_smoke_b(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if c.call(super::hud::screen_reset_hud, 0xFFB8_6440) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB8_6470) {
        return;
    }
    c.a[3] = c.movi(0x45);
    if c.call(super::boot::sound_send, 0xFFB8_64C0) {
        return;
    }
    c.mmfm_sp(&[0]);
    if c.call(super::hud::screen_reset_hud, 0xFFB8_6510) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB8_6540) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFB8_6590) {
        return;
    }
    unref_ejb_cast_smoke_c(c);
}

pub fn unref_ejb_cast_smoke_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB8_6590, 0xFF99_2E60);  // cast_of_characters
}

pub fn unref_ejb_cast_smoke_d(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB8_6600, 0xFF99_7EC0);  // design_team
}

pub fn unref_ejb_cast_smoke_e(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB8_6670, 0xFF99_5AE0);  // credits_pages
}

pub fn unref_ejb_cast_smoke_f(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFFB8_6710) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB8_6740) {
        return;
    }
    if c.call(super::misc::screen_reset, 0xFFB8_6770) {
        return;
    }
    super::jump_ptr(c, 0xFF81_7C00);  // warm_start
}

/// round (team_round_over); else partner_enter, partner_wait, and the fight goes on (FF80D840)
pub fn team_next_p1(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_0A10, 1);
    c.a[5] = c.ld(0x0106_0980, 0);
    c.a[9] = c.movi(0x0106_0A60);
    team_next_p1_b(c);
}

pub fn team_next_p1_b(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[1] + 0x210, 0);
    c.btst(c.a[4], 0x8);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF80_AF50);  // team_round_over
    }
    if super::call_ptr(c, 0xFF80_E900, 0xFF80_ADF0) {  // partner_enter
        return;
    }
    c.a[4] = c.ld(c.a[10] + 0x210, 0);
    c.a[4] = c.or(c.a[4], 0x1);
    c.st_(c.a[10] + 0x210, 0, c.a[4]);
    super::pstk_call(c, 0xFF80_AE60, 0xFF80_E830);  // partner_wait
}

pub fn team_next_p1_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_AED0, 0xFF80_D840);  // fight_start
}

pub fn team_next_p1_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF80_AB90);  // team_fighter_down
}

/// smoke_fatality_a's process: object A10 thrown forward (random 0.8000-9.8000), ground 15h above floor_y, falls and bounces twice (smoke_fat_a_bounce)
pub fn smoke_fat_a_piece(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.movi(0x0009_0000);
    if super::call_ptr(c, 0xFF96_A630, 0xFFA0_5A30) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x8000);
    if c.call(super::objfx::set_xvel_forward, 0xFFA0_5A90) {
        return;
    }
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[0] = c.sub(c.a[0], 0x15);
    c.st_(c.a[13] + 0x200, 0, c.a[0]);
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFA0_5B40) {
        return;
    }
    c.a[9] = c.movk(0x4);
    if c.call(super::obj::char_anim_alt, 0xFFA0_5B80) {
        return;
    }
    c.a[1] = c.clr();
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    if super::call_ptr(c, 0xFFA0_5D80, 0xFFA0_5BE0) {  // smoke_fat_a_fall
        return;
    }
    smoke_fat_a_piece_b(c);
}

pub fn smoke_fat_a_piece_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFB_0000);
    if super::call_ptr(c, 0xFFA0_5CE0, 0xFFA0_5C30) {  // smoke_fat_a_bounce
        return;
    }
    smoke_fat_a_piece_c(c);
}

pub fn smoke_fat_a_piece_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFD_0000);
    if super::call_ptr(c, 0xFFA0_5CE0, 0xFFA0_5C80) {  // smoke_fat_a_bounce
        return;
    }
    smoke_fat_a_piece_d(c);
}

pub fn smoke_fat_a_piece_d(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFA0_5CB0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// reaction_table 17h = hit reaction 15h: a kombo string hit (combo_descs FFAFE240 entries 5 D 15; ran in make pcs runs, 13h-16h in the attract demo)
pub fn react_kombo_17(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    c.cmp(c.a[0], 0xD);
    if c.cc(Cc::Ne) {
        return react_kombo_17_e800(c);
    }
    if c.call(super::obj::flags_set_quarter_damage, 0xFFAD_E7F0) {
        return;
    }
    react_kombo_17_e830(c);
}

fn react_kombo_17_e800(c: &mut Ctx) {
    if c.call(super::obj::flags_set_half_damage, 0xFFAD_E830) {
        return;
    }
    react_kombo_17_e830(c);
}

fn react_kombo_17_e830(c: &mut Ctx) {
    c.a[6] = c.movk(0x4);
    c.a[5] = c.clr();
    c.a[7] = c.movi(0xFFAE_B2B0);
    c.cmp(c.a[10], 0x000E_DB00);
    if c.cc(Cc::Ne) {
        return react_kombo_17_e8d0(c);
    }
    c.a[7] = c.clr();
    react_kombo_17_e8d0(c);
}

fn react_kombo_17_e8d0(c: &mut Ctx) {
    if c.call(super::react::hit_react_begin, 0xFFAD_E8F0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFAD_E930) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_E990) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAD_E9C0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_EA00) {
        return;
    }
    super::jump_ptr(c, 0xFFAD_F1A0);
}

/// reaction_table 07h = hit reaction 5 (attacks.txt: crouch lp); seen: moves/close_crouch (D+LP)
pub fn react_crouch_lp(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAD_D600);
    c.a[7] = c.movi(0xFFAE_B2B0);
    if c.call(super::react::hit_react_begin, 0xFFAD_D360) {
        return;
    }
    if c.call(super::sound::hit_sound_mid, 0xFFAD_D390) {
        return;
    }
    if c.call(super::react::sound_group_6, 0xFFAD_D3C0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_D420) {
        return;
    }
    c.a[9] = c.movi(0x0003_001D);
    if c.call(super::human::obj_height, 0xFFAD_D480) {
        return;
    }
    c.cmp(c.a[1], 0x80);
    if c.cc(Cc::Hi) {
        return react_crouch_lp_d4e0(c);
    }
    c.a[9] = c.movi(0x0003_0007);
    react_crouch_lp_d4e0(c);
}

fn react_crouch_lp_d4e0(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_D4E0, 0xFF9B_B100);  // char_anim_play
}

pub fn react_crouch_lp_b(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFAD_D580) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAD_D5B0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_73B0);
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

/// reaction_table 08h = hit reaction 6 (attacks.txt: crouch hk); seen: moves/close_crouch (D+HK)
pub fn react_crouch_hk(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.movi(0xFFAE_B2B0);
    if c.call(super::react::hit_react_begin, 0xFFAD_D870) {
        return;
    }
    if c.call(super::sound::hit_sound_mid, 0xFFAD_D8A0) {
        return;
    }
    if c.call(super::react::sound_group_6, 0xFFAD_D8D0) {
        return;
    }
    c.a[0] = c.movi(0x0004_8000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_D930) {
        return;
    }
    c.a[9] = c.movi(0x0003_001D);
    if c.call(super::human::obj_height, 0xFFAD_D990) {
        return;
    }
    c.cmp(c.a[1], 0x80);
    if c.cc(Cc::Hi) {
        return react_crouch_hk_d9f0(c);
    }
    c.a[9] = c.movi(0x0003_0007);
    react_crouch_hk_d9f0(c);
}

fn react_crouch_hk_d9f0(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_D9F0, 0xFF9B_B100);  // char_anim_play
}

pub fn react_crouch_hk_b(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFAD_DA90) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAD_DAC0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_73B0);
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

/// reaction_table 09h = hit reaction 7 (attacks.txt: crouch lk); seen: moves/close_crouch (D+LK)
pub fn react_crouch_lk(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_BFA0);
    c.a[7] = c.movi(0xFFAE_B2B0);
    if c.call(super::react::hit_react_begin, 0xFFAD_DBA0) {
        return;
    }
    if c.call(super::sound::hit_sound_mid, 0xFFAD_DBD0) {
        return;
    }
    if c.call(super::react::sound_group_6, 0xFFAD_DC00) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_DC60) {
        return;
    }
    c.a[9] = c.movi(0x0003_001D);
    if c.call(super::human::obj_height, 0xFFAD_DCC0) {
        return;
    }
    c.cmp(c.a[1], 0x80);
    if c.cc(Cc::Hi) {
        return react_crouch_lk_dd20(c);
    }
    c.a[9] = c.movi(0x0003_0007);
    react_crouch_lk_dd20(c);
}

fn react_crouch_lk_dd20(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_DD20, 0xFF9B_B100);  // char_anim_play
}

pub fn react_crouch_lk_b(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFAD_DDC0) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAD_DDF0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_73B0);
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

/// reaction_table 0Eh = hit reaction C (attacks.txt: roundhouse)
pub fn react_roundhouse(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::react::blood_effect, 0xFFAE_A7C0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_A800) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_A830) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_A890) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.movi(0xFFAE_B2B0);
    c.a[6] = c.movk(0x1);
    if c.call(super::react::hit_react_begin, 0xFFAE_A900) {
        return;
    }
    c.a[0] = c.movi(0x0006_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_A9C0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_roundhouse_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// A10 = a custom message line in CMOS (adjustment bytes, 12h chars, 0 ends) -> 10BA960; Z when all spaces
pub fn custom_msg_read(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3, 4, 7, 10]);
    c.a[7] = c.mov(c.a[10]);
    c.a[2] = c.movi(0x010B_A960);
    c.a[1] = c.movi(0x12);
    if c.call(super::cmos::cmos_page_adj, 0xFFB9_4860) {
        return;
    }
    c.a[3] = c.clr();
    custom_msg_read_4870(c);
}

fn custom_msg_read_4870(c: &mut Ctx) {
    if c.call(super::cmos::cmos_read_byte, 0xFFB9_48A0) {
        return;
    }
    c.stb(c.a[2], c.a[0]);
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return custom_msg_read_4960(c);
    }
    c.cmp(c.a[0], 0x20);
    if c.cc(Cc::Eq) {
        return custom_msg_read_4910(c);
    }
    c.a[3] = c.add(c.a[3], 0x1);
    custom_msg_read_4910(c);
}

fn custom_msg_read_4910(c: &mut Ctx) {
    c.a[2] = c.add(c.a[2], 0x8);
    c.a[1] = c.a[1].wrapping_sub(1);
    if c.a[1] != 0 {
        return custom_msg_read_4870(c);
    }
    c.a[0] = c.clr();
    c.st_(c.a[2], 0, c.a[0]);
    custom_msg_read_4960(c);
}

fn custom_msg_read_4960(c: &mut Ctx) {
    if c.call(super::cmos::cmos_page_0, 0xFFB9_4990) {
        return;
    }
    c.a[3] = c.mov(c.a[3]);
    c.mmfm_sp(&[1, 2, 3, 4, 7, 10]);
}

pub fn sindel_throw(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::char_sound, 0xFFAB_B8C0) {
        return;
    }
    if c.call(super::throw::throw_begin, 0xFFAB_B8E0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    super::pstk_call(c, 0xFFAB_B8F0, 0xFFAB_EAE0);  // throw_anim
}

pub fn sindel_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_B9B0) {
        return;
    }
    sindel_throw_c(c);
}

pub fn sindel_throw_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_B9C0, 0xFF9B_C550);  // anim_play_c
}

pub fn sindel_throw_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_D050);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_BA80) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFAB_BAD0) {
        return;
    }
    sindel_throw_e(c);
}

pub fn sindel_throw_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

/// Liu Kang ^LK (release list FF9EBB40, pre FF9F1F60: LK held 80h+ frames, opponent not in
pub fn liukang_lk_hold(c: &mut Ctx) {
    c.a[1] = c.movi(0x20D);
    if c.call(super::misc::move_begin_action, 0xFFA5_73B0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::sound::char_sound_jmp, 0xFFA5_73E0) {
        return;
    }
    c.a[0] = c.movi(0xFFF7_0000);
    if c.call(super::obj::set_xvel_back, 0xFFA5_7440) {
        return;
    }
    c.a[11] = c.mov(c.a[0]);
    c.a[9] = c.movi(0x0001_0002);
    c.a[0] = c.movi(0xFFF7_0000);
    c.a[1] = c.movi(0xFFFC_8000);
    c.a[2] = c.movi(0x3000);
    c.a[3] = c.movk(0x4);
    c.a[6] = c.movi(0xFFA5_75F0);
    c.a[11] = c.movk(0x6);
    super::pstk_call(c, 0xFFA5_7550, 0xFF9B_41F0);  // fighter_jump
}

pub fn liukang_lk_hold_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA5_75E0);
}

/// 1062BD0 + 1 when the last stamp (1062BC0) is within 40h frames, then stamp 1062BC0 (angled jumps)
pub fn run_tap_count(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2BC0);
    if c.call(super::obj::frames_since_press, 0xFF82_2900) {
        return;
    }
    c.cmp(c.a[1], 0x40);
    if c.cc(Cc::Hi) {
        return run_tap_count_29a0(c);
    }
    c.a[0] = c.ld(0x0106_2BD0, 0);
    c.a[0] = c.add(c.a[0], 0x1);
    c.st_(0x0106_2BD0, 0, c.a[0]);
    run_tap_count_29a0(c);
}

fn run_tap_count_29a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2BC0);
    if c.call(super::obj::stamp_frame, 0xFF82_2A00) {
        return;
    }
}

pub fn run_tap_count_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_28A0, 0xFF82_2A30) {  // run_tap_count
        return;
    }
    c.a[1] = c.movk(0x1A);
    c.a[0] = c.movk(0x1B);
    c.a[11] = c.movi(0xFFFC_0000);
    c.a[6] = c.movi(0xFFF9_0000);
    super::pstk_call(c, 0xFF82_2AB0, 0xFF82_21F0);  // jump_angled_begin
}

pub fn run_tap_count_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF82_5A10);
}

/// reaction_table 40h = hit reaction 3Eh: Sektor-list attack 15h, the blast of Cyrax's bombs
pub fn react_cyrax_bomb(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_E1D0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_E210) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_E270) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFAD_E2A0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAD_E2D0) {
        return;
    }
    c.a[0] = c.movi(0xFFFD_0000);
    c.a[1] = c.movi(0xFFF4_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_E380, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_cyrax_bomb_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

pub fn cpu_air_sheeva(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0xFFB2_FF90);
    super::pstk_call(c, 0xFFB2_F2A0, 0xFFB2_4A00);  // cpu_walk_back_until
}

pub fn cpu_air_sheeva_b(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_F330) {
        return;
    }
    c.cmp(c.a[3], 0xC0);
    if c.cc(Cc::Lo) {
        return cpu_air_sheeva_f3b0(c);
    }
    c.a[0] = c.movi(0x14);
    super::jump_ptr(c, 0xFFA4_E4D0);  // move_dispatch_2
}

fn cpu_air_sheeva_f3b0(c: &mut Ctx) {
    if c.call(super::misc::back_to_edge, 0xFFB2_F3D0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_33F0);  // cpu_jump_punch_in
    }
    super::jump_ptr(c, 0xFFB2_3EF0);  // cpu_jump_back_do
}

/// endurance: char A0 walks in for the CPU side (partner_enter on p1 / p2 by A11), partner_wait, fight_start
pub fn endurance_partner_in(c: &mut Ctx) {
    c.a[5] = c.mov(c.a[0]);
    c.a[1] = c.ld(0x0106_0A10, 1);
    c.a[9] = c.movi(0x0106_0A60);
    c.a[11] = c.mov(c.a[11]);
    c.cmp(c.a[11], 0x1);
    if c.cc(Cc::Eq) {
        return endurance_partner_in_c890(c);
    }
    c.a[1] = c.ld(0x0106_15C0, 1);
    c.a[9] = c.movi(0x0106_1610);
    endurance_partner_in_c890(c);
}

fn endurance_partner_in_c890(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF80_E900, 0xFF80_C8B0) {  // partner_enter
        return;
    }
    super::pstk_call(c, 0xFF80_C8B0, 0xFF80_E830);  // partner_wait
}

pub fn endurance_partner_in_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_C920, 0xFF80_D840);  // fight_start
}

pub fn endurance_partner_in_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF80_C9B0);
}

/// human input: do_move_crouch_hk, action 60Bh, anim_play_action0
pub fn human_crouch_hk(c: &mut Ctx) {
    super::pstk_call(c, 0xFF82_0C10, 0xFF9D_7270);  // do_move_crouch_hk
}

/// (was graveyard_obj_a) run in session 80 over stage 13h (moves/unref_portal_spark): a swirling spark at the portal path's centre, images FFCE8720.. (14), hidden 30h frames between plays; object FFCE8720 at 5C00B0h on list 105DBF0 ...; named by the object script at ~FF958100
pub fn unref_portal_spark(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_8720);
    c.a[4] = c.movi(0x005C_00B0);
    if c.call(super::create::obj_create_xy, 0xFF95_83C0) {
        return;
    }
    c.b[4] = c.movi(0x0105_DBF0);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_insert_list, 0xFF95_8430) {
        return;
    }
    unref_portal_spark_8430(c);
}

fn unref_portal_spark_8430(c: &mut Ctx) {
    c.a[9] = c.movi(0xFF95_85C0);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFF95_8470, 0xFF9B_BDE0);  // anim_play_b
}

pub fn unref_portal_spark_b(c: &mut Ctx) {
    c.a[11] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.movi(0x4000);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFF95_8590) {
        return;
    }
    c.st_(c.a[8] + 0xB0, 0, c.a[11]);
    unref_portal_spark_8430(c);
}

/// block_reactions 15h: Motaro (attacks 0 1 3) and Shao Kahn (0-5)
pub fn block_boss(c: &mut Ctx) {
    c.a[7] = c.clr();
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    if c.call(super::react::block_react_begin, 0xFFAE_F930) {
        return;
    }
    if c.call(super::sound::pick_random_inline2b, 0xFFAE_F960) {
        return;
    }
    c.a[0] = c.movi(0x0006_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_F9C0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_FA20) {
        return;
    }
    c.a[11] = c.movk(0x2);
    c.a[10] = c.movk(0x3);
    c.a[9] = c.movi(0xC);
    super::pstk_call(c, 0xFFAE_FA60, 0xFFAF_0D30);  // anim_rock
}

pub fn block_boss_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    super::jump_ptr(c, 0xFFAE_E340);
}

/// cyrax_ff_hk's A11: cyrax_aim_xvel, id 20h, xvel forward, ground_y = floor_y - 15h, anim rate 3, alt anim 4, yvel 0 ...
pub fn cyrax_bomb_aim(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAA_C5A0, 0xFFAA_BD10) {  // cyrax_aim_xvel
        return;
    }
    cyrax_bomb_aim_b(c);
}

pub fn cyrax_bomb_aim_b(c: &mut Ctx) {
    c.a[14] = c.movi(0x20);
    c.st_(c.a[13] + 0x20, 0, c.a[14]);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_BD70) {
        return;
    }
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[0] = c.sub(c.a[0], 0x15);
    c.st_(c.a[13] + 0x200, 0, c.a[0]);
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFAA_BE20) {
        return;
    }
    c.a[9] = c.movk(0x4);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_BE50) {
        return;
    }
    c.a[1] = c.clr();
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    if super::call_ptr(c, 0xFFAA_BFD0, 0xFFAA_BEA0) {  // cyrax_bomb_bounce
        return;
    }
    cyrax_bomb_aim_c(c);
}

pub fn cyrax_bomb_aim_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFB_0000);
    if super::call_ptr(c, 0xFFAA_BF50, 0xFFAA_BEF0) {  // cyrax_bounce_half
        return;
    }
    cyrax_bomb_aim_d(c);
}

pub fn cyrax_bomb_aim_d(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFD_0000);
    if super::call_ptr(c, 0xFFAA_BF50, 0xFFAA_BF40) {  // cyrax_bounce_half
        return;
    }
    super::jump_ptr(c, 0xFFAA_C250);
}

/// cpu_vs_jump_kicked for Mileena: move_dispatch_2 1Ah (mileena_bbd_hkhp)
pub fn cpu_vs_jump_kicked_mileena(c: &mut Ctx) {
    c.a[0] = c.movi(0x1A);
    super::pstk_call(c, 0xFFB3_0190, 0xFFA4_E4D0);  // move_dispatch_2
}

pub fn cpu_vs_jump_kicked_mileena_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// rounds 1/3+: p1_char vs team 2's first (p2_char = p1_partner), p1_partner = team 1's second
pub fn team_round_first(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_0A30, 0);
    c.a[2] = c.ld(0x0106_15E0, 0);
    c.a[3] = c.ld(0x0106_0980, 0);
    c.a[4] = c.ld(0x0106_0990, 0);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[1]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[2]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[3]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[4]); c.wl(a, v); }
    c.st_(0x0106_15E0, 0, c.a[3]);
    c.st_(0x0106_0980, 0, c.a[2]);
    team_round_first_b(c);
}

pub fn team_round_first_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_AAB0, 0xFF80_C0B0);  // vs_screen_first
}

pub fn team_round_first_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_AB20, 0xFF80_D0A0);  // round_setup
}

/// move_dispatch_3 7
pub fn cpu_air_subzero(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    super::pstk_call(c, 0xFFB2_FB80, 0xFFA9_C540);  // move_dispatch_3
}

pub fn cpu_air_subzero_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// A9 = char: a fighter object (FFB040D0) standing at scroll x + A1 (partner_enter,
pub fn fighter_obj_at(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[11] = c.mov(c.a[9]);
    if c.call(super::fighter::char_parts_list, 0xFFB0_17E0) {
        return;
    }
    if c.call(super::create::proc_obj_create, 0xFFB0_1810) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[11]);
    if c.call(super::fighter::stand_on_floor, 0xFFB0_1870) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[0] = c.or(c.a[0], 0x20);
    c.st_(c.a[13] + 0x210, 0, c.a[0]);
    if c.call(super::combo::fighter_palette, 0xFFB0_1990) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFB0_19C0) {
        return;
    }
}

/// jax_throw: victim anim 28h, Jax anim 23h, the slam steps (A5 table)
pub fn jax_throw_slam(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[5]);
    c.a[9] = c.movi(0x28);
    if c.call(super::throw::opp_char_anim, 0xFFAB_A630) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[9] = c.movi(0x23);
    if c.call(super::obj::char_anim_skip, 0xFFAB_A6B0) {
        return;
    }
    c.mmfm_sp(&[5]);
    c.a[4] = c.mov(c.a[5]);
    c.a[4] = c.sll(c.a[4], 0x5);
    c.a[9] = c.add(c.a[9], c.a[4]);
    c.a[5] = c.sll(c.a[5], 0x6);
    c.a[11] = c.add(c.a[11], c.a[4]);
    c.a[11] = c.add(c.a[11], c.a[5]);
    if c.call(super::misc::anim_step_both, 0xFFAB_A760) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::jump_ptr(c, 0xFFAB_A780);  // jax_throw_hits
}

/// A0 = how many of the 3 custom message lines (1408780, 14088A0, 14089C0) are not blank (custom_msg_read)
pub fn custom_msg_count(c: &mut Ctx) {
    c.mmtm_sp(&[1, 10]);
    c.a[1] = c.clr();
    c.a[10] = c.movi(0x0140_8780);
    if super::call_ptr(c, 0xFFB9_47B0, 0xFFB9_4670) {  // custom_msg_read
        return;
    }
    if c.cc(Cc::Eq) {
        return custom_msg_count_4690(c);
    }
    c.a[1] = c.add(c.a[1], 0x1);
    custom_msg_count_4690(c);
}

fn custom_msg_count_4690(c: &mut Ctx) {
    c.a[10] = c.movi(0x0140_88A0);
    if super::call_ptr(c, 0xFFB9_47B0, 0xFFB9_46E0) {  // custom_msg_read
        return;
    }
    if c.cc(Cc::Eq) {
        return custom_msg_count_4700(c);
    }
    c.a[1] = c.add(c.a[1], 0x1);
    custom_msg_count_4700(c);
}

fn custom_msg_count_4700(c: &mut Ctx) {
    c.a[10] = c.movi(0x0140_89C0);
    if super::call_ptr(c, 0xFFB9_47B0, 0xFFB9_4750) {  // custom_msg_read
        return;
    }
    if c.cc(Cc::Eq) {
        return custom_msg_count_4770(c);
    }
    c.a[1] = c.add(c.a[1], 0x1);
    custom_msg_count_4770(c);
}

fn custom_msg_count_4770(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[1]);
    c.mmfm_sp(&[1, 10]);
}

pub fn unref_streaks_screen(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1F70, 0xFFB6_8C70) {  // display_reset_hud
        return;
    }
    if super::call_ptr(c, 0xFF9B_2150, 0xFFB6_8CA0) {  // display_start_effc
        return;
    }
    if c.call(super::obj::frame_task_on, 0xFFB6_8CD0) {
        return;
    }
    if super::call_ptr(c, 0xFFB6_A510, 0xFFB6_8CF0) {  // streaks_backdrop
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFB6_8D40) {
        return;
    }
    if c.call(super::objlist::objects_reset, 0xFFB6_8D70) {
        return;
    }
    super::pstk_call(c, 0xFFB6_8D70, 0xFFB6_9220);  // streaks_title
}

pub fn unref_streaks_screen_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF96_EBC0);
    if c.call(super::palette::palette_fade_b, 0xFFB6_8E40) {
        return;
    }
    c.a[0] = c.movi(0x1E);
    if c.call(super::process::process_sleep, 0xFFB6_8E90) {
        return;
    }
    super::pstk_ret(c, 0xFFB6_8EB0);
}

/// 4 HUD images (FFD7BEF0, FFD7B780, FFD7BB00, FFD7BD30) into hud_blits (FF9A36F0)
pub fn hud_names_redraw(c: &mut Ctx) {
    c.a[0] = c.movi(0x0105_F2F0);
    c.a[1] = c.movi(0x0100_0100);
    c.a[2] = c.movi(0x202);
    c.a[7] = c.movi(0xFFD7_BEF0);
    c.a[4] = c.movi(0x001A_0018);
    if c.call(super::boot::dma_cmd_push, 0xFF9A_35C0) {
        return;
    }
    c.a[7] = c.movi(0xFFD7_B780);
    c.a[4] = c.add(c.a[4], 0x7);
    if c.call(super::boot::dma_cmd_push, 0xFF9A_3620) {
        return;
    }
    c.a[7] = c.movi(0xFFD7_BB00);
    c.a[4] = c.add(c.a[4], 0x8);
    if c.call(super::boot::dma_cmd_push, 0xFF9A_3680) {
        return;
    }
    c.a[7] = c.movi(0xFFD7_BD30);
    c.a[4] = c.add(c.a[4], 0x4);
    if c.call(super::boot::dma_cmd_push, 0xFF9A_36E0) {
        return;
    }
}

/// "TWO ON TWO\nKOMBAT" (FFB01A50) at the 2 on 2's start
pub fn two_on_two_title(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB0_1A50);
    c.a[9] = c.movi(0x0080_00C8);
    super::pstk_call(c, 0xFFB0_14D0, 0xFFB6_2FE0);  // text_style_c
}

/// tower_pick_wait: image for tower A11 (FFA85FC0), both objects moved by the image's offset, sound 43Dh
pub fn tower_pick_image(c: &mut Ctx) {
    c.mmtm_sp(&[1, 8]);
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFA8_5FC0);
    c.a[1] = c.ld(c.a[0], 1);
    c.a[8] = c.mov(c.a[9]);
    if c.call(super::image::obj_set_image_keep, 0xFFA8_5EB0) {
        return;
    }
    c.mmfm_sp(&[1, 8]);
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.ld(c.a[9] + 0x90, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(c.a[9] + 0x90, 0, c.a[0]);
    c.a[3] = c.movi(0x43D);
    super::jump_ptr(c, 0xFFB5_A110);  // sound_send
}

/// game_state 2, 5, 6, 7 (a challenger): credits, vram_clear, screen_reset, stage_next ...
pub fn start_press_fight(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[2]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[4]); c.wl(a, v); }
    c.a[0] = c.ld(c.a[2], 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF96_9950);  // process_die
    }
    if c.call(super::hud::credits_short_start, 0xFF80_88E0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF96_9950);  // process_die
    }
    if c.call(super::boot::vram_clear, 0xFF80_8940) {
        return;
    }
    if c.call(super::misc::screen_reset, 0xFF80_8970) {
        return;
    }
    if c.call(super::round::stage_next, 0xFF80_8990) {
        return;
    }
    c.b[0] = c.ld(0x0106_09A0, 0);
    c.b[1] = c.ld(0x0106_1550, 0);
    if c.call(super::round::game_vars_reset, 0xFF80_8A10) {
        return;
    }
    c.st_(0x0106_09A0, 0, c.b[0]);
    c.st_(0x0106_1550, 0, c.b[1]);
    c.a[4] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[2] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::jump_ptr(c, 0xFF80_9570);
}

/// A0 = this side's state, A7 = the other's: C = this side's stick / start count
pub fn mode_side_controls(c: &mut Ctx) {
    c.cmp(c.a[0], 0x0);
    if c.cc(Cc::Eq) {
        return mode_side_controls_32b0(c);
    }
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Eq) {
        return mode_side_controls_33e0(c);
    }
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return mode_side_controls_3320(c);
    }
    mode_side_controls_33e0(c);
}

fn mode_side_controls_32b0(c: &mut Ctx) {
    c.cmp(c.a[7], 0x2);
    if c.cc(Cc::Eq) {
        return mode_side_controls_33c0(c);
    }
    c.cmp(c.a[7], 0x1);
    if c.cc(Cc::Eq) {
        return mode_side_controls_33e0(c);
    }
    mode_side_controls_33e0(c);
}

fn mode_side_controls_3320(c: &mut Ctx) {
    c.cmp(c.a[7], 0x0);
    if c.cc(Cc::Eq) {
        return mode_side_controls_33c0(c);
    }
    c.cmp(c.a[7], 0x2);
    if c.cc(Cc::Eq) {
        return mode_side_controls_33c0(c);
    }
    c.cmp(c.a[7], 0x1);
    if c.cc(Cc::Eq) {
        return mode_side_controls_33e0(c);
    }
    mode_side_controls_33e0(c);
}

fn mode_side_controls_33c0(c: &mut Ctx) {
    c.setc(false);
}

fn mode_side_controls_33e0(c: &mut Ctx) {
    c.setc(true);
}

/// (kano / cyrax / scorpion / smoke air throws) move_begin_air, dark_flash_38, the victim's
pub fn air_throw_begin(c: &mut Ctx) {
    if c.call(super::misc::move_begin_air, 0xFFAB_F1E0) {
        return;
    }
    if c.call(super::fighter::dark_flash_38, 0xFFAB_F210) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::obj::delete_attached_obj, 0xFFAB_F260) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::throw::opp_char_anim, 0xFFAB_F2B0) {
        return;
    }
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[11] = c.mov(c.a[9]);
    c.mmfm_sp(&[9]);
    if c.call(super::obj::char_anim_alt, 0xFFAB_F330) {
        return;
    }
    c.a[0] = c.movi(0x504);
    if c.call(super::throw::throw_grab_start, 0xFFAB_F370) {
        return;
    }
    c.a[0] = c.movi(0x30);
    c.st_(0x0106_2140, 0, c.a[0]);
}

/// cpu_vs_sweep's answer with its back to the edge (back_to_edge): fighter_stop, face, anim 6,
pub fn cpu_crouch_block_now(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFB2_8800) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFB2_8830) {
        return;
    }
    c.a[9] = c.movk(0x6);
    if c.call(super::cpu::char_anim_stub, 0xFFB2_8860) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movi(0x701);
    super::pstk_call(c, 0xFFB2_8890, 0xFF9B_B520);  // anim_play_action
}

pub fn cpu_crouch_block_now_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x80);
    super::pstk_call(c, 0xFFB2_8920, 0xFFB2_74D0);  // cpu_block_hold
}

pub fn cpu_crouch_block_now_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// slides, then deleted
pub fn piece_land_vanish(c: &mut Ctx) {
    if c.call(super::sound::sound_pick_3c, 0xFFB5_0E60) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movi(0x0004_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB5_0EF0) {  // random_range
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0xD);
    c.a[2] = c.movi(0x4000);
    c.a[3] = c.movk(0x2);
    super::pstk_call(c, 0xFFB5_0F60, 0xFFB5_1040);  // obj_move_set
}

pub fn piece_land_vanish_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFB5_1010) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// sound group 2, shake 60006h, knocked back xvel 5.0, yvel -3.0, anim 1Eh
pub fn react_knock_shake(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_BDC0) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_BDF0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_BE50) {
        return;
    }
    c.a[0] = c.movi(0x0005_0000);
    c.a[1] = c.movi(0xFFFD_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_BF10, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_knock_shake_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// 1Fh steps of 105xxxx, a frame each, die
pub fn fade_in_proc(c: &mut Ctx) {
    c.a[10] = c.movi(0x1F);
    fade_in_proc_c070(c);
}

fn fade_in_proc_c070(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[1]);
    c.a[1] = c.sll(c.a[1], 0x5);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.a[1] = c.sll(c.a[1], 0x5);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.st_(0x0105_D7E0, 0, c.a[0]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF96_C150) {
        return;
    }
    fade_in_proc_b(c);
}

pub fn fade_in_proc_b(c: &mut Ctx) {
    c.a[10] = c.sub(c.a[10], 0x2);
    if c.cc(Cc::Ge) {
        return fade_in_proc_c070(c);
    }
    c.a[0] = c.clr();
    c.st_(0x0105_D7E0, 0, c.a[0]);
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// text block FFB94000 prints the line in 10BA960 at y A9 (then A9 + Fh)
pub fn custom_msg_line(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[8] = c.movi(0xFFB9_4000);
    if c.call(super::text::text_block_load, 0xFFB9_3EC0) {
        return;
    }
    c.a[8] = c.movi(0x010B_A960);
    c.mmfm_sp(&[9]);
    c.a[9] = c.sll(c.a[9], 0x10);
    c.a[9] = c.add(c.a[9], 0xC8);
    super::pstk_call(c, 0xFFB9_3F40, 0xFFB6_C200);  // text_print
}

pub fn custom_msg_line_b(c: &mut Ctx) {
    c.mmfm_sp(&[9]);
    c.a[9] = c.add(c.a[9], 0xF);
}

/// C: this side has a round and the opponent none, own health >= the opponent's, which is <= 53h
pub fn cpu_far_ahead(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_50B0, 0xFFB1_C200) {  // side_wins
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB2_0940);
    }
    if super::call_ptr(c, 0xFF9B_5180, 0xFFB1_C260) {  // opp_wins
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFB2_0940);
    }
    if super::call_ptr(c, 0xFF9B_4F60, 0xFFB1_C2C0) {  // opp_health
        return;
    }
    c.a[5] = c.mov(c.a[0]);
    if c.call(super::hit::side_health, 0xFFB1_C300) {
        return;
    }
    c.cmp(c.a[0], c.a[5]);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_0940);
    }
    c.cmp(c.a[5], 0x53);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0940);
    }
    super::jump_ptr(c, 0xFFB2_0920);
}

/// by distance: < C0h run in 40h and uppercut, > F0h FFB26250; else back off to the edge or
pub fn cpu_vs_sindel_air_dflk_ans(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_0D00) {
        return;
    }
    c.cmp(c.a[3], 0xC0);
    if c.cc(Cc::Lo) {
        return cpu_vs_sindel_air_dflk_ans_0f70(c);
    }
    c.cmp(c.a[3], 0xF0);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_6250);
    }
    if c.call(super::misc::back_to_edge, 0xFFB3_0D90) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_3EF0);  // cpu_jump_back_do
    }
    super::pstk_call(c, 0xFFB3_0DB0, 0xFFB2_5280);  // cpu_wait_proj_out
}

pub fn cpu_vs_sindel_air_dflk_ans_b(c: &mut Ctx) {
    c.a[11] = c.clr();
    super::pstk_call(c, 0xFFB3_0E30, 0xFFAC_C540);  // jump_up_begin
}

pub fn cpu_vs_sindel_air_dflk_ans_c(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0x40);
    super::pstk_call(c, 0xFFB3_0EE0, 0xFFB2_2A40);  // cpu_run_to
}

pub fn cpu_vs_sindel_air_dflk_ans_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

fn cpu_vs_sindel_air_dflk_ans_0f70(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0x40);
    super::pstk_call(c, 0xFFB3_0FB0, 0xFFB2_2A40);  // cpu_run_to
}

pub fn cpu_vs_sindel_air_dflk_ans_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_6670);  // cpu_uppercut
}

/// liukang_ff_lplk / _hplk in the air: move_begin_air_flip, action 15h (seen: moves/liukang_air_hp)
pub fn liukang_air_fireball(c: &mut Ctx) {
    c.a[10] = c.clr();
    if c.call(super::proj::move_begin_air_flip, 0xFFAA_8320) {
        return;
    }
    c.a[1] = c.movi(0x15);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[0] = c.clr();
    if c.call(super::misc::char_sound_stub, 0xFFAA_8390) {
        return;
    }
    c.a[9] = c.movk(0x1);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_83C0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAA_83D0, 0xFF9B_B540);  // anim_play
}

pub fn liukang_air_fireball_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAA_8720);
}

/// react_crouch_lp's A5: hit_sound_hard, sound group 6, corner_pushback 3, knocked up (x 3.8, yvel -6.0, anim 1Eh)
pub fn react_crouch_lp_knock(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAD_D630) {
        return;
    }
    if c.call(super::react::sound_group_6, 0xFFAD_D660) {
        return;
    }
    c.a[1] = c.movk(0x3);
    if c.call(super::misc::corner_pushback, 0xFFAD_D690) {
        return;
    }
    c.a[0] = c.movi(0x0003_8000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_D750, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_crouch_lp_knock_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// CPU: face the opponent, walk forward while still facing it
pub fn cpu_walk_turn(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_4850) {
        return;
    }
    if c.call(super::cpu::cpu_walk_fwd_start, 0xFFB2_4870) {
        return;
    }
    cpu_walk_turn_4870(c);
}

fn cpu_walk_turn_4870(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB2_48A0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_7B00);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_4910) {
        return;
    }
    cpu_walk_turn_b(c);
}

pub fn cpu_walk_turn_b(c: &mut Ctx) {
    if c.call(super::cpu::round_end_jump_jmp, 0xFFB2_4930) {
        return;
    }
    if c.call(super::cpu::anim_tick_stub, 0xFFB2_4950) {
        return;
    }
    if c.call(super::cpu::cpu_react, 0xFFB2_4970) {
        return;
    }
    cpu_walk_turn_c(c);
}

pub fn cpu_walk_turn_c(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[10]);
    if super::call_ptr(c, c.a[11], 0xFFB2_4990) {
        return;
    }
    c.mmfm_sp(&[10]);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB3_A210);  // cpu_return
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cpu_walk_turn_4870(c);
    }
    super::jump_ptr(c, 0xFFB3_A210);  // cpu_return
}

/// 10Dh: sweep (B+LK)
pub fn cpu_vs_sweep(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2270, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Lo) {
        return cpu_vs_sweep_81a0(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x1F0, 0);
    c.cmp(c.a[0], 0x507);
    if c.cc(Cc::Eq) {
        return cpu_vs_sweep_b(c);
    }
    c.cmp(c.a[0], 0x309);
    if c.cc(Cc::Eq) {
        return cpu_vs_sweep_b(c);
    }
    cpu_vs_sweep_81a0(c);
}

fn cpu_vs_sweep_81a0(c: &mut Ctx) {
    if c.call(super::cpu::opp_attack_test, 0xFFB3_81C0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
    }
    if c.call(super::cpu::cpu_answer_pick, 0xFFB3_8200) {
        return;
    }
    cpu_vs_sweep_b(c);
}

pub fn cpu_vs_sweep_b(c: &mut Ctx) {
    if c.call(super::misc::back_to_edge, 0xFFB3_8260) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_87D0);  // cpu_crouch_block_now
    }
    super::jump_ptr(c, 0xFFB2_3EF0);  // cpu_jump_back_do
}

/// kano_throw's process (as the victim): fighter_jump0 (10.0, -1.0, 0.6000), damage from FFAB6800, FFAF1370
pub fn kano_throw_victim(c: &mut Ctx) {
    c.a[0] = c.movi(0x000A_0000);
    c.a[1] = c.movi(0xFFFF_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x6);
    super::pstk_call(c, 0xFFAB_81A0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn kano_throw_victim_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFAB_6800);
    if c.call(super::attack::opp_char_word, 0xFFAB_8270) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    if c.call(super::hit::damage_obj, 0xFFAB_82B0) {
        return;
    }
    super::jump_ptr(c, 0xFFAF_1370);
}

/// (loop step) after the sleep: HP pressed within Ch frames and the button side changed (FFABA900) -> +250h = 1 (another slam)
pub fn jax_throw_hits(c: &mut Ctx) {
    if c.call(super::process::process_sleep, 0xFFAB_A7B0) {
        return;
    }
    jax_throw_hits_b(c);
}

pub fn jax_throw_hits_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2450);
    if c.call(super::obj::frames_since_press, 0xFFAB_A810) {
        return;
    }
    c.cmp(c.a[1], 0xC);
    if c.cc(Cc::Hi) {
        return jax_throw_hits_a8a0(c);
    }
    if super::call_ptr(c, 0xFFAB_A900, 0xFFAB_A860) {  // jax_throw_side_btn
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x230, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Eq) {
        return jax_throw_hits_a8d0(c);
    }
    jax_throw_hits_a8a0(c);
}

fn jax_throw_hits_a8a0(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
    jax_throw_hits_a8d0(c);
}

fn jax_throw_hits_a8d0(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_A8F0);
}

/// C when the opponent is not rising and opp_height <= 70h (cpu_air_kunglao)
pub fn cpu_cond_opp_low_falling(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_9080, 0xFFB2_F840) {  // opp_yvel
        return;
    }
    if c.cc(Cc::Mi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    if c.call(super::normals::opp_height, 0xFFB2_F890) {
        return;
    }
    c.cmp(c.a[0], 0x70);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// misc_proc_table 33h: sounds 0 and 1, shake_screen, body parts flying (FFB4F410)
pub fn misc_explode(c: &mut Ctx) {
    c.a[0] = c.movi(0x0);
    if c.call(super::sound::sound_call, 0xFFB4_50E0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFB4_5130) {
        return;
    }
    c.a[11] = c.movi(0x000C_0012);
    if c.call(super::attack::shake_screen, 0xFFB4_5190) {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB4_5260);
    super::pstk_call(c, 0xFFB4_51D0, 0xFFB4_F410);  // pieces_spray
}

pub fn misc_explode_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB4_2650);  // misc_20_pieces
}

/// team_fighter_down case 3 (a 2 on 2 round over on time): kode_battle_on = 1, time_is_up ...
pub fn team_round_timeout(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[11]);
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2230, 0, c.a[0]);
    super::pstk_call(c, 0xFF80_B0C0, 0xFF81_24D0);  // time_is_up
}

pub fn team_round_timeout_b(c: &mut Ctx) {
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::pstk_call(c, 0xFF80_B150, 0xFF80_DD20);  // health_outcome
}

pub fn team_round_timeout_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF80_AF50);  // team_round_over
}

pub fn unref_screen_blank(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF9C_1000) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0105_D7E0, 0, c.a[0]);
    c.st_(0x0105_D810, 0, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2160, 0, c.a[0]);
    if c.call(super::hud::hud_hide, 0xFF9C_10E0) {
        return;
    }
    if c.call(super::sound::sound_send_clear, 0xFF9C_1110) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFF9C_1140) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFF9C_1190) {
        return;
    }
    super::pstk_ret(c, 0xFF9C_11B0);
}

pub fn unref_screen_blank_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x800);
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFF96_E630);
    if c.call(super::process::process_create, 0xFF9C_1260) {
        return;
    }
    super::pstk_call(c, 0xFF9C_1260, 0xFF9C_1350);  // attract_screen_clear
}

pub fn unref_screen_blank_c(c: &mut Ctx) {
    if c.call(super::hud::attract_vars, 0xFF9C_12F0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_0960, 0, c.a[0]);
    super::jump_ptr(c, 0xFF9B_D800);
}

/// A1 = FFDE4980 + (A0 - 1, 0 above 3Dh) * 1E0h (adjustment text entry)
pub fn adj1_text_ptr(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return adj1_text_ptr_83e0(c);
    }
    c.cmp(c.a[0], 0x3D);
    if c.cc(Cc::Ls) {
        return adj1_text_ptr_83d0(c);
    }
    c.a[0] = c.movi(0x1);
    adj1_text_ptr_83d0(c);
}

fn adj1_text_ptr_83d0(c: &mut Ctx) {
    c.a[0] = c.sub(c.a[0], 0x1);
    adj1_text_ptr_83e0(c);
}

fn adj1_text_ptr_83e0(c: &mut Ctx) {
    c.a[1] = c.movi(0x1E0);
    c.a[1] = c.mpyu(c.a[0], c.a[1]) as u32;
    c.a[1] = c.add(c.a[1], 0xFFDE_4980);
    c.a[6] = c.mov(c.a[1]);
    c.mmfm_sp(&[0, 1]);
}

pub fn cyrax_lp(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x290, 1);
    c.a[0] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[0], 0xFFA5_A360);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    if c.call(super::obj::y_distance, 0xFF9D_5DD0) {
        return;
    }
    c.cmp(c.a[3], 0x30);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    if c.call(super::obj::x_distance, 0xFF9D_5E40) {
        return;
    }
    c.cmp(c.a[3], 0x50);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    c.a[7] = c.movi(0xFFAB_6100);
    super::jump_ptr(c, 0xFF9D_85D0);
}

/// block_reactions 2 (every uppercut, attack 8; was block_high_punch): shake 40004h, pushed back 4.0, rock 2 x 4 (moves/block_uppercut: P2 blocks Liu Kang's uppercut, session 81)
pub fn block_uppercut(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFAE_F770) {
        return;
    }
    c.a[11] = c.movi(0x0004_0004);
    if c.call(super::attack::shake_screen, 0xFFAE_F7D0) {
        return;
    }
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.movi(0xFFAE_B2E0);
    if c.call(super::react::block_react_begin, 0xFFAE_F840) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_F8A0) {
        return;
    }
    c.a[11] = c.movk(0x2);
    c.a[10] = c.movk(0x4);
    super::jump_ptr(c, 0xFFAF_0920);  // block_rock
}

/// move_table_3 8 (no stub, no input: nothing starts it): action 7, char_anim_play 30024h (a
pub fn unref_move3_08_proj(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x7);
    if c.call(super::proj::move_begin_action_flip, 0xFFAA_E490) {
        return;
    }
    c.a[9] = c.movi(0x0003_0024);
    super::pstk_call(c, 0xFFAA_E4C0, 0xFF9B_B100);  // char_anim_play
}

pub fn unref_move3_08_proj_b(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAA_E5D0);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_E580) {
        return;
    }
    c.a[1] = c.movi(0x18);
    super::jump_ptr(c, 0xFFAB_5490);  // action_604_sleep
}

/// 607h: the opponent stunned by Cyrax's bomb (react_cyrax_bb_lk)
pub fn cpu_vs_bombed(c: &mut Ctx) {
    if c.call(super::cpu::cpu_answer_chance, 0xFFB3_4900) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
    }
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0x40);
    super::pstk_call(c, 0xFFB3_4960, 0xFFB2_2A40);  // cpu_run_to
}

pub fn cpu_vs_bombed_b(c: &mut Ctx) {
    if c.call(super::obj::opp_grounded_jmp, 0xFFB3_49F0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_6670);  // cpu_uppercut
    }
    super::jump_ptr(c, 0xFFB2_3530);
}

/// subzero_throw's process (as the victim): fighter_jump0 (6.0, -6.0, 0.A000), 19h damage, FFAF1370
pub fn subzero_throw_victim(c: &mut Ctx) {
    c.a[0] = c.movi(0x0006_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFAB_D430, 0xFF9B_41E0);  // fighter_jump0
}

pub fn subzero_throw_victim_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x19);
    if c.call(super::hit::damage_obj, 0xFFAB_D4F0) {
        return;
    }
    super::jump_ptr(c, 0xFFAF_1370);
}

/// A0 = the next char of endurance list FFA88960[A0 & 7Fh] (index +190h, incremented)
pub fn endurance_char_next(c: &mut Ctx) {
    c.a[0] = c.and(c.a[0], 0xFFFF_FF7F);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFA8_8960);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[1] = c.ld(c.a[13] + 0x190, 0);
    c.a[1] = c.add(c.a[1], 0x1);
    c.st_(c.a[13] + 0x190, 0, c.a[1]);
    c.a[1] = c.sll(c.a[1], 0x4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 0);
}

pub fn shang_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_AE20) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_AE30, 0xFFAB_EAE0);  // throw_anim
}

pub fn shang_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_AEF0) {
        return;
    }
    shang_throw_c(c);
}

pub fn shang_throw_c(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_4, 0xFFAB_AF10) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::jump_ptr(c, 0xFFAB_B050);
}

/// crouch, hold the block 80h, then try uppercut / sweep
pub fn cpu_ans_crouch_block(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB3_7A10, 0xFFB2_8430);  // cpu_crouch_now
}

pub fn cpu_ans_crouch_block_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x80);
    super::pstk_call(c, 0xFFB3_7AA0, 0xFFB2_74D0);  // cpu_block_hold
}

pub fn cpu_ans_crouch_block_c(c: &mut Ctx) {
    if c.call(super::cpu::cpu_try_uppercut, 0xFFB3_7B30) {
        return;
    }
    if c.call(super::cpu::cpu_try_sweep, 0xFFB3_7B50) {
        return;
    }
    super::jump_ptr(c, 0xFFB3_A090);
}

/// A1 = p?_state: state 2 -> 0 and its match wins (A2) = 0
pub fn side_drop(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[1], 0);
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Ne) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[1], 0, c.a[0]);
    c.st_(c.a[2], 0, c.a[0]);
}

pub fn side_drop_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_09A0, 0, c.a[0]);
    c.st_(0x0106_1550, 0, c.a[0]);
}

pub fn unref_coin_meter_tick(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 7]);
    unref_coin_meter_tick_b(c);
}

pub fn unref_coin_meter_tick_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_A8A0, 0);
    c.a[0] = c.add(c.a[0], 0x1);
    c.st_(0x010B_A8A0, 0, c.a[0]);
    if c.call(super::misc::coin_meter_find, 0xFFB9_2170) {
        return;
    }
    if c.cc(Cc::Ne) {
        return unref_coin_meter_tick_2210(c);
    }
    c.a[1] = c.movi(0x8C0A);
    c.a[7] = c.movi(0xFFB9_2430);
    if c.call(super::process::process_create, 0xFFB9_2210) {
        return;
    }
    unref_coin_meter_tick_2210(c);
}

fn unref_coin_meter_tick_2210(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 7]);
}

/// wait up to 40h frames for ptr_FFB30380 ...
pub fn cpu_air_kano(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0xFFB3_0380);
    super::pstk_call(c, 0xFFB3_0050, 0xFFB2_4820);  // cpu_walk_turn
}

pub fn cpu_air_kano_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1C);
    super::pstk_call(c, 0xFFB3_00E0, 0xFFA4_E4D0);  // move_dispatch_2
}

pub fn cpu_air_kano_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// crouch_begin, hold the block 80h frames, then FFB25860
pub fn cpu_crouch_block(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_81F0, 0xFF82_04B0);  // crouch_begin
}

pub fn cpu_crouch_block_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x80);
    super::pstk_call(c, 0xFFB2_8280, 0xFFB2_74D0);  // cpu_block_hold
}

pub fn cpu_crouch_block_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_5860);
}

/// A0 = long table, entry cpu_level
pub fn cpu_level_long(c: &mut Ctx) {
    if c.call(super::cpu::cpu_level_get, 0xFFB2_0A90) {
        return;
    }
    c.a[1] = c.sll(c.a[1], 0x5);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 1);
}

pub fn cpu_level_long_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

pub fn cpu_level_long_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}

pub fn cpu_level_long_d(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x160, 0, c.a[0]);
    cpu_level_long_e(c);
}

pub fn cpu_level_long_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
}

/// word 105D7E0 (copied each frame to 18803F0 in palette RAM, probably the backdrop
pub fn screen_flash(c: &mut Ctx) {
    c.a[9] = c.ld(0x0105_D7E0, 0);
    c.a[0] = c.movi(0xFFFF);
    c.st_(0x0105_D7E0, 0, c.a[0]);
    if c.call(super::obj::frame_task_off, 0xFFB5_3E40) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFB5_3E90) {
        return;
    }
    screen_flash_b(c);
}

pub fn screen_flash_b(c: &mut Ctx) {
    c.st_(0x0105_D7E0, 0, c.a[9]);
    if c.call(super::obj::frame_task_on, 0xFFB5_3EF0) {
        return;
    }
    super::pstk_ret(c, 0xFFB5_3F10);
}

/// block_reactions 11h: high punch: pushed back 2.0, rock 2 x 3
pub fn block_high_punch(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB5_7F60, 0xFFAF_04D0) {  // sound_pick_1F0F
        return;
    }
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.movi(0xFFAF_05D0);
    if c.call(super::react::block_react_begin, 0xFFAF_0540) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAF_05A0) {
        return;
    }
    c.a[11] = c.movk(0x2);
    c.a[10] = c.movk(0x3);
    super::jump_ptr(c, 0xFFAF_0920);  // block_rock
}

/// reaction_table 0 (force_reaction A10 0 from kano_df_lplk): knocked away (fighter_jump0 x 4.0, yvel -4.0, anim 1Eh); seen: moves/close_kano_grab
pub fn react_kano_df_lplk(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movi(0xFFFC_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_D110, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_kano_df_lplk_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

/// A0 = |x to the opponent| << 16 / 20h (cross in 20h frames) ...
pub fn cyrax_aim_xvel(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x90, 0);
    c.a[1] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.a[1] = c.abs(c.a[1]);
    c.a[1] = c.sll(c.a[1], 0x10);
    c.a[11] = c.movi(0x20);
    c.a[1] = c.divs_odd(c.a[11], c.a[1]);
    c.a[0] = c.mov(c.a[1]);
}

pub fn unref_portal_block_start(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_4A70);
    if c.call(super::create::obj_create_flag1, 0xFF95_8200) {
        return;
    }
    if c.call(super::objfx::obj_center_x, 0xFF95_8230) {
        return;
    }
    c.a[0] = c.movi(0x60);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFF95_82A0) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF95_BC40);
    if c.call(super::process::process_create, 0xFF95_8320) {
        return;
    }
}

/// block_reactions 0Ah: crouch LP, crouch LK
pub fn block_crouch_low(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.clr();
    c.a[7] = c.movi(0xFFAE_B280);
    if c.call(super::react::block_react_begin, 0xFFAF_00E0) {
        return;
    }
    if super::call_ptr(c, 0xFFB5_7F60, 0xFFAF_0110) {  // sound_pick_1F0F
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAF_0170) {
        return;
    }
    c.a[11] = c.movk(0x2);
    c.a[10] = c.movk(0x3);
    super::jump_ptr(c, 0xFFAF_0920);  // block_rock
}

/// block_reactions 0Bh: crouch HK
pub fn block_crouch_hk(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.clr();
    c.a[7] = c.movi(0xFFAE_B280);
    if c.call(super::react::block_react_begin, 0xFFAF_0230) {
        return;
    }
    if c.call(super::sound::pick_random_inline2b, 0xFFAF_0260) {
        return;
    }
    c.a[0] = c.movi(0x0005_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAF_02C0) {
        return;
    }
    c.a[11] = c.movk(0x2);
    c.a[10] = c.movk(0x3);
    super::jump_ptr(c, 0xFFAF_0920);  // block_rock
}

/// (cpu_vs_roundhouse_2: attack_test 8 hit) crouch, cpu_block_hold 80h frames, cpu_uppercut
pub fn cpu_crouch_block_upper(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_8310, 0xFF82_04B0);  // crouch_begin
}

pub fn cpu_crouch_block_upper_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x80);
    super::pstk_call(c, 0xFFB2_83A0, 0xFFB2_74D0);  // cpu_block_hold
}

pub fn cpu_crouch_block_upper_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_6670);  // cpu_uppercut
}

/// round 2: both teams' second fighters start, the firsts become the partners
pub fn team_round_second(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_0A30, 0);
    c.a[2] = c.ld(0x0106_15E0, 0);
    c.a[3] = c.ld(0x0106_0980, 0);
    c.a[4] = c.ld(0x0106_0990, 0);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[1]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[2]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[3]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[4]); c.wl(a, v); }
    c.st_(0x0106_0A30, 0, c.a[2]);
    c.st_(0x0106_15E0, 0, c.a[4]);
    c.st_(0x0106_0980, 0, c.a[1]);
    c.st_(0x0106_0990, 0, c.a[3]);
    super::jump_ptr(c, 0xFF80_AAB0);
}

/// the +250h object: anim_play_b 4 with its gravity kept, then FF9FFBA0
pub fn reptile_fat_obj_play(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[13] + 0x250, 1);
    c.a[9] = c.ld(c.a[8] + 0x20, 1);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFF9F_F7B0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn reptile_fat_obj_play_b(c: &mut Ctx) {
    c.st_(c.a[8] + 0x20, 1, c.a[9]);
    super::jump_ptr(c, 0xFF9F_FBA0);
}

/// zero A13's process words +100h..+4A0h
pub fn proc_clear_vars(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.mov(c.a[13]);
    c.a[2] = c.mov(c.a[13]);
    c.a[1] = c.add(c.a[1], 0x100);
    c.a[2] = c.add(c.a[2], 0x4A0);
    proc_clear_vars_e030(c);
}

fn proc_clear_vars_e030(c: &mut Ctx) {
    loop {
        c.st_(c.a[1], 0, c.a[0]);
        c.a[1] = c.a[1].wrapping_add(c.fsize(0));
        c.cmp(c.a[2], c.a[1]);
        if c.cc(Cc::Gt) {
            continue;
        }
        return;
    }
}

pub fn unref_victory_anim_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::sound::char_sound, 0xFFB5_F8A0) {
        return;
    }
    if c.call(super::finish::camera_follow, 0xFFB5_F8D0) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_F8D0);  // victory_pose_default
}

/// MOVI A7 at FFABE0E0 (CALLA  opp_set_entry MOVI   18h,A0)
pub fn jax_backbreaker_opp_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_8000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFAB_E910, 0xFF9B_41E0);  // fighter_jump0
}

pub fn jax_backbreaker_opp_proc_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// move_table_2 0Bh (no stub, no input: nothing starts it): move_begin_air, anim_alt 2, action
pub fn unref_move2_0b_air(c: &mut Ctx) {
    if c.call(super::misc::move_begin_air, 0xFFA5_C190) {
        return;
    }
    c.a[9] = c.movk(0x2);
    if c.call(super::misc::char_anim_alt_jmp, 0xFFA5_C1C0) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA5_C1F0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0xC0);
    if c.call(super::combo::combo_end, 0xFFA5_C240) {
        return;
    }
    c.a[1] = c.movi(0x203);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    super::jump_ptr(c, 0xFFA5_C620);
}

pub fn unref_realm_spawner(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if super::call_ptr(c, 0xFF96_A630, 0xFFAD_1560) {  // random
        return;
    }
    c.a[11] = c.mov(c.a[0]);
    c.a[1] = c.movi(0x1A);
    c.a[7] = c.movi(0xFFAD_3A40);
    unref_realm_spawner_15c0(c);
}

fn unref_realm_spawner_15c0(c: &mut Ctx) {
    loop {
        if c.call(super::process::process_create, 0xFFAD_15F0) {
            return;
        }
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            continue;
        }
        c.a[0] = c.movi(0x320);
        if c.call(super::process::process_sleep, 0xFFAD_1650) {
            return;
        }
        return unref_realm_spawner(c);
    }
}

/// scorpion_fatality_b's process: fat_anim_48, obj_shake 4.0, then FFA27EE0
pub fn scorpion_fat_b_victim(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9F_E3E0, 0xFF9F_E2F0) {  // fat_anim_48
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0xC);
    super::pstk_call(c, 0xFF9F_E350, 0xFF9B_87F0);  // obj_shake
}

pub fn scorpion_fat_b_victim_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// alt anim 0Fh of char A0 (char_anim_alt_as), its first image as an object aligned to A11
pub fn reptile_fat_obj(c: &mut Ctx) {
    c.a[0] = c.movk(0xF);
    if super::call_ptr(c, 0xFFA0_00F0, 0xFFA0_0050) {  // char_anim_alt_as
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFFA0_0090) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA0_00E0) {
        return;
    }
}

/// up to C0h frames until the side's health (A9) is nonzero
pub fn partner_wait(c: &mut Ctx) {
    c.a[10] = c.movi(0xC0);
    partner_wait_e850(c);
}

fn partner_wait_e850(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF80_E8A0) {
        return;
    }
    partner_wait_b(c);
}

pub fn partner_wait_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 0);
    if c.cc(Cc::Ne) {
        return partner_wait_e8d0(c);
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return partner_wait_e850(c);
    }
    partner_wait_e8d0(c);
}

fn partner_wait_e8d0(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF80_E8F0);
}

/// the A10 object (the victim) gets A8's xvel / yvel, set_xvel_want
pub fn cyrax_throw_carry(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.st_(c.a[10] + 0x40, 1, c.a[0]);
    let src = c.a[8] + 0x60;
    let dst = c.a[10] + 0x60;
    c.mvm(src, dst, 1);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::obj::set_xvel_want, 0xFFAB_C350) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// action 302h, stop, face, crouch anim 4 (anim_play 1)
pub fn cpu_crouch_now(c: &mut Ctx) {
    c.a[1] = c.movi(0x302);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::cpu::fighter_stop_jmp2, 0xFFB2_8490) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFB2_84C0) {
        return;
    }
    c.a[9] = c.movk(0x4);
    if c.call(super::cpu::char_anim_stub, 0xFFB2_84F0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

/// CMOS 1401AB0 (two words + checksum word) = 0
pub fn coin_units_clear(c: &mut Ctx) {
    c.mmtm_sp(&[0, 7]);
    c.a[0] = c.clr();
    c.a[7] = c.movi(0x0140_1AB0);
    if c.call(super::cmos::cmos_write_word_next, 0xFFB9_78B0) {
        return;
    }
    if c.call(super::cmos::cmos_write_word_next, 0xFFB9_78E0) {
        return;
    }
    if c.call(super::cmos::cmos_write_word, 0xFFB9_7910) {
        return;
    }
    c.mmfm_sp(&[0, 7]);
}

/// "Penacho/Miller game": hidden_realm
pub fn ejb_penacho_miller(c: &mut Ctx) {
    if c.call(super::misc::process_kill_transient, 0xFFB8_5250) {
        return;
    }
    if super::call_ptr(c, 0xFF80_6050, 0xFFB8_5280) {  // video_reset
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB8_52B0) {
        return;
    }
    super::pstk_call(c, 0xFFB8_52B0, 0xFFAC_CDA0);  // hidden_realm
}

pub fn ejb_penacho_miller_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_7C00);  // warm_start
}

/// game_vars_reset with p1_state / p2_state kept (kode_battle_motaro_go)
pub fn game_vars_reset_keep(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_09A0, 0);
    c.a[2] = c.ld(0x0106_1550, 0);
    c.mmtm_sp(&[1, 2]);
    if c.call(super::round::game_vars_reset, 0xFF9A_A4F0) {
        return;
    }
    c.mmfm_sp(&[1, 2]);
    c.st_(0x0106_09A0, 0, c.a[1]);
    c.st_(0x0106_1550, 0, c.a[2]);
}

/// reaction_table 18h = hit reaction 16h: a kombo string hit (combo_descs FFAFE240 entries 6; ran in make pcs runs, 13h-16h in the attract demo)
pub fn react_kombo_18(c: &mut Ctx) {
    if c.call(super::sound::sound_2_shake, 0xFFAE_6600) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BD80);
    c.a[7] = c.clr();
    c.a[6] = c.movk(0x5);
    if c.call(super::react::hit_react_begin, 0xFFAE_6670) {
        return;
    }
    if c.call(super::obj::flags_set_4, 0xFFAE_66A0) {
        return;
    }
    if c.call(super::sound::sound_pick_2b, 0xFFAE_66D0) {
        return;
    }
    super::jump_ptr(c, 0xFFAE_67D0);
}

/// kombo step condition 5 (kombo_conds): opponent proc +390h >= 3: flags_set_half_damage on
pub fn close_hp_half_dmg_3(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[0] + 0x390, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Lo) {
        return close_hp_half_dmg_3_b(c);
    }
    c.a[0] = c.movi(0xFF9A_FF10);
    if c.call(super::misc::call_as_opponent, 0xFF9F_8490) {
        return;
    }
    close_hp_half_dmg_3_b(c);
}

pub fn close_hp_half_dmg_3_b(c: &mut Ctx) {
    c.setc(true);
}

/// case 5: p1_char = p2_char
pub fn unref_sabotage_same_char(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 1);
    c.a[1] = c.ld(0x0106_15E0, 1);
    c.st_(0x0106_0A30, 1, c.a[1]);
    c.st_(0x0106_15E0, 1, c.a[1]);
    unref_sabotage_same_char_b(c);
}

pub fn unref_sabotage_same_char_b(c: &mut Ctx) {
    c.a[14] = c.movi(0xFF2B_71E0);
    c.a[14] = c.add(c.a[14], 0x0055_6660);
    c.jump = Some(c.a[14]);
}

/// unref_sabotage case 1: p1 health (1060A60) and p2 health (1061610) = 0 (disguised addresses)
pub fn unref_sabotage_both_dead(c: &mut Ctx) {
    c.a[14] = c.clr();
    c.a[3] = c.movi(0x014B_A35F);
    c.a[4] = c.movi(0x00CC_803F);
    c.a[3] = c.sub(c.a[3], 0x0045_98FF);
    c.a[4] = c.add(c.a[4], 0x0039_95D1);
    c.st_(c.a[3], 0, c.a[14]);
    c.st_(c.a[4], 0, c.a[14]);
    super::jump_ptr(c, 0xFFB8_E720);
}

/// 105h (B+HK; was cpu_vs_sweep: 105h is the roundhouse, session 74)
pub fn cpu_vs_roundhouse(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_8780) {
        return;
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
    }
    if c.call(super::cpu::opp_attack_test, 0xFFB3_87E0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB3_89C0);  // cpu_vs_roundhouse_2
    }
    if c.call(super::cpu::fighter_stop_jmp2, 0xFFB3_8810) {
        return;
    }
    if c.call(super::cpu::cpu_try_sweep, 0xFFB3_8830) {
        return;
    }
    super::jump_ptr(c, 0xFFB2_3B00);  // cpu_projectile
}

/// bookkeeping between the modes' prices (FFB98B60 / FFB98D60, adjustments Bh / Ch)
pub fn mode_pick_2on2(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.cc(Cc::Eq) {
        return mode_pick_2on2_7500(c);
    }
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[1] = c.ld(0x0106_1550, 0);
    c.a[3] = c.mov(c.a[1]);
    c.a[3] = c.add(c.a[3], c.a[0]);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFA6_77D0);
    }
    c.a[2] = c.movi(0x2);
    if c.call(super::obj::eq_either, 0xFFA6_74E0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFA6_79C0);
    }
    super::jump_ptr(c, 0xFFA6_7830);
}

fn mode_pick_2on2_7500(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[1] = c.ld(0x0106_1550, 0);
    c.a[2] = c.movi(0x1);
    if c.call(super::obj::eq_either, 0xFFA6_75B0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFA6_7800);
    }
    super::jump_ptr(c, 0xFFA6_77D0);
}

/// on the opponent: +360h = A7, react_history_add (liukang_lk_hold_air, sonya_leg_grab)
pub fn opp_hit_history_add(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    c.st_(c.a[13] + 0x360, 0, c.a[7]);
    if super::call_ptr(c, 0xFFAE_E600, 0xFFAE_EC40) {  // react_history_add
        return;
    }
    c.mmfm_sp(&[8, 13]);
}

/// CPU: at a height -> cpu_projectile_go
pub fn air_cb_cpu_proj(c: &mut Ctx) {
    if c.call(super::obj::height_above_ground, 0xFFB2_F500) {
        return;
    }
    c.cmp(c.a[0], 0x40);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    if c.call(super::misc::proc_stack_reset_jmp, 0xFFB2_F5A0) {
        return;
    }
    super::jump_ptr(c, 0xFFB2_3B30);  // cpu_projectile_go
}

/// A0 = wins of A8's side (Z when none)
pub fn side_wins(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A90, 0);
    c.a[1] = c.ld(0x0106_09D0, 1);
    c.cmp(c.a[8], c.a[1]);
    if c.cc(Cc::Eq) {
        return side_wins_5160(c);
    }
    c.a[0] = c.ld(0x0106_1640, 0);
    side_wins_5160(c);
}

fn side_wins_5160(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[0]);
}

/// lp_press_frame of A8's side (+10h for side 2) ...
pub fn jax_throw_side_btn(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2470);
    c.a[1] = c.ld(c.a[8] + 0x1C0, 0);
    c.cmp(c.a[1], 0x1);
    if c.cc(Cc::Eq) {
        return jax_throw_side_btn_a990(c);
    }
    c.a[0] = c.add(c.a[0], 0x10);
    jax_throw_side_btn_a990(c);
}

fn jax_throw_side_btn_a990(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[0], 0);
}

/// liukang_lk_hold_air's process (as the victim): unless grounded, fighter_jump (0, 0, 0.6000) via FFAF1130
pub fn liukang_lk_hold_drop(c: &mut Ctx) {
    if c.call(super::obj::fighter_grounded, 0xFFAD_B310) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFAE_E310);
    }
    c.a[0] = c.clr();
    c.a[1] = c.clr();
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x5);
    super::jump_ptr(c, 0xFFAF_1130);
}

pub fn unref_sabotage(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB8_E2E0) {  // random
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB8_E350);
    c.a[0] = c.ld(c.a[0], 1);
    c.jump = Some(c.a[0]);
}

pub fn cpu_air_cyrax(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0xFFB2_F6A0);
    super::pstk_call(c, 0xFFB2_F610, 0xFFB2_4A00);  // cpu_walk_back_until
}

pub fn cpu_air_cyrax_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_3B00);  // cpu_projectile
}

/// move_dispatch_3 19h
pub fn cpu_air_stryker(c: &mut Ctx) {
    c.a[0] = c.movi(0x19);
    super::pstk_call(c, 0xFFB2_FAE0, 0xFFA9_C540);  // move_dispatch_3
}

pub fn cpu_air_stryker_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// move_dispatch_3 12h (Shang F B B +LK)
pub fn cpu_shang_fbblk(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    super::pstk_call(c, 0xFFB3_20E0, 0xFFA9_C540);  // move_dispatch_3
}

pub fn cpu_shang_fbblk_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// move_dispatch_1 0Bh (Stryker B F +HP)
pub fn cpu_stryker_bfhp(c: &mut Ctx) {
    c.a[0] = c.movk(0xB);
    super::pstk_call(c, 0xFFB3_2180, 0xFFAB_F7E0);  // move_dispatch_1
}

pub fn cpu_stryker_bfhp_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// move_dispatch_1 0Ah (Kano D F +HP+LK)
pub fn cpu_kano_dfhplk(c: &mut Ctx) {
    c.a[0] = c.movk(0xA);
    super::pstk_call(c, 0xFFB3_2220, 0xFFAB_F7E0);  // move_dispatch_1
}

pub fn cpu_kano_dfhplk_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// move_dispatch_1 1Ch (Ermac B D B +HK)
pub fn cpu_ermac_bdbhk(c: &mut Ctx) {
    c.a[0] = c.movk(0x1C);
    super::pstk_call(c, 0xFFB3_22C0, 0xFFAB_F7E0);  // move_dispatch_1
}

pub fn cpu_ermac_bdbhk_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// Sub-Zero D F B +HP (inline check FF9D9F40; move_table_3 7): the ice shower at -60h
pub fn subzero_dfb_hp(c: &mut Ctx) {
    c.a[11] = c.movi(0x60);
    c.a[11] = c.neg(c.a[11]);
    subzero_dfb_hp_b(c);
}

pub fn subzero_dfb_hp_b(c: &mut Ctx) {
    if c.call(super::obj::opp_is_right, 0xFFAB_2040) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFAB_2080);
    }
    c.a[11] = c.neg(c.a[11]);
    super::jump_ptr(c, 0xFFAB_2080);
}

/// the object A2's process killed (when it waits at FF9B36F0), then obj_delete
pub fn partner_obj_remove(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[2] + 0x20, 1);
    c.a[1] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[1], 0xFF9B_36F0);
    if c.cc(Cc::Ne) {
        return partner_obj_remove_3660(c);
    }
    if c.call(super::process::process_kill, 0xFF9B_3660) {
        return;
    }
    partner_obj_remove_3660(c);
}

fn partner_obj_remove_3660(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[2]);
    super::jump_ptr(c, 0xFF9B_6FF0);  // obj_delete
}

/// (was start_side_3_normal) picker process id Bh / Ch, its [+2D0h] must be Fh / 12h (P1 / P2; true on the starting square), UP held (IN0 & 1 / 100h) (tools/inputs/continue.txt at 6800)
pub fn random_select_normal(c: &mut Ctx) {
    c.a[5] = c.movk(0x1);
    c.a[6] = c.movk(0xF);
    c.a[0] = c.movi(0xB);
    c.a[14] = c.clr();
    c.cmp(c.a[2], 0x0106_09A0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF80_8FF0);
    }
    c.a[5] = c.movi(0x100);
    c.a[6] = c.movk(0x12);
    c.a[0] = c.movi(0xC);
    c.a[14] = c.clr();
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF80_8FF0);
    }
    super::jump_ptr(c, 0xFF80_8EE0);  // random_select_2on2
}

/// adj_get(1), then FFBB8330 with it
pub fn adj1_apply(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.movi(0x1);
    if c.call(super::cmos::adj_get, 0xFFBB_82E0) {
        return;
    }
    if super::call_ptr(c, 0xFFBB_8330, 0xFFBB_8300) {  // adj1_text_ptr
        return;
    }
    c.mmfm_sp(&[0]);
}

/// hit_count_inc, 19h ...
pub fn sheeva_throw_hit(c: &mut Ctx) {
    if c.call(super::misc::hit_count_inc, 0xFFAB_CFD0) {
        return;
    }
    c.a[10] = c.movi(0x19);
    c.a[0] = c.ld(c.a[13] + 0x370, 0);
    c.a[0] = c.add(c.a[0], c.a[10]);
    c.st_(c.a[13] + 0x370, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAB_D070);
}

/// move_to_opponent, obj_flip_x, obj_nudge A0, A1
pub fn unref_move_to_opp_nudge(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    if c.call(super::obj::move_to_opponent, 0xFFAB_57D0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAB_5800) {
        return;
    }
    c.mmfm_sp(&[0, 1]);
    if c.call(super::obj::obj_nudge, 0xFFAB_5850) {
        return;
    }
}

pub fn cpu_air_kunglao(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0xFFB2_F820);
    super::pstk_call(c, 0xFFB2_F790, 0xFFB2_4A00);  // cpu_walk_back_until
}

pub fn cpu_air_kunglao_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_3B00);  // cpu_projectile
}

pub fn cpu_air_jax(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0xFFB2_FF90);
    super::pstk_call(c, 0xFFB2_FE30, 0xFFB2_4A00);  // cpu_walk_back_until
}

pub fn cpu_air_jax_b(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_FEC0) {
        return;
    }
    c.cmp(c.a[3], 0xB0);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB3_A090);
    }
    super::pstk_call(c, 0xFFB2_FF00, 0xFF9D_73B0);  // do_jax_lk_hold
}

pub fn cpu_air_jax_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// fighter_obj_at x 30h, then process 24h partner_exit_left (endurance_title, two_on_two_title)
pub fn partner_out_left(c: &mut Ctx) {
    c.a[1] = c.movi(0x30);
    if super::call_ptr(c, 0xFFB0_1790, 0xFFB0_1700) {  // fighter_obj_at
        return;
    }
    c.a[1] = c.movi(0x24);
    c.a[7] = c.movi(0xFFB5_FFF0);
    if c.call(super::process::process_create, 0xFFB0_1780) {
        return;
    }
}

/// A0 = the round winner's char (round_end 1: P1)
pub fn round_winner_char(c: &mut Ctx) {
    c.a[3] = c.ld(0x0106_09D0, 1);
    c.a[1] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[1], 0x1);
    if c.cc(Cc::Eq) {
        return round_winner_char_e1e0(c);
    }
    c.a[3] = c.ld(0x0106_1580, 1);
    round_winner_char_e1e0(c);
}

fn round_winner_char_e1e0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[3] + 0x1F0, 0);
}

/// move_dispatch_1 4 (char_jump_inline entry)
pub fn cpu_move_1_4(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFB3_2030, 0xFFAB_F7E0);  // move_dispatch_1
}

pub fn cpu_move_1_4_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// cpu_move_2 0Ah (char_jump_inline entry)
pub fn cpu_move_2_a(c: &mut Ctx) {
    c.a[0] = c.movk(0xA);
    super::pstk_call(c, 0xFFB3_2360, 0xFFB3_9F60);  // cpu_move_2
}

pub fn cpu_move_2_a_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// char_anim_alt as if char A0 (char restored) (FFA00190: char_anim the same way)
pub fn char_anim_alt_as(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    if c.call(super::obj::char_anim_alt, 0xFFA0_0160) {
        return;
    }
    c.st_(c.a[8] + 0x1F0, 0, c.a[1]);
}

/// yvel = A0, sleep 1, back into smoke_fat_a_fall
pub fn smoke_fat_a_bounce(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_5D70) {
        return;
    }
    smoke_fat_a_bounce_b(c);
}

pub fn smoke_fat_a_bounce_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA0_5DA0);
}

/// sound_send 3Ah
pub fn sound_3a(c: &mut Ctx) {
    c.a[3] = c.movi(0x3A);
    super::jump_ptr(c, 0xFFB5_A110);  // sound_send
}

pub fn sound_3a_b(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA3_EDA0) {
        return;
    }
    if c.call(super::combo::fighter_palette, 0xFFA3_EDD0) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_E460);  // victory_pose
}

/// sound_group_pick with the opponent's object
pub fn opp_sound_group(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::sound::sound_group_pick, 0xFFB5_6790) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// A0 = word table, entry cpu_level (cpu_level_get)
pub fn cpu_level_word(c: &mut Ctx) {
    if c.call(super::cpu::cpu_level_get, 0xFFB2_0A20) {
        return;
    }
    c.a[1] = c.sll(c.a[1], 0x4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 0);
}

/// reaction_table 62h/64h = hit reactions 60h/62h: Motaro attacks 0 (boss_grab_throw) and 3 (boss_mid_attack), Kahn attacks 0 and 1 (kahn_attack_0/1): blood_effect 4 and 1, then react_kombo_16's body
pub fn react_boss_blood(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_7160) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFAE_71A0) {
        return;
    }
    super::jump_ptr(c, 0xFFAE_71E0);
}

/// side_wins of the opponent
pub fn opp_wins(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if super::call_ptr(c, 0xFF9B_50B0, 0xFF9B_51D0) {  // side_wins
        return;
    }
    c.mmfm_sp(&[8]);
}

pub fn opp_set_xvel_back(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    if c.call(super::obj::set_xvel_back, 0xFF9B_9200) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_9530);
}

/// 10622D0, 10622B0 (the endurance list) and human_streak = 0
pub fn endurance_clear(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_22D0, 0, c.a[0]);
    c.st_(0x0106_22B0, 1, c.a[0]);
    c.st_(0x0106_2280, 0, c.a[0]);
}

/// flags_clr_20, A8 x = scroll_x_px + C7h
pub fn obj_to_view_centre(c: &mut Ctx) {
    if c.call(super::obj::flags_clr_20, 0xFF99_2070) {
        return;
    }
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[0] = c.add(c.a[0], 0xC7);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
}

/// every object of obj_list1: yvel = A1
pub fn objs_list1_yvel(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_DC30, 1);
    objs_list1_yvel_2a10(c);
}

fn objs_list1_yvel_2a10(c: &mut Ctx) {
    loop {
        c.st_(c.a[0] + 0x60, 1, c.a[1]);
        c.a[0] = c.ld(c.a[0], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        return;
    }
}

/// anim_step on the opponent's object
pub fn opp_anim_step_only(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::anim::anim_step, 0xFF9B_C400) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// side_health of the opponent
pub fn opp_health(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::hit::side_health, 0xFF9B_4FB0) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// move_dispatch_1 1 through the process stack, then FFB3A090
pub fn cpu_move_1_1(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB3_4820, 0xFF9D_7470);  // move_1_1
}

pub fn cpu_move_1_1_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// (the bomb's flier) yvel = A0, xvel halved, A11 doubled, then cyrax_bomb_bounce
pub fn cyrax_bounce_half(c: &mut Ctx) {
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.sra(c.a[0], 0x1);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.a[11] = c.sll(c.a[11], 0x1);
    super::jump_ptr(c, 0xFFAA_BFD0);  // cyrax_bomb_bounce
}

/// (as the opponent) char anim 1Eh at its last frame
pub fn jax_backbreaker_victim_anim(c: &mut Ctx) {
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim, 0xFFAB_E9F0) {
        return;
    }
    if c.call(super::misc::anim_last_frame, 0xFFAB_EA20) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAB_EA50) {
        return;
    }
}

/// C when |opponent yvel| <= 2.0 (cpu_air_default's cpu_walk_turn condition)
pub fn cpu_cond_opp_slow_y(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_9080, 0xFFB2_EF00) {  // opp_yvel
        return;
    }
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0x0002_0000);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// cpu_air_shang: shang_morph_nightwolf, then cpu_air_nightwolf
pub fn cpu_air_shang_nightwolf(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_F030, 0xFF9D_8B70);  // shang_morph_nightwolf
}

pub fn cpu_air_shang_nightwolf_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_FC10);  // cpu_air_nightwolf
}

/// shang_morph_sonya, then the air answer
pub fn cpu_air_shang_sonya(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_F0C0, 0xFF9D_8B30);  // shang_morph_sonya
}

pub fn cpu_air_shang_sonya_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_0220);  // cpu_air_sonya
}

/// shang_morph_kabal, then the air answer
pub fn cpu_air_shang_kabal(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_F150, 0xFF9D_8C50);  // shang_morph_kabal
}

pub fn cpu_air_shang_kabal_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_F410);  // cpu_air_kabal
}

/// shang_morph_sindel, then the air answer
pub fn cpu_air_shang_sindel(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_F1D0, 0xFF9D_8BD0);  // shang_morph_sindel
}

pub fn cpu_air_shang_sindel_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_F8F0);  // cpu_air_sindel
}

/// C when |opponent yvel| <= 1.0 (cpu_air_cyrax)
pub fn cpu_cond_opp_slow_y_1(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_9080, 0xFFB2_F6C0) {  // opp_yvel
        return;
    }
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0x0001_0000);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// 106h-108h
pub fn cpu_vs_crouch_attack(c: &mut Ctx) {
    if c.call(super::cpu::opp_attack_test, 0xFFB3_7C60) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
    }
    if c.call(super::cpu::opp_back_to_edge, 0xFFB3_7CA0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_5FE0);
    }
    if c.call(super::cpu::cpu_answer_pick, 0xFFB3_7CE0) {
        return;
    }
    super::jump_ptr(c, 0xFFB3_7D20);  // cpu_vs_close_attack
}

/// random_permille 1F4h (50%) when cpu_far_ahead, else 64h (10%)
pub fn cpu_far_chance(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_C1D0, 0xFFB1_E390) {  // cpu_far_ahead
        return;
    }
    if c.cc(Cc::Lo) {
        return cpu_far_chance_e3f0(c);
    }
    c.a[0] = c.movi(0x1F4);
    super::jump_ptr(c, 0xFF96_A770);  // random_permille
}

fn cpu_far_chance_e3f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x64);
    super::jump_ptr(c, 0xFF96_A770);  // random_permille
}

/// motaro_projectile: move_begin_flip, anim 30024h
pub fn proj_cb_motaro(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x5000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
}

/// fader with the one step 2BCh (gradient_fade_in)
pub fn palette_fade_set(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 6, 7, 8, 9, 11]);
    c.a[14] = c.clr();
    c.a[11] = c.movi(0xFF96_C610);
    super::jump_ptr(c, 0xFF96_D4C0);
}

/// liukang_lk_hold_air on a hit: hit_count_inc, +360h = 20Dh, FFAF0F90
pub fn liukang_lk_hold_hit(c: &mut Ctx) {
    if c.call(super::misc::hit_count_inc, 0xFFA5_84F0) {
        return;
    }
    c.a[0] = c.movi(0x20D);
    c.st_(c.a[13] + 0x360, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAF_0F90);
}

/// (was start_side_2_normal) credits_short_continue, then back to mode select (tools/inputs/continue.txt)
pub fn start_continue_normal(c: &mut Ctx) {
    if c.call(super::menu::credits_short_continue, 0xFF80_9460) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF81_1BE0);
    }
    c.mmtm_sp(&[2, 4]);
    super::jump_ptr(c, 0xFF80_9520);
}

/// C when the opponent is not to the right (not opp_is_right); sindel_bbf_hk
pub fn opp_is_left(c: &mut Ctx) {
    if c.call(super::obj::opp_is_right, 0xFF9B_40F0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9B_41C0);
    }
    c.setc(false);
}

/// unref_move_to_opp_nudge with ypos kept
pub fn unref_move_to_opp_keep_y(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[8] + 0xB0, 0);
    if super::call_ptr(c, 0xFFAB_5780, 0xFFAB_5750) {  // unref_move_to_opp_nudge
        return;
    }
    c.st_(c.a[8] + 0xB0, 0, c.a[10]);
}

pub fn unref_portal_spark_start(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFF95_8330);
    if c.call(super::process::process_create, 0xFF95_8190) {
        return;
    }
}

/// case 2: p1 health = 0
pub fn unref_sabotage_p1_dead(c: &mut Ctx) {
    c.a[4] = c.movi(0x014B_A35F);
    c.a[4] = c.sub(c.a[4], 0x0045_98FF);
    c.st_(c.a[4], 0, c.a[14]);
    super::jump_ptr(c, 0xFFB8_E720);
}

/// case 3: p2 health = 0
pub fn unref_sabotage_p2_dead(c: &mut Ctx) {
    c.a[4] = c.movi(0x013F_ABE1);
    c.a[4] = c.sub(c.a[4], 0x0039_95D1);
    c.st_(c.a[4], 0, c.a[14]);
    super::jump_ptr(c, 0xFFB8_E720);
}

/// C when x_distance <= B0h (cpu_air_sindel)
pub fn cpu_cond_within_b0(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_FA60) {
        return;
    }
    c.cmp(c.a[3], 0xB0);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// C when x_distance <= 70h (cpu_air_nightwolf)
pub fn cpu_cond_within_70(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_FD80) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// C when x_distance <= 80h (cpu_air_kano)
pub fn cpu_cond_within_80(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB3_03A0) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// 3 kode battle. A side whose proc +210h bit 8 is set (its partner already in) loses the
pub fn team_next_p2(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_15C0, 1);
    c.a[5] = c.ld(0x0106_0990, 0);
    c.a[9] = c.movi(0x0106_1610);
    super::jump_ptr(c, 0xFF80_AD90);
}

/// A0 = the opponent's yvel
pub fn opp_yvel(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x60, 1);
}

/// C (FFB29B40) when the opponent's yvel >= 0
pub fn cpu_cond_opp_falling(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_9080, 0xFFB2_FFC0) {  // opp_yvel
        return;
    }
    if c.cc(Cc::Mi) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// draw routines: object flags 8008h, A14 = 0 / 1 / 2 (layout mode, not checked)
pub fn text_draw_0(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.clr();
    super::jump_ptr(c, 0xFFB6_C9B0);
}

pub fn text_draw_1(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.movk(0x1);
    super::jump_ptr(c, 0xFFB6_C9B0);
}

pub fn text_draw_2(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.movk(0x2);
    super::jump_ptr(c, 0xFFB6_C9B0);
}

/// palette fader with step table FF96C250 (2B4h down by 8)
pub fn palette_fade_ramp(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 6, 7, 8, 9, 11]);
    c.a[11] = c.movi(0xFF96_C250);
    super::jump_ptr(c, 0xFF96_D4C0);
}

/// 10Eh: uppercut
pub fn cpu_vs_uppercut(c: &mut Ctx) {
    if c.call(super::cpu::opp_attack_test, 0xFFB3_7990) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
    }
    if c.call(super::cpu::cpu_answer_pick, 0xFFB3_79D0) {
        return;
    }
    super::jump_ptr(c, 0xFFB3_7A10);  // cpu_ans_crouch_block
}

/// object flags 8002h, A14 = 38001h
pub fn text_draw_38001(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.movi(0x0003_8001);
    super::jump_ptr(c, 0xFFB6_C980);
}

/// START from side state 3 (picking a fighter; was start_side_3): by play_mode; with UP held on the side's starting square -> random_select_proc
pub fn start_random_select(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(0x2);
    // CALLA switch_inline: an inline table follows; the call does not come back here.
    c.push(0xFF80_8D80);
    return super::misc::switch_inline(c);
}

/// START from side state 2 (lost; was start_side_2): by play_mode (start_continue_normal, start_continue_2on2, tournament_proc)
pub fn start_continue(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(0x2);
    // CALLA switch_inline: an inline table follows; the call does not come back here.
    c.push(0xFF80_93D0);
    return super::misc::switch_inline(c);
}

/// cyrax_bb_hk's A11: cyrax_aim_xvel halved, then cyrax_bomb_aim's body
pub fn cyrax_bomb_aim_half(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAA_C5A0, 0xFFAA_BCD0) {  // cyrax_aim_xvel
        return;
    }
    c.a[0] = c.sra(c.a[0], 0x1);
    super::jump_ptr(c, 0xFFAA_BD10);
}

/// jax_backbreaker's A6: the opponent's yvel = ours
pub fn jax_backbreaker_opp_yvel(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    let src = c.a[8] + 0x60;
    let dst = c.a[0] + 0x60;
    c.mvm(src, dst, 1);
}

/// MOVI A7 at FFA9E260 (CALLA  spawn_side_proc MOVE   A8,*A0(C0h),1)
pub fn mileena_sais_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x1A);
    c.a[1] = c.movi(0x10);
    super::jump_ptr(c, 0xFFA9_E470);
}

/// text draw table FFB6C280 entry: object flags 8008h, A14 = 30001h, FFB6C980 (the same as text_draw_30001)
pub fn text_draw_30001_dup(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.movi(0x0003_0001);
    super::jump_ptr(c, 0xFFB6_C980);
}

/// unref_sabotage's "sleep" case: sleeps 1 frame forever (the fight never ends)
pub fn unref_sabotage_sleep(c: &mut Ctx) {
    loop {
        c.a[0] = c.movi(0x1);
        if c.call(super::process::process_sleep, 0xFFB8_E640) {
            return;
        }
        continue;
    }
}

/// play_mode 1's match start: switch on round_num (save all four chars on A12):
pub fn two_on_two_start(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2290, 0);
    c.a[1] = c.movk(0x5);
    // CALLA switch_inline: an inline table follows; the call does not come back here.
    c.push(0xFF80_A720);
    return super::misc::switch_inline(c);
}

/// the part of react_common after hit_count_inc (+360h into the hit history ...)
pub fn react_history_add(c: &mut Ctx) {
    c.mmtm_sp(&[5, 6]);
    super::jump_ptr(c, 0xFFAE_E9F0);
}

/// move_dispatch_1 9 (sonya_leg_grab)
pub fn cpu_sonya_leg_grab(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    super::jump_ptr(c, 0xFFAB_F7E0);  // move_dispatch_1
}

pub fn unref_obj_must_find(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if super::call_ptr(c, 0xFF80_7800, 0xFF9B_2C70) {  // obj_find_flags
        return;
    }
    if c.cc(Cc::Ne) {
        return unref_obj_must_find_b(c);
    }
    c.b[0] = c.movi(0x3);
    if super::call_ptr(c, 0xFFB6_12D0, 0xFF9B_2CD0) {  // fatal_mk_lock
        return;
    }
    unref_obj_must_find_b(c);
}

pub fn unref_obj_must_find_b(c: &mut Ctx) {
    c.mmfm_sp(&[1]);
}

/// proc_obj_create's process (id 109h): sleeps 1000h frames, forever (partner_obj_remove kills
pub fn proc_obj_idle(c: &mut Ctx) {
    loop {
        c.a[0] = c.movi(0x1000);
        if c.call(super::process::process_sleep, 0xFF9B_36F0) {
            return;
        }
        continue;
    }
}

/// jax_throw's process (as the victim): A10 = 0, FFABD070
pub fn jax_throw_victim(c: &mut Ctx) {
    c.a[10] = c.clr();
    super::jump_ptr(c, 0xFFAB_D070);
}

/// cpu_vs_jump_kicked for Liu Kang (also FFB34660): cpu_move_2 Dh (liukang_lk_hold)
pub fn cpu_vs_jump_kicked_liukang(c: &mut Ctx) {
    c.a[0] = c.movk(0xD);
    super::jump_ptr(c, 0xFFB3_9F60);  // cpu_move_2
}

/// the same as obj_set_image_keep
pub fn obj_set_image_keep2(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    super::jump_ptr(c, 0xFF80_7AF0);  // obj_set_image
}

/// MOVI A7 at FFAEF7F0 (CALLR  block_react_begin MOVI   40000h,A0)
pub fn block_uppercut_proc(c: &mut Ctx) {
    c.a[1] = c.clr();
    super::jump_ptr(c, 0xFFAE_9F70);  // corner_pushback
}

/// char_jump(air_throw_table); started by the BL handlers in the air (smoke_bl, kano_bl: both airborne,
pub fn air_throw(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFAB_61C0);
    super::jump_ptr(c, 0xFF9B_3F20);  // char_jump
}

/// Cyrax B B +HK with LK held (inline check FF9D9720, move_table_3 10h): the close bomb
pub fn cyrax_bb_hk(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFAA_BCB0);
    super::jump_ptr(c, 0xFFAA_B710);
}

/// EJB cast menu item 0h: show that character (cast_of_characters)
pub fn unref_ejb_cast_kano(c: &mut Ctx) {
    c.a[0] = c.clr();
    super::jump_ptr(c, 0xFFB8_6400);
}

/// A13 +230h / +250h = 10000h (scale 1.0), then the A10 list (to EAC0EACh) ...
pub fn unref_realm_scale_one(c: &mut Ctx) {
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0x0001_0000);
    super::jump_ptr(c, 0xFFAD_0F70);  // realm_path
}

/// round_outcome case 2: back to the caller
pub fn round_outcome_ret(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF80_F410);
}

/// the partner walks off at xvel -5 after 40h frames
pub fn partner_exit_left(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFFB_0000);
    super::jump_ptr(c, 0xFFB6_0060);
}

pub fn char_sound_stub2(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_A5F0);  // char_sound
}

pub fn move_begin_jmp2(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9D_92A0);  // move_begin
}

/// JA round_end_jump (kahn_taunt)
pub fn round_end_jump_stub(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF82_6620);  // round_end_jump
}

/// JA anim_tick (kahn_taunt)
pub fn anim_tick_stub2(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_BCB0);  // anim_tick
}

/// JA cpu_react (kahn_taunt)
pub fn cpu_react_stub(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_BBF0);  // cpu_react
}

pub fn char_sound_jmp3(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_A5F0);  // char_sound
}

/// opp_set_entry process_idle: the opponent stops (finishers)
pub fn opp_set_idle(c: &mut Ctx) {
    c.a[7] = c.movi(0xFF9B_8550);
    super::jump_ptr(c, 0xFFA2_7E80);  // opp_set_entry_stub
}

/// 62Eh: a thrown victim landing (throw_leap_land)
pub fn cpu_vs_throw_leap_land(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_6700);  // cpu_hk
}

/// jump_random_inline of four
pub fn cpu_air_shang(c: &mut Ctx) {
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB2_EFA0);
    return super::cpu::jump_random_inline(c);
}

/// JR FFB25FE0
pub fn cpu_vs_sweep_ans(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_5FE0);
}

/// team_fighter_down case 2: kode battle -> time_is_up, else health_outcome (a double KO: both healths 0, as in tools/inputs/two_on_two_double_ko: game over at once, no partners come in)
pub fn team_round_draw(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_37E0);  // game_over
}
