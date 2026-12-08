//! Finishers: fatalities, animalities, friendships, mercy and the
//! stage fatalities (process scripts from the finisher moves).
//! (Most of it drafted by tools/asm2rs.py from the disassembly, then checked with natcheck.)

#![allow(unused_imports)]
use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF80_B1D0, tournament_proc),
    f!(0xFF80_B330, tournament_proc_b),
    f!(0xFF80_B920, tournament_first_wins),
    f!(0xFF80_B9A0, tournament_second_wins),
    f!(0xFF80_BA30, tournament_second_wins_b),
    f!(0xFF80_C1D0, round_setup_pcall),
    f!(0xFF80_C240, round_setup_pcall_b),
    f!(0xFF80_C310, round_setup_pcall_c),
    f!(0xFF80_C3D0, round_setup_pcall_d),
    f!(0xFF80_C5C0, round_setup_pcall_e),
    f!(0xFF80_C690, round_setup_pcall_f),
    f!(0xFF80_DF30, mercy_round),
    f!(0xFF80_E450, mercy_round_b),
    f!(0xFF80_E5C0, mercy_round_c),
    f!(0xFF80_E690, mercy_health),
    f!(0xFF80_E700, mercy_round_resume),
    f!(0xFF80_E800, mercy_round_resume_b),
    f!(0xFF8B_39A0, ascr_char_sound_1c),
    f!(0xFF8B_39F0, ascr_char_sound_1a),
    f!(0xFF92_EB50, ascr_to_opp_palette),
    f!(0xFF94_B2E0, camera_scroll_proc),
    f!(0xFF94_B430, camera_scroll_proc_b),
    f!(0xFF94_B440, camera_scroll_step),
    f!(0xFF94_B540, camera_follow_proc),
    f!(0xFF94_B680, camera_follow_proc_b),
    f!(0xFF94_B690, camera_edge_speed),
    f!(0xFF94_B7D0, camera_edge_speed_b),
    f!(0xFF94_B8F0, camera_edge_speed_c),
    f!(0xFF94_BA00, camera_edge_speed_d),
    f!(0xFF94_BEF0, pit3_fatality_camera),
    f!(0xFF94_BFD0, pit3_fatality_camera_b),
    f!(0xFF94_C570, pit3_fatality_camera_c),
    f!(0xFF94_CA90, pit3_fatality_camera_d),
    f!(0xFF94_CCB0, objs_shift_back),
    f!(0xFF94_CDF0, objs_shift_back_b),
    f!(0xFF94_CE00, obj_chain_yvel),
    f!(0xFF95_48C0, obj_edge_xvel),
    f!(0xFF95_4C60, obj_edge_xvel_proc),
    f!(0xFF95_4D10, obj_edge_xvel_proc_b),
    f!(0xFF95_FB00, subway_fatality_train),
    f!(0xFF95_FEA0, subway_fatality_train_b),
    f!(0xFF96_00B0, subway_rel_x),
    f!(0xFF96_06C0, subway_train_proc),
    f!(0xFF96_07E0, subway_train_proc_b),
    f!(0xFF96_8A00, palette_get_new),
    f!(0xFF96_C8B0, brighten_start),
    f!(0xFF96_C9B0, brighten_proc),
    f!(0xFF96_CB50, brighten_proc_b),
    f!(0xFF96_CBA0, palette_add_step),
    f!(0xFF96_D410, palette_fade_c),
    f!(0xFF96_FAB0, treasures),
    f!(0xFF96_FBC0, treasures_side),
    f!(0xFF96_FCE0, treasures_screen),
    f!(0xFF96_FDD0, treasures_screen_b),
    f!(0xFF97_1300, treasure_random),
    f!(0xFF97_1560, fatality_demo_1),
    f!(0xFF97_1610, fatality_demo_2),
    f!(0xFF97_16C0, fatality_demo_3),
    f!(0xFF97_1770, fatality_demo_4),
    f!(0xFF97_1820, fatality_demo_5),
    f!(0xFF97_18D0, fatality_demo_6),
    f!(0xFF97_1980, animality_demo_1),
    f!(0xFF97_1A30, animality_demo_2),
    f!(0xFF97_1AD0, animality_demo_3),
    f!(0xFF97_1B70, babality_demo),
    f!(0xFF97_1C10, friendship_demo),
    f!(0xFF97_1CB0, supreme_demo),
    f!(0xFF97_1E00, supreme_demo_b),
    f!(0xFF97_1E60, supreme_demo_c),
    f!(0xFF97_1EC0, supreme_demo_d),
    f!(0xFF97_1F20, supreme_demo_e),
    f!(0xFF97_1F80, supreme_demo_f),
    f!(0xFF97_1FE0, supreme_demo_g),
    f!(0xFF97_2390, treasure_ohcanep),
    f!(0xFF97_23E0, treasure_ohcanep_b),
    f!(0xFF97_2450, treasure_ohcanep_c),
    f!(0xFF97_2460, endurance_mega),
    f!(0xFF97_2500, endurance_mk2),
    f!(0xFF97_25A0, endurance_noob_ermac),
    f!(0xFF97_2640, endurance_noob_ermac_b),
    f!(0xFF97_2660, endurance_noob_ermac_c),
    f!(0xFF97_27F0, treasure_noob),
    f!(0xFF97_2810, treasure_ermac),
    f!(0xFF97_2820, treasure_ermac_b),
    f!(0xFF97_28A0, treasure_ermac_c),
    f!(0xFF97_2A00, battle_title),
    f!(0xFF97_2AC0, demo_title),
    f!(0xFF97_2B70, demo_title_b),
    f!(0xFF97_2C50, demo_title_c),
    f!(0xFF97_2D40, demo_title_d),
    f!(0xFF97_2DD0, demo_title_e),
    f!(0xFF97_2E30, babality_demo_victim),
    f!(0xFF97_2EC0, babality_demo_victim_b),
    f!(0xFF97_4AF0, endurance_set),
    f!(0xFF97_4F10, treasures_banner_obj),
    f!(0xFF97_5030, treasure_blink_stop),
    f!(0xFF99_2E60, cast_of_characters),
    f!(0xFF99_3050, cast_of_characters_b),
    f!(0xFF99_30A0, cast_of_characters_c),
    f!(0xFF99_3140, cast_of_characters_d),
    f!(0xFF99_3180, cast_of_characters_e),
    f!(0xFF99_5520, cast_walk_off),
    f!(0xFF99_5810, cast_walk_off_b),
    f!(0xFF99_5AD0, cast_walk_off_c),
    f!(0xFF99_5AE0, credits_pages),
    f!(0xFF99_5B90, credits_pages_b),
    f!(0xFF99_5CD0, credits_pages_c),
    f!(0xFF99_5D20, credits_pages_d),
    f!(0xFF99_5D90, credits_page_show),
    f!(0xFF99_5E10, credits_page_show_b),
    f!(0xFF99_5EF0, credits_page_next),
    f!(0xFF99_5F60, credits_page_next_b),
    f!(0xFF99_5FA0, credits_page_next_c),
    f!(0xFF99_5FB0, credits_page_next_d),
    f!(0xFF99_5FE0, text_page_show),
    f!(0xFF99_6270, ending_wait_objs),
    f!(0xFF99_62C0, ending_wait_objs_b),
    f!(0xFF99_7EC0, design_team),
    f!(0xFF99_7F70, design_team_b),
    f!(0xFF99_80A0, design_team_c),
    f!(0xFF99_8180, design_team_d),
    f!(0xFF99_8230, design_team_e),
    f!(0xFF99_82A0, design_team_f),
    f!(0xFF99_8790, design_team_g),
    f!(0xFF99_8890, design_team_h),
    f!(0xFF99_8930, design_team_i),
    f!(0xFF99_89E0, design_team_j),
    f!(0xFF99_8B40, design_team_text),
    f!(0xFF99_8C00, design_team_text_b),
    f!(0xFF9A_EC70, world_blank),
    f!(0xFF9A_F6E0, camera_scroll_to),
    f!(0xFF9A_F790, camera_follow),
    f!(0xFF9A_F840, camera_kill),
    f!(0xFF9A_FDF0, both_set_free_x),
    f!(0xFF9A_FE90, opp_set_free_x),
    f!(0xFF9A_FEC0, opp_set_free_x_b),
    f!(0xFF9B_9360, opp_char_anim_alt),
    f!(0xFF9B_9950, char_code_ptr),
    f!(0xFF9D_1530, sonya_bl),
    f!(0xFF9D_4390, jax_bl),
    f!(0xFF9D_8230, fin_in_range_50),
    f!(0xFF9D_8290, fin_mercy_given),
    f!(0xFF9D_82D0, fin_blood_ok),
    f!(0xFF9E_E4C0, pre_kabal_ffdf_hp_up),
    f!(0xFF9E_FF60, pre_smoke_ddfu_ublrn),
    f!(0xFF9F_0060, pre_kitana_dddd_rn),
    f!(0xFF9F_0150, pre_ermac_rnblrnrnhk_hk),
    f!(0xFF9F_01B0, pre_ermac_duddd_bl),
    f!(0xFF9F_0210, pre_sonya_uubd_dblrn),
    f!(0xFF9F_02B0, pre_sonya_uubd_dblrn_b),
    f!(0xFF9F_0310, pre_shang_dffd_lp_up),
    f!(0xFF9F_0420, pre_liukang_uduu_blrn),
    f!(0xFF9F_0620, pre_kabal_ddbf_bl),
    f!(0xFF9F_06D0, pre_sektor_lprnrnbl_bl),
    f!(0xFF9F_0730, pre_sektor_fffb_bl),
    f!(0xFF9F_0790, pre_stryker_fff_lk),
    f!(0xFF9F_07F0, pre_stryker_rnrnrnbl_bl),
    f!(0xFF9F_0840, pre_kunglao_ffbd_hp),
    f!(0xFF9F_08A0, pre_sindel_rnblblrnbl_blrn),
    f!(0xFF9F_0950, pre_sindel_rnrnblrnbl_bl),
    f!(0xFF9F_09A0, pre_jax_rnblrnrnlk_lk),
    f!(0xFF9F_09F0, pre_kano_blblbl_hp_up),
    f!(0xFF9F_0AB0, pre_sheeva_bff_hk_up),
    f!(0xFF9F_0B60, pre_kano_fddf_lp_up),
    f!(0xFF9F_0C10, pre_reptile_ffuu_hk),
    f!(0xFF9F_0C60, pre_scorpion_ddu_hk),
    f!(0xFF9F_0D50, pre_nightwolf_bbd_hp_up),
    f!(0xFF9F_0E40, pre_kano_lpblblhk_hk),
    f!(0xFF9F_0E90, pre_liukang_ddu_ubl),
    f!(0xFF9F_1180, mercy_check),
    f!(0xFF9F_16A0, pre_smoke_rnrnrnhk_hk),
    f!(0xFF9F_1720, pre_nightwolf_rnrnrn_drn),
    f!(0xFF9F_17A0, pre_sonya_bfbd_rn),
    f!(0xFF9F_1800, pre_liukang_rnrnrn_dblrn),
    f!(0xFF9F_1AC0, mercy_given_test),
    f!(0xFF9F_20A0, flow_in_finish_him),
    f!(0xFF9F_2190, mercy),
    f!(0xFF9F_8D60, scorpion_fatality_a),
    f!(0xFF9F_8DD0, scorpion_fatality_a_b),
    f!(0xFF9F_8E90, scorpion_fatality_a_c),
    f!(0xFF9F_8EE0, scorpion_fatality_a_d),
    f!(0xFF9F_8FE0, scorpion_fatality_a_e),
    f!(0xFF9F_91A0, scorpion_fatality_a_f),
    f!(0xFF9F_92E0, scorpion_fatality_a_g),
    f!(0xFF9F_9660, scorpion_fatality_a_h),
    f!(0xFF9F_96D0, scorpion_fatality_a_i),
    f!(0xFF9F_9730, scorpion_fatality_a_j),
    f!(0xFF9F_97C0, scorpion_fatality_a_k),
    f!(0xFF9F_9850, scorpion_fatality_a_l),
    f!(0xFF9F_98B0, scorpion_fatality_a_m),
    f!(0xFF9F_9930, scorpion_fatality_a_n),
    f!(0xFF9F_99B0, scorpion_fatality_a_o),
    f!(0xFF9F_9A30, scorpion_fatality_a_p),
    f!(0xFF9F_9AB0, scorpion_fatality_a_q),
    f!(0xFF9F_9B50, scorpion_fatality_a_r),
    f!(0xFF9F_9BC0, scorpion_fatality_a_s),
    f!(0xFF9F_9C80, scorpion_fat_a_rise),
    f!(0xFF9F_9F30, scorpion_fat_a_rise_b),
    f!(0xFF9F_A0F0, scorpion_fat_a_rise_c),
    f!(0xFF9F_A190, scorpion_fat_a_rise_d),
    f!(0xFF9F_A200, scorpion_fat_a_rise_e),
    f!(0xFF9F_A430, scorpion_fat_a_rise_f),
    f!(0xFF9F_A530, csubzero_fatality_a),
    f!(0xFF9F_A5A0, csubzero_fatality_a_b),
    f!(0xFF9F_A670, csubzero_fatality_a_c),
    f!(0xFF9F_A750, csubzero_fatality_a_d),
    f!(0xFF9F_A7E0, csubzero_fatality_a_e),
    f!(0xFF9F_A880, csubzero_fatality_a_f),
    f!(0xFF9F_A900, csubzero_fatality_a_g),
    f!(0xFF9F_A9F0, csubzero_fatality_a_h),
    f!(0xFF9F_AA30, csubzero_fat_a_step),
    f!(0xFF9F_AD20, csubzero_fat_a_step_b),
    f!(0xFF9F_B050, ermac_fatality_b),
    f!(0xFF9F_B0C0, ermac_fatality_b_b),
    f!(0xFF9F_B130, ermac_fatality_b_c),
    f!(0xFF9F_B180, ermac_fatality_b_d),
    f!(0xFF9F_B220, ermac_fatality_b_e),
    f!(0xFF9F_B2D0, ermac_fatality_b_f),
    f!(0xFF9F_B310, ermac_fatality_a),
    f!(0xFF9F_B380, ermac_fatality_a_b),
    f!(0xFF9F_B420, ermac_fatality_a_c),
    f!(0xFF9F_B4D0, ermac_fatality_a_d),
    f!(0xFF9F_B570, ermac_fatality_a_e),
    f!(0xFF9F_B5C0, ermac_fatality_a_f),
    f!(0xFF9F_B600, mileena_fatality_b),
    f!(0xFF9F_B670, mileena_fatality_b_b),
    f!(0xFF9F_B740, mileena_fatality_b_c),
    f!(0xFF9F_B880, mileena_fatality_b_d),
    f!(0xFF9F_B920, mileena_fatality_b_e),
    f!(0xFF9F_B9F0, mileena_fatality_b_f),
    f!(0xFF9F_BA30, mileena_fat_b_sparks),
    f!(0xFF9F_BAE0, mileena_fat_b_sparks_b),
    f!(0xFF9F_BB60, mileena_fat_b_sparks_c),
    f!(0xFF9F_BBD0, mileena_fat_b_victim),
    f!(0xFF9F_BD00, mileena_fat_b_victim_b),
    f!(0xFF9F_BEE0, mileena_fat_b_victim_c),
    f!(0xFF9F_C560, mileena_fat_a_spray),
    f!(0xFF9F_C650, mileena_fat_a_spray_b),
    f!(0xFF9F_C720, mileena_fat_a_spray_c),
    f!(0xFF9F_C790, mileena_fat_a_piece),
    f!(0xFF9F_CA80, mileena_fat_a_piece_b),
    f!(0xFF9F_CC10, mileena_fat_a_piece_c),
    f!(0xFF9F_CD20, mileena_fat_a_hit),
    f!(0xFF9F_CE10, mileena_fat_a_hit_b),
    f!(0xFF9F_CFC0, mileena_fat_a_hit_c),
    f!(0xFF9F_D150, mileena_fat_a_hit_d),
    f!(0xFF9F_D1B0, mileena_fat_a_blood),
    f!(0xFF9F_D220, mileena_fat_a_blood_b),
    f!(0xFF9F_D850, scorpion_fat_b_fx),
    f!(0xFF9F_DB40, scorpion_fat_b_fx_b),
    f!(0xFF9F_DB80, scorpion_fat_b_fx_c),
    f!(0xFF9F_DBC0, scorpion_fat_b_fx_d),
    f!(0xFF9F_DC40, scorpion_fat_b_fx_e),
    f!(0xFF9F_DD20, scorpion_fat_b_fx_f),
    f!(0xFF9F_DEB0, scorpion_fat_b_fx_g),
    f!(0xFF9F_DF00, scorpion_fat_b_fx_h),
    f!(0xFF9F_DFD0, scorpion_fat_b_nudge),
    f!(0xFF9F_E0B0, scorpion_fat_b_nudge_b),
    f!(0xFF9F_E0C0, scorpion_fat_b_step2),
    f!(0xFF9F_E1B0, scorpion_fat_b_step),
    f!(0xFF9F_E2A0, scorpion_fat_b_step_b),
    f!(0xFF9F_E490, reptile_fatality_b),
    f!(0xFF9F_E500, reptile_fatality_b_b),
    f!(0xFF9F_E5A0, reptile_fatality_b_c),
    f!(0xFF9F_E610, reptile_fatality_b_d),
    f!(0xFF9F_E8C0, reptile_fatality_b_e),
    f!(0xFF9F_E9A0, reptile_fatality_b_f),
    f!(0xFF9F_EA10, reptile_fatality_b_g),
    f!(0xFF9F_EA60, reptile_fat_b_victim),
    f!(0xFF9F_EC30, reptile_fat_b_victim_b),
    f!(0xFF9F_ECA0, reptile_fat_b_misc),
    f!(0xFF9F_F480, reptile_fat_a_start),
    f!(0xFF9F_F590, reptile_fat_a_start_b),
    f!(0xFF9F_F6B0, reptile_fat_a_start_c),
    f!(0xFF9F_F730, reptile_fat_a_start_d),
    f!(0xFF9F_FBD0, reptile_fat_obj_step2),
    f!(0xFF9F_FC70, reptile_fat_obj_step2_b),
    f!(0xFF9F_FCA0, fat_obj_step),
    f!(0xFFA0_0F10, jade_fatality_b),
    f!(0xFFA0_0F80, jade_fatality_b_b),
    f!(0xFFA0_0FF0, jade_fatality_b_c),
    f!(0xFFA0_1040, jade_fatality_b_d),
    f!(0xFFA0_10F0, jade_fatality_b_e),
    f!(0xFFA0_1240, jade_fatality_b_f),
    f!(0xFFA0_1330, jade_fatality_b_g),
    f!(0xFFA0_1380, jade_fatality_b_h),
    f!(0xFFA0_1400, jade_fatality_b_i),
    f!(0xFFA0_1440, jade_fat_b_launch),
    f!(0xFFA0_1650, jade_fat_b_launch_b),
    f!(0xFFA0_1680, air_cb_jade_fat_b),
    f!(0xFFA0_17E0, air_cb_jade_fat_b_b),
    f!(0xFFA0_1A90, air_cb_jade_fat_b_c),
    f!(0xFFA0_1B90, air_cb_jade_fat_b_d),
    f!(0xFFA0_1BB0, air_cb_jade_fat_b_e),
    f!(0xFFA0_1C90, jade_fat_b_slow),
    f!(0xFFA0_1D50, jade_fat_b_slow_b),
    f!(0xFFA0_1EE0, jade_fatality_a),
    f!(0xFFA0_1F50, jade_fatality_a_b),
    f!(0xFFA0_2040, jade_fatality_a_c),
    f!(0xFFA0_2230, jade_fatality_a_d),
    f!(0xFFA0_2300, jade_fatality_a_e),
    f!(0xFFA0_2390, jade_fatality_a_f),
    f!(0xFFA0_2470, jade_fatality_a_g),
    f!(0xFFA0_25E0, jade_fatality_a_h),
    f!(0xFFA0_26A0, jade_fatality_a_i),
    f!(0xFFA0_2770, jade_fatality_a_j),
    f!(0xFFA0_2860, jade_fatality_a_k),
    f!(0xFFA0_28F0, jade_fatality_a_l),
    f!(0xFFA0_2930, jade_fat_a_vanish),
    f!(0xFFA0_2A20, jade_fat_a_vanish_b),
    f!(0xFFA0_2A30, anim_both_loop),
    f!(0xFFA0_2AF0, anim_both_loop_b),
    f!(0xFFA0_2B50, jade_fat_a_blood),
    f!(0xFFA0_2C50, jade_fat_a_blood_b),
    f!(0xFFA0_3280, kitana_fat_b_victim),
    f!(0xFFA0_32F0, kitana_fat_b_victim_b),
    f!(0xFFA0_3310, kitana_fat_b_victim_c),
    f!(0xFFA0_3330, kitana_fat_b_victim_d),
    f!(0xFFA0_3420, kitana_fat_b_victim_e),
    f!(0xFFA0_35B0, kitana_fat_b_shake),
    f!(0xFFA0_3790, kitana_fat_b_shake_b),
    f!(0xFFA0_37C0, kitana_fatality_a),
    f!(0xFFA0_3830, kitana_fatality_a_b),
    f!(0xFFA0_38F0, kitana_fatality_a_c),
    f!(0xFFA0_3990, kitana_fatality_a_d),
    f!(0xFFA0_3A60, kitana_fatality_a_e),
    f!(0xFFA0_3AA0, smoke_fatality_b),
    f!(0xFFA0_3B10, smoke_fatality_b_b),
    f!(0xFFA0_3C10, smoke_fatality_b_c),
    f!(0xFFA0_3CE0, smoke_fatality_b_d),
    f!(0xFFA0_3FD0, smoke_fatality_b_e),
    f!(0xFFA0_4050, smoke_fatality_b_f),
    f!(0xFFA0_4090, smoke_fat_b_place),
    f!(0xFFA0_4490, smoke_fat_b_fall),
    f!(0xFFA0_4530, smoke_fat_b_fall_b),
    f!(0xFFA0_46F0, smoke_fat_b_land),
    f!(0xFFA0_47E0, smoke_fat_b_land_b),
    f!(0xFFA0_4830, smoke_fat_b_land_c),
    f!(0xFFA0_4920, smoke_fat_b_land_d),
    f!(0xFFA0_5830, screen_reset_flow),
    f!(0xFFA0_6030, liukang_fatality_b),
    f!(0xFFA0_60A0, liukang_fatality_b_b),
    f!(0xFFA0_6170, liukang_fatality_b_c),
    f!(0xFFA0_62D0, liukang_fatality_b_d),
    f!(0xFFA0_62F0, liukang_fat_b_drop),
    f!(0xFFA0_65A0, liukang_fat_b_drop_b),
    f!(0xFFA0_66A0, liukang_fat_b_follow),
    f!(0xFFA0_6720, liukang_fat_b_follow_b),
    f!(0xFFA0_6760, liukang_fatality_a),
    f!(0xFFA0_67D0, liukang_fatality_a_b),
    f!(0xFFA0_6950, liukang_fatality_a_c),
    f!(0xFFA0_6A80, liukang_fatality_a_d),
    f!(0xFFA0_6B00, liukang_fatality_a_e),
    f!(0xFFA0_6B70, liukang_fatality_a_f),
    f!(0xFFA0_6C80, liukang_fatality_a_g),
    f!(0xFFA0_6CC0, liukang_fat_a_follow),
    f!(0xFFA0_6D40, liukang_fat_a_follow_b),
    f!(0xFFA0_6D60, shang_fatality_b),
    f!(0xFFA0_6DD0, shang_fatality_b_b),
    f!(0xFFA0_6EC0, shang_fatality_b_c),
    f!(0xFFA0_6F60, shang_fatality_b_d),
    f!(0xFFA0_7000, shang_fatality_b_e),
    f!(0xFFA0_7040, shang_fat_b_float),
    f!(0xFFA0_7120, shang_fat_b_float_b),
    f!(0xFFA0_71A0, shang_fat_b_float_c),
    f!(0xFFA0_73A0, shang_fat_b_float_d),
    f!(0xFFA0_7430, shang_fat_b_float_e),
    f!(0xFFA0_7580, shang_fat_b_float_f),
    f!(0xFFA0_76F0, shang_fat_b_float_g),
    f!(0xFFA0_77B0, shang_fat_b_float_h),
    f!(0xFFA0_77D0, shang_fat_b_rise),
    f!(0xFFA0_7980, shang_fat_b_rise_b),
    f!(0xFFA0_7A10, shang_fat_b_rise_c),
    f!(0xFFA0_7A80, shang_fatality_a),
    f!(0xFFA0_7AF0, shang_fatality_a_b),
    f!(0xFFA0_7BF0, shang_fatality_a_c),
    f!(0xFFA0_7CC0, shang_fatality_a_d),
    f!(0xFFA0_7D40, shang_fatality_a_e),
    f!(0xFFA0_7D90, shang_fatality_a_f),
    f!(0xFFA0_7F00, shang_fatality_a_g),
    f!(0xFFA0_7FA0, shang_fatality_a_h),
    f!(0xFFA0_8060, shang_fatality_a_i),
    f!(0xFFA0_80A0, shang_fat_a_victim),
    f!(0xFFA0_8300, shang_fat_a_obj),
    f!(0xFFA0_8530, sheeva_fatality_a),
    f!(0xFFA0_85A0, sheeva_fatality_a_b),
    f!(0xFFA0_8680, sheeva_fatality_a_c),
    f!(0xFFA0_87F0, sheeva_fatality_a_d),
    f!(0xFFA0_8890, sheeva_fatality_a_e),
    f!(0xFFA0_88D0, sheeva_fatality_a_f),
    f!(0xFFA0_8950, sheeva_fatality_a_g),
    f!(0xFFA0_8990, sheeva_fatality_a_h),
    f!(0xFFA0_8A30, sheeva_fatality_a_i),
    f!(0xFFA0_8A50, sheeva_fat_a_anim),
    f!(0xFFA0_8E40, sheeva_fat_a_pound),
    f!(0xFFA0_90B0, sheeva_fat_a_pound_b),
    f!(0xFFA0_90C0, sheeva_fat_a_blood),
    f!(0xFFA0_9100, sheeva_fatality_b),
    f!(0xFFA0_9170, sheeva_fatality_b_b),
    f!(0xFFA0_9290, sheeva_fatality_b_c),
    f!(0xFFA0_93A0, sheeva_fatality_b_d),
    f!(0xFFA0_9520, sheeva_fatality_b_e),
    f!(0xFFA0_9570, sheeva_fatality_b_f),
    f!(0xFFA0_95B0, sheeva_fat_b_victim),
    f!(0xFFA0_9830, sheeva_fat_b_anim),
    f!(0xFFA0_9A10, sheeva_fat_b_anim_b),
    f!(0xFFA0_9A40, sheeva_fat_b_obj),
    f!(0xFFA0_9DC0, sheeva_fat_b_obj_b),
    f!(0xFFA0_9DE0, sheeva_fat_b_obj_c),
    f!(0xFFA0_9E00, sheeva_fat_b_obj_d),
    f!(0xFFA0_9E20, sheeva_fat_b_obj_e),
    f!(0xFFA0_9E50, kabal_fatality_b),
    f!(0xFFA0_9EC0, kabal_fatality_b_b),
    f!(0xFFA0_9F80, kabal_fatality_b_c),
    f!(0xFFA0_9FD0, kabal_fatality_b_d),
    f!(0xFFA0_A200, kabal_fatality_b_e),
    f!(0xFFA0_A270, kabal_fatality_b_f),
    f!(0xFFA0_A2E0, kabal_fatality_b_g),
    f!(0xFFA0_A390, kabal_fatality_b_h),
    f!(0xFFA0_A490, kabal_fatality_b_i),
    f!(0xFFA0_A4E0, kabal_fatality_b_j),
    f!(0xFFA0_A550, kabal_fatality_b_k),
    f!(0xFFA0_A5C0, kabal_fatality_b_l),
    f!(0xFFA0_A630, kabal_fatality_b_m),
    f!(0xFFA0_A770, kabal_fatality_b_n),
    f!(0xFFA0_A7E0, kabal_fatality_b_o),
    f!(0xFFA0_A850, kabal_fatality_b_p),
    f!(0xFFA0_A8C0, kabal_fatality_b_q),
    f!(0xFFA0_A940, kabal_fat_b_victim),
    f!(0xFFA0_ABC0, kabal_fat_b_victim_b),
    f!(0xFFA0_AC40, kabal_fat_b_victim_c),
    f!(0xFFA0_AC70, kabal_fat_b_step),
    f!(0xFFA0_AD10, kabal_fat_b_step_c),
    f!(0xFFA0_AD40, kabal_fat_b_play_b),
    f!(0xFFA0_ADF0, kabal_fat_b_play_b_b),
    f!(0xFFA0_AE60, kabal_fat_b_step_b),
    f!(0xFFA0_AF20, kabal_fat_b_ghost),
    f!(0xFFA0_B2A0, kabal_fat_b_ghost_b),
    f!(0xFFA0_B320, kabal_fat_b_ghost_c),
    f!(0xFFA0_B450, kabal_fat_b_ghost_d),
    f!(0xFFA0_B480, kabal_fatality_a),
    f!(0xFFA0_B4F0, kabal_fatality_a_b),
    f!(0xFFA0_B610, kabal_fatality_a_c),
    f!(0xFFA0_B790, kabal_fatality_a_d),
    f!(0xFFA0_B820, kabal_fatality_a_e),
    f!(0xFFA0_B870, kabal_fatality_a_f),
    f!(0xFFA0_B8B0, kabal_fat_a_victim),
    f!(0xFFA0_BDA0, kabal_fat_a_victim_b),
    f!(0xFFA0_BE40, kabal_fat_a_victim_c),
    f!(0xFFA0_BF10, kabal_fat_a_victim_d),
    f!(0xFFA0_BFC0, kabal_fat_a_victim_e),
    f!(0xFFA0_C060, kabal_fat_a_victim_f),
    f!(0xFFA0_C370, kunglao_fatality_b),
    f!(0xFFA0_C440, kunglao_fatality_b_b),
    f!(0xFFA0_C4D0, kunglao_fatality_b_c),
    f!(0xFFA0_C590, kunglao_fatality_b_d),
    f!(0xFFA0_C780, kunglao_fatality_b_e),
    f!(0xFFA0_C810, kunglao_fatality_b_f),
    f!(0xFFA0_C850, kunglao_fat_b_hats),
    f!(0xFFA0_C8E0, kunglao_fat_b_hats_b),
    f!(0xFFA0_C970, kunglao_fat_b_hats_c),
    f!(0xFFA0_CA00, kunglao_fat_b_hats_d),
    f!(0xFFA0_CA90, kunglao_fat_b_hats_e),
    f!(0xFFA0_CAC0, kunglao_fat_hat_fly),
    f!(0xFFA0_CB50, kunglao_fat_b_hat),
    f!(0xFFA0_CCB0, kunglao_fat_b_hat_b),
    f!(0xFFA0_CD80, kunglao_fat_b_throw),
    f!(0xFFA0_CE90, kunglao_fat_b_throw_b),
    f!(0xFFA0_CF50, kunglao_fat_b_throw_c),
    f!(0xFFA0_CF80, kunglao_fat_b_obj),
    f!(0xFFA0_D380, kunglao_fat_b_pieces),
    f!(0xFFA0_D450, kunglao_fat_b_pieces_b),
    f!(0xFFA0_D570, kunglao_fat_b_pieces_c),
    f!(0xFFA0_D5D0, piece_fall_proc),
    f!(0xFFA0_D640, piece_fall_proc_b),
    f!(0xFFA0_D7A0, kunglao_fatality_a),
    f!(0xFFA0_D810, kunglao_fatality_a_b),
    f!(0xFFA0_D8D0, kunglao_fatality_a_c),
    f!(0xFFA0_DAE0, kunglao_fatality_a_d),
    f!(0xFFA0_DB80, kunglao_fatality_a_e),
    f!(0xFFA0_DBC0, kunglao_fat_a_close_in),
    f!(0xFFA0_DC90, kunglao_fat_a_close_in_b),
    f!(0xFFA0_DE60, kunglao_fat_a_anim),
    f!(0xFFA0_DF00, kunglao_fat_a_sounds),
    f!(0xFFA0_DFB0, kunglao_fat_a_sounds_b),
    f!(0xFFA0_DFC0, cyrax_fatality_b),
    f!(0xFFA0_E030, cyrax_fatality_b_b),
    f!(0xFFA0_E0F0, cyrax_fatality_b_c),
    f!(0xFFA0_E1B0, cyrax_fatality_b_d),
    f!(0xFFA0_E250, cyrax_fatality_b_e),
    f!(0xFFA0_E360, cyrax_fatality_b_f),
    f!(0xFFA0_E4B0, cyrax_fatality_b_g),
    f!(0xFFA0_E640, cyrax_fatality_b_h),
    f!(0xFFA0_E7A0, cyrax_fatality_b_i),
    f!(0xFFA0_E8E0, cyrax_fatality_b_j),
    f!(0xFFA0_EAD0, cyrax_fatality_b_k),
    f!(0xFFA0_EB10, cyrax_fat_b_explode),
    f!(0xFFA0_EE90, cyrax_fat_b_explode_b),
    f!(0xFFA0_EFD0, cyrax_fat_b_part),
    f!(0xFFA0_F090, cyrax_fat_b_part_b),
    f!(0xFFA0_F0F0, cyrax_fat_b_tick),
    f!(0xFFA0_F160, cyrax_fat_b_tick_b),
    f!(0xFFA0_F1F0, cyrax_fat_sounds),
    f!(0xFFA0_F290, cyrax_fatality_a),
    f!(0xFFA0_F300, cyrax_fatality_a_b),
    f!(0xFFA0_F410, cyrax_fatality_a_c),
    f!(0xFFA0_F450, cyrax_fatality_a_d),
    f!(0xFFA0_F480, cyrax_fatality_a_e),
    f!(0xFFA0_F4B0, cyrax_fatality_a_f),
    f!(0xFFA0_F670, cyrax_fatality_a_g),
    f!(0xFFA0_F6B0, cyrax_fatality_a_h),
    f!(0xFFA0_F6E0, cyrax_fatality_a_i),
    f!(0xFFA0_F710, cyrax_fatality_a_j),
    f!(0xFFA0_F740, cyrax_fatality_a_k),
    f!(0xFFA0_F770, cyrax_fatality_a_l),
    f!(0xFFA0_F920, cyrax_fatality_a_m),
    f!(0xFFA0_F960, cyrax_fat_a_anim),
    f!(0xFFA0_FA10, cyrax_fat_a_anim_b),
    f!(0xFFA0_FA40, jax_fatality_b),
    f!(0xFFA1_08D0, jax_fat_b_body_anim),
    f!(0xFFA1_0920, jax_fat_b_body_anim_b),
    f!(0xFFA1_0AF0, jax_fat_b_body_anim_c),
    f!(0xFFA1_0C30, jax_fat_b_body_anim_d),
    f!(0xFFA1_0C60, jax_fat_b_y),
    f!(0xFFA1_0D40, jax_fat_b_x),
    f!(0xFFA1_0DC0, jax_fatality_a),
    f!(0xFFA1_0E30, jax_fatality_a_b),
    f!(0xFFA1_0F10, jax_fatality_a_c),
    f!(0xFFA1_0F60, jax_fatality_a_d),
    f!(0xFFA1_1050, jax_fatality_a_e),
    f!(0xFFA1_1140, jax_fatality_a_f),
    f!(0xFFA1_1280, jax_fatality_a_g),
    f!(0xFFA1_12C0, jax_fat_a_anim),
    f!(0xFFA1_14D0, jax_fat_a_anim_b),
    f!(0xFFA1_1650, jax_fat_a_explode),
    f!(0xFFA1_1870, jax_fat_a_part),
    f!(0xFFA1_1990, jax_fat_a_part_b),
    f!(0xFFA1_1AC0, jax_fat_a_part_c),
    f!(0xFFA1_1CF0, jax_fat_a_part_d),
    f!(0xFFA1_20E0, finisher_pal_lookup),
    f!(0xFFA1_5010, sektor_fatality_b),
    f!(0xFFA1_5080, sektor_fatality_b_b),
    f!(0xFFA1_5120, sektor_fatality_b_c),
    f!(0xFFA1_51C0, sektor_fatality_b_d),
    f!(0xFFA1_5240, sektor_fatality_b_e),
    f!(0xFFA1_5300, sektor_fatality_b_f),
    f!(0xFFA1_5350, sektor_fatality_b_g),
    f!(0xFFA1_5390, sindel_fatality_b),
    f!(0xFFA1_5400, sindel_fatality_b_b),
    f!(0xFFA1_5520, sindel_fatality_b_c),
    f!(0xFFA1_5570, sindel_fatality_b_d),
    f!(0xFFA1_5640, sindel_fatality_b_e),
    f!(0xFFA1_5690, sindel_fatality_b_f),
    f!(0xFFA1_56D0, sindel_fat_b_back_off),
    f!(0xFFA1_5780, sindel_fat_b_back_off_b),
    f!(0xFFA1_5840, shake_burst_25),
    f!(0xFFA1_5B50, shake_burst_25_b),
    f!(0xFFA1_5C50, shake_burst_25_c),
    f!(0xFFA1_5CA0, sindel_fatality_a),
    f!(0xFFA1_5D10, sindel_fatality_a_b),
    f!(0xFFA1_5E00, sindel_fatality_a_c),
    f!(0xFFA1_5F80, sindel_fatality_a_d),
    f!(0xFFA1_5FD0, sindel_fatality_a_e),
    f!(0xFFA1_6060, sindel_fatality_a_f),
    f!(0xFFA1_60A0, sindel_fat_a_sound),
    f!(0xFFA1_6140, sindel_fat_a_sound_b),
    f!(0xFFA1_61C0, sindel_fat_a_victim),
    f!(0xFFA1_65A0, sindel_fat_a_victim_b),
    f!(0xFFA1_6650, sindel_fat_a_victim_c),
    f!(0xFFA1_66E0, sindel_fat_a_step),
    f!(0xFFA1_67A0, sindel_fat_a_knock),
    f!(0xFFA1_6860, sindel_fat_a_obj),
    f!(0xFFA1_6B40, sindel_fat_a_obj_b),
    f!(0xFFA1_6BC0, sindel_fat_a_obj_c),
    f!(0xFFA1_6BE0, sindel_fat_a_obj_d),
    f!(0xFFA1_6C00, sindel_fat_a_obj_e),
    f!(0xFFA1_6C20, sindel_fat_a_obj_f),
    f!(0xFFA1_6C40, sindel_fat_a_obj_g),
    f!(0xFFA1_6C70, sheeva_fat_b_pieces),
    f!(0xFFA1_6DD0, sheeva_fat_b_pieces_b),
    f!(0xFFA1_6EC0, sheeva_fat_b_pieces_c),
    f!(0xFFA1_6FB0, sheeva_fat_b_pieces_d),
    f!(0xFFA1_6FC0, spawn_misc_19),
    f!(0xFFA1_7310, stryker_fatality_b),
    f!(0xFFA1_7380, stryker_fatality_b_b),
    f!(0xFFA1_7500, stryker_fatality_b_c),
    f!(0xFFA1_7840, stryker_fatality_b_d),
    f!(0xFFA1_7990, stryker_fatality_b_e),
    f!(0xFFA1_7A50, stryker_fatality_b_f),
    f!(0xFFA1_7AA0, stryker_fatality_b_g),
    f!(0xFFA1_7BC0, stryker_fatality_b_h),
    f!(0xFFA1_7D20, stryker_fatality_b_i),
    f!(0xFFA1_7D70, stryker_fatality_b_j),
    f!(0xFFA1_7DB0, stryker_fat_b_obj),
    f!(0xFFA1_7EF0, stryker_fatality_a),
    f!(0xFFA1_7F60, stryker_fatality_a_b),
    f!(0xFFA1_8020, stryker_fatality_a_c),
    f!(0xFFA1_8070, stryker_fatality_a_d),
    f!(0xFFA1_8130, stryker_fatality_a_e),
    f!(0xFFA1_82B0, stryker_fatality_a_f),
    f!(0xFFA1_8300, stryker_fat_a_pieces),
    f!(0xFFA1_84F0, stryker_fat_a_pieces_b),
    f!(0xFFA1_86B0, subzero_fatality_b),
    f!(0xFFA1_8720, subzero_fatality_b_b),
    f!(0xFFA1_9420, subzero_fat_b_obj),
    f!(0xFFA1_9530, subzero_fat_b_obj_b),
    f!(0xFFA1_9560, fatb_jitter),
    f!(0xFFA1_9640, fatb_jitter_b),
    f!(0xFFA1_96E0, fatb_jitter_c),
    f!(0xFFA1_96F0, both_nudge_x),
    f!(0xFFA1_97C0, subzero_fat_b_victim),
    f!(0xFFA1_9990, subzero_fat_b_victim_b),
    f!(0xFFA1_99B0, subzero_fatality_a),
    f!(0xFFA1_9A20, subzero_fatality_a_b),
    f!(0xFFA1_9B10, subzero_fatality_a_c),
    f!(0xFFA1_9C00, subzero_fatality_a_d),
    f!(0xFFA1_9C80, subzero_fatality_a_e),
    f!(0xFFA1_9CC0, subzero_fat_a_victim),
    f!(0xFFA1_9E80, subzero_fat_a_victim_b),
    f!(0xFFA1_9F00, subzero_fat_a_victim_c),
    f!(0xFFA1_A180, subzero_fat_a_victim_d),
    f!(0xFFA1_A1E0, nightwolf_fatality_b),
    f!(0xFFA1_A250, nightwolf_fatality_b_b),
    f!(0xFFA1_A340, nightwolf_fatality_b_c),
    f!(0xFFA1_A390, nightwolf_fatality_b_d),
    f!(0xFFA1_A410, nightwolf_fatality_b_e),
    f!(0xFFA1_A4E0, nightwolf_fatality_b_f),
    f!(0xFFA1_A520, nightwolf_fat_b_pieces),
    f!(0xFFA1_A720, nightwolf_fat_b_pieces_b),
    f!(0xFFA1_A750, nightwolf_fatality_a),
    f!(0xFFA1_A7C0, nightwolf_fatality_a_b),
    f!(0xFFA1_A860, nightwolf_fatality_a_c),
    f!(0xFFA1_A8B0, nightwolf_fatality_a_d),
    f!(0xFFA1_AC40, nightwolf_fatality_a_e),
    f!(0xFFA1_AC90, nightwolf_fatality_a_f),
    f!(0xFFA1_AD20, nightwolf_fatality_a_g),
    f!(0xFFA1_ADF0, nightwolf_fatality_a_h),
    f!(0xFFA1_AE80, nightwolf_fatality_a_i),
    f!(0xFFA1_AEC0, nightwolf_fat_a_nop),
    f!(0xFFA1_AEF0, nightwolf_fat_a_obj_anim),
    f!(0xFFA1_AF70, nightwolf_fat_a_obj_anim_b),
    f!(0xFFA1_AFE0, opp_sound_group_9),
    f!(0xFFA1_B080, opp_no_shadow),
    f!(0xFFA1_B0E0, opp_camera_follow2),
    f!(0xFFA1_B140, sonya_fatality_b),
    f!(0xFFA1_B1B0, sonya_fatality_b_b),
    f!(0xFFA1_B270, sonya_fatality_b_c),
    f!(0xFFA1_B620, sonya_fatality_b_d),
    f!(0xFFA1_B660, sonya_fat_b_fly),
    f!(0xFFA1_B730, sonya_fat_b_fly_b),
    f!(0xFFA1_B820, sonya_fat_b_fly_c),
    f!(0xFFA1_BB20, sonya_fat_b_fly_d),
    f!(0xFFA1_BC60, sonya_fat_b_fly_e),
    f!(0xFFA1_BCD0, sonya_fat_b_anim),
    f!(0xFFA1_BDF0, sonya_fat_b_anim_b),
    f!(0xFFA1_BE20, sonya_fat_b_blood),
    f!(0xFFA1_BEB0, sonya_fat_b_blood_b),
    f!(0xFFA1_BF20, sonya_fat_b_victim),
    f!(0xFFA1_C140, sonya_fat_b_victim_b),
    f!(0xFFA1_C340, sonya_fatality_a),
    f!(0xFFA1_C3B0, sonya_fatality_a_b),
    f!(0xFFA1_C560, sonya_fatality_a_c),
    f!(0xFFA1_C580, sonya_fatality_a_d),
    f!(0xFFA1_C640, sonya_fatality_a_e),
    f!(0xFFA1_C7C0, sonya_fatality_a_f),
    f!(0xFFA1_C800, sonya_fat_a_piece),
    f!(0xFFA1_C940, sonya_fat_a_piece_b),
    f!(0xFFA1_C9B0, sonya_fat_a_piece_c),
    f!(0xFFA1_CAA0, sonya_fat_a_piece_d),
    f!(0xFFA1_CDB0, sonya_fat_a_piece_e),
    f!(0xFFA1_CE80, sonya_fat_a_step2),
    f!(0xFFA1_CFD0, sonya_fat_a_step2_b),
    f!(0xFFA1_D000, anim_tick_loop),
    f!(0xFFA1_D0A0, anim_tick_loop_b),
    f!(0xFFA1_D0B0, sektor_fat_b_follow),
    f!(0xFFA1_D150, scorpion_fat_b_follow),
    f!(0xFFA1_D180, scorpion_fat_b_follow_b),
    f!(0xFFA1_D1B0, scorpion_fat_b_follow_c),
    f!(0xFFA1_D2A0, scorpion_fat_b_follow_d),
    f!(0xFFA1_D2F0, scorpion_fat_b_copy),
    f!(0xFFA1_D4E0, scorpion_fat_b_copy_b),
    f!(0xFFA1_D590, scorpion_fat_b_copy_c),
    f!(0xFFA1_D620, scorpion_fat_b_copy_d),
    f!(0xFFA1_D670, scorpion_fat_b_copy_e),
    f!(0xFFA1_D740, scorpion_fat_b_copy_f),
    f!(0xFFA1_E360, kano_fatality_b),
    f!(0xFFA1_E3D0, kano_fatality_b_b),
    f!(0xFFA1_E4A0, kano_fatality_b_c),
    f!(0xFFA1_E730, kano_fatality_b_d),
    f!(0xFFA1_E780, kano_fatality_b_e),
    f!(0xFFA1_E8C0, kano_fatality_b_f),
    f!(0xFFA1_EB00, kano_fatality_b_g),
    f!(0xFFA1_EB40, kano_fat_b_anim),
    f!(0xFFA1_EBF0, kano_fat_b_anim_b),
    f!(0xFFA1_EC90, kano_fat_b_anim_c),
    f!(0xFFA1_ED60, kano_fat_b_anim_d),
    f!(0xFFA1_ED90, kano_fat_b_shake),
    f!(0xFFA1_EE30, kano_fat_b_shake_b),
    f!(0xFFA2_2CD0, kano_fatality_a),
    f!(0xFFA2_2D40, kano_fatality_a_b),
    f!(0xFFA2_2E40, kano_fatality_a_c),
    f!(0xFFA2_2F90, kano_fatality_a_d),
    f!(0xFFA2_3130, kano_fatality_a_e),
    f!(0xFFA2_32B0, kano_fat_a_victim),
    f!(0xFFA2_35B0, kano_fat_a_victim_b),
    f!(0xFFA2_36B0, kano_fat_a_victim_c),
    f!(0xFFA2_3800, kano_fat_a_victim_d),
    f!(0xFFA2_3950, kano_fat_a_victim_e),
    f!(0xFFA2_3CB0, sektor_fatality_a),
    f!(0xFFA2_3D20, sektor_fatality_a_b),
    f!(0xFFA2_3D90, sektor_fatality_a_c),
    f!(0xFFA2_3F10, sektor_fatality_a_d),
    f!(0xFFA2_4010, sektor_fatality_a_e),
    f!(0xFFA2_40D0, sektor_fatality_a_f),
    f!(0xFFA2_4260, sektor_fatality_a_g),
    f!(0xFFA2_4340, sektor_fatality_a_h),
    f!(0xFFA2_43F0, sektor_fatality_a_i),
    f!(0xFFA2_44B0, sektor_fatality_a_j),
    f!(0xFFA2_4570, sektor_fatality_a_k),
    f!(0xFFA2_4970, sektor_fatality_a_l),
    f!(0xFFA2_4A20, sektor_fatality_a_m),
    f!(0xFFA2_4AC0, sektor_fatality_a_n),
    f!(0xFFA2_4B90, sektor_fatality_a_o),
    f!(0xFFA2_4DE0, sektor_fatality_a_p),
    f!(0xFFA2_4E80, sektor_fatality_a_q),
    f!(0xFFA2_4EC0, sektor_fat_a_lift),
    f!(0xFFA2_4F40, sektor_fat_a_step),
    f!(0xFFA2_5110, sektor_fat_a_step_c),
    f!(0xFFA2_5140, sektor_fat_a_press),
    f!(0xFFA2_5310, sektor_fat_a_press_b),
    f!(0xFFA2_5320, obj_a6_y_add),
    f!(0xFFA2_5380, sektor_fat_a_obj),
    f!(0xFFA2_54F0, sektor_fat_a_step_b),
    f!(0xFFA2_55A0, fatality_pieces_loop),
    f!(0xFFA2_57F0, fatality_pieces_loop_b),
    f!(0xFFA2_7390, align_to_opp_nudge),
    f!(0xFFA2_7680, finisher_begin),
    f!(0xFFA2_7910, finisher_fade_proc),
    f!(0xFFA2_7B20, finisher_fade_proc_b),
    f!(0xFFA2_7DF0, opp_face),
    f!(0xFFA2_7F40, char_anim_alt_stub),
    f!(0xFFA2_CA80, animality_begin),
    f!(0xFFA2_CB20, animality_begin_b),
    f!(0xFFA2_CEC0, mileena_animality),
    f!(0xFFA2_CF30, mileena_animality_b),
    f!(0xFFA2_D1C0, mileena_animality_c),
    f!(0xFFA2_D350, mileena_animality_d),
    f!(0xFFA2_D410, mileena_animality_e),
    f!(0xFFA2_D460, mileena_anim_fx),
    f!(0xFFA2_D4D0, mileena_anim_fx_b),
    f!(0xFFA2_D5F0, mileena_anim_fx_proc),
    f!(0xFFA2_D980, mileena_anim_fx_proc_b),
    f!(0xFFA2_D9D0, mileena_anim_fx_proc_c),
    f!(0xFFA2_DA40, scorpion_animality),
    f!(0xFFA2_DAB0, scorpion_animality_b),
    f!(0xFFA2_DD10, scorpion_animality_c),
    f!(0xFFA2_DDA0, scorpion_animality_d),
    f!(0xFFA2_DFF0, scorpion_animality_e),
    f!(0xFFA2_E0E0, scorpion_animality_f),
    f!(0xFFA2_E190, scorpion_anml_obj),
    f!(0xFFA2_E360, scorpion_anml_obj_b),
    f!(0xFFA2_E3B0, scorpion_anml_obj_c),
    f!(0xFFA2_E480, anim_tick_sound),
    f!(0xFFA2_E540, scorpion_anml_victim),
    f!(0xFFA2_E670, scorpion_anml_victim_b),
    f!(0xFFA2_E8D0, reptile_animality),
    f!(0xFFA2_E940, reptile_animality_b),
    f!(0xFFA2_EBA0, reptile_animality_c),
    f!(0xFFA2_ECC0, reptile_animality_d),
    f!(0xFFA2_ED80, reptile_animality_e),
    f!(0xFFA2_ED90, set_xvel_facing),
    f!(0xFFA2_EE10, animality_shake_proc),
    f!(0xFFA2_EF90, animality_shake_proc_b),
    f!(0xFFA2_EFE0, animality_shake_proc_c),
    f!(0xFFA2_F1F0, animality_shake_proc_d),
    f!(0xFFA2_F370, jade_animality),
    f!(0xFFA2_F400, jade_animality_b),
    f!(0xFFA2_F6D0, jade_animality_c),
    f!(0xFFA2_F770, jade_animality_d),
    f!(0xFFA2_F840, jade_animality_e),
    f!(0xFFA2_F8D0, jade_animality_f),
    f!(0xFFA2_F9A0, jade_animality_g),
    f!(0xFFA2_FA10, jade_animality_h),
    f!(0xFFA2_FA80, jade_animality_i),
    f!(0xFFA2_FAD0, jade_animality_j),
    f!(0xFFA2_FB50, jade_animality_k),
    f!(0xFFA2_FBF0, jade_animality_l),
    f!(0xFFA2_FCC0, jade_animality_m),
    f!(0xFFA2_FCD0, jade_animality_play),
    f!(0xFFA2_FD20, animality_approach),
    f!(0xFFA2_FDC0, animality_approach_b),
    f!(0xFFA2_FEC0, animality_approach_c),
    f!(0xFFA2_FF20, kitana_animality),
    f!(0xFFA2_FF90, kitana_animality_b),
    f!(0xFFA3_01C0, kitana_animality_c),
    f!(0xFFA3_0290, kitana_animality_d),
    f!(0xFFA3_03C0, kitana_animality_e),
    f!(0xFFA3_0540, kitana_animality_f),
    f!(0xFFA3_06A0, kitana_anml_anim),
    f!(0xFFA3_0940, kitana_anml_anim_b),
    f!(0xFFA3_0A70, kitana_anml_sounds),
    f!(0xFFA3_0B70, kitana_anml_sounds_b),
    f!(0xFFA3_0BB0, cyrax_animality),
    f!(0xFFA3_0C30, cyrax_animality_b),
    f!(0xFFA3_0D20, cyrax_animality_c),
    f!(0xFFA3_0D90, cyrax_animality_d),
    f!(0xFFA3_0F20, cyrax_animality_e),
    f!(0xFFA3_1030, cyrax_animality_f),
    f!(0xFFA3_10B0, cyrax_animality_g),
    f!(0xFFA3_1130, cyrax_animality_h),
    f!(0xFFA3_11B0, cyrax_anml_victim),
    f!(0xFFA3_1280, cyrax_anml_victim_b),
    f!(0xFFA3_1320, cyrax_anml_victim_c),
    f!(0xFFA3_1370, cyrax_anml_victim_d),
    f!(0xFFA3_14D0, kunglao_animality),
    f!(0xFFA3_1550, kunglao_animality_b),
    f!(0xFFA3_15C0, kunglao_animality_c),
    f!(0xFFA3_16F0, kunglao_animality_d),
    f!(0xFFA3_1830, kunglao_animality_e),
    f!(0xFFA3_18A0, kunglao_animality_f),
    f!(0xFFA3_1970, kunglao_animality_g),
    f!(0xFFA3_1A90, kunglao_animality_h),
    f!(0xFFA3_1EB0, shang_animality),
    f!(0xFFA3_1F30, shang_animality_b),
    f!(0xFFA3_1FE0, shang_animality_c),
    f!(0xFFA3_20F0, shang_animality_d),
    f!(0xFFA3_2170, shang_animality_e),
    f!(0xFFA3_21C0, shang_animality_f),
    f!(0xFFA3_2210, sheeva_animality),
    f!(0xFFA3_2290, sheeva_animality_b),
    f!(0xFFA3_2310, sheeva_animality_c),
    f!(0xFFA3_23C0, sheeva_animality_d),
    f!(0xFFA3_2410, sheeva_anml_anim),
    f!(0xFFA3_25B0, sheeva_anml_anim_b),
    f!(0xFFA3_27A0, sheeva_anml_anim_c),
    f!(0xFFA3_2910, kabal_animality),
    f!(0xFFA3_2990, kabal_animality_b),
    f!(0xFFA3_2A70, kabal_animality_c),
    f!(0xFFA3_2B50, kabal_animality_d),
    f!(0xFFA3_2BD0, kabal_animality_e),
    f!(0xFFA3_2C20, kabal_animality_f),
    f!(0xFFA3_2C70, kabal_anml_victim),
    f!(0xFFA3_2E90, kabal_anml_victim_b),
    f!(0xFFA3_2EC0, sektor_animality),
    f!(0xFFA3_2F60, sektor_animality_b),
    f!(0xFFA3_3180, sektor_animality_c),
    f!(0xFFA3_33D0, sektor_animality_d),
    f!(0xFFA3_3500, sektor_animality_e),
    f!(0xFFA3_3550, sektor_animality_f),
    f!(0xFFA3_3740, sektor_animality_g),
    f!(0xFFA3_37C0, sektor_anim_cond_land),
    f!(0xFFA3_3850, sektor_anim_cond_far),
    f!(0xFFA3_38D0, sektor_anim_cond_close),
    f!(0xFFA3_3950, sektor_anim_cond_far2),
    f!(0xFFA3_39D0, sektor_anim_gore),
    f!(0xFFA3_3B30, fatality_blood_proc),
    f!(0xFFA3_3C80, fatality_blood_proc_b),
    f!(0xFFA3_3DA0, fatality_blood_proc_c),
    f!(0xFFA3_3E90, fatality_blood_proc_d),
    f!(0xFFA3_3EF0, fatality_objs_create),
    f!(0xFFA3_41A0, sektor_anim_wait_stop),
    f!(0xFFA3_4210, sektor_anim_wait_stop_b),
    f!(0xFFA3_4260, anim_tick_until),
    f!(0xFFA3_42B0, anim_tick_until_b),
    f!(0xFFA3_4330, smoke_animality),
    f!(0xFFA3_43B0, smoke_animality_b),
    f!(0xFFA3_44A0, smoke_animality_c),
    f!(0xFFA3_4560, smoke_animality_d),
    f!(0xFFA3_47C0, smoke_animality_e),
    f!(0xFFA3_4810, smoke_animality_proc),
    f!(0xFFA3_4AD0, smoke_animality_proc_b),
    f!(0xFFA3_4B00, sindel_animality),
    f!(0xFFA3_4BA0, sindel_animality_b),
    f!(0xFFA3_4C40, sindel_animality_c),
    f!(0xFFA3_4FD0, sindel_animality_d),
    f!(0xFFA3_5060, sindel_animality_e),
    f!(0xFFA3_52D0, sindel_anml_anim),
    f!(0xFFA3_5320, sindel_anml_anim_b),
    f!(0xFFA3_53F0, sindel_anml_anim_c),
    f!(0xFFA3_5660, stryker_animality),
    f!(0xFFA3_56F0, stryker_animality_b),
    f!(0xFFA3_57B0, stryker_animality_c),
    f!(0xFFA3_5830, stryker_animality_d),
    f!(0xFFA3_59E0, stryker_animality_e),
    f!(0xFFA3_5A60, stryker_animality_f),
    f!(0xFFA3_5B90, stryker_animality_g),
    f!(0xFFA3_5BB0, animality_blood_proc),
    f!(0xFFA3_5C70, animality_blood_proc_b),
    f!(0xFFA3_5F90, subzero_animality),
    f!(0xFFA3_6020, subzero_animality_b),
    f!(0xFFA3_6090, subzero_animality_c),
    f!(0xFFA3_61C0, subzero_animality_d),
    f!(0xFFA3_6310, subzero_animality_e),
    f!(0xFFA3_6390, subzero_animality_f),
    f!(0xFFA3_64C0, subzero_animality_g),
    f!(0xFFA3_6780, kano_animality),
    f!(0xFFA3_68C0, kano_animality_b),
    f!(0xFFA3_69B0, kano_animality_c),
    f!(0xFFA3_6BE0, kano_animality_d),
    f!(0xFFA3_6CD0, kano_animality_e),
    f!(0xFFA3_6D80, kano_animality_f),
    f!(0xFFA3_6E50, kano_animality_g),
    f!(0xFFA3_6E70, kano_anml_shake_proc),
    f!(0xFFA3_6EE0, kano_anml_shake_proc_b),
    f!(0xFFA3_6F10, kano_animality_shake),
    f!(0xFFA3_7690, sonya_animality),
    f!(0xFFA3_7720, sonya_animality_b),
    f!(0xFFA3_7810, sonya_animality_c),
    f!(0xFFA3_7910, sonya_animality_d),
    f!(0xFFA3_7A50, sonya_animality_e),
    f!(0xFFA3_7B20, sonya_animality_f),
    f!(0xFFA3_7C20, sonya_animality_g),
    f!(0xFFA3_7DB0, sonya_animality_h),
    f!(0xFFA3_7EA0, sonya_animality_i),
    f!(0xFFA3_7F00, jax_animality),
    f!(0xFFA3_7F90, jax_animality_b),
    f!(0xFFA3_8000, jax_animality_c),
    f!(0xFFA3_80E0, jax_animality_d),
    f!(0xFFA3_8230, jax_animality_e),
    f!(0xFFA3_82B0, jax_animality_f),
    f!(0xFFA3_83B0, jax_animality_g),
    f!(0xFFA3_83D0, animality_maul_proc),
    f!(0xFFA3_84D0, animality_maul_proc_b),
    f!(0xFFA3_8550, animality_maul_proc_c),
    f!(0xFFA3_8680, animality_maul_proc_d),
    f!(0xFFA3_87E0, animality_maul_proc_e),
    f!(0xFFA3_8A10, nightwolf_animality),
    f!(0xFFA3_8AA0, nightwolf_animality_b),
    f!(0xFFA3_8B10, nightwolf_animality_c),
    f!(0xFFA3_8C40, nightwolf_animality_d),
    f!(0xFFA3_8DA0, nightwolf_animality_e),
    f!(0xFFA3_8E10, nightwolf_animality_f),
    f!(0xFFA3_8EE0, nightwolf_animality_g),
    f!(0xFFA3_9000, nightwolf_animality_h),
    f!(0xFFA3_9100, nightwolf_animality_i),
    f!(0xFFA3_9380, anim_tick_n),
    f!(0xFFA3_93F0, anim_tick_n_b),
    f!(0xFFA3_9440, spawn_misc_on_opp),
    f!(0xFFA3_94C0, spawn_misc_on_opp_b),
    f!(0xFFA3_E9B0, spawn_misc_on_opp_c),
    f!(0xFFA3_EA30, spawn_misc_on_opp_d),
    f!(0xFFA3_EE00, opp_face_me),
    f!(0xFFA3_EE60, opp_camera_follow),
    f!(0xFFA3_EEA0, opp_no_shadow2),
    f!(0xFFA3_EED0, opp_no_shadow2_b),
    f!(0xFFA3_EF00, fighter_stop_jmp),
    f!(0xFFA3_EF30, x_distance_jmp2),
    f!(0xFFA3_EF60, push_off_500_jmp),
    f!(0xFFA3_EF90, push_off_500_jmp_b),
    f!(0xFFA3_EFB0, push_off_500_jmp_c),
    f!(0xFFA3_F000, kill_id_9),
    f!(0xFFA3_F050, camera_stop),
    f!(0xFFA3_F110, obj_on_floor_9),
    f!(0xFFA3_F5B0, move_friendship),
    f!(0xFFA3_F620, move_friendship_b),
    f!(0xFFA3_F6B0, friendship_begin),
    f!(0xFFA3_F750, friendship_begin_b),
    f!(0xFFA3_F7D0, friendship_begin_c),
    f!(0xFFA3_FB50, mileena_friendship),
    f!(0xFFA3_FC20, mileena_friendship_b),
    f!(0xFFA3_FC70, mileena_friendship_c),
    f!(0xFFA3_FDA0, mileena_friendship_d),
    f!(0xFFA3_FE40, mileena_friendship_e),
    f!(0xFFA3_FE60, scorpion_friendship),
    f!(0xFFA3_FED0, scorpion_friendship_b),
    f!(0xFFA3_FF40, reptile_friendship),
    f!(0xFFA3_FFE0, reptile_friendship_b),
    f!(0xFFA4_0050, reptile_friendship_c),
    f!(0xFFA4_0310, reptile_friendship_d),
    f!(0xFFA4_0360, reptile_friendship_e),
    f!(0xFFA4_03C0, ninja_friendship_end),
    f!(0xFFA4_04A0, ninja_friendship_end_b),
    f!(0xFFA4_13A0, jade_friendship),
    f!(0xFFA4_14C0, jade_friendship_b),
    f!(0xFFA4_1510, jade_friendship_c),
    f!(0xFFA4_1710, jade_friendship_d),
    f!(0xFFA4_17F0, jade_friendship_e),
    f!(0xFFA4_1800, jade_friend_end),
    f!(0xFFA4_1850, jade_friend_end_b),
    f!(0xFFA4_1950, kitana_friendship),
    f!(0xFFA4_1A50, kitana_friendship_b),
    f!(0xFFA4_1AA0, kitana_friendship_c),
    f!(0xFFA4_1B90, kitana_friendship_d),
    f!(0xFFA4_1BB0, ascr_spawn_201),
    f!(0xFFA4_1C40, ascr_spray_proc),
    f!(0xFFA4_1D30, ascr_spray_proc_b),
    f!(0xFFA4_1D70, ascr_spray_piece),
    f!(0xFFA4_1F20, ascr_spray_piece_b),
    f!(0xFFA4_20F0, ascr_spray_piece_c),
    f!(0xFFA4_21A0, ascr_spray_piece_d),
    f!(0xFFA4_2210, kano_friendship),
    f!(0xFFA4_2260, kano_friendship_b),
    f!(0xFFA4_2280, sonya_friendship),
    f!(0xFFA4_2370, sonya_friendship_b),
    f!(0xFFA4_2400, sonya_friend_obj),
    f!(0xFFA4_2480, sonya_friend_obj_b),
    f!(0xFFA4_2780, sonya_friend_obj_c),
    f!(0xFFA4_28B0, jax_friendship),
    f!(0xFFA4_29E0, jax_friendship_b),
    f!(0xFFA4_2A20, friendship_end_proc),
    f!(0xFFA4_2A70, friendship_end_proc_b),
    f!(0xFFA4_2AD0, nightwolf_friendship),
    f!(0xFFA4_2B60, nightwolf_friendship_b),
    f!(0xFFA4_2BB0, nightwolf_friendship_c),
    f!(0xFFA4_2DE0, nightwolf_friendship_d),
    f!(0xFFA4_2F50, nightwolf_friendship_e),
    f!(0xFFA4_2FC0, nightwolf_friendship_f),
    f!(0xFFA4_32E0, char_sound_as),
    f!(0xFFA4_33B0, subzero_friendship),
    f!(0xFFA4_3440, subzero_friendship_b),
    f!(0xFFA4_3460, stryker_friendship),
    f!(0xFFA4_3690, stryker_friendship_b),
    f!(0xFFA4_3720, stryker_friendship_c),
    f!(0xFFA4_3760, stryker_friend_end),
    f!(0xFFA4_37B0, stryker_friend_end_b),
    f!(0xFFA4_3810, stryker_friend_obj),
    f!(0xFFA4_38D0, stryker_friend_obj_b),
    f!(0xFFA4_3920, stryker_friend_obj_c),
    f!(0xFFA4_3D20, stryker_friend_obj_d),
    f!(0xFFA4_3DD0, sindel_friendship),
    f!(0xFFA4_3E20, sindel_friendship_b),
    f!(0xFFA4_4020, sindel_friendship_c),
    f!(0xFFA4_4040, sindel_friendship_d),
    f!(0xFFA4_40D0, sindel_friendship_e),
    f!(0xFFA4_40F0, sindel_friend_obj),
    f!(0xFFA4_42E0, sindel_friend_obj_b),
    f!(0xFFA4_4320, sektor_friendship),
    f!(0xFFA4_4450, sektor_friendship_b),
    f!(0xFFA4_4470, sektor_friendship_c),
    f!(0xFFA4_4490, sektor_friend_obj),
    f!(0xFFA4_4650, sektor_friend_obj_b),
    f!(0xFFA4_46A0, sektor_friend_obj_c),
    f!(0xFFA4_4720, sektor_friend_obj_d),
    f!(0xFFA4_4750, cyrax_friendship),
    f!(0xFFA4_4840, kunglao_friendship),
    f!(0xFFA4_4A10, kunglao_friendship_b),
    f!(0xFFA4_4AE0, kunglao_friendship_c),
    f!(0xFFA4_4B50, kunglao_friendship_d),
    f!(0xFFA4_4BA0, kunglao_friendship_e),
    f!(0xFFA4_4C20, kunglao_friendship_f),
    f!(0xFFA4_4C40, kunglao_friend_sound),
    f!(0xFFA4_4C90, kunglao_friend_sound_b),
    f!(0xFFA4_4D40, kunglao_friend_sound_c),
    f!(0xFFA4_4D80, kunglao_friend_cross),
    f!(0xFFA4_5120, kunglao_friend_cross_b),
    f!(0xFFA4_5250, kunglao_friend_toss),
    f!(0xFFA4_5490, kabal_friendship),
    f!(0xFFA4_5580, sheeva_friendship),
    f!(0xFFA4_5650, sheeva_friendship_b),
    f!(0xFFA4_56D0, shang_friendship),
    f!(0xFFA4_57F0, shang_friendship_b),
    f!(0xFFA4_59B0, shang_friendship_c),
    f!(0xFFA4_5A20, shang_friendship_d),
    f!(0xFFA4_5A90, shang_friendship_e),
    f!(0xFFA4_5B60, shang_friendship_f),
    f!(0xFFA4_5BD0, shang_friend_piece),
    f!(0xFFA4_5CF0, shang_friend_piece_b),
    f!(0xFFA4_5D40, shang_friend_piece_c),
    f!(0xFFA4_5EA0, liukang_friendship),
    f!(0xFFA4_5F70, liukang_friendship_b),
    f!(0xFFA4_5FC0, liukang_friendship_c),
    f!(0xFFA4_5FE0, liukang_friendship_d),
    f!(0xFFA4_6030, liukang_friendship_e),
    f!(0xFFA4_6050, liukang_friendship_f),
    f!(0xFFA4_60A0, liukang_friendship_g),
    f!(0xFFA4_60C0, liukang_friend_obj),
    f!(0xFFA4_6290, liukang_friend_obj_b),
    f!(0xFFA4_62E0, liukang_friend_obj_c),
    f!(0xFFA4_6360, liukang_friend_obj_d),
    f!(0xFFA4_6390, smoke_friendship),
    f!(0xFFA4_6480, smoke_friendship_b),
    f!(0xFFA4_64D0, smoke_friendship_c),
    f!(0xFFA4_6540, smoke_friendship_d),
    f!(0xFFA4_6590, smoke_friendship_e),
    f!(0xFFA4_65B0, smoke_friendship_f),
    f!(0xFFA4_6650, smoke_friendship_g),
    f!(0xFFA4_B240, ascr_char_sound_a),
    f!(0xFFA4_E350, ascr_char_sound_a_b),
    f!(0xFFA4_E3E0, anim_play_3_ret),
    f!(0xFFA4_E400, anim_play_4_ret),
    f!(0xFFA4_E420, anim_play_5),
    f!(0xFFA4_E430, anim_play_5_b),
    f!(0xFFA4_E4C0, anim_play_5_c),
    f!(0xFFA6_2210, mode_select_normal),
    f!(0xFFA6_23B0, mode_cost_x8),
    f!(0xFFA6_23F0, mode_cost_x8_b),
    f!(0xFFA6_2480, mode_cost_x8_c),
    f!(0xFFA6_24F0, mode_cost_x8_d),
    f!(0xFFA6_2530, mode_cost_x8_e),
    f!(0xFFA6_2590, mode_cost_x8_f),
    f!(0xFFA6_2600, mode_cost_x8_g),
    f!(0xFFA6_26D0, mode_confirm_normal),
    f!(0xFFA6_3400, mode_cursor_move),
    f!(0xFFA6_39F0, credits_vs_start),
    f!(0xFFA6_5670, bracket_screen),
    f!(0xFFA6_5A30, bracket_screen_b),
    f!(0xFFA6_5AB0, bracket_screen_c),
    f!(0xFFA6_6080, bracket_screen_d),
    f!(0xFFA6_62D0, bracket_screen_e),
    f!(0xFFA6_6BF0, bracket_count_proc),
    f!(0xFFA6_6C50, bracket_count_proc_b),
    f!(0xFFA6_6C80, bracket_count_proc_c),
    f!(0xFFA6_6C90, bracket_count_step),
    f!(0xFFA6_6D30, bracket_count_step_b),
    f!(0xFFA6_75D0, mode_pick_tournament),
    f!(0xFFA6_77D0, mode_pick_tournament_b),
    f!(0xFFA6_7800, mode_pick_tournament_c),
    f!(0xFFA6_7830, mode_pick_tournament_d),
    f!(0xFFA6_79C0, mode_pick_tournament_e),
    f!(0xFFA6_7A30, mode_pick_tournament_f),
    f!(0xFFA6_9820, tournament_select),
    f!(0xFFA6_D880, tournament_pick),
    f!(0xFFAB_6C70, mileena_throw),
    f!(0xFFAB_6D10, mileena_throw_b),
    f!(0xFFAB_6D60, mileena_throw_c),
    f!(0xFFAB_6E00, mileena_throw_d),
    f!(0xFFAB_6EA0, mileena_throw_e),
    f!(0xFFAB_6F20, mileena_throw_f),
    f!(0xFFAB_7260, kabal_throw),
    f!(0xFFAB_7300, kabal_throw_b),
    f!(0xFFAB_73A0, kabal_throw_c),
    f!(0xFFAB_7440, kabal_throw_d),
    f!(0xFFAB_74C0, kabal_throw_e),
    f!(0xFFAB_9460, hsmoke_noob_throw),
    f!(0xFFAD_6B60, ermac_fat_a_victim),
    f!(0xFFAD_6C00, ermac_fat_a_victim_b),
    f!(0xFFAD_6C80, ermac_fat_a_victim_c),
    f!(0xFFAD_6CF0, ermac_fat_a_victim_d),
    f!(0xFFAD_6D10, ermac_fat_a_victim_e),
    f!(0xFFAD_6D90, ermac_fat_a_victim_f),
    f!(0xFFAD_6E00, ermac_fat_a_victim_g),
    f!(0xFFAD_6E20, ermac_fat_a_victim_h),
    f!(0xFFAD_6EA0, ermac_fat_a_victim_i),
    f!(0xFFAD_6F10, ermac_fat_a_victim_j),
    f!(0xFFAD_6F30, ermac_fat_a_victim_k),
    f!(0xFFAD_6FB0, ermac_fat_a_victim_l),
    f!(0xFFAD_7020, ermac_fat_a_victim_m),
    f!(0xFFAD_7040, ermac_fat_a_victim_n),
    f!(0xFFAD_7140, ermac_fat_a_victim_o),
    f!(0xFFAD_71A0, ermac_fat_a_slam),
    f!(0xFFAD_73D0, ermac_fat_a_slam_b),
    f!(0xFFAD_F840, bell_tower_fatality_cb),
    f!(0xFFAD_FA00, bell_tower_fatality_cb_b),
    f!(0xFFAD_FB00, bell_tower_fatality_cb_c),
    f!(0xFFAE_0470, bell_tower_fatality_cb_d),
    f!(0xFFAE_0B30, bell_tower_fatality_cb_e),
    f!(0xFFAE_0BF0, bell_tower_fatality_cb_f),
    f!(0xFFAE_0D10, bell_tower_fatality_cb_g),
    f!(0xFFAE_0E70, bell_tower_fatality_cb_h),
    f!(0xFFAE_0F30, bell_tower_fatality_cb_i),
    f!(0xFFAE_1080, bell_tower_fatality_cb_j),
    f!(0xFFAE_1130, bell_tower_fatality_cb_k),
    f!(0xFFAE_1300, bell_tower_fatality_cb_l),
    f!(0xFFAE_14A0, bell_tower_fatality_cb_m),
    f!(0xFFAE_1530, belltower_debris_obj),
    f!(0xFFAE_1640, obj_find_z_3e8),
    f!(0xFFAE_18C0, belltower_debris_c),
    f!(0xFFAE_1900, belltower_debris_b),
    f!(0xFFAE_1930, belltower_debris_b_b),
    f!(0xFFAE_1980, belltower_debris_a),
    f!(0xFFAE_19B0, belltower_debris_add),
    f!(0xFFAE_1B60, obj_chain_down_35a),
    f!(0xFFAE_1C10, shake_wait_proc),
    f!(0xFFAE_1C90, shake_wait_proc_b),
    f!(0xFFAE_1D40, bell_tower_fatality_shake),
    f!(0xFFAE_1D90, bell_tower_fatality_shake_b),
    f!(0xFFAE_1EE0, bell_tower_fatality_shake_c),
    f!(0xFFAE_1F40, bell_tower_fatality_shake_d),
    f!(0xFFAE_2360, unref_obj_at_a10_plus),
    f!(0xFFAE_2F30, pit3_fatality_sound22),
    f!(0xFFAE_2FE0, pit3_fatality_sound22_b),
    f!(0xFFAE_3020, pit3_fatality_sound23),
    f!(0xFFAE_30D0, pit3_fatality_sound23_b),
    f!(0xFFB0_EE30, blood_animality),
    f!(0xFFB0_EF00, blood_animality_b),
    f!(0xFFB0_F1B0, blood_animality_drop),
    f!(0xFFB0_F240, blood_maul),
    f!(0xFFB0_F4F0, blood_maul_drop),
    f!(0xFFB0_F580, blood_kano_animality),
    f!(0xFFB0_F6F0, blood_kano_animality_b),
    f!(0xFFB0_F720, blood_kano_anml_sounds),
    f!(0xFFB0_F800, blood_kano_anml_sounds_b),
    f!(0xFFB0_F8A0, blood_kano_anml_sounds_c),
    f!(0xFFB1_0400, blood_0a),
    f!(0xFFB1_04E0, blood_0a_b),
    f!(0xFFB1_0A00, blood_roundhouse),
    f!(0xFFB1_0CA0, blood_roundhouse_drop),
    f!(0xFFB1_0D10, blood_roundhouse_drop_b),
    f!(0xFFB1_0DF0, blood_roundhouse_drop_c),
    f!(0xFFB2_5420, cpu_air_punch_near),
    f!(0xFFB2_5580, cpu_air_punch_near_b),
    f!(0xFFB3_1FE0, cpu_move_3_17),
    f!(0xFFB3_7210, cpu_cond_special_or_far),
    f!(0xFFB3_72E0, cpu_cond_special_or_far_b),
    f!(0xFFB3_73B0, cpu_cond_special_or_far_c),
    f!(0xFFB3_7470, cpu_cond_special_or_far_d),
    f!(0xFFB3_74B0, cpu_cond_opp_50a_air),
    f!(0xFFB3_7580, cpu_cond_opp_50a_air_b),
    f!(0xFFB3_7640, cpu_cond_opp_50a_air_c),
    f!(0xFFB3_7680, cpu_cond_not_facing),
    f!(0xFFB3_A3C0, cpu_smoke_open),
    f!(0xFFB3_A4B0, cpu_smoke_open_b),
    f!(0xFFB3_C700, mileena_fat_b_parts),
    f!(0xFFB3_C970, mileena_fat_b_parts_b),
    f!(0xFFB3_C980, mileena_fat_b_part_fly),
    f!(0xFFB3_CBC0, mileena_fat_b_part_fly_b),
    f!(0xFFB3_CE00, mileena_fat_b_part_fly_c),
    f!(0xFFB3_CF80, mileena_fat_b_part_fly_d),
    f!(0xFFB3_D6C0, cyrax_fat_b_spray),
    f!(0xFFB3_D770, cyrax_fat_b_spray_b),
    f!(0xFFB3_DA40, subzero_fatality_b_fx),
    f!(0xFFB3_DAF0, subzero_fatality_b_fx_b),
    f!(0xFFB3_E160, sonya_fat_b_spray),
    f!(0xFFB3_E290, sonya_fat_b_spray_b),
    f!(0xFFB3_E720, misc_2b_sounds),
    f!(0xFFB3_E940, misc_2b_sounds_b),
    f!(0xFFB3_EA00, misc_2b_obj),
    f!(0xFFB3_EAA0, misc_2b_obj_b),
    f!(0xFFB3_ED30, misc_2b_obj_c),
    f!(0xFFB3_EE40, misc_2b_obj_d),
    f!(0xFFB3_EF50, misc_2b_obj_e),
    f!(0xFFB3_EF80, misc_2b_drop),
    f!(0xFFB3_EFF0, misc_2b_drop_b),
    f!(0xFFB3_F040, misc_2b_drop_c),
    f!(0xFFB3_F2B0, misc_2a_anim),
    f!(0xFFB3_F2F0, misc_2a_image),
    f!(0xFFB3_F420, misc_2a_image_b),
    f!(0xFFB3_F5D0, misc_2a_image_c),
    f!(0xFFB3_F600, sound_68_69_6a),
    f!(0xFFB3_F700, sound_68_69_6a_b),
    f!(0xFFB3_F800, sound_68_69_6a_c),
    f!(0xFFB4_07D0, shang_fat_a_pieces),
    f!(0xFFB4_0C20, kabal_fat_a_spray),
    f!(0xFFB4_0CD0, kabal_fat_a_spray_b),
    f!(0xFFB4_0E40, kabal_fat_a_spray_c),
    f!(0xFFB4_0E60, misc_25_rain),
    f!(0xFFB4_0EB0, misc_25_rain_b),
    f!(0xFFB4_1010, misc_25_rain_c),
    f!(0xFFB4_1050, misc_25_drops),
    f!(0xFFB4_10C0, misc_25_drops_b),
    f!(0xFFB4_1130, misc_25_drops_c),
    f!(0xFFB4_1200, misc_25_drop),
    f!(0xFFB4_1330, misc_25_spray),
    f!(0xFFB4_13E0, misc_25_spray_b),
    f!(0xFFB4_17A0, kunglao_fat_a_fx),
    f!(0xFFB4_1840, kunglao_fat_a_fx_b),
    f!(0xFFB4_1880, kunglao_fat_a_fx_proc),
    f!(0xFFB4_19D0, misc_24_pieces),
    f!(0xFFB4_1C10, kunglao_fat_a_spray),
    f!(0xFFB4_1CC0, kunglao_fat_a_spray_b),
    f!(0xFFB4_2060, cyrax_fatality_b_fx),
    f!(0xFFB4_21E0, cyrax_fatality_a_fx),
    f!(0xFFB4_2390, cyrax_fatality_a_fx_b),
    f!(0xFFB4_2450, cyrax_fatality_a_fx_c),
    f!(0xFFB4_25F0, cyrax_fatality_a_fx_d),
    f!(0xFFB4_2610, cyrax_fat_a_fx_low),
    f!(0xFFB4_2650, misc_20_pieces),
    f!(0xFFB4_2670, misc_20_pieces_b),
    f!(0xFFB4_2880, jax_fatality_b_fx),
    f!(0xFFB4_2B70, mercy_fx),
    f!(0xFFB4_2D00, mercy_fx_b),
    f!(0xFFB4_2EF0, mercy_fx_c),
    f!(0xFFB4_2F90, mercy_fx_d),
    f!(0xFFB4_3030, mercy_fx_e),
    f!(0xFFB4_30E0, mercy_fx_f),
    f!(0xFFB4_3170, mercy_fx_g),
    f!(0xFFB4_31D0, fx_11c_palette),
    f!(0xFFB4_34F0, mercy_fx_fade),
    f!(0xFFB4_3690, blood_pieces_spray),
    f!(0xFFB4_37A0, blood_pieces_spray_b),
    f!(0xFFB4_37C0, misc_shake_burst),
    f!(0xFFB4_38F0, misc_shake_burst_b),
    f!(0xFFB4_3940, misc_shake_burst_c),
    f!(0xFFB4_3990, misc_shake_burst_d),
    f!(0xFFB4_39E0, misc_shake_burst_e),
    f!(0xFFB4_3AB0, misc_shake_burst_f),
    f!(0xFFB4_3B00, misc_shake_burst_g),
    f!(0xFFB4_3B50, misc_shake_burst_h),
    f!(0xFFB4_3B80, piece_burst_one),
    f!(0xFFB4_3C70, piece_burst_one_b),
    f!(0xFFB4_3C80, misc_shake_burst_proc),
    f!(0xFFB4_3D30, misc_shake_burst_proc_b),
    f!(0xFFB4_40E0, misc_piece_random),
    f!(0xFFB4_41C0, misc_piece_random_b),
    f!(0xFFB4_43F0, misc_piece_random_c),
    f!(0xFFB4_44D0, misc_piece_random_d),
    f!(0xFFB4_46D0, misc_piece_random_e),
    f!(0xFFB4_4700, misc_image_95),
    f!(0xFFB4_4900, misc_image_95_b),
    f!(0xFFB4_49B0, misc_image_95_c),
    f!(0xFFB4_56D0, body_explode),
    f!(0xFFB4_5880, body_explode_b),
    f!(0xFFB4_58A0, body_explode_flash),
    f!(0xFFB4_5A50, body_explode_flash_b),
    f!(0xFFB4_5AA0, body_explode_flash_c),
    f!(0xFFB4_5B10, body_explode_flash_d),
    f!(0xFFB4_6730, body_explode_spawner),
    f!(0xFFB4_6860, body_explode_spawner_b),
    f!(0xFFB4_8B10, sektor_fatality_fx),
    f!(0xFFB4_92F0, sektor_fat_fx_piece_fwd),
    f!(0xFFB4_9390, sektor_fat_fx_piece),
    f!(0xFFB4_9430, sektor_fat_fx_piece_b),
    f!(0xFFB4_9660, sektor_fat_fx_piece_c),
    f!(0xFFB4_9730, sektor_fat_fx_piece_d),
    f!(0xFFB4_9860, sektor_fx_obj),
    f!(0xFFB4_FBA0, piece_fall_yvel),
    f!(0xFFB5_0C30, piece_land_slide),
    f!(0xFFB5_0DD0, piece_land_slide_b),
    f!(0xFFB5_4130, piece_proc),
    f!(0xFFB5_4370, piece_proc_b),
    f!(0xFFB6_2E40, text_style_b),
    f!(0xFFB6_2F10, bracket_text),
    f!(0xFFB6_A7B0, streak_qualifies),
    f!(0xFFB6_C6E0, text_draw_30000),
    f!(0xFFB9_8D60, credits_take_continue),
    f!(0xFFA0_4950, smoke_fatality_a),
    f!(0xFFA0_49C0, smoke_fatality_a_b),
    f!(0xFFA0_4A30, smoke_fatality_a_c),
    f!(0xFFA0_4CF0, smoke_fatality_a_d),
    f!(0xFFA0_4D80, smoke_fatality_a_e),
    f!(0xFFA0_4DF0, smoke_fatality_a_f),
    f!(0xFFA0_4EF0, smoke_fatality_a_g),
    f!(0xFFA0_53E0, smoke_fatality_a_h),
    f!(0xFFA0_54F0, smoke_fatality_a_i),
    f!(0xFFA0_5570, smoke_fatality_a_j),
    f!(0xFFA0_5680, smoke_fatality_a_k),
    f!(0xFFA0_56F0, smoke_fatality_a_l),
    f!(0xFFA0_57E0, smoke_fatality_a_m),
    f!(0xFF9F_ED90, reptile_fatality_a),
    f!(0xFF9F_EE00, reptile_fatality_a_b),
    f!(0xFF9F_EE70, reptile_fatality_a_c),
    f!(0xFF9F_EEE0, reptile_fatality_a_d),
    f!(0xFF9F_F0A0, reptile_fatality_a_e),
    f!(0xFF9F_F180, reptile_fatality_a_f),
    f!(0xFF9F_F280, reptile_fatality_a_g),
    f!(0xFF9F_F2D0, reptile_fatality_a_h),
    f!(0xFF9F_F360, reptile_fatality_a_i),
    f!(0xFF9F_F3F0, reptile_fatality_a_j),
    f!(0xFF9F_F440, reptile_fatality_a_k),
    f!(0xFF9F_BF40, mileena_fatality_a),
    f!(0xFF9F_BFB0, mileena_fatality_a_b),
    f!(0xFF9F_C0B0, mileena_fatality_a_c),
    f!(0xFF9F_C100, mileena_fatality_a_d),
    f!(0xFF9F_C250, mileena_fatality_a_e),
    f!(0xFF9F_C3A0, mileena_fatality_a_f),
    f!(0xFF9F_C3F0, mileena_fatality_a_g),
    f!(0xFF9F_C4D0, mileena_fatality_a_h),
    f!(0xFF9F_C520, mileena_fatality_a_i),
    f!(0xFFA0_2C80, kitana_fatality_b),
    f!(0xFFA0_2CF0, kitana_fatality_b_b),
    f!(0xFFA0_2DC0, kitana_fatality_b_c),
    f!(0xFFA0_3090, kitana_fatality_b_d),
    f!(0xFFA0_31F0, kitana_fatality_b_e),
    f!(0xFFA0_3240, kitana_fatality_b_f),
    f!(0xFF9F_D2E0, scorpion_fatality_b),
    f!(0xFF9F_D350, scorpion_fatality_b_b),
    f!(0xFF9F_D410, scorpion_fatality_b_c),
    f!(0xFF9F_D4C0, scorpion_fatality_b_d),
    f!(0xFF9F_D760, scorpion_fatality_b_e),
    f!(0xFF9F_D800, scorpion_fatality_b_f),
    f!(0xFFA3_1AE0, liukang_animality),
    f!(0xFFA3_1BB0, liukang_animality_b),
    f!(0xFFA3_1C00, liukang_animality_c),
    f!(0xFFA3_1C80, liukang_animality_d),
    f!(0xFFA3_1D90, liukang_animality_e),
    f!(0xFFA3_1E10, liukang_animality_f),
    f!(0xFFA3_1E60, liukang_animality_g),
    f!(0xFF9F_FD80, fat_anim_step_follow),
    f!(0xFF9F_FFF0, fat_anim_step_follow_b),
    f!(0xFFA3_EA40, animality_morph),
    f!(0xFFA3_EB10, animality_morph_b),
    f!(0xFFA3_EC00, animality_morph_c),
    f!(0xFFA3_ECD0, animality_morph_d),
    f!(0xFFA3_ED10, animality_morph_e),
    f!(0xFFA1_1D80, finisher_obj_palette),
    f!(0xFFA2_74C0, fatality_begin),
    f!(0xFFA2_75F0, fatality_begin_b),
    f!(0xFFA2_C8D0, move_animality),
    f!(0xFF90_8BF0, ascr_loop_twice),
    f!(0xFF9F_E3E0, fat_anim_48),
    f!(0xFF9B_95F0, ascr_nudge_28_d8),
    f!(0xFF89_A730, ascr_rate_6),
    f!(0xFFA4_18B0, friendship_none),
    f!(0xFF9F_8640, move_fatality_a),
    f!(0xFF9F_86D0, move_fatality_b),
    f!(0xFFA2_CE50, animality_none),
    f!(0xFF8F_60E0, ascr_char_sound),
    f!(0xFF8A_DC70, ascr_nop),
    f!(0xFF8A_DCA0, ascr_nop_2),
];

/// the tournament's game flow: clears the results, then per match the
pub fn tournament_proc(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.st_(0x0106_3100, 0, c.a[10]);
    c.st_(0x0106_3110, 0, c.a[10]);
    c.st_(0x0106_3120, 0, c.a[10]);
    c.st_(0x0106_3130, 0, c.a[10]);
    c.st_(0x0106_3140, 0, c.a[10]);
    c.st_(0x0106_3150, 0, c.a[10]);
    c.st_(0x0106_3160, 0, c.a[10]);
    tournament_proc_b(c);
}

pub fn tournament_proc_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_B330, 0xFFA6_5670);  // bracket_screen
}

/// seen after all 7 matches (P1's controls play the first slot)
pub fn tournament_first_wins(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[10]);
    c.a[11] = c.sll(c.a[11], 0x6);
    c.a[11] = c.add(c.a[11], 0xFF80_BE70);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.a[0] = c.ld(c.a[0], 0);
    super::jump_ptr(c, 0xFF80_BA30);
}

/// tournament_round_result case 1: the match's right-hand fighter won; the bracket's second entry goes on (tools/inputs/tournament_ko.txt: P1's fighter KOd at 4800 -> 5095)
pub fn tournament_second_wins(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[10]);
    c.a[11] = c.sll(c.a[11], 0x6);
    c.a[11] = c.add(c.a[11], 0xFF80_BE70);
    c.a[11] = c.add(c.a[11], 0x20);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.a[0] = c.ld(c.a[0], 0);
    tournament_second_wins_b(c);
}

pub fn tournament_second_wins_b(c: &mut Ctx) {
    c.a[2] = c.mov(c.a[10]);
    c.a[2] = c.sll(c.a[2], 0x4);
    c.a[1] = c.movi(0x0106_3100);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.st_(c.a[1], 0, c.a[0]);
    c.a[10] = c.add(c.a[10], 0x1);
    c.cmp(c.a[10], 0x7);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF80_B330);
    }
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    super::pstk_call(c, 0xFF80_BAF0, 0xFFA6_5670);  // bracket_screen
}

/// round_setup through the process stack (treasure_fight, FF80C730)
pub fn round_setup_pcall(c: &mut Ctx) {
    super::pstk_call(c, 0xFF80_C1D0, 0xFF80_D0A0);  // round_setup
}

pub fn round_setup_pcall_b(c: &mut Ctx) {
    if c.call(super::round::endurance_pair_next, 0xFF80_C260) {
        return;
    }
    if c.cc(Cc::Hs) {
        return round_setup_pcall_c320(c);
    }
    if super::call_ptr(c, 0xFF80_CBE0, 0xFF80_C290) {  // endurance_char_next
        return;
    }
    if c.cc(Cc::Mi) {
        return round_setup_pcall_c320(c);
    }
    super::pstk_call(c, 0xFF80_C2A0, 0xFF80_C780);  // endurance_partner_in
}

pub fn round_setup_pcall_c(c: &mut Ctx) {
    round_setup_pcall_b(c);
}

fn round_setup_pcall_c320(c: &mut Ctx) {
    if c.call(super::round::endurance_next, 0xFF80_C340) {
        return;
    }
    c.st_(c.a[13] + 0x100, 0, c.a[11]);
    super::pstk_call(c, 0xFF80_C360, 0xFF80_F120);  // round_outcome
}

pub fn round_setup_pcall_d(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A90, 0);
    c.a[1] = c.ld(0x0106_1640, 0);
    c.a[2] = c.movk(0x2);
    if c.call(super::obj::eq_either, 0xFF80_C470) {
        return;
    }
    if c.cc(Cc::Ne) {
        return round_setup_pcall_c5e0(c);
    }
    if c.call(super::round::match_win_count, 0xFF80_C4A0) {
        return;
    }
    if c.call(super::hud::match_wins_show, 0xFF80_C4D0) {
        return;
    }
    c.a[0] = c.ld(0x0105_F340, 0);
    c.a[1] = c.ld(0x0105_F330, 0);
    c.a[1] = c.add(c.a[1], c.a[0]);
    if c.cc(Cc::Eq) {
        return round_setup_pcall_c5e0(c);
    }
    super::pstk_call(c, 0xFF80_C550, 0xFF81_2810);  // finish_him_start
}

pub fn round_setup_pcall_e(c: &mut Ctx) {
    if c.call(super::round::round_end_by_health, 0xFF80_C5E0) {
        return;
    }
    round_setup_pcall_c5e0(c);
}

fn round_setup_pcall_c5e0(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2230, 0, c.a[0]);
    super::pstk_call(c, 0xFF80_C620, 0xFF99_CC00);  // round_result
}

pub fn round_setup_pcall_f(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A90, 0);
    c.a[1] = c.ld(0x0106_1640, 0);
    c.a[2] = c.movk(0x2);
    if c.call(super::obj::eq_either, 0xFF80_C730) {
        return;
    }
    if c.cc(Cc::Ne) {
        return round_setup_pcall(c);
    }
    c.a[11] = c.ld(c.a[13] + 0x100, 0);
    super::jump_ptr(c, 0xFF80_DF00);
}

/// (process entry set by mercy) fight_live 0, kode_battle_on 0, match wins, a side at 0 health gets
pub fn mercy_round(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2150, 0, c.a[0]);
    c.st_(0x0106_2230, 0, c.a[0]);
    c.a[10] = c.ld(0x0106_0A30, 0);
    c.a[0] = c.movi(0x0106_22F0);
    c.a[2] = c.ld(0x0106_0A60, 0);
    if c.cc(Cc::Ne) {
        return mercy_round_e0a0(c);
    }
    c.a[10] = c.ld(0x0106_15E0, 0);
    c.a[0] = c.movi(0x0106_2300);
    mercy_round_e0a0(c);
}

fn mercy_round_e0a0(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[0], 0);
    if c.cc(Cc::Eq) {
        return mercy_round_e0d0(c);
    }
    c.a[1] = c.sub(c.a[1], 0x1);
    mercy_round_e0d0(c);
}

fn mercy_round_e0d0(c: &mut Ctx) {
    c.st_(c.a[0], 0, c.a[1]);
    c.a[5] = c.movi(0x0106_0A60);
    c.a[6] = c.movi(0x0106_1640);
    if super::call_ptr(c, 0xFF80_E690, 0xFF80_E160) {  // mercy_health
        return;
    }
    c.a[5] = c.movi(0x0106_1610);
    c.a[6] = c.movi(0x0106_0A90);
    if super::call_ptr(c, 0xFF80_E690, 0xFF80_E1E0) {  // mercy_health
        return;
    }
    c.a[0] = c.ld(0x0105_F330, 0);
    c.cmp(c.a[0], 0x4);
    if c.cc(Cc::Hs) {
        return mercy_round_e250(c);
    }
    c.a[0] = c.movk(0x4);
    mercy_round_e250(c);
}

fn mercy_round_e250(c: &mut Ctx) {
    c.st_(0x0105_F330, 0, c.a[0]);
    if c.call(super::hud::wins_icons_show, 0xFF80_E2B0) {
        return;
    }
    if c.call(super::hud::hud_idle_side, 0xFF80_E2E0) {
        return;
    }
    if c.call(super::hud::match_wins_show, 0xFF80_E310) {
        return;
    }
    if c.call(super::hud::hud_show, 0xFF80_E340) {
        return;
    }
    c.a[0] = c.movi(0x1D);
    if c.call(super::combo::spawn_misc_proc, 0xFF80_E390) {
        return;
    }
    c.st_(c.a[0] + 0x80, 1, c.a[10]);
    c.a[0] = c.movi(0x7);
    c.st_(0x0106_0960, 0, c.a[0]);
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFF80_E450) {
        return;
    }
    mercy_round_b(c);
}

pub fn mercy_round_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A10, 1);
    c.a[7] = c.movi(0xFF80_E700);
    if c.call(super::process::process_set_entry, 0xFF80_E4E0) {
        return;
    }
    c.a[0] = c.ld(0x0106_15C0, 1);
    c.a[7] = c.movi(0xFF80_E700);
    if c.call(super::process::process_set_entry, 0xFF80_E570) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFF80_E5C0) {
        return;
    }
    mercy_round_c(c);
}

pub fn mercy_round_c(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_22A0, 0, c.a[0]);
    if c.call(super::human::proc_stack_reset, 0xFF80_E630) {
        return;
    }
    c.a[0] = c.movi(0xFF80_9D80);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    super::jump_ptr(c, 0xFF80_D840);  // fight_start
}

/// health *A5 == 0: it becomes 5 and wins *A6 = 1
pub fn mercy_health(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    if c.cc(Cc::Ne) {
        return;
    }
    c.a[0] = c.movk(0x5);
    c.st_(c.a[5], 0, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.st_(c.a[6], 0, c.a[0]);
}

/// mercy_round's process: combo_end, face_opponent, set_handler_p, wait_fight_start, then the fighter's idle (FF9CD3D0)
pub fn mercy_round_resume(c: &mut Ctx) {
    if c.call(super::combo::combo_end, 0xFF80_E730) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFF80_E760) {
        return;
    }
    if c.call(super::obj::set_handler_p, 0xFF80_E790) {
        return;
    }
    super::pstk_call(c, 0xFF80_E790, 0xFF9B_09B0);  // wait_fight_start
}

pub fn mercy_round_resume_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}

/// char_sound 1Ch
pub fn ascr_char_sound_1c(c: &mut Ctx) {
    c.a[0] = c.movi(0x1C);
    super::jump_ptr(c, 0xFFB5_A5F0);  // char_sound
}

/// char_sound 1Ah
pub fn ascr_char_sound_1a(c: &mut Ctx) {
    c.a[0] = c.movi(0x1A);
    super::jump_ptr(c, 0xFFB5_A5F0);  // char_sound
}

/// move_to_opponent, palette_temp FFDCD9F0
pub fn ascr_to_opp_palette(c: &mut Ctx) {
    if c.call(super::obj::move_to_opponent, 0xFF92_EB80) {
        return;
    }
    c.a[0] = c.movi(0xFFDC_D9F0);
    super::jump_ptr(c, 0xFFB0_4290);  // palette_temp
}

/// id 6: each frame step scroll_x_px toward A9 (the code camera_follow_proc shares)
pub fn camera_scroll_proc(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_D870, 1, c.a[0]);
    c.a[0] = c.ld(0x0105_F470, 0);
    c.a[0] = c.sll(c.a[0], 0x10);
    c.st_(0x0105_D890, 1, c.a[0]);
    camera_scroll_proc_b390(c);
}

fn camera_scroll_proc_b390(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    if super::call_ptr(c, 0xFF94_B440, 0xFF94_B3C0) {  // camera_scroll_step
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF94_B430) {
        return;
    }
    camera_scroll_proc_b(c);
}

pub fn camera_scroll_proc_b(c: &mut Ctx) {
    camera_scroll_proc_b390(c);
}

/// camera_scroll_proc: toward A9 (within 6 px: camera_speeds_clear)
pub fn camera_scroll_step(c: &mut Ctx) {
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.a[5] = c.movi(0xFF94_B110);
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.sub(c.a[3], c.a[1]);
    c.a[3] = c.abs(c.a[3]);
    c.cmp(c.a[3], 0x6);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF94_BA00);
    }
    c.cmp(c.a[9], c.a[1]);
    if c.cc(Cc::Gt) {
        return super::jump_ptr(c, 0xFF94_B7D0);
    }
    if c.cc(Cc::Lt) {
        return super::jump_ptr(c, 0xFF94_B8F0);
    }
    super::jump_ptr(c, 0xFF94_BA00);
}

/// id 6: scrolls until A8's x is within 6 of scroll_x_px + C7h (the view centre)
pub fn camera_follow_proc(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_D870, 1, c.a[0]);
    c.a[0] = c.ld(0x0105_F470, 0);
    c.a[0] = c.sll(c.a[0], 0x10);
    c.st_(0x0105_D890, 1, c.a[0]);
    camera_follow_proc_b5f0(c);
}

fn camera_follow_proc_b5f0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF94_B690, 0xFF94_B610) {  // camera_edge_speed
        return;
    }
    if c.call(super::camera::camera_y_track, 0xFF94_B630) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF94_B680) {
        return;
    }
    camera_follow_proc_b(c);
}

pub fn camera_follow_proc_b(c: &mut Ctx) {
    camera_follow_proc_b5f0(c);
}

/// camera_follow_proc: towards the followed x, stopping at world_left / world_right
pub fn camera_edge_speed(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.a[1] = c.add(c.a[1], 0xC7);
    c.a[5] = c.movi(0xFF94_B110);
    c.a[3] = c.mov(c.a[0]);
    c.a[3] = c.sub(c.a[3], c.a[1]);
    c.a[3] = c.abs(c.a[3]);
    c.cmp(c.a[3], 0x6);
    if c.cc(Cc::Lo) {
        return camera_edge_speed_d(c);
    }
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Gt) {
        return camera_edge_speed_b(c);
    }
    if c.cc(Cc::Lt) {
        return camera_edge_speed_c(c);
    }
    camera_edge_speed_d(c);
}

pub fn camera_edge_speed_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_F490, 0);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.a[1] = c.abs(c.a[1]);
    c.cmp(c.a[1], 0x6);
    if c.cc(Cc::Lo) {
        return camera_edge_speed_d(c);
    }
    c.b[0] = c.ld(0x0105_F4A0, 1);
    c.a[5] = c.movi(0xFF94_A4E0);
    camera_edge_speed_d(c);
}

pub fn camera_edge_speed_c(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_F480, 0);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.a[1] = c.abs(c.a[1]);
    c.cmp(c.a[1], 0x6);
    if c.cc(Cc::Lo) {
        return camera_edge_speed_d(c);
    }
    c.b[0] = c.ld(0x0105_F4A0, 1);
    c.a[5] = c.movi(0xFF94_A450);
    camera_edge_speed_d(c);
}

pub fn camera_edge_speed_d(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    if super::call_ptr(c, c.a[5], 0xFF94_BA20) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// The Pit 3 stage fatality (react_uppercut, stage 0Ah; seen: st_0A): becomes process 6's (the camera's) entry: screen_flash, two objects FFD7EF70, then 40h frames following A11's x (CALL A5: camera_speeds_clear / layers_right_2 / layers_left_2), view y with A11's yvel * 9/8 up to the ceiling spikes (shake_obj)
pub fn pit3_fatality_camera(c: &mut Ctx) {
    if c.call(super::camera::camera_speeds_clear, 0xFF94_BF20) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0105_D870, 1, c.a[0]);
    super::pstk_call(c, 0xFF94_BF60, 0xFFB5_3D80);  // screen_flash
}

pub fn pit3_fatality_camera_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD7_EF70);
    if c.call(super::create::obj_create_flag1, 0xFF94_C030) {
        return;
    }
    c.a[4] = c.movi(0x00FE_0000);
    if c.call(super::obj::obj_set_xy, 0xFF94_C090) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[9] = c.mov(c.a[8]);
    c.b[4] = c.movi(0x0105_DB90);
    if c.call(super::objlist::obj_insert_list, 0xFF94_C110) {
        return;
    }
    c.a[5] = c.movi(0xFFD7_EF70);
    if c.call(super::create::obj_create_flag1, 0xFF94_C170) {
        return;
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFF94_C1A0) {
        return;
    }
    let src = c.a[9] + 0xB0;
    let dst = c.a[8] + 0xB0;
    c.mvm(src, dst, 0);
    c.a[0] = c.ld(c.a[9] + 0x90, 0);
    c.a[1] = c.ld(c.a[9] + 0x120, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.mov(c.a[8]);
    c.b[4] = c.movi(0x0105_DB90);
    if c.call(super::objlist::obj_insert_list, 0xFF94_C2B0) {
        return;
    }
    c.a[0] = c.movi(0x0105_DBB0);
    c.a[5] = c.ld(0x0105_DA80, 0);
    if super::call_ptr(c, 0xFF94_CCB0, 0xFF94_C330) {  // objs_shift_back
        return;
    }
    c.a[0] = c.movi(0x0105_DB90);
    c.a[5] = c.ld(0x0105_DA60, 0);
    if super::call_ptr(c, 0xFF94_CCB0, 0xFF94_C3B0) {  // objs_shift_back
        return;
    }
    c.a[0] = c.movi(0x1);
    c.st_(0x0106_97A0, 1, c.a[0]);
    c.st_(0x0106_97C0, 1, c.a[0]);
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0x7);
    if c.call(super::process::process_find, 0xFF94_C4A0) {
        return;
    }
    c.a[1] = c.movk(0x1);
    c.st_(c.a[0] + 0x80, 1, c.a[1]);
    c.a[9] = c.clr();
    c.st_(c.a[13] + 0x230, 1, c.a[9]);
    c.a[10] = c.movi(0x40);
    pit3_fatality_camera_c520(c);
}

fn pit3_fatality_camera_c520(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF94_C570) {
        return;
    }
    pit3_fatality_camera_c(c);
}

pub fn pit3_fatality_camera_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[11] + 0x90, 0);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.a[1] = c.add(c.a[1], 0xC7);
    c.a[5] = c.movi(0xFF94_B110);
    c.a[3] = c.mov(c.a[0]);
    c.a[3] = c.sub(c.a[3], c.a[1]);
    c.a[3] = c.abs(c.a[3]);
    c.cmp(c.a[3], 0x6);
    if c.cc(Cc::Lo) {
        return pit3_fatality_camera_c6a0(c);
    }
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Hi) {
        return pit3_fatality_camera_caa0(c);
    }
    if c.cc(Cc::Lo) {
        return pit3_fatality_camera_cb90(c);
    }
    pit3_fatality_camera_c6a0(c);
}

fn pit3_fatality_camera_c6a0(c: &mut Ctx) {
    if super::call_ptr(c, c.a[5], 0xFF94_C6B0) {
        return;
    }
    c.a[10] = c.mov(c.a[10]);
    if c.cc(Cc::Eq) {
        return pit3_fatality_camera_c7c0(c);
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return pit3_fatality_camera_c520(c);
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0xFFFF_0000);
    c.a[0] = c.movi(0x0105_DBB0);
    if super::call_ptr(c, 0xFF94_CE00, 0xFF94_C770) {  // obj_chain_yvel
        return;
    }
    c.a[0] = c.movi(0x0105_DB90);
    if super::call_ptr(c, 0xFF94_CE00, 0xFF94_C7C0) {  // obj_chain_yvel
        return;
    }
    pit3_fatality_camera_c7c0(c);
}

fn pit3_fatality_camera_c7c0(c: &mut Ctx) {
    c.a[6] = c.ld(c.a[11] + 0x60, 1);
    c.a[0] = c.mov(c.a[6]);
    c.a[0] = c.sra(c.a[0], 0x3);
    c.a[6] = c.add(c.a[6], c.a[0]);
    c.st_(0x0105_D870, 1, c.a[6]);
    c.a[9] = c.ld(c.a[13] + 0x230, 1);
    if c.cc(Cc::Eq) {
        return pit3_fatality_camera_c520(c);
    }
    c.a[0] = c.ld(c.a[9] + 0xB0, 0);
    c.a[0] = c.sub(c.a[0], 0x9D);
    c.a[1] = c.ld(0x0105_D8A0, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Gt) {
        return pit3_fatality_camera_c520(c);
    }
    c.a[2] = c.clr();
    c.st_(0x0105_D870, 1, c.a[2]);
    c.st_(0x0105_D8A0, 0, c.a[0]);
    if c.call(super::camera::camera_speeds_clear, 0xFF94_C990) {
        return;
    }
    c.a[1] = c.clr();
    c.a[0] = c.movi(0x0105_DBB0);
    if super::call_ptr(c, 0xFF94_CE00, 0xFF94_C9F0) {  // obj_chain_yvel
        return;
    }
    c.a[0] = c.movi(0x0105_DB90);
    if super::call_ptr(c, 0xFF94_CE00, 0xFF94_CA40) {  // obj_chain_yvel
        return;
    }
    pit3_fatality_camera_ca40(c);
}

fn pit3_fatality_camera_ca40(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFF94_CA90) {
        return;
    }
    pit3_fatality_camera_d(c);
}

pub fn pit3_fatality_camera_d(c: &mut Ctx) {
    pit3_fatality_camera_ca40(c);
}

fn pit3_fatality_camera_caa0(c: &mut Ctx) {
    c.a[3] = c.ld(0x0105_F490, 0);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.cmp(c.a[1], c.a[3]);
    if c.cc(Cc::Ge) {
        return pit3_fatality_camera_cc80(c);
    }
    c.b[0] = c.ld(0x0105_F4A0, 1);
    c.a[5] = c.movi(0xFF94_9C90);
    pit3_fatality_camera_c6a0(c);
}

fn pit3_fatality_camera_cb90(c: &mut Ctx) {
    c.a[2] = c.ld(0x0105_F480, 0);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.cmp(c.a[1], c.a[2]);
    if c.cc(Cc::Le) {
        return pit3_fatality_camera_cc80(c);
    }
    c.b[0] = c.ld(0x0105_F4A0, 1);
    c.a[5] = c.movi(0xFF94_9C20);
    pit3_fatality_camera_c6a0(c);
}

fn pit3_fatality_camera_cc80(c: &mut Ctx) {
    if c.call(super::camera::camera_speeds_clear, 0xFF94_CCA0) {
        return;
    }
    pit3_fatality_camera_c6a0(c);
}

/// each object of the list at A0: xpos -= A5, ypos -= A6 (shake_y)
pub fn objs_shift_back(c: &mut Ctx) {
    c.a[6] = c.ld(0x0105_D8A0, 0);
    objs_shift_back_cce0(c);
}

fn objs_shift_back_cce0(c: &mut Ctx) {
    loop {
        c.a[8] = c.ld(c.a[0], 1);
        if c.cc(Cc::Eq) {
            return;
        }
        c.a[0] = c.ld(c.a[8] + 0x90, 0);
        c.a[0] = c.sub(c.a[0], c.a[5]);
        c.st_(c.a[8] + 0x90, 0, c.a[0]);
        c.a[0] = c.ld(c.a[8] + 0xB0, 0);
        c.a[0] = c.sub(c.a[0], c.a[6]);
        c.st_(c.a[8] + 0xB0, 0, c.a[0]);
        if c.call(super::obj::flags_set_1, 0xFF94_CDD0) {
            return;
        }
        c.a[0] = c.mov(c.a[8]);
        continue;
    }
}

pub fn objs_shift_back_b(_c: &mut Ctx) {
}

/// every object of the chain A0: yvel = A1
pub fn obj_chain_yvel(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(c.a[0], 1);
        if c.cc(Cc::Eq) {
            return super::jump_ptr(c, 0xFF94_CDF0);
        }
        c.st_(c.a[0] + 0x60, 1, c.a[1]);
        continue;
    }
}

/// (FFAE2360) xvel FF60h / FF00h by the room to the stage edges (70h) ...
pub fn obj_edge_xvel(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.ld(c.a[10] + 0x90, 0);
    if c.call(super::input::edge_distances, 0xFF95_4930) {
        return;
    }
    c.a[7] = c.movi(0xFFFF_FF60);
    c.cmp(c.a[5], 0x70);
    if c.cc(Cc::Lo) {
        return obj_edge_xvel_49f0(c);
    }
    c.a[7] = c.movi(0xFFFF_FF00);
    c.cmp(c.a[6], 0x70);
    if c.cc(Cc::Hi) {
        return obj_edge_xvel_49f0(c);
    }
    c.a[7] = c.movi(0xFFFF_FE80);
    obj_edge_xvel_49f0(c);
}

fn obj_edge_xvel_49f0(c: &mut Ctx) {
    c.a[9] = c.add(c.a[9], c.a[7]);
    c.a[11] = c.movk(0x3);
    obj_edge_xvel_4a10(c);
}

fn obj_edge_xvel_4a10(c: &mut Ctx) {
    loop {
        c.a[5] = c.movi(0xFFCE_4C20);
        if c.call(super::create::obj_create, 0xFF95_4A70) {
            return;
        }
        let src = c.a[13] + 0x200;
        let dst = c.a[8] + 0xB0;
        c.mvm(src, dst, 0);
        c.st_(c.a[8] + 0x90, 0, c.a[9]);
        c.a[9] = c.add(c.a[9], 0x80);
        if c.call(super::objlist::obj_insert_a8, 0xFF95_4B10) {
            return;
        }
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_4C60);
        if c.call(super::process::process_create, 0xFF95_4B90) {
            return;
        }
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            continue;
        }
        c.a[1] = c.clr();
        c.a[1] = c.not(c.a[1]);
        c.a[0] = c.movi(0x6);
        if c.call(super::process::process_find, 0xFF95_4C10) {
            return;
        }
        c.st_(c.a[0] + 0x230, 1, c.a[8]);
        c.mmfm_sp(&[8]);
        return;
    }
}

/// MOVI A7 at FF954B30 (CALLA  process_create DSJS   A11,loc_FF954A10)
pub fn obj_edge_xvel_proc(c: &mut Ctx) {
    c.a[9] = c.movi(0xFF95_4D20);
    c.a[0] = c.movk(0x1);
    super::pstk_call(c, 0xFF95_4CA0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn obj_edge_xvel_proc_b(c: &mut Ctx) {
    obj_edge_xvel_proc(c);
}

/// The Subway stage fatality (FFAE4270, stage 0; seen: st_00): the train's objects from list FF960120 (images FF960370, stage_obj_alloc) running over the victim ...
pub fn subway_fatality_train(c: &mut Ctx) {
    c.a[9] = c.clr();
    c.a[11] = c.movi(0xFF96_0120);
    subway_fatality_train_fb40(c);
}

fn subway_fatality_train_fb40(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[5] = c.ld(a, 0);
    if c.cc(Cc::Ne) {
        return subway_fatality_train_fb80(c);
    }
    c.a[11] = c.clr();
    subway_fatality_train_fe50(c);
}

fn subway_fatality_train_fb80(c: &mut Ctx) {
    c.a[5] = c.sub(c.a[5], 0x1);
    c.a[5] = c.sll(c.a[5], 0x5);
    c.a[5] = c.add(c.a[5], 0xFF96_0370);
    c.a[5] = c.ld(c.a[5], 1);
    if c.call(super::create::stage_obj_alloc, 0xFF95_FC10) {
        return;
    }
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[7] = c.ld(a, 0);
    c.a[9] = c.mov(c.a[9]);
    if c.cc(Cc::Ne) {
        return subway_fatality_train_fc80(c);
    }
    c.a[0] = c.ld(0x0105_DA20, 0);
    c.a[7] = c.add(c.a[7], c.a[0]);
    subway_fatality_train_fc80(c);
}

fn subway_fatality_train_fc80(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.cc(Cc::Eq) {
        return subway_fatality_train_fcd0(c);
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFF95_FCD0) {
        return;
    }
    subway_fatality_train_fcd0(c);
}

fn subway_fatality_train_fcd0(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[9]);
    if c.cc(Cc::Eq) {
        return subway_fatality_train_fd30(c);
    }
    c.a[0] = c.ld(c.a[9] + 0x90, 0);
    c.a[0] = c.sub(c.a[0], c.a[7]);
    c.a[7] = c.mov(c.a[0]);
    subway_fatality_train_fd30(c);
}

fn subway_fatality_train_fd30(c: &mut Ctx) {
    c.st_(c.a[8] + 0x90, 0, c.a[7]);
    c.a[0] = c.movi(0x2A);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.movi(0x0006_0000);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.a[0] = c.mov(c.a[8]);
    c.b[4] = c.movi(0x0105_DB50);
    if c.call(super::objlist::obj_insert_list, 0xFF95_FE50) {
        return;
    }
    subway_fatality_train_fe50(c);
}

fn subway_fatality_train_fe50(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF95_FEA0) {
        return;
    }
    subway_fatality_train_b(c);
}

pub fn subway_fatality_train_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_DB50, 1);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF96_9950);  // process_die
    }
    subway_fatality_train_ff00(c);
}

fn subway_fatality_train_ff00(c: &mut Ctx) {
    loop {
        c.a[2] = c.ld(c.a[0], 1);
        if c.cc(Cc::Eq) {
            return subway_fatality_train_ff50(c);
        }
        c.a[1] = c.mov(c.a[0]);
        c.a[0] = c.mov(c.a[2]);
        continue;
    }
}

fn subway_fatality_train_ff50(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF96_00B0, 0xFF95_FF70) {  // subway_rel_x
        return;
    }
    c.cmp(c.a[3], 0x18F);
    if c.cc(Cc::Lt) {
        return subway_fatality_train_0000(c);
    }
    c.a[4] = c.movi(0x0105_DB50);
    if c.call(super::objlist::obj_remove_list_a4, 0xFF96_0000) {
        return;
    }
    subway_fatality_train_0000(c);
}

fn subway_fatality_train_0000(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF96_00B0, 0xFF96_0030) {  // subway_rel_x
        return;
    }
    c.a[0] = c.mov(c.a[3]);
    c.cmp(c.a[0], 0xFFFF_FFF0);
    if c.cc(Cc::Lt) {
        return subway_fatality_train_fe50(c);
    }
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.mov(c.a[11]);
    if c.cc(Cc::Eq) {
        return subway_fatality_train_fe50(c);
    }
    subway_fatality_train_fb40(c);
}

/// A3 = A0 xpos - 105DA20 (the subway train's x)
pub fn subway_rel_x(c: &mut Ctx) {
    c.a[3] = c.ld(c.a[0] + 0x90, 0);
    c.a[4] = c.ld(0x0105_DA20, 0);
    c.a[3] = c.sub(c.a[3], c.a[4]);
}

/// (subway_trains_loop) random waits, then a train of objects
pub fn subway_train_proc(c: &mut Ctx) {
    c.a[2] = c.clr();
    c.cmp(c.a[10], c.a[8]);
    if c.cc(Cc::Ne) {
        return subway_train_proc_0700(c);
    }
    c.a[2] = c.mov(c.a[9]);
    subway_train_proc_0700(c);
}

fn subway_train_proc_0700(c: &mut Ctx) {
    c.st_(0x0105_DBF0, 1, c.a[2]);
    c.a[0] = c.movk(0x5);
    if super::call_ptr(c, 0xFF96_A630, 0xFF96_0770) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x2);
    c.st_(0x0105_DB90, 1, c.a[8]);
    if c.call(super::process::process_sleep, 0xFF96_07E0) {
        return;
    }
    subway_train_proc_b(c);
}

pub fn subway_train_proc_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF96_0800);
}

/// palette_get without the search for an already loaded copy: always a free slot of the first 23h
pub fn palette_get_new(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3, 4]);
    super::jump_ptr(c, 0xFF96_8B00);
}

/// process 119h brighten_proc with +A0h = A0, +C0h = A5, +80h = A10 (kano_fatality_a, sheeva_animality)
pub fn brighten_start(c: &mut Ctx) {
    c.a[6] = c.mov(c.a[0]);
    c.a[1] = c.movi(0x119);
    c.a[7] = c.movi(0xFF96_C9B0);
    if c.call(super::process::process_create, 0xFF96_C940) {
        return;
    }
    c.st_(c.a[0] + 0xA0, 1, c.a[6]);
    c.st_(c.a[0] + 0xC0, 0, c.a[5]);
    c.st_(c.a[0] + 0x80, 0, c.a[10]);
}

/// palette_add_step, pal_queue_add, a frame, then die
pub fn brighten_proc(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[9]);
    c.a[0] = c.srl(c.a[0], 0x8);
    c.a[9] = c.mov(c.a[0]);
    c.a[9] = c.sll(c.a[9], 0x8);
    c.a[0] = c.sll(c.a[0], 0x6);
    c.a[0] = c.add(c.a[0], 0x0105_BB30);
    c.a[1] = c.ld(c.a[0], 1);
    c.a[0] = c.mov(c.a[13]);
    c.a[0] = c.add(c.a[0], 0x100);
    if super::call_ptr(c, 0xFF96_CBA0, 0xFF96_CA90) {  // palette_add_step
        return;
    }
    c.a[1] = c.mov(c.a[9]);
    c.a[0] = c.mov(c.a[13]);
    c.a[0] = c.add(c.a[0], 0x100);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[2] = c.ld(a, 0);
    if c.call(super::palette::pal_queue_add, 0xFF96_CB10) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::process::process_sleep, 0xFF96_CB50) {
        return;
    }
    brighten_proc_b(c);
}

pub fn brighten_proc_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[11], 0);
    if c.cc(Cc::Pl) {
        return brighten_proc(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// palette colours + A11 per channel, capped at 1Fh (a brightening step)
pub fn palette_add_step(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9, 10, 11, 13]);
    c.a[11] = c.ld(c.a[11], 0);
    c.a[13] = c.mov(c.a[10]);
    c.a[9] = c.mov(c.a[4]);
    c.a[10] = c.mov(c.a[6]);
    let a = c.a[1];
    c.a[1] = c.a[1].wrapping_add(c.fsize(0));
    c.a[14] = c.ld(a, 0);
    c.st_(c.a[0], 0, c.a[14]);
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    palette_add_step_cc20(c);
}

fn palette_add_step_cc20(c: &mut Ctx) {
    let a = c.a[1];
    c.a[1] = c.a[1].wrapping_add(c.fsize(0));
    c.a[3] = c.ld(a, 0);
    c.a[5] = c.mov(c.a[3]);
    c.a[7] = c.mov(c.a[3]);
    c.a[3] = c.sll(c.a[3], 0x11);
    c.a[3] = c.srl(c.a[3], 0x1B);
    c.a[5] = c.sll(c.a[5], 0x16);
    c.a[5] = c.srl(c.a[5], 0x1B);
    c.a[7] = c.sll(c.a[7], 0x1B);
    c.a[7] = c.srl(c.a[7], 0x1B);
    c.a[3] = c.add(c.a[3], c.a[11]);
    c.cmp(c.a[3], 0x1F);
    if c.cc(Cc::Ls) {
        return palette_add_step_cd10(c);
    }
    c.a[3] = c.movi(0x1F);
    palette_add_step_cd10(c);
}

fn palette_add_step_cd10(c: &mut Ctx) {
    c.a[5] = c.sub(c.a[5], c.a[11]);
    if c.cc(Cc::Pl) {
        return palette_add_step_cd40(c);
    }
    c.a[5] = c.clr();
    palette_add_step_cd40(c);
}

fn palette_add_step_cd40(c: &mut Ctx) {
    c.a[7] = c.sub(c.a[7], c.a[11]);
    if c.cc(Cc::Pl) {
        return palette_add_step_cd70(c);
    }
    c.a[7] = c.clr();
    palette_add_step_cd70(c);
}

fn palette_add_step_cd70(c: &mut Ctx) {
    c.a[3] = c.sll(c.a[3], 0xA);
    c.a[5] = c.sll(c.a[5], 0x5);
    c.a[3] = c.or(c.a[3], c.a[5]);
    c.a[3] = c.or(c.a[3], c.a[7]);
    c.st_(c.a[0], 0, c.a[3]);
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[14] = c.a[14].wrapping_sub(1);
    if c.a[14] != 0 {
        return palette_add_step_cc20(c);
    }
    c.mmfm_sp(&[8, 9, 10, 11, 13]);
    c.a[11] = c.add(c.a[11], 0x10);
}

/// palette fader with step table FF96DBE0 (mercy_fx_fade)
pub fn palette_fade_c(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 6, 7, 8, 9, 11]);
    c.a[11] = c.movi(0xFF96_DBE0);
    super::jump_ptr(c, 0xFF96_D4C0);
}

/// "You have discovered the lost treasures of Shao Kahn" ("Tournament
pub fn treasures(c: &mut Ctx) {
    c.a[0] = c.movi(0x5);
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(0x2);
    // CALLA switch_inline: an inline table follows; the call does not come back here.
    c.push(0xFF96_FB60);
    return super::misc::switch_inline(c);
}

/// round_end 1: P1 is the player (p1_state 1), else P2
pub fn treasures_side(c: &mut Ctx) {
    c.a[1] = c.movi(0x1);
    c.a[2] = c.clr();
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return treasures_side_fc80(c);
    }
    c.a[2] = c.xor(c.a[2], c.a[1]);
    c.a[1] = c.xor(c.a[1], c.a[2]);
    c.a[2] = c.xor(c.a[2], c.a[1]);
    treasures_side_fc80(c);
}

fn treasures_side_fc80(c: &mut Ctx) {
    c.st_(0x0106_09A0, 0, c.a[1]);
    c.st_(0x0106_1550, 0, c.a[2]);
    super::jump_ptr(c, 0xFF96_FCE0);  // treasures_screen
}

/// (treasures' switch_inline on play_mode 0 / 1) screen_reset, title (text_style_c FF975370),
pub fn treasures_screen(c: &mut Ctx) {
    if c.call(super::misc::screen_reset, 0xFF96_FD10) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0105_D7E0, 0, c.a[0]);
    if c.call(super::obj::frame_task_off, 0xFF96_FD80) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFF96_FDD0) {
        return;
    }
    treasures_screen_b(c);
}

pub fn treasures_screen_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF97_5370);
    c.a[9] = c.movi(0x00D0_00C7);
    super::pstk_call(c, 0xFF96_FE30, 0xFFB6_2FE0);  // text_style_c
}

/// 4 "Random prize": random(0Bh)-1 into the 12 long table FF9713E0
pub fn treasure_random(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF97_1330) {
        return;
    }
    c.a[0] = c.movk(0xB);
    if super::call_ptr(c, 0xFF96_A630, 0xFF97_1370) {  // random
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFF97_13E0);
    c.a[0] = c.ld(c.a[0], 1);
    c.jump = Some(c.a[0]);
}

/// 5; A11 = the demo (FF9996D0), A8 = title, then demo_show
pub fn fatality_demo_1(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_96D0);
    c.a[8] = c.movi(0xFF97_3050);
    c.a[10] = c.movi(0xFF97_3A20);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

/// 6
pub fn fatality_demo_2(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_9BE0);
    c.a[8] = c.movi(0xFF97_3130);
    c.a[10] = c.movi(0xFF97_3A20);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

/// 7
pub fn fatality_demo_3(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_A050);
    c.a[8] = c.movi(0xFF97_3210);
    c.a[10] = c.movi(0xFF97_3A20);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

/// random prize only, like the five below (make treasures tr_12-18 run each: "FATALITY DEMONSTRATION FOUR" ...; session 81)
pub fn fatality_demo_4(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_A420);
    c.a[8] = c.movi(0xFF97_3300);
    c.a[10] = c.movi(0xFF97_3A20);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

pub fn fatality_demo_5(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_A930);
    c.a[8] = c.movi(0xFF97_33E0);
    c.a[10] = c.movi(0xFF97_3A20);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

pub fn fatality_demo_6(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_ADA0);
    c.a[8] = c.movi(0xFF97_34C0);
    c.a[10] = c.movi(0xFF97_3A20);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

pub fn animality_demo_1(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_B170);
    c.a[8] = c.movi(0xFF97_35A0);
    c.a[10] = c.movi(0xFF97_3CC0);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

pub fn animality_demo_2(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_B680);
    c.a[8] = c.movi(0xFF97_3680);
    c.a[10] = c.movi(0xFF97_3CC0);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

pub fn animality_demo_3(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_BAF0);
    c.a[8] = c.movi(0xFF97_3760);
    c.a[10] = c.movi(0xFF97_3CC0);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

/// unreachable: random prize stops one entry short. Works when entered (make treasures tr_18): "BABALITY DEMONSTRATION ONE / YOUR REWARD IS THE OPPORTUNITY TO WITNESS THE CHILD IN ALL OF US.", Kano and Sonya as babies
pub fn babality_demo(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_BE20);
    c.a[8] = c.movi(0xFF97_3850);
    c.a[10] = c.movi(0xFF97_3F50);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

pub fn friendship_demo(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_C510);
    c.a[8] = c.movi(0xFF97_3930);
    c.a[10] = c.movi(0xFF97_4170);
    super::jump_ptr(c, 0xFF97_2230);  // demo_show
}

/// 0Bh "Supreme demonstration": demo_play of 11 demos in a row; also the
pub fn supreme_demo(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF97_2F90);
    c.a[10] = c.movi(0xFF97_3040);
    if c.call(super::hud::screen_reset_hud, 0xFF97_1D40) {
        return;
    }
    c.a[9] = c.movi(0x0030_00C8);
    c.a[11] = c.movi(0x17);
    super::pstk_call(c, 0xFF97_1D90, 0xFF97_2AC0);  // demo_title
}

pub fn supreme_demo_b(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_96D0);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_1E60) {  // demo_play
        return;
    }
    supreme_demo_c(c);
}

pub fn supreme_demo_c(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_9BE0);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_1EC0) {  // demo_play
        return;
    }
    supreme_demo_d(c);
}

pub fn supreme_demo_d(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_A050);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_1F20) {  // demo_play
        return;
    }
    supreme_demo_e(c);
}

pub fn supreme_demo_e(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_A420);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_1F80) {  // demo_play
        return;
    }
    supreme_demo_f(c);
}

pub fn supreme_demo_f(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_A930);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_1FE0) {  // demo_play
        return;
    }
    supreme_demo_g(c);
}

pub fn supreme_demo_g(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_ADA0);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_2040) {  // demo_play
        return;
    }
    c.a[11] = c.movi(0xFF99_B170);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_20A0) {  // demo_play
        return;
    }
    c.a[11] = c.movi(0xFF99_B680);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_2100) {  // demo_play
        return;
    }
    c.a[11] = c.movi(0xFF99_BAF0);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_2160) {  // demo_play
        return;
    }
    c.a[11] = c.movi(0xFF99_C510);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_21C0) {  // demo_play
        return;
    }
    c.a[11] = c.movi(0xFF99_BE20);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF97_2220) {  // demo_play
        return;
    }
    super::jump_ptr(c, 0xFF97_29A0);  // treasure_done
}

/// 1 "Rellim Ohcanep": 80h frames, then hidden_realm (the shooter)
pub fn treasure_ohcanep(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    if c.call(super::process::process_sleep, 0xFF97_23E0) {
        return;
    }
    treasure_ohcanep_b(c);
}

pub fn treasure_ohcanep_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF97_23E0, 0xFFAC_CDA0);  // hidden_realm
}

pub fn treasure_ohcanep_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF97_29A0);  // treasure_done
}

/// 0Ah "Mega endurance kombat": list FF972F30, cpu_skill 6
pub fn endurance_mega(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[0] = c.movi(0xFF97_2F30);
    if super::call_ptr(c, 0xFF97_4AF0, 0xFF97_24C0) {  // endurance_set
        return;
    }
    if c.call(super::round::endurance_next, 0xFF97_24F0) {
        return;
    }
    super::jump_ptr(c, 0xFF97_2640);
}

/// 9 "MK2 classic endurance kombat": list FF972F70, cpu_skill 9
pub fn endurance_mk2(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[0] = c.movi(0xFF97_2F70);
    if super::call_ptr(c, 0xFF97_4AF0, 0xFF97_2560) {  // endurance_set
        return;
    }
    if c.call(super::round::endurance_next, 0xFF97_2590) {
        return;
    }
    super::jump_ptr(c, 0xFF97_2660);
}

/// 8 "Noob Saibot / Ermac endurance": list FF972F50, cpu_skill 9
pub fn endurance_noob_ermac(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[0] = c.movi(0xFF97_2F50);
    if super::call_ptr(c, 0xFF97_4AF0, 0xFF97_2600) {  // endurance_set
        return;
    }
    if c.call(super::round::endurance_next, 0xFF97_2630) {
        return;
    }
    endurance_noob_ermac_c(c);
}

pub fn endurance_noob_ermac_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    super::jump_ptr(c, 0xFF97_2670);  // treasure_fight
}

pub fn endurance_noob_ermac_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    super::jump_ptr(c, 0xFF97_2670);  // treasure_fight
}

/// 3 "Battle with Noob Saibot": char 17h
pub fn treasure_noob(c: &mut Ctx) {
    c.a[7] = c.movk(0x17);
    super::jump_ptr(c, 0xFF97_2820);
}

/// 2 "Battle with Ermac": the opponent's char = 14h, then battle_fight
pub fn treasure_ermac(c: &mut Ctx) {
    c.a[7] = c.movk(0x14);
    treasure_ermac_b(c);
}

pub fn treasure_ermac_b(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[7]);
    super::pstk_call(c, 0xFF97_2830, 0xFF97_2A00);  // battle_title
}

pub fn treasure_ermac_c(c: &mut Ctx) {
    c.a[7] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[1] = c.movi(0x0106_15E0);
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return treasure_ermac_2980(c);
    }
    c.a[1] = c.movi(0x0106_0A30);
    treasure_ermac_2980(c);
}

fn treasure_ermac_2980(c: &mut Ctx) {
    c.st_(c.a[1], 0, c.a[7]);
    super::jump_ptr(c, 0xFF97_2660);
}

/// their title text (FF9742E0) before the fight
pub fn battle_title(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF97_2A30) {
        return;
    }
    c.a[10] = c.movi(0xFF97_42E0);
    c.a[9] = c.movi(0x0050_00C8);
    c.a[8] = c.clr();
    c.a[11] = c.movi(0x17);
    super::jump_ptr(c, 0xFF97_2AC0);  // demo_title
}

/// A8/A10 = text lines of a title card
pub fn demo_title(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[8]);
    if c.cc(Cc::Eq) {
        return demo_title_2bc0(c);
    }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[8]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[9]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[10]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[11]); c.wl(a, v); }
    super::pstk_call(c, 0xFF97_2B00, 0xFFB6_2FE0);  // text_style_c
}

pub fn demo_title_b(c: &mut Ctx) {
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[9] = c.add(c.a[9], 0x0020_0000);
    demo_title_2bc0(c);
}

fn demo_title_2bc0(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[11]);
    c.a[8] = c.mov(c.a[10]);
    super::pstk_call(c, 0xFF97_2BE0, 0xFFB6_2FE0);  // text_style_c
}

pub fn demo_title_c(c: &mut Ctx) {
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    if c.call(super::bg::stage_bg_load, 0xFF97_2CA0) {
        return;
    }
    c.a[3] = c.movi(0x35);
    if c.call(super::boot::sound_send, 0xFF97_2CF0) {
        return;
    }
    c.a[0] = c.movi(0xC0);
    if c.call(super::process::process_sleep, 0xFF97_2D40) {
        return;
    }
    demo_title_d(c);
}

pub fn demo_title_d(c: &mut Ctx) {
    c.a[10] = c.movi(0x20);
    super::pstk_call(c, 0xFF97_2D60, 0xFF96_BB30);  // fade_out_wait
}

pub fn demo_title_e(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF97_2E00) {
        return;
    }
    super::pstk_ret(c, 0xFF97_2E20);
}

/// (was design_team_stance) babality_demo's victim script (FF99BE70 in its demo data): fighter_stance, 20h frames of anim_tick, then JA babality_victim (ran in make treasures tr_18)
pub fn babality_demo_victim(c: &mut Ctx) {
    if c.call(super::input::fighter_stance, 0xFF97_2E60) {
        return;
    }
    c.a[10] = c.movk(0x20);
    babality_demo_victim_2e70(c);
}

fn babality_demo_victim_2e70(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF97_2EC0) {
        return;
    }
    babality_demo_victim_b(c);
}

pub fn babality_demo_victim_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFF97_2EF0) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return babality_demo_victim_2e70(c);
    }
    super::jump_ptr(c, 0xFFAC_1840);  // babality_victim
}

/// A0 = fighter list (10622B0), A1 = its index (10622D0)
pub fn endurance_set(c: &mut Ctx) {
    c.st_(0x0106_22B0, 1, c.a[0]);
    c.st_(0x0106_22D0, 0, c.a[1]);
}

/// object FFD5D610 at y 59h, z 1
pub fn treasures_banner_obj(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD5_D610);
    if c.call(super::create::obj_create_flag1, 0xFF97_4F70) {
        return;
    }
    c.a[0] = c.movi(0x1);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.a[4] = c.movi(0x59);
    c.st_(c.a[8] + 0xB0, 0, c.a[4]);
    if c.call(super::objlist::obj_insert_a8, 0xFF97_5020) {
        return;
    }
}

/// process 29h's +80h = 0 (the box blink)
pub fn treasure_blink_stop(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0x29);
    if c.call(super::process::process_find, 0xFF97_50A0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF97_08D0);
    }
    c.a[2] = c.clr();
    c.st_(c.a[0] + 0x80, 1, c.a[2]);
}

/// "Ultimate MK3 cast of characters": actors and fighters walk on
pub fn cast_of_characters(c: &mut Ctx) {
    if c.call(super::obj::frame_task_on, 0xFF99_2E90) {
        return;
    }
    if c.call(super::misc::screen_reset, 0xFF99_2EC0) {
        return;
    }
    if c.call(super::hud::hud_hide, 0xFF99_2EF0) {
        return;
    }
    c.a[3] = c.movi(0x28);
    if c.call(super::boot::sound_send, 0xFF99_2F40) {
        return;
    }
    c.a[11] = c.movk(0x10);
    if c.call(super::bg::stage_bg_load, 0xFF99_2F80) {
        return;
    }
    c.a[8] = c.movi(0xFF99_2D40);
    c.a[9] = c.movi(0x0030_00C8);
    super::pstk_call(c, 0xFF99_2FE0, 0xFFB6_2D70);  // text_style_a
}

pub fn cast_of_characters_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x70);
    if c.call(super::process::process_sleep, 0xFF99_30A0) {
        return;
    }
    cast_of_characters_c(c);
}

pub fn cast_of_characters_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x801);
    if c.call(super::misc::obj_kill_id, 0xFF99_30F0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFF99_3140) {
        return;
    }
    cast_of_characters_d(c);
}

pub fn cast_of_characters_d(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF99_3820);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    cast_of_characters_e(c);
}

pub fn cast_of_characters_e(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[9] = c.ld(a, 1);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[11]);
    super::pstk_call(c, 0xFF99_31A0, 0xFFB6_2FE0);  // text_style_c
}

/// cast_of_characters: a fighter (not Kahn) turns to the nearer edge and walks off at 8.0
pub fn cast_walk_off(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0x19);
    if c.cc(Cc::Eq) {
        return cast_walk_off_5950(c);
    }
    if c.call(super::obj::delete_attached_obj, 0xFF99_55A0) {
        return;
    }
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Ne) {
        return cast_walk_off_5610(c);
    }
    if c.call(super::obj::obj_flip_x, 0xFF99_5610) {
        return;
    }
    cast_walk_off_5610(c);
}

fn cast_walk_off_5610(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFF8_0000);
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.a[1] = c.add(c.a[1], 0xC7);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Lo) {
        return cast_walk_off_5710(c);
    }
    if c.call(super::obj::obj_flip_x, 0xFF99_5700) {
        return;
    }
    c.a[11] = c.neg(c.a[11]);
    cast_walk_off_5710(c);
}

fn cast_walk_off_5710(c: &mut Ctx) {
    c.a[9] = c.movi(0x46);
    if c.call(super::obj::char_anim, 0xFF99_5760) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFF99_57A0) {
        return;
    }
    c.a[10] = c.movi(0x40);
    cast_walk_off_57c0(c);
}

fn cast_walk_off_57c0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF99_5810) {
        return;
    }
    cast_walk_off_b(c);
}

pub fn cast_walk_off_b(c: &mut Ctx) {
    c.st_(c.a[8] + 0x40, 1, c.a[11]);
    if c.call(super::anim::anim_tick, 0xFF99_5860) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cast_walk_off_57c0(c);
    }
    if c.call(super::obj::obj_stop, 0xFF99_58A0) {
        return;
    }
    cast_walk_off_58a0(c);
}

fn cast_walk_off_58a0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    if c.call(super::process::process_kill, 0xFF99_58F0) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFF99_5920) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

fn cast_walk_off_5950(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFF99_5980) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x20);
    if c.call(super::obj::obj_nudge, 0xFF99_59E0) {
        return;
    }
    c.a[0] = c.movi(0x1E);
    if c.call(super::combo::spawn_misc_proc, 0xFF99_5A30) {
        return;
    }
    c.a[0] = c.movi(0x81);
    if c.call(super::sound::sound_call, 0xFF99_5A80) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF99_5AD0) {
        return;
    }
    cast_walk_off_c(c);
}

pub fn cast_walk_off_c(c: &mut Ctx) {
    cast_walk_off_58a0(c);
}

/// the graveyard pages of credits (executive producers, testers ...)
pub fn credits_pages(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFF99_5B10) {
        return;
    }
    if c.call(super::hud::screen_reset_hud, 0xFF99_5B40) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFF99_5B90) {
        return;
    }
    credits_pages_b(c);
}

pub fn credits_pages_b(c: &mut Ctx) {
    c.a[11] = c.movk(0x9);
    if c.call(super::bg::stage_bg_load, 0xFF99_5BD0) {
        return;
    }
    c.a[9] = c.movi(0x00FF_00C8);
    c.a[11] = c.movi(0xFF99_63F0);
    c.a[10] = c.movi(0xFFB6_2FE0);
    super::pstk_call(c, 0xFF99_5C60, 0xFF99_5D90);  // credits_page_show
}

pub fn credits_pages_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xC0);
    if c.call(super::process::process_sleep, 0xFF99_5D20) {
        return;
    }
    credits_pages_d(c);
}

pub fn credits_pages_d(c: &mut Ctx) {
    if c.call(super::misc::process_kill_transient, 0xFF99_5D50) {
        return;
    }
    c.a[10] = c.movk(0xA);
    super::jump_ptr(c, 0xFF96_BC30);  // screen_fade_out
}

/// process 100h, text_page_show, wait
pub fn credits_page_show(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF99_6270);
    if c.call(super::process::process_create, 0xFF99_5E10) {
        return;
    }
    credits_page_show_b(c);
}

pub fn credits_page_show_b(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.cmp(c.a[0], 0xFFFF_FFFF);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF99_5FB0);
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF99_5F60);
    }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[9]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[10]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[11]); c.wl(a, v); }
    c.a[8] = c.mov(c.a[0]);
    c.a[0] = c.movi(0xFF99_5EF0);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    c.jump = Some(c.a[10]);
}

/// credits_page_show item: text_page_show, then sleep the page's time
pub fn credits_page_next(c: &mut Ctx) {
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[2] = c.movi(0xFFFF_0000);
    if super::call_ptr(c, 0xFF99_5FE0, 0xFF99_5F60) {  // text_page_show
        return;
    }
    credits_page_next_b(c);
}

pub fn credits_page_next_b(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.call(super::process::process_sleep, 0xFF99_5FA0) {
        return;
    }
    credits_page_next_c(c);
}

pub fn credits_page_next_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF99_5E10);
}

pub fn credits_page_next_d(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF99_5FD0);
}

/// freeze, objects of obj_list1 moved to obj_list0 at z 64h (ending_pages, credits)
pub fn text_page_show(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2170, 0, c.a[0]);
    c.a[0] = c.ld(0x0105_DC30, 1);
    if c.cc(Cc::Eq) {
        return text_page_show_6220(c);
    }
    c.a[3] = c.mov(c.a[0]);
    c.a[1] = c.clr();
    c.st_(0x0105_DC30, 1, c.a[1]);
    text_page_show_60b0(c);
}

fn text_page_show_60b0(c: &mut Ctx) {
    loop {
        c.st_(c.a[0] + 0x60, 1, c.a[2]);
        c.a[4] = c.movi(0x64);
        c.st_(c.a[0] + 0xD0, 0, c.a[4]);
        c.a[0] = c.ld(c.a[0], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[4] = c.ld(0x0105_DC10, 1);
        if c.cc(Cc::Eq) {
            return text_page_show_61f0(c);
        }
        return text_page_show_6180(c);
    }
}

fn text_page_show_6180(c: &mut Ctx) {
    loop {
        c.a[5] = c.mov(c.a[4]);
        c.a[4] = c.ld(c.a[4], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.st_(c.a[5], 1, c.a[3]);
        return text_page_show_6220(c);
    }
}

fn text_page_show_61f0(c: &mut Ctx) {
    c.st_(0x0105_DC10, 1, c.a[3]);
    text_page_show_6220(c);
}

fn text_page_show_6220(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2170, 0, c.a[0]);
}

/// (ending) every 8 frames until obj_list0 is empty ...
pub fn ending_wait_objs(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF99_62C0) {
        return;
    }
    ending_wait_objs_b(c);
}

pub fn ending_wait_objs_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_DC10, 1);
    if c.cc(Cc::Eq) {
        return ending_wait_objs(c);
    }
    ending_wait_objs_6300(c);
}

fn ending_wait_objs_6300(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[0], 1);
    c.a[1] = c.ld(c.a[0] + 0xB0, 0);
    c.a[1] = c.sll(c.a[1], 0x10);
    c.a[1] = c.sra(c.a[1], 0x10);
    c.cmp(c.a[1], 0xFFFF_FFF4);
    if c.cc(Cc::Gt) {
        return ending_wait_objs_63c0(c);
    }
    if c.call(super::obj::obj_delete, 0xFF99_63C0) {
        return;
    }
    ending_wait_objs_63c0(c);
}

fn ending_wait_objs_63c0(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[2]);
    if c.cc(Cc::Ne) {
        return ending_wait_objs_6300(c);
    }
    ending_wait_objs(c);
}

/// "Ultimate MK3 design team" photos and names
pub fn design_team(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFF99_7EF0) {
        return;
    }
    if c.call(super::hud::screen_reset_hud, 0xFF99_7F20) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFF99_7F70) {
        return;
    }
    design_team_b(c);
}

pub fn design_team_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF96_27E0);
    c.st_(0x0105_D830, 1, c.a[0]);
    c.a[8] = c.movi(0xFF99_90F0);
    c.a[9] = c.movi(0x0018_00C8);
    super::pstk_call(c, 0xFF99_8030, 0xFFB6_2FE0);  // text_style_c
}

pub fn design_team_c(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_DC30, 1);
    c.a[1] = c.movi(0x100);
    design_team_80f0(c);
}

fn design_team_80f0(c: &mut Ctx) {
    loop {
        c.st_(c.a[0] + 0x1C0, 0, c.a[1]);
        c.a[0] = c.ld(c.a[0], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[0] = c.movi(0x30);
        if c.call(super::process::process_sleep, 0xFF99_8180) {
            return;
        }
        return design_team_d(c);
    }
}

pub fn design_team_d(c: &mut Ctx) {
    c.a[10] = c.movk(0xA);
    c.a[11] = c.movi(0xFF99_8C50);
    design_team_81c0(c);
}

fn design_team_81c0(c: &mut Ctx) {
    super::pstk_call(c, 0xFF99_81C0, 0xFF99_8B40);  // design_team_text
}

pub fn design_team_e(c: &mut Ctx) {
    super::pstk_call(c, 0xFF99_8230, 0xFF99_8B40);  // design_team_text
}

pub fn design_team_f(c: &mut Ctx) {
    loop {
        let a = c.a[11];
        c.a[11] = c.a[11].wrapping_add(c.fsize(1));
        c.a[5] = c.ld(a, 1);
        if c.call(super::create::obj_create_flag1, 0xFF99_82E0) {
            return;
        }
        c.a[10] = c.sub(c.a[10], 0x1);
        c.st_(c.a[8] + 0xD0, 0, c.a[10]);
        if c.call(super::objlist::obj_insert_a8, 0xFF99_8340) {
            return;
        }
        let a = c.a[11];
        c.a[11] = c.a[11].wrapping_add(c.fsize(1));
        c.a[4] = c.ld(a, 1);
        if c.call(super::obj::obj_set_xy, 0xFF99_8380) {
            return;
        }
        c.a[0] = c.mov(c.a[8]);
        if c.call(super::obj::obj_palette_release, 0xFF99_83C0) {
            return;
        }
        c.a[0] = c.movi(0xFFDB_3FA0);
        if super::call_ptr(c, 0xFF96_8A00, 0xFF99_8420) {  // palette_get_new
            return;
        }
        c.st_(c.a[8] + 0x140, 0, c.a[0]);
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[11]);
        c.a[9] = c.ld(c.a[8] + 0x140, 0);
        c.a[0] = c.mov(c.a[9]);
        c.a[0] = c.and(c.a[0], 0xFF);
        c.a[0] = c.sll(c.a[0], 0x6);
        c.a[0] = c.add(c.a[0], 0x0105_BB30);
        c.a[8] = c.ld(c.a[0], 1);
        c.a[11] = c.movi(0xFF99_8A10);
        c.a[1] = c.movi(0x101);
        c.a[7] = c.movi(0xFF96_D700);
        if c.call(super::process::process_create, 0xFF99_85C0) {
            return;
        }
        c.mmfm_sp(&[11]);
        c.a[0] = c.ld(c.a[11], 1);
        c.cmp(c.a[0], 0xFFFF_FFFF);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[0] = c.ld(c.a[11] + 0x20, 1);
        c.cmp(c.a[0], 0xFFFF_FFFE);
        if c.cc(Cc::Eq) {
            return design_team_87f0(c);
        }
        c.a[11] = c.add(c.a[11], 0x20);
        c.a[0] = c.movi(0x8E);
        c.cmp(c.a[11], 0xFF99_8EF0);
        if c.cc(Cc::Ne) {
            return design_team_8710(c);
        }
        c.a[0] = c.movi(0x1B);
        return design_team_8710(c);
    }
}

fn design_team_8710(c: &mut Ctx) {
    if c.call(super::sound::sound_call, 0xFF99_8740) {
        return;
    }
    c.a[0] = c.movi(0xC0);
    if c.call(super::process::process_sleep, 0xFF99_8790) {
        return;
    }
    design_team_g(c);
}

pub fn design_team_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x801);
    if c.call(super::misc::obj_kill_id, 0xFF99_87E0) {
        return;
    }
    design_team_81c0(c);
}

fn design_team_87f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x8E);
    if c.call(super::sound::sound_call, 0xFF99_8840) {
        return;
    }
    c.a[0] = c.movi(0xC0);
    if c.call(super::process::process_sleep, 0xFF99_8890) {
        return;
    }
    design_team_h(c);
}

pub fn design_team_h(c: &mut Ctx) {
    c.a[0] = c.movi(0x801);
    if c.call(super::misc::obj_kill_id, 0xFF99_88E0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFF99_8930) {
        return;
    }
    design_team_i(c);
}

pub fn design_team_i(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF99_8960) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFF99_8990) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF99_89E0) {
        return;
    }
    design_team_j(c);
}

pub fn design_team_j(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF99_8A00);
}

/// (loop) text_style_c for each (string, x/y) pair at A11 until 0
pub fn design_team_text(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return design_team_text_8c20(c);
    }
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[9] = c.ld(a, 1);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[10]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[11]); c.wl(a, v); }
    super::pstk_call(c, 0xFF99_8B90, 0xFFB6_2FE0);  // text_style_c
}

pub fn design_team_text_b(c: &mut Ctx) {
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    design_team_text_8c20(c);
}

fn design_team_text_8c20(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF99_8C40);
}

/// world_layers = FF9627E0 (fatal_lockup, some fatalities, tournament_second_wins)
pub fn world_blank(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF96_27E0);
    c.st_(0x0105_D830, 1, c.a[0]);
}

/// replace the camera with camera_scroll_proc: scroll until scroll_x_px is within 6 of A9
pub fn camera_scroll_to(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F840, 0xFF9A_F700) {  // camera_kill
        return;
    }
    c.a[1] = c.movi(0x6);
    c.a[7] = c.movi(0xFF94_B2E0);
    if c.call(super::process::process_create, 0xFF9A_F780) {
        return;
    }
}

/// replace the camera (process 6) with camera_follow_proc on A8 (finishers)
pub fn camera_follow(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F840, 0xFF9A_F7B0) {  // camera_kill
        return;
    }
    c.a[1] = c.movi(0x6);
    c.a[7] = c.movi(0xFF94_B540);
    if c.call(super::process::process_create, 0xFF9A_F830) {
        return;
    }
}

/// kill processes 6 (camera) and 103h, 105D890 = 0
pub fn camera_kill(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_kill_id, 0xFF9A_F880) {
        return;
    }
    c.a[0] = c.movi(0x103);
    if c.call(super::process::process_kill_id, 0xFF9A_F8C0) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0105_D890, 1, c.a[0]);
}

/// flags_set_free_x on p1_obj and p2_obj
pub fn both_set_free_x(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(0x0106_09D0, 1);
    if c.call(super::obj::flags_set_free_x, 0xFF9A_FE50) {
        return;
    }
    c.a[8] = c.ld(0x0106_1580, 1);
    super::jump_ptr(c, 0xFF9A_FEC0);
}

/// flags_set_free_x on the opponent
pub fn opp_set_free_x(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    opp_set_free_x_b(c);
}

pub fn opp_set_free_x_b(c: &mut Ctx) {
    if c.call(super::obj::flags_set_free_x, 0xFF9A_FEE0) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// char_anim_alt as the opponent
pub fn opp_char_anim_alt(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    if c.call(super::obj::char_anim_alt, 0xFF9B_93F0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_9530);
}

/// char_long table FF9B99B0 (per-char code pointers; kabal_fat_b_ghost)
pub fn char_code_ptr(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9B_99B0);
    super::jump_ptr(c, 0xFF9B_3E60);  // char_long
}

pub fn sonya_bl(c: &mut Ctx) {
    if c.call(super::moves::sonya_grab_check, 0xFF9D_1550) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    c.a[7] = c.movi(0xFF9D_7370);
    super::jump_ptr(c, 0xFF9D_84C0);
}

pub fn jax_bl(c: &mut Ctx) {
    if c.call(super::obj::height_above_floor, 0xFF9D_43C0) {
        return;
    }
    c.cmp(c.a[0], 0xA0);
    if c.cc(Cc::Lo) {
        return jax_bl_4630(c);
    }
    if c.call(super::obj::x_distance, 0xFF9D_4420) {
        return;
    }
    c.cmp(c.a[3], 0x58);
    if c.cc(Cc::Hi) {
        return jax_bl_4630(c);
    }
    if c.call(super::obj::y_distance, 0xFF9D_4480) {
        return;
    }
    c.cmp(c.a[3], 0x58);
    if c.cc(Cc::Hi) {
        return jax_bl_4630(c);
    }
    c.a[2] = c.ld(c.a[10] + 0xB0, 0);
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[0] = c.sub(c.a[0], c.a[2]);
    c.cmp(c.a[0], 0xB8);
    if c.cc(Cc::Lo) {
        return jax_bl_4630(c);
    }
    if c.call(super::obj::opp_is_boss, 0xFF9D_4570) {
        return;
    }
    if c.cc(Cc::Lo) {
        return jax_bl_4630(c);
    }
    if c.call(super::obj::opp_action, 0xFF9D_45B0) {
        return;
    }
    c.cmp(c.a[1], 0x507);
    if c.cc(Cc::Eq) {
        return jax_bl_4630(c);
    }
    c.a[7] = c.movi(0xFFAB_D520);
    super::jump_ptr(c, 0xFF9D_8550);
}

fn jax_bl_4630(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9D_86F0);
}

/// finisher input check: x_distance <= 50h, then the mercy / finisher checks
pub fn fin_in_range_50(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFF9D_8260) {
        return;
    }
    c.cmp(c.a[3], 0x50);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    super::jump_ptr(c, 0xFF9D_8290);  // fin_mercy_given
}

/// finisher input check: mercy_given (FF9F1AC0) set (animalities), then the no_finishers / no_blood checks
pub fn fin_mercy_given(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9F_1AC0, 0xFF9D_82B0) {  // mercy_given_test
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    super::jump_ptr(c, 0xFF9D_82D0);  // fin_blood_ok
}

/// finisher input check: no_finishers / no_blood both clear, then finisher_input_go
pub fn fin_blood_ok(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_21C0, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    c.a[0] = c.ld(0x0106_21D0, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    super::jump_ptr(c, 0xFF9D_8350);  // finisher_input_go
}

/// kind 5: kabal F F D F ^HP
pub fn pre_kabal_ffdf_hp_up(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2450);
    if c.call(super::obj::frames_since_press, 0xFF9E_E520) {
        return;
    }
    c.cmp(c.a[1], 0x40);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_2060);  // check_pass
}

/// kind 2: smoke D D F U +U+BL+RN
pub fn pre_smoke_ddfu_ublrn(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0020);
    c.a[1] = c.movi(0x0040_2000);
    if c.call(super::moves::buttons_held_exactly, 0xFF9E_FFE0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[5] = c.movi(0x70);
    c.a[6] = c.movi(0xA0);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 4: kitana D D D D +RN
pub fn pre_kitana_dddd_rn(c: &mut Ctx) {
    c.a[5] = c.movi(0x48);
    c.a[6] = c.movi(0x70);
    super::jump_ptr(c, 0xFF9F_1020);
}

/// kind 2: ermac RN BL RN RN HK +HK; also hsmoke RN BL RN RN HK +HK
pub fn pre_ermac_rnblrnrnhk_hk(c: &mut Ctx) {
    c.a[5] = c.movi(0x30);
    c.a[6] = c.movi(0x50);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: ermac D U D D D +BL
pub fn pre_ermac_duddd_bl(c: &mut Ctx) {
    c.a[5] = c.movi(0x60);
    c.a[6] = c.movi(0xC0);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: sonya U U B D +D+BL+RN
pub fn pre_sonya_uubd_dblrn(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0020);
    c.a[1] = c.movi(0x0040_2000);
    if c.call(super::moves::buttons_held_exactly, 0xFF9F_0290) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    pre_sonya_uubd_dblrn_b(c);
}

pub fn pre_sonya_uubd_dblrn_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xD0);
    c.a[6] = c.movi(0x140);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: shang D F F D ^LP
pub fn pre_shang_dffd_lp_up(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2470);
    if c.call(super::obj::frames_since_press, 0xFF9F_0370) {
        return;
    }
    c.cmp(c.a[1], 0x40);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    if c.call(super::misc::back_to_edge, 0xFF9F_03E0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_0D00);  // fatality_precheck
}

/// kind 2: liukang U D U U +BL+RN
pub fn pre_liukang_uduu_blrn(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0020);
    c.a[1] = c.movi(0x0040_2000);
    if c.call(super::moves::buttons_held_exactly, 0xFF9F_04A0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_1A50);
}

/// kind 2: kabal D D B F +BL
pub fn pre_kabal_ddbf_bl(c: &mut Ctx) {
    if c.call(super::cpu::opp_back_to_edge, 0xFF9F_0650) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[5] = c.movi(0x60);
    c.a[6] = c.movi(0xE0);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: sektor LP RN RN BL +BL
pub fn pre_sektor_lprnrnbl_bl(c: &mut Ctx) {
    c.a[5] = c.movi(0x60);
    c.a[6] = c.movi(0x90);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: sektor F F F B +BL
pub fn pre_sektor_fffb_bl(c: &mut Ctx) {
    c.a[5] = c.movi(0xC0);
    c.a[6] = c.movi(0x100);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: stryker F F F +LK
pub fn pre_stryker_fff_lk(c: &mut Ctx) {
    c.a[5] = c.movi(0x100);
    c.a[6] = c.movi(0x130);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 4: stryker RN RN RN BL +BL
pub fn pre_stryker_rnrnrnbl_bl(c: &mut Ctx) {
    c.a[5] = c.movi(0x58);
    c.a[6] = c.movi(0x78);
    super::jump_ptr(c, 0xFF9F_1020);
}

/// kind 2: kunglao F F B D +HP
pub fn pre_kunglao_ffbd_hp(c: &mut Ctx) {
    c.a[5] = c.movi(0x20);
    c.a[6] = c.movi(0x70);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: sindel RN BL BL RN BL +BL+RN
pub fn pre_sindel_rnblblrnbl_blrn(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0020);
    c.a[1] = c.movi(0x0040_2000);
    if c.call(super::moves::buttons_held_exactly, 0xFF9F_0920) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_0D00);  // fatality_precheck
}

/// kind 2: sindel RN RN BL RN BL +BL
pub fn pre_sindel_rnrnblrnbl_bl(c: &mut Ctx) {
    c.a[5] = c.movi(0x50);
    c.a[6] = c.movi(0x90);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: jax RN BL RN RN LK +LK
pub fn pre_jax_rnblrnrnlk_lk(c: &mut Ctx) {
    c.a[5] = c.movi(0xD0);
    c.a[6] = c.movi(0x140);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 4: kano BL BL BL ^HP
pub fn pre_kano_blblbl_hp_up(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2450);
    if c.call(super::obj::frames_since_press, 0xFF9F_0A50) {
        return;
    }
    c.cmp(c.a[1], 0x40);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_19C0);
}

/// kind 2: sheeva B F F ^HK
pub fn pre_sheeva_bff_hk_up(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_24B0);
    if c.call(super::obj::frames_since_press, 0xFF9F_0B10) {
        return;
    }
    c.cmp(c.a[1], 0x40);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_0D00);  // fatality_precheck
}

/// kind 2: kano F D D F ^LP
pub fn pre_kano_fddf_lp_up(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2470);
    if c.call(super::obj::frames_since_press, 0xFF9F_0BC0) {
        return;
    }
    c.cmp(c.a[1], 0x40);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_0D00);  // fatality_precheck
}

/// kind 2: reptile F F U U +HK
pub fn pre_reptile_ffuu_hk(c: &mut Ctx) {
    c.a[5] = c.movi(0x60);
    c.a[6] = c.movi(0x80);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: scorpion D D U +HK; also reptile B F D +BL
pub fn pre_scorpion_ddu_hk(c: &mut Ctx) {
    c.a[5] = c.movi(0xA0);
    c.a[6] = c.movi(0xE0);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: nightwolf B B D ^HP
pub fn pre_nightwolf_bbd_hp_up(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_24D0);
    if c.call(super::obj::frames_since_press, 0xFF9F_0DB0) {
        return;
    }
    c.cmp(c.a[1], 0x40);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[5] = c.movi(0xA0);
    c.a[6] = c.movi(0xE0);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 2: kano LP BL BL HK +HK; also subzero B B D B +RN
pub fn pre_kano_lpblblhk_hk(c: &mut Ctx) {
    c.a[5] = c.movi(0x80);
    c.a[6] = c.movi(0xB0);
    super::jump_ptr(c, 0xFF9F_10D0);
}

/// kind 4: liukang D D U +U+BL
pub fn pre_liukang_ddu_ubl(c: &mut Ctx) {
    c.a[5] = c.movi(0x58);
    c.a[6] = c.movi(0x90);
    super::jump_ptr(c, 0xFF9F_1020);
}

/// pre-check of the shared "D D ^RN" (kind 3): finish-him phase, both
pub fn mercy_check(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9F_20A0, 0xFF9F_11A0) {  // flow_in_finish_him
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[2] = c.ld(c.a[0] + 0x40, 1);
    c.a[0] = c.rl(c.a[2]);
    c.a[2] = c.a[2].wrapping_add(0x20);
    c.cmp(c.a[0], 0xFF97_27E0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[0] = c.rl(c.a[2]);
    c.a[2] = c.a[2].wrapping_add(0x20);
    c.cmp(c.a[0], 0xFF97_27E0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[0] = c.rl(c.a[2]);
    c.a[2] = c.a[2].wrapping_add(0x20);
    c.cmp(c.a[0], 0xFF97_27E0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[0] = c.rl(c.a[2]);
    c.a[2] = c.a[2].wrapping_add(0x20);
    c.cmp(c.a[0], 0xFF97_27E0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[0] = c.rl(c.a[2]);
    c.a[2] = c.a[2].wrapping_add(0x20);
    c.cmp(c.a[0], 0xFF97_27E0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[0] = c.ld(0x0106_2B10, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    if c.call(super::obj::x_distance, 0xFF9F_1490) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[0] = c.ld(0x0106_0A90, 0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[0] = c.ld(0x0106_1640, 0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[0] = c.movi(0x0106_2570);
    if c.call(super::obj::frames_since_press, 0xFF9F_15D0) {
        return;
    }
    c.cmp(c.a[1], 0x30);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_1A50);
}

/// kind 6: smoke RN RN RN HK +HK
pub fn pre_smoke_rnrnrnhk_hk(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFF9F_16D0) {
        return;
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_1900);  // finisher_precheck
}

/// kind 6: nightwolf RN RN RN +D+RN
pub fn pre_nightwolf_rnrnrn_drn(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFF9F_1750) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_1900);  // finisher_precheck
}

/// kind 6: sonya B F B D +RN
pub fn pre_sonya_bfbd_rn(c: &mut Ctx) {
    if c.call(super::input::down_held, 0xFF9F_17D0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_1900);  // finisher_precheck
}

/// kind 6: liukang RN RN RN +D+BL+RN
pub fn pre_liukang_rnrnrn_dblrn(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movi(0x0040_0000);
    if c.call(super::moves::buttons_held_exactly, 0xFF9F_1880) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_1900);  // finisher_precheck
}

/// check_pass when mercy_given
pub fn mercy_given_test(c: &mut Ctx) {
    c.a[5] = c.ld(0x0106_2B10, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF9F_2060);  // check_pass
    }
    super::jump_ptr(c, 0xFF9F_2080);
}

/// C (check_pass) when the game-flow process (id 5) waits in finish_him_wait (resume loc_FF812CD0)
pub fn flow_in_finish_him(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0x5);
    if c.call(super::process::process_find, 0xFF9F_2110) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    c.a[7] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[7], 0xFF81_2CD0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_2060);  // check_pass
}

/// kind 3 action: the winner's wins - 1, round intro again (state 7),
pub fn mercy(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9F_20A0, 0xFF9F_21B0) {  // flow_in_finish_him
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB5_E460);  // victory_pose
    }
    c.a[7] = c.movi(0xFF80_DF30);
    if c.call(super::process::process_set_entry, 0xFF9F_2240) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.st_(0x0106_22A0, 0, c.a[0]);
    c.a[1] = c.movk(0x1);
    c.st_(0x0106_2B10, 0, c.a[1]);
    super::jump_ptr(c, 0xFF80_E700);  // mercy_round_resume
}

/// move_fatality_a entry; input F F D U +RN
pub fn scorpion_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_8D60, 0xFFA2_74C0);  // fatality_begin
}

pub fn scorpion_fatality_a_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_B0E0, 0xFF9F_8DF0) {  // opp_camera_follow2
        return;
    }
    c.a[9] = c.movi(0x0005_000D);
    super::pstk_call(c, 0xFF9F_8E20, 0xFF9B_B100);  // char_anim_play
}

pub fn scorpion_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF9F_8EE0) {
        return;
    }
    scorpion_fatality_a_d(c);
}

pub fn scorpion_fatality_a_d(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0020);
    if c.call(super::attack::shake_screen, 0xFF9F_8F40) {
        return;
    }
    c.a[10] = c.movk(0x2);
    scorpion_fatality_a_8f50(c);
}

fn scorpion_fatality_a_8f50(c: &mut Ctx) {
    c.a[0] = c.movi(0xF);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFF9F_8F90) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFF9F_8FE0) {
        return;
    }
    scorpion_fatality_a_e(c);
}

pub fn scorpion_fatality_a_e(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return scorpion_fatality_a_8f50(c);
    }
    c.a[11] = c.movi(0x50);
    if c.call(super::obj::opp_is_right, 0xFF9F_9040) {
        return;
    }
    if c.cc(Cc::Hs) {
        return scorpion_fatality_a_9060(c);
    }
    c.a[11] = c.neg(c.a[11]);
    scorpion_fatality_a_9060(c);
}

fn scorpion_fatality_a_9060(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_F050, 0xFF9F_9090) {  // camera_stop
        return;
    }
    c.a[0] = c.movi(0x0);
    if c.call(super::sound::sound_call, 0xFF9F_90E0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFF9F_9130) {
        return;
    }
    super::pstk_call(c, 0xFF9F_9130, 0xFFB5_3D80);  // screen_flash
}

pub fn scorpion_fatality_a_f(c: &mut Ctx) {
    if c.call(super::bg::bg_clear, 0xFF9F_91D0) {
        return;
    }
    c.mmtm_sp(&[8, 11]);
    if c.call(super::obj::frame_task_off, 0xFF9F_9220) {
        return;
    }
    c.a[11] = c.movi(0xC);
    if c.call(super::bg::stage_bg_load, 0xFF9F_9270) {
        return;
    }
    c.mmfm_sp(&[8, 11]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9F_92E0) {
        return;
    }
    scorpion_fatality_a_g(c);
}

pub fn scorpion_fatality_a_g(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.a[1] = c.add(c.a[1], 0xC7);
    c.st_(c.a[0] + 0x90, 0, c.a[1]);
    c.a[1] = c.add(c.a[1], c.a[11]);
    c.st_(c.a[8] + 0x90, 0, c.a[1]);
    if c.call(super::obj::frame_task_on, 0xFF9F_93D0) {
        return;
    }
    if c.call(super::hud::hud_hide, 0xFF9F_9400) {
        return;
    }
    c.a[11] = c.movk(0x8);
    scorpion_fatality_a_9410(c);
}

fn scorpion_fatality_a_9410(c: &mut Ctx) {
    c.a[0] = c.movi(0x97);
    if super::call_ptr(c, 0xFF96_A630, 0xFF9F_9460) {  // random
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9F_9C80);
    if c.call(super::process::process_create, 0xFF9F_94F0) {
        return;
    }
    c.st_(c.a[0] + 0x230, 1, c.a[13]);
    c.a[1] = c.movi(0x18F);
    c.a[1] = c.sub(c.a[1], c.a[10]);
    c.a[10] = c.mov(c.a[1]);
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9F_9C80);
    if c.call(super::process::process_create, 0xFF9F_95D0) {
        return;
    }
    c.st_(c.a[0] + 0x230, 1, c.a[13]);
    c.a[10] = c.add(c.a[10], 0x12);
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF9F_9660) {
        return;
    }
    scorpion_fatality_a_h(c);
}

pub fn scorpion_fatality_a_h(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return scorpion_fatality_a_9410(c);
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFF9F_96D0) {
        return;
    }
    scorpion_fatality_a_i(c);
}

pub fn scorpion_fatality_a_i(c: &mut Ctx) {
    c.a[11] = c.movk(0x1);
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF9F_9730) {
        return;
    }
    scorpion_fatality_a_j(c);
}

pub fn scorpion_fatality_a_j(c: &mut Ctx) {
    c.a[10] = c.movi(0x8);
    super::pstk_call(c, 0xFF9F_9750, 0xFF96_BB30);  // fade_out_wait
}

pub fn scorpion_fatality_a_k(c: &mut Ctx) {
    c.a[10] = c.movk(0x7);
    scorpion_fatality_a_97d0(c);
}

fn scorpion_fatality_a_97d0(c: &mut Ctx) {
    if c.call(super::react::pick_random_inline2, 0xFF9F_9800) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF9F_9850) {
        return;
    }
    scorpion_fatality_a_l(c);
}

pub fn scorpion_fatality_a_l(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return scorpion_fatality_a_97d0(c);
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFF9F_98B0) {
        return;
    }
    scorpion_fatality_a_m(c);
}

pub fn scorpion_fatality_a_m(c: &mut Ctx) {
    if c.call(super::sound::sound_send_clear, 0xFF9F_98E0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFF9F_9930) {
        return;
    }
    scorpion_fatality_a_n(c);
}

pub fn scorpion_fatality_a_n(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFF9F_9960) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFF9F_99B0) {
        return;
    }
    scorpion_fatality_a_o(c);
}

pub fn scorpion_fatality_a_o(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFF9F_99E0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFF9F_9A30) {
        return;
    }
    scorpion_fatality_a_p(c);
}

pub fn scorpion_fatality_a_p(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFF9F_9A60) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFF9F_9AB0) {
        return;
    }
    scorpion_fatality_a_q(c);
}

pub fn scorpion_fatality_a_q(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFF9F_9B00) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFF9F_9B50) {
        return;
    }
    scorpion_fatality_a_r(c);
}

pub fn scorpion_fatality_a_r(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_AFE0, 0xFF9F_9B70) {  // opp_sound_group_9
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFF9F_9BC0) {
        return;
    }
    scorpion_fatality_a_s(c);
}

pub fn scorpion_fatality_a_s(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF80_6050, 0xFF9F_9BF0) {  // video_reset
        return;
    }
    if super::call_ptr(c, 0xFFA0_5830, 0xFF9F_9C10) {  // screen_reset_flow
        return;
    }
    if super::call_ptr(c, 0xFF9A_EC70, 0xFF9F_9C40) {  // world_blank
        return;
    }
    if c.call(super::misc::finisher_end, 0xFF9F_9C60) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// scorpion_fatality_a's process: a fighter object at A10 with char anim 12h / 16h, on floor_y, char sound 0Ah, rises (yvel -1.0, slowing 0.A000 a frame) ...
pub fn scorpion_fat_a_rise(c: &mut Ctx) {
    c.a[9] = c.movk(0x12);
    c.a[1] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFFB0_1790, 0xFF9F_9CD0) {  // fighter_obj_at
        return;
    }
    c.a[0] = c.ld(0x0105_F460, 0);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[9] = c.movk(0x16);
    if c.call(super::fighter::char_anim_at, 0xFF9F_9D60) {
        return;
    }
    if c.call(super::fighter::stand_on_floor, 0xFF9F_9D90) {
        return;
    }
    let src = c.a[8] + 0xB0;
    let dst = c.a[13] + 0x200;
    c.mvm(src, dst, 0);
    c.a[0] = c.ld(0x0105_F460, 0);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.movi(0xA);
    if c.call(super::sound::char_sound, 0xFF9F_9E60) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFF9F_9E90) {
        return;
    }
    c.a[0] = c.movi(0xFFF0_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    scorpion_fat_a_rise_9ee0(c);
}

fn scorpion_fat_a_rise_9ee0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9F_9F30) {
        return;
    }
    scorpion_fat_a_rise_b(c);
}

pub fn scorpion_fat_a_rise_b(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x60, 1);
    c.a[1] = c.add(c.a[1], 0xA000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    if c.cc(Cc::Mi) {
        return scorpion_fat_a_rise_9ee0(c);
    }
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.a[2] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[1], c.a[2]);
    if c.cc(Cc::Lo) {
        return scorpion_fat_a_rise_9ee0(c);
    }
    if c.call(super::obj::obj_stop, 0xFF9F_A040) {
        return;
    }
    c.a[9] = c.movi(0x0001_0016);
    if c.call(super::fighter::char_anim_at, 0xFF9F_A0A0) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFF9F_A0F0) {
        return;
    }
    scorpion_fat_a_rise_c(c);
}

pub fn scorpion_fat_a_rise_c(c: &mut Ctx) {
    c.a[9] = c.movi(0x0005_000D);
    super::pstk_call(c, 0xFF9F_A120, 0xFF9B_B100);  // char_anim_play
}

pub fn scorpion_fat_a_rise_d(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[13] + 0x230, 1);
    scorpion_fat_a_rise_a1b0(c);
}

fn scorpion_fat_a_rise_a1b0(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFF9F_A200) {
        return;
    }
    scorpion_fat_a_rise_e(c);
}

pub fn scorpion_fat_a_rise_e(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[10] + 0x60, 1);
    if c.cc(Cc::Eq) {
        return scorpion_fat_a_rise_a1b0(c);
    }
    c.a[10] = c.ld(0x0105_DAE0, 0);
    c.a[10] = c.add(c.a[10], 0xC7);
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.cmp(c.a[0], c.a[10]);
    if c.cc(Cc::Lo) {
        return scorpion_fat_a_rise_a2f0(c);
    }
    if c.call(super::obj::obj_flip_x, 0xFF9F_A2F0) {
        return;
    }
    scorpion_fat_a_rise_a2f0(c);
}

fn scorpion_fat_a_rise_a2f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x0006_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFF9F_A350) {
        return;
    }
    c.a[9] = c.movi(0x46);
    if c.call(super::obj::char_anim, 0xFF9F_A3A0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFF9F_A3E0) {
        return;
    }
    scorpion_fat_a_rise_a3e0(c);
}

fn scorpion_fat_a_rise_a3e0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9F_A430) {
        return;
    }
    scorpion_fat_a_rise_f(c);
}

pub fn scorpion_fat_a_rise_f(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFF9F_A460) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.sub(c.a[0], c.a[10]);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0x10);
    if c.cc(Cc::Hi) {
        return scorpion_fat_a_rise_a3e0(c);
    }
    if c.call(super::obj::obj_stop, 0xFF9F_A500) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// move_fatality_a entry: D D D F +HP (listed as kind 0); grabs the victim, fade_out_wait to black, then sounds 24h, 25h, 7Bh ... in the dark (seen: make finishers 15_00, session 78)
pub fn csubzero_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_A530, 0xFFA2_74C0);  // fatality_begin
}

pub fn csubzero_fatality_a_b(c: &mut Ctx) {
    c.a[9] = c.movi(0xE);
    if c.call(super::obj::char_anim, 0xFF9F_A5F0) {
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFF9F_A600, 0xFF9B_B540);  // anim_play
}

pub fn csubzero_fatality_a_c(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFF9F_A6A0) {
        return;
    }
    c.a[7] = c.movi(0xFF9F_AA30);
    if c.call(super::throw::opp_set_entry, 0xFF9F_A700) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFF9F_A750) {
        return;
    }
    csubzero_fatality_a_d(c);
}

pub fn csubzero_fatality_a_d(c: &mut Ctx) {
    c.a[10] = c.movi(0x20);
    super::pstk_call(c, 0xFF9F_A770, 0xFF96_BB30);  // fade_out_wait
}

pub fn csubzero_fatality_a_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFF9F_A830) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFF9F_A880) {
        return;
    }
    csubzero_fatality_a_f(c);
}

pub fn csubzero_fatality_a_f(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_AFE0, 0xFF9F_A8B0) {  // opp_sound_group_9
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFF9F_A900) {
        return;
    }
    csubzero_fatality_a_g(c);
}

pub fn csubzero_fatality_a_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFF9F_A950) {
        return;
    }
    c.a[0] = c.movi(0x7B);
    if c.call(super::sound::sound_call, 0xFF9F_A9A0) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFF9F_A9F0) {
        return;
    }
    csubzero_fatality_a_h(c);
}

pub fn csubzero_fatality_a_h(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFF9F_AA10) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// (after csubzero_fatality_a) move_to_opponent, anim 25h, per-char FF9FAD50 ...
pub fn csubzero_fat_a_step(c: &mut Ctx) {
    if c.call(super::obj::move_to_opponent, 0xFF9F_AA60) {
        return;
    }
    c.a[9] = c.movi(0x25);
    if c.call(super::obj::char_anim, 0xFF9F_AAB0) {
        return;
    }
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[1] = c.sll(c.a[1], 0x5);
    c.a[1] = c.add(c.a[1], 0xFF9F_AD50);
    c.a[0] = c.ld(c.a[1], 0);
    c.a[1] = c.ld(c.a[1] + 0x10, 0);
    c.a[1] = c.neg(c.a[1]);
    if c.call(super::obj::obj_nudge, 0xFF9F_AB80) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFF9F_ABB0) {
        return;
    }
    c.a[9] = c.movi(0x48);
    if c.call(super::fighter::char_anim_at, 0xFF9F_AC00) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::sound::sound_group_pick, 0xFF9F_AC50) {
        return;
    }
    c.a[0] = c.movi(0x0002_0002);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0x8);
    super::pstk_call(c, 0xFF9F_ACB0, 0xFF9B_87F0);  // obj_shake
}

pub fn csubzero_fat_a_step_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// move_fatality_b entry; also hsmoke_b
pub fn ermac_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_B050, 0xFFA2_74C0);  // fatality_begin
}

pub fn ermac_fatality_b_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_B0C0, 0xFF82_04B0);  // crouch_begin
}

pub fn ermac_fatality_b_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF9F_B180) {
        return;
    }
    ermac_fatality_b_d(c);
}

pub fn ermac_fatality_b_d(c: &mut Ctx) {
    c.a[9] = c.movi(0x0002_000B);
    super::pstk_call(c, 0xFF9F_B1B0, 0xFF9B_B100);  // char_anim_play
}

pub fn ermac_fatality_b_e(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_39D0);
    if c.call(super::throw::opp_set_entry, 0xFF9F_B280) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFF9F_B2D0) {
        return;
    }
    ermac_fatality_b_f(c);
}

pub fn ermac_fatality_b_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFF9F_B2F0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// move_fatality_a entry
pub fn ermac_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_B310, 0xFFA2_74C0);  // fatality_begin
}

pub fn ermac_fatality_a_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x0002_000C);
    super::pstk_call(c, 0xFF9F_B3B0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn ermac_fatality_a_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAD_6B60);
    if c.call(super::throw::opp_set_entry, 0xFF9F_B480) {
        return;
    }
    c.a[0] = c.movi(0xA0);
    if c.call(super::process::process_sleep, 0xFF9F_B4D0) {
        return;
    }
    ermac_fatality_a_d(c);
}

pub fn ermac_fatality_a_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    c.a[9] = c.movi(0xC);
    super::pstk_call(c, 0xFF9F_B500, 0xFF9B_B6A0);  // char_anim_pstk
}

pub fn ermac_fatality_a_e(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFF9F_B5C0) {
        return;
    }
    ermac_fatality_a_f(c);
}

pub fn ermac_fatality_a_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFF9F_B5E0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// move_fatality_b entry
pub fn mileena_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_B600, 0xFFA2_74C0);  // fatality_begin
}

pub fn mileena_fatality_b_b(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFF9F_B6A0) {
        return;
    }
    c.a[9] = c.movi(0x0006_0006);
    super::pstk_call(c, 0xFF9F_B6D0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn mileena_fatality_b_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x60);
    if c.call(super::sound::sound_call, 0xFF9F_B790) {
        return;
    }
    c.a[7] = c.movi(0xFF9F_BBD0);
    if c.call(super::moves::opp_set_entry_stub, 0xFF9F_B7E0) {
        return;
    }
    c.a[0] = c.movi(0x87);
    if c.call(super::sound::sound_call, 0xFF9F_B830) {
        return;
    }
    c.a[0] = c.movi(0x70);
    if c.call(super::process::process_sleep, 0xFF9F_B880) {
        return;
    }
    mileena_fatality_b_d(c);
}

pub fn mileena_fatality_b_d(c: &mut Ctx) {
    c.a[9] = c.movi(0x0004_0018);
    super::pstk_call(c, 0xFF9F_B8B0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn mileena_fatality_b_e(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFF9F_BA30);
    if c.call(super::process::process_create, 0xFF9F_B9A0) {
        return;
    }
    c.a[0] = c.movi(0x70);
    if c.call(super::process::process_sleep, 0xFF9F_B9F0) {
        return;
    }
    mileena_fatality_b_f(c);
}

pub fn mileena_fatality_b_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFF9F_BA10) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// mileena_fatality_b's process: 8 times: misc proc 31h, pick_random_inline4 twice, 3 frames apart
pub fn mileena_fat_b_sparks(c: &mut Ctx) {
    c.a[10] = c.movk(0x8);
    mileena_fat_b_sparks_ba40(c);
}

fn mileena_fat_b_sparks_ba40(c: &mut Ctx) {
    c.a[0] = c.movi(0x31);
    if c.call(super::combo::spawn_misc_proc, 0xFF9F_BA90) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFF9F_BAE0) {
        return;
    }
    mileena_fat_b_sparks_b(c);
}

pub fn mileena_fat_b_sparks_b(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFF9F_BB10) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFF9F_BB60) {
        return;
    }
    mileena_fat_b_sparks_c(c);
}

pub fn mileena_fat_b_sparks_c(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFF9F_BB90) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return mileena_fat_b_sparks_ba40(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// mileena_fatality_b's process: push_off_500, face, obj_shake, flipped and nudged (-36h), char anim alt 17h as 11h ...
pub fn mileena_fat_b_victim(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFF9F_BC00) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFF9F_BC30) {
        return;
    }
    c.a[0] = c.movi(0x0002_0002);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0x8);
    super::pstk_call(c, 0xFF9F_BC90, 0xFF9B_87F0);  // obj_shake
}

pub fn mileena_fat_b_victim_b(c: &mut Ctx) {
    if c.call(super::obj::obj_flip_x, 0xFF9F_BD30) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFCA);
    c.a[1] = c.movi(0x0);
    if c.call(super::obj::obj_nudge, 0xFF9F_BDA0) {
        return;
    }
    c.a[9] = c.movi(0x17);
    c.a[0] = c.movi(0x11);
    if super::call_ptr(c, 0xFFA0_00F0, 0xFF9F_BE10) {  // char_anim_alt_as
        return;
    }
    c.a[0] = c.mov(c.a[9]);
    if c.call(super::obj::char_long, 0xFF9F_BE50) {
        return;
    }
    c.a[9] = c.mov(c.a[0]);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFF9F_BE70, 0xFF9B_B540);  // anim_play
}

pub fn mileena_fat_b_victim_c(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFF9F_BF10) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// mileena_fatality_a's process: 28h frames, two mileena_fat_a_piece processes (201h) a frame, sound_pick_1F0F
pub fn mileena_fat_a_spray(c: &mut Ctx) {
    c.a[10] = c.movi(0x28);
    mileena_fat_a_spray_c580(c);
}

fn mileena_fat_a_spray_c580(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFF9F_C790);
    if c.call(super::process::process_create, 0xFF9F_C600) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9F_C650) {
        return;
    }
    mileena_fat_a_spray_b(c);
}

pub fn mileena_fat_a_spray_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFF9F_C790);
    if c.call(super::process::process_create, 0xFF9F_C6D0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9F_C720) {
        return;
    }
    mileena_fat_a_spray_c(c);
}

pub fn mileena_fat_a_spray_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB5_7F60, 0xFF9F_C750) {  // sound_pick_1F0F
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return mileena_fat_a_spray_c580(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// mileena_fatality_a's piece: an object from char anim 16h segment 4 at the fighter (+2Ah, -6), xvel 0Ch forward, random yvel up to 5.0
pub fn mileena_fat_a_piece(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.movk(0x16);
    c.a[14] = c.movk(0x4);
    if c.call(super::throw::char_anim_alt_segment, 0xFF9F_C7F0) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFF9F_C830) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFF9F_C880) {
        return;
    }
    c.a[0] = c.movi(0x2A);
    c.a[1] = c.movi(0xFFFF_FFFA);
    if c.call(super::obj::obj_nudge, 0xFF9F_C8F0) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFF9F_C920) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFF9F_C950) {
        return;
    }
    c.a[0] = c.movi(0x000C_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFF9F_C9B0) {
        return;
    }
    c.a[0] = c.movi(0x0005_0000);
    if super::call_ptr(c, 0xFF96_A630, 0xFF9F_CA10) {  // random
        return;
    }
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    mileena_fat_a_piece_ca30(c);
}

fn mileena_fat_a_piece_ca30(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9F_CA80) {
        return;
    }
    mileena_fat_a_piece_b(c);
}

pub fn mileena_fat_a_piece_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[11] + 0x90, 0);
    c.a[1] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0xF);
    if c.cc(Cc::Hi) {
        return mileena_fat_a_piece_ca30(c);
    }
    c.a[0] = c.ld(0x0105_B950, 1);
    if c.cc(Cc::Mi) {
        return mileena_fat_a_piece_cb80(c);
    }
    if c.call(super::sound::pick_random_inline4, 0xFF9F_CB80) {
        return;
    }
    mileena_fat_a_piece_cb80(c);
}

fn mileena_fat_a_piece_cb80(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFF9F_CBB0) {
        return;
    }
    c.a[10] = c.movk(0xA);
    mileena_fat_a_piece_cbc0(c);
}

fn mileena_fat_a_piece_cbc0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9F_CC10) {
        return;
    }
    mileena_fat_a_piece_c(c);
}

pub fn mileena_fat_a_piece_c(c: &mut Ctx) {
    let src = c.a[11] + 0x90;
    let dst = c.a[8] + 0x90;
    c.mvm(src, dst, 0);
    c.a[0] = c.movi(0xFFFF_FFF0);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFF9F_CCA0) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return mileena_fat_a_piece_cbc0(c);
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFF9F_CCF0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// mileena_fatality_a's process: fat_anim_48, obj_shake, mileena_fat_a_blood, shake_screen, pushed back 4.0
pub fn mileena_fat_a_hit(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9F_E3E0, 0xFF9F_CD40) {  // fat_anim_48
        return;
    }
    c.a[0] = c.movi(0x0007_0007);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0x8);
    super::pstk_call(c, 0xFF9F_CDA0, 0xFF9B_87F0);  // obj_shake
}

pub fn mileena_fat_a_hit_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFF9F_D1B0);
    if c.call(super::process::process_create, 0xFF9F_CE90) {
        return;
    }
    c.a[11] = c.movi(0x0006_0010);
    if c.call(super::attack::shake_screen, 0xFF9F_CEF0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0x3);
    super::pstk_call(c, 0xFF9F_CF50, 0xFF9B_87F0);  // obj_shake
}

pub fn mileena_fat_a_hit_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFF9F_D020) {
        return;
    }
    if c.call(super::obj::flags_set_free_x, 0xFF9F_D050) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_F050, 0xFF9F_D080) {  // camera_stop
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0x14);
    super::pstk_call(c, 0xFF9F_D0E0, 0xFF9B_87F0);  // obj_shake
}

pub fn mileena_fat_a_hit_d(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFF9F_D180) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// mileena_fatality_a's process: 0Ah times every 2 frames, blood_effect 5 twice
pub fn mileena_fat_a_blood(c: &mut Ctx) {
    c.a[10] = c.movi(0xA);
    mileena_fat_a_blood_d1d0(c);
}

fn mileena_fat_a_blood_d1d0(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFF9F_D220) {
        return;
    }
    mileena_fat_a_blood_b(c);
}

pub fn mileena_fat_a_blood_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    if c.call(super::react::blood_effect, 0xFF9F_D260) {
        return;
    }
    c.a[0] = c.movk(0x5);
    if c.call(super::react::blood_effect, 0xFF9F_D2A0) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return mileena_fat_a_blood_d1d0(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// scorpion_fatality_b's process: sound 1Fh, objects from char anim 0Fh at A11 (+0Ch, +0Fh, z 64h) ...
pub fn scorpion_fat_b_fx(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F);
    if c.call(super::sound::sound_call, 0xFF9F_D8A0) {
        return;
    }
    c.a[11] = c.mov(c.a[8]);
    c.a[9] = c.movi(0xF);
    if c.call(super::obj::char_anim_alt, 0xFF9F_D900) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFF9F_D940) {
        return;
    }
    c.st_(c.a[13] + 0x270, 1, c.a[8]);
    if c.call(super::create::obj_create, 0xFF9F_D990) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFF9F_D9E0) {
        return;
    }
    c.a[0] = c.movi(0x64);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.a[0] = c.movi(0xC);
    c.a[1] = c.movi(0xF);
    if c.call(super::obj::obj_nudge, 0xFF9F_DA90) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFF9F_DAC0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFF9F_DAD0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn scorpion_fat_b_fx_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_FFF0);
    if super::call_ptr(c, 0xFF9F_DFD0, 0xFF9F_DB80) {  // scorpion_fat_b_nudge
        return;
    }
    scorpion_fat_b_fx_c(c);
}

pub fn scorpion_fat_b_fx_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_FFF0);
    if super::call_ptr(c, 0xFF9F_DFD0, 0xFF9F_DBC0) {  // scorpion_fat_b_nudge
        return;
    }
    scorpion_fat_b_fx_d(c);
}

pub fn scorpion_fat_b_fx_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFF9F_DBD0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn scorpion_fat_b_fx_e(c: &mut Ctx) {
    c.a[11] = c.movi(0x0008_000D);
    if c.call(super::attack::shake_screen, 0xFF9F_DCA0) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x270, 1);
    if c.call(super::objlist::obj_insert_a8, 0xFF9F_DD00) {
        return;
    }
    if super::call_ptr(c, 0xFF9F_E0C0, 0xFF9F_DD20) {  // scorpion_fat_b_step2
        return;
    }
    scorpion_fat_b_fx_f(c);
}

pub fn scorpion_fat_b_fx_f(c: &mut Ctx) {
    c.a[9] = c.sub(c.a[9], 0x20);
    let src = c.a[10] + 0xB0;
    let dst = c.a[8] + 0xB0;
    c.mvm(src, dst, 0);
    let src = c.a[10] + 0xD0;
    let dst = c.a[8] + 0xD0;
    c.mvm(src, dst, 0);
    let src = c.a[10] + 0x90;
    let dst = c.a[8] + 0x90;
    c.mvm(src, dst, 0);
    let src = c.a[10] + 0xF0;
    let dst = c.a[8] + 0xF0;
    c.mvm(src, dst, 0);
    if c.call(super::objfx::obj_flip_x_parts, 0xFF9F_DE30) {
        return;
    }
    c.a[1] = c.clr();
    c.a[0] = c.movi(0xFFFF_FFD2);
    if c.call(super::obj::obj_nudge, 0xFF9F_DE90) {
        return;
    }
    scorpion_fat_b_fx_de90(c);
}

fn scorpion_fat_b_fx_de90(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9F_E0C0, 0xFF9F_DEB0) {  // scorpion_fat_b_step2
        return;
    }
    scorpion_fat_b_fx_g(c);
}

pub fn scorpion_fat_b_fx_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFF9F_DF00) {
        return;
    }
    scorpion_fat_b_fx_h(c);
}

pub fn scorpion_fat_b_fx_h(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 1);
    if c.cc(Cc::Ne) {
        return scorpion_fat_b_fx_de90(c);
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFF9F_DF60) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::obj::obj_delete, 0xFF9F_DFA0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// obj_nudge (A0, A0), anim_step_b, sleep 4, JUMP A11
pub fn scorpion_fat_b_nudge(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.a[1] = c.mov(c.a[0]);
    if c.call(super::obj::obj_nudge, 0xFF9F_E030) {
        return;
    }
    if c.call(super::objfx::anim_step_b, 0xFF9F_E060) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFF9F_E0B0) {
        return;
    }
    scorpion_fat_b_nudge_b(c);
}

pub fn scorpion_fat_b_nudge_b(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

/// anim_step_b on A8 and on the A10 object (script A9 - 20h), JUMP A11
pub fn scorpion_fat_b_step2(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    if c.call(super::objfx::anim_step_b, 0xFF9F_E120) {
        return;
    }
    c.a[9] = c.sub(c.a[9], 0x20);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::objfx::anim_step_b, 0xFF9F_E180) {
        return;
    }
    c.mmfm_sp(&[8]);
    c.jump = Some(c.a[11]);
}

/// fat_anim_48, obj_move_set 4.0, 3, Ch ...
pub fn scorpion_fat_b_step(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9F_E3E0, 0xFF9F_E1D0) {  // fat_anim_48
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0xC);
    super::pstk_call(c, 0xFF9F_E230, 0xFF9B_87F0);  // obj_shake
}

pub fn scorpion_fat_b_step_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_FB00);  // fighter_collapse
}

/// move_fatality_b entry; input F F U U +HK
pub fn reptile_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_E490, 0xFFA2_74C0);  // fatality_begin
}

pub fn reptile_fatality_b_b(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[8]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[9]); c.wl(a, v); }
    c.a[11] = c.mov(c.a[8]);
    super::pstk_call(c, 0xFF9F_E530, 0xFFA0_0A00);  // reptile_fat_anim
}

pub fn reptile_fatality_b_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_E5A0, 0xFF9F_F760);  // reptile_fat_obj_play
}

pub fn reptile_fatality_b_d(c: &mut Ctx) {
    c.a[9] = c.movk(0x12);
    c.a[0] = c.movk(0xF);
    if super::call_ptr(c, 0xFFA0_00F0, 0xFF9F_E660) {  // char_anim_alt_as
        return;
    }
    if c.call(super::create::proc_obj_create, 0xFF9F_E690) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[11]);
    if c.call(super::animcmd::obj_copy_pos, 0xFF9F_E6F0) {
        return;
    }
    c.mmfm_sp(&[8]);
    c.a[0] = c.movi(0xFFFF_FFE8);
    c.a[1] = c.movi(0xFFFF_FFFB);
    if c.call(super::obj::obj_nudge, 0xFF9F_E780) {
        return;
    }
    c.a[0] = c.movi(0x64);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFF9F_E7F0) {
        return;
    }
    c.a[7] = c.movi(0xFF9F_EA60);
    if c.call(super::moves::opp_set_entry_stub, 0xFF9F_E840) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFF9F_E850, 0xFF9B_B540);  // anim_play
}

pub fn reptile_fatality_b_e(c: &mut Ctx) {
    c.a[7] = c.movi(0xFF9F_ECA0);
    if c.call(super::throw::opp_set_entry, 0xFF9F_E920) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFF9F_E930, 0xFF9B_B540);  // anim_play
}

pub fn reptile_fatality_b_f(c: &mut Ctx) {
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFF9F_EA10) {
        return;
    }
    reptile_fatality_b_g(c);
}

pub fn reptile_fatality_b_g(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFF9F_EA40) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// reptile_fatality_b's process: moved to the opponent (+5Ch), faces it, opp_char_sound 13h, 0Dh frames, 10h
pub fn reptile_fat_b_victim(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if c.call(super::obj::move_to_opponent, 0xFF9F_EAC0) {
        return;
    }
    c.a[0] = c.movi(0x5C);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFF9F_EB20) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFF9F_EB50) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.movi(0x13);
    if c.call(super::sound::opp_char_sound, 0xFF9F_EBE0) {
        return;
    }
    c.a[0] = c.movi(0xD);
    if c.call(super::process::process_sleep, 0xFF9F_EC30) {
        return;
    }
    reptile_fat_b_victim_b(c);
}

pub fn reptile_fat_b_victim_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::sound::opp_char_sound, 0xFF9F_EC80) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// reptile_fatality_b's process: no shadow, misc proc 14h, sound_group_9, idle
pub fn reptile_fat_b_misc(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFF9F_ECD0) {
        return;
    }
    c.a[10] = c.movk(0x5);
    c.a[0] = c.movi(0x14);
    if c.call(super::combo::spawn_misc_proc, 0xFF9F_ED30) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFF9F_ED60) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// alt anim 11h as char, then reptile_fat_a_body
pub fn reptile_fat_a_start(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[9]);
    c.a[9] = c.movi(0x11);
    c.a[0] = c.movk(0xF);
    if super::call_ptr(c, 0xFFA0_00F0, 0xFF9F_F4E0) {  // char_anim_alt_as
        return;
    }
    c.a[8] = c.ld(c.a[13] + 0x250, 1);
    c.st_(c.a[8] + 0x20, 1, c.a[9]);
    super::pstk_call(c, 0xFF9F_F520, 0xFF9F_F760);  // reptile_fat_obj_play
}

pub fn reptile_fat_a_start_b(c: &mut Ctx) {
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movk(0xF);
    if super::call_ptr(c, 0xFFA0_00F0, 0xFF9F_F5E0) {  // char_anim_alt_as
        return;
    }
    c.a[8] = c.ld(c.a[13] + 0x270, 1);
    let src = c.a[8] + 0x20;
    let dst = c.a[8] + 0xB0;
    c.mvm(src, dst, 0);
    c.a[0] = c.movk(0x1);
    super::pstk_call(c, 0xFF9F_F640, 0xFF9B_BDE0);  // anim_play_b
}

pub fn reptile_fat_a_start_c(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFF9F_F6E0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF9F_F730) {
        return;
    }
    reptile_fat_a_start_d(c);
}

pub fn reptile_fat_a_start_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9F_F850);  // reptile_fat_a_body
}

/// fat_obj_step, sleep 2, through the process stack
pub fn reptile_fat_obj_step2(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    if super::call_ptr(c, 0xFF9F_FCA0, 0xFF9F_FC20) {  // fat_obj_step
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFF9F_FC70) {
        return;
    }
    reptile_fat_obj_step2_b(c);
}

pub fn reptile_fat_obj_step2_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF9F_FC90);
}

/// proc +250h object's anim_step_b, its +20h kept
pub fn fat_obj_step(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.ld(c.a[13] + 0x250, 1);
    c.a[9] = c.ld(c.a[8] + 0x20, 1);
    if c.call(super::objfx::anim_step_b, 0xFF9F_FD30) {
        return;
    }
    c.st_(c.a[8] + 0x20, 1, c.a[9]);
    c.mmfm_sp(&[8, 9]);
}

/// move_fatality_b entry; input B F B F B F +LP / RN RN RN BL RN +RN
pub fn jade_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_0F10, 0xFFA2_74C0);  // fatality_begin
}

pub fn jade_fatality_b_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_0F80, 0xFF82_04B0);  // crouch_begin
}

pub fn jade_fatality_b_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA0_1040) {
        return;
    }
    jade_fatality_b_d(c);
}

pub fn jade_fatality_b_d(c: &mut Ctx) {
    if c.call(super::misc::swing_sound_big, 0xFFA0_1070) {
        return;
    }
    c.a[9] = c.movk(0xB);
    super::pstk_call(c, 0xFFA0_1080, 0xFF9B_B100);  // char_anim_play
}

pub fn jade_fatality_b_e(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFA0_1120) {
        return;
    }
    c.cmp(c.a[3], 0x50);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFA2_7EB0);
    }
    c.a[7] = c.movi(0xFFA0_1440);
    if c.call(super::throw::opp_set_entry, 0xFFA0_11C0) {
        return;
    }
    if c.call(super::obj::push_off_500, 0xFFA0_11F0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA0_1240) {
        return;
    }
    jade_fatality_b_f(c);
}

pub fn jade_fatality_b_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x27);
    if c.call(super::sound::sound_call, 0xFFA0_1290) {
        return;
    }
    c.a[9] = c.movi(0x0004_000B);
    super::pstk_call(c, 0xFFA0_12C0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn jade_fatality_b_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA0_1380) {
        return;
    }
    jade_fatality_b_h(c);
}

pub fn jade_fatality_b_h(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFA0_13B0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA0_1400) {
        return;
    }
    jade_fatality_b_i(c);
}

pub fn jade_fatality_b_i(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_1420) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// jade_fatality_b's process: blood_effect 1, shake_screen, a sound, fighter_jump (2.0, -16.0) with air_cb_jade_fat_b
pub fn jade_fat_b_launch(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFA0_1480) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFA0_14E0) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFA0_1510) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA0_1530) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    c.a[1] = c.movi(0xFFF0_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movk(0x5);
    c.a[6] = c.movi(0xFFA0_1680);
    super::pstk_call(c, 0xFFA0_15E0, 0xFF9B_41F0);  // fighter_jump
}

pub fn jade_fat_b_launch_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

/// jade_fatality_b: near the floor -> stop, 40h frames
pub fn air_cb_jade_fat_b(c: &mut Ctx) {
    if c.call(super::obj::height_above_floor, 0xFFA0_16B0) {
        return;
    }
    c.cmp(c.a[0], 0x1A0);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFA0_2A20);
    }
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    if c.call(super::human::proc_stack_reset, 0xFFA0_1760) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFA0_1790) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA0_17E0) {
        return;
    }
    air_cb_jade_fat_b_b(c);
}

pub fn air_cb_jade_fat_b_b(c: &mut Ctx) {
    if c.call(super::obj::z_set_51, 0xFFA0_1810) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA0_1840) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA0_1870) {
        return;
    }
    c.a[0] = c.movi(0xFFA0_1D60);
    if c.call(super::input::char_word, 0xFFA0_18D0) {
        return;
    }
    c.a[1] = c.movi(0xFFFF_FEF0);
    if c.call(super::obj::obj_nudge, 0xFFA0_1920) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFA0_1970) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA0_19A0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x0002_0000);
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    air_cb_jade_fat_b_1a40(c);
}

fn air_cb_jade_fat_b_1a40(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_1A90) {
        return;
    }
    air_cb_jade_fat_b_c(c);
}

pub fn air_cb_jade_fat_b_c(c: &mut Ctx) {
    if c.call(super::obj::height_above_floor, 0xFFA0_1AC0) {
        return;
    }
    c.cmp(c.a[0], 0x130);
    if c.cc(Cc::Hi) {
        return air_cb_jade_fat_b_1a40(c);
    }
    if c.call(super::sound::pick_random_inline4, 0xFFA0_1B20) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA0_1B40) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    if super::call_ptr(c, 0xFFA0_1C90, 0xFFA0_1B90) {  // jade_fat_b_slow
        return;
    }
    air_cb_jade_fat_b_d(c);
}

pub fn air_cb_jade_fat_b_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_1C90, 0xFFA0_1BB0) {  // jade_fat_b_slow
        return;
    }
    air_cb_jade_fat_b_e(c);
}

pub fn air_cb_jade_fat_b_e(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0xA);
    if c.call(super::react::blood_effect, 0xFFA0_1C30) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFA0_1C60) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// (air_cb loop step) yvel halved, sleep 1, JUMP A11
pub fn jade_fat_b_slow(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.sra(c.a[0], 0x1);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_1D50) {
        return;
    }
    jade_fat_b_slow_b(c);
}

pub fn jade_fat_b_slow_b(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

/// move_fatality_a entry; input U U D F +HP
pub fn jade_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_1EE0, 0xFFA2_74C0);  // fatality_begin
}

pub fn jade_fatality_a_b(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFFA0_1F80) {
        return;
    }
    c.a[9] = c.movi(0xA);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_1FC0) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_1FD0, 0xFF9B_B540);  // anim_play
}

pub fn jade_fatality_a_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_FE90, 0xFFA0_2070) {  // opp_set_free_x
        return;
    }
    c.a[7] = c.movi(0xFFA0_2B50);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_20C0) {
        return;
    }
    c.a[11] = c.movi(0x44);
    if c.call(super::fighter::opp_char_anim_a11, 0xFFA0_2110) {
        return;
    }
    if c.call(super::obj::opp_to_me_flip, 0xFFA0_2140) {
        return;
    }
    if c.call(super::misc::anim_step_both, 0xFFA0_2170) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_21C0, 0xFF9B_8780);  // opp_shake
}

pub fn jade_fatality_a_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFA0_2270) {  // opp_sound_group
        return;
    }
    c.a[0] = c.movk(0x6);
    c.a[1] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_2290, 0xFFA0_2A30);  // anim_both_loop
}

pub fn jade_fatality_a_e(c: &mut Ctx) {
    c.a[0] = c.movk(0xA);
    c.a[1] = c.movk(0x3);
    super::pstk_call(c, 0xFFA0_2320, 0xFFA0_2A30);  // anim_both_loop
}

pub fn jade_fatality_a_f(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFA0_23D0) {  // opp_sound_group
        return;
    }
    c.a[0] = c.movi(0x1F);
    c.a[1] = c.movk(0x2);
    super::pstk_call(c, 0xFFA0_2400, 0xFFA0_2A30);  // anim_both_loop
}

pub fn jade_fatality_a_g(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFA0_24B0) {  // opp_sound_group
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.movi(0xA);
    c.a[14] = c.movk(0x3);
    if c.call(super::throw::char_anim_alt_segment, 0xFFA0_2520) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.mmfm_sp(&[9]);
    c.a[0] = c.movk(0x1E);
    c.a[1] = c.movk(0x2);
    super::pstk_call(c, 0xFFA0_2570, 0xFFA0_2A30);  // anim_both_loop
}

pub fn jade_fatality_a_h(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_AFE0, 0xFFA0_2600) {  // opp_sound_group_9
        return;
    }
    c.a[0] = c.movi(0x46);
    c.a[1] = c.movk(0x1);
    super::pstk_call(c, 0xFFA0_2630, 0xFFA0_2A30);  // anim_both_loop
}

pub fn jade_fatality_a_i(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFA0_2930);
    if c.call(super::misc::call_as_opponent, 0xFFA0_2700) {
        return;
    }
    super::pstk_call(c, 0xFFA0_2700, 0xFFB5_3D80);  // screen_flash
}

pub fn jade_fatality_a_j(c: &mut Ctx) {
    c.a[9] = c.movi(0xA);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA0_27C0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0020);
    super::pstk_call(c, 0xFFA0_27F0, 0xFF9B_B840);  // anim_play_n
}

pub fn jade_fatality_a_k(c: &mut Ctx) {
    c.a[9] = c.movk(0xA);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_2880, 0xFF9B_B630);  // char_anim_alt_pstk
}

pub fn jade_fatality_a_l(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_2910) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// (as the opponent) no shadow, nudged 80h, spawn_misc_proc 18h
pub fn jade_fat_a_vanish(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA0_2960) {
        return;
    }
    c.a[0] = c.movi(0x80);
    c.a[1] = c.movi(0x0);
    if c.call(super::obj::obj_nudge, 0xFFA0_29D0) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_2A20) {
        return;
    }
}

pub fn jade_fat_a_vanish_b(_c: &mut Ctx) {
}

/// anim_rate A1, A0 steps of anim_step_both (jade_fatality_a)
pub fn anim_both_loop(c: &mut Ctx) {
    c.st_(c.a[13] + 0x1D0, 0, c.a[1]);
    anim_both_loop_2a50(c);
}

fn anim_both_loop_2a50(c: &mut Ctx) {
    c.st_(c.a[13] + 0x1E0, 0, c.a[0]);
    if c.call(super::misc::anim_step_both, 0xFFA0_2AA0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x1D0, 0);
    if c.call(super::process::process_sleep, 0xFFA0_2AF0) {
        return;
    }
    anim_both_loop_b(c);
}

pub fn anim_both_loop_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return anim_both_loop_2a50(c);
    }
    super::pstk_ret(c, 0xFFA0_2B40);
}

/// jade_fatality_a's process: a sound, 6 times blood_effect 5 every 4 frames, then FFA27EE0
pub fn jade_fat_a_blood(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFFA0_2B80) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA0_2BB0) {
        return;
    }
    c.a[10] = c.movk(0x6);
    jade_fat_a_blood_2bc0(c);
}

fn jade_fat_a_blood_2bc0(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    if c.call(super::react::blood_effect, 0xFFA0_2C00) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA0_2C50) {
        return;
    }
    jade_fat_a_blood_b(c);
}

pub fn jade_fat_a_blood_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return jade_fat_a_blood_2bc0(c);
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// kitana_fatality_b's process: kitana_fat_b_shake three times, no shadow, misc proc 18h, screen_flash, idle
pub fn kitana_fat_b_victim(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::obj::char_long, 0xFFA0_32C0) {
        return;
    }
    c.a[9] = c.mov(c.a[0]);
    if super::call_ptr(c, 0xFFA0_35B0, 0xFFA0_32F0) {  // kitana_fat_b_shake
        return;
    }
    kitana_fat_b_victim_b(c);
}

pub fn kitana_fat_b_victim_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_35B0, 0xFFA0_3310) {  // kitana_fat_b_shake
        return;
    }
    kitana_fat_b_victim_c(c);
}

pub fn kitana_fat_b_victim_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_35B0, 0xFFA0_3330) {  // kitana_fat_b_shake
        return;
    }
    kitana_fat_b_victim_d(c);
}

pub fn kitana_fat_b_victim_d(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA0_3360) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_33B0) {
        return;
    }
    super::pstk_call(c, 0xFFA0_33B0, 0xFFB5_3D80);  // screen_flash
}

pub fn kitana_fat_b_victim_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// sounds 24h and 25h, sound group 9, anim_step, obj_shake 30003h, returns by JUMP
pub fn kitana_fat_b_shake(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFA0_3630) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFA0_3680) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA0_36A0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA0_36D0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0003);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x8);
    super::pstk_call(c, 0xFFA0_3720, 0xFF9B_87F0);  // obj_shake
}

pub fn kitana_fat_b_shake_b(c: &mut Ctx) {
    c.a[0] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.jump = Some(c.a[0]);
}

/// move_fatality_a entry; input B D F F +HK
pub fn kitana_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_37C0, 0xFFA2_74C0);  // fatality_begin
}

pub fn kitana_fatality_a_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x5);
    if c.call(super::fighter::char_anim_alt_at, 0xFFA0_3870) {
        return;
    }
    if c.call(super::obj::push_off_500, 0xFFA0_38A0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA0_38F0) {
        return;
    }
    kitana_fatality_a_c(c);
}

pub fn kitana_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x0005_0004);
    super::pstk_call(c, 0xFFA0_3920, 0xFF9B_B840);  // anim_play_n
}

pub fn kitana_fatality_a_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_3B30);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_39E0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA0_3A10) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA0_3A60) {
        return;
    }
    kitana_fatality_a_e(c);
}

pub fn kitana_fatality_a_e(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_3A80) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// move_fatality_b entry; input D D F U +U+BL+RN
pub fn smoke_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_3AA0, 0xFFA2_74C0);  // fatality_begin
}

pub fn smoke_fatality_b_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_3B40) {  // char_sound_stub2
        return;
    }
    c.a[9] = c.movi(0xF);
    if c.call(super::obj::char_anim_alt, 0xFFA0_3B90) {
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA0_3BA0, 0xFF9B_B540);  // anim_play
}

pub fn smoke_fatality_b_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA0_4090);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_3C60) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_3C90) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA0_3CE0) {
        return;
    }
    smoke_fatality_b_d(c);
}

pub fn smoke_fatality_b_d(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFC4_B9E0);
    if c.call(super::create::obj_create, 0xFFA0_3D50) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[10]);
    if c.call(super::objfx::obj_align_to, 0xFFA0_3DA0) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xFFFF_FFF0);
    if c.call(super::obj::obj_nudge, 0xFFA0_3E00) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_3E30) {
        return;
    }
    c.a[1] = c.movi(0x20);
    c.a[7] = c.movi(0xFFA0_4490);
    if c.call(super::process::process_create, 0xFFA0_3EB0) {
        return;
    }
    let src = c.a[13] + 0x140;
    let dst = c.a[0] + 0x140;
    c.mvm(src, dst, 1);
    let src = c.a[13] + 0x170;
    let dst = c.a[0] + 0x170;
    c.mvm(src, dst, 1);
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.movk(0x2);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_3F50) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA0_3F60, 0xFF9B_B540);  // anim_play
}

pub fn smoke_fatality_b_e(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFA0_4000) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA0_4050) {
        return;
    }
    smoke_fatality_b_f(c);
}

pub fn smoke_fatality_b_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_4070) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// smoke_fatality_b's process: palette, face, anim step FFA1EE50 +60h, moved to the opponent (flipped, char word FFA04310), idle
pub fn smoke_fat_b_place(c: &mut Ctx) {
    if c.call(super::combo::fighter_palette, 0xFFA0_40C0) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA0_40F0) {
        return;
    }
    c.a[0] = c.movi(0xFFA1_EE50);
    if c.call(super::obj::char_long, 0xFFA0_4150) {
        return;
    }
    c.a[9] = c.mov(c.a[0]);
    c.a[9] = c.add(c.a[9], 0x60);
    if c.call(super::anim::anim_step, 0xFFA0_41B0) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA0_41D0) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA0_4200) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA0_4230) {
        return;
    }
    c.a[0] = c.movi(0xFFA0_4310);
    if c.call(super::input::char_word, 0xFFA0_4290) {
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFA0_42E0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// smoke_fatality_b's process: rises (yvel 2.0, +0.2000 a frame) until 80h from floor_y, then the opponent gets smoke_fat_b_land and this object goes
pub fn smoke_fat_b_fall(c: &mut Ctx) {
    c.a[0] = c.movi(0x0002_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    smoke_fat_b_fall_44e0(c);
}

fn smoke_fat_b_fall_44e0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_4530) {
        return;
    }
    smoke_fat_b_fall_b(c);
}

pub fn smoke_fat_b_fall_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x2000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.a[1] = c.abs(c.a[1]);
    c.cmp(c.a[1], 0x80);
    if c.cc(Cc::Hi) {
        return smoke_fat_b_fall_44e0(c);
    }
    c.a[7] = c.movi(0xFFA0_46F0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_4680) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA0_46C0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// smoke_fatality_b's process (as the opponent): a sound, obj_shake, 20h frames, no shadow, misc proc 18h, screen_flash, idle
pub fn smoke_fat_b_land(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFA0_4720) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    c.a[1] = c.movk(0x2);
    c.a[2] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_4770, 0xFF9B_87F0);  // obj_shake
}

pub fn smoke_fat_b_land_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA0_4830) {
        return;
    }
    smoke_fat_b_land_c(c);
}

pub fn smoke_fat_b_land_c(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA0_4860) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_48B0) {
        return;
    }
    super::pstk_call(c, 0xFFA0_48B0, 0xFFB5_3D80);  // screen_flash
}

pub fn smoke_fat_b_land_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// scorpion/smoke fatality_a: the game-flow process (id 5) marked 8000h so screen_reset_hud spares it, id 5 again after
pub fn screen_reset_flow(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0x5);
    if c.call(super::process::process_find, 0xFFA0_58A0) {
        return;
    }
    c.a[1] = c.ld(c.a[0] + 0x20, 0);
    c.a[1] = c.or(c.a[1], 0x8000);
    c.st_(c.a[0] + 0x20, 0, c.a[1]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if c.call(super::hud::screen_reset_hud, 0xFFA0_5950) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.a[1] = c.movi(0x5);
    c.st_(c.a[0] + 0x20, 0, c.a[1]);
}

/// move_fatality_b entry; input U D U U +BL+RN
pub fn liukang_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_6030, 0xFFA2_74C0);  // fatality_begin
}

pub fn liukang_fatality_b_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::char_sound, 0xFFA0_60E0) {
        return;
    }
    c.a[9] = c.movk(0x6);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_6100, 0xFF9B_B630);  // char_anim_alt_pstk
}

pub fn liukang_fatality_b_c(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA0_61A0) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA0_62F0);
    if c.call(super::process::process_create, 0xFFA0_6220) {
        return;
    }
    let src = c.a[13] + 0x140;
    let dst = c.a[0] + 0x140;
    c.mvm(src, dst, 1);
    let src = c.a[13] + 0x170;
    let dst = c.a[0] + 0x170;
    c.mvm(src, dst, 1);
    c.a[0] = c.movi(0x60);
    if c.call(super::process::process_sleep, 0xFFA0_62D0) {
        return;
    }
    liukang_fatality_b_d(c);
}

pub fn liukang_fatality_b_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA0_6B70);
}

/// liukang_fatality_b's process: object FFD44340 above the opponent (floor_y - 1B0h) falls (piece_fall_proc), the opponent gets liukang_fat_b_follow; char sound 8
pub fn liukang_fat_b_drop(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD4_4340);
    if c.call(super::create::obj_create, 0xFFA0_6350) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA0_6380) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x90, 0);
    if c.call(super::objfx::obj_center_at_x, 0xFFA0_63F0) {
        return;
    }
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[0] = c.sub(c.a[0], 0x1B0);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_6490) {
        return;
    }
    c.a[7] = c.movi(0xFFA0_66A0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_64E0) {
        return;
    }
    c.a[1] = c.movi(0x0002_0000);
    c.a[10] = c.movi(0x6000);
    super::pstk_call(c, 0xFFA0_6530, 0xFFA0_D5D0);  // piece_fall_proc
}

pub fn liukang_fat_b_drop_b(c: &mut Ctx) {
    c.a[0] = c.movk(0xD);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movk(0x8);
    if c.call(super::sound::char_sound, 0xFFA0_6610) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFA0_6670) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// liukang_fatality_b's process (as the opponent): camera_follow, 14h frames, a sound, FFA10760
pub fn liukang_fat_b_follow(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F790, 0xFFA0_66D0) {  // camera_follow
        return;
    }
    c.a[0] = c.movi(0x14);
    if c.call(super::process::process_sleep, 0xFFA0_6720) {
        return;
    }
    liukang_fat_b_follow_b(c);
}

pub fn liukang_fat_b_follow_b(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA0_6740) {
        return;
    }
    super::jump_ptr(c, 0xFFA1_0760);
}

/// move_fatality_a entry; input F F D D +LK
pub fn liukang_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_6760, 0xFFA2_74C0);  // fatality_begin
}

pub fn liukang_fatality_a_b(c: &mut Ctx) {
    let src = c.a[8] + 0x90;
    let dst = c.a[13] + 0x290;
    c.mvm(src, dst, 0);
    if c.call(super::obj::push_off_500, 0xFFA0_6820) {
        return;
    }
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA0_6840) {  // opp_set_idle
        return;
    }
    c.a[0] = c.movk(0x7);
    if c.call(super::sound::char_sound, 0xFFA0_6880) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::char_sound, 0xFFA0_68C0) {
        return;
    }
    c.a[9] = c.movk(0x6);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_68E0, 0xFF9B_B630);  // char_anim_alt_pstk
}

pub fn liukang_fatality_a_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA0_6CC0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_69A0) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA0_69D0) {
        return;
    }
    c.a[9] = c.movk(0x5);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_6A00) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_6A10, 0xFF9B_B540);  // anim_play
}

pub fn liukang_fatality_a_d(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA0_6AB0) {
        return;
    }
    c.a[0] = c.movi(0x60);
    if c.call(super::process::process_sleep, 0xFFA0_6B00) {
        return;
    }
    liukang_fatality_a_e(c);
}

pub fn liukang_fatality_a_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::char_sound, 0xFFA0_6B40) {
        return;
    }
    let src = c.a[13] + 0x290;
    let dst = c.a[8] + 0x90;
    c.mvm(src, dst, 0);
    liukang_fatality_a_f(c);
}

pub fn liukang_fatality_a_f(c: &mut Ctx) {
    if c.call(super::obj::flags_clr_20, 0xFFA0_6BA0) {
        return;
    }
    if c.call(super::combo::fighter_palette, 0xFFA0_6BD0) {
        return;
    }
    c.a[9] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_6C00) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_6C10, 0xFF9B_B540);  // anim_play
}

pub fn liukang_fatality_a_g(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_6CA0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// liukang_fatality_a's process: camera_follow, 0Ah frames, FFA1D180
pub fn liukang_fat_a_follow(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F790, 0xFFA0_6CF0) {  // camera_follow
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFA0_6D40) {
        return;
    }
    liukang_fat_a_follow_b(c);
}

pub fn liukang_fat_a_follow_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA1_D180);
}

/// move_fatality_b entry; input RN BL RN BL ^LP+BL+RN
pub fn shang_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_6D60, 0xFFA2_74C0);  // fatality_begin
}

pub fn shang_fatality_b_b(c: &mut Ctx) {
    if c.call(super::obj::obj_flip_x, 0xFFA0_6E00) {
        return;
    }
    c.a[9] = c.movi(0x1B);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_6E40) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_6E50, 0xFF9B_B540);  // anim_play
}

pub fn shang_fatality_b_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA0_7040);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_6F10) {
        return;
    }
    c.a[0] = c.movi(0x90);
    if c.call(super::process::process_sleep, 0xFFA0_6F60) {
        return;
    }
    shang_fatality_b_d(c);
}

pub fn shang_fatality_b_d(c: &mut Ctx) {
    c.a[9] = c.movi(0x1B);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_6F90, 0xFF9B_B630);  // char_anim_alt_pstk
}

pub fn shang_fatality_b_e(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_7020) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// shang_fatality_b's process: char anim 25h, gravity F000h for 2Dh frames, then yvel slowed by 1/8 a frame until small; opponent anim 18h ...
pub fn shang_fat_b_float(c: &mut Ctx) {
    c.a[9] = c.movi(0x25);
    if c.call(super::fighter::char_anim_at, 0xFFA0_7090) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_F000);
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(0x2D);
    if c.call(super::process::process_sleep, 0xFFA0_7120) {
        return;
    }
    shang_fat_b_float_b(c);
}

pub fn shang_fat_b_float_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    shang_fat_b_float_7150(c);
}

fn shang_fat_b_float_7150(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_71A0) {
        return;
    }
    shang_fat_b_float_c(c);
}

pub fn shang_fat_b_float_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 0x3);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0x800);
    if c.cc(Cc::Hi) {
        return shang_fat_b_float_7150(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFA0_7280) {
        return;
    }
    c.a[9] = c.movi(0x18);
    if super::call_ptr(c, 0xFF9B_9360, 0xFFA0_72D0) {  // opp_char_anim_alt
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA0_77D0);
    if c.call(super::process::process_create, 0xFFA0_7350) {
        return;
    }
    c.a[0] = c.movi(0x5);
    if c.call(super::process::process_sleep, 0xFFA0_73A0) {
        return;
    }
    shang_fat_b_float_d(c);
}

pub fn shang_fat_b_float_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    if c.call(super::sound::opp_char_sound, 0xFFA0_73E0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFA0_7430) {
        return;
    }
    shang_fat_b_float_e(c);
}

pub fn shang_fat_b_float_e(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA0_7450) {
        return;
    }
    c.a[9] = c.movi(0x18);
    if super::call_ptr(c, 0xFF9B_9360, 0xFFA0_74A0) {  // opp_char_anim_alt
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA0_74D0) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA0_7500) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA0_7530) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA0_7580) {
        return;
    }
    shang_fat_b_float_f(c);
}

pub fn shang_fat_b_float_f(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[0] = c.sub(c.a[0], 0xB0);
    c.st_(c.a[13] + 0x200, 0, c.a[0]);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x0002_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFA0_7680, 0xFF9B_41E0);  // fighter_jump0
}

pub fn shang_fat_b_float_g(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    if c.call(super::sound::opp_char_sound, 0xFFA0_7730) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_7740, 0xFF9B_B540);  // anim_play
}

pub fn shang_fat_b_float_h(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// shang_fatality_b's process: a copy object at A8 animated (5), yvel D000h, deleted after 40h frames
pub fn shang_fat_b_rise(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    if c.call(super::create::proc_obj_create, 0xFFA0_7810) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA0_7840) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_7870) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.mmfm_sp(&[8]);
    c.a[0] = c.mov(c.a[10]);
    c.a[1] = c.mov(c.a[8]);
    if c.call(super::obj::obj_copy_pos_a1, 0xFFA0_78F0) {
        return;
    }
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_7910, 0xFF9B_B540);  // anim_play
}

pub fn shang_fat_b_rise_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_D000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA0_7A10) {
        return;
    }
    shang_fat_b_rise_c(c);
}

pub fn shang_fat_b_rise_c(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA0_7A50) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// move_fatality_a entry; input D F F D ^LP
pub fn shang_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_7A80, 0xFFA2_74C0);  // fatality_begin
}

pub fn shang_fatality_a_b(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFFA0_7B10) {
        return;
    }
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA0_7B30) {  // opp_set_idle
        return;
    }
    c.a[9] = c.movi(0x1B);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_7B70) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_7B80, 0xFF9B_B540);  // anim_play
}

pub fn shang_fatality_a_c(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA0_8300);
    if c.call(super::process::process_create, 0xFFA0_7C70) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA0_7CC0) {
        return;
    }
    shang_fatality_a_d(c);
}

pub fn shang_fatality_a_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_7CD0, 0xFF9B_B540);  // anim_play
}

pub fn shang_fatality_a_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA0_7D90) {
        return;
    }
    shang_fatality_a_f(c);
}

pub fn shang_fatality_a_f(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.movi(0x32);
    if c.call(super::throw::opp_char_anim, 0xFFA0_7DF0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x360);
    c.a[11] = c.mov(c.a[9]);
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.mmfm_sp(&[9]);
    if super::call_ptr(c, 0xFFA2_7DF0, 0xFFA0_7E80) {  // opp_face
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_7E90, 0xFF9B_C550);  // anim_play_c
}

pub fn shang_fatality_a_g(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA0_80A0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_7F50) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA0_7FA0) {
        return;
    }
    shang_fatality_a_h(c);
}

pub fn shang_fatality_a_h(c: &mut Ctx) {
    if c.call(super::obj::obj_flip_x, 0xFFA0_7FD0) {
        return;
    }
    c.a[9] = c.movk(0x4);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_7FF0, 0xFF9B_B6A0);  // char_anim_pstk
}

pub fn shang_fatality_a_i(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_8080) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// shang_fatality_a's process: misc proc 28h, shake_screen, a sound, set_on_ground, char anim 1Eh's last frame, then FFA27EE0
pub fn shang_fat_a_victim(c: &mut Ctx) {
    c.a[0] = c.movi(0x28);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_80F0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFA0_8150) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA0_8170) {
        return;
    }
    if c.call(super::sound::pick_random_inline4, 0xFFA0_81A0) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFA0_81D0) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFA0_8220) {
        return;
    }
    if c.call(super::misc::anim_last_frame, 0xFFA0_8250) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA0_8280) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xFFFF_FFF6);
    if c.call(super::obj::obj_nudge, 0xFFA0_82E0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// shang_fatality_a's process: shake_screen, char sound 7, object FFC8B5D0 aligned to the fighter ...
pub fn shang_fat_a_obj(c: &mut Ctx) {
    c.a[11] = c.movi(0x0003_0003);
    if c.call(super::attack::shake_screen, 0xFFA0_8360) {
        return;
    }
    c.a[0] = c.movk(0x7);
    if c.call(super::sound::char_sound, 0xFFA0_83A0) {
        return;
    }
    c.a[11] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFC8_B5D0);
    if c.call(super::create::obj_create, 0xFFA0_8410) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA0_8460) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF60);
    c.a[1] = c.movi(0x50);
    if c.call(super::obj::obj_nudge, 0xFFA0_84D0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_8500) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// move_fatality_a entry; input F D D F +LP
pub fn sheeva_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_8530, 0xFFA2_74C0);  // fatality_begin
}

pub fn sheeva_fatality_a_b(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFFA0_85C0) {
        return;
    }
    c.a[9] = c.movk(0x2);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_8600) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA0_8610, 0xFF9B_B540);  // anim_play
}

pub fn sheeva_fatality_a_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA0_86A0) {  // opp_set_idle
        return;
    }
    c.mmtm_sp(&[8, 9]);
    c.a[0] = c.movi(0xFFA0_8A50);
    if c.call(super::misc::call_as_opponent, 0xFFA0_8720) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[9]);
    c.a[0] = c.movi(0xFFFF_FFD0);
    c.a[1] = c.clr();
    if c.call(super::obj::opp_nudge, 0xFFA0_87B0) {
        return;
    }
    c.a[6] = c.movi(0x24);
    if super::call_ptr(c, 0xFFA0_8E40, 0xFFA0_87F0) {  // sheeva_fat_a_pound
        return;
    }
    sheeva_fatality_a_d(c);
}

pub fn sheeva_fatality_a_d(c: &mut Ctx) {
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA0_8820, 0xFF9B_B540);  // anim_play
}

pub fn sheeva_fatality_a_e(c: &mut Ctx) {
    c.a[6] = c.movi(0x20);
    if super::call_ptr(c, 0xFFA0_8E40, 0xFFA0_88D0) {  // sheeva_fat_a_pound
        return;
    }
    sheeva_fatality_a_f(c);
}

pub fn sheeva_fatality_a_f(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA0_88E0, 0xFF9B_B540);  // anim_play
}

pub fn sheeva_fatality_a_g(c: &mut Ctx) {
    c.a[6] = c.movi(0x20);
    if super::call_ptr(c, 0xFFA0_8E40, 0xFFA0_8990) {  // sheeva_fat_a_pound
        return;
    }
    sheeva_fatality_a_h(c);
}

pub fn sheeva_fatality_a_h(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_89B0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA0_89C0, 0xFF9B_B540);  // anim_play
}

pub fn sheeva_fatality_a_i(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// no shadow, anim 47h
pub fn sheeva_fat_a_anim(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA0_8A80) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.movi(0x47);
    if c.call(super::obj::char_anim, 0xFFA0_8AE0) {
        return;
    }
    c.a[9] = c.ld(c.a[9], 1);
    c.a[1] = c.ld(c.a[9], 1);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[6] = c.ld(c.a[10] + 0x140, 0);
    c.a[6] = c.and(c.a[6], 0xFF);
    c.a[6] = c.sll(c.a[6], 0x6);
    c.a[6] = c.add(c.a[6], 0x0105_BB30);
    c.a[6] = c.ld(c.a[6], 1);
    c.a[5] = c.mov(c.a[1]);
    c.a[7] = c.clr();
    if c.call(super::create::obj_create, 0xFFA0_8C00) {
        return;
    }
    c.mmfm_sp(&[1]);
    if c.call(super::image::obj_set_image_keep, 0xFFA0_8C50) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_8C80) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.st_(c.a[0] + 0x140, 1, c.a[8]);
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA0_8D20) {
        return;
    }
    c.a[1] = c.clr();
    c.a[0] = c.movi(0xD);
    if c.call(super::obj::obj_nudge, 0xFFA0_8D80) {
        return;
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFFA0_8DB0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x130, 0);
    c.a[1] = c.ld(0x0105_F460, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
}

/// (loop step) the opponent pushed down by A6 (ypos + A6, height - A6), shake 60008h, sounds, blood_effect 1 as opponent, sleep 10h, JUMP A10
pub fn sheeva_fat_a_pound(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[0] + 0xB0, 0);
    c.a[1] = c.add(c.a[1], c.a[6]);
    c.st_(c.a[0] + 0xB0, 0, c.a[1]);
    c.a[2] = c.ld(c.a[0] + 0x130, 0);
    c.a[2] = c.sub(c.a[2], c.a[6]);
    c.st_(c.a[0] + 0x130, 0, c.a[2]);
    c.a[11] = c.movi(0x0006_0008);
    if c.call(super::attack::shake_screen, 0xFFA0_8F80) {
        return;
    }
    c.a[0] = c.movk(0x5);
    if c.call(super::sound::char_sound, 0xFFA0_8FC0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFA0_9000) {  // opp_sound_group
        return;
    }
    c.a[0] = c.movi(0xFFA0_90C0);
    if c.call(super::misc::call_as_opponent, 0xFFA0_9060) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA0_90B0) {
        return;
    }
    sheeva_fat_a_pound_b(c);
}

pub fn sheeva_fat_a_pound_b(c: &mut Ctx) {
    c.jump = Some(c.a[10]);
}

/// blood_effect 1 (run as the opponent)
pub fn sheeva_fat_a_blood(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    super::jump_ptr(c, 0xFFB0_DF70);  // blood_effect
}

/// move_fatality_b entry; input B F F ^HK
pub fn sheeva_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_9100, 0xFFA2_74C0);  // fatality_begin
}

pub fn sheeva_fatality_b_b(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA0_95B0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_91C0) {
        return;
    }
    if c.call(super::obj::push_off_500, 0xFFA0_91E0) {
        return;
    }
    c.a[9] = c.movk(0x3);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_9210) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_9220, 0xFF9B_B540);  // anim_play
}

pub fn sheeva_fatality_b_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFA0_96B0);
    if c.call(super::attack::opp_char_word, 0xFFA0_92F0) {
        return;
    }
    c.a[1] = c.clr();
    if c.call(super::obj::opp_nudge, 0xFFA0_9330) {
        return;
    }
    if super::call_ptr(c, 0xFFA2_7DF0, 0xFFA0_9350) {  // opp_face
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA0_93A0) {
        return;
    }
    sheeva_fatality_b_d(c);
}

pub fn sheeva_fatality_b_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA0_9830);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_93F0) {
        return;
    }
    c.a[0] = c.movi(0x70);
    if c.call(super::sound::sound_call, 0xFFA0_9440) {
        return;
    }
    c.a[11] = c.movi(0x0005_0007);
    if c.call(super::attack::shake_screen, 0xFFA0_94A0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_94B0, 0xFF9B_B540);  // anim_play
}

pub fn sheeva_fatality_b_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA0_9570) {
        return;
    }
    sheeva_fatality_b_f(c);
}

pub fn sheeva_fatality_b_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_9590) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// sheeva_fatality_b's process: face_opponent, combo_end, char anim 25h one step, then FFA27EE0
pub fn sheeva_fat_b_victim(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFA0_95E0) {
        return;
    }
    if c.call(super::combo::combo_end, 0xFFA0_9610) {
        return;
    }
    c.a[9] = c.movi(0x25);
    if c.call(super::fighter::char_anim_at, 0xFFA0_9660) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA0_9690) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// sheeva_fatality_b's process: a sound, face_opponent, sheeva_fat_b_obj, anim FFA1EE50 +40h (3), idle
pub fn sheeva_fat_b_anim(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA0_9850) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA0_9880) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA0_9A40);
    if c.call(super::process::process_create, 0xFFA0_9900) {
        return;
    }
    c.a[0] = c.movi(0xFFA1_EE50);
    if c.call(super::obj::char_long, 0xFFA0_9960) {
        return;
    }
    c.a[9] = c.mov(c.a[0]);
    c.a[9] = c.add(c.a[9], 0x40);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA0_99A0, 0xFF9B_B540);  // anim_play
}

pub fn sheeva_fat_b_anim_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// sheeva_fatality_b's process: an object from anim FF89CB60's segment (char 0Bh: the next one) at A10, offset from char list FFA17010 (same code as sindel_fat_a_obj)
pub fn sheeva_fat_b_obj(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF89_CB60);
    c.a[0] = c.movi(0xFFA1_7010);
    if c.call(super::obj::char_long, 0xFFA0_9AD0) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::obj::anim_skip_segment, 0xFFA0_9B30) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0xB);
    if c.cc(Cc::Ne) {
        return sheeva_fat_b_obj_9ba0(c);
    }
    c.a[9] = c.add(c.a[9], 0x20);
    sheeva_fat_b_obj_9ba0(c);
}

fn sheeva_fat_b_obj_9ba0(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[9], 1);
    if c.call(super::create::proc_obj_create, 0xFFA0_9BE0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_9C10) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_copy_pos_a1, 0xFFA0_9C60) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.zext(c.a[0], 0);
    c.a[1] = c.sra(c.a[1], 0x10);
    if c.call(super::obj::obj_nudge, 0xFFA0_9CE0) {
        return;
    }
    if c.call(super::misc::anim_last_frame, 0xFFA0_9D10) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA0_9D40) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0xB);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFA2_7EE0);
    }
    if super::call_ptr(c, 0xFFA1_6C70, 0xFFA0_9DC0) {  // sheeva_fat_b_pieces
        return;
    }
    sheeva_fat_b_obj_b(c);
}

pub fn sheeva_fat_b_obj_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_6C70, 0xFFA0_9DE0) {  // sheeva_fat_b_pieces
        return;
    }
    sheeva_fat_b_obj_c(c);
}

pub fn sheeva_fat_b_obj_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_6C70, 0xFFA0_9E00) {  // sheeva_fat_b_pieces
        return;
    }
    sheeva_fat_b_obj_d(c);
}

pub fn sheeva_fat_b_obj_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_6C70, 0xFFA0_9E20) {  // sheeva_fat_b_pieces
        return;
    }
    sheeva_fat_b_obj_e(c);
}

pub fn sheeva_fat_b_obj_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// move_fatality_b entry; input RN BL BL BL HK +HK
pub fn kabal_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_9E50, 0xFFA2_74C0);  // fatality_begin
}

pub fn kabal_fatality_b_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x6);
    if c.call(super::obj::char_anim_alt, 0xFFA0_9F00) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_9F10, 0xFF9B_B540);  // anim_play
}

pub fn kabal_fatality_b_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFA0_9FD0) {
        return;
    }
    kabal_fatality_b_d(c);
}

pub fn kabal_fatality_b_d(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[9]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.movk(0x7);
    if c.call(super::obj::char_anim_alt, 0xFFA0_A040) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    c.a[11] = c.mov(c.a[9]);
    if c.call(super::create::obj_create, 0xFFA0_A090) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA0_A0C0) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA0_A110) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_A140) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.mmfm_sp(&[8]);
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::pstk_call(c, 0xFFA0_A190, 0xFFA0_AC70);  // kabal_fat_b_step
}

pub fn kabal_fatality_b_e(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_A200, 0xFFA0_AC70);  // kabal_fat_b_step
}

pub fn kabal_fatality_b_f(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_A270, 0xFFA0_AC70);  // kabal_fat_b_step
}

pub fn kabal_fatality_b_g(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_A310) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_A320, 0xFFA0_AD40);  // kabal_fat_b_play_b
}

pub fn kabal_fatality_b_h(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.sub(c.a[9], 0x40);
    if c.call(super::anim::anim_step, 0xFFA0_A3F0) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_A420, 0xFFA0_AD40);  // kabal_fat_b_play_b
}

pub fn kabal_fatality_b_i(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFA0_A4E0) {
        return;
    }
    kabal_fatality_b_j(c);
}

pub fn kabal_fatality_b_j(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_A4E0, 0xFFA0_AC70);  // kabal_fat_b_step
}

pub fn kabal_fatality_b_k(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_A550, 0xFFA0_AC70);  // kabal_fat_b_step
}

pub fn kabal_fatality_b_l(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_A5C0, 0xFFA0_AC70);  // kabal_fat_b_step
}

pub fn kabal_fatality_b_m(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9, 10, 11]);
    c.a[7] = c.movi(0xFFA0_A940);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_A6A0) {
        return;
    }
    c.mmfm_sp(&[8, 9, 10, 11]);
    c.a[0] = c.movk(0x9);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_A6F0) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA0_A700, 0xFFA0_AD40);  // kabal_fat_b_play_b
}

pub fn kabal_fatality_b_n(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_A770, 0xFFA0_AC70);  // kabal_fat_b_step
}

pub fn kabal_fatality_b_o(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_A7E0, 0xFFA0_AC70);  // kabal_fat_b_step
}

pub fn kabal_fatality_b_p(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_A850, 0xFFA0_AC70);  // kabal_fat_b_step
}

pub fn kabal_fatality_b_q(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::obj::obj_delete, 0xFFA0_A900) {
        return;
    }
    if c.call(super::misc::finisher_end, 0xFFA0_A920) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// kabal_fatality_b's process: camera_follow, char anim 48h, kabal_fat_b_ghost, a sound, pushed back 1.0 with obj_shake, then FFB5FB00
pub fn kabal_fat_b_victim(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F790, 0xFFA0_A970) {  // camera_follow
        return;
    }
    c.a[9] = c.movi(0x48);
    if c.call(super::fighter::char_anim_at, 0xFFA0_A9C0) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA0_AF20);
    if c.call(super::process::process_create, 0xFFA0_AA40) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA0_AA70) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA0_AA90) {
        return;
    }
    c.a[0] = c.movi(0x0001_0000);
    if c.call(super::obj::set_xvel_back, 0xFFA0_AAF0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0xC);
    super::pstk_call(c, 0xFFA0_AB50, 0xFF9B_87F0);  // obj_shake
}

pub fn kabal_fat_b_victim_b(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFA0_ABF0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFA0_AC40) {
        return;
    }
    kabal_fat_b_victim_c(c);
}

pub fn kabal_fat_b_victim_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_FB00);  // fighter_collapse
}

/// kabal_fatality_b's frame step (FFA0AE60, anim_step, 4 frames)
pub fn kabal_fat_b_step(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_AE60, 0xFFA0_AC90) {  // kabal_fat_b_step_b
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA0_ACC0) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA0_AD10) {
        return;
    }
    kabal_fat_b_step_c(c);
}

pub fn kabal_fat_b_step_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA0_AD30);
}

/// anim_play_b on the A10 object (A11 its script), through the process stack
pub fn kabal_fat_b_play_b(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[8]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[9]); c.wl(a, v); }
    c.a[8] = c.mov(c.a[10]);
    c.a[9] = c.mov(c.a[11]);
    super::pstk_call(c, 0xFFA0_AD80, 0xFF9B_BDE0);  // anim_play_b
}

pub fn kabal_fat_b_play_b_b(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[11] = c.mov(c.a[9]);
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::pstk_ret(c, 0xFFA0_AE50);
}

/// anim_step_b on the A10 object (A11 its script)
pub fn kabal_fat_b_step_b(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.mov(c.a[10]);
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::objfx::anim_step_b, 0xFFA0_AED0) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[11] = c.mov(c.a[9]);
    c.mmfm_sp(&[8, 9]);
}

/// kabal_fatality_b's process: a copy of the fighter (palette from FFA288E0) in anim 48h, xvel -2.0 ...
pub fn kabal_fat_b_ghost(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_9950, 0xFFA0_AF60) {  // char_code_ptr
        return;
    }
    c.a[9] = c.mov(c.a[0]);
    if c.call(super::create::proc_obj_create, 0xFFA0_AFA0) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::animcmd::obj_copy_pos, 0xFFA0_B000) {
        return;
    }
    c.mmfm_sp(&[8]);
    let src = c.a[10] + 0x1F0;
    let dst = c.a[8] + 0x1F0;
    c.mvm(src, dst, 0);
    c.a[0] = c.movi(0xFFA2_88E0);
    if c.call(super::obj::char_long, 0xFFA0_B0B0) {
        return;
    }
    if c.call(super::objfx::obj_set_palette, 0xFFA0_B0E0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_B110) {
        return;
    }
    c.a[9] = c.movi(0x48);
    if c.call(super::fighter::char_anim_at, 0xFFA0_B160) {
        return;
    }
    c.a[0] = c.movi(0xFFFE_0000);
    c.a[1] = c.movk(0x3);
    if c.call(super::objfx::set_xvel_forward, 0xFFA0_B1D0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0xC);
    super::pstk_call(c, 0xFFA0_B230, 0xFF9B_87F0);  // obj_shake
}

pub fn kabal_fat_b_ghost_b(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFA0_B2D0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFA0_B320) {
        return;
    }
    kabal_fat_b_ghost_c(c);
}

pub fn kabal_fat_b_ghost_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x000A_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFA0_B380) {
        return;
    }
    c.a[9] = c.movi(0x46);
    if c.call(super::obj::char_anim, 0xFFA0_B3D0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA0_B3E0, 0xFF9B_B540);  // anim_play
}

pub fn kabal_fat_b_ghost_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// move_fatality_a entry; input D D B F +BL
pub fn kabal_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_B480, 0xFFA2_74C0);  // fatality_begin
}

pub fn kabal_fatality_a_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9A_F790);
    if c.call(super::misc::call_as_opponent, 0xFFA0_B550) {
        return;
    }
    c.a[9] = c.movk(0x5);
    if c.call(super::obj::char_anim_alt, 0xFFA0_B590) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_B5A0, 0xFF9B_B540);  // anim_play
}

pub fn kabal_fatality_a_c(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[9]);
    c.a[9] = c.movk(0x4);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_B650) {  // char_anim_alt_stub
        return;
    }
    c.a[7] = c.movi(0xFFA0_B8B0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_B6A0) {
        return;
    }
    c.st_(c.a[0] + 0x60, 1, c.a[9]);
    c.a[10] = c.movk(0x3);
    kabal_fatality_a_b6d0(c);
}

fn kabal_fatality_a_b6d0(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[11]);
    c.a[0] = c.movk(0x7);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_B710) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_B720, 0xFF9B_B540);  // anim_play
}

pub fn kabal_fatality_a_d(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kabal_fatality_a_b6d0(c);
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_B7B0, 0xFF9B_B540);  // anim_play
}

pub fn kabal_fatality_a_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA0_B870) {
        return;
    }
    kabal_fatality_a_f(c);
}

pub fn kabal_fatality_a_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_B890) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// kabal_fatality_a's process: char anim 25h stepped by FFA0C1F0, moved to the opponent (-D0h, flipped), on the ground ...
pub fn kabal_fat_a_victim(c: &mut Ctx) {
    c.a[9] = c.movi(0x25);
    if c.call(super::obj::char_anim, 0xFFA0_B900) {
        return;
    }
    c.a[0] = c.movi(0xFFA0_C1F0);
    if c.call(super::input::char_word, 0xFFA0_B960) {
        return;
    }
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[9] = c.add(c.a[9], c.a[0]);
    if c.call(super::anim::anim_step, 0xFFA0_B9B0) {
        return;
    }
    c.a[9] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[9] = c.sll(c.a[9], 0x5);
    c.a[9] = c.add(c.a[9], c.a[11]);
    c.a[10] = c.ld(c.a[9], 1);
    if c.call(super::obj::move_to_opponent, 0xFFA0_BA30) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA0_BA60) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF30);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFA0_BAC0) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFA0_BAF0) {
        return;
    }
    if c.call(super::combo::fighter_palette, 0xFFA0_BB20) {
        return;
    }
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[11] = c.mov(c.a[8]);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(1));
    c.a[5] = c.ld(a, 1);
    if c.call(super::create::obj_create, 0xFFA0_BBB0) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA0_BC00) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA0_BC30) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.a[1] = c.movi(0xFF8D_6880);
    if super::call_ptr(c, 0xFFA1_20E0, 0xFFA0_BCA0) {  // finisher_pal_lookup
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_BCD0) {
        return;
    }
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movk(0x8);
    if c.call(super::sound::opp_char_sound, 0xFFA0_BD20) {
        return;
    }
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFA0_BD30, 0xFF9B_BDE0);  // anim_play_b
}

pub fn kabal_fat_a_victim_b(c: &mut Ctx) {
    c.a[9] = c.sub(c.a[9], 0x40);
    kabal_fat_a_victim_bdc0(c);
}

fn kabal_fat_a_victim_bdc0(c: &mut Ctx) {
    if c.call(super::objfx::anim_step_b, 0xFFA0_BDF0) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA0_BE40) {
        return;
    }
    kabal_fat_a_victim_c(c);
}

pub fn kabal_fat_a_victim_c(c: &mut Ctx) {
    c.a[9] = c.sub(c.a[9], 0x40);
    c.cmp(c.a[10], c.a[9]);
    if c.cc(Cc::Ne) {
        return kabal_fat_a_victim_bdc0(c);
    }
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_BEA0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn kabal_fat_a_victim_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0x10);
    super::pstk_call(c, 0xFFA0_BF50, 0xFF9B_87F0);  // obj_shake
}

pub fn kabal_fat_a_victim_e(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[11] = c.movi(0x3E);
    kabal_fat_a_victim_c010(c);
}

fn kabal_fat_a_victim_c010(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_C060) {
        return;
    }
    kabal_fat_a_victim_f(c);
}

pub fn kabal_fat_a_victim_f(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFFF_E000);
    c.st_(c.a[8] + 0x20, 1, c.a[1]);
    let src = c.a[8] + 0x60;
    let dst = c.a[10] + 0x60;
    c.mvm(src, dst, 1);
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return kabal_fat_a_victim_c010(c);
    }
    c.a[0] = c.clr();
    c.st_(c.a[10] + 0x60, 1, c.a[0]);
    if c.call(super::obj::fighter_stop, 0xFFA0_C140) {
        return;
    }
    if c.call(super::obj::flags_no_shadow, 0xFFA0_C170) {
        return;
    }
    c.a[0] = c.movi(0x26);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_C1C0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// move_fatality_b entry; input F F B D +HP
pub fn kunglao_fatality_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9A_F790);
    if c.call(super::misc::call_as_opponent, 0xFFA0_C3D0) {
        return;
    }
    super::pstk_call(c, 0xFFA0_C3D0, 0xFFA2_74C0);  // fatality_begin
}

pub fn kunglao_fatality_b_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x4);
    if c.call(super::fighter::char_anim_alt_at, 0xFFA0_C480) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA0_C4D0) {
        return;
    }
    kunglao_fatality_b_c(c);
}

pub fn kunglao_fatality_b_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_C510) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_C520, 0xFF9B_B540);  // anim_play
}

pub fn kunglao_fatality_b_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA0_C5B0) {  // opp_set_idle
        return;
    }
    c.a[2] = c.clr();
    c.st_(c.a[0] + 0x60, 1, c.a[2]);
    if c.call(super::spear::attached_obj_create, 0xFFA0_C610) {
        return;
    }
    c.a[5] = c.mov(c.a[10]);
    c.a[0] = c.movi(0x40);
    c.a[1] = c.movi(0x60);
    if c.call(super::spear::obj_nudge_a5, 0xFFA0_C690) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objlist::obj_insert, 0xFFA0_C6D0) {
        return;
    }
    c.a[7] = c.movi(0xFFA0_C850);
    if c.call(super::fighter::spawn_side_proc, 0xFFA0_C730) {
        return;
    }
    c.a[0] = c.movi(0xC0);
    if c.call(super::process::process_sleep, 0xFFA0_C780) {
        return;
    }
    kunglao_fatality_b_e(c);
}

pub fn kunglao_fatality_b_e(c: &mut Ctx) {
    c.a[9] = c.movk(0x4);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_C7A0, 0xFF9B_B630);  // char_anim_alt_pstk
}

pub fn kunglao_fatality_b_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_C830) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// kunglao_fatality_b's process: kunglao_fat_hat_fly, kunglao_fat_b_throw, then kunglao_fat_b_hat at 10h, 30h, 60h
pub fn kunglao_fat_b_hats(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_CAC0, 0xFFA0_C870) {  // kunglao_fat_hat_fly
        return;
    }
    super::pstk_call(c, 0xFFA0_C870, 0xFFA0_CD80);  // kunglao_fat_b_throw
}

pub fn kunglao_fat_b_hats_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    super::pstk_call(c, 0xFFA0_C900, 0xFFA0_CB50);  // kunglao_fat_b_hat
}

pub fn kunglao_fat_b_hats_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    super::pstk_call(c, 0xFFA0_C990, 0xFFA0_CB50);  // kunglao_fat_b_hat
}

pub fn kunglao_fat_b_hats_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x60);
    super::pstk_call(c, 0xFFA0_CA20, 0xFFA0_CB50);  // kunglao_fat_b_hat
}

pub fn kunglao_fat_b_hats_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// set_xvel_forward D.0 (rate FFFh)
pub fn kunglao_fat_hat_fly(c: &mut Ctx) {
    c.a[0] = c.movi(0x000D_0000);
    c.a[1] = c.movi(0xFFF);
    if c.call(super::objfx::set_xvel_forward, 0xFFA0_CB40) {
        return;
    }
}

/// flip, y = opponent top + A0, wait until within 0Ah of the opponent's x, then kunglao_fat_b_obj on the opponent
pub fn kunglao_fat_b_hat(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if c.call(super::obj::obj_flip_x, 0xFFA0_CB90) {
        return;
    }
    if super::call_ptr(c, 0xFFA0_CAC0, 0xFFA0_CBB0) {  // kunglao_fat_hat_fly
        return;
    }
    c.a[0] = c.movi(0xFF9B_D210);
    if c.call(super::misc::call_as_opponent, 0xFFA0_CC10) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    kunglao_fat_b_hat_cc60(c);
}

fn kunglao_fat_b_hat_cc60(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_CCB0) {
        return;
    }
    kunglao_fat_b_hat_b(c);
}

pub fn kunglao_fat_b_hat_b(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[1] + 0x90, 0);
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.a[1] = c.abs(c.a[1]);
    c.cmp(c.a[1], 0xA);
    if c.cc(Cc::Hi) {
        return kunglao_fat_b_hat_cc60(c);
    }
    if super::call_ptr(c, 0xFFA1_AFE0, 0xFFA0_CD80) {  // opp_sound_group_9
        return;
    }
    super::jump_ptr(c, 0xFFA0_CD80);  // kunglao_fat_b_throw
}

/// kunglao_fat_b_obj started on the opponent with this xvel, char sound 8, wait until offscreen, stop, sleep 10h
pub fn kunglao_fat_b_throw(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA0_CF80);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_CDD0) {
        return;
    }
    let src = c.a[8] + 0x40;
    let dst = c.a[0] + 0x290;
    c.mvm(src, dst, 1);
    c.a[0] = c.movk(0x8);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_CE40) {  // char_sound_stub2
        return;
    }
    kunglao_fat_b_throw_ce40(c);
}

fn kunglao_fat_b_throw_ce40(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_CE90) {
        return;
    }
    kunglao_fat_b_throw_b(c);
}

pub fn kunglao_fat_b_throw_b(c: &mut Ctx) {
    if c.call(super::misc::obj_offscreen, 0xFFA0_CEC0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return kunglao_fat_b_throw_ce40(c);
    }
    if c.call(super::obj::obj_stop, 0xFFA0_CF00) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA0_CF50) {
        return;
    }
    kunglao_fat_b_throw_c(c);
}

pub fn kunglao_fat_b_throw_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA0_CF70);
}

/// no shadow, char_long FF8C3F00 ...
pub fn kunglao_fat_b_obj(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[11]);
    if c.cc(Cc::Ne) {
        return kunglao_fat_b_obj_d260(c);
    }
    c.a[11] = c.movk(0xA);
    c.a[10] = c.mov(c.a[8]);
    if c.call(super::obj::flags_no_shadow, 0xFFA0_CFF0) {
        return;
    }
    c.a[9] = c.ld(0x0106_08C0, 1);
    c.st_(c.a[13] + 0x2D0, 1, c.a[9]);
    c.a[0] = c.movi(0xFF8C_3F00);
    if c.call(super::obj::char_long, 0xFFA0_D0A0) {
        return;
    }
    kunglao_fat_b_obj_d0a0(c);
}

fn kunglao_fat_b_obj_d0a0(c: &mut Ctx) {
    loop {
        let a = c.a[0];
        c.a[0] = c.a[0].wrapping_add(c.fsize(1));
        c.a[5] = c.ld(a, 1);
        if c.cc(Cc::Eq) {
            return kunglao_fat_b_obj_d230(c);
        }
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[0]);
        if c.call(super::create::obj_create, 0xFFA0_D100) {
            return;
        }
        if super::call_ptr(c, 0xFFA1_1D80, 0xFFA0_D120) {  // finisher_obj_palette
            return;
        }
        c.st_(c.a[9] + 0x20, 1, c.a[8]);
        c.a[9] = c.mov(c.a[8]);
        c.a[1] = c.mov(c.a[10]);
        c.a[0] = c.mov(c.a[8]);
        if c.call(super::objfx::obj_align_to, 0xFFA0_D1A0) {
            return;
        }
        c.st_(c.a[8] + 0xD0, 0, c.a[11]);
        c.a[11] = c.sub(c.a[11], 0x1);
        if c.call(super::objlist::obj_insert_a8, 0xFFA0_D200) {
            return;
        }
        c.mmfm_sp(&[0]);
        continue;
    }
}

fn kunglao_fat_b_obj_d230(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

fn kunglao_fat_b_obj_d260(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA0_D380);
    if c.call(super::process::process_create, 0xFFA0_D300) {
        return;
    }
    let src = c.a[13] + 0x290;
    let dst = c.a[0] + 0x60;
    c.mvm(src, dst, 1);
    let src = c.a[8] + 0x20;
    let dst = c.a[13] + 0x2D0;
    c.mvm(src, dst, 1);
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// two piece_fall_proc drops (yvel 0, then -2.0; gravity 6000h), xvel halved each, then die
pub fn kunglao_fat_b_pieces(c: &mut Ctx) {
    c.a[11] = c.sra(c.a[11], 0x1);
    c.st_(c.a[8] + 0x40, 1, c.a[11]);
    c.a[1] = c.clr();
    c.a[10] = c.movi(0x6000);
    super::pstk_call(c, 0xFFA0_D3E0, 0xFFA0_D5D0);  // piece_fall_proc
}

pub fn kunglao_fat_b_pieces_b(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFFA0_D480) {
        return;
    }
    c.a[11] = c.sra(c.a[11], 0x1);
    c.st_(c.a[8] + 0x40, 1, c.a[11]);
    c.a[1] = c.movi(0xFFFE_0000);
    c.a[10] = c.movi(0x6000);
    super::pstk_call(c, 0xFFA0_D500, 0xFFA0_D5D0);  // piece_fall_proc
}

pub fn kunglao_fat_b_pieces_c(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFFA0_D5A0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// yvel A1, then each frame yvel + A10 (gravity) ... (fatality pieces)
pub fn piece_fall_proc(c: &mut Ctx) {
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    piece_fall_proc_d5f0(c);
}

fn piece_fall_proc_d5f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_D640) {
        return;
    }
    piece_fall_proc_b(c);
}

pub fn piece_fall_proc_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], c.a[10]);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    if c.cc(Cc::Mi) {
        return piece_fall_proc_d5f0(c);
    }
    c.a[0] = c.ld(c.a[8] + 0x130, 0);
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[2] = c.ld(0x0105_F460, 0);
    c.cmp(c.a[0], c.a[2]);
    if c.cc(Cc::Lt) {
        return piece_fall_proc_d5f0(c);
    }
    if c.call(super::obj::obj_stop, 0xFFA0_D770) {
        return;
    }
    super::pstk_ret(c, 0xFFA0_D790);
}

/// move_fatality_a entry; input RN BL RN BL +D+HP
pub fn kunglao_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_D7A0, 0xFFA2_74C0);  // fatality_begin
}

pub fn kunglao_fatality_a_b(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFFA0_D830) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_D860) {  // char_sound_stub2
        return;
    }
    super::pstk_call(c, 0xFFA0_D860, 0xFFA0_DE60);  // kunglao_fat_a_anim
}

pub fn kunglao_fatality_a_c(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0020);
    if c.call(super::attack::shake_screen, 0xFFA0_D930) {
        return;
    }
    c.a[7] = c.movi(0xFFA0_DBC0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_D980) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA0_DF00);
    if c.call(super::process::process_create, 0xFFA0_DA00) {
        return;
    }
    c.a[9] = c.movk(0x3);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_DA40) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movi(0x0003_0030);
    super::pstk_call(c, 0xFFA0_DA70, 0xFF9B_B840);  // anim_play_n
}

pub fn kunglao_fatality_a_d(c: &mut Ctx) {
    if c.call(super::combo::fighter_palette, 0xFFA0_DB10) {
        return;
    }
    super::pstk_call(c, 0xFFA0_DB10, 0xFFA0_DE60);  // kunglao_fat_a_anim
}

pub fn kunglao_fatality_a_e(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_DBA0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// kunglao_fatality_a's process: drawn behind, speeds up toward the opponent (0.4000 + 0.2000 a frame) until 8 away, then misc proc 24h, idle
pub fn kunglao_fat_a_close_in(c: &mut Ctx) {
    if c.call(super::combo::fighter_palette, 0xFFA0_DBF0) {
        return;
    }
    if c.call(super::input::draw_behind, 0xFFA0_DC20) {
        return;
    }
    c.a[10] = c.movi(0x4000);
    kunglao_fat_a_close_in_dc40(c);
}

fn kunglao_fat_a_close_in_dc40(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_DC90) {
        return;
    }
    kunglao_fat_a_close_in_b(c);
}

pub fn kunglao_fat_a_close_in_b(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0x2000);
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::obj::set_xvel_toward, 0xFFA0_DCF0) {
        return;
    }
    if c.call(super::obj::x_distance, 0xFFA0_DD20) {
        return;
    }
    c.cmp(c.a[3], 0x8);
    if c.cc(Cc::Hi) {
        return kunglao_fat_a_close_in_dc40(c);
    }
    if c.call(super::obj::flags_no_shadow, 0xFFA0_DD80) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFA0_DDB0) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA0_DDE0) {
        return;
    }
    c.a[0] = c.movi(0x24);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_DE30) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// alt anim 2, anim_play_n 10020h
pub fn kunglao_fat_a_anim(c: &mut Ctx) {
    c.a[9] = c.movk(0x2);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_DEA0) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movi(0x0001_0020);
    super::jump_ptr(c, 0xFF9B_B840);  // anim_play_n
}

/// kunglao_fatality_a's process: char sounds 6 and 7 every 40h frames
pub fn kunglao_fat_a_sounds(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_DF30) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x7);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA0_DF60) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA0_DFB0) {
        return;
    }
    kunglao_fat_a_sounds_b(c);
}

pub fn kunglao_fat_a_sounds_b(c: &mut Ctx) {
    kunglao_fat_a_sounds(c);
}

/// move_fatality_b entry; input D D U D +HP+BL
pub fn cyrax_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_DFC0, 0xFFA2_74C0);  // fatality_begin
}

pub fn cyrax_fatality_b_b(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFFA0_E050) {
        return;
    }
    c.a[9] = c.movi(0xE);
    if c.call(super::fighter::char_anim_alt_at, 0xFFA0_E0A0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA0_E0F0) {
        return;
    }
    cyrax_fatality_b_c(c);
}

pub fn cyrax_fatality_b_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_F1F0, 0xFFA0_E110) {  // cyrax_fat_sounds
        return;
    }
    c.a[0] = c.movi(0x0002_0010);
    super::pstk_call(c, 0xFFA0_E140, 0xFF9B_B840);  // anim_play_n
}

pub fn cyrax_fatality_b_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x0001_0010);
    super::pstk_call(c, 0xFFA0_E1E0, 0xFF9B_B840);  // anim_play_n
}

pub fn cyrax_fatality_b_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_F1F0, 0xFFA0_E270) {  // cyrax_fat_sounds
        return;
    }
    c.a[9] = c.movi(0xE);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA0_E2C0) {
        return;
    }
    c.a[0] = c.movi(0x0001_0010);
    super::pstk_call(c, 0xFFA0_E2F0, 0xFF9B_B840);  // anim_play_n
}

pub fn cyrax_fatality_b_f(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_F1F0, 0xFFA0_E380) {  // cyrax_fat_sounds
        return;
    }
    c.a[9] = c.movi(0xE);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA0_E3D0) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA0_E400) {
        return;
    }
    c.a[10] = c.movk(0x1);
    c.a[0] = c.movk(0x2);
    if c.call(super::anim::anim_set_rate, 0xFFA0_E450) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_E000);
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    cyrax_fatality_b_e490(c);
}

fn cyrax_fatality_b_e490(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_F0F0, 0xFFA0_E4B0) {  // cyrax_fat_b_tick
        return;
    }
    cyrax_fatality_b_g(c);
}

pub fn cyrax_fatality_b_g(c: &mut Ctx) {
    if c.call(super::obj::height_above_ground, 0xFFA0_E4E0) {
        return;
    }
    c.cmp(c.a[0], 0x60);
    if c.cc(Cc::Lo) {
        return cyrax_fatality_b_e490(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFA0_E540) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[0] + 0x90, 0);
    c.st_(c.a[8] + 0x90, 0, c.a[1]);
    if c.call(super::animcmd::obj_flip_y, 0xFFA0_E5D0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    cyrax_fatality_b_e620(c);
}

fn cyrax_fatality_b_e620(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_F0F0, 0xFFA0_E640) {  // cyrax_fat_b_tick
        return;
    }
    cyrax_fatality_b_h(c);
}

pub fn cyrax_fatality_b_h(c: &mut Ctx) {
    if c.call(super::obj::height_above_ground, 0xFFA0_E670) {
        return;
    }
    c.cmp(c.a[0], 0x0);
    if c.cc(Cc::Gt) {
        return cyrax_fatality_b_e620(c);
    }
    c.a[10] = c.movk(0x14);
    c.a[7] = c.movi(0xFFA0_EB10);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_E700) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.st_(c.a[13] + 0x2B0, 0, c.a[0]);
    cyrax_fatality_b_e780(c);
}

fn cyrax_fatality_b_e780(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_F0F0, 0xFFA0_E7A0) {  // cyrax_fat_b_tick
        return;
    }
    cyrax_fatality_b_i(c);
}

pub fn cyrax_fatality_b_i(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x2B0, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return cyrax_fatality_b_e840(c);
    }
    c.a[0] = c.movi(0x23);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_E830) {
        return;
    }
    c.a[0] = c.movk(0xE);
    cyrax_fatality_b_e840(c);
}

fn cyrax_fatality_b_e840(c: &mut Ctx) {
    c.st_(c.a[13] + 0x2B0, 0, c.a[0]);
    if c.call(super::obj::height_above_ground, 0xFFA0_E890) {
        return;
    }
    c.cmp(c.a[0], 0xFFFF_FF80);
    if c.cc(Cc::Gt) {
        return cyrax_fatality_b_e780(c);
    }
    cyrax_fatality_b_e8c0(c);
}

fn cyrax_fatality_b_e8c0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA0_F0F0, 0xFFA0_E8E0) {  // cyrax_fat_b_tick
        return;
    }
    cyrax_fatality_b_j(c);
}

pub fn cyrax_fatality_b_j(c: &mut Ctx) {
    if c.call(super::obj::height_above_ground, 0xFFA0_E910) {
        return;
    }
    c.cmp(c.a[0], 0xFFFF_FED6);
    if c.cc(Cc::Gt) {
        return cyrax_fatality_b_e8c0(c);
    }
    if c.call(super::obj::obj_stop, 0xFFA0_E970) {
        return;
    }
    if c.call(super::combo::combo_end, 0xFFA0_E9A0) {
        return;
    }
    if c.call(super::misc::move_begin, 0xFFA0_E9D0) {
        return;
    }
    if c.call(super::obj::flags_no_shadow, 0xFFA0_EA00) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA0_EA30) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFA0_EA60) {
        return;
    }
    super::pstk_call(c, 0xFFA0_EA60, 0xFFA5_9400);  // cyrax_parts_proc
}

pub fn cyrax_fatality_b_k(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_EAF0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// cyrax_fatality_b's process: shake_screen, no shadow, one object per body part (char list FF8C3F00), each a cyrax_fat_b_part 10h + 0Ah * n frames
pub fn cyrax_fat_b_explode(c: &mut Ctx) {
    c.a[11] = c.movi(0x0006_0020);
    if c.call(super::attack::shake_screen, 0xFFA0_EB70) {
        return;
    }
    if c.call(super::combo::combo_end, 0xFFA0_EBA0) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    if c.call(super::obj::flags_no_shadow, 0xFFA0_EBE0) {
        return;
    }
    c.a[0] = c.movi(0xFF8C_3F00);
    if c.call(super::obj::char_long, 0xFFA0_EC40) {
        return;
    }
    c.a[6] = c.movk(0xA);
    c.a[11] = c.movi(0x10);
    cyrax_fat_b_explode_ec70(c);
}

fn cyrax_fat_b_explode_ec70(c: &mut Ctx) {
    loop {
        let a = c.a[0];
        c.a[0] = c.a[0].wrapping_add(c.fsize(1));
        c.a[5] = c.ld(a, 1);
        if c.cc(Cc::Eq) {
            return cyrax_fat_b_explode_ee00(c);
        }
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[0]);
        if c.call(super::create::obj_create, 0xFFA0_ECD0) {
            return;
        }
        if super::call_ptr(c, 0xFFA1_1D80, 0xFFA0_ECF0) {  // finisher_obj_palette
            return;
        }
        c.st_(c.a[8] + 0xD0, 0, c.a[6]);
        c.a[6] = c.sub(c.a[6], 0x1);
        c.a[1] = c.movi(0x201);
        c.a[7] = c.movi(0xFFA0_EFD0);
        if c.call(super::process::process_create, 0xFFA0_EDA0) {
            return;
        }
        c.st_(c.a[0] + 0x60, 1, c.a[11]);
        c.a[11] = c.add(c.a[11], 0xA);
        c.mmfm_sp(&[0]);
        continue;
    }
}

fn cyrax_fat_b_explode_ee00(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::sound::sound_group_9, 0xFFA0_EE30) {
        return;
    }
    c.a[10] = c.movk(0xA);
    cyrax_fat_b_explode_ee40(c);
}

fn cyrax_fat_b_explode_ee40(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA0_EE90) {
        return;
    }
    cyrax_fat_b_explode_b(c);
}

pub fn cyrax_fat_b_explode_b(c: &mut Ctx) {
    c.btst(c.a[10], 0x0);
    if c.cc(Cc::Eq) {
        return cyrax_fat_b_explode_ef60(c);
    }
    c.a[0] = c.movi(0x2E);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_EF00) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.add(c.a[0], 0xA);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    cyrax_fat_b_explode_ef60(c);
}

fn cyrax_fat_b_explode_ef60(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFFA0_EF90) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cyrax_fat_b_explode_ee40(c);
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// cyrax_fatality_b's process: a body part object at A10 for A11 frames, then deleted, FFA27C60
pub fn cyrax_fat_b_part(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA0_F020) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA0_F050) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::process::process_sleep, 0xFFA0_F090) {
        return;
    }
    cyrax_fat_b_part_b(c);
}

pub fn cyrax_fat_b_part_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA0_F0D0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7C60);
}

/// (loop step) sleep 1, every 20h frames cyrax_fat_sounds, anim_tick, JUMP A11
pub fn cyrax_fat_b_tick(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA0_F160) {
        return;
    }
    cyrax_fat_b_tick_b(c);
}

pub fn cyrax_fat_b_tick_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return cyrax_fat_b_tick_f1b0(c);
    }
    c.a[10] = c.movi(0x20);
    if super::call_ptr(c, 0xFFA0_F1F0, 0xFFA0_F1B0) {  // cyrax_fat_sounds
        return;
    }
    cyrax_fat_b_tick_f1b0(c);
}

fn cyrax_fat_b_tick_f1b0(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA0_F1E0) {
        return;
    }
    c.jump = Some(c.a[11]);
}

/// char sounds 1Dh, 1Eh
pub fn cyrax_fat_sounds(c: &mut Ctx) {
    c.a[0] = c.movi(0x1D);
    if c.call(super::sound::char_sound, 0xFFA0_F240) {
        return;
    }
    c.a[0] = c.movi(0x1E);
    super::jump_ptr(c, 0xFFB5_A5F0);  // char_sound
}

/// move_fatality_a entry; input D D F U +RN+BL
pub fn cyrax_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_F290, 0xFFA2_74C0);  // fatality_begin
}

pub fn cyrax_fatality_a_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1B);
    if c.call(super::sound::char_sound, 0xFFA0_F350) {
        return;
    }
    c.a[9] = c.movi(0xD);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_F390) {  // char_anim_alt_stub
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA0_F3A0, 0xFF9B_B540);  // anim_play
}

pub fn cyrax_fatality_a_c(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[9]);
    c.a[0] = c.movk(0x4);
    if super::call_ptr(c, 0xFFA0_F960, 0xFFA0_F450) {  // cyrax_fat_a_anim
        return;
    }
    cyrax_fatality_a_d(c);
}

pub fn cyrax_fatality_a_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if super::call_ptr(c, 0xFFA0_F960, 0xFFA0_F480) {  // cyrax_fat_a_anim
        return;
    }
    cyrax_fatality_a_e(c);
}

pub fn cyrax_fatality_a_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if super::call_ptr(c, 0xFFA0_F960, 0xFFA0_F4B0) {  // cyrax_fat_a_anim
        return;
    }
    cyrax_fatality_a_f(c);
}

pub fn cyrax_fatality_a_f(c: &mut Ctx) {
    c.a[9] = c.movi(0xD);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA0_F4F0) {  // char_anim_alt_stub
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA0_F520) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA0_F550) {
        return;
    }
    if c.call(super::obj::delete_attached_obj, 0xFFA0_F580) {
        return;
    }
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Eq) {
        return cyrax_fatality_a_f5f0(c);
    }
    if c.call(super::obj::obj_flip_x, 0xFFA0_F5F0) {
        return;
    }
    cyrax_fatality_a_f5f0(c);
}

fn cyrax_fatality_a_f5f0(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA0_F600, 0xFF9B_B540);  // anim_play
}

pub fn cyrax_fatality_a_g(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[9]);
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA0_F960, 0xFFA0_F6B0) {  // cyrax_fat_a_anim
        return;
    }
    cyrax_fatality_a_h(c);
}

pub fn cyrax_fatality_a_h(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA0_F960, 0xFFA0_F6E0) {  // cyrax_fat_a_anim
        return;
    }
    cyrax_fatality_a_i(c);
}

pub fn cyrax_fatality_a_i(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA0_F960, 0xFFA0_F710) {  // cyrax_fat_a_anim
        return;
    }
    cyrax_fatality_a_j(c);
}

pub fn cyrax_fatality_a_j(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA0_F960, 0xFFA0_F740) {  // cyrax_fat_a_anim
        return;
    }
    cyrax_fatality_a_k(c);
}

pub fn cyrax_fatality_a_k(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA0_F960, 0xFFA0_F770) {  // cyrax_fat_a_anim
        return;
    }
    cyrax_fatality_a_l(c);
}

pub fn cyrax_fatality_a_l(c: &mut Ctx) {
    c.a[0] = c.movi(0x22);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_F7C0) {
        return;
    }
    let src = c.a[13] + 0x140;
    let dst = c.a[0] + 0x140;
    c.mvm(src, dst, 1);
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA0_F810) {  // opp_set_idle
        return;
    }
    if c.call(super::obj::delete_attached_obj, 0xFFA0_F840) {
        return;
    }
    if c.call(super::obj::flags_no_shadow, 0xFFA0_F870) {
        return;
    }
    c.a[0] = c.movi(0xFF9B_0550);
    if c.call(super::misc::call_as_opponent, 0xFFA0_F8D0) {
        return;
    }
    c.a[0] = c.movi(0x80);
    if c.call(super::process::process_sleep, 0xFFA0_F920) {
        return;
    }
    cyrax_fatality_a_m(c);
}

pub fn cyrax_fatality_a_m(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_F940) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// anim_play of A11, then back (cyrax_fatality_a)
pub fn cyrax_fat_a_anim(c: &mut Ctx) {
    c.mmfm_sp(&[1]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[1]);
    c.a[9] = c.mov(c.a[11]);
    super::pstk_call(c, 0xFFA0_F9A0, 0xFF9B_B540);  // anim_play
}

pub fn cyrax_fat_a_anim_b(c: &mut Ctx) {
    c.a[1] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.jump = Some(c.a[1]);
}

/// move_fatality_b entry; input RN BL RN RN LK +LK
pub fn jax_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_FA40, 0xFFA2_74C0);  // fatality_begin
}

/// jax_fatality_b_body's process: 6 frames, face, camera_scroll_to the body, 40h frames, a sound, char anim 48h ...
pub fn jax_fat_b_body_anim(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFA1_0920) {
        return;
    }
    jax_fat_b_body_anim_b(c);
}

pub fn jax_fat_b_body_anim_b(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFA1_0950) {
        return;
    }
    c.a[11] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.clr();
    c.a[0] = c.movi(0xB0);
    if c.call(super::obj::obj_nudge, 0xFFA1_09D0) {
        return;
    }
    c.a[9] = c.ld(c.a[8] + 0x90, 0);
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Ne) {
        return jax_fat_b_body_anim_0a50(c);
    }
    c.a[9] = c.sub(c.a[9], 0x18F);
    jax_fat_b_body_anim_0a50(c);
}

fn jax_fat_b_body_anim_0a50(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F6E0, 0xFFA1_0A80) {  // camera_scroll_to
        return;
    }
    c.st_(c.a[8] + 0x90, 0, c.a[11]);
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA1_0AF0) {
        return;
    }
    jax_fat_b_body_anim_c(c);
}

pub fn jax_fat_b_body_anim_c(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA1_0B10) {
        return;
    }
    c.a[9] = c.movi(0x48);
    if c.call(super::fighter::char_anim_at, 0xFFA1_0B60) {
        return;
    }
    c.a[0] = c.movi(0x4);
    c.a[1] = c.movi(0x3);
    c.a[2] = c.movi(0x9);
    super::pstk_call(c, 0xFFA1_0BC0, 0xFF9B_87F0);  // obj_shake
}

pub fn jax_fat_b_body_anim_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// ypos = floor_y - (*A5(10h) << 8) / (A9 >> 16)
pub fn jax_fat_b_y(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[5] + 0x10, 0);
    c.a[10] = c.sll(c.a[10], 0x8);
    c.a[1] = c.mov(c.a[10]);
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.srl(c.a[3], 0x10);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
}

/// A1 = (*A5 << 8) / (A9 & FFFFh)
pub fn jax_fat_b_x(c: &mut Ctx) {
    c.a[11] = c.ld(c.a[5], 0);
    c.a[11] = c.sll(c.a[11], 0x8);
    c.a[1] = c.mov(c.a[11]);
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.zext(c.a[3], 0);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
}

/// move_fatality_a entry; input U D F U ^BL
pub fn jax_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_0DC0, 0xFFA2_74C0);  // fatality_begin
}

pub fn jax_fatality_a_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    if c.call(super::sound::char_sound, 0xFFA1_0E70) {
        return;
    }
    c.a[9] = c.movi(0x0005_0003);
    super::pstk_call(c, 0xFFA1_0EA0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn jax_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA1_0F60) {
        return;
    }
    jax_fatality_a_d(c);
}

pub fn jax_fatality_a_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA1_12C0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_0FB0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0020);
    super::pstk_call(c, 0xFFA1_0FE0, 0xFF9B_B840);  // anim_play_n
}

pub fn jax_fatality_a_e(c: &mut Ctx) {
    c.a[9] = c.movk(0x3);
    if c.call(super::obj::char_anim_alt, 0xFFA1_1090) {
        return;
    }
    if c.call(super::misc::anim_last_frame, 0xFFA1_10C0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA1_10F0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA1_1140) {
        return;
    }
    jax_fatality_a_f(c);
}

pub fn jax_fatality_a_f(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA1_1650);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_1190) {
        return;
    }
    c.a[9] = c.movk(0x3);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA1_11D0) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA1_1200) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_1210, 0xFF9B_B540);  // anim_play
}

pub fn jax_fatality_a_g(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_12A0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// jax_fatality_a's process: a sound, camera ground flag, shake_screen, char anim 20h, yvel -2.0, misc proc 20h, a random sound ...
pub fn jax_fat_a_anim(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA1_12E0) {
        return;
    }
    if c.call(super::obj::flags_set_cam_ground, 0xFFA1_1310) {
        return;
    }
    c.a[11] = c.movi(0x0004_000E);
    if c.call(super::attack::shake_screen, 0xFFA1_1370) {
        return;
    }
    c.a[11] = c.movk(0x1);
    c.a[10] = c.mov(c.a[11]);
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFA1_13E0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFA1_1430) {
        return;
    }
    jax_fat_a_anim_1430(c);
}

fn jax_fat_a_anim_1430(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFE_0000);
    jax_fat_a_anim_1460(c);
}

fn jax_fat_a_anim_1460(c: &mut Ctx) {
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA1_14D0) {
        return;
    }
    jax_fat_a_anim_b(c);
}

pub fn jax_fat_a_anim_b(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return jax_fat_a_anim_1550(c);
    }
    c.a[11] = c.movi(0x1E);
    c.a[0] = c.movi(0x20);
    if c.call(super::combo::spawn_misc_proc, 0xFFA1_1550) {
        return;
    }
    jax_fat_a_anim_1550(c);
}

fn jax_fat_a_anim_1550(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return jax_fat_a_anim_15a0(c);
    }
    if c.call(super::sound::pick_random_inline4, 0xFFA1_1590) {
        return;
    }
    c.a[10] = c.movk(0x9);
    jax_fat_a_anim_15a0(c);
}

fn jax_fat_a_anim_15a0(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA1_15D0) {
        return;
    }
    if c.call(super::obj::height_above_ground, 0xFFA1_1600) {
        return;
    }
    c.cmp(c.a[0], 0x40);
    if c.cc(Cc::Lo) {
        return jax_fat_a_anim_1430(c);
    }
    c.a[0] = c.clr();
    jax_fat_a_anim_1460(c);
}

/// jax_fatality_a's process: no shadow, one object per body part (char list FF8C3F00), each a jax_fat_a_part
pub fn jax_fat_a_explode(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    if c.call(super::obj::flags_no_shadow, 0xFFA1_1690) {
        return;
    }
    c.a[0] = c.movi(0xFF8C_3F00);
    if c.call(super::obj::char_long, 0xFFA1_16F0) {
        return;
    }
    c.a[11] = c.movk(0xA);
    jax_fat_a_explode_1700(c);
}

fn jax_fat_a_explode_1700(c: &mut Ctx) {
    loop {
        let a = c.a[0];
        c.a[0] = c.a[0].wrapping_add(c.fsize(1));
        c.a[5] = c.ld(a, 1);
        if c.cc(Cc::Eq) {
            return super::jump_ptr(c, 0xFFA2_7EE0);
        }
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[0]);
        if c.call(super::create::obj_create, 0xFFA1_1770) {
            return;
        }
        if super::call_ptr(c, 0xFFA1_1D80, 0xFFA1_1790) {  // finisher_obj_palette
            return;
        }
        c.st_(c.a[8] + 0xD0, 0, c.a[11]);
        c.a[11] = c.sub(c.a[11], 0x1);
        c.a[1] = c.movi(0x201);
        c.a[7] = c.movi(0xFFA1_1870);
        if c.call(super::process::process_create, 0xFFA1_1840) {
            return;
        }
        c.mmfm_sp(&[0]);
        continue;
    }
}

/// jax_fatality_a's process: a body part at A10, after 20h-40h frames falls to floor_y (fighter_fall), a sound ...
pub fn jax_fat_a_part(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA1_18C0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA1_18F0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.a[1] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFA1_1960) {  // random_range
        return;
    }
    if c.call(super::process::process_sleep, 0xFFA1_1990) {
        return;
    }
    jax_fat_a_part_b(c);
}

pub fn jax_fat_a_part_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_F460, 0);
    c.st_(c.a[13] + 0x200, 0, c.a[0]);
    c.a[0] = c.movi(0xFFF);
    c.a[1] = c.clr();
    c.a[6] = c.clr();
    c.a[9] = c.clr();
    c.a[10] = c.movi(0x6000);
    super::pstk_call(c, 0xFFA1_1A50, 0xFF9B_48E0);  // fighter_fall
}

pub fn jax_fat_a_part_c(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFFA1_1AF0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movi(0x0001_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFA1_1B80) {  // random_range
        return;
    }
    c.a[2] = c.ld(0x0105_B950, 1);
    if c.cc(Cc::Mi) {
        return jax_fat_a_part_1bd0(c);
    }
    c.a[0] = c.neg(c.a[0]);
    jax_fat_a_part_1bd0(c);
}

fn jax_fat_a_part_1bd0(c: &mut Ctx) {
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.a[0] = c.movi(0xFFF);
    c.a[1] = c.movi(0xFFFC_0000);
    c.a[6] = c.clr();
    c.a[9] = c.clr();
    c.a[10] = c.movi(0x6000);
    super::pstk_call(c, 0xFFA1_1C80, 0xFF9B_48E0);  // fighter_fall
}

pub fn jax_fat_a_part_d(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFFA1_1D20) {
        return;
    }
    if c.call(super::obj::obj_stop, 0xFFA1_1D50) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// A1 = (char, palette) list ending negative: the entry for char A0 -> obj_set_palette
pub fn finisher_pal_lookup(c: &mut Ctx) {
    loop {
        c.a[3] = c.ld(c.a[1] + 0x10, 1);
        c.a[2] = c.ld(c.a[1], 0);
        if c.cc(Cc::Mi) {
            return;
        }
        c.a[1] = c.add(c.a[1], 0x30);
        c.cmp(c.a[2], c.a[0]);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[0] = c.mov(c.a[3]);
        if c.call(super::objfx::obj_set_palette, 0xFFA1_21A0) {
            return;
        }
        return;
    }
}

/// move_fatality_b entry; input F F F B +BL
pub fn sektor_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_5010, 0xFFA2_74C0);  // fatality_begin
}

pub fn sektor_fatality_b_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x0005_000A);
    super::pstk_call(c, 0xFFA1_50B0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn sektor_fatality_b_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA1_D0B0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_5170) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA1_51C0) {
        return;
    }
    sektor_fatality_b_d(c);
}

pub fn sektor_fatality_b_d(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFA1_51F0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA1_5240) {
        return;
    }
    sektor_fatality_b_e(c);
}

pub fn sektor_fatality_b_e(c: &mut Ctx) {
    c.a[9] = c.movk(0xA);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA1_5280) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_5290, 0xFF9B_B540);  // anim_play
}

pub fn sektor_fatality_b_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    if c.call(super::process::process_sleep, 0xFFA1_5350) {
        return;
    }
    sektor_fatality_b_g(c);
}

pub fn sektor_fatality_b_g(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_5370) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// move_fatality_b entry; input RN RN BL RN BL +BL
pub fn sindel_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_5390, 0xFFA2_74C0);  // fatality_begin
}

pub fn sindel_fatality_b_b(c: &mut Ctx) {
    c.a[9] = c.movi(0xA);
    if super::call_ptr(c, 0xFFA2_7F40, 0xFFA1_5450) {  // char_anim_alt_stub
        return;
    }
    c.a[7] = c.movi(0xFFA1_56D0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_54A0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_54B0, 0xFF9B_B540);  // anim_play
}

pub fn sindel_fatality_b_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA1_5570) {
        return;
    }
    sindel_fatality_b_d(c);
}

pub fn sindel_fatality_b_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA1_5840);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_55C0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA1_55D0, 0xFF9B_B540);  // anim_play
}

pub fn sindel_fatality_b_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA1_5690) {
        return;
    }
    sindel_fatality_b_f(c);
}

pub fn sindel_fatality_b_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_56B0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// sindel_fatality_b's process: moves back 4.0 until 98h from the opponent, then stops, idle
pub fn sindel_fat_b_back_off(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFA1_5730) {
        return;
    }
    sindel_fat_b_back_off_5730(c);
}

fn sindel_fat_b_back_off_5730(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA1_5780) {
        return;
    }
    sindel_fat_b_back_off_b(c);
}

pub fn sindel_fat_b_back_off_b(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFA1_57B0) {
        return;
    }
    c.cmp(c.a[3], 0x98);
    if c.cc(Cc::Lo) {
        return sindel_fat_b_back_off_5730(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFA1_5810) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// sound group 9, camera_follow, victim sounds, shake 50020h, misc 25h (sindel_fatality_b,
pub fn shake_burst_25(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA1_5860) {
        return;
    }
    if super::call_ptr(c, 0xFF9A_F790, 0xFFA1_5890) {  // camera_follow
        return;
    }
    c.a[0] = c.movk(0x7);
    if c.call(super::sound::opp_char_sound, 0xFFA1_58D0) {
        return;
    }
    c.a[0] = c.movk(0x8);
    if c.call(super::sound::opp_char_sound, 0xFFA1_5910) {
        return;
    }
    c.a[11] = c.movi(0x0005_0020);
    if c.call(super::attack::shake_screen, 0xFFA1_5970) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::combo::spawn_misc_proc, 0xFFA1_59C0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movk(0x6);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movk(0x8);
    if c.call(super::obj::char_anim_alt, 0xFFA1_5A60) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    if c.call(super::anim::anim_step, 0xFFA1_5AD0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[10] = c.movi(0x30);
    shake_burst_25_5b00(c);
}

fn shake_burst_25_5b00(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFA1_5B50) {
        return;
    }
    shake_burst_25_b(c);
}

pub fn shake_burst_25_b(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFA1_5B80) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return shake_burst_25_5b00(c);
    }
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::obj::anim_skip_segment, 0xFFA1_5BD0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_5BE0, 0xFF9B_B540);  // anim_play
}

pub fn shake_burst_25_c(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA1_5C80) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// move_fatality_a entry; input RN BL BL RN BL +BL+RN
pub fn sindel_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_5CA0, 0xFFA2_74C0);  // fatality_begin
}

pub fn sindel_fatality_a_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x9);
    if c.call(super::obj::char_anim_alt, 0xFFA1_5D50) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[9] = c.movi(0x0004_0000);
    super::pstk_call(c, 0xFFA1_5D90, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn sindel_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_5E40) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x1);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_5E70) {  // char_sound_stub2
        return;
    }
    c.a[7] = c.movi(0xFFA1_61C0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_5EC0) {
        return;
    }
    c.st_(c.a[0] + 0x60, 1, c.a[11]);
    c.a[0] = c.movi(0x0005_000C);
    super::pstk_call(c, 0xFFA1_5F10, 0xFF9B_B840);  // anim_play_n
}

pub fn sindel_fatality_a_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA1_5FD0) {
        return;
    }
    sindel_fatality_a_e(c);
}

pub fn sindel_fatality_a_e(c: &mut Ctx) {
    c.a[9] = c.clr();
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_5FF0, 0xFF9B_B630);  // char_anim_alt_pstk
}

pub fn sindel_fatality_a_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_6080) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// sindel_fatality_a's process: sound 70h twice, 40h frames apart
pub fn sindel_fat_a_sound(c: &mut Ctx) {
    c.a[0] = c.movi(0x70);
    if c.call(super::sound::sound_call, 0xFFA1_60F0) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA1_6140) {
        return;
    }
    sindel_fat_a_sound_b(c);
}

pub fn sindel_fat_a_sound_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x70);
    if c.call(super::sound::sound_call, 0xFFA1_6190) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// sindel_fatality_a's process: sindel_fat_a_sound, shake_screen, face, sindel_fat_a_obj; a P2 Sindel is drawn as char 18h ...
pub fn sindel_fat_a_victim(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA1_60A0);
    if c.call(super::process::process_create, 0xFFA1_6240) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[11]);
    c.a[11] = c.movi(0x0006_0030);
    if c.call(super::attack::shake_screen, 0xFFA1_62B0) {
        return;
    }
    c.mmfm_sp(&[11]);
    if c.call(super::obj::face_opponent, 0xFFA1_6300) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA1_6860);
    if c.call(super::process::process_create, 0xFFA1_6380) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::obj::char_long, 0xFFA1_63C0) {
        return;
    }
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[1], 0x6);
    if c.cc(Cc::Ne) {
        return sindel_fat_a_victim_6500(c);
    }
    c.a[1] = c.ld(c.a[8] + 0x1C0, 0);
    c.cmp(c.a[1], 0x2);
    if c.cc(Cc::Ne) {
        return sindel_fat_a_victim_6500(c);
    }
    c.a[1] = c.movk(0x18);
    c.st_(c.a[8] + 0x1F0, 0, c.a[1]);
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::obj::char_long, 0xFFA1_64D0) {
        return;
    }
    c.a[1] = c.movk(0x6);
    c.st_(c.a[8] + 0x1F0, 0, c.a[1]);
    sindel_fat_a_victim_6500(c);
}

fn sindel_fat_a_victim_6500(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[0]);
    if super::call_ptr(c, 0xFFA1_66E0, 0xFFA1_6530) {  // sindel_fat_a_step
        return;
    }
    super::pstk_call(c, 0xFFA1_6530, 0xFFA1_67A0);  // sindel_fat_a_knock
}

pub fn sindel_fat_a_victim_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xA000);
    if c.call(super::obj::set_xvel_back, 0xFFA1_6600) {
        return;
    }
    c.a[0] = c.movi(0x14);
    if c.call(super::process::process_sleep, 0xFFA1_6650) {
        return;
    }
    sindel_fat_a_victim_c(c);
}

pub fn sindel_fat_a_victim_c(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFA1_6680) {
        return;
    }
    if c.call(super::obj::flags_no_shadow, 0xFFA1_66B0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// anim_step; a script entry whose +70h is negative: palette_temp first
pub fn sindel_fat_a_step(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[9], 1);
    c.a[1] = c.ld(c.a[1], 1);
    c.a[0] = c.ld(c.a[1] + 0x70, 1);
    if c.cc(Cc::Pl) {
        return sindel_fat_a_step_6760(c);
    }
    if c.call(super::animcmd::palette_temp, 0xFFA1_6760) {
        return;
    }
    sindel_fat_a_step_6760(c);
}

fn sindel_fat_a_step_6760(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFA1_6790) {
        return;
    }
}

/// xvel back 0.5, obj_shake 3, 3, 6
pub fn sindel_fat_a_knock(c: &mut Ctx) {
    c.a[0] = c.movi(0x8000);
    if c.call(super::obj::set_xvel_back, 0xFFA1_6800) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x6);
    super::jump_ptr(c, 0xFF9B_87F0);  // obj_shake
}

/// sindel_fatality_a's process: an object from the A11 anim's segment at A10, offset from char list FFA17010 (same code as sheeva_fat_b_obj)
pub fn sindel_fat_a_obj(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFA1_7010);
    if c.call(super::obj::char_long, 0xFFA1_68C0) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::obj::anim_skip_segment, 0xFFA1_6920) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0xB);
    if c.cc(Cc::Ne) {
        return sindel_fat_a_obj_6990(c);
    }
    c.a[9] = c.add(c.a[9], 0x20);
    sindel_fat_a_obj_6990(c);
}

fn sindel_fat_a_obj_6990(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[9], 1);
    if c.call(super::create::proc_obj_create, 0xFFA1_69D0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA1_6A00) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_copy_pos_a1, 0xFFA1_6A50) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.zext(c.a[0], 0);
    c.a[1] = c.sra(c.a[1], 0x10);
    if c.call(super::obj::obj_nudge, 0xFFA1_6AD0) {
        return;
    }
    super::pstk_call(c, 0xFFA1_6AD0, 0xFFA1_67A0);  // sindel_fat_a_knock
}

pub fn sindel_fat_a_obj_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFA1_6B50, 0xFF9B_B540);  // anim_play
}

pub fn sindel_fat_a_obj_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_6C70, 0xFFA1_6BE0) {  // sheeva_fat_b_pieces
        return;
    }
    sindel_fat_a_obj_d(c);
}

pub fn sindel_fat_a_obj_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_6C70, 0xFFA1_6C00) {  // sheeva_fat_b_pieces
        return;
    }
    sindel_fat_a_obj_e(c);
}

pub fn sindel_fat_a_obj_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_6C70, 0xFFA1_6C20) {  // sheeva_fat_b_pieces
        return;
    }
    sindel_fat_a_obj_f(c);
}

pub fn sindel_fat_a_obj_f(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_6C70, 0xFFA1_6C40) {  // sheeva_fat_b_pieces
        return;
    }
    sindel_fat_a_obj_g(c);
}

pub fn sindel_fat_a_obj_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// three spawn_misc_19 pieces (offsets 10FFF0h, 20FFFCh, 30FFF8h), 10h frames
pub fn sheeva_fat_b_pieces(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    c.a[11] = c.movi(0x0010_FFF0);
    if super::call_ptr(c, 0xFFA1_6FC0, 0xFFA1_6CE0) {  // spawn_misc_19
        return;
    }
    c.a[11] = c.movi(0x0020_FFFC);
    if super::call_ptr(c, 0xFFA1_6FC0, 0xFFA1_6D30) {  // spawn_misc_19
        return;
    }
    c.a[11] = c.movi(0x0030_FFF8);
    if super::call_ptr(c, 0xFFA1_6FC0, 0xFFA1_6D80) {  // spawn_misc_19
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA1_6DD0) {
        return;
    }
    sheeva_fat_b_pieces_b(c);
}

pub fn sheeva_fat_b_pieces_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0030_0002);
    if super::call_ptr(c, 0xFFA1_6FC0, 0xFFA1_6E20) {  // spawn_misc_19
        return;
    }
    c.a[11] = c.movi(0x0040_FFF0);
    if super::call_ptr(c, 0xFFA1_6FC0, 0xFFA1_6E70) {  // spawn_misc_19
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA1_6EC0) {
        return;
    }
    sheeva_fat_b_pieces_c(c);
}

pub fn sheeva_fat_b_pieces_c(c: &mut Ctx) {
    c.a[11] = c.movi(0x0038_FFF8);
    if super::call_ptr(c, 0xFFA1_6FC0, 0xFFA1_6F10) {  // spawn_misc_19
        return;
    }
    c.a[11] = c.movi(0x0020_FFF8);
    if super::call_ptr(c, 0xFFA1_6FC0, 0xFFA1_6F60) {  // spawn_misc_19
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA1_6FB0) {
        return;
    }
    sheeva_fat_b_pieces_d(c);
}

pub fn sheeva_fat_b_pieces_d(c: &mut Ctx) {
    c.jump = Some(c.a[10]);
}

/// spawn_misc_proc(19h)
pub fn spawn_misc_19(c: &mut Ctx) {
    c.a[0] = c.movi(0x19);
    super::jump_ptr(c, 0xFFB3_B6C0);  // spawn_misc_proc
}

/// move_fatality_b entry; input D F D F +BL+RN
pub fn stryker_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_7310, 0xFFA2_74C0);  // fatality_begin
}

pub fn stryker_fatality_b_b(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFFA1_73A0) {
        return;
    }
    c.a[0] = c.movi(0xFFB0_4340);
    if c.call(super::misc::call_as_opponent, 0xFFA1_7400) {
        return;
    }
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA1_7420) {  // opp_set_idle
        return;
    }
    c.a[0] = c.movi(0x64);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.a[9] = c.movi(0x0006_0004);
    super::pstk_call(c, 0xFFA1_7490, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn stryker_fatality_b_c(c: &mut Ctx) {
    c.a[9] = c.movk(0x4);
    if c.call(super::obj::char_anim_alt, 0xFFA1_7540) {
        return;
    }
    c.a[14] = c.movk(0x3);
    if c.call(super::misc::anim_skip_segments, 0xFFA1_7580) {
        return;
    }
    if super::call_ptr(c, 0xFFA1_7DB0, 0xFFA1_75A0) {  // stryker_fat_b_obj
        return;
    }
    c.a[0] = c.ld(c.a[10] + 0xB0, 0);
    c.a[0] = c.add(c.a[0], 0x40);
    c.st_(c.a[10] + 0xB0, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    let src = c.a[0] + 0x80;
    let dst = c.a[8] + 0x80;
    c.mvm(src, dst, 1);
    c.a[0] = c.movi(0x0006_0000);
    if c.call(super::input::edge_distances, 0xFFA1_76B0) {
        return;
    }
    c.cmp(c.a[6], c.a[5]);
    if c.cc(Cc::Hi) {
        return stryker_fatality_b_76e0(c);
    }
    c.a[0] = c.neg(c.a[0]);
    stryker_fatality_b_76e0(c);
}

fn stryker_fatality_b_76e0(c: &mut Ctx) {
    if c.call(super::obj::set_xvel_want, 0xFFA1_7710) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[9] = c.movi(0x1A);
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x3);
    c.a[11] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_77D0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn stryker_fatality_b_d(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFA1_7870) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::sound::sound_call, 0xFFA1_78C0) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    if c.call(super::obj::char_anim, 0xFFA1_7910) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA1_7940) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA1_7990) {
        return;
    }
    stryker_fatality_b_e(c);
}

pub fn stryker_fatality_b_e(c: &mut Ctx) {
    c.a[9] = c.movk(0x4);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA1_79D0) {
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA1_79E0, 0xFF9B_B540);  // anim_play
}

pub fn stryker_fatality_b_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA1_7AA0) {
        return;
    }
    stryker_fatality_b_g(c);
}

pub fn stryker_fatality_b_g(c: &mut Ctx) {
    c.a[9] = c.movk(0x4);
    if c.call(super::obj::char_anim_alt, 0xFFA1_7AE0) {
        return;
    }
    c.a[14] = c.movk(0x4);
    if c.call(super::misc::anim_skip_segments, 0xFFA1_7B20) {
        return;
    }
    c.a[11] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::anim::anim_step, 0xFFA1_7B70) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFA1_7BC0) {
        return;
    }
    stryker_fatality_b_h(c);
}

pub fn stryker_fatality_b_h(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA1_7C00) {
        return;
    }
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::obj::flags_no_shadow, 0xFFA1_7C50) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::combo::spawn_misc_proc, 0xFFA1_7CA0) {
        return;
    }
    c.a[8] = c.mov(c.a[11]);
    super::pstk_call(c, 0xFFA1_7CB0, 0xFFB5_3D80);  // screen_flash
}

pub fn stryker_fatality_b_i(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA1_7D70) {
        return;
    }
    stryker_fatality_b_j(c);
}

pub fn stryker_fatality_b_j(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_7D90) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// proc_obj_create at the opponent's position, z_set_51, A10 = the object
pub fn stryker_fat_b_obj(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    if c.call(super::create::proc_obj_create, 0xFFA1_7DF0) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::obj::obj_copy_pos_a1, 0xFFA1_7E50) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA1_7E80) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA1_7EB0) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.mmfm_sp(&[8]);
}

/// move_fatality_a entry; input F F F +LK
pub fn stryker_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_7EF0, 0xFFA2_74C0);  // fatality_begin
}

pub fn stryker_fatality_a_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x3);
    if c.call(super::obj::char_anim_alt, 0xFFA1_7FA0) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_7FB0, 0xFF9B_B540);  // anim_play
}

pub fn stryker_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA1_8070) {
        return;
    }
    stryker_fatality_a_d(c);
}

pub fn stryker_fatality_a_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_80B0) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_80C0, 0xFF9B_B540);  // anim_play
}

pub fn stryker_fatality_a_e(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA1_8300);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_8180) {
        return;
    }
    c.a[10] = c.movk(0x12);
    stryker_fatality_a_8190(c);
}

fn stryker_fatality_a_8190(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_81C0) {  // char_sound_stub2
        return;
    }
    c.a[9] = c.movk(0x3);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA1_8200) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA1_8230) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_8240, 0xFF9B_B540);  // anim_play
}

pub fn stryker_fatality_a_f(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return stryker_fatality_a_8190(c);
    }
    if c.call(super::misc::finisher_end, 0xFFA1_82E0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// stryker_fatality_a's process: aligned to the opponent (char word FFA18520), shake_screen, sound 1Eh, a sound, fatality_pieces_loop 9, then FFB5FB00
pub fn stryker_fat_a_pieces(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFA1_8520);
    if c.call(super::input::char_word, 0xFFA1_8360) {
        return;
    }
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFFA2_7390, 0xFFA1_83A0) {  // align_to_opp_nudge
        return;
    }
    c.a[11] = c.movi(0x000A_0010);
    if c.call(super::attack::shake_screen, 0xFFA1_8400) {
        return;
    }
    c.a[0] = c.movi(0x1E);
    if c.call(super::sound::sound_call, 0xFFA1_8450) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA1_8470) {
        return;
    }
    c.a[11] = c.movk(0x9);
    super::pstk_call(c, 0xFFA1_8480, 0xFFA2_55A0);  // fatality_pieces_loop
}

pub fn stryker_fat_a_pieces_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_FB00);  // fighter_collapse
}

/// move_fatality_b entry; input BL BL RN BL RN +RN
pub fn subzero_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_86B0, 0xFFA2_74C0);  // fatality_begin
}

pub fn subzero_fatality_b_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x5);
    if c.call(super::obj::char_anim_alt, 0xFFA1_8760) {
        return;
    }
    c.a[0] = c.movi(0x0008_0001);
    super::pstk_call(c, 0xFFA1_8790, 0xFF9B_B840);  // anim_play_n
}

/// subzero_fatality_b_run's process: an object flipped, two anim segments skipped, anim_play (2), die
pub fn subzero_fat_b_obj(c: &mut Ctx) {
    if c.call(super::obj::obj_flip_x, 0xFFA1_9450) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA1_9480) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA1_94B0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFA1_94C0, 0xFF9B_B540);  // anim_play
}

pub fn subzero_fat_b_obj_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// anim_step, both_nudge_x(+3), 3 frames, both_nudge_x(-3), 3 frames, back to the caller (A10)
pub fn fatb_jitter(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    if c.call(super::anim::anim_step, 0xFFA1_95B0) {
        return;
    }
    c.a[2] = c.movk(0x3);
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFFA1_96F0, 0xFFA1_95F0) {  // both_nudge_x
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA1_9640) {
        return;
    }
    fatb_jitter_b(c);
}

pub fn fatb_jitter_b(c: &mut Ctx) {
    c.a[2] = c.movi(0xFFFF_FFFD);
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFFA1_96F0, 0xFFA1_9690) {  // both_nudge_x
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA1_96E0) {
        return;
    }
    fatb_jitter_c(c);
}

pub fn fatb_jitter_c(c: &mut Ctx) {
    c.jump = Some(c.a[10]);
}

/// A0's x and the opponent's x += A2
pub fn both_nudge_x(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[0] + 0x90, 0);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.st_(c.a[0] + 0x90, 0, c.a[1]);
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[0] + 0x90, 0);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.st_(c.a[0] + 0x90, 0, c.a[1]);
}

/// subzero_fatality_b_run's process (as the opponent): opp char anim 6 with its palette, 90h above floor_y, anim_play (6), FFA27EE0
pub fn subzero_fat_b_victim(c: &mut Ctx) {
    c.a[9] = c.movk(0x6);
    if super::call_ptr(c, 0xFF9B_9360, 0xFFA1_9800) {  // opp_char_anim_alt
        return;
    }
    let a = c.a[9];
    c.a[9] = c.a[9].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[0] = c.ld(c.a[0] + 0x70, 1);
    if c.call(super::objfx::obj_set_palette, 0xFFA1_9870) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA1_98A0) {
        return;
    }
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[0] = c.sub(c.a[0], 0x90);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA1_9920, 0xFF9B_B540);  // anim_play
}

pub fn subzero_fat_b_victim_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// move_fatality_a entry; input B B D B +RN
pub fn subzero_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_99B0, 0xFFA2_74C0);  // fatality_begin
}

pub fn subzero_fatality_a_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x3);
    if c.call(super::obj::char_anim_alt, 0xFFA1_9A60) {
        return;
    }
    c.a[0] = c.movk(0x7);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_9A90) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_9AA0, 0xFF9B_B540);  // anim_play
}

pub fn subzero_fatality_a_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA1_9CC0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_9B60) {
        return;
    }
    if super::call_ptr(c, 0xFFA1_B0E0, 0xFFA1_9B80) {  // opp_camera_follow2
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_9B90, 0xFF9B_B540);  // anim_play
}

pub fn subzero_fatality_a_d(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFA1_9C30) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA1_9C80) {
        return;
    }
    subzero_fatality_a_e(c);
}

pub fn subzero_fatality_a_e(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_9CA0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// subzero_fatality_a's process: opp_char_sound 8, face, a sound, char palette, char anim 47h, obj_shake, anim_play, shake_screen ...
pub fn subzero_fat_a_victim(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    if c.call(super::sound::opp_char_sound, 0xFFA1_9D00) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA1_9D30) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA1_9D50) {
        return;
    }
    if c.call(super::fighter::char_palette_set, 0xFFA1_9D80) {
        return;
    }
    c.a[9] = c.movi(0x47);
    if c.call(super::fighter::char_anim_at, 0xFFA1_9DD0) {
        return;
    }
    c.a[0] = c.movi(0x4);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0xA);
    super::pstk_call(c, 0xFFA1_9E10, 0xFF9B_87F0);  // obj_shake
}

pub fn subzero_fat_a_victim_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_9E90, 0xFF9B_B540);  // anim_play
}

pub fn subzero_fat_a_victim_c(c: &mut Ctx) {
    c.a[11] = c.movi(0x000A_0010);
    if c.call(super::attack::shake_screen, 0xFFA1_9F60) {
        return;
    }
    c.a[0] = c.movi(0x0);
    if c.call(super::sound::sound_call, 0xFFA1_9FB0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFA1_A000) {
        return;
    }
    c.a[9] = c.movk(0x4);
    if super::call_ptr(c, 0xFF9B_9360, 0xFFA1_A040) {  // opp_char_anim_alt
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA1_A070) {
        return;
    }
    if c.call(super::obj::obj_to_floor, 0xFFA1_A0A0) {
        return;
    }
    c.a[0] = c.movi(0x0001_8000);
    if c.call(super::obj::set_xvel_back, 0xFFA1_A100) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_A110, 0xFF9B_B540);  // anim_play
}

pub fn subzero_fat_a_victim_d(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFA1_A1B0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// move_fatality_b entry; input B B D ^HP
pub fn nightwolf_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_A1E0, 0xFFA2_74C0);  // fatality_begin
}

pub fn nightwolf_fatality_b_b(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFA1_A280) {
        return;
    }
    c.a[9] = c.movk(0x7);
    if c.call(super::obj::char_anim_alt, 0xFFA1_A2C0) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_A2D0, 0xFF9B_B540);  // anim_play
}

pub fn nightwolf_fatality_b_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFA1_A390) {
        return;
    }
    nightwolf_fatality_b_d(c);
}

pub fn nightwolf_fatality_b_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA1_A3A0, 0xFF9B_B540);  // anim_play
}

pub fn nightwolf_fatality_b_e(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFA1_A440) {
        return;
    }
    c.a[7] = c.movi(0xFFA1_A520);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_A490) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA1_A4E0) {
        return;
    }
    nightwolf_fatality_b_f(c);
}

pub fn nightwolf_fatality_b_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_A500) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// nightwolf_fatality_b's process: aligned to the opponent (-B8h), sounds 0 and 1, shake_screen, a sound, fatality_pieces_loop 4, then FFB5FB00
pub fn nightwolf_fat_b_pieces(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_FF48);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFFA2_7390, 0xFFA1_A580) {  // align_to_opp_nudge
        return;
    }
    c.a[0] = c.movi(0x0);
    if c.call(super::sound::sound_call, 0xFFA1_A5D0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFA1_A620) {
        return;
    }
    c.a[11] = c.movi(0x000A_000D);
    if c.call(super::attack::shake_screen, 0xFFA1_A680) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA1_A6A0) {
        return;
    }
    c.a[11] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_A6B0, 0xFFA2_55A0);  // fatality_pieces_loop
}

pub fn nightwolf_fat_b_pieces_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_FB00);  // fighter_collapse
}

/// move_fatality_a entry; input U U B F +BL
pub fn nightwolf_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_A750, 0xFFA2_74C0);  // fatality_begin
}

pub fn nightwolf_fatality_a_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x0006_0005);
    super::pstk_call(c, 0xFFA1_A7F0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn nightwolf_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA1_A8B0) {
        return;
    }
    nightwolf_fatality_a_d(c);
}

pub fn nightwolf_fatality_a_d(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[9] = c.movk(0x6);
    if c.call(super::obj::char_anim_alt, 0xFFA1_A910) {
        return;
    }
    if c.call(super::create::proc_obj_create, 0xFFA1_A940) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA1_A970) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA1_A9A0) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::obj::obj_copy_pos_a1, 0xFFA1_AA00) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x90);
    if c.call(super::obj::obj_nudge, 0xFFA1_AA60) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA1_AEF0);
    if c.call(super::process::process_create, 0xFFA1_AAE0) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA1_AEC0);
    if c.call(super::process::process_create, 0xFFA1_AB60) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
    c.a[0] = c.movk(0xA);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_ABC0) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_ABD0, 0xFF9B_B540);  // anim_play
}

pub fn nightwolf_fatality_a_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA1_AC90) {
        return;
    }
    nightwolf_fatality_a_f(c);
}

pub fn nightwolf_fatality_a_f(c: &mut Ctx) {
    c.a[0] = c.movk(0xB);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_ACD0) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA1_AD20) {
        return;
    }
    nightwolf_fatality_a_g(c);
}

pub fn nightwolf_fatality_a_g(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_AFE0, 0xFFA1_AD40) {  // opp_sound_group_9
        return;
    }
    if super::call_ptr(c, 0xFFA1_B080, 0xFFA1_AD60) {  // opp_no_shadow
        return;
    }
    c.a[0] = c.movk(0xC);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_ADA0) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA1_ADF0) {
        return;
    }
    nightwolf_fatality_a_h(c);
}

pub fn nightwolf_fatality_a_h(c: &mut Ctx) {
    c.a[0] = c.movk(0xB);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_AE30) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA1_AE80) {
        return;
    }
    nightwolf_fatality_a_i(c);
}

pub fn nightwolf_fatality_a_i(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_AEA0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// nightwolf_fatality_a's process: dies at once
pub fn nightwolf_fat_a_nop(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// nightwolf_fatality_a's process: anim_play (6) on its object, then deletes it
pub fn nightwolf_fat_a_obj_anim(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA1_AF00, 0xFF9B_B540);  // anim_play
}

pub fn nightwolf_fat_a_obj_anim_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA1_AFB0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// sound_group_9 as the opponent (call_as_opponent)
pub fn opp_sound_group_9(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFA1_B040);
    super::jump_ptr(c, 0xFF9B_9050);  // call_as_opponent
}

/// flags_no_shadow on the opponent
pub fn opp_no_shadow(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9B_0550);
    super::jump_ptr(c, 0xFF9B_9050);  // call_as_opponent
}

/// camera_follow as the opponent (scorpion / subzero fatality_a)
pub fn opp_camera_follow2(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9A_F790);
    super::jump_ptr(c, 0xFF9B_9050);  // call_as_opponent
}

/// move_fatality_b entry; input U U B D +D+BL+RN
pub fn sonya_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_B140, 0xFFA2_74C0);  // fatality_begin
}

pub fn sonya_fatality_b_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x2);
    if c.call(super::obj::char_anim_alt, 0xFFA1_B1F0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA1_B200, 0xFF9B_B540);  // anim_play
}

pub fn sonya_fatality_b_c(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[9] = c.movk(0x4);
    if c.call(super::obj::char_anim_alt, 0xFFA1_B2C0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if c.call(super::create::proc_obj_create, 0xFFA1_B300) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA1_B330) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.mmfm_sp(&[8]);
    if c.call(super::animcmd::obj_copy_pos, 0xFFA1_B3A0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFE0);
    c.a[1] = c.movi(0xFFFF_FFF0);
    c.a[5] = c.mov(c.a[10]);
    if c.call(super::spear::obj_nudge_a5, 0xFFA1_B420) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_B450) {  // char_sound_stub2
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA1_B660);
    if c.call(super::process::process_create, 0xFFA1_B4D0) {
        return;
    }
    let src = c.a[13] + 0x140;
    let dst = c.a[0] + 0x140;
    c.mvm(src, dst, 1);
    let src = c.a[13] + 0x170;
    let dst = c.a[0] + 0x170;
    c.mvm(src, dst, 1);
    c.a[0] = c.movk(0x7);
    if c.call(super::sound::char_sound, 0xFFA1_B570) {
        return;
    }
    c.a[0] = c.movi(0xFF9A_F790);
    if c.call(super::misc::call_as_opponent, 0xFFA1_B5D0) {
        return;
    }
    c.a[0] = c.movi(0x90);
    if c.call(super::process::process_sleep, 0xFFA1_B620) {
        return;
    }
    sonya_fatality_b_d(c);
}

pub fn sonya_fatality_b_d(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_B640) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// sonya_fatality_b's process: object A10 animated (anim A11), xvel 2.0 forward until within B1h of the opponent ...
pub fn sonya_fat_b_fly(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::obj::z_set_51, 0xFFA1_B6A0) {
        return;
    }
    c.a[9] = c.mov(c.a[11]);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA1_B6C0, 0xFF9B_B540);  // anim_play
}

pub fn sonya_fat_b_fly_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFA1_B790) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFA1_B7D0) {
        return;
    }
    sonya_fat_b_fly_b7d0(c);
}

fn sonya_fat_b_fly_b7d0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA1_B820) {
        return;
    }
    sonya_fat_b_fly_c(c);
}

pub fn sonya_fat_b_fly_c(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA1_B850) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[0] + 0x90, 0);
    c.a[2] = c.ld(c.a[8] + 0x90, 0);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.a[2] = c.abs(c.a[2]);
    c.cmp(c.a[2], 0xB1);
    if c.cc(Cc::Hi) {
        return sonya_fat_b_fly_b7d0(c);
    }
    if c.call(super::obj::obj_stop, 0xFFA1_B930) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::animcmd::obj_copy_pos, 0xFFA1_B9A0) {
        return;
    }
    c.mmfm_sp(&[8]);
    c.a[0] = c.movi(0xFFFF_FF4F);
    c.a[1] = c.movi(0x0);
    if c.call(super::obj::obj_nudge, 0xFFA1_BA30) {
        return;
    }
    c.a[7] = c.movi(0xFFA1_BCD0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_BA80) {
        return;
    }
    c.a[0] = c.movi(0x0003_000D);
    super::pstk_call(c, 0xFFA1_BAB0, 0xFF9B_B840);  // anim_play_n
}

pub fn sonya_fat_b_fly_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA1_BF20);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_BB70) {
        return;
    }
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::obj::anim_skip_segment, 0xFFA1_BBB0) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA1_BBE0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_BBF0, 0xFF9B_B540);  // anim_play
}

pub fn sonya_fat_b_fly_e(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA1_BCA0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// sonya_fatality_b's process: face, a sound, char anim 20h, anim_play (4), idle
pub fn sonya_fat_b_anim(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFA1_BD00) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA1_BD20) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFA1_BD70) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_BD80, 0xFF9B_B540);  // anim_play
}

pub fn sonya_fat_b_anim_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// sonya_fatality_b's process: blood_effect 1 twice, 4 frames apart
pub fn sonya_fat_b_blood(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFA1_BE60) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA1_BEB0) {
        return;
    }
    sonya_fat_b_blood_b(c);
}

pub fn sonya_fat_b_blood_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFA1_BEF0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// sonya_fatality_b's process: sonya_fat_b_blood, misc proc 2Ch, shake_screen, sound 23h, char_anim_play, opp anim 5 at floor_y ...
pub fn sonya_fat_b_victim(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA1_BE20);
    if c.call(super::process::process_create, 0xFFA1_BFA0) {
        return;
    }
    c.a[0] = c.movi(0x2C);
    if c.call(super::combo::spawn_misc_proc, 0xFFA1_BFF0) {
        return;
    }
    c.a[11] = c.movi(0x000C_000C);
    if c.call(super::attack::shake_screen, 0xFFA1_C050) {
        return;
    }
    c.a[0] = c.movi(0x23);
    if c.call(super::sound::sound_call, 0xFFA1_C0A0) {
        return;
    }
    c.a[9] = c.movi(0x0004_0004);
    super::pstk_call(c, 0xFFA1_C0D0, 0xFF9B_B100);  // char_anim_play
}

pub fn sonya_fat_b_victim_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x5);
    if super::call_ptr(c, 0xFF9B_9360, 0xFFA1_C180) {  // opp_char_anim_alt
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA1_C1B0) {
        return;
    }
    c.a[0] = c.ld(0x0105_F460, 0);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.movi(0xFFFF_FF58);
    c.a[1] = c.movi(0xFFFF_FF70);
    if c.call(super::obj::obj_nudge, 0xFFA1_C270) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_kill_id, 0xFFA1_C2C0) {
        return;
    }
    c.a[0] = c.movi(0x9);
    if c.call(super::process::process_kill_id, 0xFFA1_C310) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// move_fatality_a entry; input B F D D +RN
pub fn sonya_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_C340, 0xFFA2_74C0);  // fatality_begin
}

pub fn sonya_fatality_a_b(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[9] = c.movk(0x2);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA1_C400) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFFA1_C450) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_insert_a8, 0xFFA1_C490) {
        return;
    }
    c.mmfm_sp(&[8]);
    c.a[0] = c.mov(c.a[10]);
    c.a[1] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA1_C500) {
        return;
    }
    c.a[9] = c.movk(0x2);
    if c.call(super::obj::char_anim_alt, 0xFFA1_C540) {
        return;
    }
    if super::call_ptr(c, 0xFFA1_CE80, 0xFFA1_C560) {  // sonya_fat_a_step2
        return;
    }
    sonya_fatality_a_c(c);
}

pub fn sonya_fatality_a_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_CE80, 0xFFA1_C580) {  // sonya_fat_a_step2
        return;
    }
    sonya_fatality_a_d(c);
}

pub fn sonya_fatality_a_d(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.ld(c.a[11], 1);
    c.a[0] = c.ld(c.a[0] + 0x70, 1);
    if c.call(super::objfx::obj_set_palette, 0xFFA1_C600) {
        return;
    }
    c.mmfm_sp(&[8]);
    sonya_fatality_a_c620(c);
}

fn sonya_fatality_a_c620(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_CE80, 0xFFA1_C640) {  // sonya_fat_a_step2
        return;
    }
    sonya_fatality_a_e(c);
}

pub fn sonya_fatality_a_e(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 1);
    if c.cc(Cc::Ne) {
        return sonya_fatality_a_c620(c);
    }
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA1_C690) {  // char_sound_stub2
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA1_C800);
    if c.call(super::process::process_create, 0xFFA1_C710) {
        return;
    }
    let src = c.a[13] + 0x140;
    let dst = c.a[0] + 0x140;
    c.mvm(src, dst, 1);
    let src = c.a[13] + 0x170;
    let dst = c.a[0] + 0x170;
    c.mvm(src, dst, 1);
    c.a[0] = c.movi(0x90);
    if c.call(super::process::process_sleep, 0xFFA1_C7C0) {
        return;
    }
    sonya_fatality_a_f(c);
}

pub fn sonya_fatality_a_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_C7E0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// sonya_fatality_a's process: object A10 (anim A11) thrown toward the opponent's side (6.0, yvel -7.0, gravity 0.4000) ...
pub fn sonya_fat_a_piece(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[10]);
    c.a[9] = c.mov(c.a[11]);
    c.a[5] = c.movi(0x0006_0000);
    c.a[11] = c.movi(0xFFFF_8000);
    if c.call(super::obj::opp_is_right, 0xFFA1_C8A0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return sonya_fat_a_piece_c8d0(c);
    }
    c.a[5] = c.neg(c.a[5]);
    c.a[11] = c.neg(c.a[11]);
    sonya_fat_a_piece_c8d0(c);
}

fn sonya_fat_a_piece_c8d0(c: &mut Ctx) {
    c.st_(c.a[8] + 0x40, 1, c.a[5]);
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA1_C940) {
        return;
    }
    sonya_fat_a_piece_b(c);
}

pub fn sonya_fat_a_piece_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFF9_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    sonya_fat_a_piece_c990(c);
}

fn sonya_fat_a_piece_c990(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_D000, 0xFFA1_C9B0) {  // anim_tick_loop
        return;
    }
    sonya_fat_a_piece_c(c);
}

pub fn sonya_fat_a_piece_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.add(c.a[0], c.a[11]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x4000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    if c.cc(Cc::Mi) {
        return sonya_fat_a_piece_c990(c);
    }
    c.a[11] = c.movk(0xA);
    sonya_fat_a_piece_ca80(c);
}

fn sonya_fat_a_piece_ca80(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_D000, 0xFFA1_CAA0) {  // anim_tick_loop
        return;
    }
    sonya_fat_a_piece_d(c);
}

pub fn sonya_fat_a_piece_d(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.add(c.a[0], c.a[11]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x8000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return sonya_fat_a_piece_ca80(c);
    }
    if c.call(super::obj::obj_stop, 0xFFA1_CBA0) {
        return;
    }
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[3] = c.ld(c.a[10] + 0x90, 0);
    c.a[5] = c.ld(0x0105_F460, 0);
    c.a[5] = c.sub(c.a[5], 0x58);
    c.a[1] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[3] = c.sub(c.a[3], c.a[1]);
    c.a[5] = c.sub(c.a[5], c.a[0]);
    c.a[3] = c.sll(c.a[3], 0x10);
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[0] = c.movi(0x10);
    c.a[3] = c.divs_odd(c.a[0], c.a[3]);
    c.a[5] = c.divs_odd(c.a[0], c.a[5]);
    c.st_(c.a[8] + 0x40, 1, c.a[3]);
    c.st_(c.a[8] + 0x60, 1, c.a[5]);
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFA1_CD70) {
        return;
    }
    c.a[11] = c.movi(0x10);
    sonya_fat_a_piece_cd90(c);
}

fn sonya_fat_a_piece_cd90(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA1_D000, 0xFFA1_CDB0) {  // anim_tick_loop
        return;
    }
    sonya_fat_a_piece_e(c);
}

pub fn sonya_fat_a_piece_e(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return sonya_fat_a_piece_cd90(c);
    }
    c.a[7] = c.movi(0xFFA1_D180);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA1_CE10) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA1_CE50) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// anim_step on A8 and anim_step_b on the A10 object (A11 its script), sleep 4, returns by JUMP
pub fn sonya_fat_a_step2(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    if c.call(super::anim::anim_step, 0xFFA1_CEE0) {
        return;
    }
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.mov(c.a[10]);
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::objfx::anim_step_b, 0xFFA1_CF50) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.mmfm_sp(&[8, 9]);
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA1_CFD0) {
        return;
    }
    sonya_fat_a_step2_b(c);
}

pub fn sonya_fat_a_step2_b(c: &mut Ctx) {
    c.a[0] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.jump = Some(c.a[0]);
}

/// (loop step) anim_tick, sleep 1, JUMP A10
pub fn anim_tick_loop(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    if c.call(super::anim::anim_tick, 0xFFA1_D050) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA1_D0A0) {
        return;
    }
    anim_tick_loop_b(c);
}

pub fn anim_tick_loop_b(c: &mut Ctx) {
    c.jump = Some(c.a[10]);
}

/// sektor_fatality_b's process: face, camera_follow, anim FFA1D7A0 (shares scorpion_fat_b_follow's code)
pub fn sektor_fat_b_follow(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFA1_D0E0) {
        return;
    }
    if super::call_ptr(c, 0xFF9A_F790, 0xFFA1_D110) {  // camera_follow
        return;
    }
    c.a[9] = c.movi(0xFFA1_D7A0);
    super::jump_ptr(c, 0xFFA1_D1B0);
}

/// scorpion_fatality_b's process: camera_follow, anim FFA1D760, a sound, scorpion_fat_b_copy, 12h frames, no shadow, FFA27EE0
pub fn scorpion_fat_b_follow(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F790, 0xFFA1_D180) {  // camera_follow
        return;
    }
    scorpion_fat_b_follow_b(c);
}

pub fn scorpion_fat_b_follow_b(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA1_D760);
    scorpion_fat_b_follow_c(c);
}

pub fn scorpion_fat_b_follow_c(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA1_D1D0) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA1_D2F0);
    if c.call(super::process::process_create, 0xFFA1_D250) {
        return;
    }
    c.a[0] = c.movi(0x12);
    if c.call(super::process::process_sleep, 0xFFA1_D2A0) {
        return;
    }
    scorpion_fat_b_follow_d(c);
}

pub fn scorpion_fat_b_follow_d(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA1_D2D0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// scorpion_fatality_b's process: a flipped copy object at the fighter, sound 20h, anim_play (5), then three more ...
pub fn scorpion_fat_b_copy(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    if c.call(super::create::proc_obj_create, 0xFFA1_D330) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_copy_pos_a1, 0xFFA1_D380) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA1_D3B0) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA1_D3E0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA1_D410) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::sound::sound_call, 0xFFA1_D460) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_D470, 0xFF9B_B540);  // anim_play
}

pub fn scorpion_fat_b_copy_b(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[9]);
    c.a[11] = c.movk(0x3);
    scorpion_fat_b_copy_d500(c);
}

fn scorpion_fat_b_copy_d500(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_D520, 0xFF9B_B540);  // anim_play
}

pub fn scorpion_fat_b_copy_c(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return scorpion_fat_b_copy_d500(c);
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA1_D5B0, 0xFF9B_B540);  // anim_play
}

pub fn scorpion_fat_b_copy_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFA1_D670) {
        return;
    }
    scorpion_fat_b_copy_e(c);
}

pub fn scorpion_fat_b_copy_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x21);
    if c.call(super::sound::sound_call, 0xFFA1_D6C0) {
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA1_D6D0, 0xFF9B_B540);  // anim_play
}

pub fn scorpion_fat_b_copy_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// move_fatality_b entry; input F D D F ^LP
pub fn kano_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA1_E360, 0xFFA2_74C0);  // fatality_begin
}

pub fn kano_fatality_b_b(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFFA1_E3F0) {
        return;
    }
    c.a[0] = c.movk(0x6);
    c.a[9] = c.movi(0xFFA1_F150);
    super::pstk_call(c, 0xFFA1_E430, 0xFF9B_B540);  // anim_play
}

pub fn kano_fatality_b_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA1_E4C0) {  // opp_set_idle
        return;
    }
    if super::call_ptr(c, 0xFFA2_7DF0, 0xFFA1_E4E0) {  // opp_face
        return;
    }
    c.a[0] = c.movi(0xFFB0_4340);
    if c.call(super::misc::call_as_opponent, 0xFFA1_E540) {
        return;
    }
    c.a[0] = c.movi(0xFFA1_EE50);
    if c.call(super::obj::opp_char_long, 0xFFA1_E5A0) {
        return;
    }
    c.a[11] = c.mov(c.a[0]);
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::misc::anim_step_both, 0xFFA1_E600) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFA1_E650) {  // opp_sound_group
        return;
    }
    c.a[0] = c.movk(0x7);
    if c.call(super::sound::char_sound, 0xFFA1_E690) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_E6C0, 0xFF9B_8780);  // opp_shake
}

pub fn kano_fatality_b_d(c: &mut Ctx) {
    c.a[0] = c.movi(0xB);
    if c.call(super::process::process_sleep, 0xFFA1_E780) {
        return;
    }
    kano_fatality_b_e(c);
}

pub fn kano_fatality_b_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    if c.call(super::sound::char_sound, 0xFFA1_E7C0) {
        return;
    }
    c.a[7] = c.movi(0xFFA1_ED90);
    if c.call(super::hit::opp_process_set_entry, 0xFFA1_E820) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_E850, 0xFF9B_87F0);  // obj_shake
}

pub fn kano_fatality_b_f(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    if c.call(super::sound::char_sound, 0xFFA1_E900) {
        return;
    }
    c.a[0] = c.movi(0x9);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFA1_E950) {  // opp_sound_group
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[11]);
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFA1_E9C0) {
        return;
    }
    c.mmfm_sp(&[11]);
    c.a[7] = c.movi(0xFFA1_EB40);
    if c.call(super::hit::opp_process_set_entry, 0xFFA1_EA40) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.st_(c.a[0] + 0x60, 1, c.a[11]);
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFA1_EA90, 0xFF9B_B540);  // anim_play
}

pub fn kano_fatality_b_g(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA1_EB20) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// kano_fatality_b's process: anim A11 (anim_play_n 2 x 8), obj_shake, opp_char_sound 8, anim_play (8), idle
pub fn kano_fat_b_anim(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[11]);
    c.a[0] = c.movi(0x0008_0002);
    super::pstk_call(c, 0xFFA1_EB80, 0xFF9B_B840);  // anim_play_n
}

pub fn kano_fat_b_anim_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0xA);
    super::pstk_call(c, 0xFFA1_EC20, 0xFF9B_87F0);  // obj_shake
}

pub fn kano_fat_b_anim_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::sound::opp_char_sound, 0xFFA1_ECE0) {
        return;
    }
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFA1_ECF0, 0xFF9B_B540);  // anim_play
}

pub fn kano_fat_b_anim_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// kano_fatality_b's process: obj_shake (3, 3, 4), then FFA27EE0
pub fn kano_fat_b_shake(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x4);
    super::pstk_call(c, 0xFFA1_EDC0, 0xFF9B_87F0);  // obj_shake
}

pub fn kano_fat_b_shake_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// move_fatality_a entry; input LP BL BL HK +HK
pub fn kano_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_2CD0, 0xFFA2_74C0);  // fatality_begin
}

pub fn kano_fatality_a_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    if c.call(super::sound::char_sound, 0xFFA2_2D80) {
        return;
    }
    c.a[9] = c.movk(0x3);
    if c.call(super::obj::char_anim_alt, 0xFFA2_2DC0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA2_2DD0, 0xFF9B_B540);  // anim_play
}

pub fn kano_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::char_sound, 0xFFA2_2E80) {
        return;
    }
    c.a[7] = c.movi(0xFFA2_32B0);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA2_2ED0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[10] = c.movk(0x4);
    kano_fatality_a_2ef0(c);
}

fn kano_fatality_a_2ef0(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[10]);
    c.a[9] = c.mov(c.a[11]);
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA2_2F20, 0xFF9B_B540);  // anim_play
}

pub fn kano_fatality_a_d(c: &mut Ctx) {
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kano_fatality_a_2ef0(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::obj::flags_no_shadow, 0xFFA2_3020) {
        return;
    }
    c.a[0] = c.movi(0x15);
    if c.call(super::combo::spawn_misc_proc, 0xFFA2_3070) {
        return;
    }
    c.mmfm_sp(&[8]);
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA2_30B0) {  // opp_set_idle
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA2_30C0, 0xFF9B_B540);  // anim_play
}

pub fn kano_fatality_a_e(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFA2_3160) {
        return;
    }
    c.a[0] = c.movi(0x100);
    if c.call(super::process::process_kill_id, 0xFFA2_31B0) {
        return;
    }
    if c.call(super::misc::finisher_end, 0xFFA2_31D0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// kano_fatality_a's process: random sound, free x, brighten (FFA231F0), char anim 48h, moved to the opponent (flipped, offset FFA23960) ...
pub fn kano_fat_a_victim(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    if c.call(super::sound::sound_group_pick, 0xFFA2_32F0) {
        return;
    }
    if c.call(super::obj::flags_set_free_x, 0xFFA2_3320) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x140, 0);
    c.a[10] = c.movk(0x1);
    c.a[5] = c.movk(0x6);
    c.a[11] = c.movi(0xFFA2_31F0);
    if super::call_ptr(c, 0xFF96_C8B0, 0xFFA2_33C0) {  // brighten_start
        return;
    }
    c.a[9] = c.movi(0x48);
    if c.call(super::obj::char_anim, 0xFFA2_3410) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA2_3440) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA2_3470) {
        return;
    }
    c.a[0] = c.movi(0xFFA2_3960);
    if c.call(super::obj::char_long, 0xFFA2_34D0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 0x10);
    c.a[0] = c.sext(c.a[0], 0);
    if c.call(super::obj::obj_nudge, 0xFFA2_3530) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA2_3540, 0xFF9B_B540);  // anim_play
}

pub fn kano_fat_a_victim_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F790, 0xFFA2_35E0) {  // camera_follow
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0x5);
    super::pstk_call(c, 0xFFA2_3640, 0xFF9B_87F0);  // obj_shake
}

pub fn kano_fat_a_victim_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x14);
    if c.call(super::combo::spawn_misc_proc, 0xFFA2_3700) {
        return;
    }
    c.a[1] = c.movk(0x2);
    c.st_(c.a[0] + 0x80, 1, c.a[1]);
    c.a[0] = c.movi(0x0005_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0xA);
    super::pstk_call(c, 0xFFA2_3790, 0xFF9B_87F0);  // obj_shake
}

pub fn kano_fat_a_victim_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x14);
    if c.call(super::combo::spawn_misc_proc, 0xFFA2_3850) {
        return;
    }
    c.a[1] = c.movk(0x3);
    c.st_(c.a[0] + 0x80, 1, c.a[1]);
    kano_fat_a_victim_3880(c);
}

fn kano_fat_a_victim_3880(c: &mut Ctx) {
    c.a[0] = c.movi(0x0005_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0x28);
    super::pstk_call(c, 0xFFA2_38E0, 0xFF9B_87F0);  // obj_shake
}

pub fn kano_fat_a_victim_e(c: &mut Ctx) {
    kano_fat_a_victim_3880(c);
}

/// move_fatality_a entry; input LP RN RN BL +BL
pub fn sektor_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_3CB0, 0xFFA2_74C0);  // fatality_begin
}

pub fn sektor_fatality_a_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_3D20, 0xFFAB_17D0);  // alt_anim0_rate4
}

pub fn sektor_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x16);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA2_3DD0) {  // char_sound_stub2
        return;
    }
    c.a[0] = c.movi(0xFF9A_F790);
    if c.call(super::misc::call_as_opponent, 0xFFA2_3E30) {
        return;
    }
    c.st_(c.a[13] + 0x290, 1, c.a[8]);
    c.a[9] = c.movk(0x8);
    if c.call(super::obj::char_anim_alt, 0xFFA2_3E90) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA2_3EC0) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFA2_3F10) {
        return;
    }
    sektor_fatality_a_d(c);
}

pub fn sektor_fatality_a_d(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x190, 1);
    if c.call(super::obj::z_set_4e, 0xFFA2_3F70) {
        return;
    }
    c.a[0] = c.movk(0x6);
    c.a[0] = c.movk(0xA);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA2_3FA0, 0xFF9B_B540);  // anim_play
}

pub fn sektor_fatality_a_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_5380, 0xFFA2_4030) {  // sektor_fat_a_obj
        return;
    }
    c.st_(c.a[13] + 0x230, 1, c.a[10]);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA2_4060, 0xFF9B_B540);  // anim_play
}

pub fn sektor_fatality_a_f(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_5380, 0xFFA2_40F0) {  // sektor_fat_a_obj
        return;
    }
    c.st_(c.a[13] + 0x250, 1, c.a[10]);
    if super::call_ptr(c, 0xFFA2_54F0, 0xFFA2_4130) {  // sektor_fat_a_step_b
        return;
    }
    if super::call_ptr(c, 0xFFA2_5380, 0xFFA2_4150) {  // sektor_fat_a_obj
        return;
    }
    c.st_(c.a[13] + 0x270, 1, c.a[10]);
    if super::call_ptr(c, 0xFFA2_54F0, 0xFFA2_4190) {  // sektor_fat_a_step_b
        return;
    }
    c.a[7] = c.movi(0xFF9B_8550);
    if c.call(super::hit::opp_process_set_entry, 0xFFA2_41F0) {
        return;
    }
    c.st_(c.a[13] + 0x2B0, 1, c.a[9]);
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA2_4260) {
        return;
    }
    sektor_fatality_a_g(c);
}

pub fn sektor_fatality_a_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x17);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA2_42A0) {  // char_sound_stub2
        return;
    }
    c.a[9] = c.clr();
    c.a[1] = c.movi(0xFFFF_FFF7);
    super::pstk_call(c, 0xFFA2_42D0, 0xFFA2_4F40);  // sektor_fat_a_step
}

pub fn sektor_fatality_a_h(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFFF_FFF7);
    c.a[9] = c.movi(0x4);
    super::pstk_call(c, 0xFFA2_4380, 0xFFA2_4F40);  // sektor_fat_a_step
}

pub fn sektor_fatality_a_i(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFFF_FFF7);
    c.a[9] = c.movi(0x0001_0004);
    super::pstk_call(c, 0xFFA2_4440, 0xFFA2_4F40);  // sektor_fat_a_step
}

pub fn sektor_fatality_a_j(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFFF_FFF1);
    c.a[9] = c.movi(0x0002_0004);
    super::pstk_call(c, 0xFFA2_4500, 0xFFA2_4F40);  // sektor_fat_a_step
}

pub fn sektor_fatality_a_k(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9B_0250);
    if c.call(super::misc::call_as_opponent, 0xFFA2_45D0) {
        return;
    }
    c.a[0] = c.movi(0xFF9B_0550);
    if c.call(super::misc::call_as_opponent, 0xFFA2_4630) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if super::call_ptr(c, 0xFFA2_7F10, 0xFFA2_4670) {  // char_sound_stub2
        return;
    }
    c.a[9] = c.movk(0x10);
    if c.call(super::obj::char_anim_alt, 0xFFA2_46B0) {
        return;
    }
    c.st_(c.a[13] + 0x2F0, 1, c.a[9]);
    if c.call(super::create::proc_obj_create, 0xFFA2_4700) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA2_4730) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x290, 1);
    if c.call(super::animcmd::obj_copy_pos, 0xFFA2_4790) {
        return;
    }
    if c.call(super::objlist::obj_insert, 0xFFA2_47C0) {
        return;
    }
    c.st_(c.a[13] + 0x2D0, 1, c.a[0]);
    c.a[8] = c.mov(c.a[0]);
    c.a[0] = c.movk(0xC);
    if c.call(super::combo::spawn_misc_proc, 0xFFA2_4830) {
        return;
    }
    c.a[9] = c.ld(c.a[13] + 0x2B0, 1);
    c.a[8] = c.ld(c.a[13] + 0x270, 1);
    if c.call(super::objfx::anim_step_b, 0xFFA2_48A0) {
        return;
    }
    c.a[8] = c.ld(c.a[13] + 0x250, 1);
    if c.call(super::objfx::anim_step_b, 0xFFA2_48F0) {
        return;
    }
    c.a[0] = c.movi(0x28);
    c.a[1] = c.movi(0xFFFF_FFDC);
    if super::call_ptr(c, 0xFFA2_4EC0, 0xFFA2_4950) {  // sektor_fat_a_lift
        return;
    }
    if super::call_ptr(c, 0xFFA2_5140, 0xFFA2_4970) {  // sektor_fat_a_press
        return;
    }
    sektor_fatality_a_l(c);
}

pub fn sektor_fatality_a_l(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[9] = c.ld(c.a[13] + 0x2F0, 1);
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFA2_4A20) {
        return;
    }
    sektor_fatality_a_m(c);
}

pub fn sektor_fatality_a_m(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    c.a[1] = c.movi(0xFFFF_FFF8);
    if super::call_ptr(c, 0xFFA2_4EC0, 0xFFA2_4A70) {  // sektor_fat_a_lift
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA2_4AA0) {
        return;
    }
    if super::call_ptr(c, 0xFFA2_5140, 0xFFA2_4AC0) {  // sektor_fat_a_press
        return;
    }
    sektor_fatality_a_n(c);
}

pub fn sektor_fatality_a_n(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movi(0xFFFF_FFFD);
    if super::call_ptr(c, 0xFFA2_4EC0, 0xFFA2_4B10) {  // sektor_fat_a_lift
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA2_4B20, 0xFF9B_B540);  // anim_play
}

pub fn sektor_fatality_a_o(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 1);
    if c.call(super::obj::obj_delete, 0xFFA2_4BE0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x250, 1);
    if c.call(super::obj::obj_delete, 0xFFA2_4C30) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x270, 1);
    if c.call(super::obj::obj_delete, 0xFFA2_4C80) {
        return;
    }
    c.a[8] = c.ld(c.a[13] + 0x290, 1);
    c.a[10] = c.ld(c.a[13] + 0x190, 1);
    c.a[9] = c.movk(0x8);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA2_4D00) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA2_4D30) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA2_4D60) {
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA2_4D70, 0xFF9B_B540);  // anim_play
}

pub fn sektor_fatality_a_p(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFA2_4E10) {
        return;
    }
    super::pstk_call(c, 0xFFA2_4E10, 0xFFAB_18B0);  // alt_anim0_play4
}

pub fn sektor_fatality_a_q(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA2_4EA0) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// obj_a6_y_add on the +250h object by A1 and the +270h object by A0
pub fn sektor_fat_a_lift(c: &mut Ctx) {
    c.a[6] = c.ld(c.a[13] + 0x250, 1);
    if super::call_ptr(c, 0xFFA2_5320, 0xFFA2_4F00) {  // obj_a6_y_add
        return;
    }
    c.a[6] = c.ld(c.a[13] + 0x270, 1);
    c.a[1] = c.mov(c.a[0]);
    super::jump_ptr(c, 0xFFA2_5320);  // obj_a6_y_add
}

/// sektor_fatality_a: objects +270h / +250h positioned (FFA25320) at the victim
pub fn sektor_fat_a_step(c: &mut Ctx) {
    c.a[6] = c.ld(c.a[13] + 0x270, 1);
    if super::call_ptr(c, 0xFFA2_5320, 0xFFA2_4F80) {  // obj_a6_y_add
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::obj::opp_nudge, 0xFFA2_4FC0) {
        return;
    }
    c.a[1] = c.neg(c.a[1]);
    c.a[6] = c.ld(c.a[13] + 0x250, 1);
    if super::call_ptr(c, 0xFFA2_5320, 0xFFA2_5010) {  // obj_a6_y_add
        return;
    }
    c.a[9] = c.mov(c.a[9]);
    if c.cc(Cc::Eq) {
        return sektor_fat_a_step_50f0(c);
    }
    c.a[0] = c.movi(0xFFB0_4340);
    if c.call(super::misc::call_as_opponent, 0xFFA2_5090) {
        return;
    }
    c.a[0] = c.movi(0xFF9B_B240);
    if c.call(super::misc::call_as_opponent, 0xFFA2_50F0) {
        return;
    }
    sektor_fat_a_step_50f0(c);
}

fn sektor_fat_a_step_50f0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_5140, 0xFFA2_5110) {  // sektor_fat_a_press
        return;
    }
    sektor_fat_a_step_c(c);
}

pub fn sektor_fat_a_step_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA2_5130);
}

/// (loop step) +230h object's y follows +250h's, its height down to the +270h object (min 3), sleep 4, JUMP A11
pub fn sektor_fat_a_press(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 1);
    c.a[5] = c.ld(c.a[13] + 0x250, 1);
    c.a[5] = c.ld(c.a[5] + 0xB0, 0);
    c.st_(c.a[0] + 0xB0, 0, c.a[5]);
    c.a[6] = c.ld(c.a[13] + 0x270, 1);
    c.a[3] = c.ld(c.a[6] + 0xB0, 0);
    c.a[6] = c.ld(c.a[6] + 0x130, 0);
    c.a[6] = c.add(c.a[6], c.a[3]);
    c.a[6] = c.sub(c.a[6], c.a[5]);
    c.cmp(c.a[6], 0x3);
    if c.cc(Cc::Gt) {
        return sektor_fat_a_press_5280(c);
    }
    c.a[6] = c.movk(0x3);
    sektor_fat_a_press_5280(c);
}

fn sektor_fat_a_press_5280(c: &mut Ctx) {
    c.st_(c.a[0] + 0x130, 0, c.a[6]);
    c.mmfm_sp(&[11]);
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA2_5310) {
        return;
    }
    sektor_fat_a_press_b(c);
}

pub fn sektor_fat_a_press_b(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

/// *A6 y += A1
pub fn obj_a6_y_add(c: &mut Ctx) {
    c.a[7] = c.ld(c.a[6] + 0xB0, 0);
    c.a[7] = c.add(c.a[7], c.a[1]);
    c.st_(c.a[6] + 0xB0, 0, c.a[7]);
}

/// object FFC475A0 aligned to A8, z_set_51, A10 = it
pub fn sektor_fat_a_obj(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[10] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFC4_75A0);
    if c.call(super::create::obj_create, 0xFFA2_5400) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[10]);
    if c.call(super::objfx::obj_align_to, 0xFFA2_5450) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA2_5480) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA2_54B0) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.mmfm_sp(&[8]);
}

/// A10's object: z_set_4E, anim_step_b
pub fn sektor_fat_a_step_b(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::obj::z_set_4e, 0xFFA2_5540) {
        return;
    }
    if c.call(super::objfx::anim_step_b, 0xFFA2_5570) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// stryker_fatality_a / nightwolf_fatality_b: palette_temp FFDCD590, A11 times: spawn_misc_proc 14h (body_explode_spawner), kill process 18h, anim_play 4
pub fn fatality_pieces_loop(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFA2_5830);
    if c.call(super::obj::char_long, 0xFFA2_5600) {
        return;
    }
    c.a[9] = c.mov(c.a[0]);
    c.a[0] = c.movi(0xFFDC_D590);
    if c.call(super::animcmd::palette_temp, 0xFFA2_5670) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    fatality_pieces_loop_5680(c);
}

fn fatality_pieces_loop_5680(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[10]);
    c.a[10] = c.movk(0x3);
    c.a[0] = c.movi(0x14);
    if c.call(super::combo::spawn_misc_proc, 0xFFA2_5700) {
        return;
    }
    c.mmfm_sp(&[10]);
    c.a[0] = c.movi(0x18);
    if c.call(super::process::process_kill_id, 0xFFA2_5770) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA2_5780, 0xFF9B_B540);  // anim_play
}

pub fn fatality_pieces_loop_b(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return fatality_pieces_loop_5680(c);
    }
    super::pstk_ret(c, 0xFFA2_5820);
}

/// move_to_opponent, obj_flip_x, obj_nudge (A0, A1)
pub fn align_to_opp_nudge(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    if c.call(super::obj::move_to_opponent, 0xFFA2_73E0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA2_7410) {
        return;
    }
    c.mmfm_sp(&[0, 1]);
    super::jump_ptr(c, 0xFF9B_CBA0);  // obj_nudge
}

/// A1 = kind (nothing if 10621C0 is set): finisher_kind, processes 100h/101h
pub fn finisher_begin(c: &mut Ctx) {
    c.a[4] = c.ld(0x0106_21C0, 0);
    if c.cc(Cc::Ne) {
        return finisher_begin_78c0(c);
    }
    c.st_(0x0106_2130, 0, c.a[1]);
    c.st_(0x0106_2730, 0, c.a[1]);
    if c.call(super::misc::move_begin, 0xFFA2_7750) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA2_7BC0);
    if c.call(super::process::process_create, 0xFFA2_77D0) {
        return;
    }
    c.a[0] = c.ld(0x0106_2130, 0);
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFFA2_7910);
    if c.call(super::process::process_create, 0xFFA2_78B0) {
        return;
    }
}

fn finisher_begin_78c0(c: &mut Ctx) {
    c.mmfm_sp(&[4]);
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// finisher_begin's process: kills process 12h, 1062210 = 1, fade_out_proc (101h), palette_fade_all FFB05330, 7 frames, kills it, 105F350 = 0, FFA27C60
pub fn finisher_fade_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    if c.call(super::process::process_kill_id, 0xFFA2_7960) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2210, 0, c.a[0]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.movi(0x800);
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFF96_E630);
    if c.call(super::process::process_create, 0xFFA2_7A50) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[0] = c.movi(0xFFB0_5330);
    if c.call(super::palette::palette_fade_all, 0xFFA2_7AD0) {
        return;
    }
    c.a[0] = c.movi(0x7);
    if c.call(super::process::process_sleep, 0xFFA2_7B20) {
        return;
    }
    finisher_fade_proc_b(c);
}

pub fn finisher_fade_proc_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x101);
    if c.call(super::process::process_kill_id, 0xFFA2_7B70) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0105_F350, 0, c.a[0]);
    super::jump_ptr(c, 0xFFA2_7C60);
}

/// call_as_opponent(face_opponent)
pub fn opp_face(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9B_3FB0);
    super::jump_ptr(c, 0xFF9B_9050);  // call_as_opponent
}

pub fn char_anim_alt_stub(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB0_2A90);  // char_anim_alt
}

/// move_animality: finisher_begin 3, sleep 1Eh, through the process stack
pub fn animality_begin(c: &mut Ctx) {
    c.a[1] = c.movi(0x3);
    if super::call_ptr(c, 0xFFA2_7680, 0xFFA2_CAD0) {  // finisher_begin
        return;
    }
    c.a[0] = c.movi(0x1E);
    if c.call(super::process::process_sleep, 0xFFA2_CB20) {
        return;
    }
    animality_begin_b(c);
}

pub fn animality_begin_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA2_CB40);
}

/// not reached in make finishers
pub fn mileena_animality(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_CEC0, 0xFFA2_FD20);  // animality_approach
}

pub fn mileena_animality_b(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[9] = c.movi(0x19);
    if c.call(super::obj::char_anim_alt, 0xFFA2_CF90) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFFA2_CFD0) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA2_D000) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA2_D050) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFE0);
    c.a[1] = c.movi(0x20);
    if c.call(super::obj::obj_nudge, 0xFFA2_D0C0) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_F110, 0xFFA2_D0E0) {  // obj_on_floor_9
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA2_D110) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[11] = c.movk(0x3);
    mileena_animality_d130(c);
}

fn mileena_animality_d130(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA2_D150, 0xFF9B_BDE0);  // anim_play_b
}

pub fn mileena_animality_c(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return mileena_animality_d130(c);
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA2_D460);
    if c.call(super::process::process_create, 0xFFA2_D250) {
        return;
    }
    let src = c.a[13] + 0x140;
    let dst = c.a[0] + 0x140;
    c.mvm(src, dst, 1);
    let src = c.a[13] + 0x170;
    let dst = c.a[0] + 0x170;
    c.mvm(src, dst, 1);
    c.a[11] = c.movk(0x2);
    mileena_animality_d2c0(c);
}

fn mileena_animality_d2c0(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA2_D2E0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn mileena_animality_d(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return mileena_animality_d2c0(c);
    }
    c.a[7] = c.movi(0xFF9F_E1B0);
    if c.call(super::throw::opp_set_entry, 0xFFA2_D3C0) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA2_D410) {
        return;
    }
    mileena_animality_e(c);
}

pub fn mileena_animality_e(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA2_D440) {
        return;
    }
    super::jump_ptr(c, 0xFFA3_6EE0);
}

/// mileena_animality: 3Ch times every 2 frames a mileena_anim_fx_proc process
pub fn mileena_anim_fx(c: &mut Ctx) {
    c.a[11] = c.movi(0x3C);
    mileena_anim_fx_d480(c);
}

fn mileena_anim_fx_d480(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFA2_D4D0) {
        return;
    }
    mileena_anim_fx_b(c);
}

pub fn mileena_anim_fx_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA2_D5F0);
    if c.call(super::process::process_create, 0xFFA2_D550) {
        return;
    }
    let src = c.a[13] + 0x140;
    let dst = c.a[0] + 0x140;
    c.mvm(src, dst, 1);
    let src = c.a[13] + 0x170;
    let dst = c.a[0] + 0x170;
    c.mvm(src, dst, 1);
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return mileena_anim_fx_d480(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// MOVI A7 at FFA2D4F0 (CALLA  process_create MOVE   *A13(140h),*A0(140h),1)
pub fn mileena_anim_fx_proc(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[9] = c.mov(c.a[10]);
    if c.call(super::obj::anim_skip_segment, 0xFFA2_D640) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFFA2_D680) {
        return;
    }
    let src = c.a[11] + 0x90;
    let dst = c.a[8] + 0x90;
    c.mvm(src, dst, 0);
    let src = c.a[11] + 0xB0;
    let dst = c.a[8] + 0xB0;
    c.mvm(src, dst, 0);
    c.a[4] = c.ld(c.a[11] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Eq) {
        return mileena_anim_fx_proc_d750(c);
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFFA2_D750) {
        return;
    }
    mileena_anim_fx_proc_d750(c);
}

fn mileena_anim_fx_proc_d750(c: &mut Ctx) {
    if c.call(super::objlist::obj_insert_a8, 0xFFA2_D780) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if super::call_ptr(c, 0xFF96_A630, 0xFFA2_D7E0) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x0001_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFA2_D840) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFF96_A630, 0xFFA2_D8A0) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x0001_0000);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA2_D910, 0xFF9B_BDE0);  // anim_play_b
}

pub fn mileena_anim_fx_proc_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xC);
    if c.call(super::process::process_sleep, 0xFFA2_D9D0) {
        return;
    }
    mileena_anim_fx_proc_c(c);
}

pub fn mileena_anim_fx_proc_c(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA2_DA10) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn scorpion_animality(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_DA40, 0xFFA2_FD20);  // animality_approach
}

pub fn scorpion_animality_b(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFD5_0840);
    if c.call(super::create::obj_create, 0xFFA2_DB20) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA2_DB50) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA2_DBA0) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_F110, 0xFFA2_DBC0) {  // obj_on_floor_9
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA2_DBF0) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFFA2_ED90, 0xFFA2_DC40) {  // set_xvel_facing
        return;
    }
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[9] = c.movi(0xFFA2_E690);
    if c.call(super::objfx::anim_step_b, 0xFFA2_DCC0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA2_DD10) {
        return;
    }
    scorpion_animality_c(c);
}

pub fn scorpion_animality_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    if c.call(super::anim::anim_set_rate, 0xFFA2_DD50) {
        return;
    }
    scorpion_animality_dd50(c);
}

fn scorpion_animality_dd50(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA2_DDA0) {
        return;
    }
    scorpion_animality_d(c);
}

pub fn scorpion_animality_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_E480, 0xFFA2_DDC0) {  // anim_tick_sound
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.ld(c.a[10] + 0x90, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.a[1] = c.abs(c.a[1]);
    c.cmp(c.a[1], 0x8);
    if c.cc(Cc::Hi) {
        return scorpion_animality_dd50(c);
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA2_E190);
    if c.call(super::process::process_create, 0xFFA2_DED0) {
        return;
    }
    let src = c.a[13] + 0x140;
    let dst = c.a[0] + 0x140;
    c.mvm(src, dst, 1);
    let src = c.a[13] + 0x170;
    let dst = c.a[0] + 0x170;
    c.mvm(src, dst, 1);
    if super::call_ptr(c, 0xFFA3_EE60, 0xFFA2_DF50) {  // opp_camera_follow
        return;
    }
    if c.call(super::obj::obj_stop, 0xFFA2_DF80) {
        return;
    }
    c.a[10] = c.movi(0x10);
    scorpion_animality_dfa0(c);
}

fn scorpion_animality_dfa0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA2_DFF0) {
        return;
    }
    scorpion_animality_e(c);
}

pub fn scorpion_animality_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_E480, 0xFFA2_E010) {  // anim_tick_sound
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return scorpion_animality_dfa0(c);
    }
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFFA2_ED90, 0xFFA2_E070) {  // set_xvel_facing
        return;
    }
    c.a[10] = c.movi(0x20);
    scorpion_animality_e090(c);
}

fn scorpion_animality_e090(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA2_E0E0) {
        return;
    }
    scorpion_animality_f(c);
}

pub fn scorpion_animality_f(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_E480, 0xFFA2_E100) {  // anim_tick_sound
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return scorpion_animality_e090(c);
    }
    if c.call(super::obj::obj_stop, 0xFFA2_E140) {
        return;
    }
    if c.call(super::misc::finisher_end, 0xFFA2_E170) {
        return;
    }
    super::jump_ptr(c, 0xFFA3_6EE0);
}

/// scorpion_animality's process: object FFD50840 at the fighter on the floor, anim_play_b FFA2E730 (5), 20h frames, opponent gets scorpion_anml_victim
pub fn scorpion_anml_obj(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFD5_0840);
    if c.call(super::create::obj_create, 0xFFA2_E200) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA2_E230) {
        return;
    }
    let src = c.a[11] + 0x90;
    let dst = c.a[8] + 0x90;
    c.mvm(src, dst, 0);
    if super::call_ptr(c, 0xFFA3_F110, 0xFFA2_E280) {  // obj_on_floor_9
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA2_E2B0) {
        return;
    }
    c.a[9] = c.movi(0xFFA2_E730);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA2_E2F0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn scorpion_anml_obj_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA2_E3B0) {
        return;
    }
    scorpion_anml_obj_c(c);
}

pub fn scorpion_anml_obj_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA2_E540);
    if c.call(super::throw::opp_set_entry, 0xFFA2_E410) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA2_E450) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// anim_tick; sound_pick_1F0F when the frame's count is 1 (scorpion_animality)
pub fn anim_tick_sound(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA2_E4B0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return;
    }
    if super::call_ptr(c, 0xFFB5_7F60, 0xFFA2_E530) {  // sound_pick_1F0F
        return;
    }
}

/// scorpion_animality's process (as the opponent): a sound, no shadow, misc proc 18h, screen_flash, FFA36EE0
pub fn scorpion_anml_victim(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA2_E570) {
        return;
    }
    if c.call(super::obj::flags_no_shadow, 0xFFA2_E5A0) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::combo::spawn_misc_proc, 0xFFA2_E5F0) {
        return;
    }
    c.a[8] = c.mov(c.a[11]);
    super::pstk_call(c, 0xFFA2_E600, 0xFFB5_3D80);  // screen_flash
}

pub fn scorpion_anml_victim_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA3_6EE0);
}

pub fn reptile_animality(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_E8D0, 0xFFA2_FD20);  // animality_approach
}

pub fn reptile_animality_b(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFD5_0690);
    if c.call(super::create::obj_create, 0xFFA2_E9B0) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA2_E9E0) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA2_EA30) {
        return;
    }
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[1] = c.ld(c.a[8] + 0x130, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[0] = c.sub(c.a[0], 0x9);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFA2_EAF0) {
        return;
    }
    c.a[7] = c.movi(0xFFA2_EE10);
    if c.call(super::throw::opp_set_entry, 0xFFA2_EB50) {
        return;
    }
    c.a[0] = c.movi(0x50);
    if c.call(super::process::process_sleep, 0xFFA2_EBA0) {
        return;
    }
    reptile_animality_c(c);
}

pub fn reptile_animality_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    if super::call_ptr(c, 0xFFA2_ED90, 0xFFA2_EBF0) {  // set_xvel_facing
        return;
    }
    c.a[9] = c.movi(0xFFA2_F290);
    c.a[10] = c.movi(0x14);
    reptile_animality_ec40(c);
}

fn reptile_animality_ec40(c: &mut Ctx) {
    if c.call(super::objfx::anim_step_b, 0xFFA2_EC70) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA2_ECC0) {
        return;
    }
    reptile_animality_d(c);
}

pub fn reptile_animality_d(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return reptile_animality_ec40(c);
    }
    if c.call(super::misc::finisher_end, 0xFFA2_ED00) {
        return;
    }
    reptile_animality_ed00(c);
}

fn reptile_animality_ed00(c: &mut Ctx) {
    if c.call(super::objfx::anim_step_b, 0xFFA2_ED30) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA2_ED80) {
        return;
    }
    reptile_animality_e(c);
}

pub fn reptile_animality_e(c: &mut Ctx) {
    reptile_animality_ed00(c);
}

/// xvel = A0, negated when flipped
pub fn set_xvel_facing(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Eq) {
        return set_xvel_facing_ede0(c);
    }
    c.a[0] = c.neg(c.a[0]);
    set_xvel_facing_ede0(c);
}

fn set_xvel_facing_ede0(c: &mut Ctx) {
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
}

/// (reptile animality and friendship)
pub fn animality_shake_proc(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F790, 0xFFA2_EE40) {  // camera_follow
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA2_EE70) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA2_EEA0) {
        return;
    }
    c.a[9] = c.movi(0x48);
    if c.call(super::fighter::char_anim_at, 0xFFA2_EEF0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x8);
    super::pstk_call(c, 0xFFA2_EF20, 0xFF9B_87F0);  // obj_shake
}

pub fn animality_shake_proc_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x14);
    if c.call(super::process::process_sleep, 0xFFA2_EFE0) {
        return;
    }
    animality_shake_proc_c(c);
}

pub fn animality_shake_proc_c(c: &mut Ctx) {
    if c.call(super::obj::obj_flip_x, 0xFFA2_F010) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_F050, 0xFFA2_F030) {  // camera_stop
        return;
    }
    if c.call(super::obj::push_off_500, 0xFFA2_F060) {
        return;
    }
    if super::call_ptr(c, 0xFF9A_FDF0, 0xFFA2_F090) {  // both_set_free_x
        return;
    }
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::obj::set_xvel_back, 0xFFA2_F0F0) {
        return;
    }
    c.a[9] = c.movi(0x46);
    if c.call(super::obj::char_anim, 0xFFA2_F140) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFA2_F180) {
        return;
    }
    c.a[10] = c.movi(0x50);
    animality_shake_proc_f1a0(c);
}

fn animality_shake_proc_f1a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA2_F1F0) {
        return;
    }
    animality_shake_proc_d(c);
}

pub fn animality_shake_proc_d(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA2_F220) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return animality_shake_proc_f1a0(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFA2_F260) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

pub fn jade_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA2_F390) {  // push_off_500_jmp
        return;
    }
    super::pstk_call(c, 0xFFA2_F390, 0xFFA2_FD20);  // animality_approach
}

pub fn jade_animality_b(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[9] = c.movk(0xC);
    if c.call(super::obj::char_anim_alt, 0xFFA2_F450) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFFA2_F490) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA2_F4E0) {
        return;
    }
    c.a[1] = c.clr();
    c.a[0] = c.movi(0x60);
    if c.call(super::obj::obj_nudge, 0xFFA2_F540) {
        return;
    }
    if c.call(super::obj::z_set_51, 0xFFA2_F570) {
        return;
    }
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[1] = c.ld(c.a[8] + 0x130, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[0] = c.sub(c.a[0], 0x9);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFA2_F630) {
        return;
    }
    c.st_(c.a[13] + 0x230, 1, c.a[9]);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA2_F660, 0xFF9B_BDE0);  // anim_play_b
}

pub fn jade_animality_c(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[13] + 0x230, 1);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA2_F700, 0xFF9B_BDE0);  // anim_play_b
}

pub fn jade_animality_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x92);
    if c.call(super::sound::sound_call, 0xFFA2_F7C0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA2_F7D0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn jade_animality_e(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[9]);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA2_F860, 0xFF9B_BDE0);  // anim_play_b
}

pub fn jade_animality_f(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA1_5840);
    if c.call(super::throw::opp_set_entry, 0xFFA2_F930) {
        return;
    }
    super::pstk_call(c, 0xFFA2_F930, 0xFFA2_FCD0);  // jade_animality_play
}

pub fn jade_animality_g(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_F9A0, 0xFFA2_FCD0);  // jade_animality_play
}

pub fn jade_animality_h(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_FA10, 0xFFA2_FCD0);  // jade_animality_play
}

pub fn jade_animality_i(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA2_FAD0) {
        return;
    }
    jade_animality_j(c);
}

pub fn jade_animality_j(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA2_FAE0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn jade_animality_k(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[13] + 0x230, 1);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA2_FB80, 0xFF9B_BDE0);  // anim_play_b
}

pub fn jade_animality_l(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA2_FC20) {
        return;
    }
    jade_animality_fc20(c);
}

fn jade_animality_fc20(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[13] + 0x230, 1);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA2_FC50, 0xFF9B_BDE0);  // anim_play_b
}

pub fn jade_animality_m(c: &mut Ctx) {
    jade_animality_fc20(c);
}

/// anim_play_b 3 on script A11
pub fn jade_animality_play(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[11]);
    c.a[0] = c.movk(0x3);
    super::jump_ptr(c, 0xFF9B_BDE0);  // anim_play_b
}

/// most animalities: face the victim, sound 3Ah, 20h frames, sound 8Ch ...
pub fn animality_approach(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFA2_FD50) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA2_FD70) {  // sound_3A
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA2_FDC0) {
        return;
    }
    animality_approach_b(c);
}

pub fn animality_approach_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x8C);
    if c.call(super::sound::sound_call, 0xFFA2_FE10) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[0] = c.movi(0x1E);
    if c.call(super::combo::spawn_misc_proc, 0xFFA2_FE70) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA2_FEC0) {
        return;
    }
    animality_approach_c(c);
}

pub fn animality_approach_c(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA2_FEF0) {
        return;
    }
    super::pstk_ret(c, 0xFFA2_FF10);
}

pub fn kitana_animality(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_FF20, 0xFFA2_FD20);  // animality_approach
}

pub fn kitana_animality_b(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    c.a[11] = c.mov(c.a[8]);
    c.a[9] = c.movk(0x9);
    if c.call(super::obj::char_anim_alt, 0xFFA2_FFF0) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFFA3_0030) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFA3_0080) {
        return;
    }
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[1] = c.ld(c.a[8] + 0x130, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[0] = c.sub(c.a[0], 0x9);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFA3_0140) {
        return;
    }
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFA3_0150, 0xFF9B_BDE0);  // anim_play_b
}

pub fn kitana_animality_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x92);
    if c.call(super::sound::sound_call, 0xFFA3_0210) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA3_0220, 0xFF9B_BDE0);  // anim_play_b
}

pub fn kitana_animality_d(c: &mut Ctx) {
    if c.call(super::obj::z_set_51, 0xFFA3_02C0) {
        return;
    }
    c.a[0] = c.movi(0xFFF8_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x0006_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFA3_0370) {
        return;
    }
    c.a[0] = c.movi(0x9);
    if c.call(super::process::process_sleep, 0xFFA3_03C0) {
        return;
    }
    kitana_animality_e(c);
}

pub fn kitana_animality_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_F050, 0xFFA3_03E0) {  // camera_stop
        return;
    }
    if c.call(super::obj::obj_stop, 0xFFA3_0410) {
        return;
    }
    c.a[7] = c.movi(0xFFA3_06A0);
    if c.call(super::throw::opp_set_entry, 0xFFA3_0470) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFA3_04B0) {
        return;
    }
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[11] = c.movi(0xC0);
    kitana_animality_04f0(c);
}

fn kitana_animality_04f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA3_0540) {
        return;
    }
    kitana_animality_f(c);
}

pub fn kitana_animality_f(c: &mut Ctx) {
    let src = c.a[10] + 0x40;
    let dst = c.a[8] + 0x40;
    c.mvm(src, dst, 1);
    if c.call(super::anim::anim_tick, 0xFFA3_05A0) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return kitana_animality_04f0(c);
    }
    c.a[11] = c.mov(c.a[8]);
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    let src = c.a[11] + 0x90;
    let dst = c.a[8] + 0x90;
    c.mvm(src, dst, 0);
    if c.call(super::misc::finisher_end, 0xFFA3_0640) {
        return;
    }
    if c.call(super::combo::fighter_palette, 0xFFA3_0670) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// kitana_animality's process: char anim 20h, a sound, face, back 3.0, kitana_anml_sounds, 140h frames ...
pub fn kitana_anml_anim(c: &mut Ctx) {
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFA3_06F0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFA3_0730) {
        return;
    }
    if c.call(super::obj::flags_set_free_x, 0xFFA3_0760) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA3_0790) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA3_07C0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFA3_0820) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA3_0A70);
    if c.call(super::process::process_create, 0xFFA3_08A0) {
        return;
    }
    c.a[10] = c.movi(0x140);
    c.a[0] = c.movk(0x1);
    kitana_anml_anim_08d0(c);
}

fn kitana_anml_anim_08d0(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[0]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA3_0940) {
        return;
    }
    kitana_anml_anim_b(c);
}

pub fn kitana_anml_anim_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA3_0970) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return kitana_anml_anim_0a00(c);
    }
    c.a[0] = c.movk(0x5);
    if c.call(super::react::blood_effect, 0xFFA3_09F0) {
        return;
    }
    c.a[0] = c.movk(0x5);
    kitana_anml_anim_0a00(c);
}

fn kitana_anml_anim_0a00(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kitana_anml_anim_08d0(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFA3_0A40) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// kitana_animality's process: sounds 24h and 25h six times, 10h frames apart
pub fn kitana_anml_sounds(c: &mut Ctx) {
    c.a[10] = c.movk(0x6);
    kitana_anml_sounds_0a80(c);
}

fn kitana_anml_sounds_0a80(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFA3_0AD0) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFA3_0B20) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA3_0B70) {
        return;
    }
    kitana_anml_sounds_b(c);
}

pub fn kitana_anml_sounds_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kitana_anml_sounds_0a80(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn cyrax_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_0BD0) {  // sound_3A
        return;
    }
    c.a[9] = c.movi(0xFFA3_C1B0);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_0C30) {  // animality_morph
        return;
    }
    cyrax_animality_b(c);
}

pub fn cyrax_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_0C50) {  // push_off_500_jmp
        return;
    }
    if super::call_ptr(c, 0xFFA3_F050, 0xFFA3_0C70) {  // camera_stop
        return;
    }
    c.a[0] = c.movi(0x000A_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_0CD0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA3_0D20) {
        return;
    }
    cyrax_animality_c(c);
}

pub fn cyrax_animality_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_F000, 0xFFA3_0D40) {  // kill_id_9
        return;
    }
    c.a[0] = c.movi(0x48);
    if c.call(super::process::process_sleep, 0xFFA3_0D90) {
        return;
    }
    cyrax_animality_d(c);
}

pub fn cyrax_animality_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x92);
    if c.call(super::sound::sound_call, 0xFFA3_0DE0) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFA3_0E10) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA3_0E40) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFA3_0E70) {
        return;
    }
    if c.call(super::obj::z_set_4e, 0xFFA3_0EA0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA3_0EB0, 0xFF9B_B540);  // anim_play
}

pub fn cyrax_animality_e(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_11B0);
    if c.call(super::throw::opp_set_entry, 0xFFA3_0F80) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFA3_0FE0) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFA3_1030) {
        return;
    }
    cyrax_animality_f(c);
}

pub fn cyrax_animality_f(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA3_1040, 0xFF9B_B540);  // anim_play
}

pub fn cyrax_animality_g(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA3_10E0) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_1130) {
        return;
    }
    cyrax_animality_h(c);
}

pub fn cyrax_animality_h(c: &mut Ctx) {
    if c.call(super::obj::flags_clr_20, 0xFFA3_1160) {
        return;
    }
    c.a[9] = c.movi(0xFFA3_C1B0);
    super::jump_ptr(c, 0xFFA3_E9B0);
}

/// cyrax_animality's process: a sound, misc proc 20h three times, sounds 24h / 25h, shake_screen, no shadow, idle
pub fn cyrax_anml_victim(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA3_11E0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::combo::spawn_misc_proc, 0xFFA3_1230) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFA3_1280) {
        return;
    }
    cyrax_anml_victim_b(c);
}

pub fn cyrax_anml_victim_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::combo::spawn_misc_proc, 0xFFA3_12D0) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFA3_1320) {
        return;
    }
    cyrax_anml_victim_c(c);
}

pub fn cyrax_anml_victim_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::combo::spawn_misc_proc, 0xFFA3_1370) {
        return;
    }
    cyrax_anml_victim_d(c);
}

pub fn cyrax_anml_victim_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFA3_13C0) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFA3_1410) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFA3_1470) {
        return;
    }
    if c.call(super::obj::flags_no_shadow, 0xFFA3_14A0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

pub fn kunglao_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_14F0) {  // sound_3A
        return;
    }
    c.a[9] = c.movi(0xFFA3_A8F0);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_1550) {  // animality_morph
        return;
    }
    kunglao_animality_b(c);
}

pub fn kunglao_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_1570) {  // push_off_500_jmp
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::process::process_sleep, 0xFFA3_15C0) {
        return;
    }
    kunglao_animality_c(c);
}

pub fn kunglao_animality_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x95);
    if c.call(super::sound::sound_call, 0xFFA3_1610) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_1670) {
        return;
    }
    c.a[0] = c.movk(0x7);
    super::pstk_call(c, 0xFFA3_1680, 0xFF9B_B540);  // anim_play
}

pub fn kunglao_animality_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_83D0);
    if c.call(super::throw::opp_set_entry, 0xFFA3_1750) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFF9B_9170, 0xFFA3_17B0) {  // opp_set_xvel_back
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFA3_17C0, 0xFF9B_B540);  // anim_play
}

pub fn kunglao_animality_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF00, 0xFFA3_1850) {  // fighter_stop_jmp
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA3_18A0) {
        return;
    }
    kunglao_animality_f(c);
}

pub fn kunglao_animality_f(c: &mut Ctx) {
    if c.call(super::obj::opp_stop, 0xFFA3_18D0) {
        return;
    }
    c.a[0] = c.movi(0x0005_0010);
    super::pstk_call(c, 0xFFA3_1900, 0xFF9B_B840);  // anim_play_n
}

pub fn kunglao_animality_g(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA3_A8F0);
    c.a[14] = c.movk(0x5);
    if c.call(super::misc::anim_skip_segments, 0xFFA3_19E0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA3_1A10) {
        return;
    }
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA3_1A40) {  // opp_set_idle
        return;
    }
    c.a[0] = c.movi(0x28);
    if c.call(super::process::process_sleep, 0xFFA3_1A90) {
        return;
    }
    kunglao_animality_h(c);
}

pub fn kunglao_animality_h(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA3_A8F0);
    super::jump_ptr(c, 0xFFA3_E9B0);
}

pub fn shang_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_1ED0) {  // sound_3A
        return;
    }
    c.a[9] = c.movi(0xFFA3_B730);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_1F30) {  // animality_morph
        return;
    }
    shang_animality_b(c);
}

pub fn shang_animality_b(c: &mut Ctx) {
    if c.call(super::obj::z_set_51, 0xFFA3_1F60) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_1F70, 0xFF9B_B540);  // anim_play
}

pub fn shang_animality_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_1370);
    if c.call(super::throw::opp_set_entry, 0xFFA3_2040) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFA3_20A0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA3_20F0) {
        return;
    }
    shang_animality_d(c);
}

pub fn shang_animality_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_2100, 0xFF9B_B540);  // anim_play
}

pub fn shang_animality_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA3_21C0) {
        return;
    }
    shang_animality_f(c);
}

pub fn shang_animality_f(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA3_B730);
    super::jump_ptr(c, 0xFFA3_E9B0);
}

pub fn sheeva_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_2230) {  // sound_3A
        return;
    }
    c.a[9] = c.movi(0xFFA3_D0F0);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_2290) {  // animality_morph
        return;
    }
    sheeva_animality_b(c);
}

pub fn sheeva_animality_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_22A0, 0xFF9B_B540);  // anim_play
}

pub fn sheeva_animality_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_2410);
    if c.call(super::throw::opp_set_entry, 0xFFA3_2370) {
        return;
    }
    c.a[0] = c.movi(0x80);
    if c.call(super::process::process_sleep, 0xFFA3_23C0) {
        return;
    }
    sheeva_animality_d(c);
}

pub fn sheeva_animality_d(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA3_D0F0);
    super::jump_ptr(c, 0xFFA3_ED70);
}

/// sheeva_animality's process: face, back 4.0, random sound, char_anim_play, stop, char anim 48h, brighten (FFA32850) ...
pub fn sheeva_anml_anim(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFA3_2440) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFA3_24A0) {
        return;
    }
    if c.call(super::sound::pick_random_inline4, 0xFFA3_24D0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFA3_2510) {
        return;
    }
    c.a[9] = c.movi(0x0005_0020);
    super::pstk_call(c, 0xFFA3_2540, 0xFF9B_B100);  // char_anim_play
}

pub fn sheeva_anml_anim_b(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFA3_25E0) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA3_2610) {
        return;
    }
    c.a[9] = c.movi(0x48);
    if c.call(super::fighter::char_anim_at, 0xFFA3_2660) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x140, 0);
    c.a[10] = c.movk(0x3);
    c.a[5] = c.movk(0x6);
    c.a[11] = c.movi(0xFFA3_2850);
    if super::call_ptr(c, 0xFF96_C8B0, 0xFFA3_2700) {  // brighten_start
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x14);
    super::pstk_call(c, 0xFFA3_2730, 0xFF9B_87F0);  // obj_shake
}

pub fn sheeva_anml_anim_c(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA3_27D0) {
        return;
    }
    c.a[0] = c.movi(0x15);
    if c.call(super::combo::spawn_misc_proc, 0xFFA3_2820) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

pub fn kabal_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_2930) {  // sound_3A
        return;
    }
    c.a[9] = c.movi(0xFFA3_E290);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_2990) {  // animality_morph
        return;
    }
    kabal_animality_b(c);
}

pub fn kabal_animality_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_29F0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA3_2A00, 0xFF9B_B540);  // anim_play
}

pub fn kabal_animality_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_2C70);
    if c.call(super::throw::opp_set_entry, 0xFFA3_2AD0) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFA3_2B00) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA3_2B50) {
        return;
    }
    kabal_animality_d(c);
}

pub fn kabal_animality_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_2B60, 0xFF9B_B540);  // anim_play
}

pub fn kabal_animality_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA3_2C20) {
        return;
    }
    kabal_animality_f(c);
}

pub fn kabal_animality_f(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA3_E290);
    super::jump_ptr(c, 0xFFA3_E9B0);
}

/// kabal_animality's process: blood_effect 1, shake_screen, a sound, random sound, fighter_jump0 (3.0, -15.0, 0.5000) anim 1Eh, then FFAF1370
pub fn kabal_anml_victim(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFA3_2CB0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFA3_2D10) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA3_2D40) {
        return;
    }
    if c.call(super::sound::pick_random_inline4, 0xFFA3_2D70) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movi(0xFFEB_0000);
    c.a[2] = c.movi(0x5000);
    c.a[3] = c.movk(0x4);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFA3_2E20, 0xFF9B_41E0);  // fighter_jump0
}

pub fn kabal_anml_victim_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

pub fn sektor_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_2EE0) {  // sound_3A
        return;
    }
    if super::call_ptr(c, 0xFFA3_EE60, 0xFFA3_2F00) {  // opp_camera_follow
        return;
    }
    c.a[9] = c.movi(0xFFA3_B0B0);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_2F60) {  // animality_morph
        return;
    }
    sektor_animality_b(c);
}

pub fn sektor_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_2F80) {  // push_off_500_jmp
        return;
    }
    if c.call(super::obj::flags_set_free_x, 0xFFA3_2FB0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFA3_2FF0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::sound::char_sound, 0xFFA3_3040) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_E000);
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_30E0) {
        return;
    }
    c.a[11] = c.movi(0xFFA3_3950);
    super::pstk_call(c, 0xFFA3_3110, 0xFFA3_41A0);  // sektor_anim_wait_stop
}

pub fn sektor_animality_c(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFA3_31B0) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA3_31E0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA3_3210) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FE71);
    c.a[1] = c.movi(0xFFFF_FFC0);
    if c.call(super::obj::obj_nudge, 0xFFA3_3280) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::sound::char_sound, 0xFFA3_32D0) {
        return;
    }
    c.a[0] = c.movi(0x000A_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_3330) {
        return;
    }
    c.a[11] = c.movi(0xFFA3_38D0);
    super::pstk_call(c, 0xFFA3_3360, 0xFFA3_4260);  // anim_tick_until
}

pub fn sektor_animality_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_3B30);
    if c.call(super::throw::opp_set_entry, 0xFFA3_3430) {
        return;
    }
    let src = c.a[8] + 0x40;
    let dst = c.a[0] + 0x230;
    c.mvm(src, dst, 1);
    c.a[11] = c.movi(0xFFA3_3850);
    super::pstk_call(c, 0xFFA3_3490, 0xFFA3_4260);  // anim_tick_until
}

pub fn sektor_animality_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA3_3550) {
        return;
    }
    sektor_animality_f(c);
}

pub fn sektor_animality_f(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFA3_3580) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA3_35B0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA3_35E0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFA0);
    c.a[1] = c.movi(0xFFFF_FF03);
    if c.call(super::obj::obj_nudge, 0xFFA3_3650) {
        return;
    }
    c.a[0] = c.movi(0x0005_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[11] = c.movi(0xFFA3_37C0);
    super::pstk_call(c, 0xFFA3_36D0, 0xFFA3_41A0);  // sektor_anim_wait_stop
}

pub fn sektor_animality_g(c: &mut Ctx) {
    if c.call(super::obj::set_on_ground, 0xFFA3_3770) {
        return;
    }
    c.a[9] = c.movi(0xFFA3_B0B0);
    super::jump_ptr(c, 0xFFA3_E9B0);
}

/// anim_tick_until condition: C (FFA3EFB0) while height_above_ground > 3
pub fn sektor_anim_cond_land(c: &mut Ctx) {
    if c.call(super::obj::height_above_ground, 0xFFA3_37F0) {
        return;
    }
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Gt) {
        return super::jump_ptr(c, 0xFFA3_EFB0);
    }
    super::jump_ptr(c, 0xFFA3_EF90);
}

/// C while x_distance < 100h ... (FFA3EFB0 / FFA3EF90)
pub fn sektor_anim_cond_far(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF30, 0xFFA3_3870) {  // x_distance_jmp2
        return;
    }
    c.cmp(c.a[3], 0x100);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFA3_EFB0);
    }
    super::jump_ptr(c, 0xFFA3_EF90);
}

/// C while x_distance > 20h
pub fn sektor_anim_cond_close(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF30, 0xFFA3_38F0) {  // x_distance_jmp2
        return;
    }
    c.cmp(c.a[3], 0x20);
    if c.cc(Cc::Gt) {
        return super::jump_ptr(c, 0xFFA3_EFB0);
    }
    super::jump_ptr(c, 0xFFA3_EF90);
}

/// same test as sektor_anim_cond_far (x_distance < 100h)
pub fn sektor_anim_cond_far2(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF30, 0xFFA3_3970) {  // x_distance_jmp2
        return;
    }
    c.cmp(c.a[3], 0x100);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFA3_EFB0);
    }
    super::jump_ptr(c, 0xFFA3_EF90);
}

/// shake 80008h, sound, blood_effect 1, fatality_objs_create ...
pub fn sektor_anim_gore(c: &mut Ctx) {
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFA3_3A30) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFA3_3A60) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFA3_3AA0) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_3EF0, 0xFFA3_3AC0) {  // fatality_objs_create
        return;
    }
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    super::jump_ptr(c, 0xFFA3_3C80);
}

/// (kitana_fatality_a, sektor_animality) shake 60008h, blood
pub fn fatality_blood_proc(c: &mut Ctx) {
    c.a[11] = c.movi(0x0006_0008);
    if c.call(super::attack::shake_screen, 0xFFA3_3B90) {
        return;
    }
    if c.call(super::sound::pick_random_inline4, 0xFFA3_3BC0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFA3_3C00) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_3EF0, 0xFFA3_3C20) {  // fatality_objs_create
        return;
    }
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0xFFFE_0000);
    fatality_blood_proc_b(c);
}

pub fn fatality_blood_proc_b(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[13] + 0x250, 1);
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Eq) {
        return fatality_blood_proc_3cf0(c);
    }
    c.a[0] = c.neg(c.a[0]);
    fatality_blood_proc_3cf0(c);
}

fn fatality_blood_proc_3cf0(c: &mut Ctx) {
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.a[10] = c.movi(0x6000);
    super::pstk_call(c, 0xFFA3_3D30, 0xFFA0_D5D0);  // piece_fall_proc
}

pub fn fatality_blood_proc_c(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFFA3_3DD0) {
        return;
    }
    c.a[1] = c.movi(0xFFFE_0000);
    c.a[10] = c.movi(0x6000);
    super::pstk_call(c, 0xFFA3_3E20, 0xFFA0_D5D0);  // piece_fall_proc
}

pub fn fatality_blood_proc_d(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline4, 0xFFA3_3EC0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// (fatality_blood_proc) sound_group_9, no shadow, up to 14h objects from the char_long list FF8C3F00 aligned to A8, z 14h down
pub fn fatality_objs_create(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA3_3F20) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    if c.call(super::obj::flags_no_shadow, 0xFFA3_3F60) {
        return;
    }
    c.a[0] = c.movi(0xFF8C_3F00);
    if c.call(super::obj::char_long, 0xFFA3_3FC0) {
        return;
    }
    c.a[14] = c.ld(0x0106_08C0, 1);
    c.st_(c.a[13] + 0x250, 1, c.a[14]);
    c.a[11] = c.movk(0x14);
    fatality_objs_create_4020(c);
}

fn fatality_objs_create_4020(c: &mut Ctx) {
    loop {
        let a = c.a[0];
        c.a[0] = c.a[0].wrapping_add(c.fsize(1));
        c.a[5] = c.ld(a, 1);
        if c.cc(Cc::Eq) {
            return super::jump_ptr(c, 0xFFA3_94C0);
        }
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[0]);
        if c.call(super::create::obj_create, 0xFFA3_4090) {
            return;
        }
        if super::call_ptr(c, 0xFFA1_1D80, 0xFFA3_40C0) {  // finisher_obj_palette
            return;
        }
        c.a[1] = c.mov(c.a[10]);
        c.a[0] = c.mov(c.a[8]);
        if c.call(super::objfx::obj_align_to, 0xFFA3_4110) {
            return;
        }
        if c.call(super::objlist::obj_insert_a8, 0xFFA3_4140) {
            return;
        }
        c.mmfm_sp(&[0]);
        c.st_(c.a[8] + 0xD0, 0, c.a[11]);
        c.a[11] = c.sub(c.a[11], 0x1);
        continue;
    }
}

/// anim_tick_until (A11 condition), then fighter_stop, through the process stack
pub fn sektor_anim_wait_stop(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA3_41A0, 0xFFA3_4260);  // anim_tick_until
}

pub fn sektor_anim_wait_stop_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF00, 0xFFA3_4230) {  // fighter_stop_jmp
        return;
    }
    super::pstk_ret(c, 0xFFA3_4250);
}

/// each frame anim_tick, then CALL A11 until C (sektor_animality)
pub fn anim_tick_until(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA3_42B0) {
        return;
    }
    anim_tick_until_b(c);
}

pub fn anim_tick_until_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA3_42E0) {
        return;
    }
    if super::call_ptr(c, c.a[11], 0xFFA3_42F0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return anim_tick_until(c);
    }
    super::pstk_ret(c, 0xFFA3_4320);
}

/// animality table FFA2CC50 entry 0Eh; no kind 4/5 move in Smoke's lists, so not reached (make finishers)
pub fn smoke_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_4350) {  // sound_3A
        return;
    }
    c.a[9] = c.movi(0xFFA3_DA90);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_43B0) {  // animality_morph
        return;
    }
    smoke_animality_b(c);
}

pub fn smoke_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_43D0) {  // push_off_500_jmp
        return;
    }
    if super::call_ptr(c, 0xFFA3_F050, 0xFFA3_43F0) {  // camera_stop
        return;
    }
    c.a[0] = c.movi(0x000A_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_4450) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA3_44A0) {
        return;
    }
    smoke_animality_c(c);
}

pub fn smoke_animality_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_F000, 0xFFA3_44D0) {  // kill_id_9
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFA3_4510) {
        return;
    }
    smoke_animality_4510(c);
}

fn smoke_animality_4510(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA3_4560) {
        return;
    }
    smoke_animality_d(c);
}

pub fn smoke_animality_d(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA3_4590) {
        return;
    }
    if c.call(super::obj::x_distance, 0xFFA3_45C0) {
        return;
    }
    c.cmp(c.a[3], 0x60);
    if c.cc(Cc::Hi) {
        return smoke_animality_4510(c);
    }
    c.a[9] = c.movi(0xFFA3_DA90);
    if c.call(super::obj::anim_skip_segment, 0xFFA3_4650) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA3_4680) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFA3_46B0) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFA3_4710) {
        return;
    }
    c.a[7] = c.movi(0xFFA3_4810);
    if c.call(super::throw::opp_set_entry, 0xFFA3_4770) {
        return;
    }
    c.a[0] = c.movi(0x60);
    if c.call(super::process::process_sleep, 0xFFA3_47C0) {
        return;
    }
    smoke_animality_e(c);
}

pub fn smoke_animality_e(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA3_DA90);
    super::jump_ptr(c, 0xFFA3_E9B0);
}

/// MOVI A7 at FFA34710 (CALLA  opp_set_entry MOVI   60h,A0)
pub fn smoke_animality_proc(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFA3_4850) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFA3_48B0) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA3_48E0) {
        return;
    }
    if c.call(super::sound::pick_random_inline4, 0xFFA3_4910) {
        return;
    }
    if c.call(super::obj::flags_set_free_x, 0xFFA3_4940) {
        return;
    }
    c.a[0] = c.movi(0x0013_0000);
    if c.call(super::obj::set_xvel_back, 0xFFA3_49A0) {
        return;
    }
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.a[0] = c.movi(0xD);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x4);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFA3_4A60, 0xFF9B_41E0);  // fighter_jump0
}

pub fn smoke_animality_proc_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

pub fn sindel_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_4B20) {  // sound_3A
        return;
    }
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_4B40) {  // push_off_500_jmp
        return;
    }
    c.a[9] = c.movi(0xFFA3_5400);
    c.a[10] = c.movk(0xA);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_4BA0) {  // animality_morph
        return;
    }
    sindel_animality_b(c);
}

pub fn sindel_animality_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_0010);
    super::pstk_call(c, 0xFFA3_4BD0, 0xFF9B_B840);  // anim_play_n
}

pub fn sindel_animality_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_52D0);
    if c.call(super::throw::opp_set_entry, 0xFFA3_4CA0) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_EE00, 0xFFA3_4CC0) {  // opp_face_me
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA3_4CF0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA3_4D20) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFD8);
    c.a[1] = c.movi(0xFFFF_FFB8);
    if c.call(super::obj::obj_nudge, 0xFFA3_4D90) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_F050, 0xFFA3_4DB0) {  // camera_stop
        return;
    }
    if super::call_ptr(c, 0xFF9A_FDF0, 0xFFA3_4DE0) {  // both_set_free_x
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if super::call_ptr(c, 0xFF9B_9170, 0xFFA3_4E40) {  // opp_set_xvel_back
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_4EA0) {
        return;
    }
    c.a[9] = c.movi(0xFFA3_5400);
    if c.call(super::obj::anim_skip_segment, 0xFFA3_4F00) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFA3_4F30) {
        return;
    }
    c.a[0] = c.movi(0x0004_001A);
    super::pstk_call(c, 0xFFA3_4F60, 0xFF9B_B840);  // anim_play_n
}

pub fn sindel_animality_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EEA0, 0xFFA3_4FF0) {  // opp_no_shadow2
        return;
    }
    if super::call_ptr(c, 0xFFA3_EF00, 0xFFA3_5010) {  // fighter_stop_jmp
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA3_5060) {
        return;
    }
    sindel_animality_e(c);
}

pub fn sindel_animality_e(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA3_5090) {
        return;
    }
    c.a[0] = c.movi(0x9);
    if c.call(super::process::process_kill_id, 0xFFA3_50E0) {
        return;
    }
    if c.call(super::combo::fighter_palette, 0xFFA3_5110) {
        return;
    }
    c.a[9] = c.clr();
    if c.call(super::fighter::char_anim_at, 0xFFA3_5150) {
        return;
    }
    if c.call(super::fighter::stand_on_floor, 0xFFA3_5180) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.add(c.a[0], 0x90);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[0] = c.add(c.a[0], 0x60);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.movi(0xFFFE_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    super::jump_ptr(c, 0xFFB5_F1A0);  // sindel_victory
}

/// sindel_animality's process: 8 frames, a sound, char_anim_play 3001Ch ...
pub fn sindel_anml_anim(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA3_5320) {
        return;
    }
    sindel_anml_anim_b(c);
}

pub fn sindel_anml_anim_b(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA3_5350) {
        return;
    }
    sindel_anml_anim_5350(c);
}

fn sindel_anml_anim_5350(c: &mut Ctx) {
    c.a[9] = c.movi(0x0003_001C);
    super::pstk_call(c, 0xFFA3_5380, 0xFF9B_B100);  // char_anim_play
}

pub fn sindel_anml_anim_c(c: &mut Ctx) {
    sindel_anml_anim_5350(c);
}

pub fn stryker_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_5680) {  // sound_3A
        return;
    }
    c.a[0] = c.movk(0x2);
    c.a[9] = c.movi(0xFFA3_5E30);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_56F0) {  // animality_morph
        return;
    }
    stryker_animality_b(c);
}

pub fn stryker_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_5710) {  // push_off_500_jmp
        return;
    }
    c.a[0] = c.movi(0x92);
    if c.call(super::sound::sound_call, 0xFFA3_5760) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_57B0) {
        return;
    }
    stryker_animality_c(c);
}

pub fn stryker_animality_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_57C0, 0xFF9B_B540);  // anim_play
}

pub fn stryker_animality_d(c: &mut Ctx) {
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFA3_5890) {
        return;
    }
    c.a[7] = c.movi(0xFFA3_5BB0);
    if c.call(super::throw::opp_set_entry, 0xFFA3_58F0) {
        return;
    }
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFA3_5940) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFA3_5990) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_59E0) {
        return;
    }
    stryker_animality_e(c);
}

pub fn stryker_animality_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_59F0, 0xFF9B_B540);  // anim_play
}

pub fn stryker_animality_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x27);
    if c.call(super::sound::sound_call, 0xFFA3_5AB0) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFA3_5AE0) {
        return;
    }
    c.a[9] = c.movi(0xFFA3_5E30);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_5B20, 0xFF9B_B6A0);  // char_anim_pstk
}

pub fn stryker_animality_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA3_ED70);
}

/// (liukang / stryker animalities) shake 60006h, blood, finisher palette
pub fn animality_blood_proc(c: &mut Ctx) {
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFA3_5C10) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA3_5C40) {
        return;
    }
    if c.call(super::sound::pick_random_inline4, 0xFFA3_5C70) {
        return;
    }
    animality_blood_proc_b(c);
}

pub fn animality_blood_proc_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    if c.call(super::react::blood_effect, 0xFFA3_5CB0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFF8C_4B60);
    c.a[9] = c.mov(c.a[0]);
    c.a[1] = c.ld(c.a[9], 1);
    c.a[1] = c.ld(c.a[1], 1);
    c.a[0] = c.ld(c.a[1] + 0x70, 1);
    if c.call(super::objfx::obj_set_palette, 0xFFA3_5D90) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFFA1_1D80, 0xFFA3_5DD0) {  // finisher_obj_palette
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA3_5E00) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

pub fn subzero_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_5FB0) {  // sound_3A
        return;
    }
    c.a[0] = c.movk(0x2);
    c.a[9] = c.movi(0xFFA3_64E0);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_6020) {  // animality_morph
        return;
    }
    subzero_animality_b(c);
}

pub fn subzero_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_6040) {  // push_off_500_jmp
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_6090) {
        return;
    }
    subzero_animality_c(c);
}

pub fn subzero_animality_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x95);
    if c.call(super::sound::sound_call, 0xFFA3_60E0) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_6140) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_6150, 0xFF9B_B540);  // anim_play
}

pub fn subzero_animality_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_83D0);
    if c.call(super::throw::opp_set_entry, 0xFFA3_6220) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_EF00, 0xFFA3_6240) {  // fighter_stop_jmp
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFA3_6270) {
        return;
    }
    c.a[0] = c.movi(0x0005_0020);
    super::pstk_call(c, 0xFFA3_62A0, 0xFF9B_B840);  // anim_play_n
}

pub fn subzero_animality_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA3_6340) {  // opp_set_idle
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA3_6390) {
        return;
    }
    subzero_animality_f(c);
}

pub fn subzero_animality_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x27);
    if c.call(super::sound::sound_call, 0xFFA3_63E0) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFA3_6410) {
        return;
    }
    c.a[9] = c.movi(0xFFA3_64E0);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_6450, 0xFF9B_B6A0);  // char_anim_pstk
}

pub fn subzero_animality_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA3_ED70);
}

pub fn kano_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA3_67B0) {  // opp_set_idle
        return;
    }
    c.a[9] = c.movi(0x48);
    if c.call(super::fighter::opp_char_anim_at, 0xFFA3_6800) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_EE00, 0xFFA3_6820) {  // opp_face_me
        return;
    }
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_6840) {  // sound_3A
        return;
    }
    c.a[0] = c.movk(0x2);
    c.a[9] = c.movi(0xFFA3_6F70);
    c.a[10] = c.movi(0x40);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_68C0) {  // animality_morph
        return;
    }
    kano_animality_b(c);
}

pub fn kano_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_68E0) {  // push_off_500_jmp
        return;
    }
    c.a[0] = c.movi(0x26);
    if c.call(super::sound::sound_call, 0xFFA3_6930) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_6940, 0xFF9B_B540);  // anim_play
}

pub fn kano_animality_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    c.cmp(c.a[0], 0xB);
    if c.cc(Cc::Ne) {
        return kano_animality_6a80(c);
    }
    c.a[0] = c.movi(0x20);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFA3_6A80) {
        return;
    }
    kano_animality_6a80(c);
}

fn kano_animality_6a80(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.movk(0x6);
    if c.call(super::react::blood_effect, 0xFFA3_6AF0) {
        return;
    }
    c.mmfm_sp(&[8]);
    c.a[7] = c.movi(0xFFA3_6E70);
    if c.call(super::throw::opp_set_entry, 0xFFA3_6B70) {
        return;
    }
    super::pstk_call(c, 0xFFA3_6B70, 0xFFA3_6F10);  // kano_animality_shake
}

pub fn kano_animality_d(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA3_6F70);
    c.a[14] = c.movk(0x3);
    if c.call(super::misc::anim_skip_segments, 0xFFA3_6C50) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_6C60, 0xFF9B_B540);  // anim_play
}

pub fn kano_animality_e(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFB5_FB00);
    if c.call(super::throw::opp_set_entry, 0xFFA3_6D30) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_6D80) {
        return;
    }
    kano_animality_f(c);
}

pub fn kano_animality_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x27);
    if c.call(super::sound::sound_call, 0xFFA3_6DD0) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_6DE0, 0xFF9B_B540);  // anim_play
}

pub fn kano_animality_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA3_ED70);
}

/// kano_animality's process: kano_animality_shake, idle
pub fn kano_anml_shake_proc(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA3_6E70, 0xFFA3_6F10);  // kano_animality_shake
}

pub fn kano_anml_shake_proc_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// obj_shake 6, 3, 10h
pub fn kano_animality_shake(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x10);
    super::jump_ptr(c, 0xFF9B_87F0);  // obj_shake
}

pub fn sonya_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_76B0) {  // sound_3A
        return;
    }
    c.a[0] = c.movk(0x2);
    c.a[9] = c.movi(0xFFA3_94D0);
    c.a[10] = c.movk(0x1);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_7720) {  // animality_morph
        return;
    }
    sonya_animality_b(c);
}

pub fn sonya_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_7740) {  // push_off_500_jmp
        return;
    }
    c.a[0] = c.movk(0x5);
    if c.call(super::anim::anim_set_rate, 0xFFA3_7780) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_E000);
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    sonya_animality_77c0(c);
}

fn sonya_animality_77c0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA3_7810) {
        return;
    }
    sonya_animality_c(c);
}

pub fn sonya_animality_c(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA3_7840) {
        return;
    }
    if c.call(super::obj::height_above_ground, 0xFFA3_7870) {
        return;
    }
    c.cmp(c.a[0], 0x38);
    if c.cc(Cc::Lo) {
        return sonya_animality_77c0(c);
    }
    if super::call_ptr(c, 0xFFA3_EF00, 0xFFA3_78C0) {  // fighter_stop_jmp
        return;
    }
    sonya_animality_78c0(c);
}

fn sonya_animality_78c0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA3_7910) {
        return;
    }
    sonya_animality_d(c);
}

pub fn sonya_animality_d(c: &mut Ctx) {
    c.a[0] = c.movi(0xA000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_7970) {
        return;
    }
    if c.call(super::anim::anim_tick, 0xFFA3_79A0) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_EF30, 0xFFA3_79C0) {  // x_distance_jmp2
        return;
    }
    c.cmp(c.a[3], 0x8);
    if c.cc(Cc::Hi) {
        return sonya_animality_78c0(c);
    }
    if super::call_ptr(c, 0xFFA3_EF00, 0xFFA3_7A10) {  // fighter_stop_jmp
        return;
    }
    c.a[10] = c.movi(0x30);
    if super::call_ptr(c, 0xFFA3_9380, 0xFFA3_7A50) {  // anim_tick_n
        return;
    }
    sonya_animality_e(c);
}

pub fn sonya_animality_e(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_0000);
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.st_(c.a[10] + 0x20, 1, c.a[0]);
    c.a[10] = c.movi(0x18);
    if super::call_ptr(c, 0xFFA3_9380, 0xFFA3_7B20) {  // anim_tick_n
        return;
    }
    sonya_animality_f(c);
}

pub fn sonya_animality_f(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF00, 0xFFA3_7B40) {  // fighter_stop_jmp
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFA3_7B70) {
        return;
    }
    c.a[0] = c.movi(0xFFA1_B040);
    if c.call(super::misc::call_as_opponent, 0xFFA3_7BD0) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_7C20) {
        return;
    }
    sonya_animality_g(c);
}

pub fn sonya_animality_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x1B);
    if super::call_ptr(c, 0xFFA3_9440, 0xFFA3_7C60) {  // spawn_misc_on_opp
        return;
    }
    c.a[11] = c.movi(0x0008_000C);
    if c.call(super::attack::shake_screen, 0xFFA3_7CC0) {
        return;
    }
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFA3_7D10) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFA3_7D60) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA3_7DB0) {
        return;
    }
    sonya_animality_h(c);
}

pub fn sonya_animality_h(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFA3_7E00) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFA3_7E50) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA3_7EA0) {
        return;
    }
    sonya_animality_i(c);
}

pub fn sonya_animality_i(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA3_7ED0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

pub fn jax_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_7F20) {  // sound_3A
        return;
    }
    c.a[0] = c.movk(0x2);
    c.a[9] = c.movi(0xFFA3_87F0);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_7F90) {  // animality_morph
        return;
    }
    jax_animality_b(c);
}

pub fn jax_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_7FB0) {  // push_off_500_jmp
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_8000) {
        return;
    }
    jax_animality_c(c);
}

pub fn jax_animality_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_8060) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_8070, 0xFF9B_B540);  // anim_play
}

pub fn jax_animality_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_83D0);
    if c.call(super::throw::opp_set_entry, 0xFFA3_8140) {
        return;
    }
    if super::call_ptr(c, 0xFFA3_EF00, 0xFFA3_8160) {  // fighter_stop_jmp
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFA3_8190) {
        return;
    }
    c.a[0] = c.movi(0x0005_0020);
    super::pstk_call(c, 0xFFA3_81C0, 0xFF9B_B840);  // anim_play_n
}

pub fn jax_animality_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA3_8260) {  // opp_set_idle
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA3_82B0) {
        return;
    }
    jax_animality_f(c);
}

pub fn jax_animality_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x27);
    if c.call(super::sound::sound_call, 0xFFA3_8300) {
        return;
    }
    c.a[9] = c.movi(0xFFA3_87F0);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_8340, 0xFF9B_B6A0);  // char_anim_pstk
}

pub fn jax_animality_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA3_ED70);
}

/// (jax / kunglao / nightwolf / subzero animalities) face the victim, anim 3001Eh, blood, sound 24h, shake
pub fn animality_maul_proc(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFA3_8400) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA3_8430) {
        return;
    }
    c.a[9] = c.movi(0x0003_001E);
    super::pstk_call(c, 0xFFA3_8460, 0xFF9B_B100);  // char_anim_play
}

pub fn animality_maul_proc_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA3_84E0, 0xFF9B_B540);  // anim_play
}

pub fn animality_maul_proc_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    if c.call(super::react::blood_effect, 0xFFA3_8590) {
        return;
    }
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFA3_85E0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_8610, 0xFF9B_87F0);  // obj_shake
}

pub fn animality_maul_proc_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    if c.call(super::react::blood_effect, 0xFFA3_86C0) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFA3_86F0) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFA3_8740) {
        return;
    }
    c.a[0] = c.movk(0x5);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x3);
    super::pstk_call(c, 0xFFA3_8770, 0xFF9B_87F0);  // obj_shake
}

pub fn animality_maul_proc_e(c: &mut Ctx) {
    animality_maul_proc_c(c);
}

pub fn nightwolf_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_8A30) {  // sound_3A
        return;
    }
    c.a[0] = c.movk(0x2);
    c.a[9] = c.movi(0xFFA3_9120);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_8AA0) {  // animality_morph
        return;
    }
    nightwolf_animality_b(c);
}

pub fn nightwolf_animality_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF60, 0xFFA3_8AC0) {  // push_off_500_jmp
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::process::process_sleep, 0xFFA3_8B10) {
        return;
    }
    nightwolf_animality_c(c);
}

pub fn nightwolf_animality_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x95);
    if c.call(super::sound::sound_call, 0xFFA3_8B60) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA3_8BC0) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_8BD0, 0xFF9B_B540);  // anim_play
}

pub fn nightwolf_animality_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_83D0);
    if c.call(super::throw::opp_set_entry, 0xFFA3_8CA0) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFF9B_9170, 0xFFA3_8D00) {  // opp_set_xvel_back
        return;
    }
    c.a[0] = c.movi(0x0006_0002);
    super::pstk_call(c, 0xFFA3_8D30, 0xFF9B_B840);  // anim_play_n
}

pub fn nightwolf_animality_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_EF00, 0xFFA3_8DC0) {  // fighter_stop_jmp
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA3_8E10) {
        return;
    }
    nightwolf_animality_f(c);
}

pub fn nightwolf_animality_f(c: &mut Ctx) {
    if c.call(super::obj::opp_stop, 0xFFA3_8E40) {
        return;
    }
    c.a[0] = c.movi(0x0005_0010);
    super::pstk_call(c, 0xFFA3_8E70, 0xFF9B_B840);  // anim_play_n
}

pub fn nightwolf_animality_g(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA3_9120);
    c.a[14] = c.movk(0x4);
    if c.call(super::misc::anim_skip_segments, 0xFFA3_8F50) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA3_8F80) {
        return;
    }
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA3_8FB0) {  // opp_set_idle
        return;
    }
    c.a[0] = c.movi(0x28);
    if c.call(super::process::process_sleep, 0xFFA3_9000) {
        return;
    }
    nightwolf_animality_h(c);
}

pub fn nightwolf_animality_h(c: &mut Ctx) {
    c.a[0] = c.movi(0x27);
    if c.call(super::sound::sound_call, 0xFFA3_9050) {
        return;
    }
    c.a[9] = c.movi(0xFFA3_9120);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_9090, 0xFF9B_B6A0);  // char_anim_pstk
}

pub fn nightwolf_animality_i(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA3_ED70);
}

/// (loop step) A10 frames of anim_tick, JUMP A11
pub fn anim_tick_n(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    anim_tick_n_93a0(c);
}

fn anim_tick_n_93a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA3_93F0) {
        return;
    }
    anim_tick_n_b(c);
}

pub fn anim_tick_n_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA3_9420) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return anim_tick_n_93a0(c);
    }
    c.jump = Some(c.a[11]);
}

/// spawn_misc_proc A0 with A8 = the opponent's object (sonya_animality)
pub fn spawn_misc_on_opp(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::combo::spawn_misc_proc, 0xFFA3_94A0) {
        return;
    }
    c.mmfm_sp(&[8]);
}

pub fn spawn_misc_on_opp_b(_c: &mut Ctx) {
}

pub fn spawn_misc_on_opp_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_E9C0, 0xFF9B_B6A0);  // char_anim_pstk
}

pub fn spawn_misc_on_opp_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA3_ED70);
}

/// face_opponent as the opponent
pub fn opp_face_me(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9B_3FB0);
    super::jump_ptr(c, 0xFF9B_9050);  // call_as_opponent
}

/// camera_follow as the opponent
pub fn opp_camera_follow(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9A_F790);
    super::jump_ptr(c, 0xFFA3_EED0);
}

/// flags_no_shadow as the opponent
pub fn opp_no_shadow2(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9B_0550);
    opp_no_shadow2_b(c);
}

pub fn opp_no_shadow2_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_9050);  // call_as_opponent
}

pub fn fighter_stop_jmp(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF82_2B40);  // fighter_stop
}

pub fn x_distance_jmp2(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF82_5EC0);  // x_distance
}

pub fn push_off_500_jmp(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA2_7460);  // push_off_500
}

pub fn push_off_500_jmp_b(c: &mut Ctx) {
    c.setc(true);
}

pub fn push_off_500_jmp_c(c: &mut Ctx) {
    c.setc(false);
}

/// process_kill_id 9 (cyrax / smoke animality)
pub fn kill_id_9(c: &mut Ctx) {
    c.a[0] = c.movi(0x9);
    super::jump_ptr(c, 0xFF9B_6BC0);  // process_kill_id
}

/// 105D870 = 0, camera_speeds_clear, kill the camera process (id 6)
pub fn camera_stop(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_D870, 1, c.a[0]);
    if c.call(super::camera::camera_speeds_clear, 0xFFA3_F0C0) {
        return;
    }
    c.a[0] = c.movi(0x6);
    super::jump_ptr(c, 0xFF9B_6BC0);  // process_kill_id
}

/// ypos = floor_y - height - 9 (animalities)
pub fn obj_on_floor_9(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[1] = c.ld(c.a[8] + 0x130, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[0] = c.sub(c.a[0], 0x9);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
}

/// action of the kind 6 moves
pub fn move_friendship(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA3_F5B0, 0xFFA3_F6B0);  // friendship_begin
}

pub fn move_friendship_b(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFFA3_F650) {
        return;
    }
    c.a[0] = c.movi(0xFFA3_F850);
    super::jump_ptr(c, 0xFF9B_3F20);  // char_jump
}

/// move_friendship: finisher_begin 4, sleep 30h, sound_send_clear, sound 42h
pub fn friendship_begin(c: &mut Ctx) {
    c.a[1] = c.movi(0x4);
    if super::call_ptr(c, 0xFFA2_7680, 0xFFA3_F700) {  // finisher_begin
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_F750) {
        return;
    }
    friendship_begin_b(c);
}

pub fn friendship_begin_b(c: &mut Ctx) {
    if c.call(super::sound::sound_send_clear, 0xFFA3_F780) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA3_F7D0) {
        return;
    }
    friendship_begin_c(c);
}

pub fn friendship_begin_c(c: &mut Ctx) {
    c.a[3] = c.movi(0x42);
    if c.call(super::boot::sound_send, 0xFFA3_F820) {
        return;
    }
    super::pstk_ret(c, 0xFFA3_F840);
}

/// not reached in make finishers
pub fn mileena_friendship(c: &mut Ctx) {
    c.a[9] = c.movi(0x1A);
    if c.call(super::obj::char_anim_alt, 0xFFA3_FBA0) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_FBB0, 0xFF9B_B540);  // anim_play
}

pub fn mileena_friendship_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x60);
    if c.call(super::process::process_sleep, 0xFFA3_FC70) {
        return;
    }
    mileena_friendship_c(c);
}

pub fn mileena_friendship_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFA3_FCC0) {
        return;
    }
    c.a[11] = c.movi(0x0007_0008);
    if c.call(super::attack::shake_screen, 0xFFA3_FD20) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA3_FD30, 0xFF9B_B540);  // anim_play
}

pub fn mileena_friendship_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x66);
    if c.call(super::sound::sound_call, 0xFFA3_FDF0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA3_FE40) {
        return;
    }
    mileena_friendship_e(c);
}

pub fn mileena_friendship_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA4_E350);
}

pub fn scorpion_friendship(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA3_FE60, 0xFFA4_03C0);  // ninja_friendship_end
}

pub fn scorpion_friendship_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD5_9F30);
    c.a[9] = c.movi(0xFFA4_0710);
    super::jump_ptr(c, 0xFFA4_0050);
}

pub fn reptile_friendship(c: &mut Ctx) {
    if c.call(super::obj::flags_clr_20, 0xFFA3_FF70) {
        return;
    }
    super::pstk_call(c, 0xFFA3_FF70, 0xFFA4_03C0);  // ninja_friendship_end
}

pub fn reptile_friendship_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD5_A810);
    c.a[9] = c.movi(0xFFA4_04F0);
    reptile_friendship_c(c);
}

pub fn reptile_friendship_c(c: &mut Ctx) {
    c.mmtm_sp(&[5, 9, 11]);
    c.a[0] = c.movi(0x92);
    if c.call(super::sound::sound_call, 0xFFA4_00C0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFA4_0120) {
        return;
    }
    c.a[7] = c.movi(0xFFA2_EE10);
    if c.call(super::throw::opp_set_entry, 0xFFA4_0180) {
        return;
    }
    c.mmfm_sp(&[5, 9, 11]);
    if c.call(super::create::obj_create, 0xFFA4_01D0) {
        return;
    }
    c.a[0] = c.movi(0x64);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[11]);
    if c.call(super::objfx::obj_align_to, 0xFFA4_0260) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_0290) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA4_02A0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn reptile_friendship_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA4_0360) {
        return;
    }
    reptile_friendship_e(c);
}

pub fn reptile_friendship_e(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA4_0390) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// scorpion / reptile friendship: camera_follow, anim FFA40890 stepped, sleep 10h, anim_play 6
pub fn ninja_friendship_end(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F790, 0xFFA4_03F0) {  // camera_follow
        return;
    }
    c.a[9] = c.movi(0xFFA4_0890);
    if c.call(super::anim::anim_step, 0xFFA4_0450) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA4_04A0) {
        return;
    }
    ninja_friendship_end_b(c);
}

pub fn ninja_friendship_end_b(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[0] = c.movk(0x6);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

pub fn jade_friendship(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_F050, 0xFFA4_13D0) {  // camera_stop
        return;
    }
    c.a[9] = c.movi(0xD);
    if c.call(super::obj::char_anim_alt, 0xFFA4_1420) {
        return;
    }
    c.a[0] = c.movi(0x0004_0003);
    super::pstk_call(c, 0xFFA4_1450, 0xFF9B_B840);  // anim_play_n
}

pub fn jade_friendship_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA4_1510) {
        return;
    }
    jade_friendship_c(c);
}

pub fn jade_friendship_c(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA4_1800);
    if c.call(super::process::process_create, 0xFFA4_1590) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[10] = c.sub(c.a[10], 0x20);
    c.a[11] = c.mov(c.a[9]);
    jade_friendship_15d0(c);
}

fn jade_friendship_15d0(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::anim::anim_step, 0xFFA4_1610) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0x9000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFA4_16A0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn jade_friendship_d(c: &mut Ctx) {
    c.a[0] = c.movi(0xC);
    if c.call(super::sound::sound_call, 0xFFA4_1760) {
        return;
    }
    c.a[9] = c.mov(c.a[10]);
    if c.call(super::anim::anim_step, 0xFFA4_17A0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA4_17F0) {
        return;
    }
    jade_friendship_e(c);
}

pub fn jade_friendship_e(c: &mut Ctx) {
    jade_friendship_15d0(c);
}

/// jade_friendship's process: finisher_end after 80h frames
pub fn jade_friend_end(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    if c.call(super::process::process_sleep, 0xFFA4_1850) {
        return;
    }
    jade_friend_end_b(c);
}

pub fn jade_friend_end_b(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA4_1880) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn kitana_friendship(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9A_F790);
    if c.call(super::misc::call_as_opponent, 0xFFA4_19B0) {
        return;
    }
    c.a[9] = c.movi(0x0005_0008);
    super::pstk_call(c, 0xFFA4_19E0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn kitana_friendship_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x70);
    if c.call(super::process::process_sleep, 0xFFA4_1AA0) {
        return;
    }
    kitana_friendship_c(c);
}

pub fn kitana_friendship_c(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFA4_1AD0) {
        return;
    }
    c.a[9] = c.movk(0x6);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA4_1B10) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA4_1B20, 0xFF9B_B540);  // anim_play
}

pub fn kitana_friendship_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA4_E350);
}

/// process 201h
pub fn ascr_spawn_201(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFA4_1C40);
    if c.call(super::process::process_create, 0xFFA4_1C30) {
        return;
    }
}

/// ascr_spawn_201's process: 28h times, every 3 frames, an ascr_spray_piece (100h)
pub fn ascr_spray_proc(c: &mut Ctx) {
    c.a[10] = c.movi(0x28);
    ascr_spray_proc_1c60(c);
}

fn ascr_spray_proc_1c60(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA4_1D70);
    if c.call(super::process::process_create, 0xFFA4_1CE0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA4_1D30) {
        return;
    }
    ascr_spray_proc_b(c);
}

pub fn ascr_spray_proc_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return ascr_spray_proc_1c60(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// ascr_spawn_201's piece: object from char anim alt 8 at the fighter, anim_play_b (1), forward 2.0-5.0, random yvel +-2.0 ...
pub fn ascr_spray_piece(c: &mut Ctx) {
    c.a[9] = c.movk(0x8);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA4_1DB0) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    c.a[11] = c.mov(c.a[8]);
    if c.call(super::create::obj_create, 0xFFA4_1E00) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[11]);
    if c.call(super::objfx::obj_align_to, 0xFFA4_1E50) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_1E80) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movk(0x1);
    super::pstk_call(c, 0xFFA4_1EB0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn ascr_spray_piece_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_0000);
    if super::call_ptr(c, 0xFF96_A630, 0xFFA4_1F80) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x0002_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFA4_1FE0) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFF96_A6C0, 0xFFA4_2040) {  // random_signed
        return;
    }
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movk(0x14);
    if super::call_ptr(c, 0xFF96_A630, 0xFFA4_20A0) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x1E);
    if c.call(super::process::process_sleep, 0xFFA4_20F0) {
        return;
    }
    ascr_spray_piece_c(c);
}

pub fn ascr_spray_piece_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB5_7F60, 0xFFA4_2120) {  // sound_pick_1F0F
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA4_2130, 0xFF9B_BDE0);  // anim_play_b
}

pub fn ascr_spray_piece_d(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA4_21E0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn kano_friendship(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA4_6C60);
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_2260) {  // anim_play_5
        return;
    }
    kano_friendship_b(c);
}

pub fn kano_friendship_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA4_E350);
}

pub fn sonya_friendship(c: &mut Ctx) {
    c.a[10] = c.movk(0x19);
    sonya_friendship_2290(c);
}

fn sonya_friendship_2290(c: &mut Ctx) {
    loop {
        c.a[1] = c.movi(0x201);
        c.a[7] = c.movi(0xFFA4_2400);
        if c.call(super::process::process_create, 0xFFA4_2310) {
            return;
        }
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            continue;
        }
        c.a[0] = c.movi(0x30);
        if c.call(super::process::process_sleep, 0xFFA4_2370) {
            return;
        }
        return sonya_friendship_b(c);
    }
}

pub fn sonya_friendship_b(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA4_23A0) {
        return;
    }
    if c.call(super::combo::fighter_palette, 0xFFA4_23D0) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_E460);  // victory_pose
}

/// sonya_friendship's process: after 14h-1Eh frames, object FFD525A0 at a random x (0-18Fh) on the floor, 3-8 frames ...
pub fn sonya_friend_obj(c: &mut Ctx) {
    c.a[0] = c.movk(0xA);
    if super::call_ptr(c, 0xFF96_A630, 0xFFA4_2440) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x14);
    if c.call(super::process::process_sleep, 0xFFA4_2480) {
        return;
    }
    sonya_friend_obj_b(c);
}

pub fn sonya_friend_obj_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD5_25A0);
    if c.call(super::create::obj_create_flag1, 0xFFA4_24E0) {
        return;
    }
    c.a[0] = c.movi(0x18F);
    if super::call_ptr(c, 0xFF96_A630, 0xFFA4_2530) {  // random
        return;
    }
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.movk(0x5);
    if super::call_ptr(c, 0xFF96_A630, 0xFFA4_2590) {  // random
        return;
    }
    c.a[5] = c.mov(c.a[0]);
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[1] = c.ld(c.a[8] + 0x130, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[0] = c.add(c.a[0], c.a[5]);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::obj::z_set_51, 0xFFA4_2660) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_2690) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFF96_A630, 0xFFA4_26D0) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x3);
    c.a[9] = c.movi(0xFFA4_27B0);
    super::pstk_call(c, 0xFFA4_2710, 0xFF9B_BDE0);  // anim_play_b
}

pub fn sonya_friend_obj_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn jax_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_2A20);
    if c.call(super::process::process_create, 0xFFA4_2930) {
        return;
    }
    c.a[9] = c.movi(0xFFA4_DAB0);
    if c.call(super::anim::anim_step, 0xFFA4_2990) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA4_29E0) {
        return;
    }
    jax_friendship_b(c);
}

pub fn jax_friendship_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA4_E3E0, 0xFFA4_2A00) {  // anim_play_3_ret
        return;
    }
    super::jump_ptr(c, 0xFFA4_E350);
}

/// 80h frames, then finisher_end (7 friendships)
pub fn friendship_end_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    if c.call(super::process::process_sleep, 0xFFA4_2A70) {
        return;
    }
    friendship_end_proc_b(c);
}

pub fn friendship_end_proc_b(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA4_2AA0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn nightwolf_friendship(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA4_7DA0);
    c.a[1] = c.movk(0xC);
    c.a[0] = c.movk(0x4);
    if super::call_ptr(c, 0xFFA4_32E0, 0xFFA4_2B40) {  // char_sound_as
        return;
    }
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_2B60) {  // anim_play_5
        return;
    }
    nightwolf_friendship_b(c);
}

pub fn nightwolf_friendship_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA4_2BB0) {
        return;
    }
    nightwolf_friendship_c(c);
}

pub fn nightwolf_friendship_c(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    c.a[10] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFD4_43D0);
    if c.call(super::create::obj_create, 0xFFA4_2C30) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[10]);
    if c.call(super::objfx::obj_align_to, 0xFFA4_2C80) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF90);
    c.a[1] = c.movi(0xFFFF_FF00);
    if c.call(super::obj::obj_nudge, 0xFFA4_2CF0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_2D20) {
        return;
    }
    c.a[1] = c.movi(0x0002_0000);
    c.a[10] = c.movi(0x6000);
    super::pstk_call(c, 0xFFA4_2D70, 0xFFA0_D5D0);  // piece_fall_proc
}

pub fn nightwolf_friendship_d(c: &mut Ctx) {
    if c.call(super::react::shake_6_6, 0xFFA4_2E10) {
        return;
    }
    c.a[8] = c.movi(0xFFA4_3020);
    c.a[0] = c.ld(0x0105_B950, 1);
    if c.cc(Cc::Mi) {
        return nightwolf_friendship_2eb0(c);
    }
    c.a[8] = c.movi(0xFFA4_3150);
    nightwolf_friendship_2eb0(c);
}

fn nightwolf_friendship_2eb0(c: &mut Ctx) {
    c.a[9] = c.movi(0x00F0_00C8);
    super::pstk_call(c, 0xFFA4_2EE0, 0xFFB6_2E40);  // text_style_b
}

pub fn nightwolf_friendship_e(c: &mut Ctx) {
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA4_2FC0) {
        return;
    }
    nightwolf_friendship_f(c);
}

pub fn nightwolf_friendship_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA4_2FF0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// char_sound A0 with A8.char = A1 for the call
pub fn char_sound_as(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[8] + 0x1F0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[2]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[1]);
    if c.call(super::sound::char_sound, 0xFFA4_3360) {
        return;
    }
    c.mmfm_sp(&[2]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[2]);
}

pub fn subzero_friendship(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA4_8480);
    c.a[0] = c.clr();
    if c.call(super::sound::char_sound, 0xFFA4_3420) {
        return;
    }
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_3440) {  // anim_play_5
        return;
    }
    subzero_friendship_b(c);
}

pub fn subzero_friendship_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA4_E350);
}

pub fn stryker_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_3760);
    if c.call(super::process::process_create, 0xFFA4_34E0) {
        return;
    }
    c.a[11] = c.movk(0x6);
    c.a[0] = c.ld(0x0106_2260, 0);
    if c.cc(Cc::Eq) {
        return stryker_friendship_3540(c);
    }
    c.a[11] = c.movk(0xD);
    stryker_friendship_3540(c);
}

fn stryker_friendship_3540(c: &mut Ctx) {
    loop {
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFFA4_3810);
        if c.call(super::process::process_create, 0xFFA4_35C0) {
            return;
        }
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            continue;
        }
        c.a[4] = c.ld(c.a[8] + 0xF0, 0);
        c.btst(c.a[4], 0x4);
        if c.cc(Cc::Eq) {
            return stryker_friendship_3640(c);
        }
        if c.call(super::obj::obj_flip_x, 0xFFA4_3640) {
            return;
        }
        return stryker_friendship_3640(c);
    }
}

fn stryker_friendship_3640(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA4_8DA0);
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_3690) {  // anim_play_5
        return;
    }
    stryker_friendship_b(c);
}

pub fn stryker_friendship_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    if c.call(super::sound::char_sound, 0xFFA4_36D0) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA4_3720) {
        return;
    }
    stryker_friendship_c(c);
}

pub fn stryker_friendship_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_3740) {  // anim_play_5
        return;
    }
    super::jump_ptr(c, 0xFFA4_E350);
}

/// stryker_friendship's process: finisher_end after A0h frames
pub fn stryker_friend_end(c: &mut Ctx) {
    c.a[0] = c.movi(0xA0);
    if c.call(super::process::process_sleep, 0xFFA4_37B0) {
        return;
    }
    stryker_friend_end_b(c);
}

pub fn stryker_friend_end_b(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA4_37E0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// stryker_friendship's process: after a random 20h-40h plus A11 * 8 frames, an object of char A11 (anim from FFB02B90) with the fighter's palette ...
pub fn stryker_friend_obj(c: &mut Ctx) {
    c.st_(c.a[13] + 0x140, 1, c.a[8]);
    c.a[0] = c.movi(0x20);
    c.a[1] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFA4_38A0) {  // random_range
        return;
    }
    if c.call(super::process::process_sleep, 0xFFA4_38D0) {
        return;
    }
    stryker_friend_obj_b(c);
}

pub fn stryker_friend_obj_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 0x3);
    if c.call(super::process::process_sleep, 0xFFA4_3920) {
        return;
    }
    stryker_friend_obj_c(c);
}

pub fn stryker_friend_obj_c(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.clr();
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB0_2B90);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[9] = c.ld(c.a[0], 1);
    if c.call(super::create::proc_obj_create, 0xFFA4_39E0) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[0] = c.or(c.a[0], 0x20);
    c.st_(c.a[13] + 0x210, 0, c.a[0]);
    if c.call(super::combo::fighter_palette, 0xFFA4_3AC0) {
        return;
    }
    if c.call(super::obj::move_to_opponent, 0xFFA4_3AF0) {
        return;
    }
    c.a[7] = c.movi(0x0008_0000);
    c.st_(c.a[8] + 0x40, 1, c.a[7]);
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[0] = c.sub(c.a[0], 0x50);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.movi(0x64);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_3C20) {
        return;
    }
    c.a[9] = c.movi(0x46);
    if c.call(super::obj::char_anim, 0xFFA4_3C70) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFA4_3CB0) {
        return;
    }
    c.a[10] = c.movi(0x50);
    stryker_friend_obj_3cd0(c);
}

fn stryker_friend_obj_3cd0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA4_3D20) {
        return;
    }
    stryker_friend_obj_d(c);
}

pub fn stryker_friend_obj_d(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA4_3D50) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return stryker_friend_obj_3cd0(c);
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA4_3DA0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn sindel_friendship(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA4_96E0);
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_3E20) {  // anim_play_5
        return;
    }
    sindel_friendship_b(c);
}

pub fn sindel_friendship_b(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFA4_3E50) {
        return;
    }
    c.a[11] = c.movi(0x0003_0003);
    if c.call(super::attack::shake_screen, 0xFFA4_3EB0) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_40F0);
    if c.call(super::process::process_create, 0xFFA4_3F30) {
        return;
    }
    let src = c.a[13] + 0x190;
    let dst = c.a[0] + 0xA0;
    c.mvm(src, dst, 1);
    c.a[10] = c.mov(c.a[0]);
    c.a[1] = c.clr();
    c.st_(c.a[13] + 0x190, 1, c.a[1]);
    if c.call(super::anim::anim_step, 0xFFA4_3FD0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA4_4020) {
        return;
    }
    sindel_friendship_c(c);
}

pub fn sindel_friendship_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_4040) {  // anim_play_5
        return;
    }
    sindel_friendship_d(c);
}

pub fn sindel_friendship_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    if c.call(super::sound::char_sound, 0xFFA4_4080) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA4_40D0) {
        return;
    }
    sindel_friendship_e(c);
}

pub fn sindel_friendship_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA4_E350);
}

/// sindel_friendship's process: object A9 thrown (10.0 toward facing, yvel -10.0), anim FFA49C80 at rate 2 ...
pub fn sindel_friend_obj(c: &mut Ctx) {
    c.a[0] = c.movi(0x000A_0000);
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Eq) {
        return sindel_friend_obj_4170(c);
    }
    c.a[0] = c.neg(c.a[0]);
    sindel_friend_obj_4170(c);
}

fn sindel_friend_obj_4170(c: &mut Ctx) {
    c.st_(c.a[9] + 0x40, 1, c.a[0]);
    c.a[0] = c.movi(0xFFF6_0000);
    c.st_(c.a[9] + 0x60, 1, c.a[0]);
    c.a[8] = c.mov(c.a[9]);
    c.a[9] = c.movi(0xFFA4_9C80);
    if c.call(super::obj::anim_skip_segment, 0xFFA4_4250) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::anim::anim_set_rate, 0xFFA4_4290) {
        return;
    }
    sindel_friend_obj_4290(c);
}

fn sindel_friend_obj_4290(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA4_42E0) {
        return;
    }
    sindel_friend_obj_b(c);
}

pub fn sindel_friend_obj_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA4_4310) {
        return;
    }
    sindel_friend_obj_4290(c);
}

pub fn sektor_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_4490);
    if c.call(super::process::process_create, 0xFFA4_43A0) {
        return;
    }
    c.a[9] = c.movi(0xFFA4_A100);
    if c.call(super::anim::anim_step, 0xFFA4_4400) {
        return;
    }
    c.a[0] = c.movi(0x50);
    if c.call(super::process::process_sleep, 0xFFA4_4450) {
        return;
    }
    sektor_friendship_b(c);
}

pub fn sektor_friendship_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_4470) {  // anim_play_5
        return;
    }
    sektor_friendship_c(c);
}

pub fn sektor_friendship_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA4_E350);
}

/// sektor_friendship's process: char sound 21h, an object (anim FFA4A3E0) at the fighter, anim_play (4) twice, 40h frames apart
pub fn sektor_friend_obj(c: &mut Ctx) {
    c.a[0] = c.movi(0x21);
    if c.call(super::sound::char_sound, 0xFFA4_44E0) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.movi(0xFFA4_A3E0);
    if c.call(super::create::proc_obj_create, 0xFFA4_4550) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[10]);
    if c.call(super::obj::obj_copy_pos_a1, 0xFFA4_45A0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_45D0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA4_45E0, 0xFF9B_B540);  // anim_play
}

pub fn sektor_friend_obj_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA4_46A0) {
        return;
    }
    sektor_friend_obj_c(c);
}

pub fn sektor_friend_obj_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA4_46B0, 0xFF9B_B540);  // anim_play
}

pub fn sektor_friend_obj_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn cyrax_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_2A20);
    if c.call(super::process::process_create, 0xFFA4_47D0) {
        return;
    }
    c.a[9] = c.movi(0xFFA4_A9C0);
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_4820) {  // anim_play_5
        return;
    }
    super::jump_ptr(c, 0xFFA4_E350);
}

pub fn kunglao_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_2A20);
    if c.call(super::process::process_create, 0xFFA4_48C0) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_4D80);
    if c.call(super::process::process_create, 0xFFA4_4940) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_4C40);
    if c.call(super::process::process_create, 0xFFA4_49C0) {
        return;
    }
    c.a[9] = c.movi(0xFFA4_D3F0);
    if super::call_ptr(c, 0xFFA4_E400, 0xFFA4_4A10) {  // anim_play_4_ret
        return;
    }
    kunglao_friendship_b(c);
}

pub fn kunglao_friendship_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_5250);
    if c.call(super::process::process_create, 0xFFA4_4A90) {
        return;
    }
    c.a[0] = c.movi(0x60);
    if c.call(super::process::process_sleep, 0xFFA4_4AE0) {
        return;
    }
    kunglao_friendship_c(c);
}

pub fn kunglao_friendship_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x8B);
    if c.call(super::sound::sound_call, 0xFFA4_4B30) {
        return;
    }
    if super::call_ptr(c, 0xFFA4_E400, 0xFFA4_4B50) {  // anim_play_4_ret
        return;
    }
    kunglao_friendship_d(c);
}

pub fn kunglao_friendship_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA4_4BA0) {
        return;
    }
    kunglao_friendship_e(c);
}

pub fn kunglao_friendship_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFA4_4BB0, 0xFF9B_B540);  // anim_play
}

pub fn kunglao_friendship_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA4_E350);
}

/// kunglao_friendship's process: after 8 frames, sound 8Ah five times, 10h frames apart
pub fn kunglao_friend_sound(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA4_4C90) {
        return;
    }
    kunglao_friend_sound_b(c);
}

pub fn kunglao_friend_sound_b(c: &mut Ctx) {
    c.a[10] = c.movk(0x5);
    kunglao_friend_sound_4ca0(c);
}

fn kunglao_friend_sound_4ca0(c: &mut Ctx) {
    c.a[0] = c.movi(0x8A);
    if c.call(super::sound::sound_call, 0xFFA4_4CF0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA4_4D40) {
        return;
    }
    kunglao_friend_sound_c(c);
}

pub fn kunglao_friend_sound_c(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kunglao_friend_sound_4ca0(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// kunglao_friendship's process: object FFD58750 crossing the screen at 6.0 from the edge behind, 20h above the floor, z 64h ...
pub fn kunglao_friend_cross(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFD5_8750);
    if c.call(super::create::obj_create, 0xFFA4_4DF0) {
        return;
    }
    c.a[5] = c.movi(0x0006_0000);
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[0] = c.sub(c.a[0], 0x30);
    c.a[4] = c.ld(c.a[10] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Eq) {
        return kunglao_friend_cross_4f50(c);
    }
    c.a[5] = c.neg(c.a[5]);
    c.a[0] = c.add(c.a[0], 0x1EF);
    c.mmtm_sp(&[0, 5]);
    if c.call(super::objfx::obj_flip_x_parts, 0xFFA4_4F30) {
        return;
    }
    c.mmfm_sp(&[0, 5]);
    kunglao_friend_cross_4f50(c);
}

fn kunglao_friend_cross_4f50(c: &mut Ctx) {
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[0] = c.sub(c.a[0], 0x20);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[5]);
    c.a[0] = c.movi(0x64);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_5070) {
        return;
    }
    c.a[9] = c.movi(0xFFA4_5150);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFA4_50B0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn kunglao_friend_cross_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// kunglao_friendship's process: object FFD586C0 at the fighter (+60h, +10h), yvel -4.0, forward 10.0
pub fn kunglao_friend_toss(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFD5_86C0);
    if c.call(super::create::obj_create, 0xFFA4_52C0) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[10]);
    if c.call(super::obj::obj_copy_pos_a1, 0xFFA4_5310) {
        return;
    }
    c.a[0] = c.movi(0x60);
    c.a[1] = c.movi(0x10);
    if c.call(super::obj::obj_nudge, 0xFFA4_5380) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_53B0) {
        return;
    }
    c.a[0] = c.movi(0xFFFC_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x000A_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFA4_5460) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn kabal_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_2A20);
    if c.call(super::process::process_create, 0xFFA4_5510) {
        return;
    }
    c.a[9] = c.movi(0xFFA4_ACE0);
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_5560) {  // anim_play_5
        return;
    }
    super::jump_ptr(c, 0xFFA4_E350);
}

pub fn sheeva_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_2A20);
    if c.call(super::process::process_create, 0xFFA4_5600) {
        return;
    }
    c.a[9] = c.movi(0xFFA4_CB30);
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_5650) {  // anim_play_5
        return;
    }
    sheeva_friendship_b(c);
}

pub fn sheeva_friendship_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::char_sound, 0xFFA4_5690) {
        return;
    }
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_56B0) {  // anim_play_5
        return;
    }
    super::jump_ptr(c, 0xFFA4_E350);
}

pub fn shang_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_2A20);
    if c.call(super::process::process_create, 0xFFA4_5750) {
        return;
    }
    c.a[0] = c.movi(0x1E);
    if c.call(super::combo::spawn_misc_proc, 0xFFA4_57A0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFA4_57F0) {
        return;
    }
    shang_friendship_b(c);
}

pub fn shang_friendship_b(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA4_5820) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFD6_9010);
    if c.call(super::create::obj_create, 0xFFA4_5890) {
        return;
    }
    let src = c.a[10] + 0x90;
    let dst = c.a[8] + 0x90;
    c.mvm(src, dst, 0);
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[0] = c.sub(c.a[0], 0x20);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_5960) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA4_59B0) {
        return;
    }
    shang_friendship_c(c);
}

pub fn shang_friendship_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA4_59B0, 0xFFA4_5BD0);  // shang_friend_piece
}

pub fn shang_friendship_d(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA4_5A20, 0xFFA4_5BD0);  // shang_friend_piece
}

pub fn shang_friendship_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_0000);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.a[10] = c.movk(0x5);
    shang_friendship_5af0(c);
}

fn shang_friendship_5af0(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA4_5AF0, 0xFFA4_5BD0);  // shang_friend_piece
}

pub fn shang_friendship_f(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return shang_friendship_5af0(c);
    }
    if c.call(super::obj::obj_stop, 0xFFA4_5BA0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// shang_friendship: a piece at random speed 4.0..8.0, lands on floor_y with sound 71h
pub fn shang_friend_piece(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movi(0x0004_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFA4_5C60) {  // random_range
        return;
    }
    c.a[11] = c.mov(c.a[0]);
    c.a[11] = c.neg(c.a[11]);
    c.st_(c.a[8] + 0x60, 1, c.a[11]);
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFA4_5CF0) {
        return;
    }
    shang_friend_piece_b(c);
}

pub fn shang_friend_piece_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA4_5D40) {
        return;
    }
    shang_friend_piece_c(c);
}

pub fn shang_friend_piece_c(c: &mut Ctx) {
    c.st_(c.a[8] + 0x60, 1, c.a[11]);
    c.a[11] = c.add(c.a[11], 0x8000);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.add(c.a[0], 0x20);
    c.a[1] = c.ld(0x0105_F460, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Lo) {
        return shang_friend_piece_b(c);
    }
    c.a[0] = c.movi(0x71);
    if c.call(super::sound::sound_call, 0xFFA4_5E70) {
        return;
    }
    super::pstk_ret(c, 0xFFA4_5E90);
}

pub fn liukang_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_60C0);
    if c.call(super::process::process_create, 0xFFA4_5F20) {
        return;
    }
    c.a[9] = c.movi(0xFFA4_C2B0);
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_5F70) {  // anim_play_5
        return;
    }
    liukang_friendship_b(c);
}

pub fn liukang_friendship_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA4_5FC0) {
        return;
    }
    liukang_friendship_c(c);
}

pub fn liukang_friendship_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_5FE0) {  // anim_play_5
        return;
    }
    liukang_friendship_d(c);
}

pub fn liukang_friendship_d(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFA4_6030) {
        return;
    }
    liukang_friendship_e(c);
}

pub fn liukang_friendship_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_6050) {  // anim_play_5
        return;
    }
    liukang_friendship_f(c);
}

pub fn liukang_friendship_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA4_60A0) {
        return;
    }
    liukang_friendship_g(c);
}

pub fn liukang_friendship_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA4_E350);
}

/// liukang_friendship's process: an object (anim FFA4C7F0) 30h above the fighter, anim_play (5), 20h frames, anim_play (4) ...
pub fn liukang_friend_obj(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.movi(0xFFA4_C7F0);
    if c.call(super::create::proc_obj_create, 0xFFA4_6130) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[10]);
    if c.call(super::obj::obj_copy_pos_a1, 0xFFA4_6180) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xFFFF_FFD0);
    if c.call(super::obj::obj_nudge, 0xFFA4_61E0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA4_6210) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA4_6220, 0xFF9B_B540);  // anim_play
}

pub fn liukang_friend_obj_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA4_62E0) {
        return;
    }
    liukang_friend_obj_c(c);
}

pub fn liukang_friend_obj_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA4_62F0, 0xFF9B_B540);  // anim_play
}

pub fn liukang_friend_obj_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn smoke_friendship(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA4_2A20);
    if c.call(super::process::process_create, 0xFFA4_6410) {
        return;
    }
    super::pstk_call(c, 0xFFA4_6410, 0xFFAB_17D0);  // alt_anim0_rate4
}

pub fn smoke_friendship_b(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA4_6680);
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_64D0) {  // anim_play_5
        return;
    }
    smoke_friendship_c(c);
}

pub fn smoke_friendship_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x22);
    if c.call(super::sound::char_sound, 0xFFA4_6520) {
        return;
    }
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_6540) {  // anim_play_5
        return;
    }
    smoke_friendship_d(c);
}

pub fn smoke_friendship_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA4_6590) {
        return;
    }
    smoke_friendship_e(c);
}

pub fn smoke_friendship_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA4_E420, 0xFFA4_65B0) {  // anim_play_5
        return;
    }
    smoke_friendship_f(c);
}

pub fn smoke_friendship_f(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFA4_65E0) {
        return;
    }
    super::pstk_call(c, 0xFFA4_65E0, 0xFFAB_18B0);  // alt_anim0_play4
}

pub fn smoke_friendship_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_E460);  // victory_pose
}

/// char_sound 0Ah
pub fn ascr_char_sound_a(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    super::jump_ptr(c, 0xFFB5_A5F0);  // char_sound
}

pub fn ascr_char_sound_a_b(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA4_E380) {
        return;
    }
    if c.call(super::combo::fighter_palette, 0xFFA4_E3B0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// anim_play 3, returns through A11 (jax_friendship)
pub fn anim_play_3_ret(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::jump_ptr(c, 0xFFA4_E430);
}

/// anim_play 4, returns through A11 (kunglao_friendship)
pub fn anim_play_4_ret(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::jump_ptr(c, 0xFFA4_E430);
}

/// anim_play with A0 = 5, back to the popped A11 (friendship code)
pub fn anim_play_5(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    anim_play_5_b(c);
}

pub fn anim_play_5_b(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    super::pstk_call(c, 0xFFA4_E450, 0xFF9B_B540);  // anim_play
}

pub fn anim_play_5_c(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

/// mode_select_loop by play_mode 0: a side not playing -> credits_vs_start
pub fn mode_select_normal(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[1] = c.ld(0x0106_1550, 0);
    c.a[2] = c.movi(0x1);
    if c.call(super::obj::eq_either, 0xFFA6_22C0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFA6_2530);
    }
    super::jump_ptr(c, 0xFFA6_24F0);
}

/// credits_vs_start, A5 = credits * 8 (mode_confirm_normal / _2on2)
pub fn mode_cost_x8(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA6_39F0, 0xFFA6_23D0) {  // credits_vs_start
        return;
    }
    c.a[5] = c.sll(c.a[5], 0x3);
    mode_cost_x8_25c0(c);
}

pub fn mode_cost_x8_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA6_39F0, 0xFFA6_2410) {  // credits_vs_start
        return;
    }
    c.a[1] = c.mov(c.a[5]);
    c.a[2] = c.mov(c.a[5]);
    c.a[5] = c.sll(c.a[5], 0x2);
    c.a[1] = c.sll(c.a[1], 0x1);
    c.a[5] = c.add(c.a[5], c.a[2]);
    c.a[5] = c.add(c.a[5], c.a[1]);
    mode_cost_x8_25c0(c);
}

pub fn mode_cost_x8_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA6_39F0, 0xFFA6_24A0) {  // credits_vs_start
        return;
    }
    c.a[1] = c.mov(c.a[5]);
    c.a[1] = c.sll(c.a[1], 0x1);
    c.a[5] = c.sll(c.a[5], 0x2);
    c.a[5] = c.add(c.a[5], c.a[1]);
    mode_cost_x8_25c0(c);
}

pub fn mode_cost_x8_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA6_39F0, 0xFFA6_2510) {  // credits_vs_start
        return;
    }
    c.a[5] = c.sll(c.a[5], 0x2);
    mode_cost_x8_25c0(c);
}

pub fn mode_cost_x8_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA6_39F0, 0xFFA6_2550) {  // credits_vs_start
        return;
    }
    c.a[2] = c.mov(c.a[5]);
    c.a[2] = c.sll(c.a[2], 0x1);
    c.a[5] = c.add(c.a[5], c.a[2]);
    mode_cost_x8_25c0(c);
}

pub fn mode_cost_x8_f(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA6_39F0, 0xFFA6_25B0) {  // credits_vs_start
        return;
    }
    c.a[5] = c.sll(c.a[5], 0x1);
    mode_cost_x8_25c0(c);
}

fn mode_cost_x8_25c0(c: &mut Ctx) {
    c.cmp(c.a[0], c.a[5]);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFA6_18D0);
    }
    super::jump_ptr(c, 0xFFA6_2870);
}

pub fn mode_cost_x8_g(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(0x2);
    // CALLA switch_inline: an inline table follows; the call does not come back here.
    c.push(0xFFA6_2670);
    return super::misc::switch_inline(c);
}

/// mode select confirm by play_mode (switch at FFA62640): 0
pub fn mode_confirm_normal(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[1] = c.ld(0x0106_1550, 0);
    c.a[2] = c.movi(0x1);
    if c.call(super::obj::eq_either, 0xFFA6_2780) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFA6_23F0);
    }
    super::jump_ptr(c, 0xFFA6_23B0);  // mode_cost_x8
}

/// cursor objects' x += A0 (-82h / +82h), sound 6Eh
pub fn mode_cursor_move(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[8]);
    mode_cursor_move_3410(c);
}

fn mode_cursor_move_3410(c: &mut Ctx) {
    loop {
        c.a[2] = c.ld(c.a[1] + 0x90, 0);
        c.a[2] = c.add(c.a[2], c.a[0]);
        c.st_(c.a[1] + 0x90, 0, c.a[2]);
        c.a[1] = c.ld(c.a[1] + 0x20, 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[0] = c.movi(0x6E);
        if c.call(super::sound::sound_call, 0xFFA6_34E0) {
            return;
        }
        return;
    }
}

/// A5 = adjustment 0Bh (credits to start), A0 = credits_get
pub fn credits_vs_start(c: &mut Ctx) {
    c.a[0] = c.movi(0xB);
    if c.call(super::cmos::adj_get, 0xFFA6_3A40) {
        return;
    }
    c.a[5] = c.mov(c.a[0]);
    if c.call(super::misc::credits_get, 0xFFA6_3A80) {
        return;
    }
}

/// "Ultimate MK3 tournament": slots, names, winners so far (game_state 0Dh)
pub fn bracket_screen(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[8]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[9]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[10]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[11]); c.wl(a, v); }
    c.a[3] = c.movi(0x38);
    if c.call(super::boot::sound_send, 0xFFA6_56E0) {
        return;
    }
    c.st_(c.a[13] + 0x210, 0, c.a[10]);
    if c.call(super::hud::screen_reset_hud, 0xFFA6_5730) {
        return;
    }
    c.a[0] = c.movi(0xFF95_87A0);
    if c.call(super::bg::stage_bg_setup, 0xFFA6_5790) {
        return;
    }
    if c.call(super::bg::bg_stream, 0xFFA6_57C0) {
        return;
    }
    c.a[0] = c.movi(0xFFA6_54D0);
    c.st_(0x0105_D830, 1, c.a[0]);
    if c.call(super::obj::frame_task_on, 0xFFA6_5850) {
        return;
    }
    c.a[8] = c.clr();
    c.a[11] = c.movi(0xFFA6_6DE0);
    bracket_screen_5890(c);
}

fn bracket_screen_5890(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[9] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return bracket_screen_5ec0(c);
    }
    c.st_(c.a[13] + 0x230, 1, c.a[9]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.a[0] = c.ld(c.a[0], 0);
    c.st_(0x0106_2240, 1, c.a[0]);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[8]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[9]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[10]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[11]); c.wl(a, v); }
    c.a[8] = c.movi(0xFFA6_6D40);
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Ne) {
        return bracket_screen_5a40(c);
    }
    c.a[8] = c.movi(0xFFA6_6D80);
    super::pstk_call(c, 0xFFA6_59C0, 0xFFB6_2F10);  // bracket_text
}

pub fn bracket_screen_b(c: &mut Ctx) {
    bracket_screen_5c00(c);
}

fn bracket_screen_5a40(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA6_5A40, 0xFFB6_2F10);  // bracket_text
}

pub fn bracket_screen_c(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2240, 1);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[0] = c.sll(c.a[0], 0x4);
    c.a[0] = c.add(c.a[0], 0x0106_3000);
    c.a[0] = c.ld(c.a[0], 0);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFA6_63E0);
    c.a[8] = c.ld(c.a[0], 1);
    super::pstk_call(c, 0xFFA6_5B90, 0xFFB6_2F10);  // bracket_text
}

fn bracket_screen_5c00(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[0] = c.movi(0xE0E);
    c.a[3] = c.movi(0x0001_0050);
    if c.call(super::create::box_obj_create, 0xFFA6_5CA0) {
        return;
    }
    c.a[4] = c.ld(c.a[13] + 0x230, 1);
    c.a[4] = c.add(c.a[4], 0x000D_0000);
    c.a[4] = c.sub(c.a[4], 0x6);
    if c.call(super::obj::obj_set_xy, 0xFFA6_5D30) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8_list1, 0xFFA6_5D60) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[1] = c.movi(0x0105_DBF0);
    c.a[2] = c.mov(c.a[8]);
    c.a[2] = c.sra(c.a[2], 0x1);
    c.cmp(c.a[10], c.a[2]);
    if c.cc(Cc::Ne) {
        return bracket_screen_5e40(c);
    }
    c.a[1] = c.movi(0x0105_DBD0);
    bracket_screen_5e40(c);
}

fn bracket_screen_5e40(c: &mut Ctx) {
    c.a[0] = c.movi(0x0105_DC30);
    if c.call(super::objlist::obj_list_append, 0xFFA6_5EA0) {
        return;
    }
    c.a[8] = c.add(c.a[8], 0x1);
    bracket_screen_5890(c);
}

fn bracket_screen_5ec0(c: &mut Ctx) {
    c.a[0] = c.movi(0xD0D);
    c.a[3] = c.movi(0x0010_0190);
    if c.call(super::create::box_obj_create, 0xFFA6_5F40) {
        return;
    }
    c.a[4] = c.clr();
    if c.call(super::obj::obj_set_xy, 0xFFA6_5F80) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA6_5FB0) {
        return;
    }
    c.a[8] = c.movi(0xFFA6_6320);
    c.a[9] = c.movi(0x0005_00C8);
    super::pstk_call(c, 0xFFA6_6010, 0xFFB6_2E40);  // text_style_b
}

pub fn bracket_screen_d(c: &mut Ctx) {
    c.a[0] = c.movi(0xD0D);
    c.a[3] = c.movi(0x0010_0190);
    if c.call(super::create::box_obj_create, 0xFFA6_6100) {
        return;
    }
    c.a[4] = c.movi(0x00F8_0000);
    if c.call(super::obj::obj_set_xy, 0xFFA6_6160) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFA6_6190) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA6_6BF0);
    if c.call(super::process::process_create, 0xFFA6_6210) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[0] = c.ld(0x0106_2A00, 0);
    if c.cc(Cc::Eq) {
        return bracket_screen_6290(c);
    }
    c.a[1] = c.movi(0x10);
    bracket_screen_6290(c);
}

fn bracket_screen_6290(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::process::process_sleep, 0xFFA6_62D0) {
        return;
    }
    bracket_screen_e(c);
}

pub fn bracket_screen_e(c: &mut Ctx) {
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::pstk_ret(c, 0xFFA6_6310);
}

/// bracket_screen's process: bracket_count_step for list 105DBD0 and 0 ...
pub fn bracket_count_proc(c: &mut Ctx) {
    c.a[10] = c.ld(0x0105_DBD0, 1);
    bracket_count_proc_6c20(c);
}

fn bracket_count_proc_6c20(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFFA6_6C90, 0xFFA6_6C50) {  // bracket_count_step
        return;
    }
    bracket_count_proc_b(c);
}

pub fn bracket_count_proc_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFA6_6C90, 0xFFA6_6C80) {  // bracket_count_step
        return;
    }
    bracket_count_proc_c(c);
}

pub fn bracket_count_proc_c(c: &mut Ctx) {
    bracket_count_proc_6c20(c);
}

/// 105DBD0 = A0, sleep 0Ah, JUMP A11 (bracket_count_proc)
pub fn bracket_count_step(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.st_(0x0105_DBD0, 1, c.a[0]);
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFA6_6D30) {
        return;
    }
    bracket_count_step_b(c);
}

pub fn bracket_count_step_b(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

pub fn mode_pick_tournament(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.cc(Cc::Eq) {
        return mode_pick_tournament_7700(c);
    }
    c.cmp(c.a[10], 0x1);
    if c.cc(Cc::Eq) {
        return mode_pick_tournament_7630(c);
    }
    mode_pick_tournament_78a0(c);
}

fn mode_pick_tournament_7630(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[1] = c.ld(0x0106_1550, 0);
    c.a[2] = c.movi(0x1);
    if c.call(super::obj::eq_either, 0xFFA6_76E0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return mode_pick_tournament_7900(c);
    }
    mode_pick_tournament_78a0(c);
}

fn mode_pick_tournament_7700(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.a[1] = c.ld(0x0106_1550, 0);
    c.a[2] = c.movi(0x1);
    if c.call(super::obj::eq_either, 0xFFA6_77B0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return mode_pick_tournament_78d0(c);
    }
    mode_pick_tournament_78a0(c);
}

pub fn mode_pick_tournament_b(c: &mut Ctx) {
    if c.call(super::coin::credits_take_start, 0xFFA6_7800) {
        return;
    }
    mode_pick_tournament_c(c);
}

pub fn mode_pick_tournament_c(c: &mut Ctx) {
    if c.call(super::coin::credits_take_start, 0xFFA6_7830) {
        return;
    }
    mode_pick_tournament_d(c);
}

pub fn mode_pick_tournament_d(c: &mut Ctx) {
    if c.call(super::coin::credits_take_start, 0xFFA6_7860) {
        return;
    }
    if c.call(super::coin::credits_take_start, 0xFFA6_7890) {
        return;
    }
}

fn mode_pick_tournament_78a0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_8D60, 0xFFA6_78D0) {  // credits_take_continue
        return;
    }
    mode_pick_tournament_78d0(c);
}

fn mode_pick_tournament_78d0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_8D60, 0xFFA6_7900) {  // credits_take_continue
        return;
    }
    mode_pick_tournament_7900(c);
}

fn mode_pick_tournament_7900(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_8D60, 0xFFA6_7930) {  // credits_take_continue
        return;
    }
    if super::call_ptr(c, 0xFFB9_8D60, 0xFFA6_7960) {  // credits_take_continue
        return;
    }
    if super::call_ptr(c, 0xFFB9_8D60, 0xFFA6_7990) {  // credits_take_continue
        return;
    }
    if super::call_ptr(c, 0xFFB9_8D60, 0xFFA6_79C0) {  // credits_take_continue
        return;
    }
    mode_pick_tournament_e(c);
}

pub fn mode_pick_tournament_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_8D60, 0xFFA6_79F0) {  // credits_take_continue
        return;
    }
    if super::call_ptr(c, 0xFFB9_8D60, 0xFFA6_7A20) {  // credits_take_continue
        return;
    }
}

pub fn mode_pick_tournament_f(c: &mut Ctx) {
    if c.call(super::coin::credits_take_start, 0xFFA6_7A60) {
        return;
    }
    c.a[0] = c.movi(0x93);
    if c.call(super::sound::sound_call, 0xFFA6_7AB0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    c.st_(c.a[2], 0, c.a[0]);
    c.a[0] = c.movi(0x5);
    if c.call(super::obj::process_must_exist, 0xFFA6_7B30) {
        return;
    }
    c.a[3] = c.ld(c.a[0] + 0x40, 1);
    c.a[4] = c.ld(c.a[3], 1);
    c.a[7] = c.movi(0xFFA6_8620);
    if c.call(super::process::process_set_entry, 0xFFA6_7BC0) {
        return;
    }
    c.st_(c.a[0] + 0x40, 1, c.a[3]);
    c.st_(c.a[3], 1, c.a[4]);
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// "Tournament Kombat" select (game_state 4): both players' pickers
pub fn tournament_select(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    c.st_(0x0106_09A0, 0, c.a[0]);
    c.st_(0x0106_1550, 0, c.a[0]);
    c.a[7] = c.movi(0xFFA6_BA00);
    c.a[0] = c.movi(0xB);
    c.a[6] = c.movi(0xFFA6_DE50);
    c.a[5] = c.movi(0x0106_09A0);
    c.a[4] = c.clr();
    if c.call(super::menu::team_slot_join, 0xFFA6_9980) {
        return;
    }
    c.a[7] = c.movi(0xFFA6_BA00);
    c.a[0] = c.movi(0xC);
    c.a[6] = c.movi(0xFFA6_DFA0);
    c.a[5] = c.movi(0x0106_1550);
    c.a[4] = c.movk(0x1);
    if c.call(super::menu::team_slot_join, 0xFFA6_9A60) {
        return;
    }
}

/// stores a pick in tournament_chars; each player's slots go up by 2
pub fn tournament_pick(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[1] = c.ld(c.a[0], 0);
    c.a[0] = c.ldb(c.a[13] + 0x390);
    c.a[0] = c.sll(c.a[0], 0x4);
    c.a[0] = c.add(c.a[0], 0x0106_3000);
    c.st_(c.a[0], 0, c.a[1]);
    c.a[0] = c.ldb(c.a[13] + 0x390);
    c.a[0] = c.add(c.a[0], 0x1);
    c.a[0] = c.add(c.a[0], 0x1);
    c.cmp(c.a[0], 0x8);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF96_9950);  // process_die
    }
    c.cmp(c.a[0], 0x9);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF96_9950);  // process_die
    }
    c.stb(c.a[13] + 0x390, c.a[0]);
    if c.call(super::menu::picker_box_image, 0xFFA6_DA40) {
        return;
    }
    if c.call(super::menu::picker_fighter_swap, 0xFFA6_DA60) {
        return;
    }
    super::jump_ptr(c, 0xFFA6_BD50);
}

pub fn mileena_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_6C90) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_6CA0, 0xFFAB_EAE0);  // throw_anim
}

pub fn mileena_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAB_6D60) {
        return;
    }
    mileena_throw_c(c);
}

pub fn mileena_throw_c(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_4, 0xFFAB_6D80) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_6D90, 0xFF9B_C550);  // anim_play_c
}

pub fn mileena_throw_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_C760);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_6E50) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFAB_6EA0) {
        return;
    }
    mileena_throw_e(c);
}

pub fn mileena_throw_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_6EB0, 0xFF9B_B540);  // anim_play
}

pub fn mileena_throw_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_6F40);
}

pub fn kabal_throw(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_7280) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_7290, 0xFFAB_EAE0);  // throw_anim
}

pub fn kabal_throw_b(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_4, 0xFFAB_7320) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_7330, 0xFF9B_C550);  // anim_play_c
}

pub fn kabal_throw_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_D050);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_73F0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFAB_7440) {
        return;
    }
    kabal_throw_d(c);
}

pub fn kabal_throw_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFAB_7450, 0xFF9B_B540);  // anim_play
}

pub fn kabal_throw_e(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_74E0);
}

/// human Smoke, Noob Saibot
pub fn hsmoke_noob_throw(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movk(0x12);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    if c.call(super::throw::throw_begin, 0xFFAB_94E0) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAB_9550);
}

/// ermac_fatality_a's process (as the victim): camera_follow, react_ermac_bdb_hk_land, react_pop_up / react_drop_land / ermac_fat_a_slam repeated ...
pub fn ermac_fat_a_victim(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_F790, 0xFFAD_6B90) {  // camera_follow
        return;
    }
    super::pstk_call(c, 0xFFAD_6B90, 0xFFAD_7980);  // react_ermac_bdb_hk_land
}

pub fn ermac_fat_a_victim_b(c: &mut Ctx) {
    c.a[10] = c.movk(0x8);
    super::pstk_call(c, 0xFFAD_6C10, 0xFFAD_7B10);  // react_pop_up
}

pub fn ermac_fat_a_victim_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_6C80, 0xFFAD_7CA0);  // react_drop_land
}

pub fn ermac_fat_a_victim_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAD_71A0, 0xFFAD_6D10) {  // ermac_fat_a_slam
        return;
    }
    ermac_fat_a_victim_e(c);
}

pub fn ermac_fat_a_victim_e(c: &mut Ctx) {
    c.a[10] = c.movk(0x8);
    super::pstk_call(c, 0xFFAD_6D20, 0xFFAD_7B10);  // react_pop_up
}

pub fn ermac_fat_a_victim_f(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_6D90, 0xFFAD_7CA0);  // react_drop_land
}

pub fn ermac_fat_a_victim_g(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAD_71A0, 0xFFAD_6E20) {  // ermac_fat_a_slam
        return;
    }
    ermac_fat_a_victim_h(c);
}

pub fn ermac_fat_a_victim_h(c: &mut Ctx) {
    c.a[10] = c.movk(0x8);
    super::pstk_call(c, 0xFFAD_6E30, 0xFFAD_7B10);  // react_pop_up
}

pub fn ermac_fat_a_victim_i(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_6EA0, 0xFFAD_7CA0);  // react_drop_land
}

pub fn ermac_fat_a_victim_j(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAD_71A0, 0xFFAD_6F30) {  // ermac_fat_a_slam
        return;
    }
    ermac_fat_a_victim_k(c);
}

pub fn ermac_fat_a_victim_k(c: &mut Ctx) {
    c.a[10] = c.movk(0x8);
    super::pstk_call(c, 0xFFAD_6F40, 0xFFAD_7B10);  // react_pop_up
}

pub fn ermac_fat_a_victim_l(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_6FB0, 0xFFAD_7CA0);  // react_drop_land
}

pub fn ermac_fat_a_victim_m(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAD_71A0, 0xFFAD_7040) {  // ermac_fat_a_slam
        return;
    }
    ermac_fat_a_victim_n(c);
}

pub fn ermac_fat_a_victim_n(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFAD_7070) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::combo::spawn_misc_proc, 0xFFAD_70C0) {
        return;
    }
    if c.call(super::obj::flags_set_unhittable, 0xFFAD_70F0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAD_7140) {
        return;
    }
    ermac_fat_a_victim_o(c);
}

pub fn ermac_fat_a_victim_o(c: &mut Ctx) {
    if c.call(super::obj::set_on_ground, 0xFFAD_7170) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// ermac_fatality_a: sound group 9, anim 1Eh last frame, shake 80005h
pub fn ermac_fat_a_slam(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    if c.call(super::sound::sound_group_9, 0xFFAD_71F0) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAD_7240) {
        return;
    }
    if c.call(super::misc::anim_last_frame, 0xFFAD_7270) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAD_72A0) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[11]);
    c.a[11] = c.movi(0x0008_0005);
    if c.call(super::attack::shake_screen, 0xFFAD_7310) {
        return;
    }
    c.mmfm_sp(&[11]);
    c.a[0] = c.movi(0x81);
    if c.call(super::sound::sound_call, 0xFFAD_7380) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAD_73D0) {
        return;
    }
    ermac_fat_a_slam_b(c);
}

pub fn ermac_fat_a_slam_b(c: &mut Ctx) {
    if c.call(super::react::react_anim_20, 0xFFAD_7400) {
        return;
    }
    c.jump = Some(c.a[11]);
}

/// The Bell Tower stage fatality's air callback (react_uppercut, stage 7; seen: st_07): above E0h the victim is moved to x 258h and falls back through the floors (floor debris: belltower_debris_*) ...
pub fn bell_tower_fatality_cb(c: &mut Ctx) {
    if c.call(super::obj::height_above_ground, 0xFFAD_F870) {
        return;
    }
    c.cmp(c.a[0], 0xE0);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFAE_61F0);
    }
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    if c.call(super::human::proc_stack_reset, 0xFFAD_F920) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFAD_F950) {
        return;
    }
    c.a[0] = c.movi(0x258);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.movi(0x50);
    if c.call(super::process::process_sleep, 0xFFAD_FA00) {
        return;
    }
    bell_tower_fatality_cb_b(c);
}

pub fn bell_tower_fatality_cb_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x000C_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.clr();
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    if c.call(super::obj::set_xvel_want, 0xFFAD_FAB0) {
        return;
    }
    bell_tower_fatality_cb_fab0(c);
}

fn bell_tower_fatality_cb_fab0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_FB00) {
        return;
    }
    bell_tower_fatality_cb_c(c);
}

pub fn bell_tower_fatality_cb_c(c: &mut Ctx) {
    if c.call(super::obj::height_above_ground, 0xFFAD_FB30) {
        return;
    }
    c.cmp(c.a[0], 0x10);
    if c.cc(Cc::Hi) {
        return bell_tower_fatality_cb_fab0(c);
    }
    c.a[0] = c.movi(0x7);
    if c.call(super::process::process_kill_id, 0xFFAD_FBB0) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_kill_id, 0xFFAD_FC00) {
        return;
    }
    if c.call(super::camera::camera_speeds_clear, 0xFFAD_FC30) {
        return;
    }
    c.a[0] = c.ld(0x0105_DAD0, 1);
    c.a[1] = c.ld(0x0105_DAB0, 1);
    c.a[2] = c.ld(0x0105_DA90, 1);
    c.a[3] = c.ld(0x0105_DA70, 1);
    c.a[4] = c.ld(0x0105_DA50, 1);
    c.a[5] = c.ld(0x0105_DA30, 1);
    c.a[6] = c.ld(0x0105_DA10, 1);
    c.a[7] = c.ld(0x0105_D9F0, 1);
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5, 6, 7, 8]);
    c.a[0] = c.movi(0xFF95_6FE0);
    if c.call(super::bg::stage_bg_setup, 0xFFAD_FE30) {
        return;
    }
    c.a[0] = c.ld(0x0105_D8A0, 0);
    c.a[0] = c.sub(c.a[0], 0x50);
    c.st_(0x0105_D8A0, 0, c.a[0]);
    if c.call(super::bg::bg_stream, 0xFFAD_FEE0) {
        return;
    }
    c.a[0] = c.ld(0x0105_D8A0, 0);
    c.a[0] = c.add(c.a[0], 0x50);
    c.st_(0x0105_D8A0, 0, c.a[0]);
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5, 6, 7, 8]);
    c.st_(0x0105_DAD0, 1, c.a[0]);
    c.st_(0x0105_DAB0, 1, c.a[1]);
    c.st_(0x0105_DA90, 1, c.a[2]);
    c.st_(0x0105_DA70, 1, c.a[3]);
    c.st_(0x0105_DA50, 1, c.a[4]);
    c.st_(0x0105_DA30, 1, c.a[5]);
    c.st_(0x0105_DA10, 1, c.a[6]);
    c.st_(0x0105_D9F0, 1, c.a[7]);
    c.a[0] = c.ld(0x0105_DB10, 1);
    c.a[7] = c.clr();
    bell_tower_fatality_cb_0140(c);
}

fn bell_tower_fatality_cb_0140(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[0] + 0xB0, 0);
    c.a[1] = c.add(c.a[1], 0x1AD);
    c.st_(c.a[0] + 0xB0, 0, c.a[1]);
    c.a[2] = c.ld(c.a[0] + 0x130, 0);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.cmp(c.a[1], c.a[7]);
    if c.cc(Cc::Lt) {
        return bell_tower_fatality_cb_0200(c);
    }
    c.a[7] = c.mov(c.a[1]);
    bell_tower_fatality_cb_0200(c);
}

fn bell_tower_fatality_cb_0200(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[0], 1);
    if c.cc(Cc::Ne) {
        return bell_tower_fatality_cb_0140(c);
    }
    c.a[6] = c.ld(0x0105_D9E0, 0);
    c.a[3] = c.clr();
    if super::call_ptr(c, 0xFFAE_1980, 0xFFAE_0280) {  // belltower_debris_a
        return;
    }
    if super::call_ptr(c, 0xFFAE_1900, 0xFFAE_02A0) {  // belltower_debris_b
        return;
    }
    if super::call_ptr(c, 0xFFAE_18C0, 0xFFAE_02C0) {  // belltower_debris_c
        return;
    }
    c.a[3] = c.xor(c.a[3], 0x1);
    if super::call_ptr(c, 0xFFAE_1980, 0xFFAE_0310) {  // belltower_debris_a
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFAE_1D40);
    if c.call(super::process::process_create, 0xFFAE_0390) {
        return;
    }
    let src = c.a[13] + 0x2F0;
    let dst = c.a[0] + 0xC0;
    c.mvm(src, dst, 1);
    c.a[0] = c.movi(0x000C_0000);
    c.st_(0x0105_D870, 1, c.a[0]);
    bell_tower_fatality_cb_0420(c);
}

fn bell_tower_fatality_cb_0420(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAE_0470) {
        return;
    }
    bell_tower_fatality_cb_d(c);
}

pub fn bell_tower_fatality_cb_d(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_D8A0, 0);
    c.cmp(c.a[0], 0xFD);
    if c.cc(Cc::Lt) {
        return bell_tower_fatality_cb_0420(c);
    }
    c.a[8] = c.ld(c.a[13] + 0x2F0, 1);
    c.a[0] = c.movi(0xFF9B_0250);
    if c.call(super::misc::call_as_opponent, 0xFFAE_0550) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0105_F360, 0, c.a[0]);
    c.a[2] = c.movi(0x0105_DBF0);
    if c.call(super::objlist::obj_list_free, 0xFFAE_05F0) {
        return;
    }
    c.a[2] = c.movi(0x0105_DBD0);
    if c.call(super::objlist::obj_list_free, 0xFFAE_0650) {
        return;
    }
    c.a[2] = c.movi(0x0105_DBB0);
    if c.call(super::objlist::obj_list_free, 0xFFAE_06B0) {
        return;
    }
    c.a[2] = c.movi(0x0105_DB90);
    if c.call(super::objlist::obj_list_free, 0xFFAE_0710) {
        return;
    }
    c.a[2] = c.movi(0x0105_DB70);
    if c.call(super::objlist::obj_list_free, 0xFFAE_0770) {
        return;
    }
    c.a[2] = c.movi(0x0105_DB50);
    if c.call(super::objlist::obj_list_free, 0xFFAE_07D0) {
        return;
    }
    c.a[2] = c.movi(0x0105_DB30);
    if c.call(super::objlist::obj_list_free, 0xFFAE_0830) {
        return;
    }
    c.a[10] = c.ld(0x0105_D8A0, 0);
    let src = 0x0105_D9D0;
    let dst = 0x0105_D9F0;
    c.mvm(src, dst, 1);
    c.a[8] = c.ld(0x0105_DB10, 1);
    if c.call(super::objlist::obj_alloc, 0xFFAE_0910) {
        return;
    }
    if c.call(super::obj::obj_copy_body, 0xFFAE_0940) {
        return;
    }
    c.st_(0x0105_DB30, 1, c.a[0]);
    bell_tower_fatality_cb_0a00(c);
}

fn bell_tower_fatality_cb_0980(c: &mut Ctx) {
    if c.call(super::objlist::obj_alloc, 0xFFAE_09B0) {
        return;
    }
    if c.call(super::obj::obj_copy_body, 0xFFAE_09E0) {
        return;
    }
    c.st_(c.a[9], 1, c.a[0]);
    bell_tower_fatality_cb_0a00(c);
}

fn bell_tower_fatality_cb_0a00(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[0] + 0xB0, 0);
    c.a[2] = c.add(c.a[2], 0x1AD);
    c.st_(c.a[0] + 0xB0, 0, c.a[2]);
    c.a[1] = c.clr();
    c.st_(c.a[0], 1, c.a[1]);
    c.a[9] = c.mov(c.a[0]);
    c.a[8] = c.ld(c.a[8], 1);
    if c.cc(Cc::Ne) {
        return bell_tower_fatality_cb_0980(c);
    }
    super::pstk_call(c, 0xFFAE_0AC0, 0xFFAE_1C10);  // shake_wait_proc
}

pub fn bell_tower_fatality_cb_e(c: &mut Ctx) {
    c.a[2] = c.movi(0x0105_DB10);
    if super::call_ptr(c, 0xFFAE_1B60, 0xFFAE_0B80) {  // obj_chain_down_35a
        return;
    }
    super::pstk_call(c, 0xFFAE_0B80, 0xFFAE_1C10);  // shake_wait_proc
}

pub fn bell_tower_fatality_cb_f(c: &mut Ctx) {
    c.a[2] = c.movi(0x0105_DB30);
    if super::call_ptr(c, 0xFFAE_1B60, 0xFFAE_0C40) {  // obj_chain_down_35a
        return;
    }
    c.a[0] = c.movi(0x0010_0000);
    c.st_(0x0105_D870, 1, c.a[0]);
    super::pstk_call(c, 0xFFAE_0CA0, 0xFFAE_1C10);  // shake_wait_proc
}

pub fn bell_tower_fatality_cb_g(c: &mut Ctx) {
    c.a[8] = c.ld(0x0105_DB30, 1);
    if super::call_ptr(c, 0xFFAE_1640, 0xFFAE_0D60) {  // obj_find_z_3e8
        return;
    }
    c.a[8] = c.ld(0x0105_DB10, 1);
    if super::call_ptr(c, 0xFFAE_1640, 0xFFAE_0DB0) {  // obj_find_z_3e8
        return;
    }
    c.a[2] = c.movi(0x0105_DB10);
    if super::call_ptr(c, 0xFFAE_1B60, 0xFFAE_0E00) {  // obj_chain_down_35a
        return;
    }
    super::pstk_call(c, 0xFFAE_0E00, 0xFFAE_1C10);  // shake_wait_proc
}

pub fn bell_tower_fatality_cb_h(c: &mut Ctx) {
    c.a[2] = c.movi(0x0105_DB30);
    if super::call_ptr(c, 0xFFAE_1B60, 0xFFAE_0EC0) {  // obj_chain_down_35a
        return;
    }
    super::pstk_call(c, 0xFFAE_0EC0, 0xFFAE_1C10);  // shake_wait_proc
}

pub fn bell_tower_fatality_cb_i(c: &mut Ctx) {
    c.a[10] = c.movk(0xE);
    c.a[3] = c.ld(0x0105_DAE0, 0);
    bell_tower_fatality_cb_0f70(c);
}

fn bell_tower_fatality_cb_0f70(c: &mut Ctx) {
    loop {
        if super::call_ptr(c, 0xFFAE_1530, 0xFFAE_0F90) {  // belltower_debris_obj
            return;
        }
        c.a[0] = c.clr();
        c.st_(c.a[8] + 0xD0, 0, c.a[0]);
        if super::call_ptr(c, 0xFFAE_1530, 0xFFAE_0FE0) {  // belltower_debris_obj
            return;
        }
        c.a[0] = c.movi(0x64);
        c.st_(c.a[8] + 0xD0, 0, c.a[0]);
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            continue;
        }
        c.a[0] = c.movi(0x6);
        if c.call(super::process::process_sleep, 0xFFAE_1080) {
            return;
        }
        return bell_tower_fatality_cb_j(c);
    }
}

pub fn bell_tower_fatality_cb_j(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_D870, 1, c.a[0]);
    c.a[8] = c.ld(c.a[13] + 0x2F0, 1);
    bell_tower_fatality_cb_10e0(c);
}

fn bell_tower_fatality_cb_10e0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAE_1130) {
        return;
    }
    bell_tower_fatality_cb_k(c);
}

pub fn bell_tower_fatality_cb_k(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.cmp(c.a[0], 0xA40);
    if c.cc(Cc::Lt) {
        return bell_tower_fatality_cb_10e0(c);
    }
    if c.call(super::sound::pick_random_inline4, 0xFFAE_11B0) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFAE_11E0) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAE_1230) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAE_1260) {
        return;
    }
    c.a[0] = c.movi(0x000A_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    bell_tower_fatality_cb_12b0(c);
}

fn bell_tower_fatality_cb_12b0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAE_1300) {
        return;
    }
    bell_tower_fatality_cb_l(c);
}

pub fn bell_tower_fatality_cb_l(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.sra(c.a[0], 0x4);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.cmp(c.a[0], 0x0001_0000);
    if c.cc(Cc::Hi) {
        return bell_tower_fatality_cb_12b0(c);
    }
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.add(c.a[0], 0x100);
    c.st_(0x0105_F460, 0, c.a[0]);
    c.a[0] = c.movi(0xA);
    if c.call(super::react::blood_effect, 0xFFAE_1450) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFAE_14A0) {
        return;
    }
    bell_tower_fatality_cb_m(c);
}

pub fn bell_tower_fatality_cb_m(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFAE_14D0) {
        return;
    }
    if c.call(super::obj::obj_stop, 0xFFAE_1500) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// The Bell Tower stage fatality: floor debris object FFC8B540 at x A3, y A80h, inserted; A3 += 0Fh
pub fn belltower_debris_obj(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFC8_B540);
    if c.call(super::create::obj_create, 0xFFAE_1590) {
        return;
    }
    c.st_(c.a[8] + 0x90, 0, c.a[3]);
    c.a[0] = c.movi(0xA80);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[3] = c.add(c.a[3], 0xF);
    if c.call(super::objlist::obj_insert_a8, 0xFFAE_1630) {
        return;
    }
}

/// from A8 along the list: the object with +D0h = 3E8h ...
pub fn obj_find_z_3e8(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(c.a[8] + 0xD0, 0);
        c.cmp(c.a[0], 0x3E8);
        if c.cc(Cc::Eq) {
            return obj_find_z_3e8_16b0(c);
        }
        c.a[8] = c.ld(c.a[8], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        return obj_find_z_3e8_16b0(c);
    }
}

fn obj_find_z_3e8_16b0(c: &mut Ctx) {
    c.a[7] = c.ld(c.a[8], 1);
    c.a[7] = c.ld(c.a[7], 1);
    c.a[7] = c.ld(c.a[7] + 0xB0, 0);
    c.a[6] = c.ld(0x0105_D9E0, 0);
    c.a[3] = c.clr();
    obj_find_z_3e8_1730(c);
}

fn obj_find_z_3e8_1730(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFCE_5010);
    if c.call(super::image::obj_set_image_keep, 0xFFAE_1790) {
        return;
    }
    c.a[3] = c.mov(c.a[3]);
    if c.cc(Cc::Eq) {
        return obj_find_z_3e8_17e0(c);
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFFAE_17E0) {
        return;
    }
    obj_find_z_3e8_17e0(c);
}

fn obj_find_z_3e8_17e0(c: &mut Ctx) {
    c.st_(c.a[8] + 0x90, 0, c.a[6]);
    c.st_(c.a[8] + 0xB0, 0, c.a[7]);
    c.a[0] = c.ld(c.a[8] + 0x120, 0);
    c.a[6] = c.add(c.a[6], c.a[0]);
    c.a[3] = c.xor(c.a[3], 0x1);
    c.a[8] = c.ld(c.a[8], 1);
    if c.cc(Cc::Ne) {
        return obj_find_z_3e8_1730(c);
    }
}

/// The Bell Tower stage fatality: debris image FFCE4F80, x A6, y A7 - 19h, via belltower_debris_add
pub fn belltower_debris_c(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_4F80);
    super::jump_ptr(c, 0xFFAE_1930);
}

/// The Bell Tower stage fatality: debris image FFCE4EF0, y A7 - 19h
pub fn belltower_debris_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_4EF0);
    belltower_debris_b_b(c);
}

pub fn belltower_debris_b_b(c: &mut Ctx) {
    c.a[7] = c.sub(c.a[7], 0x19);
    if super::call_ptr(c, 0xFFAE_19B0, 0xFFAE_1960) {  // belltower_debris_add
        return;
    }
    c.a[7] = c.add(c.a[7], 0x19);
}

/// The Bell Tower stage fatality: debris image FFCE5010, then belltower_debris_add
pub fn belltower_debris_a(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_5010);
    super::jump_ptr(c, 0xFFAE_19B0);  // belltower_debris_add
}

/// The Bell Tower stage fatality: object A5 (flipped when A3), at A6 / A7, +D0h = 3E8h (obj_find_z_3e8 finds it) ...
pub fn belltower_debris_add(c: &mut Ctx) {
    if c.call(super::create::obj_create, 0xFFAE_19E0) {
        return;
    }
    c.a[3] = c.mov(c.a[3]);
    if c.cc(Cc::Eq) {
        return belltower_debris_add_1a30(c);
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFFAE_1A30) {
        return;
    }
    belltower_debris_add_1a30(c);
}

fn belltower_debris_add_1a30(c: &mut Ctx) {
    c.st_(c.a[8] + 0xB0, 0, c.a[7]);
    c.st_(c.a[8] + 0x90, 0, c.a[6]);
    c.a[0] = c.movi(0x3E8);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.a[0] = c.ld(c.a[8] + 0x120, 0);
    c.a[6] = c.add(c.a[6], c.a[0]);
    c.a[0] = c.mov(c.a[8]);
    c.b[4] = c.movi(0x0105_DB10);
    if c.call(super::objlist::obj_insert_list, 0xFFAE_1B50) {
        return;
    }
}

/// every object of chain *A2: y + 35Ah (FFADF840)
pub fn obj_chain_down_35a(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[2], 1);
    obj_chain_down_35a_1b70(c);
}

fn obj_chain_down_35a_1b70(c: &mut Ctx) {
    loop {
        c.a[1] = c.ld(c.a[0] + 0xB0, 0);
        c.a[1] = c.add(c.a[1], 0x35A);
        c.st_(c.a[0] + 0xB0, 0, c.a[1]);
        c.a[0] = c.ld(c.a[0], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        return;
    }
}

/// waits for shake_y to settle back (FFADF840)
pub fn shake_wait_proc(c: &mut Ctx) {
    c.a[10] = c.ld(0x0105_D8A0, 0);
    shake_wait_proc_1c40(c);
}

fn shake_wait_proc_1c40(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAE_1C90) {
        return;
    }
    shake_wait_proc_b(c);
}

pub fn shake_wait_proc_b(c: &mut Ctx) {
    c.a[7] = c.ld(0x0105_D8A0, 0);
    c.a[7] = c.sub(c.a[7], c.a[10]);
    c.a[7] = c.abs(c.a[7]);
    c.cmp(c.a[7], 0x1AD);
    if c.cc(Cc::Lo) {
        return shake_wait_proc_1c40(c);
    }
    super::pstk_ret(c, 0xFFAE_1D30);
}

/// The Bell Tower stage fatality (FFAE0330): after 3 frames, shake_screen and sounds 6 times 23h frames apart, then sound 0Bh
pub fn bell_tower_fatality_shake(c: &mut Ctx) {
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAE_1D90) {
        return;
    }
    bell_tower_fatality_shake_b(c);
}

pub fn bell_tower_fatality_shake_b(c: &mut Ctx) {
    c.a[10] = c.movk(0x6);
    bell_tower_fatality_shake_1da0(c);
}

fn bell_tower_fatality_shake_1da0(c: &mut Ctx) {
    c.a[11] = c.movi(0x0005_0005);
    if c.call(super::attack::shake_screen, 0xFFAE_1E00) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFAE_1E50) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_1E90) {
        return;
    }
    c.a[0] = c.movi(0x23);
    if c.call(super::process::process_sleep, 0xFFAE_1EE0) {
        return;
    }
    bell_tower_fatality_shake_c(c);
}

pub fn bell_tower_fatality_shake_c(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return bell_tower_fatality_shake_1da0(c);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAE_1F40) {
        return;
    }
    bell_tower_fatality_shake_d(c);
}

pub fn bell_tower_fatality_shake_d(c: &mut Ctx) {
    c.a[0] = c.movi(0xB);
    if c.call(super::sound::sound_call, 0xFFAE_1F90) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// object A8 at A10's position + (A0, A1), inserted
pub fn unref_obj_at_a10_plus(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[10] + 0x90, 0);
    c.a[2] = c.add(c.a[2], c.a[0]);
    c.st_(c.a[8] + 0x90, 0, c.a[2]);
    c.a[2] = c.ld(c.a[10] + 0xB0, 0);
    c.a[2] = c.add(c.a[2], c.a[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[2]);
    if c.call(super::objlist::obj_insert_a8, 0xFFAE_2430) {
        return;
    }
}

/// The Pit 3 stage fatality (FFAE2CD0): sound_call 22h six times, 10h frames apart
pub fn pit3_fatality_sound22(c: &mut Ctx) {
    c.a[10] = c.movk(0x6);
    pit3_fatality_sound22_2f40(c);
}

fn pit3_fatality_sound22_2f40(c: &mut Ctx) {
    c.a[0] = c.movi(0x22);
    if c.call(super::sound::sound_call, 0xFFAE_2F90) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFAE_2FE0) {
        return;
    }
    pit3_fatality_sound22_b(c);
}

pub fn pit3_fatality_sound22_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return pit3_fatality_sound22_2f40(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// The Pit 3 stage fatality (FFAE2D50): sound_call 23h three times, 10h frames apart
pub fn pit3_fatality_sound23(c: &mut Ctx) {
    c.a[10] = c.movk(0x3);
    pit3_fatality_sound23_3030(c);
}

fn pit3_fatality_sound23_3030(c: &mut Ctx) {
    c.a[0] = c.movi(0x23);
    if c.call(super::sound::sound_call, 0xFFAE_3080) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFAE_30D0) {
        return;
    }
    pit3_fatality_sound23_b(c);
}

pub fn pit3_fatality_sound23_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return pit3_fatality_sound23_3030(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// 8: animality_blood_proc
pub fn blood_animality(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB0_EF00);
    if c.call(super::process::process_create, 0xFFB0_EEB0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFB0_EF00) {
        return;
    }
    blood_animality_b(c);
}

pub fn blood_animality_b(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[0] = c.movi(0x0002_0000);
    c.a[1] = c.movi(0x0001_0000);
    c.a[2] = c.movi(0x0005_0000);
    c.a[3] = c.movi(0x0003_0000);
    c.a[4] = c.movi(0x0041_0001);
    c.a[5] = c.movi(0x0004_0000);
    c.a[10] = c.movk(0x3);
    if c.call(super::fx::blood_drops, 0xFFB0_F070) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB0_F1B0);
    if c.call(super::process::process_create, 0xFFB0_F0F0) {
        return;
    }
    if c.call(super::fx::blood_drop_create, 0xFFB0_F110) {
        return;
    }
    c.a[0] = c.movi(0x0048_0005);
    if c.call(super::objfx::align_nudge, 0xFFB0_F160) {
        return;
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFFB0_F190) {
        return;
    }
    super::jump_ptr(c, 0xFFB1_0830);
}

/// blood_animality's drop: blood_drop_create, aligned +48h, then FFB10830
pub fn blood_animality_drop(c: &mut Ctx) {
    if c.call(super::fx::blood_drop_create, 0xFFB0_F1D0) {
        return;
    }
    c.a[0] = c.movi(0x0048_0000);
    if c.call(super::objfx::align_nudge, 0xFFB0_F220) {
        return;
    }
    super::jump_ptr(c, 0xFFB1_0830);
}

/// 7: animality_maul_proc
pub fn blood_maul(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[0] = c.movi(0x0002_0000);
    c.a[1] = c.movi(0x0001_0000);
    c.a[2] = c.movi(0x0005_0000);
    c.a[3] = c.movi(0x0003_0000);
    c.a[4] = c.movi(0x0071_0001);
    c.a[5] = c.movi(0x0004_0000);
    c.a[10] = c.movk(0x3);
    if c.call(super::fx::blood_drops, 0xFFB0_F3B0) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB0_F4F0);
    if c.call(super::process::process_create, 0xFFB0_F430) {
        return;
    }
    if c.call(super::fx::blood_drop_create, 0xFFB0_F450) {
        return;
    }
    c.a[0] = c.movi(0x0078_0005);
    if c.call(super::objfx::align_nudge, 0xFFB0_F4A0) {
        return;
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFFB0_F4D0) {
        return;
    }
    super::jump_ptr(c, 0xFFB1_0830);
}

/// blood_maul's drop: blood_drop_create, aligned +78h, then FFB10830
pub fn blood_maul_drop(c: &mut Ctx) {
    if c.call(super::fx::blood_drop_create, 0xFFB0_F510) {
        return;
    }
    c.a[0] = c.movi(0x0078_0000);
    if c.call(super::objfx::align_nudge, 0xFFB0_F560) {
        return;
    }
    super::jump_ptr(c, 0xFFB1_0830);
}

/// 6
pub fn blood_kano_animality(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFB0_F720);
    if c.call(super::process::process_create, 0xFFB0_F600) {
        return;
    }
    c.a[11] = c.movk(0x5);
    blood_kano_animality_f610(c);
}

fn blood_kano_animality_f610(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::react::blood_effect, 0xFFB0_F640) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFB0_F670) {
        return;
    }
    c.a[0] = c.movk(0x5);
    if c.call(super::react::blood_effect, 0xFFB0_F6A0) {
        return;
    }
    c.a[0] = c.movi(0x12);
    if c.call(super::process::process_sleep, 0xFFB0_F6F0) {
        return;
    }
    blood_kano_animality_b(c);
}

pub fn blood_kano_animality_b(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return blood_kano_animality_f610(c);
    }
    super::jump_ptr(c, 0xFFB1_2FB0);
}

/// blood_kano_animality's process: a sound, then sounds 24h / 25h four times, 10h frames apart
pub fn blood_kano_anml_sounds(c: &mut Ctx) {
    if c.call(super::sound::sound_group_9, 0xFFB0_F750) {
        return;
    }
    c.a[11] = c.movk(0x4);
    blood_kano_anml_sounds_f760(c);
}

fn blood_kano_anml_sounds_f760(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFB0_F7B0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFB0_F800) {
        return;
    }
    blood_kano_anml_sounds_b(c);
}

pub fn blood_kano_anml_sounds_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFB0_F850) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFB0_F8A0) {
        return;
    }
    blood_kano_anml_sounds_c(c);
}

pub fn blood_kano_anml_sounds_c(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return blood_kano_anml_sounds_f760(c);
    }
    super::jump_ptr(c, 0xFFB1_2FB0);
}

/// 0Ah: jade_fatality_b, FFADF840
pub fn blood_0a(c: &mut Ctx) {
    c.a[11] = c.movk(0x4);
    blood_0a_0410(c);
}

fn blood_0a_0410(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB0_EAF0);
    if c.call(super::process::process_create, 0xFFB1_0490) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFB1_04E0) {
        return;
    }
    blood_0a_b(c);
}

pub fn blood_0a_b(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return blood_0a_0410(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// 0: react_roundhouse
pub fn blood_roundhouse(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[0] = c.movi(0x0002_0000);
    c.a[1] = c.movi(0x0001_0000);
    c.a[2] = c.movi(0x0005_0000);
    c.a[3] = c.movi(0x0003_0000);
    c.a[4] = c.movi(0xFFF0);
    c.a[5] = c.movi(0x0004_0000);
    c.a[10] = c.movk(0x3);
    if c.call(super::fx::blood_drops, 0xFFB1_0B70) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB1_0CA0);
    if c.call(super::process::process_create, 0xFFB1_0BF0) {
        return;
    }
    if c.call(super::fx::blood_drop_create, 0xFFB1_0C10) {
        return;
    }
    c.a[0] = c.movi(0x0018_FFF5);
    if c.call(super::objfx::align_nudge, 0xFFB1_0C60) {
        return;
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFFB1_0C90) {
        return;
    }
    super::jump_ptr(c, 0xFFB1_0D10);
}

/// blood_roundhouse's drop: aligned (-10h, +18h), anim_play_b FFB131F0 (3)
pub fn blood_roundhouse_drop(c: &mut Ctx) {
    if c.call(super::fx::blood_drop_create, 0xFFB1_0CC0) {
        return;
    }
    c.a[0] = c.movi(0x0018_FFF0);
    if c.call(super::objfx::align_nudge, 0xFFB1_0D10) {
        return;
    }
    blood_roundhouse_drop_b(c);
}

pub fn blood_roundhouse_drop_b(c: &mut Ctx) {
    if c.call(super::objlist::obj_insert_a8, 0xFFB1_0D40) {
        return;
    }
    c.a[9] = c.movi(0xFFB1_31F0);
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_0D80, 0xFF9B_BDE0);  // anim_play_b
}

pub fn blood_roundhouse_drop_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB1_2F70);
}

/// air callback: x distance <= 80h -> jump_punch
pub fn cpu_air_punch_near(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_5450) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_9B50);
    }
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    if c.call(super::misc::proc_stack_reset_jmp, 0xFFB2_5510) {
        return;
    }
    super::pstk_call(c, 0xFFB2_5510, 0xFFAC_B230);  // jump_punch
}

pub fn cpu_air_punch_near_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

/// move_dispatch_3 17h (char_jump_inline entry)
pub fn cpu_move_3_17(c: &mut Ctx) {
    c.a[0] = c.movi(0x17);
    super::jump_ptr(c, 0xFFB2_E5A0);
}

/// C when the opponent is not doing a 2xxh special, or is 80h+ away
pub fn cpu_cond_special_or_far(c: &mut Ctx) {
    if c.call(super::cpu::opp_action_2xx, 0xFFB3_7230) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_9B40);
    }
    if c.call(super::obj::x_distance, 0xFFB3_7280) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_9B40);
    }
    super::jump_ptr(c, 0xFFB2_9B20);
}

pub fn cpu_cond_special_or_far_b(c: &mut Ctx) {
    if c.call(super::normals::opp_height, 0xFFB3_7310) {
        return;
    }
    c.cmp(c.a[0], 0x38);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB3_7580);
    }
    super::pstk_call(c, 0xFFB3_7340, 0xFF82_04B0);  // crouch_begin
}

pub fn cpu_cond_special_or_far_c(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB3_74B0);
    c.a[10] = c.movi(0x30);
    super::pstk_call(c, 0xFFB3_7400, 0xFFB2_5340);  // cpu_wait_return
}

pub fn cpu_cond_special_or_far_d(c: &mut Ctx) {
    if c.call(super::cpu::cpu_try_uppercut, 0xFFB3_7490) {
        return;
    }
    super::jump_ptr(c, 0xFFB2_3530);
}

/// cpu_run_until condition: C when the opponent's action is 50Ah or it is airborne
pub fn cpu_cond_opp_50a_air(c: &mut Ctx) {
    if c.call(super::misc::opp_action_stub, 0xFFB3_74D0) {
        return;
    }
    c.cmp(c.a[1], 0x50A);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB2_9B40);
    }
    if c.call(super::obj::opp_grounded, 0xFFB3_7540) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_9B40);
    }
    super::jump_ptr(c, 0xFFB2_9B20);
}

pub fn cpu_cond_opp_50a_air_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x30);
    c.a[11] = c.movi(0xFFB3_7680);
    super::pstk_call(c, 0xFFB3_75D0, 0xFFB2_2C00);  // cpu_run_until
}

pub fn cpu_cond_opp_50a_air_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_33F0);  // cpu_jump_punch_in
}

/// cpu_run_until condition: C when not facing the opponent
pub fn cpu_cond_not_facing(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB3_76B0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_9B20);
    }
    super::jump_ptr(c, 0xFFB2_9B40);
}

/// 300 per mille: smoke_uu_rnbl (move_table_1 8h, his invisibility), else cpu_think
pub fn cpu_smoke_open(c: &mut Ctx) {
    c.a[0] = c.movi(0x12C);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB3_A410) {  // random_permille
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_10E0);  // cpu_think
    }
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFB3_A440, 0xFFAB_F7E0);  // move_dispatch_1
}

pub fn cpu_smoke_open_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_10E0);  // cpu_think
}

/// misc_proc_table 31h (mileena_fat_b_sparks): objects from FFB3CFE0 aligned and nudged (-40h, 40h), each a trc_FFB3C980 process
pub fn mileena_fat_b_parts(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB3_CFE0);
    mileena_fat_b_parts_c740(c);
}

fn mileena_fat_b_parts_c740(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[5] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB5_4100);
    }
    if c.call(super::create::obj_create, 0xFFB3_C7A0) {
        return;
    }
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[9] = c.ld(a, 1);
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFB3_C800) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFC0);
    c.a[1] = c.movi(0x40);
    if c.call(super::obj::obj_nudge, 0xFFB3_C870) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFB3_C8A0) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB3_C980);
    if c.call(super::process::process_create, 0xFFB3_C920) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB3_C970) {
        return;
    }
    mileena_fat_b_parts_b(c);
}

pub fn mileena_fat_b_parts_b(c: &mut Ctx) {
    mileena_fat_b_parts_c740(c);
}

/// a part: ground_y = floor_y - random 6, xvel back 0.A..3.A, obj_move_set ...
pub fn mileena_fat_b_part_fly(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB3_C9C0) {  // random
        return;
    }
    c.a[1] = c.ld(0x0105_F460, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.st_(c.a[13] + 0x200, 0, c.a[1]);
    c.a[0] = c.movi(0x0003_0000);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB3_CA80) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0xA000);
    c.a[0] = c.neg(c.a[0]);
    if c.call(super::objfx::set_xvel_forward, 0xFFB3_CAF0) {
        return;
    }
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x2);
    c.a[0] = c.movi(0xD);
    super::pstk_call(c, 0xFFB3_CB50, 0xFFB5_1040);  // obj_move_set
}

pub fn mileena_fat_b_part_fly_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0001_0000);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB3_CC20) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x8000);
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x0003_0000);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB3_CCD0) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x4000);
    c.a[0] = c.neg(c.a[0]);
    if c.call(super::objfx::set_xvel_forward, 0xFFB3_CD30) {
        return;
    }
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x2);
    c.a[0] = c.movi(0xD);
    super::pstk_call(c, 0xFFB3_CD90, 0xFFB5_1040);  // obj_move_set
}

pub fn mileena_fat_b_part_fly_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movi(0x0004_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB3_CE90) {  // random_range
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0xD);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x2);
    super::pstk_call(c, 0xFFB3_CF10, 0xFFB5_1040);  // obj_move_set
}

pub fn mileena_fat_b_part_fly_d(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFB3_CFB0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// misc_proc_table 2Eh (cyrax_fat_b_explode): pieces_spray FFB3D790
pub fn cyrax_fat_b_spray(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB3_D790);
    super::pstk_call(c, 0xFFB3_D700, 0xFFB4_F410);  // pieces_spray
}

pub fn cyrax_fat_b_spray_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_4100);
}

/// 2Dh: pieces_spray FFB3DCF0
pub fn subzero_fatality_b_fx(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB3_DCF0);
    super::pstk_call(c, 0xFFB3_DA80, 0xFFB4_F410);  // pieces_spray
}

pub fn subzero_fatality_b_fx_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x0);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB3_DB90) {
        return;
    }
    c.a[10] = c.add(c.a[10], 0x20);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB3_DC30) {
        return;
    }
    c.a[10] = c.sub(c.a[10], 0x40);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB3_DCD0) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// misc_proc_table 2Ch (sonya_fat_b_victim): misc_20_pieces, pieces_spray FFB3E2B0
pub fn sonya_fat_b_spray(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB4_2650);
    if c.call(super::process::process_create, 0xFFB3_E1E0) {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB3_E2B0);
    super::pstk_call(c, 0xFFB3_E220, 0xFFB4_F410);  // pieces_spray
}

pub fn sonya_fat_b_spray_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_4100);
}

/// misc 2Bh (no spawn site seen): sound_send 43h, 6300h, processes, 60h frames, sound 65h
pub fn misc_2b_sounds(c: &mut Ctx) {
    c.a[3] = c.movi(0x43);
    if c.call(super::boot::sound_send, 0xFFB3_E770) {
        return;
    }
    c.a[0] = c.movi(0x6300);
    c.a[0] = c.srl(c.a[0], 0x8);
    c.st_(0x010B_91B0, 0, c.a[0]);
    c.a[11] = c.movk(0x7);
    misc_2b_sounds_e7e0(c);
}

fn misc_2b_sounds_e7e0(c: &mut Ctx) {
    loop {
        c.a[1] = c.movi(0x100);
        c.a[7] = c.movi(0xFFB3_EA00);
        if c.call(super::process::process_create, 0xFFB3_E860) {
            return;
        }
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            continue;
        }
        c.a[1] = c.movi(0x100);
        c.a[7] = c.movi(0xFFB3_EA00);
        if c.call(super::process::process_create, 0xFFB3_E8F0) {
            return;
        }
        c.a[0] = c.movi(0x60);
        if c.call(super::process::process_sleep, 0xFFB3_E940) {
            return;
        }
        return misc_2b_sounds_b(c);
    }
}

pub fn misc_2b_sounds_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x010B_91B0, 0, c.a[0]);
    c.a[0] = c.movi(0x65);
    if c.call(super::sound::sound_call, 0xFFB3_E9D0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// misc_2B_sounds's process: after 10h-20h frames, object A11 from FFB3F1B0 at x 38h + 26h * A11, y -30h (z 0 for 7)
pub fn misc_2b_obj(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x10);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB3_EA70) {  // random_range
        return;
    }
    if c.call(super::process::process_sleep, 0xFFB3_EAA0) {
        return;
    }
    misc_2b_obj_b(c);
}

pub fn misc_2b_obj_b(c: &mut Ctx) {
    c.a[5] = c.mov(c.a[11]);
    c.a[5] = c.sll(c.a[5], 0x5);
    c.a[5] = c.add(c.a[5], 0xFFB3_F1B0);
    c.a[5] = c.ld(c.a[5], 1);
    if c.call(super::create::obj_create_flag1, 0xFFB3_EB30) {
        return;
    }
    c.a[5] = c.mov(c.a[11]);
    c.a[3] = c.movi(0x26);
    c.a[5] = c.mpys(c.a[3], c.a[5]) as u32;
    c.a[5] = c.add(c.a[5], 0x38);
    c.st_(c.a[8] + 0x90, 0, c.a[5]);
    c.a[0] = c.movi(0xFFFF_FFD0);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.mov(c.a[11]);
    c.cmp(c.a[0], 0x7);
    if c.cc(Cc::Ne) {
        return misc_2b_obj_ec40(c);
    }
    c.a[0] = c.clr();
    misc_2b_obj_ec40(c);
}

fn misc_2b_obj_ec40(c: &mut Ctx) {
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFB3_EC90) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    super::pstk_call(c, 0xFFB3_ECC0, 0xFFB3_EF80);  // misc_2B_drop
}

pub fn misc_2b_obj_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x0002_0000);
    c.a[1] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB3_EDC0) {  // random_range
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    super::pstk_call(c, 0xFFB3_EDD0, 0xFFB3_EF80);  // misc_2B_drop
}

pub fn misc_2b_obj_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0x0001_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB3_EED0) {  // random_range
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    super::pstk_call(c, 0xFFB3_EEE0, 0xFFB3_EF80);  // misc_2B_drop
}

pub fn misc_2b_obj_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// (misc_2B_sounds) yvel A0, sleep 2, then gravity 3000h until ypos >= 4Dh ...
pub fn misc_2b_drop(c: &mut Ctx) {
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB3_EFF0) {
        return;
    }
    misc_2b_drop_b(c);
}

pub fn misc_2b_drop_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB3_F040) {
        return;
    }
    misc_2b_drop_c(c);
}

pub fn misc_2b_drop_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x3000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Mi) {
        return misc_2b_drop_b(c);
    }
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.cmp(c.a[0], 0x4D);
    if c.cc(Cc::Lt) {
        return misc_2b_drop_b(c);
    }
    c.a[0] = c.movi(0x4D);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::obj::obj_stop, 0xFFB3_F180) {
        return;
    }
    super::pstk_ret(c, 0xFFB3_F1A0);
}

/// misc_2A_image's process: anim FFB3FB80, FFB3F420
pub fn misc_2a_anim(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFB3_FB80);
    super::jump_ptr(c, 0xFFB3_F420);
}

/// misc 2Ah (no spawn site seen): processes, image FFB3F8C0 at 5000C7h, sound 68h ...
pub fn misc_2a_image(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFB3_F600);
    if c.call(super::process::process_create, 0xFFB3_F370) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFB3_F2B0);
    if c.call(super::process::process_create, 0xFFB3_F3F0) {
        return;
    }
    c.a[9] = c.movi(0xFFB3_F8C0);
    misc_2a_image_b(c);
}

pub fn misc_2a_image_b(c: &mut Ctx) {
    if c.call(super::create::proc_obj_create, 0xFFB3_F450) {
        return;
    }
    if c.call(super::obj::flags_set_1, 0xFFB3_F480) {
        return;
    }
    c.a[0] = c.movi(0x100);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.a[4] = c.movi(0x0050_00C7);
    if c.call(super::obj::obj_set_xy, 0xFFB3_F520) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFB3_F550) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFB3_F560, 0xFF9B_B540);  // anim_play
}

pub fn misc_2a_image_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// sounds 68h, 69h, 6Ah 40h frames apart
pub fn sound_68_69_6a(c: &mut Ctx) {
    c.a[0] = c.movi(0x68);
    if c.call(super::sound::sound_call, 0xFFB3_F650) {
        return;
    }
    c.a[0] = c.movi(0x6300);
    c.a[0] = c.srl(c.a[0], 0x8);
    c.st_(0x010B_91B0, 0, c.a[0]);
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFB3_F700) {
        return;
    }
    sound_68_69_6a_b(c);
}

pub fn sound_68_69_6a_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x69);
    if c.call(super::sound::sound_call, 0xFFB3_F750) {
        return;
    }
    c.a[0] = c.movi(0x6300);
    c.a[0] = c.srl(c.a[0], 0x8);
    c.st_(0x010B_91B0, 0, c.a[0]);
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFB3_F800) {
        return;
    }
    sound_68_69_6a_c(c);
}

pub fn sound_68_69_6a_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x6A);
    if c.call(super::sound::sound_call, 0xFFB3_F850) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x010B_91B0, 0, c.a[0]);
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// misc_proc_table 28h (shang_fat_a_victim): piece_proc processes at 70FFE0h, 70FFF0h, 700000h ...
pub fn shang_fat_a_pieces(c: &mut Ctx) {
    c.a[10] = c.movi(0x0070_FFE0);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_0880) {
        return;
    }
    c.a[10] = c.movi(0x0070_FFF0);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_0930) {
        return;
    }
    c.a[10] = c.movi(0x0070_0000);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_09E0) {
        return;
    }
    c.a[10] = c.movi(0x0070_0010);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_0A90) {
        return;
    }
    c.a[10] = c.movi(0x0070_0020);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_0B40) {
        return;
    }
    c.a[10] = c.movi(0x0070_0030);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_0BF0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// misc_proc_table 26h (kabal_fat_a_victim): pieces_spray FFB45B30, shake 60010h, sounds 0 and 1
pub fn kabal_fat_a_spray(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB4_5B30);
    super::pstk_call(c, 0xFFB4_0C60, 0xFFB4_F410);  // pieces_spray
}

pub fn kabal_fat_a_spray_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0006_0010);
    if c.call(super::attack::shake_screen, 0xFFB4_0D30) {
        return;
    }
    c.a[0] = c.movi(0x0);
    if c.call(super::sound::sound_call, 0xFFB4_0D80) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFB4_0DD0) {
        return;
    }
    super::pstk_call(c, 0xFFB4_0DD0, 0xFFB5_3D80);  // screen_flash
}

pub fn kabal_fat_a_spray_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_4100);
}

/// misc_proc_table 25h (shake_burst_25): after 20h frames trc_FFB41050, then trc_FFB41330 every 0Ah frames
pub fn misc_25_rain(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFB4_0EB0) {
        return;
    }
    misc_25_rain_b(c);
}

pub fn misc_25_rain_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB4_1050);
    if c.call(super::process::process_create, 0xFFB4_0F30) {
        return;
    }
    c.a[10] = c.movk(0x4);
    misc_25_rain_0f40(c);
}

fn misc_25_rain_0f40(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB4_1330);
    if c.call(super::process::process_create, 0xFFB4_0FC0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFB4_1010) {
        return;
    }
    misc_25_rain_c(c);
}

pub fn misc_25_rain_c(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return misc_25_rain_0f40(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// FFB41200 three times 14h frames apart, sounds 24h, 25h ...
pub fn misc_25_drops(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB4_1200, 0xFFB4_1070) {  // misc_25_drop
        return;
    }
    c.a[0] = c.movi(0x14);
    if c.call(super::process::process_sleep, 0xFFB4_10C0) {
        return;
    }
    misc_25_drops_b(c);
}

pub fn misc_25_drops_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB4_1200, 0xFFB4_10E0) {  // misc_25_drop
        return;
    }
    c.a[0] = c.movi(0x14);
    if c.call(super::process::process_sleep, 0xFFB4_1130) {
        return;
    }
    misc_25_drops_c(c);
}

pub fn misc_25_drops_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFB4_1180) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFB4_11D0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// sounds 24h, 25h, process misc_24_pieces
pub fn misc_25_drop(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFB4_1250) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFB4_12A0) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB4_19D0);
    if c.call(super::process::process_create, 0xFFB4_1320) {
        return;
    }
}

/// pieces_spray FFB41410 ...
pub fn misc_25_spray(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB4_1410);
    super::pstk_call(c, 0xFFB4_1370, 0xFFB4_F410);  // pieces_spray
}

pub fn misc_25_spray_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// misc_proc_table 24h (kunglao_fat_a_close_in): FFB41880 now and after 18h frames
pub fn kunglao_fat_a_fx(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    if super::call_ptr(c, 0xFFB4_1880, 0xFFB4_17D0) {  // kunglao_fat_a_fx_proc
        return;
    }
    c.mmfm_sp(&[8]);
    c.a[0] = c.movi(0x18);
    if c.call(super::process::process_sleep, 0xFFB4_1840) {
        return;
    }
    kunglao_fat_a_fx_b(c);
}

pub fn kunglao_fat_a_fx_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB4_1880, 0xFFB4_1860) {  // kunglao_fat_a_fx_proc
        return;
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// process 201h trc_FFB419D0, FFB41C10 ...
pub fn kunglao_fat_a_fx_proc(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB4_19D0);
    if c.call(super::process::process_create, 0xFFB4_1900) {
        return;
    }
    if super::call_ptr(c, 0xFFB4_1C10, 0xFFB4_1920) {  // kunglao_fat_a_spray
        return;
    }
    c.a[0] = c.movi(0x24);
    if c.call(super::sound::sound_call, 0xFFB4_1970) {
        return;
    }
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFFB4_19C0) {
        return;
    }
}

/// three piece_proc (A10 100000h, 300000h, 500000h)
pub fn misc_24_pieces(c: &mut Ctx) {
    c.a[10] = c.movi(0x0010_0000);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_1A80) {
        return;
    }
    c.a[10] = c.add(c.a[10], 0x0020_0000);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_1B30) {
        return;
    }
    c.a[10] = c.add(c.a[10], 0x0020_0000);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_1BE0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// pieces_spray FFB41CD0
pub fn kunglao_fat_a_spray(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB4_1CD0);
    super::pstk_call(c, 0xFFB4_1C50, 0xFFB4_F410);  // pieces_spray
}

pub fn kunglao_fat_a_spray_b(_c: &mut Ctx) {
}

/// 23h
pub fn cyrax_fatality_b_fx(c: &mut Ctx) {
    c.a[10] = c.movi(0xFFF0);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_2110) {
        return;
    }
    c.a[10] = c.add(c.a[10], 0x20);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_21B0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// 22h: body_explode-like (sounds 0, 1, shake C0012h, pieces_spray FFB45B30)
pub fn cyrax_fatality_a_fx(c: &mut Ctx) {
    c.a[0] = c.movi(0x0);
    if c.call(super::sound::sound_call, 0xFFB4_2230) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFB4_2280) {
        return;
    }
    c.a[11] = c.movi(0x000C_0012);
    if c.call(super::attack::shake_screen, 0xFFB4_22E0) {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB4_5B30);
    super::pstk_call(c, 0xFFB4_2320, 0xFFB4_F410);  // pieces_spray
}

pub fn cyrax_fatality_a_fx_b(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[13] + 0x140, 1);
    c.a[11] = c.movi(0xFFB4_5B30);
    super::pstk_call(c, 0xFFB4_23E0, 0xFFB4_F410);  // pieces_spray
}

pub fn cyrax_fatality_a_fx_c(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[9]);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB4_2610);
    if c.call(super::process::process_create, 0xFFB4_24E0) {
        return;
    }
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB4_2610);
    if c.call(super::process::process_create, 0xFFB4_2580) {
        return;
    }
    super::pstk_call(c, 0xFFB4_2580, 0xFFB5_3D80);  // screen_flash
}

pub fn cyrax_fatality_a_fx_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_4100);
}

/// cyrax_fatality_a_fx's process: A10 + 20h lines, FFB42670
pub fn cyrax_fat_a_fx_low(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0x0020_0000);
    super::jump_ptr(c, 0xFFB4_2670);
}

/// misc_proc_table 20h (cyrax_anml_victim, jax_fat_a_anim): three piece_proc (A10 0, 200000h, 400000h)
pub fn misc_20_pieces(c: &mut Ctx) {
    c.a[10] = c.movi(0x0);
    misc_20_pieces_b(c);
}

pub fn misc_20_pieces_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_26F0) {
        return;
    }
    c.a[10] = c.add(c.a[10], 0x0020_0000);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_27A0) {
        return;
    }
    c.a[10] = c.add(c.a[10], 0x0020_0000);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_2850) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// 21h: processes 201h at y 900000h + 10h steps
pub fn jax_fatality_b_fx(c: &mut Ctx) {
    c.a[10] = c.movi(0x0090_0000);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_2930) {
        return;
    }
    c.a[10] = c.movi(0x0090_0010);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_29E0) {
        return;
    }
    c.a[10] = c.movi(0x0090_0020);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_2A90) {
        return;
    }
    c.a[10] = c.movi(0x0090_0030);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_2B40) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// process 11Ch (+ FFA27BC0 and FFB434F0 processes), after 30h frames sound 94h and image
pub fn mercy_fx(c: &mut Ctx) {
    c.a[0] = c.movi(0x11C);
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    c.a[1] = c.movi(0x11C);
    c.a[7] = c.movi(0xFFA2_7BC0);
    if c.call(super::process::process_create, 0xFFB4_2C30) {
        return;
    }
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFFB4_34F0);
    if c.call(super::process::process_create, 0xFFB4_2CB0) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFB4_2D00) {
        return;
    }
    mercy_fx_b(c);
}

pub fn mercy_fx_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x94);
    if c.call(super::sound::sound_call, 0xFFB4_2D50) {
        return;
    }
    c.a[5] = c.movi(0xFFD7_0BB0);
    c.a[4] = c.movi(0xFFD0_0000);
    if c.call(super::create::obj_create_at, 0xFFB4_2DE0) {
        return;
    }
    if c.call(super::objfx::obj_center_x, 0xFFB4_2E10) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFB4_2E40) {
        return;
    }
    c.a[9] = c.movi(0xFFB4_3230);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFB4_2E80, 0xFF9B_BDE0);  // anim_play_b
}

pub fn mercy_fx_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB4_31D0, 0xFFB4_2F10) {  // fx_11c_palette
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFB4_2F20, 0xFF9B_BDE0);  // anim_play_b
}

pub fn mercy_fx_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB4_31D0, 0xFFB4_2FB0) {  // fx_11c_palette
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFB4_2FC0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn mercy_fx_e(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[10]);
    c.a[0] = c.add(c.a[0], 0x99);
    if c.call(super::sound::sound_call, 0xFFB4_3090) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFB4_30E0) {
        return;
    }
    mercy_fx_f(c);
}

pub fn mercy_fx_f(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFB4_3120) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFB4_3170) {
        return;
    }
    mercy_fx_g(c);
}

pub fn mercy_fx_g(c: &mut Ctx) {
    if c.call(super::round::stage_music, 0xFFB4_31A0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// obj_set_palette with the palette of A9's first image (+70h)
pub fn fx_11c_palette(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[9], 1);
    c.a[0] = c.ld(c.a[1] + 0x70, 1);
    super::jump_ptr(c, 0xFF9B_7690);  // obj_set_palette
}

/// mercy_fx's process: kills process 12h, fade_out_proc (101h), palette_fade_c FFB05330, FFB54100
pub fn mercy_fx_fade(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    if c.call(super::process::process_kill_id, 0xFFB4_3540) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.movi(0x800);
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFF96_E630);
    if c.call(super::process::process_create, 0xFFB4_35F0) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[0] = c.movi(0xFFB0_5330);
    if super::call_ptr(c, 0xFF96_D410, 0xFFB4_3670) {  // palette_fade_c
        return;
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// 1Bh: blood_effect, pieces_spray FFB45B30
pub fn blood_pieces_spray(c: &mut Ctx) {
    c.a[10] = c.movk(0xA);
    blood_pieces_spray_36a0(c);
}

fn blood_pieces_spray_36a0(c: &mut Ctx) {
    loop {
        c.a[0] = c.movk(0x1);
        if c.call(super::react::blood_effect, 0xFFB4_36E0) {
            return;
        }
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            continue;
        }
        c.a[9] = c.mov(c.a[8]);
        c.a[11] = c.movi(0xFFB4_5B30);
        return super::pstk_call(c, 0xFFB4_3730, 0xFFB4_F410);  // pieces_spray
    }
}

pub fn blood_pieces_spray_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_4100);
}

/// 1Ah: shake 6000Ah, process 100h, three pieces
pub fn misc_shake_burst(c: &mut Ctx) {
    c.a[11] = c.movi(0x0006_000A);
    if c.call(super::attack::shake_screen, 0xFFB4_3820) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFB4_3C80);
    if c.call(super::process::process_create, 0xFFB4_38A0) {
        return;
    }
    c.a[10] = c.movi(0x0040_0000);
    if super::call_ptr(c, 0xFFB4_3B80, 0xFFB4_38F0) {  // piece_burst_one
        return;
    }
    misc_shake_burst_b(c);
}

pub fn misc_shake_burst_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x0030_0030);
    if super::call_ptr(c, 0xFFB4_3B80, 0xFFB4_3940) {  // piece_burst_one
        return;
    }
    misc_shake_burst_c(c);
}

pub fn misc_shake_burst_c(c: &mut Ctx) {
    c.a[10] = c.movi(0x0020_FFC0);
    if super::call_ptr(c, 0xFFB4_3B80, 0xFFB4_3990) {  // piece_burst_one
        return;
    }
    misc_shake_burst_d(c);
}

pub fn misc_shake_burst_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFB4_39E0) {
        return;
    }
    misc_shake_burst_e(c);
}

pub fn misc_shake_burst_e(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFB4_3C80);
    if c.call(super::process::process_create, 0xFFB4_3A60) {
        return;
    }
    c.a[10] = c.movi(0x0040_0030);
    if super::call_ptr(c, 0xFFB4_3B80, 0xFFB4_3AB0) {  // piece_burst_one
        return;
    }
    misc_shake_burst_f(c);
}

pub fn misc_shake_burst_f(c: &mut Ctx) {
    c.a[10] = c.movi(0x0020_0000);
    if super::call_ptr(c, 0xFFB4_3B80, 0xFFB4_3B00) {  // piece_burst_one
        return;
    }
    misc_shake_burst_g(c);
}

pub fn misc_shake_burst_g(c: &mut Ctx) {
    c.a[10] = c.movi(0x0030_0030);
    if super::call_ptr(c, 0xFFB4_3B80, 0xFFB4_3B50) {  // piece_burst_one
        return;
    }
    misc_shake_burst_h(c);
}

pub fn misc_shake_burst_h(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// one piece_proc (process 100h), 4 frames, back through A11
pub fn piece_burst_one(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFB5_4130);
    if c.call(super::process::process_create, 0xFFB4_3C20) {
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFB4_3C70) {
        return;
    }
    piece_burst_one_b(c);
}

pub fn piece_burst_one_b(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

/// MOVI A7 at FFB43840 (CALLA  process_create MOVI   400000h,A10)
pub fn misc_shake_burst_proc(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB4_3D50);
    super::pstk_call(c, 0xFFB4_3CC0, 0xFFB4_F410);  // pieces_spray
}

pub fn misc_shake_burst_proc_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_4100);
}

/// 19h: (spawn_misc_19) after 8..18h frames an image aligned to the fighter, anim once
pub fn misc_piece_random(c: &mut Ctx) {
    c.a[0] = c.movi(0x201);
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    c.a[0] = c.movi(0x8);
    c.a[1] = c.movi(0x10);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB4_4190) {  // random_range
        return;
    }
    if c.call(super::process::process_sleep, 0xFFB4_41C0) {
        return;
    }
    misc_piece_random_b(c);
}

pub fn misc_piece_random_b(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.movi(0xFF89_E7C0);
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFFB4_4240) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFB4_4290) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.zext(c.a[0], 0);
    c.a[1] = c.sra(c.a[1], 0x10);
    if c.call(super::obj::obj_nudge, 0xFFB4_4300) {
        return;
    }
    c.a[0] = c.movi(0x64);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFB4_4370) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFB4_4380, 0xFF9B_BDE0);  // anim_play_b
}

pub fn misc_piece_random_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if c.call(super::anim::anim_set_rate, 0xFFB4_4430) {
        return;
    }
    c.a[0] = c.movi(0x0001_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    misc_piece_random_4480(c);
}

fn misc_piece_random_4480(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB4_44D0) {
        return;
    }
    misc_piece_random_d(c);
}

pub fn misc_piece_random_d(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB4_4500) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x6000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(0x0105_F460, 0);
    c.a[1] = c.sub(c.a[1], 0x10);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Gt) {
        return misc_piece_random_4480(c);
    }
    if c.call(super::obj::anim_skip_segment, 0xFFB4_4620) {
        return;
    }
    if c.call(super::obj::obj_stop, 0xFFB4_4650) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFB4_4660, 0xFF9B_BDE0);  // anim_play_b
}

pub fn misc_piece_random_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// 1Ch: sound 95h, image FFD78C70
pub fn misc_image_95(c: &mut Ctx) {
    c.a[0] = c.movi(0x95);
    if c.call(super::sound::sound_call, 0xFFB4_4750) {
        return;
    }
    c.a[5] = c.movi(0xFFD7_8C70);
    c.a[4] = c.movi(0x0050_0050);
    if c.call(super::create::obj_create_at, 0xFFB4_47E0) {
        return;
    }
    c.a[0] = c.movi(0x100);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFB4_4850) {
        return;
    }
    c.a[9] = c.movi(0xFFB4_4A70);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFB4_4890, 0xFF9B_BDE0);  // anim_play_b
}

pub fn misc_image_95_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x6300);
    c.a[0] = c.srl(c.a[0], 0x8);
    c.st_(0x010B_91B0, 0, c.a[0]);
    c.a[0] = c.movi(0x2A);
    if c.call(super::process::process_sleep, 0xFFB4_49B0) {
        return;
    }
    misc_image_95_c(c);
}

pub fn misc_image_95_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x64);
    if c.call(super::sound::sound_call, 0xFFB4_4A00) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x010B_91B0, 0, c.a[0]);
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// 18h: (stryker_fatality_b and other fatalities) sounds 0, 1, shake C0012h, pieces_spray FFB45B30
pub fn body_explode(c: &mut Ctx) {
    c.a[0] = c.movi(0x0);
    if c.call(super::sound::sound_call, 0xFFB4_5720) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFB4_5770) {
        return;
    }
    c.a[11] = c.movi(0x000C_0012);
    if c.call(super::attack::shake_screen, 0xFFB4_57D0) {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB4_5B30);
    super::pstk_call(c, 0xFFB4_5810, 0xFFB4_F410);  // pieces_spray
}

pub fn body_explode_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB4_2650);  // misc_20_pieces
}

/// 15h: (kano_fatality_a ...) sounds 0, 1, shake C0012h, pieces_spray FFB45B30, screen_flash
pub fn body_explode_flash(c: &mut Ctx) {
    c.a[0] = c.movi(0x0);
    if c.call(super::sound::sound_call, 0xFFB4_58F0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFB4_5940) {
        return;
    }
    c.a[11] = c.movi(0x000C_0012);
    if c.call(super::attack::shake_screen, 0xFFB4_59A0) {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB4_5B30);
    super::pstk_call(c, 0xFFB4_59E0, 0xFFB4_F410);  // pieces_spray
}

pub fn body_explode_flash_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB4_5AA0) {
        return;
    }
    body_explode_flash_c(c);
}

pub fn body_explode_flash_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB4_5AA0, 0xFFB5_3D80);  // screen_flash
}

pub fn body_explode_flash_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_4100);
}

/// 14h: process 18h ... then pieces at random speed
pub fn body_explode_spawner(c: &mut Ctx) {
    c.a[0] = c.movi(0x18);
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    c.a[5] = c.mov(c.a[10]);
    body_explode_spawner_6780(c);
}

fn body_explode_spawner_6780(c: &mut Ctx) {
    loop {
        c.a[1] = c.movi(0x19);
        c.a[7] = c.movi(0xFFB4_6870);
        if c.call(super::process::process_create, 0xFFB4_6800) {
            return;
        }
        c.a[5] = c.a[5].wrapping_sub(1);
        if c.a[5] != 0 {
            continue;
        }
        c.a[0] = c.movi(0x4);
        if c.call(super::process::process_sleep, 0xFFB4_6860) {
            return;
        }
        return body_explode_spawner_b(c);
    }
}

pub fn body_explode_spawner_b(c: &mut Ctx) {
    body_explode_spawner(c);
}

/// 0Ch: shake 90009h, objects FFB48DC0, processes 201h
pub fn sektor_fatality_fx(c: &mut Ctx) {
    c.a[11] = c.movi(0x0009_0009);
    if c.call(super::attack::shake_screen, 0xFFB4_8B70) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[11] = c.movi(0xFFB4_8DC0);
    sektor_fatality_fx_8bb0(c);
}

fn sektor_fatality_fx_8bb0(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.cc(Cc::Mi) {
        return sektor_fatality_fx_8da0(c);
    }
    if super::call_ptr(c, 0xFFB4_9860, 0xFFB4_8BF0) {  // sektor_fx_obj
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::animcmd::obj_copy_pos, 0xFFB4_8C50) {
        return;
    }
    c.mmfm_sp(&[8]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::obj::obj_nudge, 0xFFB4_8CC0) {
        return;
    }
    c.a[7] = c.movi(0xFFB4_9390);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.cc(Cc::Eq) {
        return sektor_fatality_fx_8d40(c);
    }
    c.a[7] = c.movi(0xFFB4_92F0);
    sektor_fatality_fx_8d40(c);
}

fn sektor_fatality_fx_8d40(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    if c.call(super::process::process_create, 0xFFB4_8D90) {
        return;
    }
    sektor_fatality_fx_8bb0(c);
}

fn sektor_fatality_fx_8da0(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_4100);
}

/// sektor_fatality_fx's piece: speed 1.0-2.0 forward, then as sektor_fat_fx_piece
pub fn sektor_fat_fx_piece_fwd(c: &mut Ctx) {
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0x0001_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB4_9380) {  // random_range
        return;
    }
    super::jump_ptr(c, 0xFFB4_9430);
}

/// sektor_fatality_fx's piece: speed 1.0-2.0 back, gravity 0.2000-0.6000, falls to floor_y (+10h), bounces 3 (piece_fall)
pub fn sektor_fat_fx_piece(c: &mut Ctx) {
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0x0001_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB4_9420) {  // random_range
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    sektor_fat_fx_piece_b(c);
}

pub fn sektor_fat_fx_piece_b(c: &mut Ctx) {
    if c.call(super::objfx::set_xvel_forward, 0xFFB4_9460) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.st_(c.a[13] + 0x230, 0, c.a[0]);
    c.a[0] = c.movi(0x4000);
    c.a[1] = c.movi(0x2000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB4_9500) {  // random_range
        return;
    }
    c.a[11] = c.mov(c.a[0]);
    c.a[0] = c.ld(0x0105_F460, 0);
    c.a[1] = c.ld(c.a[8] + 0x130, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[0] = c.add(c.a[0], 0x10);
    c.st_(c.a[13] + 0x200, 0, c.a[0]);
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFB4_95F0) {
        return;
    }
    super::pstk_call(c, 0xFFB4_95F0, 0xFFB4_FBC0);  // piece_fall
}

pub fn sektor_fat_fx_piece_c(c: &mut Ctx) {
    if c.call(super::round::fighters_both, 0xFFB4_9690) {
        return;
    }
    c.a[0] = c.movi(0xFFFD_0000);
    super::pstk_call(c, 0xFFB4_96C0, 0xFFB4_FBA0);  // piece_fall_yvel
}

pub fn sektor_fat_fx_piece_d(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_B950, 1);
    if c.cc(Cc::Mi) {
        return sektor_fat_fx_piece_9810(c);
    }
    c.a[0] = c.movi(0xFFFE_0000);
    super::pstk_call(c, 0xFFB4_97A0, 0xFFB4_FBA0);  // piece_fall_yvel
}

fn sektor_fat_fx_piece_9810(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFB4_9840) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// object of FFB491D0[A0] (its first image), z 52h, inserted
pub fn sektor_fx_obj(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB4_91D0);
    c.a[9] = c.ld(c.a[0], 1);
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFFB4_98F0) {
        return;
    }
    c.a[0] = c.movi(0x52);
    c.st_(c.a[8] + 0xC0, 1, c.a[0]);
    super::jump_ptr(c, 0xFF9B_6660);  // obj_insert_a8
}

/// yvel = A0, then piece_fall
pub fn piece_fall_yvel(c: &mut Ctx) {
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    super::jump_ptr(c, 0xFFB4_FBC0);  // piece_fall
}

/// slides (obj_move_set Dh, random speed 4.0..8.0), stop, die
pub fn piece_land_slide(c: &mut Ctx) {
    if c.call(super::sound::sound_pick_3c, 0xFFB5_0C60) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movi(0x0004_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB5_0CF0) {  // random_range
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0xD);
    c.a[2] = c.movi(0x4000);
    c.a[3] = c.movk(0x2);
    super::pstk_call(c, 0xFFB5_0D60, 0xFFB5_1040);  // obj_move_set
}

pub fn piece_land_slide_b(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFB5_0E00) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// a flying piece object (FFB543C0 script) at the source (A8 then A11) + A10 offset (y:x),
pub fn piece_proc(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[9] = c.movi(0xFFB5_43C0);
    if c.call(super::create::proc_obj_create, 0xFFB5_41A0) {
        return;
    }
    c.a[2] = c.ld(c.a[11] + 0x90, 0);
    c.a[3] = c.ld(c.a[11] + 0xB0, 0);
    c.a[0] = c.mov(c.a[10]);
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.zext(c.a[0], 0);
    c.a[1] = c.srl(c.a[1], 0x10);
    c.a[2] = c.add(c.a[2], c.a[0]);
    c.a[3] = c.add(c.a[3], c.a[1]);
    c.st_(c.a[8] + 0x90, 0, c.a[2]);
    c.st_(c.a[8] + 0xB0, 0, c.a[3]);
    c.a[0] = c.movi(0x64);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFB5_42F0) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFB5_4300, 0xFF9B_B540);  // anim_play
}

pub fn piece_proc_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFB5_43B0) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// the same with block FFB63240
pub fn text_style_b(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.movi(0xFFB6_3240);
    if c.call(super::text::text_block_load, 0xFFB6_2EC0) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
    super::jump_ptr(c, 0xFFB6_C200);  // text_print
}

/// text block FFB63310, text_print
pub fn bracket_text(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.movi(0xFFB6_3310);
    if c.call(super::text::text_block_load, 0xFFB6_2F90) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
    super::jump_ptr(c, 0xFFB6_C200);  // text_print
}

/// C when A0 (match wins) beats some entry's wins (streak_initials_check)
pub fn streak_qualifies(c: &mut Ctx) {
    c.a[14] = c.mov(c.a[0]);
    if c.call(super::cmos::cmos_page_c0, 0xFFB6_A7E0) {
        return;
    }
    c.a[7] = c.movi(0x0140_C000);
    streak_qualifies_a810(c);
}

fn streak_qualifies_a810(c: &mut Ctx) {
    loop {
        if super::call_ptr(c, 0xFFB6_AD40, 0xFFB6_A840) {  // streak_entry_read
            return;
        }
        c.cmp(c.a[3], c.a[14]);
        if c.cc(Cc::Lo) {
            return streak_qualifies_a900(c);
        }
        c.a[7] = c.add(c.a[7], 0x90);
        c.cmp(c.a[7], 0x0140_C870);
        if c.cc(Cc::Ne) {
            continue;
        }
        if c.call(super::cmos::cmos_page_0_ret, 0xFFB6_A8E0) {
            return;
        }
        c.setc(false);
        return;
    }
}

fn streak_qualifies_a900(c: &mut Ctx) {
    if c.call(super::cmos::cmos_page_0_ret, 0xFFB6_A920) {
        return;
    }
    c.setc(true);
}

/// object flags 8008h, A14 = 30000h, FFB6C980
pub fn text_draw_30000(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.movi(0x0003_0000);
    super::jump_ptr(c, 0xFFB6_C980);
}

/// the same with adjustment 0Ch
pub fn credits_take_continue(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 8]);
    if c.call(super::misc::credits_get_checked, 0xFFB9_8DA0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0xC);
    if c.call(super::cmos::adj_get, 0xFFB9_8E00) {
        return;
    }
    c.a[14] = c.ld(0x010B_A8E0, 0);
    c.a[14] = c.add(c.a[14], c.a[0]);
    c.st_(0x010B_A8E0, 0, c.a[14]);
    if c.call(super::misc::credits_set, 0xFFB9_8E90) {
        return;
    }
    if c.call(super::coin::credits_text, 0xFFB9_8EB0) {
        return;
    }
    if c.call(super::cmos::credits_take_nop, 0xFFB9_8EE0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.a[2] = c.clr();
    c.a[1] = c.ld(0x0106_09A0, 0);
    if c.cc(Cc::Eq) {
        return credits_take_continue_8f60(c);
    }
    c.a[2] = c.add(c.a[2], 0x1);
    credits_take_continue_8f60(c);
}

fn credits_take_continue_8f60(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_1550, 0);
    if c.cc(Cc::Eq) {
        return credits_take_continue_8fb0(c);
    }
    c.a[2] = c.add(c.a[2], 0x1);
    credits_take_continue_8fb0(c);
}

fn credits_take_continue_8fb0(c: &mut Ctx) {
    c.cmp(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return credits_take_continue_9000(c);
    }
    c.a[0] = c.movi(0x21);
    credits_take_continue_9000(c);
}

fn credits_take_continue_9000(c: &mut Ctx) {
    if c.call(super::stats::cmos_stat_inc, 0xFFB9_9030) {
        return;
    }
    c.mmfm_sp(&[0, 1, 8]);
}

/// move_fatality_a entry; input U U F D +D+BL+RN
pub fn smoke_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_4950, 0xFFA2_74C0);  // fatality_begin
}

pub fn smoke_fatality_a_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_49C0, 0xFFAB_17D0);  // alt_anim0_rate4
}

pub fn smoke_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x14);
    smoke_fatality_a_4a40(c);
}

fn smoke_fatality_a_4a40(c: &mut Ctx) {
    c.st_(c.a[13] + 0x1D0, 0, c.a[0]);
    c.mmtm_sp(&[8, 9, 11]);
    c.a[9] = c.movk(0x4);
    if c.call(super::obj::char_anim_alt, 0xFFA0_4AC0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if c.call(super::spear::attached_obj_create, 0xFFA0_4B00) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objlist::obj_insert, 0xFFA0_4B40) {
        return;
    }
    c.a[5] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_97E0, 0xFFA0_4B80) {  // z_set_51_a5
        return;
    }
    c.a[5] = c.mov(c.a[10]);
    c.a[0] = c.movi(0x0);
    c.a[1] = c.movi(0x28);
    if c.call(super::spear::obj_nudge_a5, 0xFFA0_4C00) {
        return;
    }
    c.mmfm_sp(&[8, 9, 11]);
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFFA0_59C0);
    if c.call(super::process::process_create, 0xFFA0_4CA0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFA0_4CF0) {
        return;
    }
    smoke_fatality_a_d(c);
}

pub fn smoke_fatality_a_d(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x1D0, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return smoke_fatality_a_4a40(c);
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA0_4D80) {
        return;
    }
    smoke_fatality_a_e(c);
}

pub fn smoke_fatality_a_e(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_4D80, 0xFFAB_18B0);  // alt_anim0_play4
}

pub fn smoke_fatality_a_f(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFA0_4E20) {  // opp_set_idle
        return;
    }
    c.a[0] = c.movi(0x11);
    c.st_(0x0106_0960, 0, c.a[0]);
    c.a[10] = c.movk(0x1E);
    super::pstk_call(c, 0xFFA0_4E80, 0xFF96_BC30);  // screen_fade_out
}

pub fn smoke_fatality_a_g(c: &mut Ctx) {
    if c.call(screen_reset_flow, 0xFFA0_4F10) {
        return;
    }
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0x8005);
    if c.call(super::process::process_find, 0xFFA0_4F90) {
        return;
    }
    c.a[1] = c.ld(c.a[0] + 0x20, 0);
    c.a[1] = c.and(c.a[1], 0xFFFF_7FFF);
    c.st_(c.a[0] + 0x20, 0, c.a[1]);
    if c.call(world_blank, 0xFFA0_5030) {
        return;
    }
    c.a[10] = c.movi(0x46);
    smoke_fatality_a_5050(c);
}

fn smoke_fatality_a_5050(c: &mut Ctx) {
    loop {
        c.a[0] = c.movi(0xE0E);
        c.a[3] = c.movi(0x0002_0002);
        if c.call(super::create::box_obj_create, 0xFFA0_50D0) {
            return;
        }
        c.a[0] = c.movi(0x190);
        if super::call_ptr(c, 0xFF96_A630, 0xFFA0_5120) {  // random
            return;
        }
        c.st_(c.a[8] + 0x90, 0, c.a[0]);
        c.a[0] = c.movi(0x100);
        if super::call_ptr(c, 0xFF96_A630, 0xFFA0_5190) {  // random
            return;
        }
        c.st_(c.a[8] + 0xB0, 0, c.a[0]);
        if c.call(super::objlist::obj_insert_a8, 0xFFA0_51E0) {
            return;
        }
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            continue;
        }
        c.a[9] = c.movi(0xFF8B_5120);
        if c.call(super::create::proc_obj_create, 0xFFA0_5250) {
            return;
        }
        if c.call(super::obj::flags_set_1, 0xFFA0_5280) {
            return;
        }
        c.a[4] = c.movi(0x0080_00C5);
        if c.call(super::obj::obj_set_xy, 0xFFA0_52E0) {
            return;
        }
        c.a[0] = c.movi(0x64);
        c.st_(c.a[8] + 0xD0, 0, c.a[0]);
        if c.call(super::objlist::obj_insert_a8, 0xFFA0_5350) {
            return;
        }
        c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
        c.st_(c.a[12], 1, c.a[9]);
        c.a[10] = c.movk(0xA);
        return super::pstk_call(c, 0xFFA0_5370, 0xFF96_C630);  // fade_in_screen
    }
}

pub fn smoke_fatality_a_h(c: &mut Ctx) {
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x87);
    if c.call(super::sound::sound_call, 0xFFA0_5450) {
        return;
    }
    c.a[0] = c.movk(0x4);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x8);
    super::pstk_call(c, 0xFFA0_5480, 0xFF9B_87F0);  // obj_shake
}

pub fn smoke_fatality_a_i(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA0_5500, 0xFF9B_B540);  // anim_play
}

pub fn smoke_fatality_a_j(c: &mut Ctx) {
    c.a[0] = c.movi(0x0);
    if c.call(super::sound::sound_call, 0xFFA0_55C0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::sound::sound_call, 0xFFA0_5610) {
        return;
    }
    super::pstk_call(c, 0xFFA0_5610, 0xFFB5_3D80);  // screen_flash
}

pub fn smoke_fatality_a_k(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_5680, 0xFFB5_3D80);  // screen_flash
}

pub fn smoke_fatality_a_l(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA0_5730) {
        return;
    }
    c.a[11] = c.movi(0x0008_0010);
    if c.call(super::attack::shake_screen, 0xFFA0_5790) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA0_57E0) {
        return;
    }
    smoke_fatality_a_m(c);
}

pub fn smoke_fatality_a_m(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_5800) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// move_fatality_a entry; input B F D +BL
pub fn reptile_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_ED90, 0xFFA2_74C0);  // fatality_begin
}

pub fn reptile_fatality_a_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_EE00, 0xFFA0_0A00);  // reptile_fat_anim
}

pub fn reptile_fatality_a_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_EE70, 0xFF9F_F760);  // reptile_fat_obj_play
}

pub fn reptile_fatality_a_d(c: &mut Ctx) {
    c.a[9] = c.movi(0xE);
    if super::call_ptr(c, 0xFFA0_0020, 0xFF9F_EF20) {  // reptile_fat_obj
        return;
    }
    c.a[0] = c.movi(0x100);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.a[0] = c.movi(0xFFFF_FFE9);
    c.a[1] = c.movi(0x0);
    if c.call(super::obj::obj_nudge, 0xFF9F_EFD0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFF9F_F000) {
        return;
    }
    c.st_(c.a[13] + 0x270, 1, c.a[8]);
    c.a[0] = c.movk(0x1);
    super::pstk_call(c, 0xFF9F_F030, 0xFF9B_BDE0);  // anim_play_b
}

pub fn reptile_fatality_a_e(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFF9F_F0D0) {
        return;
    }
    c.a[7] = c.movi(0xFFA0_0230);
    if c.call(super::throw::opp_set_entry, 0xFF9F_F130) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFF9F_F180) {
        return;
    }
    reptile_fatality_a_f(c);
}

pub fn reptile_fatality_a_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x25);
    if c.call(super::sound::sound_call, 0xFF9F_F1D0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[10] = c.ld(c.a[0] + 0x230, 1);
    super::pstk_call(c, 0xFF9F_F210, 0xFF9F_F850);  // reptile_fat_a_body
}

pub fn reptile_fatality_a_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF9F_F2D0) {
        return;
    }
    reptile_fatality_a_h(c);
}

pub fn reptile_fatality_a_h(c: &mut Ctx) {
    c.a[9] = c.movi(0xF);
    super::pstk_call(c, 0xFF9F_F2F0, 0xFF9F_F480);  // reptile_fat_a_start
}

pub fn reptile_fatality_a_i(c: &mut Ctx) {
    c.a[9] = c.movi(0x10);
    super::pstk_call(c, 0xFF9F_F380, 0xFF9F_F480);  // reptile_fat_a_start
}

pub fn reptile_fatality_a_j(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFF9F_F440) {
        return;
    }
    reptile_fatality_a_k(c);
}

pub fn reptile_fatality_a_k(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFF9F_F460) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

/// move_fatality_a entry
pub fn mileena_fatality_a(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_BF40, 0xFFA2_74C0);  // fatality_begin
}

pub fn mileena_fatality_a_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x16);
    if c.call(super::obj::char_anim_alt, 0xFF9F_C000) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[0] = c.movi(0x0002_0024);
    super::pstk_call(c, 0xFF9F_C040, 0xFF9B_B840);  // anim_play_n
}

pub fn mileena_fatality_a_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFF9F_C100) {
        return;
    }
    mileena_fatality_a_d(c);
}

pub fn mileena_fatality_a_d(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[10]);
    c.a[7] = c.movi(0xFF9F_CD20);
    if c.call(super::throw::opp_set_entry, 0xFF9F_C170) {
        return;
    }
    c.mmfm_sp(&[10]);
    c.a[9] = c.mov(c.a[10]);
    if c.call(super::obj::anim_skip_segment, 0xFF9F_C1D0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFF9F_C1E0, 0xFF9B_B540);  // anim_play
}

pub fn mileena_fatality_a_e(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFF9F_C560);
    if c.call(super::process::process_create, 0xFF9F_C2D0) {
        return;
    }
    let src = c.a[13] + 0x140;
    let dst = c.a[0] + 0x60;
    c.mvm(src, dst, 1);
    c.a[0] = c.movi(0x0004_0015);
    super::pstk_call(c, 0xFF9F_C330, 0xFF9B_B840);  // anim_play_n
}

pub fn mileena_fatality_a_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFF9F_C3F0) {
        return;
    }
    mileena_fatality_a_g(c);
}

pub fn mileena_fatality_a_g(c: &mut Ctx) {
    c.a[9] = c.movk(0x6);
    if c.call(super::obj::char_anim_alt_skip, 0xFF9F_C430) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x80);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFF9F_C460, 0xFF9B_B540);  // anim_play
}

pub fn mileena_fatality_a_h(c: &mut Ctx) {
    c.a[0] = c.movi(0x50);
    if c.call(super::process::process_sleep, 0xFF9F_C520) {
        return;
    }
    mileena_fatality_a_i(c);
}

pub fn mileena_fatality_a_i(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFF9F_C540) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// move_fatality_b entry; input RN RN BL BL LK +LK
pub fn kitana_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA0_2C80, 0xFFA2_74C0);  // fatality_begin
}

pub fn kitana_fatality_b_b(c: &mut Ctx) {
    if c.call(super::obj::push_off_500, 0xFFA0_2D20) {
        return;
    }
    c.a[9] = c.movi(0x0006_0006);
    super::pstk_call(c, 0xFFA0_2D50, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn kitana_fatality_b_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x60);
    if c.call(super::sound::sound_call, 0xFFA0_2E10) {
        return;
    }
    c.a[0] = c.movi(0xFFB0_4340);
    if c.call(super::misc::call_as_opponent, 0xFFA0_2E70) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.movi(0x0007_0025);
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    c.cmp(c.a[0], 0x7);
    if c.cc(Cc::Eq) {
        return kitana_fatality_b_2fa0(c);
    }
    c.cmp(c.a[0], 0x8);
    if c.cc(Cc::Eq) {
        return kitana_fatality_b_2fa0(c);
    }
    c.cmp(c.a[0], 0xE);
    if c.cc(Cc::Eq) {
        return kitana_fatality_b_2fa0(c);
    }
    c.a[9] = c.movi(0x25);
    kitana_fatality_b_2fa0(c);
}

fn kitana_fatality_b_2fa0(c: &mut Ctx) {
    if c.call(super::fighter::opp_char_anim_at, 0xFFA0_2FD0) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[7] = c.movi(0xFF9B_8550);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_3040) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA0_3090) {
        return;
    }
    kitana_fatality_b_d(c);
}

pub fn kitana_fatality_b_d(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.movk(0x7);
    if c.call(super::obj::char_anim_alt, 0xFFA0_30E0) {
        return;
    }
    c.a[7] = c.movi(0xFFA0_3280);
    if c.call(super::moves::opp_set_entry_stub, 0xFFA0_3130) {
        return;
    }
    c.st_(c.a[0] + 0x60, 1, c.a[9]);
    c.mmfm_sp(&[9]);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA0_3180, 0xFF9B_B540);  // anim_play
}

pub fn kitana_fatality_b_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x50);
    if c.call(super::process::process_sleep, 0xFFA0_3240) {
        return;
    }
    kitana_fatality_b_f(c);
}

pub fn kitana_fatality_b_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFFA0_3260) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// move_fatality_b entry; input D D U +HK
pub fn scorpion_fatality_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_D2E0, 0xFFA2_74C0);  // fatality_begin
}

pub fn scorpion_fatality_b_b(c: &mut Ctx) {
    c.a[0] = c.movk(0xA);
    if c.call(super::sound::char_sound, 0xFF9F_D390) {
        return;
    }
    c.a[11] = c.mov(c.a[8]);
    super::pstk_call(c, 0xFF9F_D3A0, 0xFFA0_05E0);  // scorpion_fat_b_anim
}

pub fn scorpion_fatality_b_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFF9F_E2D0);
    if c.call(super::throw::opp_set_entry, 0xFF9F_D470) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFF9F_D4C0) {
        return;
    }
    scorpion_fatality_b_d(c);
}

pub fn scorpion_fatality_b_d(c: &mut Ctx) {
    c.a[9] = c.movi(0xE);
    if c.call(super::obj::char_anim_alt, 0xFF9F_D510) {
        return;
    }
    if c.call(super::misc::anim_last_frame, 0xFF9F_D540) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFF9F_D570) {
        return;
    }
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.ld(c.a[13] + 0x250, 1);
    c.a[9] = c.add(c.a[9], 0x60);
    if c.call(super::objfx::anim_step_b, 0xFF9F_D600) {
        return;
    }
    c.a[0] = c.movi(0x12);
    c.a[1] = c.movi(0x1A);
    if c.call(super::obj::obj_nudge, 0xFF9F_D670) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFF9F_D850);
    if c.call(super::process::process_create, 0xFF9F_D710) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::process::process_sleep, 0xFF9F_D760) {
        return;
    }
    scorpion_fatality_b_e(c);
}

pub fn scorpion_fatality_b_e(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA1_D150);
    if c.call(super::moves::opp_set_entry_stub, 0xFF9F_D7B0) {
        return;
    }
    c.a[0] = c.movi(0x60);
    if c.call(super::process::process_sleep, 0xFF9F_D800) {
        return;
    }
    scorpion_fatality_b_f(c);
}

pub fn scorpion_fatality_b_f(c: &mut Ctx) {
    if c.call(super::misc::finisher_end, 0xFF9F_D830) {
        return;
    }
    super::jump_ptr(c, 0xFFA2_7EE0);
}

pub fn liukang_animality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA3_ED20, 0xFFA3_1B00) {  // sound_3A
        return;
    }
    c.a[0] = c.movi(0x92);
    if c.call(super::sound::sound_call, 0xFFA3_1B50) {
        return;
    }
    c.a[9] = c.movi(0xFFA3_CB10);
    c.a[10] = c.movk(0x12);
    if super::call_ptr(c, 0xFFA3_EA40, 0xFFA3_1BB0) {  // animality_morph
        return;
    }
    liukang_animality_b(c);
}

pub fn liukang_animality_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_1C00) {
        return;
    }
    liukang_animality_c(c);
}

pub fn liukang_animality_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA3_1C10, 0xFF9B_B540);  // anim_play
}

pub fn liukang_animality_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA3_5BB0);
    if c.call(super::throw::opp_set_entry, 0xFFA3_1CE0) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFA3_1D40) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA3_1D90) {
        return;
    }
    liukang_animality_e(c);
}

pub fn liukang_animality_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFA3_1DA0, 0xFF9B_B540);  // anim_play
}

pub fn liukang_animality_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA3_1E60) {
        return;
    }
    liukang_animality_g(c);
}

pub fn liukang_animality_g(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA3_CB10);
    super::jump_ptr(c, 0xFFA3_E9B0);
}

/// anim_step_b, keeping x on the flip side (FF9FF850)
pub fn fat_anim_step_follow(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    if c.call(super::objfx::anim_step_b, 0xFF9F_FDE0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Ne) {
        return fat_anim_step_follow_fe70(c);
    }
    c.a[1] = c.ld(c.a[8] + 0x120, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    fat_anim_step_follow_fe70(c);
}

fn fat_anim_step_follow_fe70(c: &mut Ctx) {
    c.a[3] = c.ld(c.a[10] + 0x120, 0);
    c.a[3] = c.srl(c.a[3], 0x1);
    c.a[0] = c.sub(c.a[0], c.a[3]);
    c.st_(c.a[10] + 0x90, 0, c.a[0]);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(c.a[8] + 0x130, 0);
    c.a[1] = c.srl(c.a[1], 0x1);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[3] = c.ld(c.a[10] + 0x130, 0);
    c.a[3] = c.srl(c.a[3], 0x1);
    c.a[0] = c.sub(c.a[0], c.a[3]);
    c.st_(c.a[10] + 0xB0, 0, c.a[0]);
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFF9F_FFF0) {
        return;
    }
    fat_anim_step_follow_b(c);
}

pub fn fat_anim_step_follow_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA0_0010);
}

/// every animality: (not in attract) 20h frames, palette_temp, anim_step, 10h frames, sound 27h, ...
pub fn animality_morph(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return animality_morph_b(c);
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFA3_EB10) {
        return;
    }
    animality_morph_b(c);
}

pub fn animality_morph_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 1);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[0] = c.ld(c.a[0] + 0x70, 1);
    if c.call(super::animcmd::palette_temp, 0xFFA3_EB80) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA3_EBB0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFA3_EC00) {
        return;
    }
    animality_morph_c(c);
}

pub fn animality_morph_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x27);
    if c.call(super::sound::sound_call, 0xFFA3_EC50) {
        return;
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFA3_EC60, 0xFF9B_B540);  // anim_play
}

pub fn animality_morph_d(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::process::process_sleep, 0xFFA3_ED10) {
        return;
    }
    animality_morph_e(c);
}

pub fn animality_morph_e(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

/// palette for an extra finisher object from fighter A10: Jax / Kung Lao against themselves
pub fn finisher_obj_palette(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[10] + 0x1F0, 0);
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Ne) {
        return finisher_obj_palette_1f00(c);
    }
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[1] + 0x1F0, 0);
    c.cmp(c.a[1], 0x2);
    if c.cc(Cc::Ne) {
        return;
    }
    c.a[0] = c.ld(c.a[10] + 0x1C0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[0] = c.movi(0xFFA1_4010);
    if c.call(super::objfx::obj_set_palette, 0xFFA1_1EF0) {
        return;
    }
}

fn finisher_obj_palette_1f00(c: &mut Ctx) {
    c.cmp(c.a[0], 0x9);
    if c.cc(Cc::Ne) {
        return finisher_obj_palette_2060(c);
    }
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[1] + 0x1F0, 0);
    c.cmp(c.a[1], 0x9);
    if c.cc(Cc::Ne) {
        return;
    }
    c.a[0] = c.ld(c.a[10] + 0x1C0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[0] = c.movi(0xFFA1_4C10);
    if c.call(super::objfx::obj_set_palette, 0xFFA1_2050) {
        return;
    }
}

fn finisher_obj_palette_2060(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFA1_21B0);
    c.a[0] = c.ld(c.a[10] + 0x1F0, 0);
    if c.call(finisher_pal_lookup, 0xFFA1_20D0) {
        return;
    }
}

/// finisher_begin(1) (not in attract), then the per-character code
pub fn fatality_begin(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[1], 0x1);
    if c.cc(Cc::Eq) {
        return fatality_begin_7620(c);
    }
    c.a[1] = c.movi(0x1);
    if c.call(finisher_begin, 0xFFA2_7560) {
        return;
    }
    c.a[9] = c.clr();
    if c.call(super::fighter::char_anim_at, 0xFFA2_75A0) {
        return;
    }
    c.a[0] = c.movi(0x14);
    if c.call(super::process::process_sleep, 0xFFA2_75F0) {
        return;
    }
    fatality_begin_b(c);
}

pub fn fatality_begin_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA2_7610);
}

fn fatality_begin_7620(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_F350, 0, c.a[0]);
    super::jump_ptr(c, 0xFF9F_FBA0);
}

/// action of every kind 4/5 move
pub fn move_animality(c: &mut Ctx) {
    c.a[14] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[14], 0x1);
    if c.cc(Cc::Ne) {
        return move_animality_c980(c);
    }
    c.a[0] = c.clr();
    c.st_(0x0105_F350, 0, c.a[0]);
    move_animality_c9f0(c);
}

fn move_animality_c980(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_C980, 0xFFA2_CA80);  // animality_begin
}

fn move_animality_c9f0(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFFA2_CA20) {
        return;
    }
    c.a[0] = c.movi(0xFFA2_CB50);
    super::jump_ptr(c, 0xFF9B_3F20);  // char_jump
}

/// proc +230h counts to 2, then the script restarts at FF908B50
pub fn ascr_loop_twice(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.add(c.a[0], 0x1);
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Lo) {
        return ascr_loop_twice_8c90(c);
    }
    c.a[9] = c.movi(0xFF90_8B50);
    c.a[0] = c.clr();
    ascr_loop_twice_8c90(c);
}

fn ascr_loop_twice_8c90(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[0]);
}

/// char_anim_at 48h, face_opponent, sound_group_9
pub fn fat_anim_48(c: &mut Ctx) {
    c.a[9] = c.movi(0x48);
    if c.call(super::fighter::char_anim_at, 0xFF9F_E430) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFF9F_E460) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFF9F_E480) {
        return;
    }
}

/// the attached object (A13 +190h) nudged (28h, -28h)
pub fn ascr_nudge_28_d8(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x190, 1);
    c.a[0] = c.movi(0x28);
    c.a[1] = c.movi(0xFFFF_FFD8);
    super::jump_ptr(c, 0xFF9B_96E0);
}

/// ascr step: A13 +270h = 0, anim_rate 6
pub fn ascr_rate_6(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x270, 0, c.a[0]);
    c.a[0] = c.movk(0x6);
    c.st_(c.a[13] + 0x1D0, 0, c.a[0]);
}

pub fn friendship_none(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    if c.call(super::process::process_sleep, 0xFFA4_1900) {
        return;
    }
    if c.call(super::misc::finisher_end, 0xFFA4_1930) {
        return;
    }
    super::jump_ptr(c, 0xFFA4_E350);
}

/// actions of most kind 2 moves
pub fn move_fatality_a(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFF9F_8670) {
        return;
    }
    c.a[0] = c.movi(0xFF9F_8760);
    super::jump_ptr(c, 0xFF9B_3F20);  // char_jump
}

pub fn move_fatality_b(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFF9F_8700) {
        return;
    }
    c.a[0] = c.movi(0xFF9F_8A60);
    super::jump_ptr(c, 0xFF9B_3F20);  // char_jump
}

/// 40h frames, then on (FFA3ED70)
pub fn animality_none(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFA2_CEA0) {
        return;
    }
    super::jump_ptr(c, 0xFFA3_ED70);
}

/// char_sound
pub fn ascr_char_sound(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    super::jump_ptr(c, 0xFFB5_A5F0);  // char_sound
}

/// RETS
pub fn ascr_nop(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
}

/// RETS
pub fn ascr_nop_2(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[13] + 0x190, 1);
}
