//! Start-up and video set-up: RAM / VRAM clears, the blitter's register
//! file, video_reset's lists, the sound board's reset pulse, the blit
//! queue and the picture decoder's tables.

use crate::ctx::{Cc, Ctx, ST_N};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF81_C9D0, ram_clear),
    f!(0xFFB9_EC00, diag_ram_clear),
    f!(0xFF96_AEB0, vram_clear),
    f!(0xFF96_AC70, vram_clear_all),
    f!(0xFF80_6130, video_reset_b),
    f!(0xFF80_67B0, blit_regs_init),
    f!(0xFF81_D030, io_init),
    f!(0xFF96_ABF0, blit_wait_idle),
    f!(0xFFB5_A350, sound_reset_pulse),
    f!(0xFFB5_A110, sound_send),
    f!(0xFFB5_A2B0, sound_wait_ready),
    f!(0xFF80_80F0, blit_queue_add_a14),
    f!(0xFF80_8140, blit_queue_add_body),
    f!(0xFF80_82B0, blit_queue_add),
    f!(0xFF80_82E0, blit_queue_add_jr),
    f!(0xFF9A_36F0, dma_cmd_push),
    f!(0xFF96_2A80, dl_b8_set),
    f!(0xFF80_25E0, bitmap_tables),
    f!(0xFF80_2640, lz_window),
    f!(0xFF96_BA90, bitmap_header),
    f!(0xFF96_B9D0, bitmap_palette),
    f!(0xFF80_1000, video_init_regs),
    f!(0xFF81_78E0, reset),
    f!(0xFF81_7C00, warm_start),
    f!(0xFF81_7EC0, warm_start_b),
    f!(0xFF81_8170, warm_start_c),
    f!(0xFF81_8890, warm_start_d),
    f!(0xFF81_88C0, warm_start_e),
    f!(0xFFBB_EA30, pic_reset_handshake),
    f!(0xFFBA_5290, diag_video_init),
    f!(0xFFBA_5BB0, diag_video_init_b),
    f!(0xFFBA_5DD0, diag_video_init_c),
    f!(0xFFBA_2110, powerup_test_dip),
    f!(0xFF81_D650, video_regs_init),
    f!(0xFFB9_EE00, diag_boot_screen),
    f!(0xFFB9_EF50, diag_boot_screen_b),
    f!(0xFFB9_EF90, diag_boot_screen_c),
    f!(0xFFB9_F000, diag_boot_screen_d),
    f!(0xFFB9_F0A0, diag_boot_screen_e),
    f!(0xFFB9_F130, diag_boot_screen_f),
    f!(0xFFB9_F1D0, diag_boot_screen_g),
    f!(0xFFB9_F590, diag_boot_screen_h),
    f!(0xFFB9_F630, diag_boot_screen_i),
    f!(0xFFB9_F950, diag_boot_screen_j),
    f!(0xFFB9_F9F0, diag_boot_screen_k),
    f!(0xFFB9_FA60, diag_boot_screen_l),
    f!(0xFFB9_FB00, diag_boot_screen_m),
    f!(0xFFB9_FC30, diag_boot_screen_n),
    f!(0xFFB9_FCD0, diag_boot_screen_o),
    f!(0xFFBA_0330, diag_boot_screen_p),
    f!(0xFFBA_03D0, diag_boot_screen_q),
    f!(0xFFBA_0440, diag_boot_screen_r),
    f!(0xFFBA_04E0, diag_boot_screen_s),
    f!(0xFFBA_0560, diag_boot_screen_t),
    f!(0xFFBA_0600, diag_boot_screen_u),
    f!(0xFFBA_0680, diag_boot_screen_v),
    f!(0xFFBA_0720, diag_boot_screen_w),
    f!(0xFFBA_0820, diag_boot_screen_x),
    f!(0xFFBA_08C0, diag_boot_screen_y),
    f!(0xFFBA_0960, diag_boot_screen_z),
    f!(0xFFBA_0A00, diag_boot_screen_at_0a00),
    f!(0xFFBA_0AF0, diag_boot_screen_at_0af0),
    f!(0xFFBA_0B90, diag_boot_screen_at_0b90),
    f!(0xFFBA_0C60, diag_boot_screen_at_0c60),
    f!(0xFFBA_0D00, diag_boot_screen_at_0d00),
    f!(0xFFB9_DE20, diag_text),
    f!(0xFFBB_EF00, pic_read_serial),
    f!(0xFFBB_F450, pic_read_serial_b),
    f!(0xFFBB_F6E0, pic_read_serial_c),
    f!(0xFFBB_FAB0, pic_read_serial_d),
    f!(0xFFBB_FF60, pic_read_serial_e),
    f!(0xFFBC_0080, pic_read_serial_f),
    f!(0xFFB9_F0C0, diag_boot_screen_rf0c0_b),
    f!(0xFF81_CA90, reset_hw_init),
    f!(0xFF96_AD80, gsp_regs_init),
    f!(0xFF80_6050, video_reset),
    f!(0xFF81_CEE0, sound_board_init),
    f!(0xFF9B_D800, obj_right_x_rd800_b),
    f!(0xFF9B_D820, obj_right_x_rd800_c),
    f!(0xFF9B_D8F0, obj_right_x_rd800_d),
    f!(0xFF9B_D980, obj_right_x_rd800_e),
    f!(0xFF9B_D9F0, obj_right_x_rd800_f),
    f!(0xFF9B_DA90, obj_right_x_rd800_g),
    f!(0xFF9B_DB00, obj_right_x_rd800_h),
    f!(0xFF9B_DB70, obj_right_x_rd800_i),
    f!(0xFF9B_DBE0, obj_right_x_rd800_j),
    f!(0xFF9B_DC60, obj_right_x_rd800_k),
    f!(0xFF9B_DCE0, obj_right_x_rd800_l),
    f!(0xFF9B_DD50, obj_right_x_rd800_m),
    f!(0xFF9B_DDC0, obj_right_x_rd800_n),
    f!(0xFF9B_DE40, obj_right_x_rd800_o),
    f!(0xFF9B_DEC0, obj_right_x_rd800_p),
    f!(0xFF9C_2120, display_restart_effc),
    f!(0xFF9B_2150, display_start_effc),
    f!(0xFF9B_2190, display_start_fffc),
    f!(0xFF9B_21C0, display_start_fffc_b),
    f!(0xFFB6_C980, text_draw_18001_rc980_b),
    f!(0xFFB6_C9B0, text_draw_18001_rc980_c),
    f!(0xFFB6_CBE0, text_draw_18001_rc980_d),
    f!(0xFFB5_8750, sound_call_r9290_b),
    f!(0xFFB5_9290, sound_call_r9290_c),
    f!(0xFF9B_FBE0, attract_presents_rfbe0_b),
    f!(0xFF96_B1F0, bitmap_show),
    f!(0xFF96_B930, bitmap_show_b),
    f!(0xFF80_2710, bitmap_decode),
    f!(0xFF80_29A0, bitmap_decode_b),
    f!(0xFF80_2A50, bitmap_decode_c),
    f!(0xFF80_2B00, bitmap_decode_d),
    f!(0xFF80_3770, blit_wait),
    f!(0xFF96_B8E0, bitmap_show_rb8e0_b),
    f!(0xFF9C_0090, midway_presents_r0180_b),
    f!(0xFF9C_0180, midway_presents_r0180_c),
    f!(0xFF96_2A90, dl_b8_set_r2a90_b),
    f!(0xFFAC_43D0, kano_df_hplk_r43d0_b),
    f!(0xFFB5_A2A0, sound_send_ra2a0_b),
    f!(0xFFAE_AD00, react_blood_fly_back_rad00_b),
    f!(0xFFB1_2540, blood_drop_fall_r2540_b),
    f!(0xFF96_2390, floor_hook_std_r2390_b),
    f!(0xFFB0_1B10, p1_fighter_create_r1b10_b),
    f!(0xFFB0_0D50, fighters_create_r0d50_b),
    f!(0xFFB0_2640, p2_fighter_obj_r2640_b),
    f!(0xFFB0_1E60, p2_fighter_create_r1e60_b),
    f!(0xFFB0_0D70, fighters_create_r0d70_b),
    f!(0xFF9B_E710, demo_play_re710_b),
    f!(0xFF9F_D390, scorpion_fatality_b_rd390_b),
    f!(0xFF9F_E480, fat_anim_48_re480_b),
    f!(0xFF9F_E2F0, scorpion_fat_b_victim_re2f0_b),
    f!(0xFF9B_BDD0, anim_tick_rbdd0_b),
    f!(0xFFAC_02A0, stryker_bf_hp_r02a0_b),
    f!(0xFFAD_7FC0, react_stryker_bf_hp_r7fc0_b),
    f!(0xFFAC_05E0, stryker_bf_hp_r05e0_b),
    f!(0xFFAD_8150, react_stryker_bf_hp_r8150_b),
    f!(0xFFAD_8190, react_stryker_bf_hp_r8190_b),
    f!(0xFFB1_3160, copy_pos_nudge_r3160_b),
    f!(0xFFB2_2A70, cpu_run_to_r2a70_b),
    f!(0xFFB0_0D20, fighters_create_r0d20_b),
    f!(0xFFAB_FD90, ermac_bdb_hk_rfd90_b),
    f!(0xFFAD_7B00, react_anim_20_r7b00_b),
    f!(0xFFAD_79A0, react_ermac_bdb_hk_land_r79a0_b),
    f!(0xFFB2_8CC0, cpu_stance_r8cc0_b),
    f!(0xFFAD_7770, react_ermac_bdb_hk_r7770_b),
    f!(0xFFAD_77B0, react_ermac_bdb_hk_r77b0_b),
    f!(0xFFAF_1130, wait_opp_action_change_r1390_b),
    f!(0xFFAF_1390, wait_opp_action_change_r1390_c),
    f!(0xFFAF_1C00, wait_opp_action_change_r1390_d),
    f!(0xFFB2_7DC0, cpu_turn_r7dc0_b),
    f!(0xFFB2_7F30, cpu_turn_r7dc0_c),
    f!(0xFFB2_7F50, cpu_turn_r7dc0_d),
    f!(0xFFA5_0990, jade_df_lk_r0990_b),
    f!(0xFF95_A100, bridge_piece_proc_ra100_b),
    f!(0xFFAE_A150, react_jade_df_lk_ra150_b),
    f!(0xFFAE_A180, react_jade_df_lk_ra180_b),
    f!(0xFFA6_13D0, char_anim_alt_jmp_r13d0_b),
    f!(0xFFB0_4380, fighter_palette_r4380_b),
    f!(0xFFB0_4500, fighter_alt_palette_r4500_b),
    f!(0xFFB0_45D0, fighter_alt_palette_r4500_c),
    f!(0xFF9C_D4F0, match_input_seq_rd4f0_b),
    f!(0xFF95_9EF0, bridge_piece_drift_r9ef0_b),
    f!(0xFFB2_2B80, cpu_run_to_r2b80_b),
    f!(0xFF95_9CF0, bridge_obj_proc_r9cf0_b),
    f!(0xFF82_22E0, jump_angled_begin_r22e0_b),
    f!(0xFFAC_B290, jump_punch_rb290_b),
    f!(0xFFAC_B510, jump_punch_rb290_c),
    f!(0xFFAC_B2D0, jump_punch_rb2d0_b),
    f!(0xFFAB_EBB0, throw_begin_rebb0_b),
    f!(0xFFAB_7510, kunglao_throw_r7510_b),
    f!(0xFFAB_75D0, kunglao_throw_r75d0_b),
    f!(0xFF9B_C610, anim_step_both_rc610_b),
    f!(0xFF9B_C690, anim_step_both_rc690_b),
    f!(0xFF9B_C580, anim_play_c_rc580_b),
    f!(0xFFAB_D320, throw_victim_land_rd320_b),
    f!(0xFFAB_D350, throw_victim_land_rd350_b),
    f!(0xFFAB_D090, throw_victim_fly_rd090_b),
    f!(0xFFB3_9160, cpu_react_resume_r9160_b),
    f!(0xFFB3_91E0, cpu_react_resume_r9160_c),
    f!(0xFFB3_B0E0, demo_run_punch),
    f!(0xFFB3_B190, demo_run_punch_b),
    f!(0xFF9B_0A60, wait_fight_start_r0a60_b),
    f!(0xFF9F_7340, kombo_loop),
    f!(0xFF9F_7490, kombo_loop_b),
    f!(0xFF9F_7570, kombo_loop_c),
    f!(0xFF9F_7610, kombo_loop_d),
    f!(0xFF9F_7870, kombo_loop_e),
    f!(0xFF9F_79E0, kombo_loop_f),
    f!(0xFF9F_7A40, kombo_loop_g),
    f!(0xFF9F_7A90, kombo_loop_h),
    f!(0xFFAE_8640, react_f_lk_r8640_b),
    f!(0xFFAE_7550, sound_2_shake_r7550_b),
    f!(0xFFAE_6260, react_kombo_12_r6260_b),
    f!(0xFFAE_6330, react_kombo_12_r6330_b),
    f!(0xFFAE_6E40, react_kombo_15_r6e40_b),
    f!(0xFFAE_6F10, react_kombo_15_r6f10_b),
    f!(0xFFB0_0D00, fighters_create_r0d00_b),
    f!(0xFF9F_F0D0, reptile_fatality_a_rf0d0_b),
    f!(0xFFA2_7EB0, opp_set_entry_stub_r7ee0_b),
    f!(0xFFA2_7EE0, opp_set_entry_stub_r7ee0_c),
    f!(0xFFAB_1830, alt_anim0_rate4_r1830_b),
    f!(0xFFA0_5FD0, smoke_fat_a_fall_r5fd0_b),
    f!(0xFFA0_5E20, smoke_fat_a_fall_r5e20_b),
    f!(0xFFAA_9F90, shang_fbb_lk_r9f90_b),
    f!(0xFFAA_AC70, shang_eruption_burst_rac70_b),
    f!(0xFFAD_C9C0, react_shang_fbb_lk_rc9c0_b),
    f!(0xFFAA_AB70, shang_eruption_proj_rab70_b),
    f!(0xFFAC_47A0, sonya_leg_grab_r47a0_b),
    f!(0xFFAC_4B60, sonya_leg_grab_r4b60_b),
    f!(0xFFB5_6790, opp_sound_group_r6790_b),
    f!(0xFFAC_4BA0, sonya_leg_grab_r4ba0_b),
    f!(0xFFAC_4D90, sonya_leg_grab_r4d90_b),
    f!(0xFFAC_5380, sonya_leg_grab_victim_r5380_b),
    f!(0xFFAC_53B0, sonya_leg_grab_victim_r53b0_b),
    f!(0xFF9B_1FC0, display_restart),
    f!(0xFFB6_92C0, streaks_table_draw),
    f!(0xFFB6_9310, streaks_table_draw_b),
    f!(0xFFB6_94A0, streaks_table_draw_r94a0_b),
    f!(0xFFB6_94F0, streaks_table_draw_r94f0_b),
    f!(0xFFB6_9540, streaks_table_draw_r9540_b),
    f!(0xFF80_D640, round_setup_rd640_b),
    f!(0xFF81_1CC0, round_announce_r1cc0_b),
    f!(0xFF81_1B90, round_intro_proc_r1b90_b),
    f!(0xFFB2_2E90, cpu_walk_back_to_r2e90_b),
    f!(0xFFB2_29C0, cpu_walk_to_r29c0_b),
    f!(0xFFAE_9B30, react_low_punch_r9b30_b),
    f!(0xFFB5_9250, sound_call_r9250_b),
    f!(0xFFAC_4030, move_lk_r4030_b),
    f!(0xFFAC_4100, move_lk_r4030_c),
    f!(0xFFAC_4070, move_lk_r4070_b),
    f!(0xFFB3_89C0, cpu_vs_roundhouse_2),
    f!(0xFFB3_8AA0, cpu_vs_roundhouse_2_b),
    f!(0xFFB5_9220, sound_call_r9220_b),
    f!(0xFFAB_9640, ninja_throw_r9640_b),
    f!(0xFFB2_7D80, cpu_turn_r7d80_b),
    f!(0xFFB5_9230, sound_call_r9230_b),
    f!(0xFFAE_6700, react_kombo_13_r6700_b),
    f!(0xFFAE_6B40, react_kombo_14_r6b40_b),
    f!(0xFFB4_8410, reaction_fx_proc_r8410_b),
    f!(0xFFB2_1E40, cpu_maybe_wait_r1e40_b),
    f!(0xFFB2_1E50, cpu_hold_range),
    f!(0xFFB2_1F10, cpu_hold_range_end),
    f!(0xFFB2_22A0, cpu_walk_out_to_range),
    f!(0xFFB2_2390, cpu_walk_out_to_range_b),
    f!(0xFFB2_23D0, cpu_walk_out_to_range_c),
    f!(0xFFAC_C9F0, land_begin_rc9f0_b),
    f!(0xFFAC_CBA0, land_begin_rc9f0_c),
    f!(0xFFAC_CBD0, land_begin_rc9f0_d),
    f!(0xFFAC_CAB0, land_begin_rcab0_b),
    f!(0xFFAB_6F70, kitana_throw_r6f70_b),
    f!(0xFFAB_7060, kitana_throw_r7060_b),
    f!(0xFFAC_AE10, jump_kick_rae10_b),
    f!(0xFFAC_B100, jump_kick_rae10_c),
    f!(0xFFAC_AE50, jump_kick_rae50_b),
    f!(0xFFB2_6390, cpu_air_kick_near_r6390_b),
    f!(0xFFB2_6430, cpu_air_kick_near_r6390_c),
    f!(0xFFAC_C580, jump_up_begin_rc580_b),
    f!(0xFFAC_AA20, jump_up_kick_raa20_b),
    f!(0xFFAC_AA50, jump_up_kick_raa50_b),
    f!(0xFFAE_8890, react_jump_punch_r8890_b),
    f!(0xFFAE_8990, react_jump_punch_r8990_b),
    f!(0xFFAE_8590, react_close_hp_r8590_b),
    f!(0xFF9B_1C20, frame_blit_sync),
    f!(0xFF9C_1F10, bio_backdrop_r1f10_b),
    f!(0xFF9C_1A20, attract_bio_r1a20_b),
    f!(0xFFAB_94E0, hsmoke_noob_throw_r94e0_b),
    f!(0xFFAE_FE10, block_kombo_b_rfe10_b),
    f!(0xFFB2_7590, cpu_block),
    f!(0xFFB2_77C0, cpu_block_b),
    f!(0xFFB2_7810, cpu_block_c),
    f!(0xFFB2_7880, cpu_block_d),
    f!(0xFFB2_78A0, cpu_block_e),
    f!(0xFFB2_78F0, cpu_block_f),
    f!(0xFFB2_7910, cpu_block_g),
    f!(0xFFB2_7990, cpu_block_h),
    f!(0xFFB2_79B0, cpu_block_i),
    f!(0xFFB2_7A00, cpu_block_j),
    f!(0xFFB2_7A20, cpu_block_k),
    f!(0xFFB2_7A70, cpu_block_l),
    f!(0xFFB2_7A90, cpu_block_m),
    f!(0xFFAE_FFB0, block_kombo_a_rffb0_b),
    f!(0xFFB2_7690, cpu_block_r7690_b),
    f!(0xFFB5_9240, sound_call_r9240_b),
    f!(0xFFAC_AFF0, jump_kick_raff0_b),
    f!(0xFFAE_90C0, react_jump_kick_r90c0_b),
    f!(0xFFAE_C000, react_knock_hard_rc000_b),
    f!(0xFFAC_B200, jump_kick_rb200_b),
    f!(0xFFAA_0AC0, spear_rope_obj_r0ac0_b),
    f!(0xFFA9_EAA0, scorpion_bb_lp_reaa0_b),
    f!(0xFFAE_92A0, react_kunglao_ud_hk_r92a0_b),
    f!(0xFFB2_5030, cpu_wait_until_r5030_b),
    f!(0xFFAA_3280, kitana_ff_hplp_r3280_b),
    f!(0xFFAA_36F0, kitana_ff_hplp_r3280_c),
    f!(0xFFB4_CBF0, cyrax_bomb_blast_rcbf0_b),
    f!(0xFFA5_9EB0, cyrax_tele_piece_r9eb0_b),
    f!(0xFFAB_4B00, projectile_fly_with_r4b00_b),
    f!(0xFFAB_4D20, projectile_fly_with_r4b00_c),
    f!(0xFFB4_CAB0, cyrax_bomb_blast_2_rcab0_b),
    f!(0xFFA5_9C10, cyrax_part_fly_r9c10_b),
    f!(0xFFB2_E630, cpu_vs_rising_jump),
    f!(0xFFAC_42B0, move_hk_r42b0_b),
    f!(0xFFAC_42F0, move_hk_r42f0_b),
    f!(0xFFAE_9430, react_kunglao_ud_hk_r9430_b),
    f!(0xFFAA_EC50, cyrax_bb_lk_rec50_b),
    f!(0xFFAF_07B0, block_react_05),
    f!(0xFFAF_0820, block_react_05_b),
    f!(0xFFAA_F410, cyrax_bomb_fly_rf410_b),
    f!(0xFFAA_3C40, kitana_fan_proj_r3c40_b),
    f!(0xFFAD_9E90, react_kitana_ff_hplp_r9e90_b),
    f!(0xFFB5_A760, opp_char_sound_ra760_b),
    f!(0xFFAD_9ED0, react_kitana_ff_hplp_r9ed0_b),
    f!(0xFFAA_3E00, kitana_fan_proj_r3e00_b),
    f!(0xFFAA_3F70, kitana_fan_proj_r3f70_b),
    f!(0xFFAA_4080, kitana_fan_proj_r4080_b),
    f!(0xFFB0_FF90, blood_spray_drip_rff90_b),
    f!(0xFFA5_49F0, move_slide_r49f0_b),
    f!(0xFFAE_E990, react_common_re990_b),
    f!(0xFFAE_B900, hit_react_begin_rb900_b),
    f!(0xFFAE_BA50, block_react_begin_rba50_b),
    f!(0xFFAD_A870, react_slide_ra870_b),
    f!(0xFFAD_A8B0, react_slide_ra8b0_b),
    f!(0xFFAB_69B0, jade_throw_r69b0_b),
    f!(0xFFAB_6AA0, jade_throw_r6aa0_b),
    f!(0xFFAD_D0D0, react_low_kick_rd0d0_b),
    f!(0xFFB2_2110, cpu_walk_in_to_range),
    f!(0xFFB2_2200, cpu_walk_in_to_range_b),
    f!(0xFFB2_2240, cpu_walk_in_to_range_c),
    f!(0xFFB2_9B20, back_to_edge_r9b20_b),
    f!(0xFFB2_9B40, back_to_edge_r9b20_c),
    f!(0xFFAB_3870, sonya_df_lp_r3870_b),
    f!(0xFFAC_0C50, jade_glow_pal_back_r0c50_b),
    f!(0xFFAC_0A60, jade_glow_proc_r0a60_b),
    f!(0xFFAC_0AD0, jade_glow_proc_r0ad0_b),
    f!(0xFFAB_5490, action_604_sleep),
    f!(0xFFAB_5510, action_604_sleep_b),
    f!(0xFFB2_BE40, cpu_react_rbe40_b),
    f!(0xFF9D_93C0, move_begin_r93c0_b),
    f!(0xFF9F_2320, close_kick_r2320_b),
    f!(0xFFAA_23E0, jade_bf_lp_r2490_b),
    f!(0xFFAA_2490, jade_bf_lp_r2490_c),
    f!(0xFFAA_24D0, jade_bf_lp_r24d0_b),
    f!(0xFFAA_2510, jade_bf_lp_r2510_b),
    f!(0xFFAA_2570, jade_bf_lp_r2570_b),
    f!(0xFFAA_C700, kunglao_bf_lp_rc700_b),
    f!(0xFFAD_9640, react_jade_bf_r9640_b),
    f!(0xFFAD_9680, react_jade_bf_r9680_b),
    f!(0xFFAA_2AD0, jade_bf_lp_proj_r2ad0_b),
    f!(0xFFAE_72E0, react_kombo_16_r72e0_b),
    f!(0xFFAE_7310, react_kombo_16_r7310_b),
    f!(0xFFAA_C950, kunglao_hat_fly_rc950_b),
    f!(0xFFAA_CBB0, kunglao_hat_fly_rcbb0_b),
    f!(0xFFAE_E0C0, react_kunglao_bf_lp_re0c0_b),
    f!(0xFFAA_CD40, kunglao_hat_fly_rcd40_b),
    f!(0xFFAB_9830, sonya_throw_r9830_b),
    f!(0xFFAB_9920, sonya_throw_r9920_b),
    f!(0xFFAC_39F0, move_uppercut_r39f0_b),
    f!(0xFFAD_EEB0, react_uppercut_reeb0_b),
    f!(0xFFAD_EF30, react_uppercut_ref30_b),
    f!(0xFFAF_1240, wait_opp_action_change_r1240_b),
    f!(0xFFB2_23B0, cpu_walk_out_to_range_r23b0_b),
    f!(0xFFAC_B470, jump_punch_rb470_b),
    f!(0xFFAC_B660, jump_punch_rb660_b),
    f!(0xFFAA_3DD0, kitana_fan_proj_r3dd0_b),
    f!(0xFFAA_63D0, subzero_iceball_r63d0_b),
    f!(0xFFB2_2C30, cpu_run_until_r2c30_b),
    f!(0xFFAF_F210, attack_check_box),
    f!(0xFFAF_F410, attack_check_rf520_b),
    f!(0xFFAF_F440, attack_check_rf520_c),
    f!(0xFFAF_F520, attack_check_rf520_d),
    f!(0xFFAF_FAD0, attack_check_rf520_e),
    f!(0xFFAF_FCD0, attack_check_rf520_f),
    f!(0xFFAF_FCF0, attack_check_rf520_g),
    f!(0xFFB2_4570, cpu_jump_at_air_r4570_b),
    f!(0xFFB2_45E0, cpu_jump_at_air_r4570_c),
    f!(0xFFAD_B4C0, react_cyrax_bb_lk_rb4c0_b),
    f!(0xFFAA_F350, cyrax_bomb_fly_rf350_b),
    f!(0xFFAD_BAD0, react_3e_tick_rbad0_b),
    f!(0xFFAB_BB30, cyrax_throw_rbb30_b),
    f!(0xFFAB_BBB0, throw_leap),
    f!(0xFFAB_BC00, throw_leap_b),
    f!(0xFFAB_BDF0, throw_leap_c),
    f!(0xFFAB_C1A0, throw_leap_d),
    f!(0xFFAB_C270, throw_leap_e),
    f!(0xFFAB_BC40, throw_leap_rbc40_b),
    f!(0xFFAB_BF20, throw_leap_rbf20_b),
    f!(0xFFAB_C060, throw_leap_rc060_b),
    f!(0xFFAB_C0A0, throw_leap_rc0a0_b),
    f!(0xFFAB_CA20, throw_leap_land_rca20_b),
    f!(0xFFAB_CA50, throw_leap_land_rca50_b),
    f!(0xFFAB_F5E0, grab_wait_release_rf5e0_b),
    f!(0xFFAD_CBE0, react_high_kick_rcbe0_b),
    f!(0xFFAD_CC10, react_high_kick_rcc10_b),
];

/// MMTM Rp,list (not SP): store the A registers `regs` (ascending) below
/// `p` as the CPU does (the lowest register at the highest address); the
/// new pointer.
fn mmtm(c: &mut Ctx, mut p: u32, regs: &[usize]) -> u32 {
    for &r in regs {
        p = p.wrapping_sub(0x20);
        let v = c.a[r];
        c.wl(p, v);
    }
    p
}

/// MOVE Rs,*Rd+,F repeated `n` times from `a` (DSJS loop): the end address.
fn fill(c: &mut Ctx, mut a: u32, f: u32, v: u32, n: u32) -> u32 {
    let w = c.fsize(f);
    for _ in 0..n {
        c.st_(a, f, v);
        a = a.wrapping_add(w);
    }
    a
}

const VIDEO_CONTROL: u32 = 0x01B0_0000;
const VIDEO_CONTROL_COPY: u32 = 0x0105_BB10;
const FRAME_TASK_ENABLE: u32 = 0x0105_D820;
const SOUND_MUTED: u32 = 0x0106_2100;
const SOUND_PORT: u32 = 0x0168_0000;
/// Sound board control (bit 4: reset line).
const SOUND_CTRL: u32 = 0x0187_FF90;
/// Sound board status byte (MOVB; sign: ready for a byte).
const SOUND_STATUS: u32 = 0x0187_FFC4;
const BLIT_QUEUE_PTR: u32 = 0x0101_F700;
const BLIT_QUEUE_LOCK: u32 = 0x0101_F720;
/// The queue's floor: a push that would go below it is dropped.
const BLIT_QUEUE_FLOOR: u32 = 0x0101_F730;
const DMA_STATUS: u32 = 0x01A0_0010;
const DMA_CONFIG: u32 = 0x01A0_0080;
const OBJ_FREE: u32 = 0x0106_08C0;

/// (reset, diag) MMFM SP,A3 then JUMP A3: RAM 1000000-1300000 cleared
/// (the stack too, after the return address is taken).
pub fn ram_clear(c: &mut Ctx) {
    c.a[3] = c.pop();
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x0100_0000);
    c.a[2] = c.movi(0x1_8000);
    let (a1, v) = (c.a[1], c.a[0]);
    c.a[1] = fill(c, a1, 1, v, 0x1_8000);
    c.a[2] = 0;
    c.jump = Some(c.a[3]);
}

/// (diag, B registers) VRAM 0-200000h cleared; EXGPC B6 back.
pub fn diag_ram_clear(c: &mut Ctx) {
    c.b[2] = c.clr();
    c.b[3] = c.movi(0);
    c.b[4] = c.movi(0x1_0000);
    let (b3, v) = (c.b[3], c.b[2]);
    c.b[3] = fill(c, b3, 1, v, 0x1_0000);
    c.b[4] = 0;
    let r = c.b[6];
    c.b[6] = 0xFFB9_EC90;
    c.jump = Some(r);
}

/// The bitmap VRAM (0-1FE000h) cleared with frame_task held off and the
/// blitter's config 0.
pub fn vram_clear(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.mmtm_sp(&[1, 2, 3]);
    c.a[3] = c.ld(FRAME_TASK_ENABLE, 0);
    c.a[1] = c.clr();
    c.st_(FRAME_TASK_ENABLE, 0, 0);
    c.a[1] = c.clr();
    c.st_(DMA_CONFIG, 0, 0);
    c.a[1] = c.movi(0);
    c.a[2] = c.movi(0xFF00);
    let (a1, v) = (c.a[1], c.a[0]);
    c.a[1] = fill(c, a1, 1, v, 0xFF00);
    c.a[2] = 0;
    let a3 = c.a[3];
    c.st_(FRAME_TASK_ENABLE, 0, a3);
    c.mmfm_sp(&[1, 2, 3]);
}

/// All of VRAM (0-200000h) cleared (reset_hw_init).
pub fn vram_clear_all(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.mmtm_sp(&[1, 2]);
    c.a[1] = c.clr();
    c.st_(DMA_CONFIG, 0, 0);
    c.a[1] = c.movi(0);
    c.a[2] = c.movi(0x1_0000);
    let (a1, v) = (c.a[1], c.a[0]);
    c.a[1] = fill(c, a1, 1, v, 0x1_0000);
    c.a[2] = 0;
    c.mmfm_sp(&[1, 2]);
}

/// video_reset after its INTENB write (FF806050-FF806120 stay ROM: an
/// I/O register): the zero lists, blitter idle, screen tables, the
/// palettes, bg_clear, the display lists' heads, the object free list
/// (166h objects of 210h from 102D6F0, also the blit queue's start), then
/// on into blit_regs_init.
pub fn video_reset_b(c: &mut Ctx) {
    c.a[1] = c.movi(0xFF80_68A0);
    if c.call(super::misc::zero_words_list, 0xFF80_6190) {
        return;
    }
    c.a[1] = c.movi(0xFF80_69E0);
    if c.call(super::misc::zero_longs_list, 0xFF80_61F0) {
        return;
    }
    if c.call(blit_wait_idle, 0xFF80_6220) {
        return;
    }
    let a0 = c.a[0];
    c.st_(DMA_CONFIG, 0, a0);
    c.a[0] = c.movi(0xFFFF_FFFF);
    c.st_(0x0105_B990, 1, 0xFFFF_FFFF);
    c.st_(0x0105_B9B0, 1, 0xFFFF_FFFF);
    c.a[0] = c.ld(0x0187_FFA0, 1);
    let a0 = c.a[0];
    c.st_(0x0105_B9D0, 1, a0);
    c.st_(0x0105_B9F0, 1, a0);
    c.a[1] = c.movi(0x1F_E000);
    c.a[14] = c.movi(0x3F3F_3F3F);
    c.b[0] = c.movi(0x200);
    let (a1, v) = (c.a[1], c.a[14]);
    c.a[1] = fill(c, a1, 0, v, 0x200);
    c.b[0] = 0;
    if c.call(super::palette::palette_init, 0xFF80_6430) {
        return;
    }
    c.a[0] = c.movk(1);
    c.st_(0x0106_2160, 0, 1);
    c.a[0] = c.movi(0xFFDD_6A90);
    if c.call(super::palette::palette_get, 0xFF80_64D0) {
        return;
    }
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
    if c.call(super::bg::bg_clear, 0xFF80_6520) {
        return;
    }
    c.mmtm_sp(&[0, 1, 2, 3]);
    c.a[3] = c.movi(0x166);
    c.a[0] = c.movi(0);
    c.st_(0x0106_08E0, 1, 0);
    c.st_(0x0106_0920, 1, 0);
    c.a[0] = c.movi(0xFE_0190);
    c.st_(0x0106_0900, 1, 0xFE_0190);
    c.st_(0x0106_0940, 1, 0xFE_0190);
    c.a[1] = c.movi(0x0102_D6F0);
    c.st_(BLIT_QUEUE_PTR, 1, 0x0102_D6F0);
    c.a[1] = c.movi(0x0102_D6F0);
    c.st_(OBJ_FREE, 1, 0x0102_D6F0);
    loop {
        c.a[2] = c.mov(c.a[1]);
        c.a[1] = c.add(c.a[1], 0x210);
        let (a2, a1) = (c.a[2], c.a[1]);
        c.st_(a2, 1, a1);
        c.a[3] = c.a[3].wrapping_sub(1);
        if c.a[3] == 0 {
            break;
        }
    }
    let (a2, a0) = (c.a[2], c.a[0]);
    c.st_(a2, 1, a0);
    c.mmfm_sp(&[0, 1, 2, 3]);
    blit_regs_init(c);
}

/// The DMA interrupt's B registers: B8 queue end 0, B9 2, B11 the
/// blitter's register file top (1A000C0), B12 80000h, B14 = blit_queue_ptr's
/// address (the queue read pointer), B13 (blits pending) 0.
pub fn blit_regs_init(c: &mut Ctx) {
    c.b[8] = c.clr();
    c.b[9] = c.movi(2);
    c.b[11] = c.movi(0x01A0_00C0);
    c.b[12] = c.movi(0x8_0000);
    c.a[1] = c.movi(BLIT_QUEUE_PTR);
    c.b[14] = c.mov(c.a[1]);
    c.b[13] = c.clr();
}

/// The blitter's control registers at start-up.
pub fn io_init(c: &mut Ctx) {
    c.a[2] = c.movi(0x30);
    c.st_(0x01A0_00F0, 0, 0x30);
    c.a[2] = c.movi(0x01FC_0000);
    c.st_(0x01A0_00C0, 1, 0x01FC_0000);
    c.a[2] = c.movk(0x10);
    c.st_(0x01A0_00F0, 0, 0x10);
    c.a[2] = c.movi(0x01FF_0000);
    c.st_(0x01A0_00C0, 1, 0x01FF_0000);
    c.a[2] = c.movi(0x30);
    c.st_(0x01A0_00F0, 0, 0x30);
}

/// Wait until the blitter's busy bit (status sign) is clear.
pub fn blit_wait_idle(c: &mut Ctx) {
    let a0 = c.a[0];
    c.pushf(1, a0);
    loop {
        c.a[0] = c.ld(DMA_STATUS, 0);
        if !c.flag(ST_N) {
            break;
        }
    }
    c.a[0] = c.pop();
}

/// The sound board's reset line pulsed (30h, a delay, 20h).
pub fn sound_reset_pulse(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.movi(0x30);
    c.st_(SOUND_CTRL, 0, 0x30);
    c.a[0] = c.movi(0x1770);
    c.a[0] = 0;
    c.a[0] = c.movi(0x20);
    c.st_(SOUND_CTRL, 0, 0x20);
    c.mmfm_sp(&[0]);
}

/// A3 = a sound command (two bytes): unless sound_muted, the high byte
/// then the low one to SOUND_PORT, each after sound_wait_ready (given up
/// when the board never gets ready for the first).
pub fn sound_send(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4]);
    c.a[0] = c.ld(SOUND_MUTED, 0);
    if c.cc(Cc::Eq) {
        c.a[0] = c.mov(c.a[3]);
        c.a[3] = c.sll(c.a[3], 0x10);
        c.a[3] = c.srl(c.a[3], 0x18);
        if c.call(sound_wait_ready, 0xFFB5_A1C0) {
            return;
        }
        if c.flag(ST_N) {
            let a3 = c.a[3];
            c.st_(SOUND_PORT, 0, a3);
            c.a[0] = c.sll(c.a[0], 0x18);
            c.a[0] = c.srl(c.a[0], 0x18);
            if c.call(sound_wait_ready, 0xFFB5_A240) {
                return;
            }
            let a0 = c.a[0];
            c.st_(SOUND_PORT, 0, a0);
        }
    }
    c.mmfm_sp(&[0, 1, 2, 3, 4]);
}

/// Poll the sound board's status up to 107ACh times: N set when ready
/// (A1 the status), else A4 0 with N clear.
pub fn sound_wait_ready(c: &mut Ctx) {
    c.a[4] = c.movi(0x1_07AC);
    loop {
        c.a[1] = c.ldb(SOUND_STATUS);
        if c.flag(ST_N) {
            return;
        }
        c.a[4] = c.a[4].wrapping_sub(1);
        if c.a[4] == 0 {
            break;
        }
    }
    c.a[4] = c.sra(c.a[4], 1);
}

/// A14 = a blit job's first two longs (A2, A4): blit_queue_add with them.
pub fn blit_queue_add_a14(c: &mut Ctx) {
    c.mmtm_sp(&[2, 4, 13]);
    let a14 = c.a[14];
    c.a[2] = c.ld(a14, 1);
    c.a[4] = c.ld(a14.wrapping_add(0x40), 1);
    blit_queue_add_body(c);
}

/// (A2, A4, A13 pushed) blit_queue_lock held while A1-A5 are stored below
/// blit_queue_ptr, unless the pointer is already at the floor (then the
/// lock stays set).
pub fn blit_queue_add_body(c: &mut Ctx) {
    c.a[13] = c.movk(1);
    c.st_(BLIT_QUEUE_LOCK, 0, 1);
    c.a[13] = c.ld(BLIT_QUEUE_PTR, 1);
    c.cmp(c.a[13], BLIT_QUEUE_FLOOR);
    if !c.cc(Cc::Ls) {
        let p = c.a[13];
        c.a[13] = mmtm(c, p, &[1, 2, 3, 4, 5]);
        let a13 = c.a[13];
        c.st_(BLIT_QUEUE_PTR, 1, a13);
        c.a[13] = c.clr();
        c.st_(BLIT_QUEUE_LOCK, 0, 0);
    }
    c.mmfm_sp(&[2, 4, 13]);
}

/// Push A1-A5 (a blitter job) onto the blit queue.
pub fn blit_queue_add(c: &mut Ctx) {
    c.mmtm_sp(&[2, 4, 13]);
    blit_queue_add_body(c);
}

pub fn blit_queue_add_jr(c: &mut Ctx) {
    blit_queue_add(c);
}

/// A7 = a DMA command block: its words/longs packed into A1-A6 (A6 gets
/// control | 8002h in its high word) and stored below A0.
pub fn dma_cmd_push(c: &mut Ctx) {
    let a7 = c.a[7];
    c.a[5] = c.ld(a7.wrapping_add(0x40), 1);
    c.a[6] = c.ld(a7.wrapping_add(0x10), 0);
    c.a[3] = c.ld(a7, 0);
    c.a[6] = c.sll(c.a[6], 0x10);
    c.a[3] = c.or(c.a[3], c.a[6]);
    c.a[6] = c.ld(a7.wrapping_add(0x60), 0);
    c.a[6] = c.or(c.a[6], 0x8002);
    c.a[6] = c.sll(c.a[6], 0x10);
    let a0 = c.a[0];
    c.a[0] = mmtm(c, a0, &[1, 2, 3, 4, 5, 6]);
}

/// (display list walk) B8 = A1: where the DMA interrupt stops.
pub fn dl_b8_set(c: &mut Ctx) {
    c.b[8] = c.mov(c.a[1]);
}

/// bitmap_decode's code tables (B0, B1), then lz_window.
pub fn bitmap_tables(c: &mut Ctx) {
    c.b[0] = c.movi(0x010B_2E90);
    c.b[1] = c.movi(0x010B_4E90);
    lz_window(c);
}

/// The LZ window: A0 its mask 1007FFF, A6 its base 1000000; B7 C0C0h, B8
/// the blitter's config register.
pub fn lz_window(c: &mut Ctx) {
    c.a[0] = c.movi(0x0100_7FFF);
    c.a[6] = c.movi(0x0100_0000);
    c.b[7] = c.movi(0xC0C0);
    c.b[8] = c.movi(0x01A0_0080);
}

/// A8 = a picture header: A6 / A1 / A4 / A7 its first four fields (A14
/// the header), B3 = A1 (rows), B9 = A6 (width); A0 0 (Z).
pub fn bitmap_header(c: &mut Ctx) {
    c.a[14] = c.mov(c.a[8]);
    c.a[0] = c.movk(0x1E);
    let w = c.fsize(0);
    for r in [6, 1, 4, 7] {
        let a8 = c.a[8];
        c.a[r] = c.ld(a8, 0);
        c.a[8] = a8.wrapping_add(w);
    }
    c.b[3] = c.mov(c.a[1]);
    c.b[9] = c.mov(c.a[6]);
    c.a[0] = c.clr();
}

/// palette_get of the picture's palette (header A8 - 10h); when found the
/// colour count A7 is stepped over (A8 += A7 words), B4 = the slot, A1 =
/// count * 10h + 1 (NZ).
pub fn bitmap_palette(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    c.a[0] = c.dec(c.a[0], 0x10);
    if c.call(super::palette::palette_get, 0xFF96_BA20) {
        return;
    }
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[1] = c.mov(c.a[7]);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[8] = c.add(c.a[8], c.a[1]);
    c.b[4] = c.mov(c.a[0]);
    c.a[1] = c.inc(c.a[1], 1);
}

/// (dma_irq, all blits done) VIDEO_CONTROL bits 8-9 = 1, the blitter's
/// clip / config registers, then the registers fighter_shadow uses (A3
/// command, A6 y, A7 x, A12 source, B0 status, B1 scroll_y, B6 / B7) and
/// both fighters' shadows.
pub fn video_init_regs(c: &mut Ctx) {
    c.a[2] = c.ld(VIDEO_CONTROL_COPY, 0);
    c.a[2] = c.and(c.a[2], 0xFCFF);
    c.a[2] = c.or(c.a[2], 0x100);
    let a2 = c.a[2];
    c.st_(VIDEO_CONTROL, 0, a2);
    c.st_(VIDEO_CONTROL_COPY, 0, a2);
    c.a[2] = c.movi(0x0100_0100);
    c.st_(0x01A0_00A0, 1, 0x0100_0100);
    c.a[2] = c.movi(0x0F0F_0000);
    c.st_(DMA_CONFIG, 1, 0x0F0F_0000);
    c.a[8] = c.movk(1);
    c.st_(0x01A0_0070, 0, 1);
    c.a[8] = c.clr();
    c.a[3] = c.movi(0x01A0_0000);
    c.st_(0x01A0_0000, 0, 0);
    c.a[3] = c.a[3].wrapping_add(c.fsize(0));
    c.a[6] = c.movi(0x01A0_0050);
    c.a[7] = c.movi(0x01A0_0040);
    c.a[12] = c.movi(0x01A0_0020);
    c.b[0] = c.movi(DMA_STATUS);
    c.b[1] = c.ld(0x0105_D890, 1);
    c.b[6] = c.ld(0x0105_F470, 0);
    c.b[7] = c.ld(0x0105_F320, 0);
    let b7 = c.b[7];
    c.pushf(1, b7);
    c.a[8] = c.ld(0x0106_09D0, 1);
    c.b[7] = c.ld(0x0105_F310, 0);
    if c.call(super::render::fighter_shadow, 0xFF80_1430) {
        return;
    }
    c.a[8] = c.ld(0x0106_1580, 1);
    c.b[7] = c.pop();
    super::render::fighter_shadow(c);
}

pub fn reset(c: &mut Ctx) {
    c.dint();
    c.setf(16, true, 0);
    c.setf(32, true, 1);
    c.sp = c.movi(0x010F_FFF0);
    c.a[0] = c.movi(0x1880);
    c.st_(0x01B0_0000, 0, c.a[0]);
    c.st_(0x0105_BB10, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0180_0000, 0, c.a[0]);
    c.a[0] = c.movi(0x30);
    c.st_(0x0187_FF90, 0, c.a[0]);
    c.a[0] = c.movi(0x64);
    reset_7a70(c);
}

fn reset_7a70(c: &mut Ctx) {
    loop {
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            continue;
        }
        c.a[0] = c.movi(0x20);
        c.st_(0x0187_FF90, 0, c.a[0]);
        c.a[0] = c.ld(0x0187_FFC0, 0);
        c.btst(c.a[0], 0x8);
        if c.cc(Cc::Ne) {
            return reset_7b70(c);
        }
        c.a[0] = c.movi(0x2F);
        if c.call(super::stats::cmos_stat_inc, 0xFF81_7B70) {
            return;
        }
        return reset_7b70(c);
    }
}

fn reset_7b70(c: &mut Ctx) {
    c.st_(0x0187_FFB0, 0, c.a[0]);
    if super::call_ptr(c, 0xFFBB_EA30, 0xFF81_7BD0) {  // pic_reset_handshake
        return;
    }
    super::jump_ptr(c, 0xFFBA_5BB0);
}

pub fn warm_start(c: &mut Ctx) {
    c.dint();
    c.setf(16, true, 0);
    c.setf(32, false, 1);
    c.sp = c.movi(0x010F_FFF0);
    c.a[0] = c.clr();
    c.st_(0x0180_0000, 0, c.a[0]);
    if super::call_ptr(c, 0xFFBB_EA30, 0xFF81_7CD0) {  // pic_reset_handshake
        return;
    }
    c.b[7] = c.clr();
    c.a[0] = c.movi(0x22);
    if c.call(super::cmos::adj_get, 0xFF81_7D30) {
        return;
    }
    c.cmp(c.a[0], 0xEDB0);
    if c.cc(Cc::Ne) {
        return warm_start_7e90(c);
    }
    c.b[0] = c.ld(0x0106_31F0, 0);
    c.b[1] = c.ld(0x0106_3200, 0);
    c.b[2] = c.ld(0x0106_3210, 0);
    c.b[3] = c.ld(0x0106_3220, 0);
    c.b[4] = c.ld(0x0106_3230, 1);
    c.b[7] = c.movi(0xEDB0);
    warm_start_7e90(c);
}

fn warm_start_7e90(c: &mut Ctx) {
    if c.call(ram_clear, 0xFF81_7EC0) {
        return;
    }
    warm_start_b(c);
}

pub fn warm_start_b(c: &mut Ctx) {
    c.st_(0x010B_AD40, 1, c.b[5]);
    c.st_(0x010B_AD20, 1, c.b[6]);
    c.a[0] = c.movi(0x1A2B_3C4D);
    c.st_(0x0106_3310, 1, c.a[0]);
    if super::call_ptr(c, 0xFF81_D650, 0xFF81_7FA0) {  // video_regs_init
        return;
    }
    c.a[1] = c.clr();
    c.cmp(c.b[7], 0xEDB0);
    if c.cc(Cc::Ne) {
        return warm_start_80f0(c);
    }
    c.st_(0x0106_31F0, 0, c.b[0]);
    c.st_(0x0106_3200, 0, c.b[1]);
    c.st_(0x0106_3210, 0, c.b[2]);
    c.st_(0x0106_3220, 0, c.b[3]);
    c.st_(0x0106_3230, 1, c.b[4]);
    c.a[1] = c.mov(c.b[7]);
    warm_start_80f0(c);
}

fn warm_start_80f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x22);
    if c.call(super::cmos::adj_set, 0xFF81_8140) {
        return;
    }
    super::jump_ptr(c, 0xFFB9_EE00);  // diag_boot_screen
}

pub fn warm_start_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF81_CA90, 0xFF81_8190) {  // reset_hw_init
        return;
    }
    c.a[3] = c.clr();
    if c.call(sound_send, 0xFF81_81D0) {
        return;
    }
    c.a[0] = c.movi(0x2000);
    warm_start_81f0(c);
}

fn warm_start_81f0(c: &mut Ctx) {
    loop {
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            continue;
        }
        if super::call_ptr(c, 0xFF81_CEE0, 0xFF81_8230) {  // sound_board_init
            return;
        }
        c.a[3] = c.clr();
        c.st_(0x0106_21E0, 0, c.a[3]);
        c.a[0] = c.movi(0x1F);
        if c.call(super::cmos::adj_get, 0xFF81_82C0) {
            return;
        }
        c.cmp(c.a[0], 0xEDB0);
        if super::mainmenu::locked(c) {
            return warm_start_8340(c);
        }
        c.a[3] = c.movk(0x1);
        c.st_(0x0106_21E0, 0, c.a[3]);
        return warm_start_8340(c);
    }
}

fn warm_start_8340(c: &mut Ctx) {
    c.a[3] = c.clr();
    c.st_(0x0106_21F0, 0, c.a[3]);
    c.a[0] = c.movi(0x20);
    if c.call(super::cmos::adj_get, 0xFF81_83D0) {
        return;
    }
    c.cmp(c.a[0], 0xEDB0);
    if super::mainmenu::locked(c) {
        return warm_start_8450(c);
    }
    c.a[3] = c.movk(0x1);
    c.st_(0x0106_21F0, 0, c.a[3]);
    warm_start_8450(c);
}

fn warm_start_8450(c: &mut Ctx) {
    c.a[3] = c.clr();
    c.st_(0x0106_2200, 0, c.a[3]);
    c.a[0] = c.movi(0x21);
    if c.call(super::cmos::adj_get, 0xFF81_84E0) {
        return;
    }
    c.cmp(c.a[0], 0xEDB0);
    if super::mainmenu::locked(c) {
        return warm_start_8560(c);
    }
    c.a[3] = c.movk(0x1);
    c.st_(0x0106_2200, 0, c.a[3]);
    warm_start_8560(c);
}

fn warm_start_8560(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2160, 0, c.a[0]);
    c.a[0] = c.movi(0x1880);
    c.st_(0x01B0_0000, 0, c.a[0]);
    c.st_(0x0105_BB10, 0, c.a[0]);
    c.eint();
    if c.call(super::cmos::streak_table_verify, 0xFF81_8660) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0105_D820, 0, c.a[0]);
    if c.call(super::cmos::test_mode_wanted, 0xFF81_86D0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return warm_start_87d0(c);
    }
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.btst(c.a[0], 0xD);
    if c.cc(Cc::Eq) {
        return warm_start_87d0(c);
    }
    c.a[1] = c.movi(0x800D);
    c.a[7] = c.movi(0xFFB7_18B0);
    if c.call(super::process::process_create, 0xFF81_87C0) {
        return;
    }
    warm_start_d(c);
}

fn warm_start_87d0(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x010B_A8D0, 0, c.a[0]);
    c.a[1] = c.movi(0x11);
    c.a[7] = c.movi(0xFF9B_D800);
    if c.call(super::process::process_create, 0xFF81_8890) {
        return;
    }
    warm_start_d(c);
}

pub fn warm_start_d(c: &mut Ctx) {
    if c.call(super::stats::process_main_loop, 0xFF81_88C0) {
        return;
    }
    warm_start_e(c);
}

pub fn warm_start_e(c: &mut Ctx) {
    c.a[13] = c.mov(c.a[13]);
    if c.cc(Cc::Eq) {
        return warm_start_8930(c);
    }
    c.b[0] = c.movi(0xB);
    if c.call(super::test::fatal_lockup, 0xFF81_8930) {
        return;
    }
    warm_start_8930(c);
}

fn warm_start_8930(c: &mut Ctx) {
    if c.call(super::camera::sound_slot_timers, 0xFF81_8960) {
        return;
    }
    c.a[0] = c.movi(0x0106_0A60);
    c.a[1] = c.movi(0x0105_EC90);
    if c.call(super::camera::bar_follow, 0xFF81_89E0) {
        return;
    }
    c.a[0] = c.movi(0x0106_0A70);
    c.a[1] = c.movi(0x0105_E510);
    c.a[2] = c.movi(0x0106_0AC0);
    if c.call(super::camera::run_meter_tick, 0xFF81_8A90) {
        return;
    }
    c.a[0] = c.movi(0x0106_1610);
    c.a[1] = c.movi(0x0105_EBD0);
    if c.call(super::camera::bar_follow, 0xFF81_8B10) {
        return;
    }
    c.a[0] = c.movi(0x0106_1620);
    c.a[1] = c.movi(0x0105_E450);
    c.a[2] = c.movi(0x0106_1670);
    if c.call(super::camera::run_meter_tick, 0xFF81_8BC0) {
        return;
    }
    if c.call(super::hud::hud_pos_init, 0xFF81_8BF0) {
        return;
    }
    c.a[13] = c.movi(0x0106_A0A0);
    c.a[3] = c.ld(0x0105_B970, 1);
    warm_start_8c50(c);
}

fn warm_start_8c50(c: &mut Ctx) {
    loop {
        c.cmp(c.a[3], 0x0105_BB10);
        if c.cc(Cc::Eq) {
            return warm_start_8df0(c);
        }
        c.a[0] = c.ld(0x0106_A0C0, 1);
        if c.cc(Cc::Eq) {
            return warm_start_8df0(c);
        }
        let a = c.a[3];
        c.a[3] = c.a[3].wrapping_add(c.fsize(0));
        c.a[0] = c.ld(a, 0);
        c.st_(0x0105_B970, 1, c.a[3]);
        c.a[2] = c.mov(c.a[0]);
        c.a[2] = c.add(c.a[2], c.a[0]);
        c.a[2] = c.add(c.a[2], c.a[0]);
        c.a[2] = c.sll(c.a[2], 0x4);
        c.a[2] = c.add(c.a[2], 0xFF81_9430);
        let a = c.a[2];
        c.a[2] = c.a[2].wrapping_add(c.fsize(0));
        c.a[1] = c.ld(a, 0);
        let a = c.a[2];
        c.a[2] = c.a[2].wrapping_add(c.fsize(1));
        c.a[7] = c.ld(a, 1);
        if c.cc(Cc::Eq) {
            continue;
        }
        if c.call(super::process::process_create, 0xFF81_8DE0) {
            return;
        }
        continue;
    }
}

fn warm_start_8df0(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FFA0, 0);
    c.a[0] = c.not(c.a[0]);
    c.btst(c.a[0], 0x0);
    if c.cc(Cc::Eq) {
        return warm_start_8f90(c);
    }
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 0x8);
    if c.cc(Cc::Eq) {
        return warm_start_8f90(c);
    }
    c.a[0] = c.movi(0x8);
    c.st_(0x0106_0960, 0, c.a[0]);
    c.a[1] = c.movi(0x800D);
    c.a[7] = c.movi(0xFFB7_1A70);
    if c.call(super::process::process_create, 0xFF81_8F90) {
        return;
    }
    warm_start_8f90(c);
}

fn warm_start_8f90(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF96_A4D0, 0xFF81_8FC0) {  // random_bits
        return;
    }
    c.a[0] = c.ld(0x0106_3300, 0);
    c.a[0] = c.add(c.a[0], 0x1);
    c.st_(0x0106_3300, 0, c.a[0]);
    c.cmp(c.a[0], 0x5);
    if c.cc(Cc::Lt) {
        return warm_start_d(c);
    }
    c.a[0] = c.clr();
    c.st_(0x0106_3300, 0, c.a[0]);
    c.push(c.st);
    c.dint();
    c.a[0] = c.ld(0x0105_BB10, 0);
    c.a[0] = c.xor(c.a[0], 0x4);
    c.st_(0x0105_BB10, 0, c.a[0]);
    c.st_(0x01B0_0000, 0, c.a[0]);
    c.st_(0x0187_FFB0, 0, c.a[0]);
    c.popst();
    warm_start_d(c);
}

pub fn pic_reset_handshake(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0187_FF90, 0, c.a[0]);
    c.a[0] = c.movi(0xA);
    pic_reset_handshake_ea90(c);
}

fn pic_reset_handshake_ea90(c: &mut Ctx) {
    loop {
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            continue;
        }
        c.a[0] = c.movi(0x10);
        c.st_(0x0160_0000, 0, c.a[0]);
        c.a[0] = c.movi(0x20);
        c.st_(0x0187_FF90, 0, c.a[0]);
        c.a[1] = c.movi(0x0BEB_C200);
        return pic_reset_handshake_eb70(c);
    }
}

fn pic_reset_handshake_eb70(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(0x0187_FFC0, 0);
        c.btst(c.a[0], 0xC);
        if c.cc(Cc::Eq) {
            return pic_reset_handshake_ec00(c);
        }
        c.st_(0x0187_FFB0, 0, c.a[0]);
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        return pic_reset_handshake_ec00(c);
    }
}

fn pic_reset_handshake_ec00(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.st_(0x0160_0000, 0, c.a[0]);
    c.a[1] = c.movi(0x001E_8480);
    pic_reset_handshake_ec80(c);
}

fn pic_reset_handshake_ec80(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(0x0187_FFC0, 0);
        c.btst(c.a[0], 0xC);
        if c.cc(Cc::Ne) {
            return;
        }
        c.st_(0x0187_FFB0, 0, c.a[0]);
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        return;
    }
}

pub fn diag_video_init(c: &mut Ctx) {
    c.setf(16, true, 0);
    c.st_(0x0187_FFB0, 0, c.a[0]);
    c.a[14] = c.movi(0x1880);
    c.st_(0x01B0_0000, 0, c.a[14]);
    c.a[14] = c.clr();
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.a[14] = c.movk(0x10);
    c.st_(0x01A0_00F0, 0, c.a[14]);
    c.a[14] = c.movi(0x01FF_0000);
    c.st_(0x01A0_00C0, 1, c.a[14]);
    c.a[14] = c.movi(0x30);
    c.st_(0x01A0_00F0, 0, c.a[14]);
    c.a[14] = c.movi(0x01FF_0000);
    c.st_(0x01A0_00C0, 1, c.a[14]);
    c.a[14] = c.movi(0x0100_0100);
    c.st_(0x01A0_00A0, 1, c.a[14]);
    c.a[14] = c.movi(0x0001_01C0);
    c.st_(0x01A0_0060, 1, c.a[14]);
    c.a[14] = c.clr();
    c.st_(0x01A0_0000, 0, c.a[14]);
    c.st_(0x01A0_0090, 0, c.a[14]);
    c.st_(0x01A0_0040, 1, c.a[14]);
    c.a[14] = c.movi(0x0200_0000);
    c.st_(0x01A0_0020, 1, c.a[14]);
    c.a[14] = c.movi(0x101);
    c.st_(0x01A0_0050, 0, c.a[14]);
    c.a[14] = c.movi(0x505);
    c.st_(0x01A0_0080, 0, c.a[14]);
    c.a[14] = c.movi(0x8003);
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.a[14] = c.movi(0x7FFF);
    diag_video_init_57c0(c);
}

fn diag_video_init_57c0(c: &mut Ctx) {
    loop {
        c.st_(0x0187_FFB0, 0, c.a[0]);
        c.a[0] = c.ld(0x01A0_0010, 0);
        if c.cc(Cc::Pl) {
            return diag_video_init_5850(c);
        }
        c.a[14] = c.a[14].wrapping_sub(1);
        if c.a[14] != 0 {
            continue;
        }
        return diag_video_init_5a80(c);
    }
}

fn diag_video_init_5850(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x01A0_0080, 0, c.a[0]);
    c.a[0] = c.movi(0x0010_1000);
    c.a[1] = c.movi(0x0200_0000);
    c.a[2] = c.movi(0x1C0);
    diag_video_init_5910(c);
}

fn diag_video_init_5910(c: &mut Ctx) {
    loop {
        c.a[3] = c.ldb(c.a[0]);
        c.a[4] = c.ldb(c.a[1]);
        c.a[0] = c.add(c.a[0], 0x8);
        c.a[1] = c.add(c.a[1], 0x8);
        c.cmp(c.a[4], c.a[3]);
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] != 0 {
            continue;
        }
        c.a[13] = c.movi(0x5C);
        c.st_(0x01B0_0000, 0, c.a[13]);
        c.a[0] = c.movi(0x0010_1000);
        c.a[2] = c.movi(0xE0);
        return diag_video_init_5a10(c);
    }
}

fn diag_video_init_5a10(c: &mut Ctx) {
    loop {
        let a = c.a[0];
        c.a[0] = c.a[0].wrapping_add(c.fsize(0));
        c.a[3] = c.ld(a, 0);
        c.cmp(c.a[3], 0x505);
        if c.cc(Cc::Ne) {
            return diag_video_init_5a80(c);
        }
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] != 0 {
            continue;
        }
        c.a[0] = c.clr();
        return diag_video_init_5b30(c);
    }
}

fn diag_video_init_5a80(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x01A0_0010, 0, c.a[0]);
    c.st_(0x01A0_0010, 0, c.a[0]);
    c.st_(0x01A0_0080, 0, c.a[0]);
    c.a[0] = c.movk(0x1);
    diag_video_init_5b30(c);
}

fn diag_video_init_5b30(c: &mut Ctx) {
    c.a[13] = c.movi(0x1880);
    c.st_(0x01B0_0000, 0, c.a[13]);
    c.setf(16, false, 0);
    c.a[0] = c.mov(c.a[0]);
    let r = c.b[5];
    c.b[5] = 0xFFBA_5BB0;
    c.jump = Some(r);
}

pub fn diag_video_init_b(c: &mut Ctx) {
    c.dint();
    c.setf(16, false, 0);
    c.setf(32, false, 1);
    c.sp = c.movi(0x010F_FFF0);
    c.a[14] = c.clr();
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.st_(0xC000_00B0, 0, c.a[14]);
    c.a[13] = c.movi(0x1880);
    c.st_(0x01B0_0000, 0, c.a[13]);
    c.b[2] = c.movi(0xC000_0000);
    c.b[0] = c.movi(0xFF81_D750);
    c.b[10] = c.movi(0x1C);
    diag_video_init_5d90(c);
}

fn diag_video_init_5d90(c: &mut Ctx) {
    loop {
        let src = c.b[0];
        let dst = c.b[2];
        c.mvm(src, dst, 0);
        c.b[0] = c.b[0].wrapping_add(c.fsize(0));
        c.b[2] = c.b[2].wrapping_add(c.fsize(0));
        c.b[10] = c.b[10].wrapping_sub(1);
        if c.b[10] != 0 {
            continue;
        }
        return super::jump_ptr(c, 0xFFBA_2110);  // powerup_test_dip
    }
}

pub fn diag_video_init_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x1880);
    c.st_(0x0105_BB10, 0, c.a[0]);
    c.st_(0x01B0_0000, 0, c.a[0]);
    super::jump_ptr(c, 0xFF81_7C00);  // warm_start
}

pub fn powerup_test_dip(c: &mut Ctx) {
    c.dint();
    c.a[14] = c.clr();
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.a[0] = c.ld(0x0187_FFA0, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[0] = c.and(c.a[0], 0x200);
    let _ = c.cc(Cc::Ne);
    // The power-up RAM / ROM tests (diag_test_start, run through EXGPC
    // with no RAM) are not run natively: on as if the DIP were off.
    super::jump_ptr(c, 0xFFBA_5DD0);
}

pub fn video_regs_init(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(0x20);
    { let (a, v) = (c.sp, c.b[0]); c.wl(a, v); }
    c.sp = c.sp.wrapping_sub(0x20);
    { let (a, v) = (c.sp, c.b[2]); c.wl(a, v); }
    c.sp = c.sp.wrapping_sub(0x20);
    { let (a, v) = (c.sp, c.b[10]); c.wl(a, v); }
    c.b[2] = c.movi(0xC000_0000);
    c.b[0] = c.movi(0xFF81_D750);
    c.b[10] = c.movi(0x1C);
    video_regs_init_d700(c);
}

fn video_regs_init_d700(c: &mut Ctx) {
    loop {
        let src = c.b[0];
        let dst = c.b[2];
        c.mvm(src, dst, 0);
        c.b[0] = c.b[0].wrapping_add(c.fsize(0));
        c.b[2] = c.b[2].wrapping_add(c.fsize(0));
        c.b[10] = c.b[10].wrapping_sub(1);
        if c.b[10] != 0 {
            continue;
        }
        c.b[10] = c.rl(c.sp);
        c.sp = c.sp.wrapping_add(0x20);
        c.b[2] = c.rl(c.sp);
        c.sp = c.sp.wrapping_add(0x20);
        c.b[0] = c.rl(c.sp);
        c.sp = c.sp.wrapping_add(0x20);
        return;
    }
}

pub fn diag_boot_screen(c: &mut Ctx) {
    c.dint();
    c.a[14] = c.clr();
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.a[1] = c.movi(0x1880);
    c.st_(0x0105_BB10, 0, c.a[1]);
    c.st_(0x01B0_0000, 0, c.a[1]);
    c.a[13] = c.clr();
    c.b[5] = c.movi(0xFFBA_1090);
    let r = c.b[5];
    c.b[5] = 0xFFB9_EF50;
    c.jump = Some(r);
}

pub fn diag_boot_screen_b(c: &mut Ctx) {
    c.b[6] = c.movi(0xFFB9_EC00);
    let r = c.b[6];
    c.b[6] = 0xFFB9_EF90;
    c.jump = Some(r);
}

pub fn diag_boot_screen_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB8_42D0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F000;
    c.jump = Some(r);
}

pub fn diag_boot_screen_d(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x001E_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x505);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F0A0;
    c.jump = Some(r);
}

pub fn diag_boot_screen_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFBB_EF00, 0xFFB9_F0C0) {  // pic_read_serial
        return;
    }
    c.a[0] = c.movi(0xFFBB_60C0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F130;
    c.jump = Some(r);
}

pub fn diag_boot_screen_f(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x0078_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x606);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F1D0;
    c.jump = Some(r);
}

pub fn diag_boot_screen_g(c: &mut Ctx) {
    c.st_(0x0187_FFB0, 0, c.a[0]);
    c.a[0] = c.movi(0x0187_FF90);
    c.a[1] = c.movi(0x30);
    c.st_(c.a[0], 0, c.a[1]);
    c.a[1] = c.movi(0x2710);
    diag_boot_screen_f280(c);
}

fn diag_boot_screen_f280(c: &mut Ctx) {
    loop {
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        c.a[1] = c.movi(0x20);
        c.st_(c.a[0], 0, c.a[1]);
        c.a[1] = c.movi(0x2710);
        return diag_boot_screen_f2e0(c);
    }
}

fn diag_boot_screen_f2e0(c: &mut Ctx) {
    loop {
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        c.a[3] = c.mov(c.a[1]);
        if c.call(sound_send, 0xFFB9_F330) {
            return;
        }
        c.st_(0x0187_FFB0, 0, c.a[0]);
        c.a[1] = c.movi(0x0026_25A0);
        return diag_boot_screen_f390(c);
    }
}

fn diag_boot_screen_f390(c: &mut Ctx) {
    loop {
        c.st_(0x0187_FFB0, 0, c.a[0]);
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        c.a[3] = c.clr();
        c.st_(0x0106_2100, 0, c.a[3]);
        c.a[3] = c.movi(0x3E7);
        if c.call(sound_send, 0xFFB9_F460) {
            return;
        }
        c.a[2] = c.movi(0x000F_4240);
        return diag_boot_screen_f490(c);
    }
}

fn diag_boot_screen_f490(c: &mut Ctx) {
    loop {
        c.stb(0x0187_FFB0, c.a[0]);
        c.a[1] = c.ld(0x0187_FFC0, 0);
        c.btst(c.a[1], 0xA);
        if c.cc(Cc::Eq) {
            return diag_boot_screen_f640(c);
        }
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] != 0 {
            continue;
        }
        return diag_boot_screen_f520(c);
    }
}

fn diag_boot_screen_f520(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_6200);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F590;
    c.jump = Some(r);
}

pub fn diag_boot_screen_h(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x0087_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x101);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F630;
    c.jump = Some(r);
}

pub fn diag_boot_screen_i(c: &mut Ctx) {
    diag_boot_screen_k(c);
}

fn diag_boot_screen_f640(c: &mut Ctx) {
    c.a[0] = c.ld(0x0168_0000, 0);
    c.st_(0x010B_AC10, 0, c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.and(c.a[1], 0xFF);
    c.cmp(c.a[1], 0xFF);
    if c.cc(Cc::Eq) {
        return diag_boot_screen_f520(c);
    }
    c.a[1] = c.and(c.a[1], 0xF0);
    c.cmp(c.a[1], 0xD0);
    if c.cc(Cc::Eq) {
        return diag_boot_screen_f7b0(c);
    }
    c.a[4] = c.movi(0xFFBB_61B0);
    diag_boot_screen_f7e0(c);
}

fn diag_boot_screen_f7b0(c: &mut Ctx) {
    c.a[4] = c.movi(0xFFBB_6170);
    diag_boot_screen_f7e0(c);
}

fn diag_boot_screen_f7e0(c: &mut Ctx) {
    if c.call(super::text::hw_info_str_cat, 0xFFB9_F810) {
        return;
    }
    c.a[0] = c.ld(0x010B_AC10, 0);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[1] = c.movk(0xF);
    if c.call(super::text::num_str_capped, 0xFFB9_F8B0) {
        return;
    }
    if c.call(super::text::hw_info_line_end, 0xFFB9_F8E0) {
        return;
    }
    c.a[0] = c.movi(0x010B_AFC0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F950;
    c.jump = Some(r);
}

pub fn diag_boot_screen_j(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x0087_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x202);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F9F0;
    c.jump = Some(r);
}

pub fn diag_boot_screen_k(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_6340);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFB9_FA60;
    c.jump = Some(r);
}

pub fn diag_boot_screen_l(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x00A0_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x606);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFB9_FB00;
    c.jump = Some(r);
}

pub fn diag_boot_screen_m(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_AD40, 1);
    c.a[1] = c.movi(0x000F_4240);
    if c.call(super::text::num_str_capped, 0xFFB9_FB90) {
        return;
    }
    if c.call(super::diag::diag_str_copy, 0xFFB9_FBC0) {
        return;
    }
    c.a[0] = c.movi(0x010B_AFC0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFB9_FC30;
    c.jump = Some(r);
}

pub fn diag_boot_screen_n(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x00AF_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x202);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFB9_FCD0;
    c.jump = Some(r);
}

pub fn diag_boot_screen_o(c: &mut Ctx) {
    if c.call(super::cmos::adj_verify, 0xFFB9_FD00) {
        return;
    }
    if c.cc(Cc::Eq) {
        return diag_boot_screen_0610(c);
    }
    c.a[0] = c.movi(0x21);
    if c.call(super::cmos::adj_get, 0xFFB9_FD70) {
        return;
    }
    c.a[5] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x20);
    if c.call(super::cmos::adj_get, 0xFFB9_FDD0) {
        return;
    }
    c.a[4] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x1F);
    if c.call(super::cmos::adj_get, 0xFFB9_FE30) {
        return;
    }
    c.a[3] = c.mov(c.a[0]);
    c.mmtm_sp(&[3, 4, 5]);
    if c.call(super::test::cmos_factory_reset, 0xFFB9_FE90) {
        return;
    }
    c.mmfm_sp(&[3, 4, 5]);
    c.cmp(c.a[3], 0xEDB0);
    if c.cc(Cc::Ne) {
        return diag_boot_screen_ffe0(c);
    }
    c.mmtm_sp(&[3, 4, 5]);
    c.a[1] = c.movi(0xEDB0);
    c.a[0] = c.movi(0x1F);
    if c.call(super::cmos::adj_set, 0xFFB9_FF90) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFB9_FFC0) {
        return;
    }
    c.mmfm_sp(&[3, 4, 5]);
    diag_boot_screen_ffe0(c);
}

fn diag_boot_screen_ffe0(c: &mut Ctx) {
    c.cmp(c.a[4], 0xEDB0);
    if c.cc(Cc::Ne) {
        return diag_boot_screen_0110(c);
    }
    c.mmtm_sp(&[3, 4, 5]);
    c.a[1] = c.movi(0xEDB0);
    c.a[0] = c.movi(0x20);
    if c.call(super::cmos::adj_set, 0xFFBA_00C0) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFBA_00F0) {
        return;
    }
    c.mmfm_sp(&[3, 4, 5]);
    diag_boot_screen_0110(c);
}

fn diag_boot_screen_0110(c: &mut Ctx) {
    c.cmp(c.a[5], 0xEDB0);
    if c.cc(Cc::Ne) {
        return diag_boot_screen_0240(c);
    }
    c.mmtm_sp(&[3, 4, 5]);
    c.a[1] = c.movi(0xEDB0);
    c.a[0] = c.movi(0x21);
    if c.call(super::cmos::adj_set, 0xFFBA_01F0) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFBA_0220) {
        return;
    }
    c.mmfm_sp(&[3, 4, 5]);
    diag_boot_screen_0240(c);
}

fn diag_boot_screen_0240(c: &mut Ctx) {
    if c.call(super::test::cmos_stats_clear_all, 0xFFBA_0270) {
        return;
    }
    c.a[13] = c.movk(0x1);
    if c.call(super::cmos::adj_verify, 0xFFBA_02B0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return diag_boot_screen_04f0(c);
    }
    c.a[0] = c.movi(0xFFBB_1CB0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0330;
    c.jump = Some(r);
}

pub fn diag_boot_screen_p(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x0032_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x101);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFBA_03D0;
    c.jump = Some(r);
}

pub fn diag_boot_screen_q(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_1D40);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0440;
    c.jump = Some(r);
}

pub fn diag_boot_screen_r(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x0041_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x101);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFBA_04E0;
    c.jump = Some(r);
}

pub fn diag_boot_screen_s(c: &mut Ctx) {
    diag_boot_screen_w(c);
}

fn diag_boot_screen_04f0(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_1B60);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0560;
    c.jump = Some(r);
}

pub fn diag_boot_screen_t(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x0032_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x101);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0600;
    c.jump = Some(r);
}

pub fn diag_boot_screen_u(c: &mut Ctx) {
    diag_boot_screen_w(c);
}

fn diag_boot_screen_0610(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_1E60);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0680;
    c.jump = Some(r);
}

pub fn diag_boot_screen_v(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x0032_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x707);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0720;
    c.jump = Some(r);
}

pub fn diag_boot_screen_w(c: &mut Ctx) {
    if c.call(super::misc::credits_get_checked, 0xFFBA_0750) {
        return;
    }
    if c.call(super::cmos::dsw_read_bits, 0xFFBA_0770) {
        return;
    }
    c.a[0] = c.and(c.a[0], 0x100);
    if c.cc(Cc::Ne) {
        return diag_boot_screen_08f0(c);
    }
    c.a[0] = c.movi(0xFFBB_18B0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0820;
    c.jump = Some(r);
}

pub fn diag_boot_screen_x(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x006E_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x202);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFBA_08C0;
    c.jump = Some(r);
}

pub fn diag_boot_screen_y(c: &mut Ctx) {
    if c.call(super::diag::diag_dip_coinage, 0xFFBA_08E0) {
        return;
    }
    diag_boot_screen_at_0a00(c);
}

fn diag_boot_screen_08f0(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_1970);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0960;
    c.jump = Some(r);
}

pub fn diag_boot_screen_z(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x006E_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x202);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0A00;
    c.jump = Some(r);
}

pub fn diag_boot_screen_at_0a00(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[0] = c.and(c.a[0], 0x0008_0000);
    if c.cc(Cc::Eq) {
        return diag_boot_screen_0ba0(c);
    }
    c.a[0] = c.movi(0xFFBB_17C0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0AF0;
    c.jump = Some(r);
}

pub fn diag_boot_screen_at_0af0(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x00CD_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x101);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0B90;
    c.jump = Some(r);
}

pub fn diag_boot_screen_at_0b90(c: &mut Ctx) {
    c.a[13] = c.movk(0x1);
    diag_boot_screen_0ba0(c);
}

fn diag_boot_screen_0ba0(c: &mut Ctx) {
    c.a[13] = c.mov(c.a[13]);
    if c.cc(Cc::Eq) {
        return diag_boot_screen_0fc0(c);
    }
    if c.call(super::test::menu_sound_move, 0xFFBA_0BF0) {
        return;
    }
    c.a[0] = c.movi(0xFFBB_1A10);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0C60;
    c.jump = Some(r);
}

pub fn diag_boot_screen_at_0c60(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x00E6_0000);
    c.a[2] = c.clr();
    c.a[3] = c.movi(0x101);
    c.b[6] = c.movi(0xFFB9_DE20);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0D00;
    c.jump = Some(r);
}

pub fn diag_boot_screen_at_0d00(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.and(c.a[0], 0x0024_7070);
    c.st_(0x010B_AAB0, 1, c.a[0]);
    c.a[0] = c.ld(0x0187_FFA0, 1);
    c.a[0] = c.and(c.a[0], 0x77);
    c.st_(0x010B_AAD0, 1, c.a[0]);
    diag_boot_screen_0e20(c);
}

fn diag_boot_screen_0e20(c: &mut Ctx) {
    loop {
        c.st_(0x0187_FFB0, 0, c.a[0]);
        c.a[0] = c.ld(0x0187_FF80, 1);
        c.a[1] = c.ld(0x010B_AAB0, 1);
        c.a[0] = c.and(c.a[0], 0x0024_7070);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Ne) {
            return diag_boot_screen_1060(c);
        }
        c.a[0] = c.ld(0x0187_FFA0, 1);
        c.a[0] = c.and(c.a[0], 0x77);
        c.a[1] = c.ld(0x010B_AAD0, 1);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Eq) {
            continue;
        }
        return diag_boot_screen_1060(c);
    }
}

fn diag_boot_screen_0fc0(c: &mut Ctx) {
    c.a[0] = c.movi(0x200);
    diag_boot_screen_0fe0(c);
}

fn diag_boot_screen_0fe0(c: &mut Ctx) {
    c.st_(0x0187_FFB0, 0, c.a[0]);
    c.b[6] = c.movi(0x1000);
    diag_boot_screen_1030(c);
}

fn diag_boot_screen_1030(c: &mut Ctx) {
    loop {
        c.b[6] = c.b[6].wrapping_sub(1);
        if c.b[6] != 0 {
            continue;
        }
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            return diag_boot_screen_0fe0(c);
        }
        return diag_boot_screen_1060(c);
    }
}

fn diag_boot_screen_1060(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_8170);
}

pub fn diag_text(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x38);
    c.b[3] = c.movi(0x1000);
    c.b[4] = c.clr();
    c.b[10] = c.lmo(c.b[3]);
    c.st_(0xC000_0140, 0, c.b[10]);
    c.b[9] = c.mov(c.a[3]);
    c.b[8] = c.clr();
    c.setf(8, false, 0);
    diag_text_dee0(c);
}

fn diag_text_dee0(c: &mut Ctx) {
    loop {
        let a = c.a[0];
        c.a[0] = c.a[0].wrapping_add(c.fsize(0));
        c.a[4] = c.ld(a, 0);
        if c.cc(Cc::Eq) {
            return diag_text_e0f0(c);
        }
        c.a[4] = c.sub(c.a[4], 0x20);
        c.a[4] = c.sll(c.a[4], 0x5);
        c.a[4] = c.add(c.a[4], 0xFFB9_C530);
        c.a[4] = c.ld(c.a[4], 1);
        let a = c.a[4];
        c.a[4] = c.a[4].wrapping_add(c.fsize(1));
        c.a[5] = c.ld(a, 1);
        c.b[7] = c.mov(c.a[5]);
        c.a[6] = c.clr();
        c.a[6] = c.movx(c.a[5], c.a[6]);
        c.a[6] = c.add(c.a[6], 0x7);
        c.a[6] = c.srl(c.a[6], 0x3);
        c.a[6] = c.sll(c.a[6], 0x3);
        c.b[1] = c.mov(c.a[6]);
        c.a[6] = c.ld(c.a[4], 1);
        c.b[0] = c.mov(c.a[6]);
        c.b[2] = c.mov(c.a[1]);
        c.pixblt_b_xy();
        c.a[6] = c.clr();
        c.a[2] = c.mov(c.a[2]);
        if c.cc(Cc::Eq) {
            return diag_text_e0b0(c);
        }
        c.a[6] = c.movy(c.a[5], c.a[6]);
        c.a[6] = c.srl(c.a[6], 0x10);
        c.a[6] = c.add(c.a[6], 0x1);
        c.a[6] = c.sll(c.a[6], 0x10);
        c.a[1] = c.add(c.a[1], c.a[6]);
        continue;
    }
}

fn diag_text_e0b0(c: &mut Ctx) {
    c.a[6] = c.movx(c.a[5], c.a[6]);
    c.a[6] = c.add(c.a[6], 0x2);
    c.a[1] = c.add(c.a[1], c.a[6]);
    diag_text_dee0(c);
}

fn diag_text_e0f0(c: &mut Ctx) {
    c.setf(16, true, 0);
    let r = c.b[6];
    c.b[6] = 0xFFB9_E110;
    c.jump = Some(r);
}

pub fn pic_read_serial(c: &mut Ctx) {
    c.setf(8, false, 0);
    c.setf(32, false, 1);
    c.a[9] = c.movk(0x10);
    c.a[1] = c.movi(0x010B_AC60);
    c.a[8] = c.movk(0x10);
    c.st_(0x0160_0000, 0, c.a[8]);
    pic_read_serial_efa0(c);
}

fn pic_read_serial_efa0(c: &mut Ctx) {
    c.setf(16, false, 0);
    c.a[8] = c.clr();
    c.st_(0x0160_0000, 0, c.a[8]);
    c.a[2] = c.movi(0x000F_4240);
    pic_read_serial_f020(c);
}

fn pic_read_serial_f020(c: &mut Ctx) {
    loop {
        c.a[2] = c.mov(c.a[2]);
        if c.cc(Cc::Eq) {
            return pic_read_serial_00f0(c);
        }
        c.st_(0x0187_FFB0, 0, c.a[8]);
        c.a[8] = c.ld(0x0187_FFC0, 0);
        c.a[2] = c.sub(c.a[2], 0x1);
        c.btst(c.a[8], 0xC);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.setf(8, false, 0);
        c.a[0] = c.ld(0x0160_0000, 0);
        c.st_(c.a[1], 0, c.a[0]);
        c.a[1] = c.a[1].wrapping_add(c.fsize(0));
        c.a[8] = c.movk(0x10);
        c.setf(16, false, 0);
        c.st_(0x0160_0000, 0, c.a[8]);
        c.a[2] = c.movi(0x000F_4240);
        return pic_read_serial_f1c0(c);
    }
}

fn pic_read_serial_f1c0(c: &mut Ctx) {
    loop {
        c.a[2] = c.mov(c.a[2]);
        if c.cc(Cc::Eq) {
            return pic_read_serial_00f0(c);
        }
        c.st_(0x0187_FFB0, 0, c.a[8]);
        c.a[8] = c.ld(0x0187_FFC0, 0);
        c.a[2] = c.sub(c.a[2], 0x1);
        c.btst(c.a[8], 0xC);
        if c.cc(Cc::Eq) {
            continue;
        }
        c.a[9] = c.a[9].wrapping_sub(1);
        if c.a[9] != 0 {
            return pic_read_serial_efa0(c);
        }
        c.a[4] = c.clr();
        c.a[5] = c.clr();
        c.setf(8, false, 0);
        c.a[10] = c.movi(0x010B_AC60);
        c.a[10] = c.add(c.a[10], 0x60);
        let a = c.a[10];
        c.a[10] = c.a[10].wrapping_add(c.fsize(0));
        c.a[4] = c.ld(a, 0);
        c.a[5] = c.ld(c.a[10], 0);
        c.setf(24, false, 0);
        c.a[7] = c.clr();
        c.a[10] = c.movi(0x010B_AC60);
        c.a[7] = c.ld(c.a[10], 0);
        c.a[7] = c.sub(c.a[7], 0x3D74);
        c.a[0] = c.movi(0x245);
        c.a[7] = c.divu_odd(c.a[0], c.a[7]);
        c.a[7] = c.sub(c.a[7], c.a[4]);
        c.b[6] = c.movi(0xFFBB_ED20);
        let r = c.b[6];
        c.b[6] = 0xFFBB_F450;
        c.jump = Some(r);
        return;
    }
}

pub fn pic_read_serial_b(c: &mut Ctx) {
    c.setf(4, false, 0);
    c.a[3] = c.srl(c.a[3], 0x4);
    c.a[0] = c.mov(c.a[3]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[10] = c.movi(0x010B_ACE0);
    c.a[10] = c.add(c.a[10], 0x14);
    c.st_(c.a[10], 0, c.a[0]);
    c.a[3] = c.srl(c.a[3], 0x4);
    c.a[0] = c.mov(c.a[3]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[10] = c.movi(0x010B_ACE0);
    c.a[10] = c.add(c.a[10], 0xC);
    c.st_(c.a[10], 0, c.a[0]);
    c.a[10] = c.movi(0x010B_AC60);
    c.a[10] = c.add(c.a[10], 0x18);
    c.a[7] = c.ld(c.a[10], 1);
    c.a[7] = c.sub(c.a[7], 0x0071_E259);
    c.a[0] = c.movi(0x107F);
    c.a[7] = c.divu_odd(c.a[0], c.a[7]);
    c.a[7] = c.sub(c.a[7], c.a[5]);
    c.a[7] = c.sub(c.a[7], c.a[5]);
    c.a[7] = c.sub(c.a[7], c.a[4]);
    c.b[6] = c.movi(0xFFBB_ED20);
    let r = c.b[6];
    c.b[6] = 0xFFBB_F6E0;
    c.jump = Some(r);
}

pub fn pic_read_serial_c(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[3]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[10] = c.movi(0x010B_ACE0);
    c.a[10] = c.add(c.a[10], 0x18);
    c.st_(c.a[10], 0, c.a[0]);
    c.a[3] = c.srl(c.a[3], 0x4);
    c.a[0] = c.mov(c.a[3]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[10] = c.movi(0x010B_ACE0);
    c.a[10] = c.add(c.a[10], 0x20);
    c.st_(c.a[10], 0, c.a[0]);
    c.a[3] = c.srl(c.a[3], 0x4);
    c.a[0] = c.mov(c.a[3]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[10] = c.movi(0x010B_ACE0);
    c.st_(c.a[10], 0, c.a[0]);
    c.a[3] = c.srl(c.a[3], 0x8);
    c.a[0] = c.mov(c.a[3]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[10] = c.movi(0x010B_ACE0);
    c.a[10] = c.add(c.a[10], 0x8);
    c.st_(c.a[10], 0, c.a[0]);
    c.setf(24, false, 0);
    c.a[10] = c.movi(0x38);
    c.a[10] = c.add(c.a[10], 0x010B_AC60);
    c.a[7] = c.ld(c.a[10], 0);
    c.a[7] = c.sub(c.a[7], 0x0001_F3F0);
    c.a[0] = c.movi(0x1BCD);
    c.a[7] = c.divu_odd(c.a[0], c.a[7]);
    c.a[7] = c.sub(c.a[7], c.a[5]);
    c.a[7] = c.sub(c.a[7], c.a[5]);
    c.a[7] = c.sub(c.a[7], c.a[5]);
    c.a[7] = c.sub(c.a[7], c.a[5]);
    c.a[7] = c.sub(c.a[7], c.a[5]);
    c.b[6] = c.movi(0xFFBB_ED20);
    let r = c.b[6];
    c.b[6] = 0xFFBB_FAB0;
    c.jump = Some(r);
}

pub fn pic_read_serial_d(c: &mut Ctx) {
    c.setf(4, false, 0);
    c.a[0] = c.mov(c.a[3]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[10] = c.movi(0x010B_ACE0);
    c.a[10] = c.add(c.a[10], 0x10);
    c.st_(c.a[10], 0, c.a[0]);
    c.a[3] = c.srl(c.a[3], 0x4);
    c.a[0] = c.mov(c.a[3]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[10] = c.movi(0x010B_ACE0);
    c.a[10] = c.add(c.a[10], 0x1C);
    c.st_(c.a[10], 0, c.a[0]);
    c.a[3] = c.srl(c.a[3], 0x4);
    c.a[0] = c.mov(c.a[3]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[10] = c.movi(0x010B_ACE0);
    c.a[10] = c.add(c.a[10], 0x4);
    c.st_(c.a[10], 0, c.a[0]);
    c.setf(16, false, 0);
    c.a[10] = c.movi(0x50);
    c.a[10] = c.add(c.a[10], 0x010B_AC60);
    c.a[0] = c.ld(c.a[10], 0);
    c.a[1] = c.ld(c.a[10], 0);
    c.a[1] = c.sll(c.a[1], 0x8);
    c.a[0] = c.srl(c.a[0], 0x8);
    c.a[0] = c.and(c.a[0], 0xFF);
    c.a[1] = c.and(c.a[1], 0xFF00);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.st_(0x010B_AD20, 1, c.a[0]);
    c.setf(4, false, 0);
    c.a[10] = c.movi(0x010B_ACE0);
    c.a[10] = c.add(c.a[10], 0xC);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    c.a[0] = c.sll(c.a[0], 0x4);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.a[0] = c.sll(c.a[0], 0x4);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.a[0] = c.sll(c.a[0], 0x4);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.a[0] = c.sll(c.a[0], 0x4);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.a[0] = c.sll(c.a[0], 0x4);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.b[6] = c.movi(0xFFBB_EE20);
    let r = c.b[6];
    c.b[6] = 0xFFBB_FF60;
    c.jump = Some(r);
}

pub fn pic_read_serial_e(c: &mut Ctx) {
    c.st_(0x010B_AD40, 1, c.a[2]);
    c.setf(4, false, 0);
    c.a[10] = c.movi(0x010B_ACE0);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    c.a[0] = c.sll(c.a[0], 0x4);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.a[0] = c.sll(c.a[0], 0x4);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.b[6] = c.movi(0xFFBB_EE20);
    let r = c.b[6];
    c.b[6] = 0xFFBC_0080;
    c.jump = Some(r);
}

pub fn pic_read_serial_f(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.cmp(c.a[2], 0x210);
    if c.cc(Cc::Eq) {
        return pic_read_serial_0110(c);
    }
    c.cmp(c.a[2], 0x1CF);
    if c.cc(Cc::Eq) {
        return pic_read_serial_0110(c);
    }
    pic_read_serial_00f0(c);
}

fn pic_read_serial_00f0(c: &mut Ctx) {
    loop {
        continue;
    }
}

fn pic_read_serial_0110(c: &mut Ctx) {
    c.setf(8, false, 0);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x10);
    c.a[2] = c.movi(0x010B_AC60);
    pic_read_serial_0180(c);
}

fn pic_read_serial_0180(c: &mut Ctx) {
    loop {
        c.st_(c.a[2], 0, c.a[0]);
        c.a[2] = c.a[2].wrapping_add(c.fsize(0));
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        c.a[1] = c.movi(0x8);
        c.a[2] = c.movi(0x010B_ACE0);
        return pic_read_serial_01f0(c);
    }
}

fn pic_read_serial_01f0(c: &mut Ctx) {
    loop {
        c.st_(c.a[2], 0, c.a[0]);
        c.a[2] = c.a[2].wrapping_add(c.fsize(0));
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        c.setf(16, true, 0);
        c.setf(32, false, 1);
        c.a[2] = c.ld(0x010B_AD20, 1);
        c.a[1] = c.mov(c.a[2]);
        c.a[1] = c.sub(c.a[1], 0x1);
        c.a[0] = c.movi(0x174);
        c.a[1] = c.divu_odd(c.a[0], c.a[1]);
        c.a[3] = c.movi(0x174);
        c.a[3] = c.mpyu(c.a[1], c.a[3]) as u32;
        c.a[2] = c.sub(c.a[2], c.a[3]);
        c.a[1] = c.add(c.a[1], 0x50);
        c.st_(0x010B_ADA0, 1, c.a[1]);
        c.a[0] = c.mov(c.a[2]);
        c.a[1] = c.movi(0x1F);
        c.a[0] = c.modu(c.a[1], c.a[0]);
        c.st_(0x010B_AD80, 1, c.a[0]);
        c.a[1] = c.mov(c.a[2]);
        c.a[1] = c.sub(c.a[1], 0x1);
        c.a[0] = c.movi(0x1F);
        c.a[1] = c.divu_odd(c.a[0], c.a[1]);
        c.a[1] = c.add(c.a[1], 0x1);
        c.st_(0x010B_AD60, 1, c.a[1]);
        return;
    }
}

pub fn diag_boot_screen_rf0c0(c: &mut Ctx) {
    c.dint();
    c.a[14] = c.clr();
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.a[1] = c.movi(0x1880);
    c.st_(0x0105_BB10, 0, c.a[1]);
    c.st_(0x01B0_0000, 0, c.a[1]);
    c.a[13] = c.clr();
    c.b[5] = c.movi(0xFFBA_1090);
    let r = c.b[5];
    c.b[5] = 0xFFB9_EF50;
    c.jump = Some(r);
}

pub fn diag_boot_screen_rf0c0_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_60C0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F130;
    c.jump = Some(r);
}

fn diag_boot_screen_rf0c0_f280(c: &mut Ctx) {
    loop {
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        c.a[1] = c.movi(0x20);
        c.st_(c.a[0], 0, c.a[1]);
        c.a[1] = c.movi(0x2710);
        return diag_boot_screen_rf0c0_f2e0(c);
    }
}

fn diag_boot_screen_rf0c0_f2e0(c: &mut Ctx) {
    loop {
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        c.a[3] = c.mov(c.a[1]);
        if c.call(sound_send, 0xFFB9_F330) {
            return;
        }
        c.st_(0x0187_FFB0, 0, c.a[0]);
        c.a[1] = c.movi(0x0026_25A0);
        return diag_boot_screen_rf0c0_f390(c);
    }
}

fn diag_boot_screen_rf0c0_f390(c: &mut Ctx) {
    loop {
        c.st_(0x0187_FFB0, 0, c.a[0]);
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        c.a[3] = c.clr();
        c.st_(0x0106_2100, 0, c.a[3]);
        c.a[3] = c.movi(0x3E7);
        if c.call(sound_send, 0xFFB9_F460) {
            return;
        }
        c.a[2] = c.movi(0x000F_4240);
        return diag_boot_screen_rf0c0_f490(c);
    }
}

fn diag_boot_screen_rf0c0_f490(c: &mut Ctx) {
    loop {
        c.stb(0x0187_FFB0, c.a[0]);
        c.a[1] = c.ld(0x0187_FFC0, 0);
        c.btst(c.a[1], 0xA);
        if c.cc(Cc::Eq) {
            return diag_boot_screen_rf0c0_f640(c);
        }
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] != 0 {
            continue;
        }
        return diag_boot_screen_rf0c0_f520(c);
    }
}

fn diag_boot_screen_rf0c0_f520(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_6200);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F590;
    c.jump = Some(r);
}

fn diag_boot_screen_rf0c0_f640(c: &mut Ctx) {
    c.a[0] = c.ld(0x0168_0000, 0);
    c.st_(0x010B_AC10, 0, c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.and(c.a[1], 0xFF);
    c.cmp(c.a[1], 0xFF);
    if c.cc(Cc::Eq) {
        return diag_boot_screen_rf0c0_f520(c);
    }
    c.a[1] = c.and(c.a[1], 0xF0);
    c.cmp(c.a[1], 0xD0);
    if c.cc(Cc::Eq) {
        return diag_boot_screen_rf0c0_f7b0(c);
    }
    c.a[4] = c.movi(0xFFBB_61B0);
    diag_boot_screen_rf0c0_f7e0(c);
}

fn diag_boot_screen_rf0c0_f7b0(c: &mut Ctx) {
    c.a[4] = c.movi(0xFFBB_6170);
    diag_boot_screen_rf0c0_f7e0(c);
}

fn diag_boot_screen_rf0c0_f7e0(c: &mut Ctx) {
    if c.call(super::text::hw_info_str_cat, 0xFFB9_F810) {
        return;
    }
    c.a[0] = c.ld(0x010B_AC10, 0);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[1] = c.movk(0xF);
    if c.call(super::text::num_str_capped, 0xFFB9_F8B0) {
        return;
    }
    if c.call(super::text::hw_info_line_end, 0xFFB9_F8E0) {
        return;
    }
    c.a[0] = c.movi(0x010B_AFC0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFB9_F950;
    c.jump = Some(r);
}

fn diag_boot_screen_rf0c0_ffe0(c: &mut Ctx) {
    c.cmp(c.a[4], 0xEDB0);
    if c.cc(Cc::Ne) {
        return diag_boot_screen_rf0c0_0110(c);
    }
    c.mmtm_sp(&[3, 4, 5]);
    c.a[1] = c.movi(0xEDB0);
    c.a[0] = c.movi(0x20);
    if c.call(super::cmos::adj_set, 0xFFBA_00C0) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFBA_00F0) {
        return;
    }
    c.mmfm_sp(&[3, 4, 5]);
    diag_boot_screen_rf0c0_0110(c);
}

fn diag_boot_screen_rf0c0_0110(c: &mut Ctx) {
    c.cmp(c.a[5], 0xEDB0);
    if c.cc(Cc::Ne) {
        return diag_boot_screen_rf0c0_0240(c);
    }
    c.mmtm_sp(&[3, 4, 5]);
    c.a[1] = c.movi(0xEDB0);
    c.a[0] = c.movi(0x21);
    if c.call(super::cmos::adj_set, 0xFFBA_01F0) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFBA_0220) {
        return;
    }
    c.mmfm_sp(&[3, 4, 5]);
    diag_boot_screen_rf0c0_0240(c);
}

fn diag_boot_screen_rf0c0_0240(c: &mut Ctx) {
    if c.call(super::test::cmos_stats_clear_all, 0xFFBA_0270) {
        return;
    }
    c.a[13] = c.movk(0x1);
    if c.call(super::cmos::adj_verify, 0xFFBA_02B0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return diag_boot_screen_rf0c0_04f0(c);
    }
    c.a[0] = c.movi(0xFFBB_1CB0);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0330;
    c.jump = Some(r);
}

fn diag_boot_screen_rf0c0_04f0(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_1B60);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0560;
    c.jump = Some(r);
}

fn diag_boot_screen_rf0c0_0610(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_1E60);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0680;
    c.jump = Some(r);
}

fn diag_boot_screen_rf0c0_08f0(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBB_1970);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0960;
    c.jump = Some(r);
}

fn diag_boot_screen_rf0c0_0ba0(c: &mut Ctx) {
    c.a[13] = c.mov(c.a[13]);
    if c.cc(Cc::Eq) {
        return diag_boot_screen_rf0c0_0fc0(c);
    }
    if c.call(super::test::menu_sound_move, 0xFFBA_0BF0) {
        return;
    }
    c.a[0] = c.movi(0xFFBB_1A10);
    c.b[6] = c.movi(0xFFB9_E110);
    let r = c.b[6];
    c.b[6] = 0xFFBA_0C60;
    c.jump = Some(r);
}

fn diag_boot_screen_rf0c0_0e20(c: &mut Ctx) {
    loop {
        c.st_(0x0187_FFB0, 0, c.a[0]);
        c.a[0] = c.ld(0x0187_FF80, 1);
        c.a[1] = c.ld(0x010B_AAB0, 1);
        c.a[0] = c.and(c.a[0], 0x0024_7070);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Ne) {
            return diag_boot_screen_rf0c0_1060(c);
        }
        c.a[0] = c.ld(0x0187_FFA0, 1);
        c.a[0] = c.and(c.a[0], 0x77);
        c.a[1] = c.ld(0x010B_AAD0, 1);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Eq) {
            continue;
        }
        return diag_boot_screen_rf0c0_1060(c);
    }
}

fn diag_boot_screen_rf0c0_0fc0(c: &mut Ctx) {
    c.a[0] = c.movi(0x200);
    diag_boot_screen_rf0c0_0fe0(c);
}

fn diag_boot_screen_rf0c0_0fe0(c: &mut Ctx) {
    c.st_(0x0187_FFB0, 0, c.a[0]);
    c.b[6] = c.movi(0x1000);
    diag_boot_screen_rf0c0_1030(c);
}

fn diag_boot_screen_rf0c0_1030(c: &mut Ctx) {
    loop {
        c.b[6] = c.b[6].wrapping_sub(1);
        if c.b[6] != 0 {
            continue;
        }
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            return diag_boot_screen_rf0c0_0fe0(c);
        }
        return diag_boot_screen_rf0c0_1060(c);
    }
}

fn diag_boot_screen_rf0c0_1060(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_8170);
}

pub fn reset_hw_init(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if c.call(sound_reset_pulse, 0xFF81_CAD0) {
        return;
    }
    if c.call(video_regs_init, 0xFF81_CAF0) {
        return;
    }
    if c.call(io_init, 0xFF81_CB10) {
        return;
    }
    if super::call_ptr(c, 0xFF96_AD80, 0xFF81_CB40) {  // gsp_regs_init
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x01A0_0010, 0, c.a[0]);
    c.st_(0x01A0_0010, 0, c.a[0]);
    c.st_(0x01A0_0080, 0, c.a[0]);
    c.st_(0x0105_D7B0, 0, c.a[0]);
    c.st_(0x0106_3300, 0, c.a[0]);
    if c.call(vram_clear_all, 0xFF81_CC70) {
        return;
    }
    c.a[0] = c.movi(0x8126_1A8C);
    c.st_(0x0105_B950, 1, c.a[0]);
    c.a[0] = c.movi(0x400);
    c.a[0] = c.or(c.a[0], 0x4);
    c.st_(0xC000_0110, 0, c.a[0]);
    c.a[0] = c.movi(0x0105_BB10);
    c.st_(0x0105_B970, 1, c.a[0]);
    c.a[0] = c.movi(0x1880);
    c.st_(0x01B0_0000, 0, c.a[0]);
    c.st_(0x0105_BB10, 0, c.a[0]);
    if c.call(super::cmos::dip_options, 0xFF81_CE50) {
        return;
    }
    if c.call(super::process::process_init, 0xFF81_CE80) {
        return;
    }
    if super::call_ptr(c, 0xFF80_6050, 0xFF81_CEB0) {  // video_reset
        return;
    }
    c.mmfm_sp(&[0]);
}

pub fn gsp_regs_init(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.b[4] = c.movi(0x0);
    c.b[8] = c.movi(0x0);
    c.a[0] = c.movi(0x1000);
    c.b[1] = c.mov(c.a[0]);
    c.b[3] = c.mov(c.a[0]);
    c.a[0] = c.lmo(c.a[0]);
    c.st_(0xC000_0130, 0, c.a[0]);
    c.st_(0xC000_0140, 0, c.a[0]);
    c.mmfm_sp(&[0]);
}

pub fn video_reset(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.push(c.st);
    c.dint();
    c.a[0] = c.ld(0xC000_0110, 0);
    c.a[0] = c.and(c.a[0], 0xFFFF_FFFD);
    c.st_(0xC000_0110, 0, c.a[0]);
    c.popst();
    c.a[1] = c.movi(0xFF80_68A0);
    if c.call(super::misc::zero_words_list, 0xFF80_6190) {
        return;
    }
    c.a[1] = c.movi(0xFF80_69E0);
    if c.call(super::misc::zero_longs_list, 0xFF80_61F0) {
        return;
    }
    if c.call(blit_wait_idle, 0xFF80_6220) {
        return;
    }
    c.st_(0x01A0_0080, 0, c.a[0]);
    c.a[0] = c.movi(0xFFFF_FFFF);
    c.st_(0x0105_B990, 1, c.a[0]);
    c.st_(0x0105_B9B0, 1, c.a[0]);
    c.a[0] = c.ld(0x0187_FFA0, 1);
    c.st_(0x0105_B9D0, 1, c.a[0]);
    c.st_(0x0105_B9F0, 1, c.a[0]);
    c.a[1] = c.movi(0x001F_E000);
    c.a[14] = c.movi(0x3F3F_3F3F);
    c.b[0] = c.movi(0x200);
    video_reset_63e0(c);
}

fn video_reset_63e0(c: &mut Ctx) {
    loop {
        c.st_(c.a[1], 0, c.a[14]);
        c.a[1] = c.a[1].wrapping_add(c.fsize(0));
        c.b[0] = c.b[0].wrapping_sub(1);
        if c.b[0] != 0 {
            continue;
        }
        if c.call(super::palette::palette_init, 0xFF80_6430) {
            return;
        }
        c.a[0] = c.movk(0x1);
        c.st_(0x0106_2160, 0, c.a[0]);
        c.a[0] = c.movi(0xFFDD_6A90);
        if c.call(super::palette::palette_get, 0xFF80_64D0) {
            return;
        }
        c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
        if c.call(super::bg::bg_clear, 0xFF80_6520) {
            return;
        }
        c.mmtm_sp(&[0, 1, 2, 3]);
        c.a[3] = c.movi(0x166);
        c.a[0] = c.movi(0x0);
        c.st_(0x0106_08E0, 1, c.a[0]);
        c.st_(0x0106_0920, 1, c.a[0]);
        c.a[0] = c.movi(0x00FE_0190);
        c.st_(0x0106_0900, 1, c.a[0]);
        c.st_(0x0106_0940, 1, c.a[0]);
        c.a[1] = c.movi(0x0102_D6F0);
        c.st_(0x0101_F700, 1, c.a[1]);
        c.a[1] = c.movi(0x0102_D6F0);
        c.st_(0x0106_08C0, 1, c.a[1]);
        return video_reset_6730(c);
    }
}

fn video_reset_6730(c: &mut Ctx) {
    loop {
        c.a[2] = c.mov(c.a[1]);
        c.a[1] = c.add(c.a[1], 0x210);
        c.st_(c.a[2], 1, c.a[1]);
        c.a[3] = c.a[3].wrapping_sub(1);
        if c.a[3] != 0 {
            continue;
        }
        c.st_(c.a[2], 1, c.a[0]);
        c.mmfm_sp(&[0, 1, 2, 3]);
        return super::jump_ptr(c, 0xFF80_67B0);  // blit_regs_init
    }
}

pub fn sound_board_init(c: &mut Ctx) {
    c.a[0] = c.movi(0xF);
    if c.call(super::cmos::adj_get, 0xFF81_CF30) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    c.a[3] = c.movi(0x55AA);
    if c.call(sound_send, 0xFF81_CF90) {
        return;
    }
    c.a[3] = c.mov(c.a[10]);
    c.a[1] = c.mov(c.a[10]);
    c.a[1] = c.not(c.a[1]);
    c.a[1] = c.sll(c.a[1], 0x18);
    c.a[1] = c.srl(c.a[1], 0x18);
    c.a[3] = c.sll(c.a[3], 0x8);
    c.a[3] = c.or(c.a[3], c.a[1]);
    super::jump_ptr(c, 0xFFB5_A110);  // sound_send
}

pub fn obj_right_x_rd800(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 4, 7]);
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[7] = c.ld(c.a[8] + 0x1A0, 1);
    c.a[3] = c.movi(0xFFFF_EC78);
    obj_right_x_rd800_d6f0(c);
}

fn obj_right_x_rd800_d6f0(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[7] + 0x50, 0);
    c.a[4] = c.mov(c.a[0]);
    c.a[4] = c.sub(c.a[4], c.a[2]);
    c.a[2] = c.ld(c.a[7] + 0x20, 0);
    c.a[4] = c.add(c.a[4], c.a[2]);
    c.cmp(c.a[4], c.a[3]);
    if c.cc(Cc::Le) {
        return obj_right_x_rd800_d790(c);
    }
    c.a[3] = c.mov(c.a[4]);
    obj_right_x_rd800_d790(c);
}

fn obj_right_x_rd800_d790(c: &mut Ctx) {
    c.a[7] = c.add(c.a[7], 0x70);
    c.a[2] = c.ld(c.a[7], 1);
    if c.cc(Cc::Ne) {
        return obj_right_x_rd800_d6f0(c);
    }
    c.mmfm_sp(&[0, 1, 2, 4, 7]);
}

pub fn obj_right_x_rd800_b(c: &mut Ctx) {
    if c.call(super::menu::attract_crash_check, 0xFF9B_D820) {
        return;
    }
    obj_right_x_rd800_c(c);
}

pub fn obj_right_x_rd800_c(c: &mut Ctx) {
    if c.call(super::hud::attract_vars, 0xFF9B_D840) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_0960, 0, c.a[0]);
    obj_right_x_rd800_d880(c);
}

fn obj_right_x_rd800_d880(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9B_D880, 0xFF9B_F300);  // attract_advisory
}

pub fn obj_right_x_rd800_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    obj_right_x_rd800_d900(c);
}

fn obj_right_x_rd800_d900(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    super::pstk_call(c, 0xFF9B_D910, 0xFF9B_FB10);  // attract_presents
}

pub fn obj_right_x_rd800_e(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9B_D980, 0xFF9B_FEC0);  // midway_presents
}

pub fn obj_right_x_rd800_f(c: &mut Ctx) {
    if c.call(super::obj::frame_task_on, 0xFF9B_DA20) {
        return;
    }
    super::pstk_call(c, 0xFF9B_DA20, 0xFF9B_DF80);  // attract_demo_fights
}

pub fn obj_right_x_rd800_g(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9B_DA90, 0xFF9B_EED0);  // attract_knowledge
}

pub fn obj_right_x_rd800_h(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9B_DB00, 0xFFB6_8EC0);  // streaks_screen
}

pub fn obj_right_x_rd800_i(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9B_DB70, 0xFF9C_0440);  // attract_vs_fight
}

pub fn obj_right_x_rd800_j(c: &mut Ctx) {
    c.a[0] = c.movk(0xF);
    super::pstk_call(c, 0xFF9B_DBF0, 0xFF9C_1860);  // attract_bio
}

pub fn obj_right_x_rd800_k(c: &mut Ctx) {
    c.a[0] = c.movk(0x10);
    super::pstk_call(c, 0xFF9B_DC70, 0xFF9C_1860);  // attract_bio
}

pub fn obj_right_x_rd800_l(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9B_DCE0, 0xFFB6_8EC0);  // streaks_screen
}

pub fn obj_right_x_rd800_m(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9B_DD50, 0xFF9C_0440);  // attract_vs_fight
}

pub fn obj_right_x_rd800_n(c: &mut Ctx) {
    c.a[0] = c.movk(0x13);
    super::pstk_call(c, 0xFF9B_DDD0, 0xFF9C_1860);  // attract_bio
}

pub fn obj_right_x_rd800_o(c: &mut Ctx) {
    c.a[0] = c.movk(0x12);
    super::pstk_call(c, 0xFF9B_DE50, 0xFF9C_1860);  // attract_bio
}

pub fn obj_right_x_rd800_p(c: &mut Ctx) {
    c.a[0] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return obj_right_x_rd800_d900(c);
    }
    if c.call(super::sound::sound_send_clear, 0xFF9B_DF30) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2100, 0, c.a[0]);
    obj_right_x_rd800_d880(c);
}

pub fn display_restart_effc(c: &mut Ctx) {
    c.a[6] = c.clr();
    c.st_(0x0106_2160, 0, c.a[6]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    if c.call(super::obj::frame_task_off, 0xFF9C_21A0) {
        return;
    }
    c.a[0] = c.clr();
    c.a[0] = c.not(c.a[0]);
    c.st_(0x0105_D810, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_2150, 0xFF9C_2220) {  // display_start_effc
        return;
    }
    c.a[1] = c.movi(0x38);
    c.st_(0x0105_D7C0, 1, c.a[1]);
    c.a[0] = c.movi(0x00FD_0000);
    c.st_(0x01A0_00C0, 1, c.a[0]);
    c.mmfm_sp(&[8]);
}

pub fn display_start_effc(c: &mut Ctx) {
    c.a[0] = c.movi(0xEFFC);
    super::jump_ptr(c, 0xFF9B_21C0);
}

pub fn display_start_fffc(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFC);
    display_start_fffc_b(c);
}

pub fn display_start_fffc_b(c: &mut Ctx) {
    c.st_(0xC000_0090, 0, c.a[0]);
}

pub fn text_draw_18001_rc980(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.movi(0x0001_8001);
    text_draw_18001_rc980_b(c);
}

pub fn text_draw_18001_rc980_b(c: &mut Ctx) {
    c.a[4] = c.movi(0x8002);
    text_draw_18001_rc980_c(c);
}

pub fn text_draw_18001_rc980_c(c: &mut Ctx) {
    c.b[0] = c.clr();
    c.st_(0x010B_A410, 0, c.b[0]);
    c.btst(c.a[14], 0xF);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_ca20(c);
    }
    c.b[0] = c.movk(0x1);
    text_draw_18001_rc980_ca20(c);
}

fn text_draw_18001_rc980_ca20(c: &mut Ctx) {
    c.st_(0x010B_A400, 0, c.b[0]);
    if c.call(super::text::font_spacing, 0xFFB6_CA70) {
        return;
    }
    c.a[3] = c.mov(c.a[9]);
    if c.call(super::text::text_justify, 0xFFB6_CAA0) {
        return;
    }
    c.btst(c.a[14], 0x10);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_d(c);
    }
    c.cmp(c.a[11], 0xFFB6_4D90);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_cb40(c);
    }
    c.cmp(c.a[11], 0xFFB6_41F0);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_d(c);
    }
    text_draw_18001_rc980_cb40(c);
}

fn text_draw_18001_rc980_cb40(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movi(0xFFDD_7450);
    if c.call(super::palette::palette_get, 0xFFB6_CBB0) {
        return;
    }
    c.a[5] = c.mov(c.a[0]);
    c.mmfm_sp(&[0]);
    text_draw_18001_rc980_d(c);
}

pub fn text_draw_18001_rc980_d(c: &mut Ctx) {
    loop {
        c.a[7] = c.ldb(c.a[8]);
        c.a[7] = c.sll(c.a[7], 0x18);
        c.a[7] = c.srl(c.a[7], 0x18);
        if c.cc(Cc::Eq) {
            return text_draw_18001_rc980_e1a0(c);
        }
        c.a[8] = c.add(c.a[8], 0x8);
        c.b[0] = c.clr();
        c.cmp(c.a[7], 0x20);
        if c.cc(Cc::Hi) {
            return text_draw_18001_rc980_d280(c);
        }
        if c.cc(Cc::Lo) {
            return text_draw_18001_rc980_cd90(c);
        }
        c.a[7] = c.clr();
        c.b[2] = c.mov(c.a[9]);
        c.a[7] = c.movx(c.a[6], c.a[7]);
        c.a[9] = c.addxy(c.a[9], c.a[7]);
        c.a[9] = c.addxy(c.a[9], c.a[10]);
        c.b[1] = c.ld(0x010B_A410, 0);
        if c.cc(Cc::Eq) {
            continue;
        }
        c.b[0] = c.mov(c.b[2]);
        c.b[2] = c.mov(c.a[9]);
        c.a[9] = c.mov(c.b[0]);
        c.b[0] = c.movk(0x1);
        c.a[7] = c.movi(0x61);
        return text_draw_18001_rc980_d280(c);
    }
}

fn text_draw_18001_rc980_cd90(c: &mut Ctx) {
    c.cmp(c.a[7], 0x1);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_cde0(c);
    }
    let a = c.a[8];
    c.a[8] = c.a[8].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_cde0(c: &mut Ctx) {
    c.cmp(c.a[7], 0x2);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_ce50(c);
    }
    let a = c.a[8];
    c.a[8] = c.a[8].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[1] = c.sll(c.a[1], 0x10);
    c.a[5] = c.movy(c.a[1], c.a[5]);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_ce50(c: &mut Ctx) {
    c.cmp(c.a[7], 0x3);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_cea0(c);
    }
    let a = c.a[8];
    c.a[8] = c.a[8].wrapping_add(c.fsize(0));
    c.a[4] = c.ld(a, 0);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_cea0(c: &mut Ctx) {
    c.cmp(c.a[7], 0x4);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_cf10(c);
    }
    let a = c.a[8];
    c.a[8] = c.a[8].wrapping_add(c.fsize(1));
    c.a[11] = c.ld(a, 1);
    if c.call(super::text::font_spacing, 0xFFB6_CF00) {
        return;
    }
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_cf10(c: &mut Ctx) {
    c.cmp(c.a[7], 0x5);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_cf60(c);
    }
    let a = c.a[8];
    c.a[8] = c.a[8].wrapping_add(c.fsize(1));
    c.a[9] = c.ld(a, 1);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_cf60(c: &mut Ctx) {
    c.cmp(c.a[7], 0x6);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_cfb0(c);
    }
    let a = c.a[8];
    c.a[8] = c.a[8].wrapping_add(c.fsize(1));
    c.a[10] = c.ld(a, 1);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_cfb0(c: &mut Ctx) {
    c.cmp(c.a[7], 0xD);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_d060(c);
    }
    c.a[9] = c.mov(c.a[3]);
    c.a[7] = c.clr();
    c.a[7] = c.movy(c.a[6], c.a[7]);
    c.a[9] = c.addxy(c.a[9], c.a[7]);
    c.a[3] = c.mov(c.a[9]);
    if c.call(super::text::text_justify, 0xFFB6_D050) {
        return;
    }
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_d060(c: &mut Ctx) {
    c.cmp(c.a[7], 0x7);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_d0c0(c);
    }
    let a = c.a[8];
    c.a[8] = c.a[8].wrapping_add(c.fsize(1));
    c.a[1] = c.ld(a, 1);
    c.a[9] = c.addxy(c.a[9], c.a[1]);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_d0c0(c: &mut Ctx) {
    c.cmp(c.a[7], 0x8);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_d170(c);
    }
    c.a[1] = c.mov(c.a[0]);
    let a = c.a[8];
    c.a[8] = c.a[8].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    if c.call(super::palette::palette_get, 0xFFB6_D140) {
        return;
    }
    c.a[5] = c.movx(c.a[0], c.a[5]);
    c.a[0] = c.mov(c.a[1]);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_d170(c: &mut Ctx) {
    c.cmp(c.a[7], 0xA);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_d1f0(c);
    }
    c.b[0] = c.movk(0x1);
    c.st_(0x010B_A410, 0, c.b[0]);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_d1f0(c: &mut Ctx) {
    c.cmp(c.a[7], 0xB);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_d270(c);
    }
    c.b[0] = c.clr();
    c.st_(0x010B_A410, 0, c.b[0]);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_d270(c: &mut Ctx) {
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_d280(c: &mut Ctx) {
    c.mmtm_sp(&[0, 2, 3, 4, 6, 10, 14]);
    c.a[1] = c.mov(c.a[11]);
    c.a[7] = c.sub(c.a[7], 0x21);
    c.a[7] = c.sll(c.a[7], 0x5);
    c.a[1] = c.add(c.a[1], c.a[7]);
    c.a[1] = c.ld(c.a[1], 1);
    if c.call(super::image::image_blit_regs, 0xFFB6_D330) {
        return;
    }
    if c.call(super::image::image_clip_setup, 0xFFB6_D360) {
        return;
    }
    c.btst(c.a[14], 0x10);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_dce0(c);
    }
    if c.call(super::objlist::obj_alloc, 0xFFB6_D3C0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_e020(c);
    }
    c.btst(c.a[14], 0x11);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_d440(c);
    }
    c.a[14] = c.movi(0x1);
    c.st_(c.a[0] + 0x160, 0, c.a[14]);
    text_draw_18001_rc980_d440(c);
}

fn text_draw_18001_rc980_d440(c: &mut Ctx) {
    c.st_(c.a[0] + 0x1A0, 1, c.a[1]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[14] = c.movi(0xFFDD_7450);
    c.cmp(c.a[11], 0xFFB6_3650);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_d5d0(c);
    }
    c.a[14] = c.mov(c.a[5]);
    c.a[14] = c.srl(c.a[14], 0x10);
    c.st_(c.a[0] + 0x150, 0, c.a[14]);
    c.a[14] = c.ld(c.a[1] + 0x60, 0);
    c.a[4] = c.srl(c.a[4], 0x4);
    c.a[4] = c.sll(c.a[4], 0x4);
    c.a[14] = c.or(c.a[14], 0x8008);
    c.a[4] = c.or(c.a[4], c.a[14]);
    c.a[14] = c.movi(0xFFDD_6A90);
    text_draw_18001_rc980_d5d0(c);
}

fn text_draw_18001_rc980_d5d0(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[14]);
    if c.call(super::palette::palette_get, 0xFFB6_D610) {
        return;
    }
    c.a[14] = c.mov(c.a[0]);
    c.mmfm_sp(&[0]);
    c.st_(c.a[0] + 0x140, 0, c.a[14]);
    c.cmp(c.a[11], 0xFFB6_3650);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_d700(c);
    }
    c.a[14] = c.ld(c.a[1] + 0x60, 0);
    c.a[14] = c.or(c.a[14], 0x8002);
    c.a[4] = c.or(c.a[4], c.a[14]);
    text_draw_18001_rc980_d700(c);
}

fn text_draw_18001_rc980_d700(c: &mut Ctx) {
    c.st_(c.a[0] + 0x120, 1, c.a[2]);
    c.st_(c.a[0] + 0x100, 1, c.a[3]);
    c.st_(c.a[0] + 0xF0, 0, c.a[4]);
    c.a[14] = c.clr();
    c.st_(c.a[0] + 0x40, 1, c.a[14]);
    c.st_(c.a[0] + 0x60, 1, c.a[14]);
    c.st_(c.a[0] + 0x80, 1, c.a[14]);
    c.st_(c.a[0] + 0xA0, 1, c.a[14]);
    c.st_(c.a[0] + 0xC0, 1, c.a[14]);
    c.a[14] = c.movi(0x801);
    c.st_(c.a[0] + 0x1C0, 0, c.a[14]);
    c.a[14] = c.mov(c.a[9]);
    c.st_(c.a[0] + 0x90, 0, c.a[9]);
    c.a[6] = c.srl(c.a[6], 0x10);
    c.a[6] = c.movy(c.a[7], c.a[6]);
    c.a[14] = c.subxy(c.a[14], c.a[6]);
    c.st_(c.a[0] + 0x90, 0, c.a[14]);
    c.a[14] = c.srl(c.a[14], 0x10);
    c.st_(c.a[0] + 0xB0, 0, c.a[14]);
    c.a[14] = c.movk(0x1);
    c.st_(c.a[0] + 0xC0, 1, c.a[14]);
    c.b[0] = c.mov(c.b[0]);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_d980(c);
    }
    if c.call(super::objlist::obj_insert_list1, 0xFFB6_D980) {
        return;
    }
    text_draw_18001_rc980_d980(c);
}

fn text_draw_18001_rc980_d980(c: &mut Ctx) {
    c.a[14] = c.ld(0x010B_A400, 0);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_dcd0(c);
    }
    c.a[14] = c.mov(c.a[0]);
    if c.call(super::objlist::obj_alloc, 0xFFB6_DA00) {
        return;
    }
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_e020(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.mov(c.a[14]);
    if c.call(super::obj::obj_copy_body, 0xFFB6_DA50) {
        return;
    }
    c.a[8] = c.movk(0x1);
    c.cmp(c.a[11], 0xFFB6_41F0);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_dab0(c);
    }
    c.a[8] = c.movk(0x1);
    text_draw_18001_rc980_dab0(c);
}

fn text_draw_18001_rc980_dab0(c: &mut Ctx) {
    c.a[14] = c.ld(c.a[0] + 0x90, 0);
    c.a[14] = c.add(c.a[14], c.a[8]);
    c.st_(c.a[0] + 0x90, 0, c.a[14]);
    c.a[14] = c.ld(c.a[0] + 0xB0, 0);
    c.a[14] = c.add(c.a[14], c.a[8]);
    c.st_(c.a[0] + 0xB0, 0, c.a[14]);
    c.a[14] = c.clr();
    c.st_(c.a[0] + 0xC0, 1, c.a[14]);
    c.a[14] = c.movi(0xF0F);
    c.st_(c.a[0] + 0x150, 0, c.a[14]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movi(0xFFDD_6A90);
    if c.call(super::palette::palette_get, 0xFFB6_DC30) {
        return;
    }
    c.a[14] = c.mov(c.a[0]);
    c.mmfm_sp(&[0]);
    c.st_(c.a[0] + 0x140, 0, c.a[14]);
    if c.call(super::objlist::obj_insert_list1, 0xFFB6_DCB0) {
        return;
    }
    c.mmfm_sp(&[8]);
    text_draw_18001_rc980_dcd0(c);
}

fn text_draw_18001_rc980_dcd0(c: &mut Ctx) {
    text_draw_18001_rc980_e020(c);
}

fn text_draw_18001_rc980_dce0(c: &mut Ctx) {
    c.cmp(c.a[11], 0xFFB6_4D90);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_dd60(c);
    }
    c.cmp(c.a[11], 0xFFB6_41F0);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_ddb0(c);
    }
    text_draw_18001_rc980_dd60(c);
}

fn text_draw_18001_rc980_dd60(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[1] + 0x60, 0);
    c.a[4] = c.or(c.a[4], 0x8002);
    text_draw_18001_rc980_ddb0(c);
}

fn text_draw_18001_rc980_ddb0(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[1]);
    c.a[1] = c.mov(c.a[5]);
    c.a[5] = c.mov(c.a[4]);
    c.a[4] = c.mov(c.a[3]);
    c.a[3] = c.mov(c.a[9]);
    c.a[6] = c.srl(c.a[6], 0x10);
    c.a[6] = c.movy(c.a[7], c.a[6]);
    c.a[3] = c.subxy(c.a[3], c.a[6]);
    c.a[14] = c.ld(0x010B_A400, 0);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_dfb0(c);
    }
    c.mmtm_sp(&[1, 3]);
    c.a[1] = c.movi(0x0F0F_0000);
    c.a[3] = c.add(c.a[3], 0x0001_0001);
    c.cmp(c.a[11], 0xFFB6_3650);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_df60(c);
    }
    c.a[3] = c.add(c.a[3], 0x0001_0001);
    text_draw_18001_rc980_df60(c);
}

fn text_draw_18001_rc980_df60(c: &mut Ctx) {
    if c.call(blit_queue_add, 0xFFB6_DF90) {
        return;
    }
    c.mmfm_sp(&[1, 3]);
    text_draw_18001_rc980_dfb0(c);
}

fn text_draw_18001_rc980_dfb0(c: &mut Ctx) {
    c.b[0] = c.mov(c.b[0]);
    if c.cc(Cc::Ne) {
        return text_draw_18001_rc980_e000(c);
    }
    if c.call(blit_queue_add, 0xFFB6_E000) {
        return;
    }
    text_draw_18001_rc980_e000(c);
}

fn text_draw_18001_rc980_e000(c: &mut Ctx) {
    c.a[5] = c.mov(c.a[1]);
    c.a[1] = c.mov(c.a[10]);
    text_draw_18001_rc980_e020(c);
}

fn text_draw_18001_rc980_e020(c: &mut Ctx) {
    c.b[0] = c.mov(c.b[0]);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_e080(c);
    }
    c.a[9] = c.mov(c.b[2]);
    c.mmfm_sp(&[2, 3, 4, 6, 10, 14]);
    text_draw_18001_rc980_e0e0(c);
}

fn text_draw_18001_rc980_e080(c: &mut Ctx) {
    c.a[6] = c.ld(c.a[1], 0);
    c.a[9] = c.addxy(c.a[9], c.a[6]);
    c.mmfm_sp(&[2, 3, 4, 6, 10, 14]);
    c.a[9] = c.addxy(c.a[9], c.a[10]);
    text_draw_18001_rc980_e0e0(c);
}

fn text_draw_18001_rc980_e0e0(c: &mut Ctx) {
    let a = c.sp;
    c.sp = c.sp.wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return text_draw_18001_rc980_d(c);
    }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[0]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[3]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[4]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[5]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[6]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[14]); c.wl(a, v); }
    if c.call(super::process::process_sleep, 0xFFB6_E160) {
        return;
    }
    c.a[14] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[6] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[5] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[4] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[3] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    text_draw_18001_rc980_d(c);
}

fn text_draw_18001_rc980_e1a0(c: &mut Ctx) {
    c.a[8] = c.add(c.a[8], 0x8);
    c.a[6] = c.mov(c.a[5]);
    c.a[6] = c.srl(c.a[6], 0x10);
    super::pstk_ret(c, 0xFFB6_E1F0);
}

pub fn sound_call_r9290(c: &mut Ctx) {
    c.b[3] = c.ld(0x0106_2100, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFB5_A2A0);
    }
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB5_4F60);
    c.cmp(c.a[0], 0xFFB5_6560);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_c(c);
    }
    sound_call_r9290_b(c);
}

pub fn sound_call_r9290_b(c: &mut Ctx) {
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9290_c(c);
    }
    c.a[4] = c.mov(c.a[1]);
    c.a[1] = c.srl(c.a[1], 0x8);
    c.a[4] = c.sll(c.a[4], 0x18);
    c.a[4] = c.srl(c.a[4], 0x18);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[3] = c.ld(a, 0);
    c.a[5] = c.mov(c.a[1]);
    c.a[5] = c.srl(c.a[5], 0x4);
    c.a[5] = c.sll(c.a[5], 0xC);
    c.cmp(c.a[5], 0x3000);
    if c.cc(Cc::Ne) {
        return sound_call_r9290_8910(c);
    }
    c.a[5] = c.movi(0x010B_90B0);
    sound_call_r9290_8860(c);
}

fn sound_call_r9290_8860(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Eq) {
            return sound_call_r9290_91d0(c);
        }
        c.a[5] = c.add(c.a[5], 0x40);
        c.cmp(c.a[5], 0x010B_91F0);
        if c.cc(Cc::Ne) {
            continue;
        }
        return sound_call_r9290_8b90(c);
    }
}

fn sound_call_r9290_8910(c: &mut Ctx) {
    c.cmp(c.a[5], 0x4000);
    if c.cc(Cc::Ne) {
        return sound_call_r9290_8b90(c);
    }
    c.a[5] = c.mov(c.a[1]);
    c.a[5] = c.sll(c.a[5], 0x8);
    c.cmp(c.a[5], 0x4100);
    if c.cc(Cc::Ne) {
        return sound_call_r9290_8a00(c);
    }
    c.a[2] = c.ld(c.a[8] + 0x1C0, 0);
    c.cmp(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return sound_call_r9290_8a00(c);
    }
    c.a[1] = c.movi(0x42);
    sound_call_r9290_8a00(c);
}

fn sound_call_r9290_8a00(c: &mut Ctx) {
    c.b[0] = c.clr();
    c.b[0] = c.not(c.b[0]);
    c.a[2] = c.movi(0x010B_9080);
    c.a[5] = c.movi(0x010B_9070);
    sound_call_r9290_8a80(c);
}

fn sound_call_r9290_8a80(c: &mut Ctx) {
    loop {
        c.b[0] = c.add(c.b[0], 0x1);
        c.cmp(c.b[0], 0x5);
        if c.cc(Cc::Eq) {
            return sound_call_r9290_8b90(c);
        }
        c.a[2] = c.add(c.a[2], 0x40);
        c.a[5] = c.add(c.a[5], 0x40);
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.b[0] = c.sll(c.b[0], 0x5);
        c.b[0] = c.add(c.b[0], 0xFFB5_92D0);
        c.b[0] = c.ld(c.b[0], 1);
        c.jump = Some(c.b[0]);
        return;
    }
}

fn sound_call_r9290_8b90(c: &mut Ctx) {
    c.a[5] = c.movi(0x010B_90B0);
    c.a[2] = c.movi(0x010B_90C0);
    c.a[0] = c.ld(0x010B_90B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9290_9250(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[2] = c.movi(0x010B_9100);
    c.a[0] = c.ld(0x010B_90F0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9290_9240(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[2] = c.movi(0x010B_9140);
    c.a[0] = c.ld(0x010B_9130, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9290_9230(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[2] = c.movi(0x010B_9180);
    c.a[0] = c.ld(0x010B_9170, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9290_9220(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[2] = c.movi(0x010B_91C0);
    c.a[0] = c.ld(0x010B_91B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9290_9210(c);
    }
    c.a[14] = c.clr();
    c.a[5] = c.movi(0x010B_90B0);
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_90F0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_8f90(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[14] = c.movk(0x1);
    sound_call_r9290_8f90(c);
}

fn sound_call_r9290_8f90(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9130, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_9030(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[14] = c.movk(0x2);
    sound_call_r9290_9030(c);
}

fn sound_call_r9290_9030(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9170, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_90d0(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[14] = c.movk(0x3);
    sound_call_r9290_90d0(c);
}

fn sound_call_r9290_90d0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_91B0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_9170(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[14] = c.movk(0x4);
    sound_call_r9290_9170(c);
}

fn sound_call_r9290_9170(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], c.a[14]);
    c.a[2] = c.mov(c.a[5]);
    c.a[2] = c.add(c.a[2], 0x10);
    c.a[0] = c.ld(c.a[5], 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_9250(c);
    }
    sound_call_r9290_91d0(c);
}

fn sound_call_r9290_91d0(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
    c.setc(false);
}

fn sound_call_r9290_9210(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9290_9220(c);
}

fn sound_call_r9290_9220(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9290_9230(c);
}

fn sound_call_r9290_9230(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9290_9240(c);
}

fn sound_call_r9290_9240(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9290_9250(c);
}

fn sound_call_r9290_9250(c: &mut Ctx) {
    c.st_(c.a[5], 0, c.a[1]);
    c.st_(c.a[2], 0, c.a[4]);
    if c.call(sound_send, 0xFFB5_9290) {
        return;
    }
    sound_call_r9290_c(c);
}

pub fn sound_call_r9290_c(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
    c.setc(true);
}

pub fn attract_presents_rfbe0(c: &mut Ctx) {
    if c.call(super::sound::sound_send_clear, 0xFF9B_FB40) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9B_FB90) {
        return;
    }
    super::menu::attract_presents_b(c);
}

pub fn attract_presents_rfbe0_b(c: &mut Ctx) {
    if c.call(super::hud::hud_hide_all, 0xFF9B_FC00) {
        return;
    }
    c.a[9] = c.movi(0x0070_00C8);
    c.a[8] = c.movi(0xFF9C_03C0);
    super::pstk_call(c, 0xFF9B_FC60, 0xFFB6_2D70);  // text_style_a
}

pub fn bitmap_show(c: &mut Ctx) {
    // (For renderers: the page about to be drawn is a still picture.)
    crate::native::note_bitmap();
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[1] = c.sll(c.a[1], 0x4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.add(c.a[0], 0xFF96_B5E0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.cmp(c.a[1], 0x2);
    if c.cc(Cc::Ne) {
        return bitmap_show_b3a0(c);
    }
    c.a[1] = c.ld(0x0105_BB10, 0);
    c.a[1] = c.and(c.a[1], 0xFCFF);
    c.a[1] = c.or(c.a[1], 0x200);
    c.st_(0x01B0_0000, 0, c.a[1]);
    c.st_(0x0105_BB10, 0, c.a[1]);
    bitmap_show_b5c0(c);
}

fn bitmap_show_b3a0(c: &mut Ctx) {
    c.cmp(c.a[1], 0x1);
    if c.cc(Cc::Ne) {
        return bitmap_show_b4d0(c);
    }
    c.a[1] = c.ld(0x0105_BB10, 0);
    c.a[1] = c.and(c.a[1], 0xFCFF);
    c.a[1] = c.or(c.a[1], 0x100);
    c.st_(0x01B0_0000, 0, c.a[1]);
    c.st_(0x0105_BB10, 0, c.a[1]);
    bitmap_show_b5c0(c);
}

fn bitmap_show_b4d0(c: &mut Ctx) {
    c.cmp(c.a[1], 0x0);
    if c.cc(Cc::Ne) {
        return bitmap_show_b5c0(c);
    }
    c.a[1] = c.ld(0x0105_BB10, 0);
    c.a[1] = c.and(c.a[1], 0xFCFF);
    c.st_(0x01B0_0000, 0, c.a[1]);
    c.st_(0x0105_BB10, 0, c.a[1]);
    bitmap_show_b5c0(c);
}

fn bitmap_show_b5c0(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[0], 1);
    bitmap_show_b610(c);
}

fn bitmap_show_b610(c: &mut Ctx) {
    c.a[9] = c.clr();
    c.a[10] = c.add(c.a[10], 0x1C0);
    c.a[14] = c.ld(0x0105_D7C0, 1);
    c.cmp(c.a[14], 0x38);
    if c.cc(Cc::Eq) {
        return bitmap_show_b6d0(c);
    }
    c.a[10] = c.add(c.a[10], 0x0010_0000);
    bitmap_show_b6d0(c);
}

fn bitmap_show_b6d0(c: &mut Ctx) {
    loop {
        c.b[13] = c.mov(c.b[13]);
        if c.cc(Cc::Gt) {
            continue;
        }
        c.a[14] = c.ld(0x01A0_0010, 0);
        if c.cc(Cc::Mi) {
            continue;
        }
        if c.call(bitmap_header, 0xFF96_B750) {
            return;
        }
        if c.cc(Cc::Ne) {
            return bitmap_show_b(c);
        }
        c.a[14] = c.mov(c.b[3]);
        c.a[14] = c.sub(c.a[14], 0x1);
        c.a[1] = c.movi(0x1000);
        c.a[1] = c.mpys(c.a[14], c.a[1]) as u32;
        c.a[10] = c.add(c.a[10], c.a[1]);
        if c.call(bitmap_palette, 0xFF96_B7E0) {
            return;
        }
        if c.cc(Cc::Eq) {
            return bitmap_show_b(c);
        }
        c.b[10] = c.movi(0xFF80_34C0);
        c.a[9] = c.mov(c.a[9]);
        if c.cc(Cc::Eq) {
            return bitmap_show_b870(c);
        }
        c.b[10] = c.movi(0xFF80_3600);
        return bitmap_show_b870(c);
    }
}

fn bitmap_show_b870(c: &mut Ctx) {
    super::pstk_call(c, 0xFF96_B870, 0xFF80_2710);  // bitmap_decode
}

fn bitmap_show_b8e0(c: &mut Ctx) {
    c.setf(16, true, 0);
    c.setf(32, false, 1);
    super::pstk_ret(c, 0xFF96_B920);
}

pub fn bitmap_show_b(c: &mut Ctx) {
    c.a[14] = c.clr();
    c.st_(0x01D0_1010, 0, c.a[14]);
    c.b[0] = c.movi(0x7);
    if c.call(super::test::fatal_lockup, 0xFF96_B9C0) {
        return;
    }
    bitmap_show_b8e0(c);
}

pub fn bitmap_decode(c: &mut Ctx) {
    c.b[0] = c.movi(0x010B_2E90);
    c.b[1] = c.movi(0x010B_4E90);
    c.a[5] = c.movk(0xA);
    bitmap_decode_2780(c);
}

fn bitmap_decode_2780(c: &mut Ctx) {
    loop {
        c.a[7] = c.mov(c.b[0]);
        c.b[2] = c.mov(c.a[8]);
        if c.call(super::picture::huff_build, 0xFF80_27C0) {
            return;
        }
        if c.cc(Cc::Eq) {
            return bitmap_decode_2800(c);
        }
        c.a[8] = c.mov(c.b[2]);
        c.a[5] = c.a[5].wrapping_sub(1);
        if c.a[5] != 0 {
            continue;
        }
        return super::jump_ptr(c, 0xFF80_2C90);
    }
}

fn bitmap_decode_2800(c: &mut Ctx) {
    c.a[5] = c.movk(0xA);
    bitmap_decode_2810(c);
}

fn bitmap_decode_2810(c: &mut Ctx) {
    loop {
        c.a[7] = c.mov(c.b[1]);
        c.b[2] = c.mov(c.a[8]);
        if c.call(super::picture::huff_build, 0xFF80_2850) {
            return;
        }
        if c.cc(Cc::Eq) {
            return bitmap_decode_2890(c);
        }
        c.a[8] = c.mov(c.b[2]);
        c.a[5] = c.a[5].wrapping_sub(1);
        if c.a[5] != 0 {
            continue;
        }
        return super::jump_ptr(c, 0xFF80_2C90);
    }
}

fn bitmap_decode_2890(c: &mut Ctx) {
    c.a[1] = c.movi(0x0100_8000);
    c.a[2] = c.movi(0x400);
    c.a[3] = c.clr();
    bitmap_decode_28f0(c);
}

fn bitmap_decode_28f0(c: &mut Ctx) {
    loop {
        c.a[1] = c.a[1].wrapping_sub(c.fsize(1));
        c.st_(c.a[1], 1, c.a[3]);
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] != 0 {
            continue;
        }
        c.b[3] = c.mpyu(c.b[9], c.b[3]) as u32;
        c.a[11] = c.mov(c.b[3]);
        c.st_(c.a[13] + 0x250, 1, c.a[11]);
        if c.call(lz_window, 0xFF80_2970) {
            return;
        }
        c.a[9] = c.mov(c.a[6]);
        c.b[3] = c.mov(c.a[9]);
        c.b[5] = c.clr();
        return bitmap_decode_b(c);
    }
}

pub fn bitmap_decode_b(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[4]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[10]); c.wl(a, v); }
    if super::call_ptr(c, 0xFF80_3770, 0xFF80_29E0) {  // blit_wait
        return;
    }
    super::pstk_call(c, 0xFF80_29E0, 0xFF80_2E50);  // lz_decode
}

pub fn bitmap_decode_c(c: &mut Ctx) {
    c.a[14] = c.ld(0x0106_32F0, 0);
    if c.cc(Cc::Ne) {
        return bitmap_decode_d(c);
    }
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[4] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.setf(16, true, 0);
    c.setf(32, true, 1);
    super::pstk_ret(c, 0xFF80_2AF0);
}

pub fn bitmap_decode_d(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x01D0_1010, 0, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.a[14] = c.movi(0xFF80_2B90);
    super::jump_ptr(c, 0xFF80_2CF0);
}

/// Wait until the DMA queue is empty (B13 <= 0) and the blitter idle.
/// Natively blits are drawn when started and the queue drained within the
/// frame, so only the original's last read is left (A14 = status, flags).
pub fn blit_wait(c: &mut Ctx) {
    c.a[14] = c.ld(0x01A0_0010, 0);
}

pub fn bitmap_show_rb8e0(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[1] = c.sll(c.a[1], 0x4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.add(c.a[0], 0xFF96_B5E0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.cmp(c.a[1], 0x2);
    if c.cc(Cc::Ne) {
        return bitmap_show_rb8e0_b3a0(c);
    }
    c.a[1] = c.ld(0x0105_BB10, 0);
    c.a[1] = c.and(c.a[1], 0xFCFF);
    c.a[1] = c.or(c.a[1], 0x200);
    c.st_(0x01B0_0000, 0, c.a[1]);
    c.st_(0x0105_BB10, 0, c.a[1]);
    bitmap_show_rb8e0_b5c0(c);
}

fn bitmap_show_rb8e0_b3a0(c: &mut Ctx) {
    c.cmp(c.a[1], 0x1);
    if c.cc(Cc::Ne) {
        return bitmap_show_rb8e0_b4d0(c);
    }
    c.a[1] = c.ld(0x0105_BB10, 0);
    c.a[1] = c.and(c.a[1], 0xFCFF);
    c.a[1] = c.or(c.a[1], 0x100);
    c.st_(0x01B0_0000, 0, c.a[1]);
    c.st_(0x0105_BB10, 0, c.a[1]);
    bitmap_show_rb8e0_b5c0(c);
}

fn bitmap_show_rb8e0_b4d0(c: &mut Ctx) {
    c.cmp(c.a[1], 0x0);
    if c.cc(Cc::Ne) {
        return bitmap_show_rb8e0_b5c0(c);
    }
    c.a[1] = c.ld(0x0105_BB10, 0);
    c.a[1] = c.and(c.a[1], 0xFCFF);
    c.st_(0x01B0_0000, 0, c.a[1]);
    c.st_(0x0105_BB10, 0, c.a[1]);
    bitmap_show_rb8e0_b5c0(c);
}

fn bitmap_show_rb8e0_b5c0(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[0], 1);
    bitmap_show_rb8e0_b610(c);
}

fn bitmap_show_rb8e0_b610(c: &mut Ctx) {
    c.a[9] = c.clr();
    c.a[10] = c.add(c.a[10], 0x1C0);
    c.a[14] = c.ld(0x0105_D7C0, 1);
    c.cmp(c.a[14], 0x38);
    if c.cc(Cc::Eq) {
        return bitmap_show_rb8e0_b6d0(c);
    }
    c.a[10] = c.add(c.a[10], 0x0010_0000);
    bitmap_show_rb8e0_b6d0(c);
}

fn bitmap_show_rb8e0_b6d0(c: &mut Ctx) {
    loop {
        c.b[13] = c.mov(c.b[13]);
        if c.cc(Cc::Gt) {
            continue;
        }
        c.a[14] = c.ld(0x01A0_0010, 0);
        if c.cc(Cc::Mi) {
            continue;
        }
        if c.call(bitmap_header, 0xFF96_B750) {
            return;
        }
        if c.cc(Cc::Ne) {
            return bitmap_show_b(c);
        }
        c.a[14] = c.mov(c.b[3]);
        c.a[14] = c.sub(c.a[14], 0x1);
        c.a[1] = c.movi(0x1000);
        c.a[1] = c.mpys(c.a[14], c.a[1]) as u32;
        c.a[10] = c.add(c.a[10], c.a[1]);
        if c.call(bitmap_palette, 0xFF96_B7E0) {
            return;
        }
        if c.cc(Cc::Eq) {
            return bitmap_show_b(c);
        }
        c.b[10] = c.movi(0xFF80_34C0);
        c.a[9] = c.mov(c.a[9]);
        if c.cc(Cc::Eq) {
            return bitmap_show_rb8e0_b870(c);
        }
        c.b[10] = c.movi(0xFF80_3600);
        return bitmap_show_rb8e0_b870(c);
    }
}

fn bitmap_show_rb8e0_b870(c: &mut Ctx) {
    super::pstk_call(c, 0xFF96_B870, 0xFF80_2710);  // bitmap_decode
}

pub fn bitmap_show_rb8e0_b(c: &mut Ctx) {
    c.setf(16, true, 0);
    c.setf(32, false, 1);
    super::pstk_ret(c, 0xFF96_B920);
}

pub fn midway_presents_r0180(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_32F0, 0, c.a[0]);
    c.a[10] = c.movi(0xA0);
    c.a[10] = c.clr();
    super::pstk_call(c, 0xFF9B_FF30, 0xFF9C_01F0);  // midway_presents_show
}

pub fn midway_presents_r0180_b(c: &mut Ctx) {
    c.a[3] = c.movi(0x38);
    if c.call(sound_send, 0xFF9C_00E0) {
        return;
    }
    c.a[0] = c.movi(0x100);
    if c.call(super::process::process_sleep, 0xFF9C_0130) {
        return;
    }
    super::menu::midway_presents_d(c);
}

pub fn midway_presents_r0180_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x140);
    if c.call(super::process::process_sleep, 0xFF9C_01D0) {
        return;
    }
    super::menu::midway_presents_e(c);
}

pub fn dl_b8_set_r2a90(c: &mut Ctx) {
    c.b[8] = c.mov(c.a[1]);
}

pub fn dl_b8_set_r2a90_b(_c: &mut Ctx) {
}

pub fn kano_df_hplk_r43d0(c: &mut Ctx) {
    c.a[1] = c.movi(0x117);
    if c.call(super::moves::move_begin_action_jmp, 0xFFAC_43A0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::moves::char_sound_jmp2, 0xFFAC_43D0) {
        return;
    }
    kano_df_hplk_r43d0_b(c);
}

pub fn kano_df_hplk_r43d0_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    c.stb(c.a[13] + 0x380, c.a[0]);
    c.a[0] = c.movi(0x12);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[9] = c.movk(0x1);
    if c.call(super::obj::char_anim_alt, 0xFFAC_4480) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAC_4490, 0xFF9B_B540);  // anim_play
}

pub fn sound_send_ra2a0(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4]);
    c.a[0] = c.ld(0x0106_2100, 0);
    if c.cc(Cc::Ne) {
        return sound_send_ra2a0_a270(c);
    }
    c.a[0] = c.mov(c.a[3]);
    c.a[3] = c.sll(c.a[3], 0x10);
    c.a[3] = c.srl(c.a[3], 0x18);
    if c.call(sound_wait_ready, 0xFFB5_A1C0) {
        return;
    }
    if c.cc(Cc::Pl) {
        return sound_send_ra2a0_a270(c);
    }
    c.st_(0x0168_0000, 0, c.a[3]);
    c.a[0] = c.sll(c.a[0], 0x18);
    c.a[0] = c.srl(c.a[0], 0x18);
    if c.call(sound_wait_ready, 0xFFB5_A240) {
        return;
    }
    c.st_(0x0168_0000, 0, c.a[0]);
    sound_send_ra2a0_a270(c);
}

fn sound_send_ra2a0_a270(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4]);
}

pub fn sound_send_ra2a0_b(_c: &mut Ctx) {
}

pub fn react_blood_fly_back_rad00(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_AD00) {
        return;
    }
    react_blood_fly_back_rad00_b(c);
}

pub fn react_blood_fly_back_rad00_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xF);
    if c.call(super::sound::sound_call, 0xFFAE_AD50) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFAE_AD90) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_C030);
    c.a[6] = c.movk(0x1);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_AE00) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if c.call(super::fighter::char_anim_at, 0xFFAE_AE50) {
        return;
    }
    c.a[0] = c.movi(0x0006_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_AEB0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFAE_AF00) {
        return;
    }
    super::react::react_blood_fly_back_2(c);
}

pub fn blood_drop_fall_r2540(c: &mut Ctx) {
    if c.call(super::anim::anim_set_rate, 0xFFB1_24C0) {
        return;
    }
    blood_drop_fall_r2540_24c0(c);
}

fn blood_drop_fall_r2540_24c0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], c.a[10]);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    if c.call(super::anim::anim_tick, 0xFFB1_2540) {
        return;
    }
    blood_drop_fall_r2540_b(c);
}

pub fn blood_drop_fall_r2540_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB1_2590) {
        return;
    }
    super::fx::blood_drop_slept(c);
}

pub fn floor_hook_std_r2390(c: &mut Ctx) {
    c.a[11] = c.ld(0x0105_F370, 1);
    c.a[9] = c.sra(c.a[9], 0x7);
    c.a[11] = c.sub(c.a[11], c.a[9]);
    c.st_(0x0105_F370, 1, c.a[11]);
    super::jump_ptr(c, 0xFF80_0160);  // floor_rows
}

pub fn floor_hook_std_r2390_b(c: &mut Ctx) {
    loop {
        let a = c.a[6];
        c.a[6] = c.a[6].wrapping_add(c.fsize(0));
        c.a[3] = c.ld(a, 0);
        if c.cc(Cc::Eq) {
            return super::jump_ptr(c, 0xFF96_2A90);
        }
        let a = c.a[6];
        c.a[6] = c.a[6].wrapping_add(c.fsize(1));
        c.a[5] = c.ld(a, 1);
        if c.call(super::create::obj_create, 0xFF96_23F0) {
            return;
        }
        let a = c.a[6];
        c.a[6] = c.a[6].wrapping_add(c.fsize(1));
        c.a[4] = c.ld(a, 1);
        let a = c.a[6];
        c.a[6] = c.a[6].wrapping_add(c.fsize(1));
        c.a[9] = c.ld(a, 1);
        if c.call(super::bg::obj_set_xy_scrolled, 0xFF96_2430) {
            return;
        }
        let a = c.a[6];
        c.a[6] = c.a[6].wrapping_add(c.fsize(1));
        c.a[0] = c.ld(a, 1);
        c.b[4] = c.mov(c.a[0]);
        c.a[0] = c.mov(c.a[8]);
        if c.call(super::objlist::obj_insert_list, 0xFF96_2490) {
            return;
        }
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_A530);
        if c.call(super::process::process_create, 0xFF96_2510) {
            return;
        }
        c.st_(c.a[0] + 0x80, 0, c.a[3]);
        continue;
    }
}

pub fn p1_fighter_create_r1b10(c: &mut Ctx) {
    if c.call(super::fighter::p1_fighter_obj, 0xFFB0_1B10) {
        return;
    }
    p1_fighter_create_r1b10_b(c);
}

pub fn p1_fighter_create_r1b10_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x1);
    c.a[7] = c.movi(0xFFB2_0CB0);
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return p1_fighter_create_r1b10_1bf0(c);
    }
    c.a[7] = c.movi(0xFF81_F160);
    p1_fighter_create_r1b10_1bf0(c);
}

fn p1_fighter_create_r1b10_1bf0(c: &mut Ctx) {
    if c.call(super::process::process_create, 0xFFB0_1C20) {
        return;
    }
    c.st_(0x0106_0A10, 1, c.a[0]);
    let src = c.a[8] + 0xB0;
    let dst = c.a[0] + 0x200;
    c.mvm(src, dst, 0);
    c.st_(c.a[0] + 0xC0, 1, c.a[8]);
    if c.call(super::fighter::proc_vars_clear, 0xFFB0_1CD0) {
        return;
    }
    let src = c.a[8] + 0xB0;
    let dst = c.a[0] + 0x200;
    c.mvm(src, dst, 0);
    c.a[1] = c.movi(0x0187_FF80);
    c.st_(c.a[0] + 0x100, 1, c.a[1]);
    c.a[1] = c.movi(0x0187_FFA1);
    c.st_(c.a[0] + 0x120, 1, c.a[1]);
    c.a[0] = c.movi(0xFFB0_48E0);
    if c.call(super::fighter::char_palette_obj, 0xFFB0_1DF0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFB0_1E20) {
        return;
    }
}

pub fn fighters_create_r0d50(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.movi(0x0105_F310);
    if c.call(super::fighter::fighter_shadow_y, 0xFFB0_0C20) {
        return;
    }
    c.a[0] = c.ld(0x0106_15E0, 0);
    c.a[1] = c.movi(0x0105_F320);
    if c.call(super::fighter::fighter_shadow_y, 0xFFB0_0CA0) {
        return;
    }
    c.a[0] = c.ld(0x0105_B950, 1);
    if c.cc(Cc::Mi) {
        return fighters_create_r0d50_0d30(c);
    }
    if c.call(super::fighter::p2_fighter_create, 0xFFB0_0D00) {
        return;
    }
    if c.call(super::fighter::p1_fighter_create, 0xFFB0_0D20) {
        return;
    }
    fighters_create_r0d50_0d70(c);
}

fn fighters_create_r0d50_0d30(c: &mut Ctx) {
    if c.call(super::fighter::p1_fighter_create, 0xFFB0_0D50) {
        return;
    }
    fighters_create_r0d50_b(c);
}

pub fn fighters_create_r0d50_b(c: &mut Ctx) {
    if c.call(super::fighter::p2_fighter_create, 0xFFB0_0D70) {
        return;
    }
    fighters_create_r0d50_0d70(c);
}

fn fighters_create_r0d50_0d70(c: &mut Ctx) {
    c.a[8] = c.ld(0x0106_09D0, 1);
    c.a[9] = c.ld(0x0106_1580, 1);
    c.a[0] = c.ld(0x0106_0A10, 1);
    c.a[1] = c.ld(0x0106_15C0, 1);
    c.st_(c.a[1] + 0x170, 1, c.a[0]);
    c.st_(c.a[0] + 0x170, 1, c.a[1]);
    c.st_(c.a[1] + 0x140, 1, c.a[8]);
    c.st_(c.a[0] + 0x140, 1, c.a[9]);
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(0x2);
    // CALLA switch_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB0_0F20);
    return super::misc::switch_inline(c);
}

pub fn p2_fighter_obj_r2640(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_15E0, 0);
    c.a[1] = c.movk(0x1);
    c.a[2] = c.movk(0x1);
    c.a[6] = c.movi(0x0105_F9C0);
    if c.call(super::fighter::fighter_obj_make, 0xFFB0_2530) {
        return;
    }
    c.st_(0x0106_1580, 1, c.a[8]);
    c.a[0] = c.movi(0x2);
    c.st_(c.a[8] + 0x1C0, 0, c.a[0]);
    c.a[0] = c.movi(0x4F);
    c.st_(c.a[8] + 0xC0, 1, c.a[0]);
    if c.call(super::fighter::fighter_start_x, 0xFFB0_2600) {
        return;
    }
    c.a[9] = c.clr();
    if c.call(super::anim::char_anim_step, 0xFFB0_2640) {
        return;
    }
    p2_fighter_obj_r2640_b(c);
}

pub fn p2_fighter_obj_r2640_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_C6F0);  // obj_flip_x
}

pub fn p2_fighter_create_r1e60(c: &mut Ctx) {
    if c.call(super::fighter::p2_fighter_obj, 0xFFB0_1E60) {
        return;
    }
    p2_fighter_create_r1e60_b(c);
}

pub fn p2_fighter_create_r1e60_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x2);
    c.a[7] = c.movi(0xFFB2_0CB0);
    c.a[0] = c.ld(0x0106_1550, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return p2_fighter_create_r1e60_1f40(c);
    }
    c.a[7] = c.movi(0xFF81_F160);
    p2_fighter_create_r1e60_1f40(c);
}

fn p2_fighter_create_r1e60_1f40(c: &mut Ctx) {
    if c.call(super::process::process_create, 0xFFB0_1F70) {
        return;
    }
    let src = c.a[8] + 0xB0;
    let dst = c.a[0] + 0x200;
    c.mvm(src, dst, 0);
    c.st_(c.a[0] + 0xC0, 1, c.a[8]);
    if c.call(super::fighter::proc_vars_clear, 0xFFB0_1FF0) {
        return;
    }
    let src = c.a[8] + 0xB0;
    let dst = c.a[0] + 0x200;
    c.mvm(src, dst, 0);
    c.a[1] = c.movi(0x0187_FF88);
    c.st_(c.a[0] + 0x100, 1, c.a[1]);
    c.a[1] = c.movi(0x0187_FF99);
    c.st_(c.a[0] + 0x120, 1, c.a[1]);
    c.st_(0x0106_15C0, 1, c.a[0]);
    c.a[0] = c.movi(0xFFB0_48E0);
    c.a[4] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[4], 0x4);
    if c.cc(Cc::Eq) {
        return p2_fighter_create_r1e60_2280(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if c.call(super::fighter::main_palette_ok, 0xFFB0_21B0) {
        return;
    }
    c.mmfm_sp(&[0]);
    if c.cc(Cc::Lo) {
        return p2_fighter_create_r1e60_2280(c);
    }
    c.a[0] = c.ld(c.a[8] + 0x160, 0);
    c.a[0] = c.or(c.a[0], 0x40);
    c.st_(c.a[8] + 0x160, 0, c.a[0]);
    c.a[0] = c.movi(0xFFB0_4C20);
    p2_fighter_create_r1e60_2280(c);
}

fn p2_fighter_create_r1e60_2280(c: &mut Ctx) {
    if c.call(super::fighter::char_palette_obj, 0xFFB0_22A0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFB0_22D0) {
        return;
    }
}

pub fn fighters_create_r0d70(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.movi(0x0105_F310);
    if c.call(super::fighter::fighter_shadow_y, 0xFFB0_0C20) {
        return;
    }
    c.a[0] = c.ld(0x0106_15E0, 0);
    c.a[1] = c.movi(0x0105_F320);
    if c.call(super::fighter::fighter_shadow_y, 0xFFB0_0CA0) {
        return;
    }
    c.a[0] = c.ld(0x0105_B950, 1);
    if c.cc(Cc::Mi) {
        return fighters_create_r0d70_0d30(c);
    }
    if c.call(super::fighter::p2_fighter_create, 0xFFB0_0D00) {
        return;
    }
    if c.call(super::fighter::p1_fighter_create, 0xFFB0_0D20) {
        return;
    }
    fighters_create_r0d70_b(c);
}

fn fighters_create_r0d70_0d30(c: &mut Ctx) {
    if c.call(super::fighter::p1_fighter_create, 0xFFB0_0D50) {
        return;
    }
    if c.call(super::fighter::p2_fighter_create, 0xFFB0_0D70) {
        return;
    }
    fighters_create_r0d70_b(c);
}

pub fn fighters_create_r0d70_b(c: &mut Ctx) {
    c.a[8] = c.ld(0x0106_09D0, 1);
    c.a[9] = c.ld(0x0106_1580, 1);
    c.a[0] = c.ld(0x0106_0A10, 1);
    c.a[1] = c.ld(0x0106_15C0, 1);
    c.st_(c.a[1] + 0x170, 1, c.a[0]);
    c.st_(c.a[0] + 0x170, 1, c.a[1]);
    c.st_(c.a[1] + 0x140, 1, c.a[8]);
    c.st_(c.a[0] + 0x140, 1, c.a[9]);
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(0x2);
    // CALLA switch_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB0_0F20);
    return super::misc::switch_inline(c);
}

pub fn demo_play_re710(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    demo_play_re710_e220(c);
}

fn demo_play_re710_e220(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF9B_E250) {
        return;
    }
    c.a[0] = c.ld(c.a[11] + 0x10, 0);
    c.st_(0x0106_0A30, 0, c.a[0]);
    c.a[0] = c.ld(c.a[11] + 0x20, 0);
    c.st_(0x0106_15E0, 0, c.a[0]);
    if c.call(super::hud::hud_setup, 0xFF9B_E320) {
        return;
    }
    c.a[0] = c.movi(0xFFDD_6F30);
    if c.call(super::palette::palette_get, 0xFF9B_E380) {
        return;
    }
    c.a[0] = c.movi(0xFF9A_2E20);
    c.st_(0x0105_D850, 1, c.a[0]);
    if c.call(super::hud::wins_icons_show, 0xFF9B_E410) {
        return;
    }
    if c.call(super::hud::hud_idle_side, 0xFF9B_E440) {
        return;
    }
    if c.call(super::hud::match_wins_show, 0xFF9B_E470) {
        return;
    }
    if c.call(super::hud::hud_show, 0xFF9B_E4A0) {
        return;
    }
    c.a[1] = c.movi(0xA6);
    c.st_(0x0106_0A60, 0, c.a[1]);
    c.st_(0x0106_1610, 0, c.a[1]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.cc(Cc::Mi) {
        return demo_play_re710_eaf0(c);
    }
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFF95_01F0);
    c.a[0] = c.ld(c.a[0], 1);
    if c.call(super::bg::stage_bg_setup, 0xFF9B_E5B0) {
        return;
    }
    if c.call(super::bg::bg_stream, 0xFF9B_E5D0) {
        return;
    }
    c.a[1] = c.movi(0x7);
    c.a[7] = c.movi(0xFF94_7A10);
    if c.call(super::process::process_create, 0xFF9B_E650) {
        return;
    }
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    c.st_(0x0106_0A30, 0, c.a[0]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    c.st_(0x0106_15E0, 0, c.a[0]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[11]);
    if c.call(super::fighter::fighters_create, 0xFF9B_E710) {
        return;
    }
    demo_play_re710_b(c);
}

pub fn demo_play_re710_b(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.a[2] = c.ld(0x0105_DAE0, 0);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[7] = c.ld(a, 0);
    c.a[7] = c.add(c.a[7], c.a[2]);
    c.a[0] = c.ld(0x0106_09D0, 1);
    c.st_(c.a[0] + 0x90, 0, c.a[7]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[7] = c.ld(a, 0);
    c.a[7] = c.add(c.a[7], c.a[2]);
    c.a[0] = c.ld(0x0106_1580, 1);
    c.st_(c.a[0] + 0x90, 0, c.a[7]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[7] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return demo_play_re710_e8b0(c);
    }
    c.a[0] = c.ld(0x0106_0A10, 1);
    c.st_(c.a[0] + 0xE0, 1, c.a[7]);
    demo_play_re710_e8b0(c);
}

fn demo_play_re710_e8b0(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[7] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return demo_play_re710_e920(c);
    }
    c.a[0] = c.ld(0x0106_15C0, 1);
    c.st_(c.a[0] + 0xE0, 1, c.a[7]);
    demo_play_re710_e920(c);
}

fn demo_play_re710_e920(c: &mut Ctx) {
    c.a[1] = c.movi(0x9);
    c.a[7] = c.movi(0xFF96_EBE0);
    if c.call(super::process::process_create, 0xFF9B_E9A0) {
        return;
    }
    c.a[1] = c.movi(0x6);
    c.a[7] = c.movi(0xFF94_8800);
    if c.call(super::process::process_create, 0xFF9B_EA20) {
        return;
    }
    if c.call(super::fighter::both_shadows_on, 0xFF9B_EA50) {
        return;
    }
    if c.call(super::hud::hud_idle_side, 0xFF9B_EA80) {
        return;
    }
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.cc(Cc::Eq) {
        return demo_play_re710_eaf0(c);
    }
    if c.call(super::process::process_sleep, 0xFF9B_EAD0) {
        return;
    }
    super::attract::demo_play_b(c);
}

fn demo_play_re710_eaf0(c: &mut Ctx) {
    c.jump = Some(c.a[10]);
}

pub fn scorpion_fatality_b_rd390(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_D2E0, 0xFFA2_74C0);  // fatality_begin
}

pub fn scorpion_fatality_b_rd390_b(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    super::pstk_call(c, 0xFF9F_D3A0, 0xFFA0_05E0);  // scorpion_fat_b_anim
}

pub fn fat_anim_48_re480(c: &mut Ctx) {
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

pub fn fat_anim_48_re480_b(_c: &mut Ctx) {
}

pub fn scorpion_fat_b_victim_re2f0(c: &mut Ctx) {
    if c.call(super::finish::fat_anim_48, 0xFF9F_E2F0) {
        return;
    }
    scorpion_fat_b_victim_re2f0_b(c);
}

pub fn scorpion_fat_b_victim_re2f0_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movi(0xC);
    super::pstk_call(c, 0xFF9F_E350, 0xFF9B_87F0);  // obj_shake
}

pub fn anim_tick_rbdd0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(c.a[13] + 0x1E0, 0, c.a[0]);
    if c.cc(Cc::Ne) {
        return;
    }
    let src = c.a[13] + 0x1D0;
    let dst = c.a[13] + 0x1E0;
    c.mvm(src, dst, 0);
    c.a[1] = c.ld(c.a[9], 1);
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[1] = c.ld(c.a[8] + 0x160, 0);
    c.btst(c.a[1], 0x1);
    if c.cc(Cc::Ne) {
        return anim_tick_rbdd0_bdb0(c);
    }
    super::jump_ptr(c, 0xFF9B_C0F0);  // anim_step_b
}

fn anim_tick_rbdd0_bdb0(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFF9B_BDD0) {
        return;
    }
}

pub fn anim_tick_rbdd0_b(_c: &mut Ctx) {
}

pub fn stryker_bf_hp_r02a0(c: &mut Ctx) {
    c.a[1] = c.movi(0x11C);
    if c.call(super::moves::move_begin_action_jmp, 0xFFAC_0120) {
        return;
    }
    c.a[9] = c.movi(0x0002_0005);
    super::pstk_call(c, 0xFFAC_0150, 0xFF9B_B1A0);  // char_anim_alt_play
}

fn stryker_bf_hp_r02a0_0220(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAC_0270) {
        return;
    }
    super::special::stryker_bf_hp_c(c);
}

pub fn stryker_bf_hp_r02a0_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    c.cmp(c.a[0], 0x18);
    if c.cc(Cc::Eq) {
        return stryker_bf_hp_r02a0_0370(c);
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::hit::attack_check, 0xFFAC_0360) {
        return;
    }
    if c.cc(Cc::Lo) {
        return stryker_bf_hp_r02a0_04a0(c);
    }
    stryker_bf_hp_r02a0_0370(c);
}

fn stryker_bf_hp_r02a0_0370(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return stryker_bf_hp_r02a0_0220(c);
    }
    stryker_bf_hp_r02a0_0380(c);
}

fn stryker_bf_hp_r02a0_0380(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFAC_03B0) {
        return;
    }
    c.a[0] = c.movi(0x0106_2D30);
    if c.call(super::obj::stamp_frame, 0xFFAC_0410) {
        return;
    }
    c.a[9] = c.movk(0x5);
    c.a[14] = c.movk(0x3);
    if c.call(super::throw::char_anim_alt_segment, 0xFFAC_0460) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

fn stryker_bf_hp_r02a0_04a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x629);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[11] = c.movi(0x20);
    if c.call(super::obj::opp_grounded, 0xFFAC_0530) {
        return;
    }
    if c.cc(Cc::Hs) {
        return stryker_bf_hp_r02a0_0560(c);
    }
    c.a[11] = c.movi(0x8);
    stryker_bf_hp_r02a0_0560(c);
}

fn stryker_bf_hp_r02a0_0560(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAC_05B0) {
        return;
    }
    super::special::stryker_bf_hp_d(c);
}

pub fn react_stryker_bf_hp_r7fc0(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_7E80) {
        return;
    }
    if c.call(super::react::clamp_to_ground, 0xFFAD_7EA0) {
        return;
    }
    if c.call(super::obj::flags_set_half_damage, 0xFFAD_7ED0) {
        return;
    }
    c.a[11] = c.movi(0x0005_000A);
    if c.call(super::attack::shake_screen, 0xFFAD_7F30) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_7F90) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFAD_7FC0) {
        return;
    }
    react_stryker_bf_hp_r7fc0_b(c);
}

pub fn react_stryker_bf_hp_r7fc0_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFAD_8010) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFAD_8050) {
        return;
    }
    c.a[11] = c.movi(0x30);
    c.a[10] = c.movk(0x6);
    react_stryker_bf_hp_r7fc0_8080(c);
}

fn react_stryker_bf_hp_r7fc0_8080(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_80D0) {
        return;
    }
    super::react::react_stryker_bf_hp_b(c);
}

fn react_stryker_bf_hp_r7fc0_8160(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAD_8190) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return react_stryker_bf_hp_r7fc0_8080(c);
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

pub fn stryker_bf_hp_r05e0(c: &mut Ctx) {
    c.a[1] = c.movi(0x11C);
    if c.call(super::moves::move_begin_action_jmp, 0xFFAC_0120) {
        return;
    }
    c.a[9] = c.movi(0x0002_0005);
    super::pstk_call(c, 0xFFAC_0150, 0xFF9B_B1A0);  // char_anim_alt_play
}

fn stryker_bf_hp_r05e0_0220(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAC_0270) {
        return;
    }
    super::special::stryker_bf_hp_c(c);
}

fn stryker_bf_hp_r05e0_0370(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return stryker_bf_hp_r05e0_0220(c);
    }
    stryker_bf_hp_r05e0_0380(c);
}

fn stryker_bf_hp_r05e0_0380(c: &mut Ctx) {
    if c.call(super::obj::delete_attached_obj, 0xFFAC_03B0) {
        return;
    }
    c.a[0] = c.movi(0x0106_2D30);
    if c.call(super::obj::stamp_frame, 0xFFAC_0410) {
        return;
    }
    c.a[9] = c.movk(0x5);
    c.a[14] = c.movk(0x3);
    if c.call(super::throw::char_anim_alt_segment, 0xFFAC_0460) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

fn stryker_bf_hp_r05e0_04a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x629);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[11] = c.movi(0x20);
    if c.call(super::obj::opp_grounded, 0xFFAC_0530) {
        return;
    }
    if c.cc(Cc::Hs) {
        return stryker_bf_hp_r05e0_0560(c);
    }
    c.a[11] = c.movi(0x8);
    stryker_bf_hp_r05e0_0560(c);
}

fn stryker_bf_hp_r05e0_0560(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAC_05B0) {
        return;
    }
    super::special::stryker_bf_hp_d(c);
}

pub fn stryker_bf_hp_r05e0_b(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return stryker_bf_hp_r05e0_0560(c);
    }
    stryker_bf_hp_r05e0_0380(c);
}

pub fn react_stryker_bf_hp_r8150(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_7E80) {
        return;
    }
    if c.call(super::react::clamp_to_ground, 0xFFAD_7EA0) {
        return;
    }
    if c.call(super::obj::flags_set_half_damage, 0xFFAD_7ED0) {
        return;
    }
    c.a[11] = c.movi(0x0005_000A);
    if c.call(super::attack::shake_screen, 0xFFAD_7F30) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_7F90) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFAD_7FC0) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFAD_8010) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFAD_8050) {
        return;
    }
    c.a[11] = c.movi(0x30);
    c.a[10] = c.movk(0x6);
    react_stryker_bf_hp_r8150_8080(c);
}

fn react_stryker_bf_hp_r8150_8080(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_80D0) {
        return;
    }
    super::react::react_stryker_bf_hp_b(c);
}

pub fn react_stryker_bf_hp_r8150_b(c: &mut Ctx) {
    c.a[10] = c.movk(0x6);
    react_stryker_bf_hp_r8150_8160(c);
}

fn react_stryker_bf_hp_r8150_8160(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAD_8190) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return react_stryker_bf_hp_r8150_8080(c);
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

pub fn react_stryker_bf_hp_r8190(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_7E80) {
        return;
    }
    if c.call(super::react::clamp_to_ground, 0xFFAD_7EA0) {
        return;
    }
    if c.call(super::obj::flags_set_half_damage, 0xFFAD_7ED0) {
        return;
    }
    c.a[11] = c.movi(0x0005_000A);
    if c.call(super::attack::shake_screen, 0xFFAD_7F30) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_7F90) {
        return;
    }
    if c.call(super::sound::sound_group_9, 0xFFAD_7FC0) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFAD_8010) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFAD_8050) {
        return;
    }
    c.a[11] = c.movi(0x30);
    c.a[10] = c.movk(0x6);
    react_stryker_bf_hp_r8190_8080(c);
}

fn react_stryker_bf_hp_r8190_8080(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_80D0) {
        return;
    }
    super::react::react_stryker_bf_hp_b(c);
}

fn react_stryker_bf_hp_r8190_8160(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAD_8190) {
        return;
    }
    react_stryker_bf_hp_r8190_b(c);
}

pub fn react_stryker_bf_hp_r8190_b(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return react_stryker_bf_hp_r8190_8080(c);
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

pub fn copy_pos_nudge_r3160(c: &mut Ctx) {
    let src = c.a[11] + 0x90;
    let dst = c.a[8] + 0x90;
    c.mvm(src, dst, 0);
    let src = c.a[11] + 0xB0;
    let dst = c.a[8] + 0xB0;
    c.mvm(src, dst, 0);
    super::jump_ptr(c, 0xFF9B_CBA0);  // obj_nudge
}

pub fn copy_pos_nudge_r3160_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFB1_3170, 0xFF9B_BDE0);  // anim_play_b
}

pub fn cpu_run_to_r2a70(c: &mut Ctx) {
    if c.call(super::cpu::run_begin, 0xFFB2_2A70) {
        return;
    }
    cpu_run_to_r2a70_b(c);
}

pub fn cpu_run_to_r2a70_b(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB2_2AA0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_7B00);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_2B10) {
        return;
    }
    super::cpu::cpu_run_frame(c);
}

pub fn fighters_create_r0d20(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.movi(0x0105_F310);
    if c.call(super::fighter::fighter_shadow_y, 0xFFB0_0C20) {
        return;
    }
    c.a[0] = c.ld(0x0106_15E0, 0);
    c.a[1] = c.movi(0x0105_F320);
    if c.call(super::fighter::fighter_shadow_y, 0xFFB0_0CA0) {
        return;
    }
    c.a[0] = c.ld(0x0105_B950, 1);
    if c.cc(Cc::Mi) {
        return fighters_create_r0d20_0d30(c);
    }
    if c.call(super::fighter::p2_fighter_create, 0xFFB0_0D00) {
        return;
    }
    if c.call(super::fighter::p1_fighter_create, 0xFFB0_0D20) {
        return;
    }
    fighters_create_r0d20_b(c);
}

pub fn fighters_create_r0d20_b(c: &mut Ctx) {
    fighters_create_r0d70_b(c);
}

fn fighters_create_r0d20_0d30(c: &mut Ctx) {
    if c.call(super::fighter::p1_fighter_create, 0xFFB0_0D50) {
        return;
    }
    if c.call(super::fighter::p2_fighter_create, 0xFFB0_0D70) {
        return;
    }
    fighters_create_r0d70_b(c);
}

pub fn ermac_bdb_hk_rfd90(c: &mut Ctx) {
    c.a[1] = c.movi(0x11D);
    if c.call(super::moves::move_begin_action_jmp, 0xFFAB_FCA0) {
        return;
    }
    c.a[9] = c.movi(0x0002_000C);
    super::pstk_call(c, 0xFFAB_FCD0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn ermac_bdb_hk_rfd90_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0003_0008);
    if c.call(super::attack::shake_screen, 0xFFAB_FDF0) {
        return;
    }
    c.a[10] = c.movi(0x10);
    ermac_bdb_hk_rfd90_fe10(c);
}

fn ermac_bdb_hk_rfd90_fe10(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAB_FE60) {
        return;
    }
    super::special::ermac_bdb_hk_c(c);
}

fn ermac_bdb_hk_rfd90_ff00(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return ermac_bdb_hk_rfd90_fe10(c);
    }
    ermac_bdb_hk_rfd90_ff10(c);
}

fn ermac_bdb_hk_rfd90_ff10(c: &mut Ctx) {
    c.a[0] = c.movi(0x62A);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFAB_FFA0) {
        return;
    }
    super::special::ermac_bdb_hk_d(c);
}

fn ermac_bdb_hk_rfd90_ffb0(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2D50);
    if c.call(super::obj::stamp_frame, 0xFFAC_0010) {
        return;
    }
    c.b[2] = c.mov(c.b[2]);
    if c.cc(Cc::Ne) {
        return ermac_bdb_hk_rfd90_ff10(c);
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFAC_0080) {
        return;
    }
    super::special::ermac_bdb_hk_e(c);
}

pub fn react_anim_20_r7b00(c: &mut Ctx) {
    c.a[9] = c.movi(0x20);
    if c.call(super::fighter::char_anim_at, 0xFFAD_7AC0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_7B00) {
        return;
    }
}

pub fn react_anim_20_r7b00_b(_c: &mut Ctx) {
}

pub fn react_ermac_bdb_hk_land_r79a0(c: &mut Ctx) {
    if c.call(super::react::react_anim_20, 0xFFAD_79A0) {
        return;
    }
    react_ermac_bdb_hk_land_r79a0_b(c);
}

pub fn react_ermac_bdb_hk_land_r79a0_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFE_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x0003_0003);
    c.a[1] = c.movk(0x2);
    c.a[2] = c.movk(0x4);
    super::jump_ptr(c, 0xFF9B_87F0);  // obj_shake
}

pub fn cpu_stance_r8cc0(c: &mut Ctx) {
    if c.call(super::cpu::fighter_stop_jmp2, 0xFFB2_8C50) {
        return;
    }
    c.a[5] = c.mov(c.a[9]);
    if c.call(super::input::fighter_stance, 0xFFB2_8C90) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFB2_8CC0) {
        return;
    }
    cpu_stance_r8cc0_b(c);
}

pub fn cpu_stance_r8cc0_b(c: &mut Ctx) {
    c.a[9] = c.sub(c.a[9], 0x20);
    cpu_stance_r8cc0_8ce0(c);
}

fn cpu_stance_r8cc0_8ce0(c: &mut Ctx) {
    loop {
        c.a[4] = c.ld(c.a[9], 1);
        c.cmp(c.a[4], 0x8);
        if c.cc(Cc::Ne) {
            return cpu_stance_r8cc0_8d50(c);
        }
        c.a[9] = c.add(c.a[9], 0xA0);
        continue;
    }
}

fn cpu_stance_r8cc0_8d50(c: &mut Ctx) {
    c.a[4] = c.mov(c.a[9]);
    cpu_stance_r8cc0_8d60(c);
}

fn cpu_stance_r8cc0_8d60(c: &mut Ctx) {
    loop {
        let a = c.a[4];
        c.a[4] = c.a[4].wrapping_add(c.fsize(1));
        c.a[1] = c.ld(a, 1);
        c.cmp(c.a[1], 0x1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[4] = c.sub(c.a[4], 0x40);
        c.cmp(c.a[5], c.a[9]);
        if c.cc(Cc::Lo) {
            return;
        }
        c.cmp(c.a[5], c.a[4]);
        if c.cc(Cc::Hi) {
            return;
        }
        c.a[9] = c.mov(c.a[5]);
        return;
    }
}

pub fn react_ermac_bdb_hk_r7770(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_7460) {
        return;
    }
    super::pstk_call(c, 0xFFAD_7460, 0xFFAD_7980);  // react_ermac_bdb_hk_land
}

pub fn react_ermac_bdb_hk_r7770_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_77B0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFAD_7800) {
        return;
    }
    super::react::react_ermac_bdb_hk_5(c);
}

pub fn react_ermac_bdb_hk_r77b0(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_7460) {
        return;
    }
    super::pstk_call(c, 0xFFAD_7460, 0xFFAD_7980);  // react_ermac_bdb_hk_land
}

pub fn react_ermac_bdb_hk_r77b0_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFAD_7800) {
        return;
    }
    super::react::react_ermac_bdb_hk_5(c);
}

pub fn wait_opp_action_change_r1390(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFFAF_1050) {
        return;
    }
    c.a[11] = c.mov(c.a[1]);
    wait_opp_action_change_r1390_1060(c);
}

fn wait_opp_action_change_r1390_1060(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAF_10B0) {
        return;
    }
    super::react::wait_opp_action_slept(c);
}

pub fn wait_opp_action_change_r1390_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.clr();
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAF_11B0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn wait_opp_action_change_r1390_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    c.a[10] = c.movk(0x1);
    super::pstk_call(c, 0xFFAF_13B0, 0xFFAF_21A0);  // anim_play_repeat
}

fn wait_opp_action_change_r1390_14d0(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFAF_1A60);
    c.a[10] = c.mov(c.a[9]);
    if c.call(super::react::react_stop_if_over, 0xFFAF_1530) {
        return;
    }
    if c.call(super::human::round_end_jump, 0xFFAF_1560) {
        return;
    }
    if c.call(super::combo::combo_end, 0xFFAF_1590) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAF_15C0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_7DC0);
    }
    if c.call(super::input::down_held, 0xFFAF_1620) {
        return;
    }
    if c.cc(Cc::Lo) {
        return wait_opp_action_change_r1390_1990(c);
    }
    if c.call(super::obj::char_anim, 0xFFAF_1660) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::input::char_word, 0xFFAF_16A0) {
        return;
    }
    if c.call(super::anim::anim_set_rate, 0xFFAF_16D0) {
        return;
    }
    super::react::react_recover_frame(c);
}

fn wait_opp_action_change_r1390_17e0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    c.a[7] = c.movi(0xFFAF_16D0);
    super::jump_ptr(c, 0xFF96_9800);  // process_sleep_a7
}

fn wait_opp_action_change_r1390_1860(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAF_18B0) {
        return;
    }
    super::react::react_recover_done(c);
}

fn wait_opp_action_change_r1390_18d0(c: &mut Ctx) {
    if c.call(super::combo::fighter_palette, 0xFFAF_1900) {
        return;
    }
    super::jump_ptr(c, 0xFF82_0000);
}

fn wait_opp_action_change_r1390_1930(c: &mut Ctx) {
    if c.call(super::combo::fighter_palette, 0xFFAF_1960) {
        return;
    }
    super::jump_ptr(c, 0xFF81_FD70);
}

fn wait_opp_action_change_r1390_1990(c: &mut Ctx) {
    if c.call(super::combo::combo_end, 0xFFAF_19C0) {
        return;
    }
    c.a[9] = c.movk(0x4);
    if c.call(super::fighter::char_anim_last, 0xFFAF_1A00) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAF_1A30) {
        return;
    }
    super::jump_ptr(c, 0xFF82_0090);
}

pub fn wait_opp_action_change_r1390_d(c: &mut Ctx) {
    if c.call(super::misc::back_to_wall, 0xFFAF_1C30) {
        return;
    }
    if c.cc(Cc::Hs) {
        return wait_opp_action_change_r1390_1da0(c);
    }
    c.a[7] = c.mov(c.a[7]);
    if c.cc(Cc::Eq) {
        return wait_opp_action_change_r1390_1cd0(c);
    }
    c.mmtm_sp(&[0, 1]);
    if c.call(super::throw::opp_set_entry, 0xFFAF_1CB0) {
        return;
    }
    c.mmfm_sp(&[0, 1]);
    wait_opp_action_change_r1390_1cd0(c);
}

fn wait_opp_action_change_r1390_1cd0(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::obj::set_xvel_back, 0xFFAF_1D70) {
        return;
    }
    c.mmfm_sp(&[8, 13]);
}

fn wait_opp_action_change_r1390_1da0(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_4700);  // set_xvel_back
}

pub fn cpu_turn_r7dc0(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB2_7BE0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB3_A210);  // cpu_return
    }
    if c.call(super::cpu::fighter_stop_jmp2, 0xFFB2_7C20) {
        return;
    }
    c.a[9] = c.movk(0x3);
    if c.call(super::cpu::char_anim_stub, 0xFFB2_7C50) {
        return;
    }
    c.a[0] = c.movi(0xFFAC_A4D0);
    if c.call(super::obj::char_long, 0xFFB2_7CB0) {
        return;
    }
    if c.call(super::anim::anim_set_rate, 0xFFB2_7CE0) {
        return;
    }
    cpu_turn_r7dc0_7ce0(c);
}

fn cpu_turn_r7dc0_7ce0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_7D30) {
        return;
    }
    super::cpu::cpu_turn_frame(c);
}

pub fn cpu_turn_r7dc0_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x309);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x160, 0, c.a[0]);
    c.a[9] = c.movi(0x21);
    if c.call(super::cpu::char_anim_stub, 0xFFB2_7E70) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::input::char_word, 0xFFB2_7EB0) {
        return;
    }
    if c.call(super::anim::anim_set_rate, 0xFFB2_7EE0) {
        return;
    }
    cpu_turn_r7dc0_7ee0(c);
}

fn cpu_turn_r7dc0_7ee0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_7F30) {
        return;
    }
    cpu_turn_r7dc0_c(c);
}

pub fn cpu_turn_r7dc0_c(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_7F50) {
        return;
    }
    cpu_turn_r7dc0_d(c);
}

pub fn cpu_turn_r7dc0_d(c: &mut Ctx) {
    if c.call(super::cpu::anim_tick_stub, 0xFFB2_7F70) {
        return;
    }
    c.a[0] = c.ld(c.a[9], 1);
    if c.cc(Cc::Ne) {
        return cpu_turn_r7dc0_7ee0(c);
    }
    super::jump_ptr(c, 0xFFB3_A090);
}

pub fn jade_df_lk_r0990(c: &mut Ctx) {
    c.a[1] = c.movi(0x217);
    if c.call(super::misc::move_begin_action, 0xFFA5_08F0) {
        return;
    }
    c.a[0] = c.movi(0xFFA5_10E0);
    if c.call(super::animcmd::palette_temp, 0xFFA5_0950) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::char_sound, 0xFFA5_0990) {
        return;
    }
    jade_df_lk_r0990_b(c);
}

pub fn jade_df_lk_r0990_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::combo::spawn_misc_proc, 0xFFA5_09E0) {
        return;
    }
    c.a[9] = c.movi(0x12);
    if c.call(super::misc::char_anim_jmp, 0xFFA5_0A20) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::anim::anim_set_rate, 0xFFA5_0A60) {
        return;
    }
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA5_0AC0) {
        return;
    }
    c.a[10] = c.movk(0x5);
    jade_df_lk_r0990_0ad0(c);
}

fn jade_df_lk_r0990_0ad0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_0B20) {
        return;
    }
    super::special::jade_df_lk_b(c);
}

fn jade_df_lk_r0990_0c50(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_0CA0) {
        return;
    }
    super::special::jade_df_lk_d(c);
}

fn jade_df_lk_r0990_0db0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_0E00) {
        return;
    }
    super::special::jade_df_lk_e(c);
}

fn jade_df_lk_r0990_0ed0(c: &mut Ctx) {
    c.a[9] = c.movi(0x12);
    if c.call(super::anim::char_anim_step, 0xFFA5_0F20) {
        return;
    }
    if c.call(super::misc::anim_last_frame, 0xFFA5_0F50) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFA5_0F80) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFA5_0FB0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.b[2] = c.mov(c.b[2]);
    if c.cc(Cc::Eq) {
        return jade_df_lk_r0990_1010(c);
    }
    c.a[0] = c.movi(0x20);
    jade_df_lk_r0990_1010(c);
}

fn jade_df_lk_r0990_1010(c: &mut Ctx) {
    if c.call(super::process::process_sleep, 0xFFA5_1040) {
        return;
    }
    super::special::jade_df_lk_g(c);
}

pub fn bridge_piece_proc_ra100(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFF96_A6C0, 0xFF95_9FC0) {  // random_signed
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x4000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x20);
    c.a[1] = c.movi(0x8);
    if super::call_ptr(c, 0xFF9A_F680, 0xFF95_A070) {  // random_range
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    bridge_piece_proc_ra100_a080(c);
}

fn bridge_piece_proc_ra100_a080(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF95_A0D0) {
        return;
    }
    super::stage::bridge_piece_proc_b(c);
}

pub fn bridge_piece_proc_ra100_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return bridge_piece_proc_ra100_a080(c);
    }
    c.jump = Some(c.a[11]);
}

pub fn react_jade_df_lk_ra150(c: &mut Ctx) {
    c.a[6] = c.movk(0x3);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_A0B0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_A110) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_A150) {
        return;
    }
    react_jade_df_lk_ra150_b(c);
}

pub fn react_jade_df_lk_ra150_b(c: &mut Ctx) {
    if c.call(super::react::pick_random_inline2, 0xFFAE_A180) {
        return;
    }
    c.a[0] = c.movi(0x0006_0000);
    c.a[1] = c.movi(0xFFFC_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_A230, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_jade_df_lk_ra180(c: &mut Ctx) {
    c.a[6] = c.movk(0x3);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_A0B0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_A110) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_A150) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_A180) {
        return;
    }
    react_jade_df_lk_ra180_b(c);
}

pub fn react_jade_df_lk_ra180_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0006_0000);
    c.a[1] = c.movi(0xFFFC_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_A230, 0xFF9B_41E0);  // fighter_jump0
}

pub fn char_anim_alt_jmp_r13d0(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB0_2A90);  // char_anim_alt
}

pub fn char_anim_alt_jmp_r13d0_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}

pub fn fighter_palette_r4380(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.btst(c.a[0], 0x5);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB0_45D0);
    }
    fighter_palette_r4380_b(c);
}

pub fn fighter_palette_r4380_b(c: &mut Ctx) {
    if c.call(super::fighter::main_palette_ok, 0xFFB0_43A0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB0_4460);  // fighter_alt_palette
    }
    c.a[1] = c.ld(c.a[8] + 0x160, 0);
    c.a[1] = c.and(c.a[1], 0xFFFF_FFBF);
    c.st_(c.a[8] + 0x160, 0, c.a[1]);
    c.a[0] = c.movi(0xFFB0_48E0);
    super::jump_ptr(c, 0xFFB0_4500);
}

pub fn fighter_alt_palette_r4500(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x160, 0);
    c.a[1] = c.or(c.a[1], 0x40);
    c.st_(c.a[8] + 0x160, 0, c.a[1]);
    c.a[0] = c.movi(0xFFB0_4C20);
    fighter_alt_palette_r4500_b(c);
}

pub fn fighter_alt_palette_r4500_b(c: &mut Ctx) {
    if c.call(super::obj::char_long, 0xFFB0_4530) {
        return;
    }
    if c.call(super::objfx::obj_set_palette, 0xFFB0_4560) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[0] = c.and(c.a[0], 0xFFFF_FFDF);
    c.st_(c.a[13] + 0x210, 0, c.a[0]);
}

pub fn fighter_alt_palette_r4500_c(_c: &mut Ctx) {
}

pub fn match_input_seq_rd4f0(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    if c.call(super::moves::move_buttons_ok, 0xFF9C_D0E0) {
        return;
    }
    if c.cc(Cc::Ne) {
        return match_input_seq_rd4f0_d310(c);
    }
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[9] = c.ld(a, 0);
    if c.cc(Cc::Eq) {
        return match_input_seq_rd4f0_d390(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[13]);
    c.a[13] = c.ld(c.a[13] + 0x290, 1);
    if c.call(super::obj::opp_is_right, 0xFF9C_D170) {
        return;
    }
    c.mmfm_sp(&[13]);
    c.push(c.st);
    c.a[7] = c.ld(c.a[11], 0);
    c.cmp(c.a[7], 0x6);
    if c.cc(Cc::Ge) {
        return match_input_seq_rd4f0_d210(c);
    }
    if c.call(super::input::press_hist_of_a8, 0xFF9C_D200) {
        return;
    }
    match_input_seq_rd4f0_d230(c);
}

fn match_input_seq_rd4f0_d210(c: &mut Ctx) {
    if c.call(super::input::stick_hist_of_a8, 0xFF9C_D230) {
        return;
    }
    match_input_seq_rd4f0_d230(c);
}

fn match_input_seq_rd4f0_d230(c: &mut Ctx) {
    c.popst();
    if c.cc(Cc::Lo) {
        return match_input_seq_rd4f0_d270(c);
    }
    c.a[11] = c.add(c.a[11], 0x60);
    match_input_seq_rd4f0_d270(c);
}

fn match_input_seq_rd4f0_d270(c: &mut Ctx) {
    c.a[10] = c.ld(0x0105_D800, 0);
    match_input_seq_rd4f0_d2a0(c);
}

fn match_input_seq_rd4f0_d2a0(c: &mut Ctx) {
    loop {
        let a = c.a[11];
        c.a[11] = c.a[11].wrapping_add(c.fsize(0));
        c.a[8] = c.ld(a, 0);
        if c.cc(Cc::Eq) {
            return match_input_seq_rd4f0_d350(c);
        }
        if c.call(super::input::hist_prev, 0xFF9C_D2E0) {
            return;
        }
        c.a[8] = c.sll(c.a[8], 0x10);
        c.cmpxy(c.a[0], c.a[8]);
        if c.cc(Cc::Eq) {
            continue;
        }
        return match_input_seq_rd4f0_d310(c);
    }
}

fn match_input_seq_rd4f0_d310(c: &mut Ctx) {
    c.mmfm_sp(&[8]);
    c.setc(false);
}

fn match_input_seq_rd4f0_d350(c: &mut Ctx) {
    c.a[0] = c.zext(c.a[0], 0);
    c.a[10] = c.sub(c.a[10], c.a[0]);
    c.cmp(c.a[10], c.a[9]);
    if c.cc(Cc::Hi) {
        return match_input_seq_rd4f0_d310(c);
    }
    match_input_seq_rd4f0_d390(c);
}

fn match_input_seq_rd4f0_d390(c: &mut Ctx) {
    c.mmfm_sp(&[8]);
    c.setc(true);
}

fn match_input_seq_rd4f0_d490(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFF9C_D4C0) {
        return;
    }
    if c.call(super::combo::combo_end, 0xFF9C_D4F0) {
        return;
    }
    match_input_seq_rd4f0_b(c);
}

pub fn match_input_seq_rd4f0_b(c: &mut Ctx) {
    if c.call(super::human::proc_stack_reset, 0xFF9C_D520) {
        return;
    }
    if c.call(super::human::morph_timeout, 0xFF9C_D550) {
        return;
    }
    c.a[4] = c.ld(c.a[13] + 0x210, 0);
    c.btst(c.a[4], 0x6);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFB5_FB00);  // fighter_collapse
    }
    c.btst(c.a[4], 0x0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF81_F920);
    }
    super::jump_ptr(c, 0xFFB2_10E0);  // cpu_think
}

pub fn bridge_piece_drift_r9ef0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], c.a[2]);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.mmfm_sp(&[11]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF95_9EC0) {
        return;
    }
    super::stage::bridge_piece_drift_b(c);
}

pub fn bridge_piece_drift_r9ef0_b(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x40, 1);
    c.a[2] = c.ld(c.a[8] + 0x60, 1);
    c.jump = Some(c.a[11]);
}

pub fn cpu_run_to_r2b80(c: &mut Ctx) {
    if c.call(super::cpu::run_begin, 0xFFB2_2A70) {
        return;
    }
    cpu_run_to_r2a70_b(c);
}

pub fn cpu_run_to_r2b80_b(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_2BA0) {
        return;
    }
    super::cpu::cpu_run_reacted(c);
}

pub fn bridge_obj_proc_r9cf0(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[1]);
    c.st_(c.a[13] + 0x250, 0, c.a[2]);
    bridge_obj_proc_r9cf0_9c60(c);
}

fn bridge_obj_proc_r9cf0_9c60(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[13] + 0x230, 0);
    c.a[2] = c.ld(c.a[13] + 0x250, 0);
    if c.call(super::stage::bridge_piece_drift, 0xFF95_9CC0) {
        return;
    }
    super::stage::bridge_obj_proc_b(c);
}

pub fn bridge_obj_proc_r9cf0_b(c: &mut Ctx) {
    c.a[1] = c.ld(0x0105_DAC0, 0);
    c.a[1] = c.add(c.a[1], 0x18F);
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Lt) {
        return bridge_obj_proc_r9cf0_9c60(c);
    }
    super::pstk_ret(c, 0xFF95_9DA0);
}

pub fn jump_angled_begin_r22e0(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[5] = c.mov(c.a[9]);
    c.a[9] = c.movi(0x39);
    if c.call(super::obj::char_anim, 0xFF82_2260) {
        return;
    }
    c.a[7] = c.mov(c.a[9]);
    if c.call(super::misc::anim_last_frame, 0xFF82_22A0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::sound::sound_group_pick, 0xFF82_22E0) {
        return;
    }
    jump_angled_begin_r22e0_b(c);
}

pub fn jump_angled_begin_r22e0_b(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.a[9] = c.mov(c.a[0]);
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[4], 0x4);
    if c.cc(Cc::Eq) {
        return jump_angled_begin_r22e0_2360(c);
    }
    c.a[9] = c.mov(c.a[1]);
    jump_angled_begin_r22e0_2360(c);
}

fn jump_angled_begin_r22e0_2360(c: &mut Ctx) {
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
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    let src = c.a[8] + 0x90;
    let dst = c.a[13] + 0x310;
    c.mvm(src, dst, 0);
    if c.call(super::obj::opp_is_right, 0xFF82_2490) {
        return;
    }
    if c.cc(Cc::Hs) {
        return jump_angled_begin_r22e0_24b0(c);
    }
    c.a[11] = c.neg(c.a[11]);
    jump_angled_begin_r22e0_24b0(c);
}

fn jump_angled_begin_r22e0_24b0(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[6] = c.movi(0xFF82_2610);
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x3);
    c.a[11] = c.movk(0x4);
    super::pstk_call(c, 0xFF82_2570, 0xFF9B_41F0);  // fighter_jump
}

pub fn jump_punch_rb290(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAC_B260) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFFAC_B290) {
        return;
    }
    jump_punch_rb290_b(c);
}

pub fn jump_punch_rb290_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_B2D0) {
        return;
    }
    c.a[0] = c.movi(0xC);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movi(0x201);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xC);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x18);
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_B3F0, 0xFFAC_BF70);  // jump_attack_air
}

pub fn jump_punch_rb290_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x60C);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[1] = c.clr();
    c.st_(c.a[13] + 0x290, 1, c.a[1]);
    c.a[0] = c.movk(0x3);
    c.a[1] = c.clr();
    c.a[3] = c.movi(0xC000);
    c.st_(c.a[8] + 0x20, 1, c.a[3]);
    super::pstk_call(c, 0xFFAC_B5F0, 0xFF9B_44F0);  // fighter_air_wait
}

fn jump_punch_rb290_b660(c: &mut Ctx) {
    c.a[0] = c.movi(0x60C);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAC_C9F0);
}

pub fn jump_punch_rb2d0(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAC_B260) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFFAC_B290) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_B2D0) {
        return;
    }
    jump_punch_rb2d0_b(c);
}

pub fn jump_punch_rb2d0_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xC);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movi(0x201);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xC);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x18);
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_B3F0, 0xFFAC_BF70);  // jump_attack_air
}

fn jump_punch_rb2d0_b660(c: &mut Ctx) {
    c.a[0] = c.movi(0x60C);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAC_C9F0);
}

pub fn throw_begin_rebb0(c: &mut Ctx) {
    if c.call(super::throw::throw_sound_3, 0xFFAB_EBB0) {
        return;
    }
    throw_begin_rebb0_b(c);
}

pub fn throw_begin_rebb0_b(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFFAB_EBE0) {
        return;
    }
    if c.call(super::fighter::dark_flash_38, 0xFFAB_EC10) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::obj::delete_attached_obj, 0xFFAB_EC60) {
        return;
    }
    c.a[0] = c.movi(0x30);
    c.st_(0x0106_2140, 0, c.a[0]);
    c.a[0] = c.movi(0xFFAB_EFF0);
    if c.call(super::input::char_word, 0xFFAB_ED10) {
        return;
    }
    c.a[9] = c.mov(c.a[0]);
    if c.call(super::throw::opp_char_anim, 0xFFAB_ED50) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[9] = c.movi(0x23);
    if c.call(super::obj::char_anim, 0xFFAB_EDD0) {
        return;
    }
    c.a[0] = c.movi(0xFF9B_3FB0);
    if c.call(super::misc::call_as_opponent, 0xFFAB_EE30) {
        return;
    }
    c.a[0] = c.movi(0xFF9A_ECE0);
    if c.call(super::misc::call_as_opponent, 0xFFAB_EE90) {
        return;
    }
    c.a[0] = c.movi(0xFF9B_05D0);
    if c.call(super::misc::call_as_opponent, 0xFFAB_EEF0) {
        return;
    }
    c.a[0] = c.movi(0x504);
    if c.call(super::throw::throw_grab_start, 0xFFAB_EF30) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::throw::kode_flag_test, 0xFFAB_EF80) {
        return;
    }
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[0] = c.movi(0x32);
    if c.call(super::combo::spawn_misc_proc, 0xFFAB_EFE0) {
        return;
    }
}

pub fn kunglao_throw_r7510(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_7510) {
        return;
    }
    kunglao_throw_r7510_b(c);
}

pub fn kunglao_throw_r7510_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_7520, 0xFFAB_EAE0);  // throw_anim
}

pub fn kunglao_throw_r75d0(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_7510) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_7520, 0xFFAB_EAE0);  // throw_anim
}

pub fn kunglao_throw_r75d0_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_75E0, 0xFF9B_C550);  // anim_play_c
}

pub fn anim_step_both_rc610(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFF9B_C610) {
        return;
    }
    anim_step_both_rc610_b(c);
}

pub fn anim_step_both_rc610_b(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9, 13]);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    c.a[8] = c.mov(c.a[10]);
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::anim::anim_step, 0xFF9B_C690) {
        return;
    }
    c.push(c.st);
    c.a[11] = c.mov(c.a[9]);
    c.popst();
    c.mmfm_sp(&[8, 9, 13]);
}

pub fn anim_step_both_rc690(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFF9B_C610) {
        return;
    }
    c.mmtm_sp(&[8, 9, 13]);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    c.a[8] = c.mov(c.a[10]);
    c.a[9] = c.mov(c.a[11]);
    if c.call(super::anim::anim_step, 0xFF9B_C690) {
        return;
    }
    anim_step_both_rc690_b(c);
}

pub fn anim_step_both_rc690_b(c: &mut Ctx) {
    c.push(c.st);
    c.a[11] = c.mov(c.a[9]);
    c.popst();
    c.mmfm_sp(&[8, 9, 13]);
}

pub fn anim_play_c_rc580(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    anim_play_c_rc580_c560(c);
}

fn anim_play_c_rc580_c560(c: &mut Ctx) {
    if c.call(super::misc::anim_step_both, 0xFF9B_C580) {
        return;
    }
    anim_play_c_rc580_b(c);
}

pub fn anim_play_c_rc580_b(c: &mut Ctx) {
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9B_B5E0);
    }
    c.a[0] = c.ld(c.a[12], 1);
    if c.call(super::process::process_sleep, 0xFF9B_C5E0) {
        return;
    }
    super::throw::anim_play_c_slept(c);
}

pub fn throw_victim_land_rd320(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[10]);
    if c.call(super::obj::set_on_ground, 0xFFAB_D260) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAB_D2B0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAB_D2E0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAB_D320) {
        return;
    }
    throw_victim_land_rd320_b(c);
}

pub fn throw_victim_land_rd320_b(c: &mut Ctx) {
    if c.call(super::react::shake_6_6, 0xFFAB_D350) {
        return;
    }
    c.mmfm_sp(&[10]);
}

pub fn throw_victim_land_rd350(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[10]);
    if c.call(super::obj::set_on_ground, 0xFFAB_D260) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAB_D2B0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAB_D2E0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAB_D320) {
        return;
    }
    if c.call(super::react::shake_6_6, 0xFFAB_D350) {
        return;
    }
    throw_victim_land_rd350_b(c);
}

pub fn throw_victim_land_rd350_b(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
}

pub fn throw_victim_fly_rd090(c: &mut Ctx) {
    c.a[10] = c.movi(0x20);
    super::throw::throw_victim_fly_land(c);
}

pub fn throw_victim_fly_rd090_b(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.cc(Cc::Eq) {
        return throw_victim_fly_rd090_d0e0(c);
    }
    if c.call(super::hit::damage_obj, 0xFFAB_D0E0) {
        return;
    }
    throw_victim_fly_rd090_d0e0(c);
}

fn throw_victim_fly_rd090_d0e0(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_D180, 0xFF9B_41E0);  // fighter_jump0
}

pub fn cpu_react_resume_r9160(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[13] + 0x120, 1);
    c.a[11] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[0] = c.ld(c.a[13] + 0x100, 1);
    c.jump = Some(c.a[0]);
}

pub fn cpu_react_resume_r9160_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFB3_9170, 0xFFB3_9200);  // cpu_react_wait
}

pub fn cpu_react_resume_r9160_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

pub fn demo_run_punch(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0x40);
    super::pstk_call(c, 0xFFB3_B120, 0xFFB2_2A40);  // cpu_run_to
}

pub fn demo_run_punch_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_5C90);  // cpu_close_punch
}

pub fn wait_fight_start_r0a60(c: &mut Ctx) {
    if c.call(super::input::fighter_stance, 0xFF9B_09E0) {
        return;
    }
    wait_fight_start_r0a60_09e0(c);
}

fn wait_fight_start_r0a60_09e0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9B_0A30) {
        return;
    }
    super::cpu::wait_fight_slept(c);
}

pub fn wait_fight_start_r0a60_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2150, 0);
    if c.cc(Cc::Eq) {
        return wait_fight_start_r0a60_09e0(c);
    }
    super::pstk_ret(c, 0xFF9B_0AC0);
}

pub fn kombo_loop(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x116);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::attack::kombo_press_clear, 0xFF9F_73B0) {
        return;
    }
    kombo_loop_73b0(c);
}

fn kombo_loop_73b0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[11], 0);
    c.a[0] = c.and(c.a[0], 0xFF);
    if c.call(super::obj::proc_flag0, 0xFF9F_7430) {
        return;
    }
    if c.cc(Cc::Lo) {
        return kombo_loop_7500(c);
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFF9F_7490) {
        return;
    }
    kombo_loop_b(c);
}

pub fn kombo_loop_b(c: &mut Ctx) {
    c.a[0] = super::cpu::skill_ld(c);
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Lo) {
        return kombo_loop_h(c);
    }
    kombo_loop_7690(c);
}

fn kombo_loop_7500(c: &mut Ctx) {
    c.st_(c.a[13] + 0x1E0, 0, c.a[0]);
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFF9F_7570) {
        return;
    }
    kombo_loop_c(c);
}

pub fn kombo_loop_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.sub(c.a[0], 0x3);
    kombo_loop_75a0(c);
}

fn kombo_loop_75a0(c: &mut Ctx) {
    c.st_(c.a[13] + 0x1E0, 0, c.a[0]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9F_7610) {
        return;
    }
    kombo_loop_d(c);
}

pub fn kombo_loop_d(c: &mut Ctx) {
    if c.call(super::misc::close_hp_buttons, 0xFF9F_7630) {
        return;
    }
    if c.cc(Cc::Lo) {
        return kombo_loop_7690(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return kombo_loop_75a0(c);
    }
    if c.cc(Cc::Lo) {
        return kombo_loop_7690(c);
    }
    kombo_loop_g(c);
}

fn kombo_loop_7690(c: &mut Ctx) {
    if c.call(super::obj::opp_grounded, 0xFF9F_76C0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return kombo_loop_7700(c);
    }
    if c.call(super::obj::opp_stop, 0xFF9F_7700) {
        return;
    }
    kombo_loop_7700(c);
}

fn kombo_loop_7700(c: &mut Ctx) {
    if c.call(super::attack::kombo_press_clear, 0xFF9F_7720) {
        return;
    }
    c.a[10] = c.mov(c.a[14]);
    c.a[9] = c.ld(c.a[11] + 0x10, 0);
    c.cmp(c.a[9], 0x1111);
    if c.cc(Cc::Ne) {
        return kombo_loop_77b0(c);
    }
    c.a[0] = c.ld(c.a[11] + 0x50, 1);
    c.jump = Some(c.a[0]);
}

fn kombo_loop_77b0(c: &mut Ctx) {
    if c.call(super::throw::close_anim_segment, 0xFF9F_77D0) {
        return;
    }
    c.a[0] = c.ld(c.a[11] + 0x20, 0);
    c.a[0] = c.srl(c.a[0], 0x8);
    super::pstk_call(c, 0xFF9F_7800, 0xFF9B_B540);  // anim_play
}

pub fn kombo_loop_e(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[11] + 0x40, 0);
    c.a[0] = c.srl(c.a[0], 0x8);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFAF_E240);
    c.a[0] = c.ld(c.a[0], 1);
    if c.call(super::hit::attack_check_desc, 0xFF9F_7920) {
        return;
    }
    if c.cc(Cc::Hs) {
        return kombo_loop_79f0(c);
    }
    if c.call(super::input::run_meter_empty, 0xFF9F_7960) {
        return;
    }
    c.a[7] = c.mov(c.a[11]);
    c.a[11] = c.ld(c.a[11] + 0x50, 1);
    if c.cc(Cc::Mi) {
        return kombo_loop_73b0(c);
    }
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::process::process_sleep, 0xFF9F_79E0) {
        return;
    }
    kombo_loop_f(c);
}

pub fn kombo_loop_f(c: &mut Ctx) {
    kombo_loop_7ad0(c);
}

fn kombo_loop_79f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFF9F_7A40) {
        return;
    }
    kombo_loop_g(c);
}

pub fn kombo_loop_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x5);
    if c.call(super::process::process_sleep, 0xFF9F_7A90) {
        return;
    }
    kombo_loop_h(c);
}

pub fn kombo_loop_h(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[11] + 0x30, 0);
    if c.call(super::throw::close_anim_segment, 0xFF9F_7AD0) {
        return;
    }
    kombo_loop_7ad0(c);
}

fn kombo_loop_7ad0(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

pub fn react_f_lk_r8640(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAE_85D0) {
        return;
    }
    super::react::react_f_lk_sounded(c);
}

pub fn react_f_lk_r8640_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0004);
    if c.call(super::attack::shake_screen, 0xFFAE_86A0) {
        return;
    }
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_8710) {
        return;
    }
    if c.call(super::obj::flags_set_4, 0xFFAE_8740) {
        return;
    }
    c.a[0] = c.movi(0x0001_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_87A0) {
        return;
    }
    c.a[9] = c.movi(0x0004_001C);
    super::pstk_call(c, 0xFFAE_87D0, 0xFF9B_B100);  // char_anim_play
}

pub fn sound_2_shake_r7550(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_7550) {
        return;
    }
    sound_2_shake_r7550_b(c);
}

pub fn sound_2_shake_r7550_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_75B0) {
        return;
    }
}

pub fn react_kombo_12_r6260(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_6240) {
        return;
    }
    if c.call(super::sound::sound_2_shake, 0xFFAE_6260) {
        return;
    }
    react_kombo_12_r6260_b(c);
}

pub fn react_kombo_12_r6260_b(c: &mut Ctx) {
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
    super::game::react_kombo_12_b(c);
}

pub fn react_kombo_12_r6330(c: &mut Ctx) {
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
    react_kombo_12_r6330_b(c);
}

pub fn react_kombo_12_r6330_b(c: &mut Ctx) {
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
    super::game::react_kombo_12_b(c);
}

pub fn react_kombo_15_r6e40(c: &mut Ctx) {
    if c.call(super::sound::sound_2_shake, 0xFFAE_6E40) {
        return;
    }
    react_kombo_15_r6e40_b(c);
}

pub fn react_kombo_15_r6e40_b(c: &mut Ctx) {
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

pub fn react_kombo_15_r6f10(c: &mut Ctx) {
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
    react_kombo_15_r6f10_b(c);
}

pub fn react_kombo_15_r6f10_b(c: &mut Ctx) {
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

pub fn fighters_create_r0d00(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.movi(0x0105_F310);
    if c.call(super::fighter::fighter_shadow_y, 0xFFB0_0C20) {
        return;
    }
    c.a[0] = c.ld(0x0106_15E0, 0);
    c.a[1] = c.movi(0x0105_F320);
    if c.call(super::fighter::fighter_shadow_y, 0xFFB0_0CA0) {
        return;
    }
    c.a[0] = c.ld(0x0105_B950, 1);
    if c.cc(Cc::Mi) {
        return fighters_create_r0d00_0d30(c);
    }
    if c.call(super::fighter::p2_fighter_create, 0xFFB0_0D00) {
        return;
    }
    fighters_create_r0d00_b(c);
}

pub fn fighters_create_r0d00_b(c: &mut Ctx) {
    if c.call(super::fighter::p1_fighter_create, 0xFFB0_0D20) {
        return;
    }
    fighters_create_r0d70_b(c);
}

fn fighters_create_r0d00_0d30(c: &mut Ctx) {
    if c.call(super::fighter::p1_fighter_create, 0xFFB0_0D50) {
        return;
    }
    if c.call(super::fighter::p2_fighter_create, 0xFFB0_0D70) {
        return;
    }
    fighters_create_r0d70_b(c);
}

pub fn reptile_fatality_a_rf0d0(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9F_ED90, 0xFFA2_74C0);  // fatality_begin
}

pub fn reptile_fatality_a_rf0d0_b(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA0_0230);
    if c.call(super::throw::opp_set_entry, 0xFF9F_F130) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFF9F_F180) {
        return;
    }
    super::finish::reptile_fatality_a_f(c);
}

pub fn opp_set_entry_stub_r7ee0(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8B20);  // opp_set_entry
}

pub fn opp_set_entry_stub_r7ee0_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_E460);  // victory_pose
}

pub fn opp_set_entry_stub_r7ee0_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

pub fn alt_anim0_rate4_r1830(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::anim::alt_anim0_rate(c);
}

pub fn alt_anim0_rate4_r1830_b(c: &mut Ctx) {
    c.a[9] = c.clr();
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAB_1860) {
        return;
    }
    c.mmfm_sp(&[0]);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

pub fn smoke_fat_a_fall_r5fd0(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    super::game::smoke_fat_a_fall_b(c);
}

fn smoke_fat_a_fall_r5fd0_5f90(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[2]);
    if c.call(super::game::char_sound_stub2, 0xFFA0_5FD0) {
        return;
    }
    smoke_fat_a_fall_r5fd0_b(c);
}

pub fn smoke_fat_a_fall_r5fd0_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.sra(c.a[0], 0x1);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.jump = Some(c.a[10]);
}

pub fn smoke_fat_a_fall_r5e20(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    super::game::smoke_fat_a_fall_b(c);
}

pub fn smoke_fat_a_fall_r5e20_b(c: &mut Ctx) {
    c.a[11] = c.sub(c.a[11], 0x1);
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x8000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    if c.cc(Cc::Mi) {
        return super::game::smoke_fat_a_fall_b(c);
    }
    c.a[5] = c.ld(c.a[8] + 0xB0, 0);
    c.a[6] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[5], c.a[6]);
    if c.cc(Cc::Lt) {
        return super::game::smoke_fat_a_fall_b(c);
    }
    c.a[0] = c.movk(0x8);
    c.a[2] = c.ld(c.a[13] + 0x230, 0);
    c.a[2] = c.xor(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return smoke_fat_a_fall_r5e20_5f90(c);
    }
    c.a[0] = c.movk(0x9);
    smoke_fat_a_fall_r5e20_5f90(c);
}

fn smoke_fat_a_fall_r5e20_5f90(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[2]);
    if c.call(super::game::char_sound_stub2, 0xFFA0_5FD0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.sra(c.a[0], 0x1);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.jump = Some(c.a[10]);
}

pub fn shang_fbb_lk_r9f90(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0xF);
    if c.call(super::proj::move_begin_action_flip, 0xFFAA_9EC0) {
        return;
    }
    c.a[9] = c.movi(0x0003_0019);
    super::pstk_call(c, 0xFFAA_9EF0, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn shang_fbb_lk_r9f90_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x203);
    c.a[7] = c.movi(0xFFAA_A1B0);
    if c.call(super::process::process_create, 0xFFAA_A010) {
        return;
    }
    if c.call(super::obj::copy_opp_to_a0, 0xFFAA_A030) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAA_A040, 0xFF9B_B540);  // anim_play
}

pub fn shang_eruption_burst_rac70(c: &mut Ctx) {
    c.a[0] = c.movk(0xC);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.clr();
    if c.call(super::misc::char_sound_stub, 0xFFAA_AC70) {
        return;
    }
    shang_eruption_burst_rac70_b(c);
}

pub fn shang_eruption_burst_rac70_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAA_ACD0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAA_ACE0, 0xFF9B_B540);  // anim_play
}

pub fn react_shang_fbb_lk_rc9c0(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.movk(0x1);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_C980) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_C9C0) {
        return;
    }
    react_shang_fbb_lk_rc9c0_b(c);
}

pub fn react_shang_fbb_lk_rc9c0_b(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAD_C9F0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAD_CA20) {
        return;
    }
    c.a[0] = c.movi(0xFFFD_0000);
    c.a[1] = c.movi(0xFFF7_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_CAD0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn shang_eruption_proj_rab70(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[11]);
    c.a[9] = c.movi(0x1A);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_A580) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if c.call(super::spear::attached_obj_create, 0xFFAA_A5B0) {
        return;
    }
    c.mmfm_sp(&[11]);
    c.st_(c.a[10] + 0x90, 0, c.a[11]);
    c.a[1] = c.ld(0x0105_F460, 0);
    c.a[1] = c.sub(c.a[1], 0x10);
    c.st_(c.a[10] + 0xB0, 0, c.a[1]);
    if c.call(super::objlist::obj_insert, 0xFFAA_A690) {
        return;
    }
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAA_A6B0, 0xFF9B_B540);  // anim_play
}

fn shang_eruption_proj_rab70_a9f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_AA40) {
        return;
    }
    super::proj::shang_eruption_proj_c(c);
}

fn shang_eruption_proj_rab70_ab40(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_AB70) {
        return;
    }
    shang_eruption_proj_rab70_b(c);
}

pub fn shang_eruption_proj_rab70_b(c: &mut Ctx) {
    if c.call(super::hit::obj_bottom_y, 0xFFAA_ABA0) {
        return;
    }
    c.a[0] = c.ld(0x0105_D890, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Gt) {
        return shang_eruption_proj_rab70_a9f0(c);
    }
    super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
}

pub fn sonya_leg_grab_r47a0(c: &mut Ctx) {
    c.a[1] = c.movi(0x110);
    if c.call(super::moves::move_begin_action_jmp, 0xFFAC_4770) {
        return;
    }
    if c.call(super::misc::swing_sound_big, 0xFFAC_47A0) {
        return;
    }
    sonya_leg_grab_r47a0_b(c);
}

pub fn sonya_leg_grab_r47a0_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x10);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim_alt, 0xFFAC_4810) {
        return;
    }
    c.a[0] = c.movi(0x0002_0003);
    super::pstk_call(c, 0xFFAC_4840, 0xFF9B_B840);  // anim_play_n
}

fn sonya_leg_grab_r47a0_4fd0(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFAC_5000) {
        return;
    }
    c.a[0] = c.movi(0x18);
    sonya_leg_grab_r47a0_5050(c);
}

fn sonya_leg_grab_r47a0_5030(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    sonya_leg_grab_r47a0_5050(c);
}

fn sonya_leg_grab_r47a0_5050(c: &mut Ctx) {
    c.a[1] = c.movi(0x608);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::process::process_sleep, 0xFFAC_50C0) {
        return;
    }
    super::game::sonya_leg_grab_g(c);
}

pub fn sonya_leg_grab_r4b60(c: &mut Ctx) {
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

pub fn sonya_leg_grab_r4b60_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::game::opp_sound_group, 0xFFAC_4BA0) {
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

fn sonya_leg_grab_r4b60_4fd0(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFAC_5000) {
        return;
    }
    c.a[0] = c.movi(0x18);
    sonya_leg_grab_r4b60_5050(c);
}

fn sonya_leg_grab_r4b60_5030(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    sonya_leg_grab_r4b60_5050(c);
}

fn sonya_leg_grab_r4b60_5050(c: &mut Ctx) {
    c.a[1] = c.movi(0x608);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::process::process_sleep, 0xFFAC_50C0) {
        return;
    }
    super::game::sonya_leg_grab_g(c);
}

pub fn opp_sound_group_r6790(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if c.call(super::sound::sound_group_pick, 0xFFB5_6790) {
        return;
    }
    opp_sound_group_r6790_b(c);
}

pub fn opp_sound_group_r6790_b(c: &mut Ctx) {
    c.mmfm_sp(&[8]);
}

pub fn sonya_leg_grab_r4ba0(c: &mut Ctx) {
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

pub fn sonya_leg_grab_r4ba0_b(c: &mut Ctx) {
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

fn sonya_leg_grab_r4ba0_4fd0(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFAC_5000) {
        return;
    }
    c.a[0] = c.movi(0x18);
    sonya_leg_grab_r4ba0_5050(c);
}

fn sonya_leg_grab_r4ba0_5030(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    sonya_leg_grab_r4ba0_5050(c);
}

fn sonya_leg_grab_r4ba0_5050(c: &mut Ctx) {
    c.a[1] = c.movi(0x608);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::process::process_sleep, 0xFFAC_50C0) {
        return;
    }
    super::game::sonya_leg_grab_g(c);
}

pub fn sonya_leg_grab_r4d90(c: &mut Ctx) {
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

pub fn sonya_leg_grab_r4d90_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movk(0x3);
    c.a[2] = c.movk(0x5);
    super::pstk_call(c, 0xFFAC_4DE0, 0xFF9B_8780);  // opp_shake
}

fn sonya_leg_grab_r4d90_4fd0(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFAC_5000) {
        return;
    }
    c.a[0] = c.movi(0x18);
    sonya_leg_grab_r4d90_5050(c);
}

fn sonya_leg_grab_r4d90_5030(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    sonya_leg_grab_r4d90_5050(c);
}

fn sonya_leg_grab_r4d90_5050(c: &mut Ctx) {
    c.a[1] = c.movi(0x608);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::process::process_sleep, 0xFFAC_50C0) {
        return;
    }
    super::game::sonya_leg_grab_g(c);
}

pub fn sonya_leg_grab_victim_r5380(c: &mut Ctx) {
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
    sonya_leg_grab_victim_r5380_b(c);
}

pub fn sonya_leg_grab_victim_r5380_b(c: &mut Ctx) {
    if c.call(super::react::shake_6_6, 0xFFAC_53B0) {
        return;
    }
    c.a[10] = c.movi(0x23);
    c.a[0] = c.ld(c.a[13] + 0x390, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Ls) {
        return sonya_leg_grab_victim_r5380_5430(c);
    }
    c.a[10] = c.sra(c.a[10], 0x2);
    sonya_leg_grab_victim_r5380_5430(c);
}

fn sonya_leg_grab_victim_r5380_5430(c: &mut Ctx) {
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

pub fn sonya_leg_grab_victim_r53b0(c: &mut Ctx) {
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
    sonya_leg_grab_victim_r53b0_b(c);
}

pub fn sonya_leg_grab_victim_r53b0_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x23);
    c.a[0] = c.ld(c.a[13] + 0x390, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Ls) {
        return sonya_leg_grab_victim_r53b0_5430(c);
    }
    c.a[10] = c.sra(c.a[10], 0x2);
    sonya_leg_grab_victim_r53b0_5430(c);
}

fn sonya_leg_grab_victim_r53b0_5430(c: &mut Ctx) {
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

pub fn display_restart(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_D820, 0, c.a[0]);
    c.st_(0x0106_2160, 0, c.a[0]);
    c.a[0] = c.not(c.a[0]);
    c.st_(0x0105_D810, 0, c.a[0]);
    if c.call(display_start_fffc, 0xFF9B_2090) {
        return;
    }
    c.a[1] = c.movi(0x38);
    c.st_(0x0105_D7C0, 1, c.a[1]);
    c.a[0] = c.movi(0x00FD_0000);
    c.st_(0x01A0_00C0, 1, c.a[0]);
}

pub fn streaks_table_draw(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB6_9310) {
        return;
    }
    streaks_table_draw_b(c);
}

pub fn streaks_table_draw_b(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB6_A5B0);
    c.a[1] = c.movi(0x11);
    c.a[7] = c.movi(0xFF9B_77F0);
    if c.call(super::process::process_create, 0xFFB6_93C0) {
        return;
    }
    c.a[9] = c.movi(0x0024_0014);
    if c.call(super::cmos::cmos_page_c0, 0xFFB6_9410) {
        return;
    }
    c.a[7] = c.movi(0x0140_C000);
    c.a[0] = c.movk(0x1);
    c.a[5] = c.movi(0x101);
    c.a[14] = c.movk(0x1);
    if c.call(super::attract::streaks_column, 0xFFB6_94A0) {
        return;
    }
    c.a[5] = c.movi(0xD0D);
    c.a[14] = c.movk(0x9);
    if c.call(super::attract::streaks_column, 0xFFB6_94F0) {
        return;
    }
    c.a[5] = c.movi(0x707);
    c.a[14] = c.movk(0x5);
    if c.call(super::attract::streaks_column, 0xFFB6_9540) {
        return;
    }
    super::pstk_ret(c, 0xFFB6_9560);
}

pub fn streaks_table_draw_r94a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB6_9310) {
        return;
    }
    streaks_table_draw_b(c);
}

pub fn streaks_table_draw_r94a0_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xD0D);
    c.a[14] = c.movk(0x9);
    if c.call(super::attract::streaks_column, 0xFFB6_94F0) {
        return;
    }
    c.a[5] = c.movi(0x707);
    c.a[14] = c.movk(0x5);
    if c.call(super::attract::streaks_column, 0xFFB6_9540) {
        return;
    }
    super::pstk_ret(c, 0xFFB6_9560);
}

pub fn streaks_table_draw_r94f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB6_9310) {
        return;
    }
    streaks_table_draw_b(c);
}

pub fn streaks_table_draw_r94f0_b(c: &mut Ctx) {
    c.a[5] = c.movi(0x707);
    c.a[14] = c.movk(0x5);
    if c.call(super::attract::streaks_column, 0xFFB6_9540) {
        return;
    }
    super::pstk_ret(c, 0xFFB6_9560);
}

pub fn streaks_table_draw_r9540(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB6_9310) {
        return;
    }
    streaks_table_draw_b(c);
}

pub fn streaks_table_draw_r9540_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB6_9560);
}

pub fn round_setup_rd640(c: &mut Ctx) {
    if c.call(super::round::round_setup_nop, 0xFF80_D0C0) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::round::set_game_state, 0xFF80_D110) {
        return;
    }
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return round_setup_rd640_d1a0(c);
    }
    if c.call(super::hud::screen_reset_hud, 0xFF80_D1A0) {
        return;
    }
    round_setup_rd640_d1a0(c);
}

fn round_setup_rd640_d1a0(c: &mut Ctx) {
    if c.call(video_reset, 0xFF80_D1D0) {
        return;
    }
    if c.call(super::hud::hud_setup, 0xFF80_D200) {
        return;
    }
    c.a[0] = c.movi(0xFFDD_6F30);
    if c.call(super::palette::palette_get, 0xFF80_D260) {
        return;
    }
    c.a[0] = c.movi(0xFF9A_2E20);
    c.st_(0x0105_D850, 1, c.a[0]);
    if c.call(super::obj::frame_task_off, 0xFF80_D2F0) {
        return;
    }
    if c.call(super::round::stage_by_chars, 0xFF80_D310) {
        return;
    }
    if c.call(super::round::round_start_reset, 0xFF80_D330) {
        return;
    }
    if c.call(super::hud::wins_icons_show, 0xFF80_D360) {
        return;
    }
    if c.call(super::hud::hud_idle_side, 0xFF80_D390) {
        return;
    }
    if c.call(super::hud::match_wins_show, 0xFF80_D3C0) {
        return;
    }
    if c.call(super::hud::hud_show, 0xFF80_D3F0) {
        return;
    }
    super::pstk_call(c, 0xFF80_D3F0, 0xFF81_08B0);  // vs_kode_check
}

pub fn round_setup_rd640_b(c: &mut Ctx) {
    if c.call(super::fighter::both_shadows_on, 0xFF80_D670) {
        return;
    }
    c.a[0] = c.movi(0x7);
    if c.call(super::round::set_game_state, 0xFF80_D6C0) {
        return;
    }
    if c.call(super::round::stage_music, 0xFF80_D6E0) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF81_19E0);
    if c.call(super::process::process_create, 0xFF80_D760) {
        return;
    }
    c.a[10] = c.movi(0x20);
    super::pstk_call(c, 0xFF80_D780, 0xFF96_BC90);  // round_fade_in
}

pub fn round_announce_r1cc0(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2290, 0);
    c.cmp(c.a[0], 0x4);
    if c.cc(Cc::Hi) {
        return round_announce_r1cc0_b(c);
    }
    c.a[0] = c.add(c.a[0], 0x10);
    if c.call(super::sound::sound_call, 0xFF81_1CC0) {
        return;
    }
    round_announce_r1cc0_b(c);
}

pub fn round_announce_r1cc0_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF81_7240);
    c.a[9] = c.movi(0x0058_00C8);
    super::pstk_call(c, 0xFF81_1D20, 0xFFB6_2D70);  // text_style_a
}

pub fn round_intro_proc_r1b90(c: &mut Ctx) {
    c.a[0] = c.movi(0x13);
    if c.call(super::combo::spawn_misc_proc, 0xFF81_1A30) {
        return;
    }
    super::pstk_call(c, 0xFF81_1A30, 0xFF81_1C10);  // round_announce
}

pub fn round_intro_proc_r1b90_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFF81_1BE0) {
        return;
    }
    super::round::round_intro_done(c);
}

pub fn cpu_walk_back_to_r2e90(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_2DB0) {
        return;
    }
    if c.call(super::cpu::cpu_walk_back_start, 0xFFB2_2DD0) {
        return;
    }
    super::cpu::cpu_walkb_loop(c);
}

pub fn cpu_walk_back_to_r2e90_b(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_2EB0) {
        return;
    }
    super::cpu::cpu_walkb_reacted(c);
}

pub fn cpu_walk_to_r29c0(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_28C0) {
        return;
    }
    if c.call(super::cpu::cpu_walk_fwd_start, 0xFFB2_28E0) {
        return;
    }
    super::cpu::cpu_walk_loop(c);
}

pub fn cpu_walk_to_r29c0_b(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_29E0) {
        return;
    }
    super::cpu::cpu_walk_reacted(c);
}

pub fn react_low_punch_r9b30(c: &mut Ctx) {
    if c.call(super::react::block_count_inc, 0xFFAE_9A70) {
        return;
    }
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_9D00);
    c.a[7] = c.movi(0xFFAE_AF80);
    if c.call(super::react::hit_react_begin, 0xFFAE_9B00) {
        return;
    }
    if c.call(super::react::sound_group_6, 0xFFAE_9B30) {
        return;
    }
    react_low_punch_r9b30_b(c);
}

pub fn react_low_punch_r9b30_b(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_low, 0xFFAE_9B60) {
        return;
    }
    if c.call(super::hit::hit_count_dec, 0xFFAE_9B90) {
        return;
    }
    c.a[0] = c.movi(0x509);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movi(0x0003_001D);
    if c.call(super::cpu::fighter_low, 0xFFAE_9C30) {
        return;
    }
    if c.cc(Cc::Hs) {
        return react_low_punch_r9b30_9c70(c);
    }
    c.a[9] = c.movi(0x0003_0007);
    react_low_punch_r9b30_9c70(c);
}

fn react_low_punch_r9b30_9c70(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAE_9C70, 0xFF9B_B100);  // char_anim_play
}

pub fn sound_call_r9250(c: &mut Ctx) {
    c.b[3] = c.ld(0x0106_2100, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFB5_A2A0);
    }
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB5_4F60);
    c.cmp(c.a[0], 0xFFB5_6560);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_c(c);
    }
    sound_call_r9290_b(c);
}

fn sound_call_r9250_8860(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Eq) {
            return sound_call_r9250_91d0(c);
        }
        c.a[5] = c.add(c.a[5], 0x40);
        c.cmp(c.a[5], 0x010B_91F0);
        if c.cc(Cc::Ne) {
            continue;
        }
        return sound_call_r9250_8b90(c);
    }
}

fn sound_call_r9250_8910(c: &mut Ctx) {
    c.cmp(c.a[5], 0x4000);
    if c.cc(Cc::Ne) {
        return sound_call_r9250_8b90(c);
    }
    c.a[5] = c.mov(c.a[1]);
    c.a[5] = c.sll(c.a[5], 0x8);
    c.cmp(c.a[5], 0x4100);
    if c.cc(Cc::Ne) {
        return sound_call_r9250_8a00(c);
    }
    c.a[2] = c.ld(c.a[8] + 0x1C0, 0);
    c.cmp(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return sound_call_r9250_8a00(c);
    }
    c.a[1] = c.movi(0x42);
    sound_call_r9250_8a00(c);
}

fn sound_call_r9250_8a00(c: &mut Ctx) {
    c.b[0] = c.clr();
    c.b[0] = c.not(c.b[0]);
    c.a[2] = c.movi(0x010B_9080);
    c.a[5] = c.movi(0x010B_9070);
    sound_call_r9250_8a80(c);
}

fn sound_call_r9250_8a80(c: &mut Ctx) {
    loop {
        c.b[0] = c.add(c.b[0], 0x1);
        c.cmp(c.b[0], 0x5);
        if c.cc(Cc::Eq) {
            return sound_call_r9250_8b90(c);
        }
        c.a[2] = c.add(c.a[2], 0x40);
        c.a[5] = c.add(c.a[5], 0x40);
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.b[0] = c.sll(c.b[0], 0x5);
        c.b[0] = c.add(c.b[0], 0xFFB5_92D0);
        c.b[0] = c.ld(c.b[0], 1);
        c.jump = Some(c.b[0]);
        return;
    }
}

fn sound_call_r9250_8b90(c: &mut Ctx) {
    c.a[5] = c.movi(0x010B_90B0);
    c.a[2] = c.movi(0x010B_90C0);
    c.a[0] = c.ld(0x010B_90B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9250_b(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[2] = c.movi(0x010B_9100);
    c.a[0] = c.ld(0x010B_90F0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9250_9240(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[2] = c.movi(0x010B_9140);
    c.a[0] = c.ld(0x010B_9130, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9250_9230(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[2] = c.movi(0x010B_9180);
    c.a[0] = c.ld(0x010B_9170, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9250_9220(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[2] = c.movi(0x010B_91C0);
    c.a[0] = c.ld(0x010B_91B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9250_9210(c);
    }
    c.a[14] = c.clr();
    c.a[5] = c.movi(0x010B_90B0);
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_90F0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9250_8f90(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[14] = c.movk(0x1);
    sound_call_r9250_8f90(c);
}

fn sound_call_r9250_8f90(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9130, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9250_9030(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[14] = c.movk(0x2);
    sound_call_r9250_9030(c);
}

fn sound_call_r9250_9030(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9170, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9250_90d0(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[14] = c.movk(0x3);
    sound_call_r9250_90d0(c);
}

fn sound_call_r9250_90d0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_91B0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9250_9170(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[14] = c.movk(0x4);
    sound_call_r9250_9170(c);
}

fn sound_call_r9250_9170(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], c.a[14]);
    c.a[2] = c.mov(c.a[5]);
    c.a[2] = c.add(c.a[2], 0x10);
    c.a[0] = c.ld(c.a[5], 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9250_b(c);
    }
    sound_call_r9250_91d0(c);
}

fn sound_call_r9250_91d0(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
    c.setc(false);
}

fn sound_call_r9250_9210(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9250_9220(c);
}

fn sound_call_r9250_9220(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9250_9230(c);
}

fn sound_call_r9250_9230(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9250_9240(c);
}

fn sound_call_r9250_9240(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9250_b(c);
}

pub fn sound_call_r9250_b(c: &mut Ctx) {
    c.st_(c.a[5], 0, c.a[1]);
    c.st_(c.a[2], 0, c.a[4]);
    if c.call(sound_send, 0xFFB5_9290) {
        return;
    }
    sound_call_r9290_c(c);
}

pub fn move_lk_r4030(c: &mut Ctx) {
    if c.call(super::misc::move_begin_jmp, 0xFFAC_4000) {
        return;
    }
    if c.call(super::misc::swing_sound_big, 0xFFAC_4030) {
        return;
    }
    move_lk_r4030_b(c);
}

pub fn move_lk_r4030_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_4070) {
        return;
    }
    c.a[9] = c.movi(0x12);
    c.a[0] = c.movk(0x1);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.a[11] = c.movk(0x1);
    c.a[1] = c.movi(0x104);
    move_lk_r4030_c(c);
}

pub fn move_lk_r4030_c(c: &mut Ctx) {
    c.a[10] = c.movk(0x6);
    super::pstk_call(c, 0xFFAC_4110, 0xFFAF_EFE0);  // do_attack
}

pub fn move_lk_r4070(c: &mut Ctx) {
    if c.call(super::misc::move_begin_jmp, 0xFFAC_4000) {
        return;
    }
    if c.call(super::misc::swing_sound_big, 0xFFAC_4030) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_4070) {
        return;
    }
    move_lk_r4070_b(c);
}

pub fn move_lk_r4070_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x12);
    c.a[0] = c.movk(0x1);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.a[11] = c.movk(0x1);
    c.a[1] = c.movi(0x104);
    move_lk_r4030_c(c);
}

pub fn cpu_vs_roundhouse_2(c: &mut Ctx) {
    if c.call(super::misc::opp_action_stub, 0xFFB3_89E0) {
        return;
    }
    c.cmp(c.a[1], 0x104);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB2_81F0);  // cpu_crouch_block
    }
    c.a[0] = c.movk(0x8);
    if c.call(super::cpu::attack_test_jmp, 0xFFB3_8A60) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_8310);  // cpu_crouch_block_upper
    }
    super::jump_ptr(c, 0xFFB2_6550);  // cpu_sweep
}

pub fn cpu_vs_roundhouse_2_b(c: &mut Ctx) {
    if c.call(super::cpu::cpu_try_sweep, 0xFFB3_8AC0) {
        return;
    }
    super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
}

pub fn sound_call_r9220(c: &mut Ctx) {
    c.b[3] = c.ld(0x0106_2100, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFB5_A2A0);
    }
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB5_4F60);
    c.cmp(c.a[0], 0xFFB5_6560);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_c(c);
    }
    sound_call_r9290_b(c);
}

fn sound_call_r9220_8860(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Eq) {
            return sound_call_r9220_91d0(c);
        }
        c.a[5] = c.add(c.a[5], 0x40);
        c.cmp(c.a[5], 0x010B_91F0);
        if c.cc(Cc::Ne) {
            continue;
        }
        return sound_call_r9220_8b90(c);
    }
}

fn sound_call_r9220_8910(c: &mut Ctx) {
    c.cmp(c.a[5], 0x4000);
    if c.cc(Cc::Ne) {
        return sound_call_r9220_8b90(c);
    }
    c.a[5] = c.mov(c.a[1]);
    c.a[5] = c.sll(c.a[5], 0x8);
    c.cmp(c.a[5], 0x4100);
    if c.cc(Cc::Ne) {
        return sound_call_r9220_8a00(c);
    }
    c.a[2] = c.ld(c.a[8] + 0x1C0, 0);
    c.cmp(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return sound_call_r9220_8a00(c);
    }
    c.a[1] = c.movi(0x42);
    sound_call_r9220_8a00(c);
}

fn sound_call_r9220_8a00(c: &mut Ctx) {
    c.b[0] = c.clr();
    c.b[0] = c.not(c.b[0]);
    c.a[2] = c.movi(0x010B_9080);
    c.a[5] = c.movi(0x010B_9070);
    sound_call_r9220_8a80(c);
}

fn sound_call_r9220_8a80(c: &mut Ctx) {
    loop {
        c.b[0] = c.add(c.b[0], 0x1);
        c.cmp(c.b[0], 0x5);
        if c.cc(Cc::Eq) {
            return sound_call_r9220_8b90(c);
        }
        c.a[2] = c.add(c.a[2], 0x40);
        c.a[5] = c.add(c.a[5], 0x40);
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.b[0] = c.sll(c.b[0], 0x5);
        c.b[0] = c.add(c.b[0], 0xFFB5_92D0);
        c.b[0] = c.ld(c.b[0], 1);
        c.jump = Some(c.b[0]);
        return;
    }
}

fn sound_call_r9220_8b90(c: &mut Ctx) {
    c.a[5] = c.movi(0x010B_90B0);
    c.a[2] = c.movi(0x010B_90C0);
    c.a[0] = c.ld(0x010B_90B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9250_b(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[2] = c.movi(0x010B_9100);
    c.a[0] = c.ld(0x010B_90F0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9220_9240(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[2] = c.movi(0x010B_9140);
    c.a[0] = c.ld(0x010B_9130, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9220_9230(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[2] = c.movi(0x010B_9180);
    c.a[0] = c.ld(0x010B_9170, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9220_b(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[2] = c.movi(0x010B_91C0);
    c.a[0] = c.ld(0x010B_91B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9220_9210(c);
    }
    c.a[14] = c.clr();
    c.a[5] = c.movi(0x010B_90B0);
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_90F0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9220_8f90(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[14] = c.movk(0x1);
    sound_call_r9220_8f90(c);
}

fn sound_call_r9220_8f90(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9130, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9220_9030(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[14] = c.movk(0x2);
    sound_call_r9220_9030(c);
}

fn sound_call_r9220_9030(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9170, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9220_90d0(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[14] = c.movk(0x3);
    sound_call_r9220_90d0(c);
}

fn sound_call_r9220_90d0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_91B0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9220_9170(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[14] = c.movk(0x4);
    sound_call_r9220_9170(c);
}

fn sound_call_r9220_9170(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], c.a[14]);
    c.a[2] = c.mov(c.a[5]);
    c.a[2] = c.add(c.a[2], 0x10);
    c.a[0] = c.ld(c.a[5], 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9250_b(c);
    }
    sound_call_r9220_91d0(c);
}

fn sound_call_r9220_91d0(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
    c.setc(false);
}

fn sound_call_r9220_9210(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9220_b(c);
}

pub fn sound_call_r9220_b(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9220_9230(c);
}

fn sound_call_r9220_9230(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9220_9240(c);
}

fn sound_call_r9220_9240(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9250_b(c);
}

pub fn ninja_throw_r9640(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_9550) {
        return;
    }
    super::throw::ninja_throw_anim(c);
}

pub fn ninja_throw_r9640_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_9650, 0xFF9B_C550);  // anim_play_c
}

pub fn cpu_turn_r7d80(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB2_7BE0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB3_A210);  // cpu_return
    }
    if c.call(super::cpu::fighter_stop_jmp2, 0xFFB2_7C20) {
        return;
    }
    c.a[9] = c.movk(0x3);
    if c.call(super::cpu::char_anim_stub, 0xFFB2_7C50) {
        return;
    }
    c.a[0] = c.movi(0xFFAC_A4D0);
    if c.call(super::obj::char_long, 0xFFB2_7CB0) {
        return;
    }
    if c.call(super::anim::anim_set_rate, 0xFFB2_7CE0) {
        return;
    }
    cpu_turn_r7d80_7ce0(c);
}

fn cpu_turn_r7d80_7ce0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_7D30) {
        return;
    }
    super::cpu::cpu_turn_frame(c);
}

pub fn cpu_turn_r7d80_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 1);
    if c.cc(Cc::Ne) {
        return cpu_turn_r7d80_7ce0(c);
    }
    super::jump_ptr(c, 0xFFB3_A210);  // cpu_return
}

fn cpu_turn_r7d80_7ee0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_7F30) {
        return;
    }
    cpu_turn_r7dc0_c(c);
}

pub fn sound_call_r9230(c: &mut Ctx) {
    c.b[3] = c.ld(0x0106_2100, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFB5_A2A0);
    }
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB5_4F60);
    c.cmp(c.a[0], 0xFFB5_6560);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_c(c);
    }
    sound_call_r9290_b(c);
}

fn sound_call_r9230_8860(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Eq) {
            return sound_call_r9230_91d0(c);
        }
        c.a[5] = c.add(c.a[5], 0x40);
        c.cmp(c.a[5], 0x010B_91F0);
        if c.cc(Cc::Ne) {
            continue;
        }
        return sound_call_r9230_8b90(c);
    }
}

fn sound_call_r9230_8910(c: &mut Ctx) {
    c.cmp(c.a[5], 0x4000);
    if c.cc(Cc::Ne) {
        return sound_call_r9230_8b90(c);
    }
    c.a[5] = c.mov(c.a[1]);
    c.a[5] = c.sll(c.a[5], 0x8);
    c.cmp(c.a[5], 0x4100);
    if c.cc(Cc::Ne) {
        return sound_call_r9230_8a00(c);
    }
    c.a[2] = c.ld(c.a[8] + 0x1C0, 0);
    c.cmp(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return sound_call_r9230_8a00(c);
    }
    c.a[1] = c.movi(0x42);
    sound_call_r9230_8a00(c);
}

fn sound_call_r9230_8a00(c: &mut Ctx) {
    c.b[0] = c.clr();
    c.b[0] = c.not(c.b[0]);
    c.a[2] = c.movi(0x010B_9080);
    c.a[5] = c.movi(0x010B_9070);
    sound_call_r9230_8a80(c);
}

fn sound_call_r9230_8a80(c: &mut Ctx) {
    loop {
        c.b[0] = c.add(c.b[0], 0x1);
        c.cmp(c.b[0], 0x5);
        if c.cc(Cc::Eq) {
            return sound_call_r9230_8b90(c);
        }
        c.a[2] = c.add(c.a[2], 0x40);
        c.a[5] = c.add(c.a[5], 0x40);
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.b[0] = c.sll(c.b[0], 0x5);
        c.b[0] = c.add(c.b[0], 0xFFB5_92D0);
        c.b[0] = c.ld(c.b[0], 1);
        c.jump = Some(c.b[0]);
        return;
    }
}

fn sound_call_r9230_8b90(c: &mut Ctx) {
    c.a[5] = c.movi(0x010B_90B0);
    c.a[2] = c.movi(0x010B_90C0);
    c.a[0] = c.ld(0x010B_90B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9250_b(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[2] = c.movi(0x010B_9100);
    c.a[0] = c.ld(0x010B_90F0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9230_9240(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[2] = c.movi(0x010B_9140);
    c.a[0] = c.ld(0x010B_9130, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9230_b(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[2] = c.movi(0x010B_9180);
    c.a[0] = c.ld(0x010B_9170, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9220_b(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[2] = c.movi(0x010B_91C0);
    c.a[0] = c.ld(0x010B_91B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9230_9210(c);
    }
    c.a[14] = c.clr();
    c.a[5] = c.movi(0x010B_90B0);
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_90F0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9230_8f90(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[14] = c.movk(0x1);
    sound_call_r9230_8f90(c);
}

fn sound_call_r9230_8f90(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9130, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9230_9030(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[14] = c.movk(0x2);
    sound_call_r9230_9030(c);
}

fn sound_call_r9230_9030(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9170, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9230_90d0(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[14] = c.movk(0x3);
    sound_call_r9230_90d0(c);
}

fn sound_call_r9230_90d0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_91B0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9230_9170(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[14] = c.movk(0x4);
    sound_call_r9230_9170(c);
}

fn sound_call_r9230_9170(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], c.a[14]);
    c.a[2] = c.mov(c.a[5]);
    c.a[2] = c.add(c.a[2], 0x10);
    c.a[0] = c.ld(c.a[5], 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9250_b(c);
    }
    sound_call_r9230_91d0(c);
}

fn sound_call_r9230_91d0(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
    c.setc(false);
}

fn sound_call_r9230_9210(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9220_b(c);
}

pub fn sound_call_r9230_b(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9230_9240(c);
}

fn sound_call_r9230_9240(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9250_b(c);
}

pub fn react_kombo_13_r6700(c: &mut Ctx) {
    if c.call(super::sound::sound_2_shake, 0xFFAE_6700) {
        return;
    }
    react_kombo_13_r6700_b(c);
}

pub fn react_kombo_13_r6700_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFAE_BD80);
    c.a[7] = c.clr();
    c.a[6] = c.movk(0x5);
    if c.call(super::react::hit_react_begin, 0xFFAE_6770) {
        return;
    }
    if c.call(super::obj::flags_set_4, 0xFFAE_67A0) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_67D0) {
        return;
    }
    super::react::react_kombo_slide(c);
}

pub fn react_kombo_14_r6b40(c: &mut Ctx) {
    if c.call(super::sound::sound_2_shake, 0xFFAE_6B40) {
        return;
    }
    react_kombo_14_r6b40_b(c);
}

pub fn react_kombo_14_r6b40_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFAE_BD80);
    c.a[7] = c.clr();
    c.a[6] = c.movk(0x9);
    if c.call(super::react::hit_react_begin, 0xFFAE_6BB0) {
        return;
    }
    if c.call(super::obj::flags_set_4, 0xFFAE_6BE0) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_6C10) {
        return;
    }
    super::react::react_kombo_14_blood(c);
}

pub fn reaction_fx_proc_r8410(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.ld(0x0106_15E0, 0);
    c.a[2] = c.movi(0x19);
    if c.call(super::obj::eq_either, 0xFFB4_8110) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB5_4100);
    }
    c.a[2] = c.movi(0x18);
    if c.call(super::obj::eq_either, 0xFFB4_8180) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB5_4100);
    }
    c.a[0] = c.movi(0x116);
    if c.call(super::process::process_kill_id, 0xFFB4_81F0) {
        return;
    }
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    c.a[0] = c.movi(0x13);
    if c.call(super::process::process_sleep, 0xFFB4_8260) {
        return;
    }
    super::fx::reaction_fx_slept(c);
}

pub fn reaction_fx_proc_r8410_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB5_4100);
}

fn reaction_fx_proc_r8410_8430(c: &mut Ctx) {
    c.a[0] = c.movi(0x6B);
    if c.call(super::sound::sound_call, 0xFFB4_8480) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

pub fn cpu_maybe_wait_r1e40(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_F330, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Ls) {
        return super::jump_ptr(c, 0xFFB2_9B50);
    }
    c.a[0] = c.movi(0x12C);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB2_1D50) {  // random_permille
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_9B50);
    }
    c.mmfm_sp(&[0]);
    c.a[10] = c.movi(0xC0);
    c.a[11] = c.movi(0xD0);
    super::pstk_call(c, 0xFFB2_1DD0, 0xFFB2_2D80);  // cpu_walk_back_to
}

pub fn cpu_maybe_wait_r1e40_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_1E50);  // cpu_hold_range
}

pub fn cpu_hold_range(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB2_1FF0);
    c.a[10] = c.movi(0x80);
    super::pstk_call(c, 0xFFB2_1EA0, 0xFFB2_4FE0);  // cpu_wait_until
}

pub fn cpu_hold_range_end(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_1F30) {
        return;
    }
    c.cmp(c.a[3], 0x88);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_34D0);  // cpu_run_in
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_22A0);  // cpu_walk_out_to_range
    }
    c.cmp(c.a[3], 0x100);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_2110);  // cpu_walk_in_to_range
    }
    super::jump_ptr(c, 0xFFB2_10E0);  // cpu_think
}

pub fn cpu_walk_out_to_range(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_22D0) {
        return;
    }
    if c.call(super::cpu::cpu_walk_back_start, 0xFFB2_22F0) {
        return;
    }
    cpu_walk_out_to_range_22f0(c);
}

fn cpu_walk_out_to_range_22f0(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB2_2320) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_7B00);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_2390) {
        return;
    }
    cpu_walk_out_to_range_b(c);
}

pub fn cpu_walk_out_to_range_b(c: &mut Ctx) {
    if c.call(super::cpu::anim_tick_stub, 0xFFB2_23B0) {
        return;
    }
    if c.call(super::cpu::cpu_react, 0xFFB2_23D0) {
        return;
    }
    cpu_walk_out_to_range_c(c);
}

pub fn cpu_walk_out_to_range_c(c: &mut Ctx) {
    if c.call(super::misc::nearest_edge, 0xFFB2_23F0) {
        return;
    }
    c.cmp(c.a[5], 0x50);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_24C0);  // cpu_cornered
    }
    if c.call(super::obj::x_distance, 0xFFB2_2440) {
        return;
    }
    c.cmp(c.a[3], 0x88);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_3530);
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(Cc::Lo) {
        return cpu_walk_out_to_range_22f0(c);
    }
    super::jump_ptr(c, 0xFFB2_1E50);  // cpu_hold_range
}

pub fn land_begin_rc9f0(c: &mut Ctx) {
    c.a[1] = c.movi(0x304);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[0] = c.movi(0x18);
    if c.call(super::sound::sound_call, 0xFFAC_C7B0) {
        return;
    }
    c.a[9] = c.movi(0x16);
    if c.call(super::obj::char_anim, 0xFFAC_C800) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAC_C830) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB3_9160);
    }
    if c.call(super::human::land_handler_q, 0xFFAC_C880) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x20);
    if c.call(super::anim::anim_step, 0xFFAC_C8E0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAC_C930) {
        return;
    }
    super::human::land_slept(c);
}

pub fn land_begin_rc9f0_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x304);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    if c.call(super::obj::face_opponent, 0xFFAC_CA60) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::sound::sound_call, 0xFFAC_CAB0) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    if c.call(super::obj::char_anim, 0xFFAC_CB00) {
        return;
    }
    if c.call(super::human::land_handler_q, 0xFFAC_CB20) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAC_CB50) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAC_CBA0) {
        return;
    }
    land_begin_rc9f0_c(c);
}

pub fn land_begin_rc9f0_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAC_CBC0);
}

pub fn land_begin_rc9f0_d(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.clr();
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFAC_CC40, 0xFF9B_41E0);  // fighter_jump0
}

pub fn land_begin_rcab0(c: &mut Ctx) {
    c.a[1] = c.movi(0x304);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[0] = c.movi(0x18);
    if c.call(super::sound::sound_call, 0xFFAC_C7B0) {
        return;
    }
    c.a[9] = c.movi(0x16);
    if c.call(super::obj::char_anim, 0xFFAC_C800) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAC_C830) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB3_9160);
    }
    if c.call(super::human::land_handler_q, 0xFFAC_C880) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x20);
    if c.call(super::anim::anim_step, 0xFFAC_C8E0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAC_C930) {
        return;
    }
    super::human::land_slept(c);
}

pub fn land_begin_rcab0_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x1A);
    if c.call(super::obj::char_anim, 0xFFAC_CB00) {
        return;
    }
    if c.call(super::human::land_handler_q, 0xFFAC_CB20) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAC_CB50) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFAC_CBA0) {
        return;
    }
    land_begin_rc9f0_c(c);
}

pub fn kitana_throw_r6f70(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_6F70) {
        return;
    }
    kitana_throw_r6f70_b(c);
}

pub fn kitana_throw_r6f70_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_6F80, 0xFFAB_EAE0);  // throw_anim
}

pub fn kitana_throw_r7060(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_6F70) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_6F80, 0xFFAB_EAE0);  // throw_anim
}

pub fn kitana_throw_r7060_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_7070, 0xFF9B_C550);  // anim_play_c
}

pub fn jump_kick_rae10(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAC_ADE0) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFFAC_AE10) {
        return;
    }
    jump_kick_rae10_b(c);
}

pub fn jump_kick_rae10_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_AE50) {
        return;
    }
    c.a[0] = c.movi(0xB);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movi(0x200);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xB);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x19);
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_AF70, 0xFFAC_BF70);  // jump_attack_air
}

pub fn jump_kick_rae10_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    c.a[1] = c.clr();
    c.st_(c.a[13] + 0x290, 1, c.a[1]);
    c.a[3] = c.movi(0xC000);
    c.st_(c.a[8] + 0x20, 1, c.a[3]);
    super::pstk_call(c, 0xFFAC_B190, 0xFF9B_44F0);  // fighter_air_wait
}

fn jump_kick_rae10_b200(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C9F0);
}

pub fn jump_kick_rae50(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAC_ADE0) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFFAC_AE10) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_AE50) {
        return;
    }
    jump_kick_rae50_b(c);
}

pub fn jump_kick_rae50_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xB);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movi(0x200);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xB);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x19);
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_AF70, 0xFFAC_BF70);  // jump_attack_air
}

fn jump_kick_rae50_b200(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C9F0);
}

pub fn cpu_air_kick_near_r6390(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_6350) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_6140);
    }
}

pub fn cpu_air_kick_near_r6390_b(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFB2_6450);
    super::pstk_call(c, 0xFFB2_63C0, 0xFFAC_C540);  // jump_up_begin
}

pub fn cpu_air_kick_near_r6390_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

pub fn jump_up_begin_rc580(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::sound::sound_group_pick, 0xFFAC_C580) {
        return;
    }
    jump_up_begin_rc580_b(c);
}

pub fn jump_up_begin_rc580_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x30A);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movk(0x16);
    if c.call(super::obj::char_anim, 0xFFAC_C600) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[6] = c.mov(c.a[11]);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_C6B0, 0xFF9B_41F0);  // fighter_jump
}

pub fn jump_up_kick_raa20(c: &mut Ctx) {
    c.a[0] = c.movi(0x10B);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    if c.call(super::obj::face_opponent, 0xFFAC_A9E0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_AA20) {
        return;
    }
    jump_up_kick_raa20_b(c);
}

pub fn jump_up_kick_raa20_b(c: &mut Ctx) {
    if c.call(super::sound::attack_sound, 0xFFAC_AA50) {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x17);
    super::jump::jump_attack_go(c);
}

pub fn jump_up_kick_raa50(c: &mut Ctx) {
    c.a[0] = c.movi(0x10B);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    if c.call(super::obj::face_opponent, 0xFFAC_A9E0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_AA20) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFFAC_AA50) {
        return;
    }
    jump_up_kick_raa50_b(c);
}

pub fn jump_up_kick_raa50_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x17);
    super::jump::jump_attack_go(c);
}

pub fn react_jump_punch_r8890(c: &mut Ctx) {
    if c.call(super::react::sound_group_6, 0xFFAE_8890) {
        return;
    }
    react_jump_punch_r8890_b(c);
}

pub fn react_jump_punch_r8890_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0004);
    if c.call(super::attack::shake_screen, 0xFFAE_88F0) {
        return;
    }
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_8960) {
        return;
    }
    if c.call(super::sound::hit_sound_hard, 0xFFAE_8990) {
        return;
    }
    c.a[0] = c.movi(0x0001_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_89F0) {
        return;
    }
    c.a[9] = c.movi(0x0004_001C);
    super::pstk_call(c, 0xFFAE_8A20, 0xFF9B_B100);  // char_anim_play
}

pub fn react_jump_punch_r8990(c: &mut Ctx) {
    if c.call(super::react::sound_group_6, 0xFFAE_8890) {
        return;
    }
    c.a[11] = c.movi(0x0004_0004);
    if c.call(super::attack::shake_screen, 0xFFAE_88F0) {
        return;
    }
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_8960) {
        return;
    }
    if c.call(super::sound::hit_sound_hard, 0xFFAE_8990) {
        return;
    }
    react_jump_punch_r8990_b(c);
}

pub fn react_jump_punch_r8990_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0001_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_89F0) {
        return;
    }
    c.a[9] = c.movi(0x0004_001C);
    super::pstk_call(c, 0xFFAE_8A20, 0xFF9B_B100);  // char_anim_play
}

pub fn react_close_hp_r8590(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_8520) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_8560) {
        return;
    }
    if c.call(super::sound::pick_random_inline4, 0xFFAE_8590) {
        return;
    }
    react_close_hp_r8590_b(c);
}

pub fn react_close_hp_r8590_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAE_85D0);
}

pub fn frame_blit_sync(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_D800, 0);
    frame_blit_sync_1c50(c);
}

fn frame_blit_sync_1c50(c: &mut Ctx) {
    loop {
        c.a[1] = c.ld(0x0105_D800, 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Eq) {
            continue;
        }
        return frame_blit_sync_1ca0(c);
    }
}

fn frame_blit_sync_1ca0(c: &mut Ctx) {
    loop {
        c.b[13] = c.mov(c.b[13]);
        if c.cc(Cc::Eq) {
            return;
        }
        c.a[0] = c.ld(0x0105_D800, 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Eq) {
            continue;
        }
        return;
    }
}

pub fn bio_backdrop_r1f10(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[0]);
    if c.call(super::obj::frame_task_on, 0xFF9C_1D40) {
        return;
    }
    if c.call(super::hud::screen_reset_hud, 0xFF9C_1D70) {
        return;
    }
    c.a[11] = c.movi(0x17);
    if c.call(super::bg::stage_bg_load, 0xFF9C_1DC0) {
        return;
    }
    c.a[10] = c.ld(c.a[13] + 0x230, 0);
    if c.call(super::vs::vs_fighters_create, 0xFF9C_1E10) {
        return;
    }
    c.a[0] = c.movi(0x1A);
    if c.call(super::process::process_sleep, 0xFF9C_1E60) {
        return;
    }
    super::attract::bio_backdrop_b(c);
}

pub fn bio_backdrop_r1f10_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF9C_1F30);
}

pub fn attract_bio_r1a20(c: &mut Ctx) {
    c.a[1] = c.movi(0xFF9C_2300);
    c.st_(c.a[13] + 0x250, 1, c.a[1]);
    super::pstk_call(c, 0xFF9C_18B0, 0xFF9C_1CF0);  // bio_backdrop
}

pub fn attract_bio_r1a20_b(c: &mut Ctx) {
    if c.call(display_restart, 0xFF9C_1A50) {
        return;
    }
    if c.call(super::obj::frame_task_on, 0xFF9C_1A80) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFF9C_1AD0) {
        return;
    }
    super::attract::attract_bio_d(c);
}

pub fn hsmoke_noob_throw_r94e0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movk(0x12);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    if c.call(super::throw::throw_begin, 0xFFAB_94E0) {
        return;
    }
    hsmoke_noob_throw_r94e0_b(c);
}

pub fn hsmoke_noob_throw_r94e0_b(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAB_9550);
}

pub fn block_kombo_b_rfe10(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAE_B280);
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    if c.call(super::react::block_react_begin, 0xFFAE_FDE0) {
        return;
    }
    if c.call(super::sound::pick_random_inline2b, 0xFFAE_FE10) {
        return;
    }
    block_kombo_b_rfe10_b(c);
}

pub fn block_kombo_b_rfe10_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_FE70) {
        return;
    }
    c.a[11] = c.movk(0x2);
    c.a[10] = c.movk(0x3);
    super::jump_ptr(c, 0xFFAF_0920);  // block_rock
}

pub fn cpu_block(c: &mut Ctx) {
    if c.call(super::cpu::opp_attacking, 0xFFB2_75B0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return cpu_block_7690(c);
    }
    c.a[0] = c.movi(0x700);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[10] = c.movi(0x80);
    super::pstk_call(c, 0xFFB2_7620, 0xFFB2_74D0);  // cpu_block_hold
}

fn cpu_block_7690(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[9] = c.movi(0xC);
    if c.call(super::cpu::fighter_low, 0xFFB2_7710) {
        return;
    }
    if c.cc(Cc::Hs) {
        return cpu_block_7730(c);
    }
    c.a[9] = c.movk(0x6);
    cpu_block_7730(c);
}

fn cpu_block_7730(c: &mut Ctx) {
    if c.call(super::cpu::char_anim_stub, 0xFFB2_7750) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x20);
    if c.call(super::anim::anim_step_stub, 0xFFB2_77A0) {
        return;
    }
    if c.call(super::cpu::cpu_react, 0xFFB2_77C0) {
        return;
    }
    cpu_block_b(c);
}

pub fn cpu_block_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_7810) {
        return;
    }
    cpu_block_c(c);
}

pub fn cpu_block_c(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_7830) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_7880) {
        return;
    }
    cpu_block_d(c);
}

pub fn cpu_block_d(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_78A0) {
        return;
    }
    cpu_block_e(c);
}

pub fn cpu_block_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_78F0) {
        return;
    }
    cpu_block_f(c);
}

pub fn cpu_block_f(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_7910) {
        return;
    }
    cpu_block_g(c);
}

pub fn cpu_block_g(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    if c.call(super::anim::anim_step_stub, 0xFFB2_7940) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_7990) {
        return;
    }
    cpu_block_h(c);
}

pub fn cpu_block_h(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_79B0) {
        return;
    }
    cpu_block_i(c);
}

pub fn cpu_block_i(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_7A00) {
        return;
    }
    cpu_block_j(c);
}

pub fn cpu_block_j(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_7A20) {
        return;
    }
    cpu_block_k(c);
}

pub fn cpu_block_k(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_7A70) {
        return;
    }
    cpu_block_l(c);
}

pub fn cpu_block_l(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_7A90) {
        return;
    }
    cpu_block_m(c);
}

pub fn cpu_block_m(c: &mut Ctx) {
    if c.call(super::cpu::fighter_low, 0xFFB2_7AC0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_5860);
    }
    super::jump_ptr(c, 0xFFB3_A090);
}

pub fn block_kombo_a_rffb0(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0004);
    if c.call(super::attack::shake_screen, 0xFFAE_FF10) {
        return;
    }
    c.a[7] = c.movi(0xFFAE_B280);
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    if c.call(super::react::block_react_begin, 0xFFAE_FF80) {
        return;
    }
    if c.call(super::sound::pick_random_inline2b, 0xFFAE_FFB0) {
        return;
    }
    block_kombo_a_rffb0_b(c);
}

pub fn block_kombo_a_rffb0_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0005_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAF_0010) {
        return;
    }
    c.a[10] = c.movk(0x4);
    c.a[11] = c.movk(0x3);
    super::jump_ptr(c, 0xFFAF_0920);  // block_rock
}

pub fn cpu_block_r7690(c: &mut Ctx) {
    if c.call(super::cpu::opp_attacking, 0xFFB2_75B0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return cpu_block_r7690_b(c);
    }
    c.a[0] = c.movi(0x700);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[10] = c.movi(0x80);
    super::pstk_call(c, 0xFFB2_7620, 0xFFB2_74D0);  // cpu_block_hold
}

pub fn cpu_block_r7690_b(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[9] = c.movi(0xC);
    if c.call(super::cpu::fighter_low, 0xFFB2_7710) {
        return;
    }
    if c.cc(Cc::Hs) {
        return cpu_block_r7690_7730(c);
    }
    c.a[9] = c.movk(0x6);
    cpu_block_r7690_7730(c);
}

fn cpu_block_r7690_7730(c: &mut Ctx) {
    if c.call(super::cpu::char_anim_stub, 0xFFB2_7750) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x20);
    if c.call(super::anim::anim_step_stub, 0xFFB2_77A0) {
        return;
    }
    if c.call(super::cpu::cpu_react, 0xFFB2_77C0) {
        return;
    }
    cpu_block_b(c);
}

pub fn sound_call_r9240(c: &mut Ctx) {
    c.b[3] = c.ld(0x0106_2100, 0);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFB5_A2A0);
    }
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB5_4F60);
    c.cmp(c.a[0], 0xFFB5_6560);
    if c.cc(Cc::Hs) {
        return sound_call_r9290_c(c);
    }
    sound_call_r9290_b(c);
}

fn sound_call_r9240_8860(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Eq) {
            return sound_call_r9240_91d0(c);
        }
        c.a[5] = c.add(c.a[5], 0x40);
        c.cmp(c.a[5], 0x010B_91F0);
        if c.cc(Cc::Ne) {
            continue;
        }
        return sound_call_r9240_8b90(c);
    }
}

fn sound_call_r9240_8910(c: &mut Ctx) {
    c.cmp(c.a[5], 0x4000);
    if c.cc(Cc::Ne) {
        return sound_call_r9240_8b90(c);
    }
    c.a[5] = c.mov(c.a[1]);
    c.a[5] = c.sll(c.a[5], 0x8);
    c.cmp(c.a[5], 0x4100);
    if c.cc(Cc::Ne) {
        return sound_call_r9240_8a00(c);
    }
    c.a[2] = c.ld(c.a[8] + 0x1C0, 0);
    c.cmp(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return sound_call_r9240_8a00(c);
    }
    c.a[1] = c.movi(0x42);
    sound_call_r9240_8a00(c);
}

fn sound_call_r9240_8a00(c: &mut Ctx) {
    c.b[0] = c.clr();
    c.b[0] = c.not(c.b[0]);
    c.a[2] = c.movi(0x010B_9080);
    c.a[5] = c.movi(0x010B_9070);
    sound_call_r9240_8a80(c);
}

fn sound_call_r9240_8a80(c: &mut Ctx) {
    loop {
        c.b[0] = c.add(c.b[0], 0x1);
        c.cmp(c.b[0], 0x5);
        if c.cc(Cc::Eq) {
            return sound_call_r9240_8b90(c);
        }
        c.a[2] = c.add(c.a[2], 0x40);
        c.a[5] = c.add(c.a[5], 0x40);
        c.a[0] = c.ld(c.a[5], 0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.b[0] = c.sll(c.b[0], 0x5);
        c.b[0] = c.add(c.b[0], 0xFFB5_92D0);
        c.b[0] = c.ld(c.b[0], 1);
        c.jump = Some(c.b[0]);
        return;
    }
}

fn sound_call_r9240_8b90(c: &mut Ctx) {
    c.a[5] = c.movi(0x010B_90B0);
    c.a[2] = c.movi(0x010B_90C0);
    c.a[0] = c.ld(0x010B_90B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9250_b(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[2] = c.movi(0x010B_9100);
    c.a[0] = c.ld(0x010B_90F0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9240_b(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[2] = c.movi(0x010B_9140);
    c.a[0] = c.ld(0x010B_9130, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9230_b(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[2] = c.movi(0x010B_9180);
    c.a[0] = c.ld(0x010B_9170, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9220_b(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[2] = c.movi(0x010B_91C0);
    c.a[0] = c.ld(0x010B_91B0, 0);
    if c.cc(Cc::Eq) {
        return sound_call_r9240_9210(c);
    }
    c.a[14] = c.clr();
    c.a[5] = c.movi(0x010B_90B0);
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_90F0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9240_8f90(c);
    }
    c.a[5] = c.movi(0x010B_90F0);
    c.a[14] = c.movk(0x1);
    sound_call_r9240_8f90(c);
}

fn sound_call_r9240_8f90(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9130, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9240_9030(c);
    }
    c.a[5] = c.movi(0x010B_9130);
    c.a[14] = c.movk(0x2);
    sound_call_r9240_9030(c);
}

fn sound_call_r9240_9030(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_9170, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9240_90d0(c);
    }
    c.a[5] = c.movi(0x010B_9170);
    c.a[14] = c.movk(0x3);
    sound_call_r9240_90d0(c);
}

fn sound_call_r9240_90d0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[5], 0);
    c.a[2] = c.ld(0x010B_91B0, 0);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9240_9170(c);
    }
    c.a[5] = c.movi(0x010B_91B0);
    c.a[14] = c.movk(0x4);
    sound_call_r9240_9170(c);
}

fn sound_call_r9240_9170(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], c.a[14]);
    c.a[2] = c.mov(c.a[5]);
    c.a[2] = c.add(c.a[2], 0x10);
    c.a[0] = c.ld(c.a[5], 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Hs) {
        return sound_call_r9250_b(c);
    }
    sound_call_r9240_91d0(c);
}

fn sound_call_r9240_91d0(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
    c.setc(false);
}

fn sound_call_r9240_9210(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9220_b(c);
}

pub fn sound_call_r9240_b(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
    sound_call_r9250_b(c);
}

pub fn jump_kick_raff0(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAC_ADE0) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFFAC_AE10) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_AE50) {
        return;
    }
    c.a[0] = c.movi(0xB);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movi(0x200);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xB);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x19);
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_AF70, 0xFFAC_BF70);  // jump_attack_air
}

pub fn jump_kick_raff0_b(c: &mut Ctx) {
    if c.call(super::air::jump_attack_hit_stamp, 0xFFAC_B010) {
        return;
    }
    if c.call(super::input::draw_in_front, 0xFFAC_B040) {
        return;
    }
    c.a[0] = c.movi(0x60C);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFAC_B090, 0xFFAC_C480);  // jump_kick_land_wait
}

fn jump_kick_raff0_b200(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C9F0);
}

pub fn react_jump_kick_r90c0(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAE_90C0) {
        return;
    }
    react_jump_kick_r90c0_b(c);
}

pub fn react_jump_kick_r90c0_b(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.movk(0x8);
    if c.call(super::react::kahn_no_override, 0xFFAE_9120) {
        return;
    }
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_9150) {
        return;
    }
    if c.call(super::obj::flags_set_half_damage, 0xFFAE_9180) {
        return;
    }
    c.a[0] = c.movi(0x507);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAE_9270);
}

pub fn react_knock_hard_rc000(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAE_C000) {
        return;
    }
    react_knock_hard_rc000_b(c);
}

pub fn react_knock_hard_rc000_b(c: &mut Ctx) {
    if c.call(super::react::sound_group_6, 0xFFAE_C030) {
        return;
    }
    super::react::react_knock_fly(c);
}

pub fn jump_kick_rb200(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAC_ADE0) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFFAC_AE10) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_AE50) {
        return;
    }
    c.a[0] = c.movi(0xB);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movi(0x200);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xB);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x19);
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_AF70, 0xFFAC_BF70);  // jump_attack_air
}

pub fn jump_kick_rb200_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C9F0);
}

pub fn spear_rope_obj_r0ac0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movk(0x12);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::char_sound, 0xFFAA_0AC0) {
        return;
    }
    spear_rope_obj_r0ac0_b(c);
}

pub fn spear_rope_obj_r0ac0_b(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[5] = c.ld(c.a[11], 1);
    if c.call(super::create::obj_create, 0xFFAA_0B50) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFAA_0B80) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.mmfm_sp(&[8]);
    c.a[4] = c.ld(c.a[10] + 0xF0, 0);
    c.a[4] = c.or(c.a[4], 0x40);
    c.st_(c.a[10] + 0xF0, 0, c.a[4]);
    c.a[1] = c.mov(c.a[8]);
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objfx::obj_align_to, 0xFFAA_0C70) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF30);
    c.a[1] = c.movi(0x12);
    c.a[5] = c.mov(c.a[10]);
    if c.call(super::spear::obj_nudge_a5, 0xFFAA_0CF0) {
        return;
    }
}

pub fn scorpion_bb_lp_reaa0(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA9_EDA0);
    super::spear::spear_throw(c);
}

fn scorpion_bb_lp_reaa0_ea10(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA9_EA10, 0xFF9B_B1A0);  // char_anim_alt_play
}

pub fn scorpion_bb_lp_reaa0_b(c: &mut Ctx) {
    c.a[7] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    if c.call(super::fighter::spawn_side_proc, 0xFFA9_EAE0) {
        return;
    }
    c.st_(c.a[0] + 0x60, 1, c.a[8]);
    c.st_(c.a[0] + 0x2B0, 1, c.a[13]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.movi(0x000A_0000);
    c.a[1] = c.movi(0xFFF);
    if c.call(super::objfx::set_xvel_forward, 0xFFA9_EBB0) {
        return;
    }
    c.mmfm_sp(&[8]);
    c.a[0] = c.movi(0x604);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFA9_EC60) {
        return;
    }
    super::spear::spear_throw_slept(c);
}

pub fn react_kunglao_ud_hk_r92a0(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAE_9200) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.movk(0x1);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_9270) {
        return;
    }
    super::react::react_up_hit(c);
}

pub fn react_kunglao_ud_hk_r92a0_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::react::blood_effect, 0xFFAE_92E0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_93A0, 0xFF9B_41E0);  // fighter_jump0
}

fn react_kunglao_ud_hk_r92a0_95b0(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAE_95C0, 0xFFB3_9200);  // cpu_react_wait
}

pub fn cpu_wait_until_r5030(c: &mut Ctx) {
    if c.call(super::cpu::cpu_stance, 0xFFB2_5000) {
        return;
    }
    super::cpu::cpu_wait_loop(c);
}

pub fn cpu_wait_until_r5030_b(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_5050) {
        return;
    }
    super::cpu::cpu_wait_reacted(c);
}

pub fn kitana_ff_hplp_r3280(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::char_sound, 0xFFAA_3280) {
        return;
    }
    kitana_ff_hplp_r3280_b(c);
}

pub fn kitana_ff_hplp_r3280_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2C30);
    if c.call(super::obj::stamp_frame, 0xFFAA_32E0) {
        return;
    }
    if c.call(super::obj::fighter_grounded, 0xFFAA_3310) {
        return;
    }
    if c.cc(Cc::Lo) {
        return kitana_ff_hplp_r3280_c(c);
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x1E);
    if c.call(super::proj::move_begin_action_flip, 0xFFAA_3370) {
        return;
    }
    c.a[9] = c.movi(0x0003_0024);
    super::pstk_call(c, 0xFFAA_33A0, 0xFF9B_B100);  // char_anim_play
}

pub fn kitana_ff_hplp_r3280_c(c: &mut Ctx) {
    c.a[10] = c.clr();
    if c.call(super::proj::move_begin_air_flip, 0xFFAA_3720) {
        return;
    }
    c.a[1] = c.movi(0x1F);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[9] = c.clr();
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_3790) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAA_37A0, 0xFF9B_B540);  // anim_play
}

pub fn cyrax_bomb_blast_rcbf0(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFB4_CBA0) {
        return;
    }
    c.a[0] = c.movi(0xD);
    if c.call(super::sound::char_sound, 0xFFB4_CBF0) {
        return;
    }
    cyrax_bomb_blast_rcbf0_b(c);
}

pub fn cyrax_bomb_blast_rcbf0_b(c: &mut Ctx) {
    if c.call(super::fx::bomb_blast_spark, 0xFFB4_CC10) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::fx::cyrax_bomb_blast_play(c);
}

pub fn cyrax_tele_piece_r9eb0(c: &mut Ctx) {
    c.a[11] = c.sub(c.a[11], 0x2);
    c.a[11] = c.sll(c.a[11], 0x6);
    c.a[11] = c.add(c.a[11], 0xFFA5_9F60);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.a[1] = c.ld(c.a[11], 1);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    c.a[1] = c.movk(0x2);
    if c.call(super::objfx::set_xvel_forward, 0xFFA5_9E30) {
        return;
    }
    cyrax_tele_piece_r9eb0_9e30(c);
}

fn cyrax_tele_piece_r9eb0_9e30(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_9E80) {
        return;
    }
    super::special::cyrax_tele_piece_b(c);
}

pub fn cyrax_tele_piece_r9eb0_b(c: &mut Ctx) {
    if c.call(super::objlist::obj_screen_pos, 0xFFA5_9EE0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return cyrax_tele_piece_r9eb0_9e30(c);
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_remove, 0xFFA5_9F30) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn projectile_fly_with_r4b00(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 1, c.a[6]);
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::throw::attack_desc_save, 0xFFAB_4A80) {
        return;
    }
    projectile_fly_with_r4b00_4a80(c);
}

fn projectile_fly_with_r4b00_4a80(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAB_4AD0) {
        return;
    }
    super::proj::proj_fly_frame(c);
}

pub fn projectile_fly_with_r4b00_b(c: &mut Ctx) {
    c.a[6] = c.ld(c.a[13] + 0x230, 1);
    if c.cc(Cc::Eq) {
        return super::proj::proj_fly_check(c);
    }
    if super::call_ptr(c, c.a[6], 0xFFAB_4B40) {
        return;
    }
    super::proj::proj_fly_check(c);
}

fn projectile_fly_with_r4b00_4c40(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::hit::attack_test, 0xFFAB_4C80) {
        return;
    }
    if c.cc(Cc::Lo) {
        return projectile_fly_with_r4b00_c(c);
    }
    projectile_fly_with_r4b00_4c90(c);
}

fn projectile_fly_with_r4b00_4c90(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::throw::attack_desc_save, 0xFFAB_4CC0) {
        return;
    }
    if c.call(super::attack::projectile_hit, 0xFFAB_4CE0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return projectile_fly_with_r4b00_4a80(c);
    }
    super::pstk_ret(c, 0xFFAB_4D10);
}

pub fn projectile_fly_with_r4b00_c(c: &mut Ctx) {
    if c.call(super::proj::proj_flip_keep, 0xFFAB_4D40) {
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x1D0, 0);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.abs(c.a[0]);
    if c.call(super::objfx::set_xvel_forward, 0xFFAB_4DC0) {
        return;
    }
    projectile_fly_with_r4b00_4a80(c);
}

pub fn cyrax_bomb_blast_2_rcab0(c: &mut Ctx) {
    c.a[0] = c.movi(0xE);
    if c.call(super::sound::char_sound, 0xFFB4_CAB0) {
        return;
    }
    cyrax_bomb_blast_2_rcab0_b(c);
}

pub fn cyrax_bomb_blast_2_rcab0_b(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    if c.call(super::fx::bomb_blast_spark, 0xFFB4_CAE0) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFB4_CB10) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::jump_ptr(c, 0xFFB4_CC20);
}

pub fn cyrax_part_fly_r9c10(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 1, c.a[9]);
    c.a[11] = c.sub(c.a[11], 0x2);
    c.a[11] = c.sll(c.a[11], 0x6);
    c.a[11] = c.add(c.a[11], 0xFFA5_9F60);
    c.a[5] = c.mov(c.a[11]);
    let a = c.a[5];
    c.a[5] = c.a[5].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.a[0] = c.sll(c.a[0], 0x3);
    c.a[2] = c.mov(c.a[0]);
    c.a[0] = c.sll(c.a[0], 0x1);
    c.a[0] = c.add(c.a[0], c.a[2]);
    c.a[1] = c.ld(c.a[5], 1);
    c.a[1] = c.sll(c.a[1], 0x3);
    c.a[2] = c.mov(c.a[1]);
    c.a[1] = c.sll(c.a[1], 0x1);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.a[0] = c.sra(c.a[0], 0x10);
    c.a[1] = c.sra(c.a[1], 0x10);
    if c.call(super::obj::obj_nudge, 0xFFA5_9A70) {
        return;
    }
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.a[1] = c.ld(c.a[11], 1);
    c.a[2] = c.mov(c.a[0]);
    c.a[3] = c.mov(c.a[1]);
    c.a[2] = c.sra(c.a[2], 0x1);
    c.a[3] = c.sra(c.a[3], 0x1);
    c.a[0] = c.add(c.a[0], c.a[2]);
    c.a[1] = c.add(c.a[1], c.a[3]);
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.neg(c.a[1]);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    c.a[1] = c.movk(0x2);
    if c.call(super::objfx::set_xvel_forward, 0xFFA5_9B70) {
        return;
    }
    c.a[11] = c.movi(0x10);
    cyrax_part_fly_r9c10_9b90(c);
}

fn cyrax_part_fly_r9c10_9b90(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_9BE0) {
        return;
    }
    super::special::cyrax_part_fly_b(c);
}

pub fn cyrax_part_fly_r9c10_b(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return cyrax_part_fly_r9c10_9b90(c);
    }
    if c.call(super::obj::obj_stop, 0xFFA5_9C50) {
        return;
    }
    c.a[9] = c.ld(c.a[13] + 0x230, 1);
    if c.call(super::objfx::anim_step_b, 0xFFA5_9CA0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA5_9CF0) {
        return;
    }
    super::special::cyrax_part_fly_c(c);
}

pub fn cpu_vs_rising_jump(c: &mut Ctx) {
    if c.call(super::game::opp_yvel, 0xFFB2_E660) {
        return;
    }
    if c.cc(Cc::P) {
        return super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
    }
    if c.call(super::obj::x_distance, 0xFFB2_E6B0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0xD);
    if c.cc(Cc::Eq) {
        return cpu_vs_rising_jump_e740(c);
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_6700);  // cpu_hk
    }
    cpu_vs_rising_jump_e740(c);
}

fn cpu_vs_rising_jump_e740(c: &mut Ctx) {
    c.cmp(c.a[3], 0x90);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_6390);
    }
    c.a[0] = c.movi(0xFFB2_E810);
    if c.call(super::obj::char_long, 0xFFB2_E7E0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
    }
    c.jump = Some(c.a[0]);
}

pub fn move_hk_r42b0(c: &mut Ctx) {
    if c.call(super::misc::move_begin_jmp, 0xFFAC_4250) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    if c.call(super::misc::swing_sound_big, 0xFFAC_42B0) {
        return;
    }
    move_hk_r42b0_b(c);
}

pub fn move_hk_r42b0_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_42F0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.a[11] = c.clr();
    c.a[1] = c.movi(0x103);
    c.a[9] = c.movi(0x11);
    super::jump_ptr(c, 0xFFAC_4100);
}

pub fn move_hk_r42f0(c: &mut Ctx) {
    if c.call(super::misc::move_begin_jmp, 0xFFAC_4250) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    if c.call(super::misc::swing_sound_big, 0xFFAC_42B0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_42F0) {
        return;
    }
    move_hk_r42f0_b(c);
}

pub fn move_hk_r42f0_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.a[11] = c.clr();
    c.a[1] = c.movi(0x103);
    c.a[9] = c.movi(0x11);
    super::jump_ptr(c, 0xFFAC_4100);
}

pub fn react_kunglao_ud_hk_r9430(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAE_9200) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.movk(0x1);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_9270) {
        return;
    }
    super::react::react_up_hit(c);
}

pub fn react_kunglao_ud_hk_r9430_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAE_9480) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAE_94B0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return react_kunglao_ud_hk_r9430_95b0(c);
    }
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFAE_94D0, 0xFF9B_B540);  // anim_play
}

fn react_kunglao_ud_hk_r9430_95b0(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAE_95C0, 0xFFB3_9200);  // cpu_react_wait
}

pub fn cyrax_bb_lk_rec50(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0xA);
    if c.call(super::proj::move_begin_action_flip, 0xFFAA_EB50) {
        return;
    }
    super::pstk_call(c, 0xFFAA_EB50, 0xFFAB_17D0);  // alt_anim0_rate4
}

pub fn cyrax_bb_lk_rec50_b(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    c.a[9] = c.movk(0x1);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_EC90) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if c.call(super::spear::attached_obj_create, 0xFFAA_ECC0) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objlist::obj_insert, 0xFFAA_ED00) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[0] = c.movi(0x51);
    c.st_(c.a[10] + 0xC0, 1, c.a[0]);
    c.a[5] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFFF_FFE8);
    c.a[1] = c.movi(0x30);
    if c.call(super::spear::obj_nudge_a5, 0xFFAA_EDE0) {
        return;
    }
    c.a[7] = c.movi(0xFFAA_EF70);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_EE30) {
        return;
    }
    c.a[0] = c.movi(0xB);
    if c.call(super::process::process_sleep, 0xFFAA_EE80) {
        return;
    }
    super::proj::cyrax_bb_lk_c(c);
}

pub fn block_react_05(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.movi(0xFFAE_B2B0);
    if c.call(super::react::block_react_begin, 0xFFAF_0820) {
        return;
    }
    block_react_05_b(c);
}

pub fn block_react_05_b(c: &mut Ctx) {
    c.a[11] = c.movk(0x2);
    c.a[10] = c.movk(0x3);
    super::jump_ptr(c, 0xFFAF_0920);  // block_rock
}

pub fn cyrax_bomb_fly_rf410(c: &mut Ctx) {
    c.a[9] = c.movk(0x1);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_EFA0) {
        return;
    }
    c.a[0] = c.movi(0x8000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x0006_0000);
    c.a[1] = c.movk(0x2);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_F050) {
        return;
    }
    c.a[11] = c.movi(0x11);
    super::pstk_call(c, 0xFFAA_F070, 0xFFAB_4A20);  // projectile_fly
}

fn cyrax_bomb_fly_rf410_f1b0(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::animcmd::obj_copy_pos, 0xFFAA_F210) {
        return;
    }
    c.mmfm_sp(&[8]);
    if c.call(super::obj::obj_flip_x, 0xFFAA_F260) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFE0);
    c.a[1] = c.movi(0x42);
    if c.call(super::obj::obj_nudge, 0xFFAA_F2D0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_F320) {
        return;
    }
    super::proj::cyrax_bomb_fly_c(c);
}

pub fn cyrax_bomb_fly_rf410_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x1);
    if c.call(super::obj::char_anim_alt_skip, 0xFFAA_F450) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFAA_F480) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAA_F490, 0xFF9B_B540);  // anim_play
}

pub fn kitana_fan_proj_r3c40(c: &mut Ctx) {
    c.a[0] = c.movi(0x0706_0806);
    if c.call(super::proj::proc_id_side, 0xFFAA_3A30) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_3A90) {
        return;
    }
    c.a[1] = c.movk(0x1);
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_3AF0) {
        return;
    }
    c.a[11] = c.movi(0x13);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFAA_3B20, 0xFFAB_4A30);  // projectile_fly_with
}

pub fn kitana_fan_proj_r3c40_b(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFAA_3C70) {
        return;
    }
    kitana_fan_proj_r3c40_3c70(c);
}

fn kitana_fan_proj_r3c40_3c70(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::obj::move_to_opponent, 0xFFAA_3CD0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_3D00) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FFD0);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_3DA0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3DD0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3E00) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_3E50) {
        return;
    }
    super::proj::kitana_fan_lift_frame(c);
}

fn kitana_fan_proj_r3c40_3f40(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_3F70) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::anim::anim_set_rate, 0xFFAA_3FB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    kitana_fan_proj_r3c40_4050(c);
}

fn kitana_fan_proj_r3c40_4050(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_4080) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_40D0) {
        return;
    }
    super::proj::kitana_fan_out_frame(c);
}

pub fn react_kitana_ff_hplp_r9e90(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    if c.call(super::react::kahn_no_override, 0xFFAD_9DF0) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_9E30) {
        return;
    }
    if c.call(super::obj::flags_set_half_damage, 0xFFAD_9E60) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::react::sound_group_pick_jmp, 0xFFAD_9E90) {
        return;
    }
    react_kitana_ff_hplp_r9e90_b(c);
}

pub fn react_kitana_ff_hplp_r9e90_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::sound::opp_char_sound, 0xFFAD_9ED0) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFAD_9F20) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_9F80) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if c.call(super::anim::anim_set_rate, 0xFFAD_9FC0) {
        return;
    }
    c.a[10] = c.movi(0x24);
    super::jump_ptr(c, 0xFFAE_E220);
}

pub fn opp_char_sound_ra760(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    let src = c.a[1] + 0x1F0;
    let dst = c.a[8] + 0x1F0;
    c.mvm(src, dst, 0);
    if c.call(super::sound::char_sound, 0xFFB5_A760) {
        return;
    }
    opp_char_sound_ra760_b(c);
}

pub fn opp_char_sound_ra760_b(c: &mut Ctx) {
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0x1F0, 0, c.a[1]);
}

pub fn react_kitana_ff_hplp_r9ed0(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    if c.call(super::react::kahn_no_override, 0xFFAD_9DF0) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_9E30) {
        return;
    }
    if c.call(super::obj::flags_set_half_damage, 0xFFAD_9E60) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::react::sound_group_pick_jmp, 0xFFAD_9E90) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::sound::opp_char_sound, 0xFFAD_9ED0) {
        return;
    }
    react_kitana_ff_hplp_r9ed0_b(c);
}

pub fn react_kitana_ff_hplp_r9ed0_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFAD_9F20) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_9F80) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if c.call(super::anim::anim_set_rate, 0xFFAD_9FC0) {
        return;
    }
    c.a[10] = c.movi(0x24);
    super::jump_ptr(c, 0xFFAE_E220);
}

pub fn kitana_fan_proj_r3e00(c: &mut Ctx) {
    c.a[0] = c.movi(0x0706_0806);
    if c.call(super::proj::proc_id_side, 0xFFAA_3A30) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_3A90) {
        return;
    }
    c.a[1] = c.movk(0x1);
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_3AF0) {
        return;
    }
    c.a[11] = c.movi(0x13);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFAA_3B20, 0xFFAB_4A30);  // projectile_fly_with
}

fn kitana_fan_proj_r3e00_3c70(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::obj::move_to_opponent, 0xFFAA_3CD0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_3D00) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FFD0);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_3DA0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3DD0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3E00) {
        return;
    }
    kitana_fan_proj_r3e00_b(c);
}

pub fn kitana_fan_proj_r3e00_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_3E50) {
        return;
    }
    super::proj::kitana_fan_lift_frame(c);
}

fn kitana_fan_proj_r3e00_3f40(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_3F70) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::anim::anim_set_rate, 0xFFAA_3FB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    kitana_fan_proj_r3e00_4050(c);
}

fn kitana_fan_proj_r3e00_4050(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_4080) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_40D0) {
        return;
    }
    super::proj::kitana_fan_out_frame(c);
}

pub fn kitana_fan_proj_r3f70(c: &mut Ctx) {
    c.a[0] = c.movi(0x0706_0806);
    if c.call(super::proj::proc_id_side, 0xFFAA_3A30) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_3A90) {
        return;
    }
    c.a[1] = c.movk(0x1);
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_3AF0) {
        return;
    }
    c.a[11] = c.movi(0x13);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFAA_3B20, 0xFFAB_4A30);  // projectile_fly_with
}

fn kitana_fan_proj_r3f70_3c70(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::obj::move_to_opponent, 0xFFAA_3CD0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_3D00) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FFD0);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_3DA0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3DD0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3E00) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_3E50) {
        return;
    }
    super::proj::kitana_fan_lift_frame(c);
}

fn kitana_fan_proj_r3f70_3f40(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_3F70) {
        return;
    }
    kitana_fan_proj_r3f70_b(c);
}

pub fn kitana_fan_proj_r3f70_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::anim::anim_set_rate, 0xFFAA_3FB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    kitana_fan_proj_r3f70_4050(c);
}

fn kitana_fan_proj_r3f70_4050(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_4080) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_40D0) {
        return;
    }
    super::proj::kitana_fan_out_frame(c);
}

pub fn kitana_fan_proj_r4080(c: &mut Ctx) {
    c.a[0] = c.movi(0x0706_0806);
    if c.call(super::proj::proc_id_side, 0xFFAA_3A30) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_3A90) {
        return;
    }
    c.a[1] = c.movk(0x1);
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_3AF0) {
        return;
    }
    c.a[11] = c.movi(0x13);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFAA_3B20, 0xFFAB_4A30);  // projectile_fly_with
}

fn kitana_fan_proj_r4080_3c70(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::obj::move_to_opponent, 0xFFAA_3CD0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_3D00) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FFD0);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_3DA0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3DD0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3E00) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_3E50) {
        return;
    }
    super::proj::kitana_fan_lift_frame(c);
}

fn kitana_fan_proj_r4080_3f40(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_3F70) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::anim::anim_set_rate, 0xFFAA_3FB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    kitana_fan_proj_r4080_4050(c);
}

fn kitana_fan_proj_r4080_4050(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_4080) {
        return;
    }
    kitana_fan_proj_r4080_b(c);
}

pub fn kitana_fan_proj_r4080_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_40D0) {
        return;
    }
    super::proj::kitana_fan_out_frame(c);
}

pub fn blood_spray_drip_rff90(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    if c.call(super::fx::blood_drop_create2, 0xFFB0_FCE0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x38);
    if c.call(super::fx::copy_pos_nudge, 0xFFB0_FD40) {
        return;
    }
    super::fx::blood_spray_drip_go(c);
}

pub fn blood_spray_drip_rff90_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB1_2F70);
}

pub fn move_slide_r49f0(c: &mut Ctx) {
    c.a[1] = c.movi(0x210);
    if c.call(super::misc::move_begin_action, 0xFFA5_4870) {
        return;
    }
    c.a[0] = c.movi(0x0008_0000);
    c.a[14] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[14], 0x15);
    if c.cc(Cc::Ne) {
        return move_slide_r49f0_4920(c);
    }
    c.a[0] = c.movi(0x000B_0000);
    move_slide_r49f0_4920(c);
}

fn move_slide_r49f0_4920(c: &mut Ctx) {
    if c.call(super::obj::set_xvel_toward, 0xFFA5_4950) {
        return;
    }
    c.a[9] = c.movk(0x2);
    if c.call(super::misc::char_anim_alt_jmp, 0xFFA5_4980) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFA5_49C0) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::char_sound_jmp, 0xFFA5_49F0) {
        return;
    }
    move_slide_r49f0_b(c);
}

pub fn move_slide_r49f0_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x1C);
    move_slide_r49f0_4a10(c);
}

fn move_slide_r49f0_4a10(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFA5_4A60) {
        return;
    }
    super::moves::move_slide_slept(c);
}

fn move_slide_r49f0_4b20(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return move_slide_r49f0_4a10(c);
    }
    move_slide_r49f0_4d20(c);
}

fn move_slide_r49f0_4b40(c: &mut Ctx) {
    c.b[2] = c.mov(c.b[2]);
    if c.cc(Cc::Ne) {
        return move_slide_r49f0_4d20(c);
    }
    c.a[9] = c.movi(0x0002_0002);
    if c.call(super::fighter::char_anim_alt_at, 0xFFA5_4BC0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.sra(c.a[0], 0x1);
    if c.call(super::obj::set_xvel_want, 0xFFA5_4C20) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA5_4C70) {
        return;
    }
    super::moves::move_slide_hit(c);
}

fn move_slide_r49f0_4d20(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFA5_4D50) {
        return;
    }
    if super::call_ptr(c, 0xFF9B_0310, 0xFFA5_4D80) {  // flags_clr_no_throw?
        return;
    }
    if c.call(super::obj::flags_set_4, 0xFFA5_4DB0) {
        return;
    }
    c.a[0] = c.movi(0x613);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x16);
    if c.call(super::process::process_sleep, 0xFFA5_4E40) {
        return;
    }
    super::moves::move_slide_recover(c);
}

pub fn react_common_re990(c: &mut Ctx) {
    c.mmtm_sp(&[5, 6]);
    if c.call(super::misc::hit_count_inc, 0xFFAE_E670) {
        return;
    }
    c.a[7] = c.clr();
    c.st_(c.a[8] + 0x20, 1, c.a[7]);
    c.a[4] = c.ld(c.a[13] + 0x210, 0);
    c.btst(c.a[4], 0x3);
    if c.cc(Cc::Eq) {
        return react_common_re990_e720(c);
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2230, 0, c.a[0]);
    react_common_re990_e720(c);
}

fn react_common_re990_e720(c: &mut Ctx) {
    c.a[4] = c.or(c.a[4], 0x4);
    c.st_(c.a[13] + 0x210, 0, c.a[4]);
    if c.call(super::obj::delete_attached_obj, 0xFFAE_E7A0) {
        return;
    }
    c.a[4] = c.ld(c.a[8] + 0x160, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFFB);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFDF);
    c.a[4] = c.and(c.a[4], 0xFFFF_FF7F);
    c.a[4] = c.and(c.a[4], 0xFFFF_FEFF);
    c.a[4] = c.or(c.a[4], 0x10);
    c.st_(c.a[8] + 0x160, 0, c.a[4]);
    c.a[2] = c.mov(c.a[8]);
    if c.call(super::input::a2_flags_set_8, 0xFFAE_E910) {
        return;
    }
    c.a[0] = c.clr();
    c.stb(c.a[13] + 0x380, c.a[0]);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    if c.call(super::combo::fighter_palette, 0xFFAE_E990) {
        return;
    }
    react_common_re990_b(c);
}

pub fn react_common_re990_b(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAE_E9C0) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFAE_E9F0) {
        return;
    }
    super::misc::react_hist_shift(c);
}

pub fn hit_react_begin_rb900(c: &mut Ctx) {
    c.a[0] = c.movi(0x503);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.mmtm_sp(&[5, 6, 7]);
    if c.call(super::misc::react_common, 0xFFAE_B900) {
        return;
    }
    hit_react_begin_rb900_b(c);
}

pub fn hit_react_begin_rb900_b(c: &mut Ctx) {
    c.mmfm_sp(&[5, 6, 7]);
    c.a[0] = c.movi(0xFFAE_F010);
    super::jump_ptr(c, 0xFFAE_BA50);
}

pub fn block_react_begin_rba50(c: &mut Ctx) {
    c.mmtm_sp(&[5, 6, 7]);
    if c.call(super::misc::react_common, 0xFFAE_B9A0) {
        return;
    }
    c.mmfm_sp(&[5, 6, 7]);
    if c.call(super::misc::hit_count_clear, 0xFFAE_B9F0) {
        return;
    }
    if c.call(super::react::block_count_inc, 0xFFAE_BA10) {
        return;
    }
    c.a[5] = c.clr();
    c.a[0] = c.movi(0xFFAE_ECD0);
    block_react_begin_rba50_b(c);
}

pub fn block_react_begin_rba50_b(c: &mut Ctx) {
    if c.call(super::misc::char_jump_nz, 0xFFAE_BA80) {
        return;
    }
    if c.call(super::misc::dark_flash, 0xFFAE_BAB0) {
        return;
    }
    c.a[5] = c.mov(c.a[5]);
    if c.cc(Cc::Eq) {
        return block_react_begin_rba50_bb40(c);
    }
    if c.call(super::obj::fighter_grounded, 0xFFAE_BB00) {
        return;
    }
    if c.cc(Cc::Hs) {
        return block_react_begin_rba50_bb40(c);
    }
    c.mmfm_sp(&[0]);
    c.jump = Some(c.a[5]);
}

fn block_react_begin_rba50_bb40(c: &mut Ctx) {
    c.a[7] = c.mov(c.a[7]);
    if c.cc(Cc::Eq) {
        return block_react_begin_rba50_bba0(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[6]);
    if super::call_ptr(c, c.a[7], 0xFFAE_BB80) {
        return;
    }
    c.mmfm_sp(&[6]);
    block_react_begin_rba50_bba0(c);
}

fn block_react_begin_rba50_bba0(c: &mut Ctx) {
    c.a[6] = c.mov(c.a[6]);
    if c.cc(Cc::Ne) {
        return block_react_begin_rba50_bbd0(c);
    }
}

fn block_react_begin_rba50_bbd0(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFB1_3E30);
    c.a[7] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[7], 0x18);
    if c.cc(Cc::Eq) {
        return block_react_begin_rba50_bcc0(c);
    }
    c.a[1] = c.movi(0xFFB1_3BD0);
    c.cmp(c.a[7], 0x19);
    if c.cc(Cc::Eq) {
        return block_react_begin_rba50_bcc0(c);
    }
}

fn block_react_begin_rba50_bcc0(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.a[6] = c.sll(c.a[6], 0x5);
    c.a[6] = c.add(c.a[6], c.a[1]);
    c.a[6] = c.ld(c.a[6], 1);
    c.jump = Some(c.a[6]);
}

pub fn react_slide_ra870(c: &mut Ctx) {
    c.a[6] = c.movk(0x7);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_A870) {
        return;
    }
    react_slide_ra870_b(c);
}

pub fn react_slide_ra870_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    if c.call(super::sound::sound_group_pick, 0xFFAD_A8B0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_A910) {
        return;
    }
    c.a[0] = c.movi(0x0003_8000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x4);
    c.a[6] = c.clr();
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_A9D0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_slide_ra8b0(c: &mut Ctx) {
    c.a[6] = c.movk(0x7);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_A870) {
        return;
    }
    c.a[0] = c.movk(0x5);
    if c.call(super::sound::sound_group_pick, 0xFFAD_A8B0) {
        return;
    }
    react_slide_ra8b0_b(c);
}

pub fn react_slide_ra8b0_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_A910) {
        return;
    }
    c.a[0] = c.movi(0x0003_8000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x4);
    c.a[6] = c.clr();
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_A9D0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn jade_throw_r69b0(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_69B0) {
        return;
    }
    jade_throw_r69b0_b(c);
}

pub fn jade_throw_r69b0_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_69C0, 0xFFAB_EAE0);  // throw_anim
}

pub fn jade_throw_r6aa0(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_69B0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_69C0, 0xFFAB_EAE0);  // throw_anim
}

pub fn jade_throw_r6aa0_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAB_6AB0, 0xFF9B_C550);  // anim_play_c
}

pub fn react_low_kick_rd0d0(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_low, 0xFFAD_D0A0) {
        return;
    }
    if c.call(super::react::sound_group_6, 0xFFAD_D0D0) {
        return;
    }
    react_low_kick_rd0d0_b(c);
}

pub fn react_low_kick_rd0d0_b(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_D140) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_D1A0) {
        return;
    }
    c.a[9] = c.movi(0x0004_001D);
    if c.call(super::cpu::fighter_low, 0xFFAD_D200) {
        return;
    }
    if c.cc(Cc::Hs) {
        return react_low_kick_rd0d0_d240(c);
    }
    c.a[9] = c.movi(0x0004_0007);
    react_low_kick_rd0d0_d240(c);
}

fn react_low_kick_rd0d0_d240(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_D240, 0xFF9B_B100);  // char_anim_play
}

pub fn cpu_walk_in_to_range(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_2140) {
        return;
    }
    if c.call(super::cpu::cpu_walk_fwd_start, 0xFFB2_2160) {
        return;
    }
    cpu_walk_in_to_range_2160(c);
}

fn cpu_walk_in_to_range_2160(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB2_2190) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_7B00);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_2200) {
        return;
    }
    cpu_walk_in_to_range_b(c);
}

pub fn cpu_walk_in_to_range_b(c: &mut Ctx) {
    if c.call(super::cpu::anim_tick_stub, 0xFFB2_2220) {
        return;
    }
    if c.call(super::cpu::cpu_react, 0xFFB2_2240) {
        return;
    }
    cpu_walk_in_to_range_c(c);
}

pub fn cpu_walk_in_to_range_c(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_2260) {
        return;
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(Cc::Hi) {
        return cpu_walk_in_to_range_2160(c);
    }
    super::jump_ptr(c, 0xFFB2_1E50);  // cpu_hold_range
}

pub fn back_to_edge_r9b20(c: &mut Ctx) {
    if c.call(super::misc::room_behind, 0xFFB2_9AE0) {
        return;
    }
    c.cmp(c.a[5], 0x90);
    if c.cc(Cc::Hi) {
        return back_to_edge_r9b20_b(c);
    }
    back_to_edge_r9b20_c(c);
}

pub fn back_to_edge_r9b20_b(c: &mut Ctx) {
    c.setc(false);
}

pub fn back_to_edge_r9b20_c(c: &mut Ctx) {
    c.setc(true);
}

pub fn sonya_df_lp_r3870(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x2);
    if c.call(super::proj::move_begin_action_flip, 0xFFAB_3840) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::misc::char_sound_stub, 0xFFAB_3870) {
        return;
    }
    sonya_df_lp_r3870_b(c);
}

pub fn sonya_df_lp_r3870_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    if c.call(super::obj::char_anim, 0xFFAB_38C0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_38D0, 0xFF9B_B540);  // anim_play
}

pub fn jade_glow_pal_back_r0c50(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[13]);
    c.a[13] = c.mov(c.a[10]);
    if c.call(super::combo::fighter_palette, 0xFFAC_0C50) {
        return;
    }
    jade_glow_pal_back_r0c50_b(c);
}

pub fn jade_glow_pal_back_r0c50_b(c: &mut Ctx) {
    c.mmfm_sp(&[13]);
}

pub fn jade_glow_proc_r0a60(c: &mut Ctx) {
    c.a[9] = c.movk(0xA);
    jade_glow_proc_r0a60_0980(c);
}

fn jade_glow_proc_r0a60_0980(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[13]);
    c.a[13] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFB0_7DF0);
    if c.call(super::animcmd::palette_temp, 0xFFAC_0A00) {
        return;
    }
    c.mmfm_sp(&[13]);
    if c.call(super::special::jade_glow_wait, 0xFFAC_0A40) {
        return;
    }
    super::special::jade_glow_proc_b(c);
}

pub fn jade_glow_proc_r0a60_b(c: &mut Ctx) {
    if c.call(super::special::jade_glow_wait, 0xFFAC_0A80) {
        return;
    }
    super::special::jade_glow_proc_c(c);
}

pub fn jade_glow_proc_r0ad0(c: &mut Ctx) {
    c.a[9] = c.movk(0xA);
    jade_glow_proc_r0ad0_0980(c);
}

fn jade_glow_proc_r0ad0_0980(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[13]);
    c.a[13] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFB0_7DF0);
    if c.call(super::animcmd::palette_temp, 0xFFAC_0A00) {
        return;
    }
    c.mmfm_sp(&[13]);
    if c.call(super::special::jade_glow_wait, 0xFFAC_0A40) {
        return;
    }
    super::special::jade_glow_proc_b(c);
}

pub fn jade_glow_proc_r0ad0_b(c: &mut Ctx) {
    c.a[9] = c.a[9].wrapping_sub(1);
    if c.a[9] != 0 {
        return jade_glow_proc_r0ad0_0980(c);
    }
    super::jump_ptr(c, 0xFFAC_7710);
}

pub fn action_604_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(0x604);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::process::process_sleep, 0xFFAB_5510) {
        return;
    }
    action_604_sleep_b(c);
}

pub fn action_604_sleep_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_5530);
}

pub fn cpu_react_rbe40(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_22A0, 0);
    if c.cc(Cc::Ne) {
        return;
    }
    if c.call(super::misc::opp_action_stub, 0xFFB2_BC50) {
        return;
    }
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x160, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Eq) {
        return;
    }
    c.st_(c.a[13] + 0x160, 0, c.a[1]);
    c.a[2] = c.mov(c.a[1]);
    c.a[2] = c.srl(c.a[2], 0x8);
    c.a[2] = c.sll(c.a[2], 0x5);
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB2_BF20);
    c.a[3] = c.ld(c.a[0], 1);
    c.a[2] = c.add(c.a[2], c.a[3]);
    c.a[2] = c.ld(c.a[2], 1);
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[1] = c.and(c.a[1], 0xFF);
    c.a[1] = c.sll(c.a[1], 0x5);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.a[1] = c.ld(c.a[1], 1);
    if c.cc(Cc::Eq) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::combo::fighter_palette, 0xFFB2_BE40) {
        return;
    }
    cpu_react_rbe40_b(c);
}

pub fn cpu_react_rbe40_b(c: &mut Ctx) {
    c.a[3] = c.ld(c.a[8] + 0x1F0, 0);
    c.mmfm_sp(&[1]);
    c.mmfm_sp(&[0]);
    c.st_(c.a[13] + 0x100, 1, c.a[0]);
    c.st_(c.a[13] + 0x120, 1, c.a[10]);
    c.st_(c.a[13] + 0x2D0, 1, c.a[11]);
    c.jump = Some(c.a[1]);
}

pub fn move_begin_r93c0(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFF9D_92D0) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFF9D_9300) {
        return;
    }
    super::misc::move_begin_face(c);
}

pub fn move_begin_r93c0_b(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[13] + 0x210, 0);
    c.a[4] = c.or(c.a[4], 0x10);
    c.st_(c.a[13] + 0x210, 0, c.a[4]);
    super::jump_ptr(c, 0xFF82_6890);  // set_handler_p
}

pub fn close_kick_r2320(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFF9F_2320) {
        return;
    }
    close_kick_r2320_b(c);
}

pub fn close_kick_r2320_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.a[10] = c.movk(0x1);
    c.a[1] = c.movi(0x109);
    c.a[9] = c.movi(0x13);
    c.a[11] = c.movi(0xE);
    super::pstk_call(c, 0xFF9F_23A0, 0xFFAF_EFE0);  // do_attack
}

fn close_kick_r2320_24e0(c: &mut Ctx) {
    c.popst();
    c.a[0] = c.movi(0x601);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    if c.cc(Cc::Hs) {
        return super::attack::close_kick_recover(c);
    }
    c.a[0] = c.movi(0xF);
    if c.call(super::process::process_sleep, 0xFF9F_2590) {
        return;
    }
    super::attack::close_kick_recover(c);
}

pub fn jade_bf_lp_r2490(c: &mut Ctx) {
    c.a[0] = c.clr();
    jade_bf_lp_r2490_b(c);
}

pub fn jade_bf_lp_r2490_b(c: &mut Ctx) {
    c.st_(c.a[13] + 0x310, 1, c.a[0]);
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x20);
    if c.call(super::proj::move_begin_action_flip, 0xFFAA_2450) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::char_sound, 0xFFAA_2490) {
        return;
    }
    jade_bf_lp_r2490_c(c);
}

pub fn jade_bf_lp_r2490_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    if c.call(super::sound::char_sound, 0xFFAA_24D0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::sound::char_sound, 0xFFAA_2510) {
        return;
    }
    c.a[9] = c.movk(0x2);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_2540) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_2570) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFAA_25C0) {
        return;
    }
    super::proj::jade_bf_lp_slept(c);
}

pub fn jade_bf_lp_r24d0(c: &mut Ctx) {
    c.a[0] = c.clr();
    jade_bf_lp_r2490_b(c);
}

pub fn jade_bf_lp_r24d0_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::sound::char_sound, 0xFFAA_2510) {
        return;
    }
    c.a[9] = c.movk(0x2);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_2540) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_2570) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFAA_25C0) {
        return;
    }
    super::proj::jade_bf_lp_slept(c);
}

pub fn jade_bf_lp_r2510(c: &mut Ctx) {
    c.a[0] = c.clr();
    jade_bf_lp_r2490_b(c);
}

pub fn jade_bf_lp_r2510_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x2);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_2540) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_2570) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFAA_25C0) {
        return;
    }
    super::proj::jade_bf_lp_slept(c);
}

pub fn jade_bf_lp_r2570(c: &mut Ctx) {
    c.a[0] = c.clr();
    jade_bf_lp_r2490_b(c);
}

pub fn jade_bf_lp_r2570_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFAA_25C0) {
        return;
    }
    super::proj::jade_bf_lp_slept(c);
}

pub fn kunglao_bf_lp_rc700(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0xC);
    if c.call(super::proj::move_begin_action_flip, 0xFFAA_C6D0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::misc::char_sound_stub, 0xFFAA_C700) {
        return;
    }
    kunglao_bf_lp_rc700_b(c);
}

pub fn kunglao_bf_lp_rc700_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x0003_0024);
    super::pstk_call(c, 0xFFAA_C730, 0xFF9B_B100);  // char_anim_play
}

pub fn react_jade_bf_r9640(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_9600) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_9640) {
        return;
    }
    react_jade_bf_r9640_b(c);
}

pub fn react_jade_bf_r9640_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    if c.call(super::sound::opp_char_sound, 0xFFAD_9680) {
        return;
    }
    c.a[0] = c.movk(0xB);
    if c.call(super::react::blood_effect, 0xFFAD_96C0) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_C030);
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_9730) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    super::jump_ptr(c, 0xFFAE_E340);
}

pub fn react_jade_bf_r9680(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_9600) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_9640) {
        return;
    }
    c.a[0] = c.movk(0x5);
    if c.call(super::sound::opp_char_sound, 0xFFAD_9680) {
        return;
    }
    react_jade_bf_r9680_b(c);
}

pub fn react_jade_bf_r9680_b(c: &mut Ctx) {
    c.a[0] = c.movk(0xB);
    if c.call(super::react::blood_effect, 0xFFAD_96C0) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_C030);
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_9730) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    super::jump_ptr(c, 0xFFAE_E340);
}

pub fn jade_bf_lp_proj_r2ad0(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
    c.a[9] = c.movk(0x4);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_2900) {
        return;
    }
    c.a[1] = c.movk(0x2);
    c.a[0] = c.movi(0x0009_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_2960) {
        return;
    }
    c.a[11] = c.movi(0x14);
    c.a[6] = c.movi(0xFFAA_2D20);
    super::pstk_call(c, 0xFFAA_29B0, 0xFFAB_4A30);  // projectile_fly_with
}

fn jade_bf_lp_proj_r2ad0_2aa0(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_2AD0) {
        return;
    }
    jade_bf_lp_proj_r2ad0_b(c);
}

pub fn jade_bf_lp_proj_r2ad0_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_2B20) {
        return;
    }
    super::proj::jade_proj_out_frame(c);
}

fn jade_bf_lp_proj_r2ad0_2b70(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::anim::anim_set_rate, 0xFFAA_2BB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFD_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    jade_bf_lp_proj_r2ad0_2c50(c);
}

fn jade_bf_lp_proj_r2ad0_2c50(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_2C80) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_2CD0) {
        return;
    }
    super::proj::jade_proj_back_frame(c);
}

pub fn react_kombo_16_r72e0(c: &mut Ctx) {
    if c.call(super::obj::flags_set_half_damage, 0xFFAE_71E0) {
        return;
    }
    super::game::react_kombo_16_b(c);
}

pub fn react_kombo_16_r72e0_b(c: &mut Ctx) {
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

pub fn react_kombo_16_r7310(c: &mut Ctx) {
    if c.call(super::obj::flags_set_half_damage, 0xFFAE_71E0) {
        return;
    }
    super::game::react_kombo_16_b(c);
}

pub fn react_kombo_16_r7310_b(c: &mut Ctx) {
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

pub fn kunglao_hat_fly_rc950(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_C910) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    if c.call(super::anim::anim_step, 0xFFAA_C950) {
        return;
    }
    kunglao_hat_fly_rc950_b(c);
}

pub fn kunglao_hat_fly_rc950_b(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFFE_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[1] = c.movk(0x4);
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_CA10) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
    c.a[11] = c.movi(0x11);
    c.a[6] = c.movi(0xFFAA_D170);
    super::pstk_call(c, 0xFFAA_CA90, 0xFFAB_4A30);  // projectile_fly_with
}

fn kunglao_hat_fly_rc950_cbe0(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::obj::move_to_opponent, 0xFFAA_CC40) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_CC70) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FF98);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_CD10) {
        return;
    }
    if c.call(super::anim::anim_tick, 0xFFAA_CD40) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_CD90) {
        return;
    }
    super::proj::kunglao_hat_fly_c(c);
}

fn kunglao_hat_fly_rc950_ce80(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_CEB0) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x5);
    if c.call(super::throw::char_anim_segment, 0xFFAA_CF10) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFAA_CF50) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    if c.call(super::obj::obj_flip_x, 0xFFAA_CFD0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF60);
    c.a[1] = c.movi(0xFFFF_FFF8);
    if c.call(super::obj::obj_nudge, 0xFFAA_D040) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    super::proj::kunglao_hat_back(c);
}

pub fn kunglao_hat_fly_rcbb0(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_C910) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    if c.call(super::anim::anim_step, 0xFFAA_C950) {
        return;
    }
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFFE_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[1] = c.movk(0x4);
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_CA10) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
    c.a[11] = c.movi(0x11);
    c.a[6] = c.movi(0xFFAA_D170);
    super::pstk_call(c, 0xFFAA_CA90, 0xFFAB_4A30);  // projectile_fly_with
}

pub fn kunglao_hat_fly_rcbb0_b(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFAA_CBE0) {
        return;
    }
    kunglao_hat_fly_rcbb0_cbe0(c);
}

fn kunglao_hat_fly_rcbb0_cbe0(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::obj::move_to_opponent, 0xFFAA_CC40) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_CC70) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FF98);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_CD10) {
        return;
    }
    if c.call(super::anim::anim_tick, 0xFFAA_CD40) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_CD90) {
        return;
    }
    super::proj::kunglao_hat_fly_c(c);
}

fn kunglao_hat_fly_rcbb0_ce80(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_CEB0) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x5);
    if c.call(super::throw::char_anim_segment, 0xFFAA_CF10) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFAA_CF50) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    if c.call(super::obj::obj_flip_x, 0xFFAA_CFD0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF60);
    c.a[1] = c.movi(0xFFFF_FFF8);
    if c.call(super::obj::obj_nudge, 0xFFAA_D040) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    super::proj::kunglao_hat_back(c);
}

pub fn react_kunglao_bf_lp_re0c0(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    if c.call(super::react::kahn_no_override, 0xFFAE_E050) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_E090) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::react::sound_group_pick_jmp, 0xFFAE_E0C0) {
        return;
    }
    react_kunglao_bf_lp_re0c0_b(c);
}

pub fn react_kunglao_bf_lp_re0c0_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFAE_E110) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_E170) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if c.call(super::anim::anim_set_rate, 0xFFAE_E1B0) {
        return;
    }
    c.a[10] = c.movi(0x24);
    react_kunglao_bf_lp_re0c0_e1d0(c);
}

fn react_kunglao_bf_lp_re0c0_e1d0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAE_E220) {
        return;
    }
    super::react::react_kunglao_bf_lp_frame(c);
}

fn react_kunglao_bf_lp_re0c0_e2b0(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAE_E2E0) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return react_kunglao_bf_lp_re0c0_e1d0(c);
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

fn react_kunglao_bf_lp_re0c0_e470(c: &mut Ctx) {
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim, 0xFFAE_E4C0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0003);
    super::pstk_call(c, 0xFFAE_E4F0, 0xFF9B_B840);  // anim_play_n
}

pub fn kunglao_hat_fly_rcd40(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_C910) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    if c.call(super::anim::anim_step, 0xFFAA_C950) {
        return;
    }
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFFE_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[1] = c.movk(0x4);
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_CA10) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
    c.a[11] = c.movi(0x11);
    c.a[6] = c.movi(0xFFAA_D170);
    super::pstk_call(c, 0xFFAA_CA90, 0xFFAB_4A30);  // projectile_fly_with
}

fn kunglao_hat_fly_rcd40_cbe0(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::obj::move_to_opponent, 0xFFAA_CC40) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_CC70) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FF98);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_CD10) {
        return;
    }
    if c.call(super::anim::anim_tick, 0xFFAA_CD40) {
        return;
    }
    kunglao_hat_fly_rcd40_b(c);
}

pub fn kunglao_hat_fly_rcd40_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_CD90) {
        return;
    }
    super::proj::kunglao_hat_fly_c(c);
}

fn kunglao_hat_fly_rcd40_ce80(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_CEB0) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x5);
    if c.call(super::throw::char_anim_segment, 0xFFAA_CF10) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFAA_CF50) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    if c.call(super::obj::obj_flip_x, 0xFFAA_CFD0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF60);
    c.a[1] = c.movi(0xFFFF_FFF8);
    if c.call(super::obj::obj_nudge, 0xFFAA_D040) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    super::proj::kunglao_hat_back(c);
}

pub fn sonya_throw_r9830(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_9830) {
        return;
    }
    sonya_throw_r9830_b(c);
}

pub fn sonya_throw_r9830_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_9840, 0xFFAB_EAE0);  // throw_anim
}

pub fn sonya_throw_r9920(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_9830) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_9840, 0xFFAB_EAE0);  // throw_anim
}

pub fn sonya_throw_r9920_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAB_9930, 0xFF9B_C550);  // anim_play_c
}

pub fn move_uppercut_r39f0(c: &mut Ctx) {
    if c.call(super::misc::move_begin_jmp, 0xFFAC_39C0) {
        return;
    }
    if c.call(super::misc::swing_sound_big, 0xFFAC_39F0) {
        return;
    }
    move_uppercut_r39f0_b(c);
}

pub fn move_uppercut_r39f0_b(c: &mut Ctx) {
    c.a[9] = c.movk(0xB);
    if c.call(super::anim::char_anim_step, 0xFFAC_3A30) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAC_3A80) {
        return;
    }
    super::normals::move_uppercut_2(c);
}

fn move_uppercut_r39f0_3cf0(c: &mut Ctx) {
    if c.call(super::process::process_sleep, 0xFFAC_3D20) {
        return;
    }
    super::normals::move_uppercut_wait(c);
}

fn move_uppercut_r39f0_3d60(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAC_3DB0) {
        return;
    }
    super::normals::move_uppercut_tick(c);
}

fn move_uppercut_r39f0_3ee0(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    c.a[1] = c.movi(0x603);
    super::pstk_call(c, 0xFFAC_3F10, 0xFF9B_B520);  // anim_play_action
}

pub fn react_uppercut_reeb0(c: &mut Ctx) {
    c.a[6] = c.movk(0x4);
    c.a[5] = c.clr();
    c.a[7] = c.movi(0xFFAE_B2B0);
    c.cmp(c.a[10], 0x000E_DB00);
    if c.cc(Cc::Ne) {
        return react_uppercut_reeb0_edc0(c);
    }
    c.a[7] = c.clr();
    react_uppercut_reeb0_edc0(c);
}

fn react_uppercut_reeb0_edc0(c: &mut Ctx) {
    if c.call(super::react::hit_react_begin, 0xFFAD_EDE0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFAD_EE20) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_EE80) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAD_EEB0) {
        return;
    }
    react_uppercut_reeb0_b(c);
}

pub fn react_uppercut_reeb0_b(c: &mut Ctx) {
    c.cmp(c.a[10], 0x000E_DB00);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFAD_F330);  // stage_fatality_go
    }
    super::react::react_uppercut_fly(c);
}

pub fn react_uppercut_ref30(c: &mut Ctx) {
    c.a[6] = c.movk(0x4);
    c.a[5] = c.clr();
    c.a[7] = c.movi(0xFFAE_B2B0);
    c.cmp(c.a[10], 0x000E_DB00);
    if c.cc(Cc::Ne) {
        return react_uppercut_ref30_edc0(c);
    }
    c.a[7] = c.clr();
    react_uppercut_ref30_edc0(c);
}

fn react_uppercut_ref30_edc0(c: &mut Ctx) {
    if c.call(super::react::hit_react_begin, 0xFFAD_EDE0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFAD_EE20) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_EE80) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAD_EEB0) {
        return;
    }
    c.cmp(c.a[10], 0x000E_DB00);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFAD_F330);  // stage_fatality_go
    }
    super::react::react_uppercut_fly(c);
}

pub fn react_uppercut_ref30_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return super::react::react_uppercut_up(c);
    }
    if c.call(super::hit::side_health, 0xFFAD_EFC0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return super::react::react_uppercut_up(c);
    }
    c.a[0] = c.movi(0x1D);
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_find, 0xFFAD_F040) {
        return;
    }
    if c.cc(Cc::Ne) {
        return super::react::react_uppercut_up(c);
    }
    c.a[0] = c.movi(0x21);
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_find, 0xFFAD_F0C0) {
        return;
    }
    if c.cc(Cc::Ne) {
        return super::react::react_uppercut_up(c);
    }
    c.a[0] = c.ld(0x0106_2260, 0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFAE_5190);
    }
    c.cmp(c.a[0], 0xC);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFAE_50F0);
    }
    c.cmp(c.a[0], 0x6);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFAE_5050);
    }
    super::react::react_uppercut_up(c);
}

pub fn wait_opp_action_change_r1240(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFFAF_1050) {
        return;
    }
    c.a[11] = c.mov(c.a[1]);
    wait_opp_action_change_r1240_1060(c);
}

fn wait_opp_action_change_r1240_1060(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAF_10B0) {
        return;
    }
    super::react::wait_opp_action_slept(c);
}

pub fn wait_opp_action_change_r1240_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAF_1290) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAF_12A0, 0xFF9B_B540);  // anim_play
}

fn wait_opp_action_change_r1240_14d0(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFAF_1A60);
    c.a[10] = c.mov(c.a[9]);
    if c.call(super::react::react_stop_if_over, 0xFFAF_1530) {
        return;
    }
    if c.call(super::human::round_end_jump, 0xFFAF_1560) {
        return;
    }
    if c.call(super::combo::combo_end, 0xFFAF_1590) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAF_15C0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_7DC0);
    }
    if c.call(super::input::down_held, 0xFFAF_1620) {
        return;
    }
    if c.cc(Cc::Lo) {
        return wait_opp_action_change_r1240_1990(c);
    }
    if c.call(super::obj::char_anim, 0xFFAF_1660) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::input::char_word, 0xFFAF_16A0) {
        return;
    }
    if c.call(super::anim::anim_set_rate, 0xFFAF_16D0) {
        return;
    }
    super::react::react_recover_frame(c);
}

fn wait_opp_action_change_r1240_17e0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    c.a[7] = c.movi(0xFFAF_16D0);
    super::jump_ptr(c, 0xFF96_9800);  // process_sleep_a7
}

fn wait_opp_action_change_r1240_1860(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAF_18B0) {
        return;
    }
    super::react::react_recover_done(c);
}

fn wait_opp_action_change_r1240_18d0(c: &mut Ctx) {
    if c.call(super::combo::fighter_palette, 0xFFAF_1900) {
        return;
    }
    super::jump_ptr(c, 0xFF82_0000);
}

fn wait_opp_action_change_r1240_1930(c: &mut Ctx) {
    if c.call(super::combo::fighter_palette, 0xFFAF_1960) {
        return;
    }
    super::jump_ptr(c, 0xFF81_FD70);
}

fn wait_opp_action_change_r1240_1990(c: &mut Ctx) {
    if c.call(super::combo::combo_end, 0xFFAF_19C0) {
        return;
    }
    c.a[9] = c.movk(0x4);
    if c.call(super::fighter::char_anim_last, 0xFFAF_1A00) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAF_1A30) {
        return;
    }
    super::jump_ptr(c, 0xFF82_0090);
}

fn wait_opp_action_change_r1240_1cd0(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[13] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::obj::set_xvel_back, 0xFFAF_1D70) {
        return;
    }
    c.mmfm_sp(&[8, 13]);
}

fn wait_opp_action_change_r1240_1da0(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_4700);  // set_xvel_back
}

pub fn cpu_walk_out_to_range_r23b0(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_22D0) {
        return;
    }
    if c.call(super::cpu::cpu_walk_back_start, 0xFFB2_22F0) {
        return;
    }
    cpu_walk_out_to_range_r23b0_22f0(c);
}

fn cpu_walk_out_to_range_r23b0_22f0(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB2_2320) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_7B00);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_2390) {
        return;
    }
    cpu_walk_out_to_range_b(c);
}

pub fn cpu_walk_out_to_range_r23b0_b(c: &mut Ctx) {
    if c.call(super::cpu::cpu_react, 0xFFB2_23D0) {
        return;
    }
    cpu_walk_out_to_range_c(c);
}

pub fn jump_punch_rb470(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAC_B260) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFFAC_B290) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_B2D0) {
        return;
    }
    c.a[0] = c.movi(0xC);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movi(0x201);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xC);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x18);
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_B3F0, 0xFFAC_BF70);  // jump_attack_air
}

pub fn jump_punch_rb470_b(c: &mut Ctx) {
    if c.call(super::air::jump_attack_hit_stamp, 0xFFAC_B490) {
        return;
    }
    c.a[0] = c.movk(0x8);
    super::pstk_call(c, 0xFFAC_B4A0, 0xFFAC_B7C0);  // jump_attack_cpu_wait
}

fn jump_punch_rb470_b660(c: &mut Ctx) {
    c.a[0] = c.movi(0x60C);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAC_C9F0);
}

pub fn jump_punch_rb660(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAC_B260) {
        return;
    }
    if c.call(super::sound::attack_sound, 0xFFAC_B290) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAC_B2D0) {
        return;
    }
    c.a[0] = c.movi(0xC);
    c.st_(c.a[13] + 0x350, 0, c.a[0]);
    c.a[0] = c.movi(0x201);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xC);
    c.a[1] = c.movk(0x10);
    c.a[2] = c.movk(0x3);
    c.a[9] = c.movi(0x18);
    c.a[3] = c.movi(0x8000);
    c.a[4] = c.movk(0x4);
    super::pstk_call(c, 0xFFAC_B3F0, 0xFFAC_BF70);  // jump_attack_air
}

pub fn jump_punch_rb660_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x60C);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAC_C9F0);
}

pub fn kitana_fan_proj_r3dd0(c: &mut Ctx) {
    c.a[0] = c.movi(0x0706_0806);
    if c.call(super::proj::proc_id_side, 0xFFAA_3A30) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(0x4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_3A90) {
        return;
    }
    c.a[1] = c.movk(0x1);
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_3AF0) {
        return;
    }
    c.a[11] = c.movi(0x13);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFAA_3B20, 0xFFAB_4A30);  // projectile_fly_with
}

fn kitana_fan_proj_r3dd0_3c70(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::obj::move_to_opponent, 0xFFAA_3CD0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_3D00) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FFD0);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_3DA0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3DD0) {
        return;
    }
    kitana_fan_proj_r3dd0_b(c);
}

pub fn kitana_fan_proj_r3dd0_b(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFAA_3E00) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_3E50) {
        return;
    }
    super::proj::kitana_fan_lift_frame(c);
}

fn kitana_fan_proj_r3dd0_3f40(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_3F70) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::anim::anim_set_rate, 0xFFAA_3FB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    kitana_fan_proj_r3dd0_4050(c);
}

fn kitana_fan_proj_r3dd0_4050(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_4080) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_40D0) {
        return;
    }
    super::proj::kitana_fan_out_frame(c);
}

pub fn subzero_iceball_r63d0(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x1A);
    if c.call(super::proj::move_begin_action_flip, 0xFFAA_63A0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::misc::char_sound_stub, 0xFFAA_63D0) {
        return;
    }
    subzero_iceball_r63d0_b(c);
}

pub fn subzero_iceball_r63d0_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x0003_0024);
    super::pstk_call(c, 0xFFAA_6400, 0xFF9B_B100);  // char_anim_play
}

fn subzero_iceball_r63d0_6930(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

pub fn cpu_run_until_r2c30(c: &mut Ctx) {
    if c.call(super::cpu::run_begin, 0xFFB2_2C30) {
        return;
    }
    cpu_run_until_r2c30_b(c);
}

pub fn cpu_run_until_r2c30_b(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB2_2C60) {
        return;
    }
    cpu_run_until_r2c30_2c60(c);
}

fn cpu_run_until_r2c30_2c60(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB2_2CB0) {
        return;
    }
    super::cpu::cpu_run_until_slept(c);
}

pub fn attack_check_box(c: &mut Ctx) {
    c.b[1] = c.clr();
    c.b[2] = c.clr();
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::hit::attack_desc, 0xFFAF_F270) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.mmtm_sp(&[0, 10, 11]);
    c.a[14] = c.ld(c.a[13] + 0x140, 1);
    c.a[14] = c.ld(c.a[14] + 0x160, 0);
    c.btst(c.a[14], 0x8);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFAF_FCF0);
    }
    c.a[3] = c.mov(c.a[2]);
    c.a[2] = c.mov(c.a[1]);
    c.a[2] = c.sra(c.a[2], 0x10);
    c.a[1] = c.sext(c.a[1], 0);
    c.a[4] = c.mov(c.a[3]);
    c.a[4] = c.sra(c.a[4], 0x10);
    c.a[3] = c.sext(c.a[3], 0);
    c.a[0] = c.add(c.a[0], 0x40);
    super::jump_ptr(c, 0xFFAF_F520);
}

pub fn attack_check_rf520(c: &mut Ctx) {
    c.b[1] = c.clr();
    attack_check_rf520_b(c);
}

pub fn attack_check_rf520_b(c: &mut Ctx) {
    if c.call(super::hit::attack_desc, 0xFFAF_F440) {
        return;
    }
    attack_check_rf520_c(c);
}

pub fn attack_check_rf520_c(c: &mut Ctx) {
    c.mmtm_sp(&[0, 10, 11]);
    c.b[2] = c.clr();
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[1] + 0x160, 0);
    c.btst(c.a[1], 0x8);
    if c.cc(Cc::Ne) {
        return attack_check_rf520_g(c);
    }
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[2] = c.ld(a, 0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[3] = c.ld(a, 0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[4] = c.ld(a, 0);
    attack_check_rf520_d(c);
}

pub fn attack_check_rf520_d(c: &mut Ctx) {
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[11] = c.ld(a, 0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[7] = c.ld(a, 0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[5] = c.ld(a, 0);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[5]);
    c.a[1] = c.neg(c.a[1]);
    c.a[5] = c.ld(c.a[8] + 0xF0, 0);
    c.btst(c.a[5], 0x4);
    if c.cc(Cc::Ne) {
        return attack_check_rf520_f5d0(c);
    }
    c.a[1] = c.neg(c.a[1]);
    c.a[1] = c.sub(c.a[1], c.a[3]);
    attack_check_rf520_f5d0(c);
}

fn attack_check_rf520_f5d0(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3]);
    c.a[5] = c.ld(c.a[8] + 0xB0, 0);
    c.a[6] = c.ld(c.a[8] + 0x90, 0);
    c.mmfm_sp(&[1, 2, 3]);
    c.a[1] = c.add(c.a[1], c.a[6]);
    c.a[2] = c.add(c.a[2], c.a[5]);
    c.a[3] = c.add(c.a[3], c.a[1]);
    c.a[4] = c.add(c.a[4], c.a[2]);
    c.a[2] = c.sll(c.a[2], 0x10);
    c.a[1] = c.movy(c.a[2], c.a[1]);
    c.a[4] = c.sll(c.a[4], 0x10);
    c.a[3] = c.movy(c.a[4], c.a[3]);
    c.mmtm_sp(&[1, 3]);
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.mmtm_sp(&[7, 8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::hit::obj_top_y, 0xFFAF_F770) {
        return;
    }
    if c.call(super::hit::obj_bottom_y, 0xFFAF_F7A0) {
        return;
    }
    if c.call(super::hit::obj_left_x, 0xFFAF_F7D0) {
        return;
    }
    if c.call(super::hit::obj_right_x, 0xFFAF_F800) {
        return;
    }
    c.mmfm_sp(&[7, 8]);
    c.a[4] = c.mov(c.a[3]);
    c.a[4] = c.sub(c.a[4], c.a[2]);
    c.a[4] = c.abs(c.a[4]);
    c.a[6] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    if c.call(super::hit::hit_motaro_check, 0xFFAF_F890) {
        return;
    }
    c.a[0] = c.sll(c.a[0], 0x10);
    c.a[2] = c.movy(c.a[0], c.a[2]);
    c.a[1] = c.sll(c.a[1], 0x10);
    c.a[3] = c.movy(c.a[1], c.a[3]);
    c.mmfm_sp(&[4, 5]);
    c.cmpxy(c.a[2], c.a[5]);
    if c.cc(Cc::Hs) {
        return attack_check_rf520_g(c);
    }
    if c.cc(Cc::Vc) {
        return attack_check_rf520_g(c);
    }
    c.cmpxy(c.a[3], c.a[4]);
    if c.cc(Cc::Lt) {
        return attack_check_rf520_g(c);
    }
    if c.cc(Cc::Ls) {
        return attack_check_rf520_g(c);
    }
    c.b[1] = c.mov(c.b[1]);
    if c.cc(Cc::Ne) {
        return attack_check_rf520_f(c);
    }
    if c.call(super::hit::opp_handler_p, 0xFFAF_F9A0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    let src = c.a[13] + 0x1F0;
    let dst = c.a[0] + 0x360;
    c.mvm(src, dst, 0);
    c.a[5] = c.mov(c.a[6]);
    c.a[6] = c.clr();
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(0x0106_09D0, 1);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Eq) {
        return attack_check_rf520_fa90(c);
    }
    c.a[6] = c.movk(0x1);
    attack_check_rf520_fa90(c);
}

fn attack_check_rf520_fa90(c: &mut Ctx) {
    if c.call(super::hit::opp_blocks, 0xFFAF_FAC0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFAF_FEC0);
    }
    attack_check_rf520_e(c);
}

pub fn attack_check_rf520_e(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[7]);
    c.a[10] = c.sll(c.a[10], 0x10);
    c.a[10] = c.srl(c.a[10], 0x18);
    if c.call(super::hit::damage_player, 0xFFAF_FB30) {
        return;
    }
    c.a[14] = c.mov(c.a[10]);
    if c.call(super::hit::opp_hit_damage_add, 0xFFAF_FB70) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[0] + 0x370, 0);
    c.a[2] = c.movi(0xA6);
    c.a[1] = c.ld(0x0106_1610, 0);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.cmp(c.a[2], c.a[0]);
    if c.cc(Cc::Eq) {
        return attack_check_rf520_fc40(c);
    }
    c.a[2] = c.mov(c.a[2]);
    attack_check_rf520_fc40(c);
}

fn attack_check_rf520_fc40(c: &mut Ctx) {
    c.a[11] = c.sll(c.a[11], 0x10);
    c.a[11] = c.srl(c.a[11], 0x18);
    c.a[11] = c.sll(c.a[11], 0x5);
    c.a[11] = c.add(c.a[11], 0xFFAD_5C40);
    c.a[7] = c.ld(c.a[11], 1);
    if c.call(super::hit::opp_proc_restart, 0xFFAF_FCD0) {
        return;
    }
    attack_check_rf520_f(c);
}

pub fn attack_check_rf520_f(c: &mut Ctx) {
    c.setc(true);
    attack_check_rf520_fd00(c);
}

pub fn attack_check_rf520_g(c: &mut Ctx) {
    c.setc(false);
    attack_check_rf520_fd00(c);
}

fn attack_check_rf520_fd00(c: &mut Ctx) {
    c.mmfm_sp(&[0, 10, 11]);
}

pub fn cpu_jump_at_air_r4570(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_43E0) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if c.cc(Cc::Hi) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    if c.call(super::misc::proc_stack_reset_jmp, 0xFFB2_4490) {
        return;
    }
    if c.call(super::obj::opp_grounded_jmp, 0xFFB2_44B0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return cpu_jump_at_air_r4570_44e0(c);
    }
    cpu_jump_at_air_r4570_b(c);
}

fn cpu_jump_at_air_r4570_44e0(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_44E0, 0xFFAC_B230);  // jump_punch
}

pub fn cpu_jump_at_air_r4570_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB2_4570, 0xFFAC_ADB0);  // jump_kick
}

pub fn cpu_jump_at_air_r4570_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB3_A090);
}

pub fn react_cyrax_bb_lk_rb4c0(c: &mut Ctx) {
    c.a[1] = c.movi(0xA);
    c.st_(c.a[13] + 0x360, 0, c.a[1]);
    c.a[6] = c.movk(0x1);
    if c.call(super::react::kahn_no_override, 0xFFAD_B410) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_B450) {
        return;
    }
    if c.call(super::hit::hit_count_dec, 0xFFAD_B480) {
        return;
    }
    c.a[0] = c.movk(0x8);
    if c.call(super::sound::sound_group_pick, 0xFFAD_B4C0) {
        return;
    }
    react_cyrax_bb_lk_rb4c0_b(c);
}

pub fn react_cyrax_bb_lk_rb4c0_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_0310, 0xFFAD_B4F0) {  // flags_clr_no_throw?
        return;
    }
    if c.call(super::obj::flags_set_4, 0xFFAD_B520) {
        return;
    }
    c.a[1] = c.movi(0x607);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFAD_B5B0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFAD_B5F0) {
        return;
    }
    c.a[11] = c.movi(0x0003_0000);
    c.a[10] = c.movi(0x2000);
    c.a[0] = c.movi(0x50);
    react_cyrax_bb_lk_rb4c0_b660(c);
}

fn react_cyrax_bb_lk_rb4c0_b660(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[0]);
    c.a[11] = c.sub(c.a[11], c.a[10]);
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::obj::set_xvel_back, 0xFFAD_B6D0) {
        return;
    }
    super::pstk_call(c, 0xFFAD_B6D0, 0xFFAD_BA50);  // react_3E_tick
}

fn react_cyrax_bb_lk_rb4c0_b7f0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return react_cyrax_bb_lk_rb4c0_b660(c);
    }
    react_cyrax_bb_lk_rb4c0_b820(c);
}

fn react_cyrax_bb_lk_rb4c0_b820(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFAD_B850) {
        return;
    }
    c.a[10] = c.movi(0x20);
    react_cyrax_bb_lk_rb4c0_b870(c);
}

fn react_cyrax_bb_lk_rb4c0_b870(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_B870, 0xFFAD_BA50);  // react_3E_tick
}

pub fn cyrax_bomb_fly_rf350(c: &mut Ctx) {
    c.a[9] = c.movk(0x1);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_EFA0) {
        return;
    }
    c.a[0] = c.movi(0x8000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x0006_0000);
    c.a[1] = c.movk(0x2);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_F050) {
        return;
    }
    c.a[11] = c.movi(0x11);
    super::pstk_call(c, 0xFFAA_F070, 0xFFAB_4A20);  // projectile_fly
}

fn cyrax_bomb_fly_rf350_f1b0(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::animcmd::obj_copy_pos, 0xFFAA_F210) {
        return;
    }
    c.mmfm_sp(&[8]);
    if c.call(super::obj::obj_flip_x, 0xFFAA_F260) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFE0);
    c.a[1] = c.movi(0x42);
    if c.call(super::obj::obj_nudge, 0xFFAA_F2D0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAA_F320) {
        return;
    }
    super::proj::cyrax_bomb_fly_c(c);
}

pub fn cyrax_bomb_fly_rf350_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[5] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[5], 0xFFAD_BAA0);
    if c.cc(Cc::Eq) {
        return cyrax_bomb_fly_rf350_f1b0(c);
    }
    c.a[0] = c.movi(0x15);
    if c.call(super::misc::char_sound_stub, 0xFFAA_F410) {
        return;
    }
    c.a[9] = c.movk(0x1);
    if c.call(super::obj::char_anim_alt_skip, 0xFFAA_F450) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFAA_F480) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFAA_F490, 0xFF9B_B540);  // anim_play
}

pub fn react_3e_tick_rbad0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_BAA0) {
        return;
    }
    super::react::react_3e_tick_b(c);
}

pub fn react_3e_tick_rbad0_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAD_BAF0);
}

pub fn cyrax_throw_rbb30(c: &mut Ctx) {
    if c.call(super::throw::throw_begin, 0xFFAB_BB30) {
        return;
    }
    cyrax_throw_rbb30_b(c);
}

pub fn cyrax_throw_rbb30_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFAB_BB40, 0xFFAB_EAE0);  // throw_anim
}

pub fn throw_leap(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFAB_BC00) {
        return;
    }
    throw_leap_b(c);
}

pub fn throw_leap_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    if c.call(super::sound::char_sound, 0xFFAB_BC40) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFAB_BC80) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAB_BCE0) {
        return;
    }
    c.a[0] = c.movi(0xFFE8_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x0001_A000);
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    if c.call(super::game::cyrax_throw_carry, 0xFFAB_BDA0) {
        return;
    }
    throw_leap_bda0(c);
}

fn throw_leap_bda0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAB_BDF0) {
        return;
    }
    throw_leap_c(c);
}

pub fn throw_leap_c(c: &mut Ctx) {
    if c.call(super::throw::push_off_3, 0xFFAB_BE20) {
        return;
    }
    if c.call(super::game::cyrax_throw_carry, 0xFFAB_BE40) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(c.a[13] + 0x1E0, 0, c.a[0]);
    if c.cc(Cc::Ne) {
        return throw_leap_bf20(c);
    }
    let src = c.a[13] + 0x1D0;
    let dst = c.a[13] + 0x1E0;
    c.mvm(src, dst, 0);
    c.a[0] = c.ld(c.a[9], 1);
    if c.cc(Cc::Eq) {
        return throw_leap_bf20(c);
    }
    if c.call(super::misc::anim_step_both, 0xFFAB_BF20) {
        return;
    }
    throw_leap_bf20(c);
}

fn throw_leap_bf20(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.ld(c.a[13] + 0x200, 0);
    c.a[0] = c.add(c.a[0], 0x10);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Lt) {
        return throw_leap_bda0(c);
    }
    if c.call(super::throw::push_off_40, 0xFFAB_BFD0) {
        return;
    }
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFAB_C030) {
        return;
    }
    if c.call(super::misc::thud_sound, 0xFFAB_C060) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::game::opp_sound_group, 0xFFAB_C0A0) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFAB_C0D0) {
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFAB_C100) {
        return;
    }
    c.a[7] = c.movi(0xFFAB_C930);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_C150) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::process::process_sleep, 0xFFAB_C1A0) {
        return;
    }
    throw_leap_d(c);
}

pub fn throw_leap_d(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFAB_C1D0) {
        return;
    }
    if c.call(super::obj::set_on_ground, 0xFFAB_C200) {
        return;
    }
    super::pstk_call(c, 0xFFAB_C200, 0xFF82_0420);  // stand_up
}

pub fn throw_leap_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_F5E0);
}

pub fn throw_leap_rbc40(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFAB_BC00) {
        return;
    }
    throw_leap_b(c);
}

pub fn throw_leap_rbc40_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFAB_BC80) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAB_BCE0) {
        return;
    }
    c.a[0] = c.movi(0xFFE8_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x0001_A000);
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    if c.call(super::game::cyrax_throw_carry, 0xFFAB_BDA0) {
        return;
    }
    throw_leap_rbc40_bda0(c);
}

fn throw_leap_rbc40_bda0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAB_BDF0) {
        return;
    }
    throw_leap_c(c);
}

fn throw_leap_rbc40_bf20(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.ld(c.a[13] + 0x200, 0);
    c.a[0] = c.add(c.a[0], 0x10);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Lt) {
        return throw_leap_rbc40_bda0(c);
    }
    if c.call(super::throw::push_off_40, 0xFFAB_BFD0) {
        return;
    }
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFAB_C030) {
        return;
    }
    if c.call(super::misc::thud_sound, 0xFFAB_C060) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::game::opp_sound_group, 0xFFAB_C0A0) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFAB_C0D0) {
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFAB_C100) {
        return;
    }
    c.a[7] = c.movi(0xFFAB_C930);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_C150) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::process::process_sleep, 0xFFAB_C1A0) {
        return;
    }
    throw_leap_d(c);
}

pub fn throw_leap_rbf20(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFAB_BC00) {
        return;
    }
    throw_leap_b(c);
}

fn throw_leap_rbf20_bda0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAB_BDF0) {
        return;
    }
    throw_leap_c(c);
}

pub fn throw_leap_rbf20_b(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.ld(c.a[13] + 0x200, 0);
    c.a[0] = c.add(c.a[0], 0x10);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Lt) {
        return throw_leap_rbf20_bda0(c);
    }
    if c.call(super::throw::push_off_40, 0xFFAB_BFD0) {
        return;
    }
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFAB_C030) {
        return;
    }
    if c.call(super::misc::thud_sound, 0xFFAB_C060) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::game::opp_sound_group, 0xFFAB_C0A0) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFAB_C0D0) {
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFAB_C100) {
        return;
    }
    c.a[7] = c.movi(0xFFAB_C930);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_C150) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::process::process_sleep, 0xFFAB_C1A0) {
        return;
    }
    throw_leap_d(c);
}

pub fn throw_leap_rc060(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFAB_BC00) {
        return;
    }
    throw_leap_b(c);
}

fn throw_leap_rc060_bda0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAB_BDF0) {
        return;
    }
    throw_leap_c(c);
}

pub fn throw_leap_rc060_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::game::opp_sound_group, 0xFFAB_C0A0) {
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFAB_C0D0) {
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFAB_C100) {
        return;
    }
    c.a[7] = c.movi(0xFFAB_C930);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_C150) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::process::process_sleep, 0xFFAB_C1A0) {
        return;
    }
    throw_leap_d(c);
}

pub fn throw_leap_rc0a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFAB_BC00) {
        return;
    }
    throw_leap_b(c);
}

fn throw_leap_rc0a0_bda0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAB_BDF0) {
        return;
    }
    throw_leap_c(c);
}

pub fn throw_leap_rc0a0_b(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFAB_C0D0) {
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFAB_C100) {
        return;
    }
    c.a[7] = c.movi(0xFFAB_C930);
    if c.call(super::throw::opp_set_entry_a11, 0xFFAB_C150) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::process::process_sleep, 0xFFAB_C1A0) {
        return;
    }
    throw_leap_d(c);
}

pub fn throw_leap_land_rca20(c: &mut Ctx) {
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
    throw_leap_land_rca20_b(c);
}

pub fn throw_leap_land_rca20_b(c: &mut Ctx) {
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

pub fn throw_leap_land_rca50(c: &mut Ctx) {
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
    throw_leap_land_rca50_b(c);
}

pub fn throw_leap_land_rca50_b(c: &mut Ctx) {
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

pub fn grab_wait_release_rf5e0(c: &mut Ctx) {
    if c.call(super::fighter::dark_flash_38, 0xFFAB_F500) {
        return;
    }
    grab_wait_release_rf5e0_f500(c);
}

fn grab_wait_release_rf5e0_f500(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAB_F550) {
        return;
    }
    super::fighter::grab_wait_release_tick(c);
}

pub fn grab_wait_release_rf5e0_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}

pub fn react_high_kick_rcbe0(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::react::blood_effect, 0xFFAD_CBA0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_CBE0) {
        return;
    }
    react_high_kick_rcbe0_b(c);
}

pub fn react_high_kick_rcbe0_b(c: &mut Ctx) {
    if c.call(super::react::pick_random_inline2, 0xFFAD_CC10) {
        return;
    }
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_CC80) {
        return;
    }
    c.a[0] = c.movi(0x0004_8000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_CCE0) {
        return;
    }
    c.a[9] = c.movi(0x1C);
    if c.call(super::obj::char_anim, 0xFFAD_CD30) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAD_CD60) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_CDB0) {
        return;
    }
    super::react::react_high_kick_b(c);
}

fn react_high_kick_rcbe0_ce40(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_CE90) {
        return;
    }
    super::react::react_high_kick_d(c);
}

pub fn react_high_kick_rcc10(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if c.call(super::react::blood_effect, 0xFFAD_CBA0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_CBE0) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAD_CC10) {
        return;
    }
    react_high_kick_rcc10_b(c);
}

pub fn react_high_kick_rcc10_b(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAD_CC80) {
        return;
    }
    c.a[0] = c.movi(0x0004_8000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_CCE0) {
        return;
    }
    c.a[9] = c.movi(0x1C);
    if c.call(super::obj::char_anim, 0xFFAD_CD30) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAD_CD60) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_CDB0) {
        return;
    }
    super::react::react_high_kick_b(c);
}

fn react_high_kick_rcc10_ce40(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_CE90) {
        return;
    }
    super::react::react_high_kick_d(c);
}
