//! Operator test menus: adjustments, audits, bookkeeping, volume, utilities, initials entry.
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
    f!(0xFFB6_59A0, enter_initials_test),
    f!(0xFFB7_DBD0, menu_cursor_proc),
    f!(0xFFB7_4050, volume_adjust),
    f!(0xFFB7_44E0, volume_adjust_b),
    f!(0xFFB7_4580, volume_adjust_c),
    f!(0xFFB7_4620, volume_adjust_d),
    f!(0xFFB6_7E90, grid_cursor_loop),
    f!(0xFFB6_7FF0, grid_cursor_loop_b),
    f!(0xFFB7_FE50, menu_input),
    f!(0xFFBB_8C10, adj_item_select),
    f!(0xFFBB_8CB0, adj_item_select_b),
    f!(0xFFBB_8D60, adj_item_select_c),
    f!(0xFFBB_8E00, adj_item_select_d),
    f!(0xFFBB_8E50, adj_item_select_e),
    f!(0xFFBB_8EA0, adj_item_select_f),
    f!(0xFFBB_8F10, adj_item_select_g),
    f!(0xFFBB_9530, adj_item_select_h),
    f!(0xFFBB_B830, adj_difficulty_draw),
    f!(0xFFBB_BB10, adj_difficulty_draw_b),
    f!(0xFFBB_BC90, adj_difficulty_draw_c),
    f!(0xFFBB_BD80, adj_difficulty_draw_d),
    f!(0xFFBB_BE60, adj_difficulty_draw_e),
    f!(0xFFB7_8A50, test_audits_menu),
    f!(0xFFB7_8B40, test_audits_menu_b),
    f!(0xFFB7_8B70, test_audits_menu_c),
    f!(0xFFB7_8BE0, test_audits_menu_d),
    f!(0xFFB7_8CA0, test_audits_menu_e),
    f!(0xFFB7_8DD0, test_audits_menu_f),
    f!(0xFFB7_8E70, test_audits_menu_g),
    f!(0xFFB7_8F30, test_audits_menu_h),
    f!(0xFFB7_9090, test_audits_menu_i),
    f!(0xFFB7_9130, test_audits_menu_j),
    f!(0xFFB7_91F0, test_audits_menu_k),
    f!(0xFFB7_93B0, test_audits_menu_l),
    f!(0xFFB7_9450, test_audits_menu_m),
    f!(0xFFB7_9510, test_audits_menu_n),
    f!(0xFFB7_4CA0, volume_send),
    f!(0xFFB7_4ED0, volume_send_b),
    f!(0xFFB7_5030, volume_send_c),
    f!(0xFFB7_5130, volume_send_d),
    f!(0xFFB7_51A0, volume_send_e),
    f!(0xFFB7_5210, volume_send_f),
    f!(0xFFB7_5280, volume_send_g),
    f!(0xFFB7_52D0, volume_send_h),
    f!(0xFFB7_5370, volume_send_i),
    f!(0xFFB7_53A0, volume_send_j),
    f!(0xFFB7_C7D0, menu_run),
    f!(0xFFB7_CAD0, menu_run_b),
    f!(0xFFB7_CB40, menu_run_c),
    f!(0xFFB7_CD30, menu_run_d),
    f!(0xFFBB_D120, adj_text_centred_proc),
    f!(0xFFBB_D460, adj_text_centred_proc_b),
    f!(0xFFBB_D9F0, adj_text_centred_proc_c),
    f!(0xFFBB_C6F0, coin_adj_set),
    f!(0xFFB8_2130, menu_text_proc),
    f!(0xFFB8_2660, menu_text_proc_b),
    f!(0xFFB8_0960, menu_item_select),
    f!(0xFFB8_0F00, menu_item_select_b),
    f!(0xFFB8_0FE0, menu_item_select_c),
    f!(0xFFB6_7670, initials_take_letter),
    f!(0xFFB6_77E0, initials_take_letter_b),
    f!(0xFFB6_7B60, initials_take_letter_c),
    f!(0xFFB6_7C30, initials_take_letter_d),
    f!(0xFFBB_A9C0, adj_custom_mult_draw),
    f!(0xFFBB_AAC0, adj_custom_mult_draw_b),
    f!(0xFFBB_ABB0, adj_custom_mult_draw_c),
    f!(0xFFBB_AC80, adj_custom_mult_draw_d),
    f!(0xFFBB_AD50, adj_custom_mult_draw_e),
    f!(0xFFBB_AE20, adj_custom_mult_draw_f),
    f!(0xFFBB_AEF0, adj_custom_mult_draw_g),
    f!(0xFFB7_81C0, bookkeeping_menu),
    f!(0xFFB7_82B0, bookkeeping_menu_b),
    f!(0xFFB7_8350, bookkeeping_menu_c),
    f!(0xFFB7_8410, bookkeeping_menu_d),
    f!(0xFFB7_8530, bookkeeping_menu_e),
    f!(0xFFB7_86B0, bookkeeping_menu_f),
    f!(0xFFB7_87B0, bookkeeping_menu_g),
    f!(0xFFB7_88E0, bookkeeping_menu_h),
    f!(0xFFB7_EAB0, menu_item_enter),
    f!(0xFFB7_EC90, menu_item_enter_b),
    f!(0xFFB7_ED50, menu_item_enter_c),
    f!(0xFFB7_EE20, menu_item_enter_d),
    f!(0xFFB7_EF30, menu_item_enter_e),
    f!(0xFFB7_EF80, menu_item_enter_f),
    f!(0xFFBB_AF20, adj_coin_draw),
    f!(0xFFBB_B050, adj_coin_draw_b),
    f!(0xFFBB_B1D0, adj_coin_draw_c),
    f!(0xFFBB_B2B0, adj_coin_draw_d),
    f!(0xFFBB_B390, adj_coin_draw_e),
    f!(0xFFBB_B470, adj_coin_draw_f),
    f!(0xFFB6_7100, initials_cursor_proc),
    f!(0xFFB6_7360, initials_cursor_proc_b),
    f!(0xFFB6_73D0, initials_cursor_proc_c),
    f!(0xFFB6_7430, initials_cursor_proc_d),
    f!(0xFFB6_74A0, initials_cursor_proc_e),
    f!(0xFFB6_75A0, initials_cursor_proc_f),
    f!(0xFFB6_8830, initials_box),
    f!(0xFFB8_1920, rect_outline),
    f!(0xFFBB_8770, test_adjust_menu),
    f!(0xFFBB_87F0, test_adjust_menu_b),
    f!(0xFFBB_89A0, test_adjust_menu_c),
    f!(0xFFBB_8A30, test_adjust_menu_d),
    f!(0xFFBB_8B00, test_adjust_menu_e),
    f!(0xFFB7_18B0, test_button),
    f!(0xFFB7_1B40, test_button_b),
    f!(0xFFB7_1BF0, test_button_c),
    f!(0xFFB7_1C40, test_button_d),
    f!(0xFFB7_1EC0, test_button_e),
    f!(0xFFB7_1F90, test_button_f),
    f!(0xFFB7_2070, test_button_g),
    f!(0xFFB7_2140, test_button_h),
    f!(0xFFB7_9570, menu_layout),
    f!(0xFFB7_9870, menu_layout_b),
    f!(0xFFB7_7480, adj_1f_21_push),
    f!(0xFFB7_7700, adj_1f_21_push_b),
    f!(0xFFB6_1330, fatal_lockup),
    f!(0xFFB6_1380, fatal_lockup_b),
    f!(0xFFB7_6FF0, factory_restore),
    f!(0xFFB7_71C0, factory_restore_b),
    f!(0xFFB7_7230, factory_restore_c),
    f!(0xFFB7_FA20, menu_input_2),
    f!(0xFFB7_7950, factory_settings_yes),
    f!(0xFFB7_7C80, factory_settings_yes_b),
    f!(0xFFB7_7CB0, factory_settings_yes_c),
    f!(0xFFB7_7DC0, factory_settings_yes_d),
    f!(0xFFB8_2800, menu_screen),
    f!(0xFFB8_2970, menu_screen_b),
    f!(0xFFB8_2A10, menu_screen_c),
    f!(0xFFB8_2AD0, menu_screen_d),
    f!(0xFFB7_F520, menu_item_box_draw),
    f!(0xFFB7_9AA0, menu_layout_item),
    f!(0xFFB7_9C30, menu_layout_item_b),
    f!(0xFFB7_9DE0, menu_layout_item_c),
    f!(0xFFB7_67C0, sound_test_menu),
    f!(0xFFB7_6820, sound_test_menu_b),
    f!(0xFFB7_6910, sound_test_menu_c),
    f!(0xFFB7_6CD0, sound_test_menu_d),
    f!(0xFFBB_98E0, adj_value_up),
    f!(0xFFBB_9990, adj_value_up_b),
    f!(0xFFB6_B010, streak_entry_write),
    f!(0xFFB7_EFB0, menu_cursor_place),
    f!(0xFFBB_B550, adj_number_print),
    f!(0xFFBB_B700, adj_number_print_b),
    f!(0xFFBB_B7E0, adj_number_print_c),
    f!(0xFFB9_1220, cmos_factory_reset),
    f!(0xFFB7_C1B0, test_inputs_latch),
    f!(0xFFB7_C320, test_inputs_latch_b),
    f!(0xFFB7_C4F0, test_inputs_latch_c),
    f!(0xFFBB_CE60, adj_text_centred),
    f!(0xFFBB_D020, adj_text_centred_b),
    f!(0xFFBB_D070, adj_text_centred_c),
    f!(0xFFBB_DDE0, adj_draw_scale),
    f!(0xFFBB_E090, adj_draw_scale_b),
    f!(0xFFB6_A940, streak_insert),
    f!(0xFFBB_E470, adj_value_clamp),
    f!(0xFFBB_E760, adj_digits),
    f!(0xFFBB_E7B0, adj_digits_b),
    f!(0xFFB6_B300, streak_table_defaults),
    f!(0xFFB7_6D00, sound_list_test),
    f!(0xFFB7_6ED0, sound_list_test_b),
    f!(0xFFB7_F1D0, menu_item_draw),
    f!(0xFFB7_F2A0, menu_item_draw_b),
    f!(0xFFB7_F2D0, menu_item_draw_c),
    f!(0xFFB7_F3C0, menu_item_draw_d),
    f!(0xFFBB_A720, adj_help_text),
    f!(0xFFBB_A8F0, adj_help_text_b),
    f!(0xFFBB_A990, adj_help_text_c),
    f!(0xFFBB_E190, adj_value_text),
    f!(0xFFBB_E350, adj_value_text_b),
    f!(0xFFB8_53F0, ejb_credits),
    f!(0xFFB8_54A0, ejb_credits_b),
    f!(0xFFB8_5560, ejb_credits_c),
    f!(0xFFB8_55D0, ejb_credits_d),
    f!(0xFFB8_5640, ejb_credits_e),
    f!(0xFFBB_A3A0, adj_help_proc),
    f!(0xFFBB_A410, adj_help_proc_b),
    f!(0xFFBB_A4E0, adj_help_proc_c),
    f!(0xFFBB_A5B0, adj_help_proc_d),
    f!(0xFFB7_CEC0, menu_title),
    f!(0xFFB7_CFE0, menu_title_b),
    f!(0xFFB7_D050, menu_title_c),
    f!(0xFFB6_AB60, streak_shift_down),
    f!(0xFFB7_D270, menu_item_box_text),
    f!(0xFFB7_D360, menu_item_box_text_b),
    f!(0xFFB7_D400, menu_item_box_text_c),
    f!(0xFFB8_4FD0, ejb_enable_hiddens),
    f!(0xFFB8_5000, ejb_enable_hiddens_b),
    f!(0xFFB8_14C0, menu_box_wh),
    f!(0xFFB8_1DD0, menu_item_text_proc),
    f!(0xFFB8_2E80, menu_frame),
    f!(0xFFB9_E4C0, text_char_xstep),
    f!(0xFFB9_E590, text_char_xstep_b),
    f!(0xFFB7_A3B0, audit_value_print),
    f!(0xFFB7_A560, audit_value_print_b),
    f!(0xFFBB_9FB0, adj_value_area),
    f!(0xFFB7_1510, text_block_next),
    f!(0xFFB7_15E0, text_block_next_b),
    f!(0xFFB7_63C0, color_bars_test),
    f!(0xFFB7_6500, color_bars_test_b),
    f!(0xFFB6_7C60, initials_wait_release),
    f!(0xFFB6_7CD0, initials_wait_release_b),
    f!(0xFFB7_8020, unref_octopus_bookkeeping),
    f!(0xFFB7_80F0, unref_octopus_bookkeeping_b),
    f!(0xFFB7_8190, unref_octopus_bookkeeping_c),
    f!(0xFFB7_B760, coin_book_lines),
    f!(0xFFB7_54E0, volume_adjust_sounds),
    f!(0xFFB7_55C0, volume_adjust_sounds_b),
    f!(0xFFB7_5690, volume_adjust_sounds_c),
    f!(0xFFB8_2BA0, menu_screen_ret),
    f!(0xFFB8_2C40, menu_screen_ret_b),
    f!(0xFFB8_2CB0, menu_screen_ret_c),
    f!(0xFFB8_2CF0, menu_screen_ret_d),
    f!(0xFFB8_11E0, menu_cursor_box),
    f!(0xFFB7_6220, crosshatch_test),
    f!(0xFFB7_6330, crosshatch_test_b),
    f!(0xFFB7_A5F0, audit_sum_2a_20_21),
    f!(0xFFBB_C440, adj_status_line),
    f!(0xFFBB_DB60, adj_value_print_bcd),
    f!(0xFFBB_DBB0, adj_value_print_bcd_b),
    f!(0xFFBB_DC70, adj_value_print_bcd_c),
    f!(0xFFB7_3E40, inline_args3),
    f!(0xFFB7_3E90, inline_args3_b),
    f!(0xFFB7_F3F0, menu_item_undraw),
    f!(0xFFB7_F4F0, menu_item_undraw_b),
    f!(0xFFB7_F880, menu_item_text),
    f!(0xFFB8_13B0, menu_box_xy),
    f!(0xFFB8_1F40, menu_rect_clear),
    f!(0xFFB6_68F0, initials_letter),
    f!(0xFFB6_6A20, initials_letter_b),
    f!(0xFFB7_9F10, audit_line_print),
    f!(0xFFB7_9FE0, audit_line_print_b),
    f!(0xFFBB_A5E0, adj_help_box),
    f!(0xFFBB_9610, adj_custom_mark),
    f!(0xFFB8_2D60, menu_footer_text),
    f!(0xFFB8_2E50, menu_footer_text_b),
    f!(0xFF81_AC30, volume_buttons),
    f!(0xFF81_ADA0, volume_buttons_b),
    f!(0xFFB6_A600, streak_table_clear),
    f!(0xFFB6_B930, streak_sum_update),
    f!(0xFFB9_A070, text_print_2),
    f!(0xFFB9_A110, text_print_2_b),
    f!(0xFFB7_2E60, test_mode_enter),
    f!(0xFFB7_C530, dip_check_nop),
    f!(0xFFB7_D090, menu_title_text),
    f!(0xFFB7_D190, menu_title_text_b),
    f!(0xFFB7_9E10, audit_line_draw),
    f!(0xFFB7_9EE0, audit_line_draw_b),
    f!(0xFFBB_A190, adj_text_area_clear),
    f!(0xFFB7_0AA0, hex_to_str),
    f!(0xFFB9_83A0, coin_cmos_checksum_spoil),
    f!(0xFFB7_5F60, dip_switch_test),
    f!(0xFF96_A870, clear_rect_queue),
    f!(0xFF96_A8A0, clear_rect_queue_b),
    f!(0xFFB8_08A0, menu_item_entry),
    f!(0xFFB8_1120, menu_item_ptr),
    f!(0xFFB6_07F0, ejb_menu_enter),
    f!(0xFFBB_9820, adj_value_down),
    f!(0xFFBB_9BD0, adj_side_effects),
    f!(0xFFB7_53D0, volume_blink),
    f!(0xFFB7_5440, volume_blink_b),
    f!(0xFFB7_54B0, volume_blink_c),
    f!(0xFFB7_7F00, custom_msg_off),
    f!(0xFFB7_D440, menu_cursor_box_2),
    f!(0xFFB8_07D0, menu_item_xy),
    f!(0xFFB8_2750, text_center_x),
    f!(0xFFB7_6720, menu_count_extra),
    f!(0xFFB6_06C0, ejb_code_last),
    f!(0xFFB6_7DD0, initials_rubout),
    f!(0xFFB6_8770, initials_box_sound),
    f!(0xFFB9_7E20, coin_total_add),
    f!(0xFFB7_9950, menu_layout_next_y),
    f!(0xFFBB_E3A0, adj_value_shown),
    f!(0xFFBB_B4A0, adj_num_str),
    f!(0xFFBB_E0C0, adj_draw_value),
    f!(0xFFB9_07D0, cmos_stats_clear_all),
    f!(0xFF81_DCF0, video_control_init),
    f!(0xFFB7_D530, menu_box_mid),
    f!(0xFFB8_1310, menu_box_get),
    f!(0xFFB7_C060, blue_screen),
    f!(0xFF9C_0D80, attract_mute),
    f!(0xFFB8_4A40, ejb_fatality_demo),
    f!(0xFFB8_4AF0, ejb_fatality_demo_b),
    f!(0xFFB7_A220, audit_line_y),
    f!(0xFFBB_9540, adj_item_redraw),
    f!(0xFFBB_95B0, adj_item_redraw_b),
    f!(0xFFBB_9D40, adj_value_bin),
    f!(0xFFBB_9E70, adj_value_bcd),
    f!(0xFFB6_C0E0, streak_byte_put_a1),
    f!(0xFFB6_C100, streak_byte_put_a1_b),
    f!(0xFFB7_2DA0, test_mode_start),
    f!(0xFFB7_D1C0, menu_title_box),
    f!(0xFFB7_D5B0, menu_text_at_box),
    f!(0xFFB7_F9A0, menu_text_args),
    f!(0xFFB8_0740, menu_input_latch),
    f!(0xFFB8_1C90, fill_rect_xy),
    f!(0xFFB8_1D20, menu_box),
    f!(0xFFB7_6590, sound_board_menu),
    f!(0xFFB6_0750, ejb_proc_claim),
    f!(0xFFB6_6A50, initials_prompt),
    f!(0xFFB8_5350, ejb_enter_initials),
    f!(0xFFB8_53C0, ejb_enter_initials_b),
    f!(0xFFB7_9A10, audit_mark_clear),
    f!(0xFFB7_A160, audit_line_style),
    f!(0xFFB7_A2B0, audit_line_x),
    f!(0xFFB7_A330, audit_line_x2),
    f!(0xFFBB_C5D0, adj_get_15),
    f!(0xFFBB_E990, adj_box_202),
    f!(0xFFB7_B960, adj_free_play_15),
    f!(0xFFB7_BC10, bookkeeping_clear_yes),
    f!(0xFFB7_BD70, audits_clear_yes),
    f!(0xFFB7_7E50, audits_clear_all),
    f!(0xFFB8_4F60, ejb_error_test),
    f!(0xFFB8_51B0, adj_set_keep),
    f!(0xFFBB_A310, adj_help_spawn),
    f!(0xFFBB_C670, dip_test_mode),
    f!(0xFFBB_DA20, menu_centre_x),
    f!(0xFFBB_DD60, adj_draw_bcd),
    f!(0xFFDD_C5A0, custom_mult_menu),
    f!(0xFFDD_C4F0, custom_pricing_menu),
    f!(0xFFB7_B8B0, coin_book_add),
    f!(0xFFB7_BA30, menu_coins_reset),
    f!(0xFFB7_BB50, audits_clear_menu),
    f!(0xFFB7_BCB0, audits_clear_menu_2),
    f!(0xFFB7_BE10, reset_high_scores),
    f!(0xFFB9_2070, cmos_write_long_40),
    f!(0xFFB6_C020, streak_byte_put_a5),
    f!(0xFFB6_C050, streak_byte_put_a4),
    f!(0xFFB6_C080, streak_byte_put_a3),
    f!(0xFFB6_C0B0, streak_byte_put_a2),
    f!(0xFFB6_C150, streak_byte_put),
    f!(0xFFB5_A470, sound_reset_send),
    f!(0xFFB8_1090, menu_area_clear),
    f!(0xFFB6_70B0, initials_side_regs),
    f!(0xFFB7_A590, audit_sum_line),
    f!(0xFFB6_C7C0, text_draw_30002),
    f!(0xFFBB_E670, adj_digits_a2),
    f!(0xFFBB_E6C0, adj_digits_9a),
    f!(0xFFBB_E710, adj_digits_b8),
    f!(0xFFB7_B910, coin_book_free_one),
    f!(0xFFB7_BAF0, coins_clear_yes),
    f!(0xFFB7_BED0, high_scores_reset_yes),
    f!(0xFF9B_1F70, display_reset_hud),
    f!(0xFFB7_E9C0, menu_sound_move),
    f!(0xFFB7_5DE0, test_diagnostics),
    f!(0xFF96_A840, fill_rect_queue),
    f!(0xFFB7_CE80, menu_title_xy),
    f!(0xFFB7_EA60, menu_sound_enter),
    f!(0xFFB7_BF60, monitor_patterns),
    f!(0xFFB7_BFC0, red_screen),
    f!(0xFFB7_C010, green_screen),
    f!(0xFFB8_5750, unref_ejb_endings_menu),
    f!(0xFFB7_A9D0, audit_stat_45_line),
    f!(0xFFB7_AA00, audit_stat_24_line),
    f!(0xFFBB_DA80, adj_item_draw),
    f!(0xFFBB_DB30, adj_item_draw_b),
    f!(0xFFB7_6F90, test_utilities),
    f!(0xFFB7_BF20, streak_defaults_call),
    f!(0xFFB7_7440, defaults_restore),
    f!(0xFFB7_60E0, cpu_board_test),
    f!(0xFFB7_14F0, text_block_skip8),
    f!(0xFFB7_6110, burn_in_test),
];

/// enter_initials with a random score (1062190 = 1)
pub fn enter_initials_test(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2190, 0, c.a[0]);
    if c.call(super::sound::sound_send_clear, 0xFFB6_5A10) {
        return;
    }
    if c.call(super::cmos::cmos_page_c0, 0xFFB6_5A30) {
        return;
    }
    c.a[7] = c.movi(0x0140_C000);
    if c.call(super::attract::streak_entry_read, 0xFFB6_5A80) {
        return;
    }
    if c.call(super::cmos::cmos_page_0_ret, 0xFFB6_5AA0) {
        return;
    }
    c.a[0] = c.movk(0xA);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB6_5AE0) {  // random
        return;
    }
    c.a[3] = c.add(c.a[3], c.a[0]);
    c.st_(0x0106_22F0, 0, c.a[3]);
    c.a[0] = c.movi(0x3E8);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB6_5B70) {  // random
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[5] = c.movi(0x3E8);
    c.a[1] = c.mpys(c.a[5], c.a[1]) as u32;
    c.a[4] = c.add(c.a[4], c.a[1]);
    c.st_(c.a[13] + 0x190, 1, c.a[4]);
    c.st_(c.a[13] + 0x1B0, 1, c.a[3]);
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x210, 0, c.a[0]);
    super::jump_ptr(c, 0xFFB6_5C30);  // enter_initials
}

/// process AC1h (diag_menu_pick): menu box (FFB811E0), menu_items_draw, menu_loop
pub fn menu_cursor_proc(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_11E0, 0xFFB7_DBF0) {  // menu_cursor_box
        return;
    }
    super::pstk_call(c, 0xFFB7_DBF0, 0xFFB7_FA20);  // menu_input_2
}

/// the "VOLUME ADJUST" screen ("USE JOYSTICKS OR VOLUME BUTTONS TO ADJUST VOLUME", MAX / MIN)
pub fn volume_adjust(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_2F90, 0xFFB7_4080) {  // diag_screen_init
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB7_40B0) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFB7_54E0);
    if c.call(super::process::process_create, 0xFFB7_4130) {
        return;
    }
    c.a[0] = c.movi(0xFF96_29E0);
    c.st_(0x0105_D830, 1, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0105_D810, 0, c.a[0]);
    c.st_(0x0106_2100, 0, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2160, 0, c.a[0]);
    c.a[0] = c.movi(0x18C6);
    c.st_(0x0105_D7E0, 0, c.a[0]);
    c.a[0] = c.movi(0xFFDD_6A90);
    if c.call(super::palette::palette_get, 0xFFB7_42F0) {
        return;
    }
    c.a[5] = c.movi(0xFFB7_5C60);
    volume_adjust_4320(c);
}

fn volume_adjust_4320(c: &mut Ctx) {
    loop {
        let a = c.a[5];
        c.a[5] = c.a[5].wrapping_add(c.fsize(1));
        c.a[3] = c.ld(a, 1);
        if c.cc(Cc::Eq) {
            return volume_adjust_4440(c);
        }
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[5]);
        c.a[0] = c.movi(0xC0C);
        if c.call(super::create::box_obj_create, 0xFFB7_43A0) {
            return;
        }
        c.mmfm_sp(&[5]);
        let a = c.a[5];
        c.a[5] = c.a[5].wrapping_add(c.fsize(1));
        c.a[4] = c.ld(a, 1);
        if c.call(super::obj::obj_set_xy, 0xFFB7_4400) {
            return;
        }
        if c.call(super::objlist::obj_insert_a8, 0xFFB7_4430) {
            return;
        }
        continue;
    }
}

fn volume_adjust_4440(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB7_5720);
    super::pstk_call(c, 0xFFB7_4470, 0xFFB7_1690);  // text_block_print
}

pub fn volume_adjust_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB7_5850);
    super::pstk_call(c, 0xFFB7_4510, 0xFFB7_1690);  // text_block_print
}

pub fn volume_adjust_c(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB7_5AA0);
    super::pstk_call(c, 0xFFB7_45B0, 0xFFB7_1690);  // text_block_print
}

pub fn volume_adjust_d(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB7_5B80);
    super::pstk_call(c, 0xFFB7_4650, 0xFFB7_1690);  // text_block_print
}

/// moves a box over a grid of cells with A13's stick (+2D0h port) until a button of +310h:
pub fn grid_cursor_loop(c: &mut Ctx) {
    c.st_(c.a[13] + 0x250, 1, c.a[0]);
    c.st_(c.a[13] + 0x1B0, 0, c.a[2]);
    c.st_(c.a[13] + 0x100, 1, c.a[3]);
    c.st_(c.a[13] + 0x250, 0, c.a[4]);
    c.st_(c.a[13] + 0x230, 0, c.a[5]);
    c.st_(c.a[13] + 0x2B0, 1, c.a[6]);
    grid_cursor_loop_7f50(c);
}

fn grid_cursor_loop_7f50(c: &mut Ctx) {
    c.a[8] = c.clr();
    c.a[10] = c.clr();
    grid_cursor_loop_7f70(c);
}

fn grid_cursor_loop_7f70(c: &mut Ctx) {
    c.a[4] = c.clr();
    if super::call_ptr(c, 0xFFB6_8830, 0xFFB6_7FA0) {  // initials_box
        return;
    }
    grid_cursor_loop_7fa0(c);
}

fn grid_cursor_loop_7fa0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB6_7FF0) {
        return;
    }
    grid_cursor_loop_b(c);
}

pub fn grid_cursor_loop_b(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.cc(Cc::Eq) {
        return grid_cursor_loop_8020(c);
    }
    c.a[10] = c.sub(c.a[10], 0x1);
    grid_cursor_loop_8020(c);
}

fn grid_cursor_loop_8020(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[8]);
    if c.cc(Cc::Eq) {
        return grid_cursor_loop_8050(c);
    }
    c.a[8] = c.sub(c.a[8], 0x1);
    grid_cursor_loop_8050(c);
}

fn grid_cursor_loop_8050(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[1] = c.ld(c.a[13] + 0x310, 1);
    c.a[0] = c.and(c.a[0], c.a[1]);
    if c.cc(Cc::Ne) {
        return grid_cursor_loop_86d0(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[0] = c.ld(c.a[0], 0);
    c.a[0] = c.not(c.a[0]);
    c.a[0] = c.and(c.a[0], 0xF);
    if c.cc(Cc::Eq) {
        return grid_cursor_loop_7f50(c);
    }
    c.a[8] = c.mov(c.a[8]);
    if c.cc(Cc::Ne) {
        return grid_cursor_loop_7fa0(c);
    }
    c.a[8] = c.movk(0x8);
    c.a[7] = c.ld(c.a[13] + 0x2B0, 1);
    c.btst(c.a[0], 0x0);
    if c.cc(Cc::Eq) {
        return grid_cursor_loop_82c0(c);
    }
    c.a[6] = c.mov(c.a[7]);
    c.a[6] = c.ld(c.a[6], 1);
    c.a[3] = c.mov(c.a[11]);
    c.a[3] = c.add(c.a[3], 0x1);
    c.a[3] = c.neg(c.a[3]);
    c.a[6] = c.srl(c.a[6], c.a[3].wrapping_neg() & 31);
    if c.cc(Cc::Lo) {
        return grid_cursor_loop_82c0(c);
    }
    if super::call_ptr(c, 0xFFB6_8770, 0xFFB6_8250) {  // initials_box_sound
        return;
    }
    c.a[3] = c.ld(c.a[13] + 0x110, 0);
    c.a[11] = c.sub(c.a[11], c.a[3]);
    c.a[2] = c.ld(c.a[13] + 0x250, 0);
    c.a[2] = c.sll(c.a[2], 0x10);
    c.a[9] = c.subxy(c.a[9], c.a[2]);
    grid_cursor_loop_82c0(c);
}

fn grid_cursor_loop_82c0(c: &mut Ctx) {
    c.btst(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return grid_cursor_loop_8430(c);
    }
    c.cmp(c.a[11], 0x1F);
    if c.cc(Cc::Eq) {
        return grid_cursor_loop_8430(c);
    }
    c.a[6] = c.mov(c.a[7]);
    c.a[6] = c.add(c.a[6], 0x20);
    c.a[6] = c.ld(c.a[6], 1);
    c.a[3] = c.mov(c.a[11]);
    c.a[3] = c.add(c.a[3], 0x1);
    c.a[3] = c.neg(c.a[3]);
    c.a[6] = c.srl(c.a[6], c.a[3].wrapping_neg() & 31);
    if c.cc(Cc::Lo) {
        return grid_cursor_loop_8430(c);
    }
    if super::call_ptr(c, 0xFFB6_8770, 0xFFB6_83C0) {  // initials_box_sound
        return;
    }
    c.a[3] = c.ld(c.a[13] + 0x110, 0);
    c.a[11] = c.add(c.a[11], c.a[3]);
    c.a[2] = c.ld(c.a[13] + 0x250, 0);
    c.a[2] = c.sll(c.a[2], 0x10);
    c.a[9] = c.addxy(c.a[9], c.a[2]);
    grid_cursor_loop_8430(c);
}

fn grid_cursor_loop_8430(c: &mut Ctx) {
    c.btst(c.a[0], 0x2);
    if c.cc(Cc::Eq) {
        return grid_cursor_loop_8560(c);
    }
    c.a[6] = c.mov(c.a[7]);
    c.a[6] = c.add(c.a[6], 0x40);
    c.a[6] = c.ld(c.a[6], 1);
    c.a[3] = c.mov(c.a[11]);
    c.a[3] = c.add(c.a[3], 0x1);
    c.a[3] = c.neg(c.a[3]);
    c.a[6] = c.srl(c.a[6], c.a[3].wrapping_neg() & 31);
    if c.cc(Cc::Lo) {
        return grid_cursor_loop_8560(c);
    }
    if super::call_ptr(c, 0xFFB6_8770, 0xFFB6_8500) {  // initials_box_sound
        return;
    }
    c.a[3] = c.ld(c.a[13] + 0x100, 0);
    c.a[11] = c.sub(c.a[11], c.a[3]);
    c.a[2] = c.ld(c.a[13] + 0x230, 0);
    c.a[9] = c.subxy(c.a[9], c.a[2]);
    grid_cursor_loop_8560(c);
}

fn grid_cursor_loop_8560(c: &mut Ctx) {
    c.btst(c.a[0], 0x3);
    if c.cc(Cc::Eq) {
        return grid_cursor_loop_7f70(c);
    }
    c.cmp(c.a[11], 0x1F);
    if c.cc(Cc::Eq) {
        return grid_cursor_loop_7f70(c);
    }
    c.a[6] = c.mov(c.a[7]);
    c.a[6] = c.add(c.a[6], 0x60);
    c.a[6] = c.ld(c.a[6], 1);
    c.a[3] = c.mov(c.a[11]);
    c.a[3] = c.add(c.a[3], 0x1);
    c.a[3] = c.neg(c.a[3]);
    c.a[6] = c.srl(c.a[6], c.a[3].wrapping_neg() & 31);
    if c.cc(Cc::Lo) {
        return grid_cursor_loop_7f70(c);
    }
    if super::call_ptr(c, 0xFFB6_8770, 0xFFB6_8660) {  // initials_box_sound
        return;
    }
    c.a[3] = c.ld(c.a[13] + 0x100, 0);
    c.a[11] = c.add(c.a[11], c.a[3]);
    c.a[2] = c.ld(c.a[13] + 0x230, 0);
    c.a[9] = c.addxy(c.a[9], c.a[2]);
    grid_cursor_loop_7f70(c);
}

fn grid_cursor_loop_86d0(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.cc(Cc::Ne) {
        return grid_cursor_loop_7fa0(c);
    }
    c.a[10] = c.movi(0x78);
    c.a[4] = c.clr();
    if super::call_ptr(c, 0xFFB6_8830, 0xFFB6_8740) {  // initials_box
        return;
    }
    super::pstk_ret(c, 0xFFB6_8760);
}

/// both players' sticks and buttons (still-held bits masked in +230h / +250h): A0 = 0 none,
pub fn menu_input(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_C530, 0xFFB7_FE70) {  // dip_check_nop
        return;
    }
    c.mmtm_sp(&[3, 4]);
    c.a[2] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.ld(0x0187_FF90, 0);
    c.a[0] = c.sll(c.a[0], 0x4);
    c.a[0] = c.or(c.a[0], 0xFFFF_FF0F);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FF90, 0);
    c.a[0] = c.or(c.a[0], 0xFFFF_FF0F);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.srl(c.a[0], 0xC);
    c.a[0] = c.or(c.a[0], 0xFFFF_FFFE);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.srl(c.a[0], 0xA);
    c.a[0] = c.or(c.a[0], 0xFFFF_FFFD);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.or(c.a[0], 0xFFFF_FF8F);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.sll(c.a[0], 0x2);
    c.a[0] = c.or(c.a[0], 0xFFFF_FFEF);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x230, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[2] = c.not(c.a[2]);
    c.a[0] = c.and(c.a[0], c.a[2]);
    c.a[0] = c.not(c.a[0]);
    c.st_(c.a[13] + 0x230, 1, c.a[0]);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[3] = c.ld(0x0187_FFA0, 1);
    c.a[0] = c.ld(c.a[13] + 0x250, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[3] = c.not(c.a[3]);
    c.a[0] = c.and(c.a[0], c.a[3]);
    c.a[0] = c.not(c.a[0]);
    c.st_(c.a[13] + 0x250, 1, c.a[0]);
    c.a[3] = c.and(c.a[3], c.a[0]);
    c.a[3] = c.and(c.a[3], 0x3F);
    c.a[4] = c.mov(c.a[2]);
    c.a[4] = c.and(c.a[4], 0x0024_7070);
    if c.cc(Cc::Eq) {
        return menu_input_03f0(c);
    }
    c.a[4] = c.and(c.a[4], 0x0077_7070);
    if c.cc(Cc::Eq) {
        return menu_input_03d0(c);
    }
    c.a[2] = c.movk(0x2);
    menu_input_0610(c);
}

fn menu_input_03d0(c: &mut Ctx) {
    c.a[2] = c.movk(0x1);
    menu_input_0610(c);
}

fn menu_input_03f0(c: &mut Ctx) {
    c.a[4] = c.mov(c.a[3]);
    c.a[4] = c.and(c.a[4], 0x77);
    if c.cc(Cc::Eq) {
        return menu_input_0460(c);
    }
    c.a[2] = c.movk(0x2);
    menu_input_0610(c);
}

fn menu_input_0460(c: &mut Ctx) {
    c.a[4] = c.mov(c.a[2]);
    c.a[4] = c.and(c.a[4], 0x3);
    if c.cc(Cc::Eq) {
        return menu_input_0500(c);
    }
    c.a[4] = c.and(c.a[4], 0x1);
    if c.cc(Cc::Ne) {
        return menu_input_05d0(c);
    }
    menu_input_05f0(c);
}

fn menu_input_0500(c: &mut Ctx) {
    c.a[4] = c.mov(c.a[2]);
    c.a[4] = c.and(c.a[4], 0x300);
    c.a[4] = c.srl(c.a[4], 0x8);
    if c.cc(Cc::Eq) {
        return menu_input_05b0(c);
    }
    c.a[4] = c.and(c.a[4], 0x1);
    if c.cc(Cc::Ne) {
        return menu_input_05d0(c);
    }
    menu_input_05f0(c);
}

fn menu_input_05b0(c: &mut Ctx) {
    c.a[0] = c.clr();
    menu_input_0620(c);
}

fn menu_input_05d0(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    menu_input_0620(c);
}

fn menu_input_05f0(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    menu_input_0620(c);
}

fn menu_input_0610(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    menu_input_0620(c);
}

fn menu_input_0620(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[0]);
    c.mmfm_sp(&[3, 4]);
    super::pstk_ret(c, 0xFFB8_0670);
}

/// adjustment item handler (most items, FFDDB2A0 ...): +100h = A9, adj_item_redraw, adj_text_area_clear, adj_help_spawn ...
pub fn adj_item_select(c: &mut Ctx) {
    c.st_(c.a[13] + 0x100, 1, c.a[9]);
    c.a[8] = c.mov(c.a[9]);
    super::pstk_call(c, 0xFFBB_8C40, 0xFFBB_9540);  // adj_item_redraw
}

pub fn adj_item_select_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFBB_A190, 0xFFBB_8CD0) {  // adj_text_area_clear
        return;
    }
    if super::call_ptr(c, 0xFFBB_A310, 0xFFBB_8CF0) {  // adj_help_spawn
        return;
    }
    super::pstk_call(c, 0xFFBB_8CF0, 0xFFB7_FA20);  // menu_input_2
}

pub fn adj_item_select_c(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x280, 0, c.a[0]);
    c.st_(c.a[13] + 0x270, 1, c.a[0]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFBB_8E00) {
        return;
    }
    adj_item_select_d(c);
}

pub fn adj_item_select_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFBB_8E50) {
        return;
    }
    adj_item_select_e(c);
}

pub fn adj_item_select_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFBB_8EA0) {
        return;
    }
    adj_item_select_f(c);
}

pub fn adj_item_select_f(c: &mut Ctx) {
    super::pstk_call(c, 0xFFBB_8EA0, 0xFFB7_FE50);  // menu_input
}

pub fn adj_item_select_g(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Ne) {
        return adj_item_select_8f80(c);
    }
    c.st_(c.a[13] + 0x280, 0, c.a[0]);
    c.st_(c.a[13] + 0x270, 0, c.a[0]);
    adj_item_select_e(c);
}

fn adj_item_select_8f80(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[13] + 0x280, 0);
    c.a[1] = c.and(c.a[1], 0x7);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Eq) {
        return adj_item_select_9050(c);
    }
    c.st_(c.a[13] + 0x280, 0, c.a[0]);
    c.a[1] = c.clr();
    c.st_(c.a[13] + 0x270, 0, c.a[1]);
    adj_item_select_92f0(c);
}

fn adj_item_select_9050(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[13] + 0x280, 0);
    c.a[1] = c.and(c.a[1], 0x80);
    if c.cc(Cc::Ne) {
        return adj_item_select_91f0(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x270, 0);
    c.a[0] = c.add(c.a[0], 0x1);
    c.st_(c.a[13] + 0x270, 0, c.a[0]);
    c.cmp(c.a[0], 0xF);
    if c.cc(Cc::Lo) {
        return adj_item_select_e(c);
    }
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x270, 0, c.a[0]);
    c.a[1] = c.ld(c.a[13] + 0x280, 0);
    c.a[0] = c.mov(c.a[1]);
    c.a[1] = c.or(c.a[1], 0x80);
    c.st_(c.a[13] + 0x280, 0, c.a[1]);
    adj_item_select_92f0(c);
}

fn adj_item_select_91f0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x270, 0);
    c.a[0] = c.add(c.a[0], 0x1);
    c.st_(c.a[13] + 0x270, 0, c.a[0]);
    c.cmp(c.a[0], 0x5);
    if c.cc(Cc::Lo) {
        return adj_item_select_e(c);
    }
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x270, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x280, 0);
    c.a[0] = c.and(c.a[0], 0x7);
    adj_item_select_92f0(c);
}

fn adj_item_select_92f0(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[13] + 0x100, 1);
    c.a[1] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return adj_item_select_e(c);
    }
    c.a[0] = c.ld(c.a[8] + 0x60, 0);
    c.a[2] = c.mov(c.a[0]);
    if super::call_ptr(c, 0xFFBB_E3A0, 0xFFBB_9380) {  // adj_value_shown
        return;
    }
    c.a[3] = c.mov(c.a[0]);
    c.cmp(c.a[1], 0x3);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFBB_95B0);
    }
    c.cmp(c.a[1], 0x2);
    if c.cc(Cc::Eq) {
        return adj_item_select_9420(c);
    }
    if super::call_ptr(c, 0xFFBB_98E0, 0xFFBB_9410) {  // adj_value_up
        return;
    }
    adj_item_select_9440(c);
}

fn adj_item_select_9420(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFBB_9820, 0xFFBB_9440) {  // adj_value_down
        return;
    }
    adj_item_select_9440(c);
}

fn adj_item_select_9440(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[2]);
    if super::call_ptr(c, 0xFFBB_E3A0, 0xFFBB_9470) {  // adj_value_shown
        return;
    }
    c.cmp(c.a[3], c.a[0]);
    if c.cc(Cc::Eq) {
        return adj_item_select_e(c);
    }
    if super::call_ptr(c, 0xFFB7_EA60, 0xFFBB_94C0) {  // menu_sound_enter
        return;
    }
    super::pstk_call(c, 0xFFBB_94C0, 0xFFBB_9540);  // adj_item_redraw
}

pub fn adj_item_select_h(c: &mut Ctx) {
    adj_item_select_e(c);
}

/// "COMPUTER DIFFICULTY" draw: adjustment 15h set: value area, digits ...
pub fn adj_difficulty_draw(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFBB_C5D0, 0xFFBB_B850) {  // adj_get_15
        return;
    }
    if c.cc(Cc::Eq) {
        return adj_difficulty_draw_b8d0(c);
    }
    if super::call_ptr(c, 0xFFBB_9FB0, 0xFFBB_B880) {  // adj_value_area
        return;
    }
    c.a[1] = c.movi(0x6);
    c.a[4] = c.movk(0x5);
    if super::call_ptr(c, 0xFFBB_E670, 0xFFBB_B8D0) {  // adj_digits_a2
        return;
    }
    adj_difficulty_draw_b8d0(c);
}

fn adj_difficulty_draw_b8d0(c: &mut Ctx) {
    c.a[1] = c.movi(0x1);
    c.a[4] = c.clr();
    if super::call_ptr(c, 0xFFBB_E670, 0xFFBB_B920) {  // adj_digits_a2
        return;
    }
    c.a[3] = c.movi(0x00A7_00D0);
    c.a[4] = c.movi(0x0015_00AF);
    if super::call_ptr(c, 0xFF96_A870, 0xFFBB_B9B0) {  // clear_rect_queue
        return;
    }
    c.a[3] = c.movi(0x00C1_00D0);
    c.a[4] = c.movi(0x003A_00B2);
    if super::call_ptr(c, 0xFF96_A870, 0xFFBB_BA40) {  // clear_rect_queue
        return;
    }
    c.a[4] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFFBB_C440, 0xFFBB_BA70) {  // adj_status_line
        return;
    }
    c.a[10] = c.sub(c.a[10], 0x5);
    c.a[11] = c.movi(0xD0D);
    super::pstk_call(c, 0xFFBB_BAA0, 0xFFBB_E190);  // adj_value_text
}

pub fn adj_difficulty_draw_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x202);
    if super::call_ptr(c, 0xFFBB_C5D0, 0xFFBB_BB50) {  // adj_get_15
        return;
    }
    if c.cc(Cc::Eq) {
        return adj_difficulty_draw_c000(c);
    }
    if c.call(super::game::adj1_apply, 0xFFBB_BB90) {
        return;
    }
    if super::call_ptr(c, 0xFFBB_C6F0, 0xFFBB_BBB0) {  // coin_adj_set
        return;
    }
    c.a[2] = c.ld(c.a[6] + 0x190, 1);
    if c.cc(Cc::Eq) {
        return adj_difficulty_draw_bcc0(c);
    }
    c.a[10] = c.movi(0xC4);
    adj_difficulty_draw_bc00(c);
}

fn adj_difficulty_draw_bc00(c: &mut Ctx) {
    let a = c.a[2];
    c.a[2] = c.a[2].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return adj_difficulty_draw_bcc0(c);
    }
    super::pstk_call(c, 0xFFBB_BC20, 0xFFBB_CE60);  // adj_text_centred
}

pub fn adj_difficulty_draw_c(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xC);
    adj_difficulty_draw_bc00(c);
}

fn adj_difficulty_draw_bcc0(c: &mut Ctx) {
    c.a[10] = c.movi(0xE7);
    c.a[8] = c.movi(0xFFDE_38B0);
    super::pstk_call(c, 0xFFBB_BD10, 0xFFBB_CE60);  // adj_text_centred
}

pub fn adj_difficulty_draw_d(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xC);
    if c.call(super::game::adj1_apply, 0xFFBB_BDD0) {
        return;
    }
    c.a[8] = c.ld(c.a[6] + 0x1C0, 1);
    super::pstk_call(c, 0xFFBB_BDF0, 0xFFBB_CE60);  // adj_text_centred
}

pub fn adj_difficulty_draw_e(c: &mut Ctx) {
    c.a[0] = c.movi(0xB);
    if c.call(super::cmos::adj_get, 0xFFBB_BEB0) {
        return;
    }
    c.st_(0x010B_AC20, 1, c.a[0]);
    c.a[0] = c.movi(0xC);
    if c.call(super::cmos::adj_get, 0xFFBB_BF30) {
        return;
    }
    c.st_(0x010B_AC40, 1, c.a[0]);
    c.a[8] = c.movi(0xFFBB_C030);
    super::pstk_call(c, 0xFFBB_BF90, 0xFFB7_1690);  // text_block_print
}

fn adj_difficulty_draw_c000(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFBB_C020);
}

/// the third item (after BOOKKEEPING): audit screens (FFB8A390 title)
pub fn test_audits_menu(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB7_8A80) {
        return;
    }
    c.a[2] = c.movi(0xFFB8_A390);
    c.a[3] = c.movi(0x303);
    super::pstk_call(c, 0xFFB7_8AD0, 0xFFB7_CEC0);  // menu_title
}

pub fn test_audits_menu_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB8_AF80);
    test_audits_menu_c(c);
}

pub fn test_audits_menu_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB7_8B70, 0xFFB7_9570);  // menu_layout
}

pub fn test_audits_menu_d(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_C950);
    c.a[9] = c.movi(0x1);
    super::pstk_call(c, 0xFFB7_8C30, 0xFFB7_D910);  // diag_menu_pick
}

pub fn test_audits_menu_e(c: &mut Ctx) {
    c.cmp(c.a[8], 0x1);
    if c.cc(Cc::Ne) {
        return test_audits_menu_9540(c);
    }
    test_audits_menu_8ce0(c);
}

fn test_audits_menu_8ce0(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB7_8D10) {
        return;
    }
    c.a[2] = c.movi(0xFFB8_A390);
    c.a[3] = c.movi(0x303);
    super::pstk_call(c, 0xFFB7_8D60, 0xFFB7_CEC0);  // menu_title
}

pub fn test_audits_menu_f(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB8_B350);
    super::pstk_call(c, 0xFFB7_8E00, 0xFFB7_9570);  // menu_layout
}

pub fn test_audits_menu_g(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_CB30);
    c.a[9] = c.movi(0x1);
    super::pstk_call(c, 0xFFB7_8EC0, 0xFFB7_D910);  // diag_menu_pick
}

pub fn test_audits_menu_h(c: &mut Ctx) {
    c.cmp(c.a[8], 0x1);
    if c.cc(Cc::Eq) {
        return test_audits_menu_8fa0(c);
    }
    c.cmp(c.a[8], 0x2);
    if c.cc(Cc::Eq) {
        return test_audits_menu(c);
    }
    test_audits_menu_9540(c);
}

fn test_audits_menu_8fa0(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB7_8FD0) {
        return;
    }
    c.a[2] = c.movi(0xFFB8_A390);
    c.a[3] = c.movi(0x303);
    super::pstk_call(c, 0xFFB7_9020, 0xFFB7_CEC0);  // menu_title
}

pub fn test_audits_menu_i(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB8_B720);
    super::pstk_call(c, 0xFFB7_90C0, 0xFFB7_9570);  // menu_layout
}

pub fn test_audits_menu_j(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_CB30);
    c.a[9] = c.movi(0x1);
    super::pstk_call(c, 0xFFB7_9180, 0xFFB7_D910);  // diag_menu_pick
}

pub fn test_audits_menu_k(c: &mut Ctx) {
    c.cmp(c.a[8], 0x1);
    if c.cc(Cc::Eq) {
        return test_audits_menu_9260(c);
    }
    c.cmp(c.a[8], 0x2);
    if c.cc(Cc::Eq) {
        return test_audits_menu_8ce0(c);
    }
    test_audits_menu_9540(c);
}

fn test_audits_menu_9260(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 0xC);
    if c.cc(Cc::Ne) {
        return test_audits_menu_9540(c);
    }
    if c.call(super::boot::vram_clear, 0xFFB7_92F0) {
        return;
    }
    c.a[2] = c.movi(0xFFB8_A390);
    c.a[3] = c.movi(0x303);
    super::pstk_call(c, 0xFFB7_9340, 0xFFB7_CEC0);  // menu_title
}

pub fn test_audits_menu_l(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB8_C760);
    super::pstk_call(c, 0xFFB7_93E0, 0xFFB7_9570);  // menu_layout
}

pub fn test_audits_menu_m(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_CD70);
    c.a[9] = c.movi(0x2);
    super::pstk_call(c, 0xFFB7_94A0, 0xFFB7_D910);  // diag_menu_pick
}

pub fn test_audits_menu_n(c: &mut Ctx) {
    c.cmp(c.a[8], 0x1);
    if c.cc(Cc::Eq) {
        return test_audits_menu_8fa0(c);
    }
    test_audits_menu_9540(c);
}

fn test_audits_menu_9540(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_9560);
}

/// volume_adjust: sound_send 55AAh, then A10 << 8 | ~A10 (the volume 0-FFh and its check);
pub fn volume_send(c: &mut Ctx) {
    c.a[3] = c.movi(0x55AA);
    if c.call(super::boot::sound_send, 0xFFB7_4CF0) {
        return;
    }
    c.a[3] = c.mov(c.a[10]);
    c.a[1] = c.mov(c.a[10]);
    c.a[1] = c.not(c.a[1]);
    c.a[1] = c.sll(c.a[1], 0x18);
    c.a[1] = c.srl(c.a[1], 0x18);
    c.a[3] = c.sll(c.a[3], 0x8);
    c.a[3] = c.or(c.a[3], c.a[1]);
    if c.call(super::boot::sound_send, 0xFFB7_4D90) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[3] = c.movi(0xAB);
    c.a[1] = c.mpys(c.a[3], c.a[1]) as u32;
    c.a[1] = c.sll(c.a[1], 0x10);
    c.a[5] = c.movi(0x00FF_0000);
    c.a[1] = c.divu_odd(c.a[5], c.a[1]);
    c.st_(c.a[8] + 0x130, 0, c.a[1]);
    c.a[3] = c.movi(0xAB);
    c.a[3] = c.sub(c.a[3], c.a[1]);
    c.a[1] = c.movi(0x2E);
    c.a[1] = c.add(c.a[1], c.a[3]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
}

pub fn volume_send_b(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xF);
    if c.call(super::cmos::adj_set, 0xFFB7_4F30) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFB7_4F60) {
        return;
    }
    c.a[0] = c.movi(0x100);
    if c.call(super::process::process_kill_id, 0xFFB7_4FB0) {
        return;
    }
    if c.call(super::sound::sound_send_clear, 0xFFB7_4FE0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB7_5030) {
        return;
    }
    volume_send_c(c);
}

pub fn volume_send_c(c: &mut Ctx) {
    c.a[3] = c.movi(0x24C7);
    if c.call(super::boot::sound_send, 0xFFB7_5080) {
        return;
    }
    c.a[9] = c.movi(0xD0D);
    c.a[11] = c.movi(0xB0B);
    super::pstk_call(c, 0xFFB7_50C0, 0xFFB7_53D0);  // volume_blink
}

pub fn volume_send_d(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB7_5130, 0xFFB7_53D0);  // volume_blink
}

pub fn volume_send_e(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB7_51A0, 0xFFB7_53D0);  // volume_blink
}

pub fn volume_send_f(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB7_5210, 0xFFB7_53D0);  // volume_blink
}

pub fn volume_send_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFB7_52D0) {
        return;
    }
    volume_send_h(c);
}

pub fn volume_send_h(c: &mut Ctx) {
    c.a[3] = c.clr();
    if c.call(super::boot::sound_send, 0xFFB7_5310) {
        return;
    }
    if super::call_ptr(c, 0xFFB7_2F90, 0xFFB7_5340) {  // diag_screen_init
        return;
    }
    super::pstk_ret(c, 0xFFB7_5360);
}

pub fn volume_send_i(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0x1);
    super::jump_ptr(c, 0xFFB7_4850);
}

pub fn volume_send_j(c: &mut Ctx) {
    c.a[10] = c.sub(c.a[10], 0x1);
    super::jump_ptr(c, 0xFFB7_4850);
}

/// A8 = menu: draws it, stick selects, a button runs the handler
pub fn menu_run(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_C530, 0xFFB7_C7F0) {  // dip_check_nop
        return;
    }
    c.a[0] = c.ld(0x010B_A430, 0);
    c.a[0] = c.add(c.a[0], 0x1);
    c.st_(0x010B_A430, 0, c.a[0]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    c.a[8] = c.movi(0x1);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(0));
    c.st_(c.a[12], 0, c.a[8]);
    c.a[0] = c.ld(0x010B_A420, 0);
    if c.cc(Cc::Eq) {
        return menu_run_c990(c);
    }
    if c.cc(Cc::Mi) {
        return menu_run_d(c);
    }
    c.a[0] = c.ld(0x010B_A430, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return menu_run_cc70(c);
    }
    menu_run_c950(c);
}

fn menu_run_c950(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x010B_A420, 0, c.a[0]);
    menu_run_c990(c);
}

fn menu_run_c990(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_A450, 0);
    if c.cc(Cc::Ne) {
        return menu_run_ca00(c);
    }
    if c.call(super::boot::vram_clear, 0xFFB7_CA00) {
        return;
    }
    menu_run_ca00(c);
}

fn menu_run_ca00(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x010B_A450, 0, c.a[0]);
    c.a[8] = c.ld(c.a[12] + 0x10, 1);
    super::pstk_call(c, 0xFFB7_CA60, 0xFFB7_CE80);  // menu_title_xy
}

pub fn menu_run_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB7_CAD0, 0xFFB7_D270);  // menu_item_box_text
}

pub fn menu_run_c(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[12], 0);
    super::pstk_call(c, 0xFFB7_CB50, 0xFFB7_D910);  // diag_menu_pick
}

fn menu_run_cbc0(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.cc(Cc::Eq) {
        return menu_run_cbf0(c);
    }
    c.a[8] = c.add(c.a[8], 0x1);
    menu_run_cbf0(c);
}

fn menu_run_cbf0(c: &mut Ctx) {
    c.st_(c.a[12], 0, c.a[8]);
    c.a[9] = c.mov(c.a[9]);
    if c.cc(Cc::Eq) {
        return menu_run_cc70(c);
    }
    c.a[7] = c.movi(0xFFB7_C8A0);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[7]);
    c.jump = Some(c.a[9]);
}

fn menu_run_cc70(c: &mut Ctx) {
    c.a[12] = c.add(c.a[12], 0x30);
    c.a[0] = c.ld(0x010B_A430, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(0x010B_A430, 0, c.a[0]);
    super::pstk_ret(c, 0xFFB7_CD20);
}

pub fn menu_run_d(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_A430, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return menu_run_cdf0(c);
    }
    c.a[8] = c.movk(0x1);
    c.a[9] = c.movi(0xFFB7_5DE0);
    c.a[10] = c.movk(0x1);
    menu_run_cbc0(c);
}

fn menu_run_cdf0(c: &mut Ctx) {
    c.a[8] = c.ld(0x010B_A420, 0);
    c.a[8] = c.neg(c.a[8]);
    c.a[8] = c.movi(0x4);
    c.st_(c.a[12], 0, c.a[8]);
    menu_run_c950(c);
}

/// MOVI A7 at FFBBD0B0 (CALLA  process_create_same RETS)
pub fn adj_text_centred_proc(c: &mut Ctx) {
    c.a[11] = c.ld(c.a[8] + 0x20, 1);
    c.st_(c.a[13] + 0x100, 1, c.a[11]);
    c.st_(c.a[13] + 0x120, 0, c.a[9]);
    c.a[4] = c.mov(c.a[9]);
    if super::call_ptr(c, 0xFFBB_DA20, 0xFFBB_D1B0) {  // menu_centre_x
        return;
    }
    c.st_(c.a[13] + 0x130, 0, c.a[9]);
    c.a[4] = c.add(c.a[4], 0x003B_0000);
    c.a[5] = c.movi(0x0058_0185);
    c.cmp(c.a[11], 0xFFDD_C850);
    if c.cc(Cc::Ne) {
        return adj_text_centred_proc_d2c0(c);
    }
    c.a[9] = c.movi(0x202);
    c.st_(0x010B_A530, 0, c.a[9]);
    adj_text_centred_proc_d2c0(c);
}

fn adj_text_centred_proc_d2c0(c: &mut Ctx) {
    c.a[9] = c.ld(0x010B_A530, 0);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFBB_D320) {  // menu_box
        return;
    }
    c.a[8] = c.movi(0xFFDE_25F0);
    if c.call(super::text::text_block_load, 0xFFBB_D380) {
        return;
    }
    c.a[2] = c.ld(c.a[13] + 0x130, 0);
    c.a[9] = c.movx(c.a[2], c.a[9]);
    c.a[2] = c.ld(c.a[13] + 0x100, 1);
    c.a[8] = c.ld(c.a[2] + 0x20, 1);
    super::pstk_call(c, 0xFFBB_D3F0, 0xFFB9_A070);  // text_print_2
}

pub fn adj_text_centred_proc_b(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[2] + 0x40, 1);
    if super::call_ptr(c, 0xFFBB_C670, 0xFFBB_D4A0) {  // dip_test_mode
        return;
    }
    if c.cc(Cc::Ne) {
        return adj_text_centred_proc_d5a0(c);
    }
    c.cmp(c.a[8], 0xFFDE_3B80);
    if c.cc(Cc::Eq) {
        return adj_text_centred_proc_d570(c);
    }
    c.cmp(c.a[8], 0xFFDD_C9D0);
    if c.cc(Cc::Eq) {
        return adj_text_centred_proc_d570(c);
    }
    c.cmp(c.a[8], 0xFFDE_3D50);
    if c.cc(Cc::Ne) {
        return adj_text_centred_proc_d5a0(c);
    }
    adj_text_centred_proc_d570(c);
}

fn adj_text_centred_proc_d570(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFDE_3CC0);
    adj_text_centred_proc_d5a0(c);
}

fn adj_text_centred_proc_d5a0(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[13] + 0x120, 0);
    c.a[10] = c.movi(0x5B);
    c.a[10] = c.add(c.a[10], 0x0001_0000);
    c.a[7] = c.movi(0xFFB8_2130);
    if c.call(super::misc::process_create_same, 0xFFBB_D670) {
        return;
    }
    c.a[4] = c.ld(c.a[13] + 0x100, 1);
    c.cmp(c.a[4], 0xFFDD_B2A0);
    if c.cc(Cc::Eq) {
        return adj_text_centred_proc_d940(c);
    }
    c.cmp(c.a[4], 0xFFDD_C850);
    if c.cc(Cc::Eq) {
        return adj_text_centred_proc_d940(c);
    }
    c.cmp(c.a[4], 0xFFDD_C650);
    if c.cc(Cc::Eq) {
        return adj_text_centred_proc_d940(c);
    }
    c.a[4] = c.movi(0x00B9_0000);
    c.a[9] = c.ld(c.a[13] + 0x120, 0);
    c.a[4] = c.movx(c.a[9], c.a[4]);
    c.a[5] = c.movi(0x00D1_0185);
    c.a[9] = c.ld(0x010B_A530, 0);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFBB_D840) {  // menu_box
        return;
    }
    c.a[8] = c.movi(0xFFDE_26B0);
    if c.call(super::text::text_block_load, 0xFFBB_D8A0) {
        return;
    }
    c.a[2] = c.ld(c.a[13] + 0x130, 0);
    c.a[9] = c.movx(c.a[2], c.a[9]);
    super::pstk_call(c, 0xFFBB_D8D0, 0xFFB9_A070);  // text_print_2
}

fn adj_text_centred_proc_d940(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[13] + 0x100, 1);
    c.a[11] = c.movi(0xD0D);
    super::pstk_call(c, 0xFFBB_D980, 0xFFBB_DA80);  // adj_item_draw
}

pub fn adj_text_centred_proc_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// adjustments 2, 3, 4, 5, 18h ... from the list *A6+ (a coinage preset)
pub fn coin_adj_set(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 6, 7]);
    c.a[0] = c.movi(0x2);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_C770) {
        return;
    }
    c.a[0] = c.movi(0x3);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_C7D0) {
        return;
    }
    c.a[0] = c.movi(0x4);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_C830) {
        return;
    }
    c.a[0] = c.movi(0x5);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_C890) {
        return;
    }
    c.a[0] = c.movi(0x18);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_C8F0) {
        return;
    }
    c.a[0] = c.movi(0x6);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_C950) {
        return;
    }
    c.a[0] = c.movi(0x7);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_C9B0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CA10) {
        return;
    }
    c.a[0] = c.movi(0xB);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CA70) {
        return;
    }
    c.a[0] = c.movi(0xC);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CAD0) {
        return;
    }
    c.a[0] = c.movi(0x9);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CB30) {
        return;
    }
    c.a[0] = c.movi(0xA);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CB90) {
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[6]);
    c.a[0] = c.movi(0x1A);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CC00) {
        return;
    }
    c.a[0] = c.movi(0x1B);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CC60) {
        return;
    }
    c.a[0] = c.movi(0x1C);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CCC0) {
        return;
    }
    c.a[0] = c.movi(0x1D);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CD20) {
        return;
    }
    c.a[0] = c.movi(0x1E);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    if c.call(super::cmos::adj_set, 0xFFBB_CD80) {
        return;
    }
    c.mmfm_sp(&[6]);
    if c.call(super::cmos::nop_a0, 0xFFBB_CDD0) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFBB_CE00) {
        return;
    }
    if c.call(super::cmos::nop_a0, 0xFFBB_CE30) {
        return;
    }
    c.mmfm_sp(&[0, 1, 6, 7]);
}

/// A8 list: text_draw_0 (x A9 + Dh) or, last one, text_draw_1 (x (A9 + 185h) / 2) ...
pub fn menu_text_proc(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[9]);
    c.a[0] = c.ld(c.a[8], 0);
    if c.cc(Cc::Eq) {
        return menu_text_proc_21d0(c);
    }
    c.a[0] = c.movi(0xFFB6_C2E0);
    c.a[1] = c.add(c.a[1], 0xD);
    menu_text_proc_2230(c);
}

fn menu_text_proc_21d0(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB6_C330);
    c.a[1] = c.add(c.a[1], 0x185);
    c.a[1] = c.srl(c.a[1], 0x1);
    menu_text_proc_2230(c);
}

fn menu_text_proc_2230(c: &mut Ctx) {
    c.st_(c.a[13] + 0x120, 0, c.a[1]);
    c.st_(c.a[13] + 0x100, 1, c.a[0]);
    c.a[1] = c.ld(c.a[8] + 0x20, 0);
    c.st_(c.a[13] + 0x140, 0, c.a[1]);
    c.a[0] = c.ld(c.a[8] + 0x10, 0);
    c.st_(c.a[13] + 0x150, 0, c.a[0]);
    c.a[8] = c.add(c.a[8], 0x30);
    c.st_(c.a[13] + 0x160, 1, c.a[8]);
    c.a[5] = c.movi(0xC);
    c.a[5] = c.mpyu(c.a[1], c.a[5]) as u32;
    c.a[5] = c.add(c.a[5], 0x12);
    if super::call_ptr(c, 0xFFB8_2750, 0xFFB8_23A0) {  // text_center_x
        return;
    }
    c.a[4] = c.mov(c.a[10]);
    c.a[4] = c.sll(c.a[4], 0x10);
    c.a[4] = c.add(c.a[4], c.a[9]);
    c.a[5] = c.add(c.a[5], c.a[10]);
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[5] = c.add(c.a[5], 0x185);
    c.a[10] = c.add(c.a[10], 0xB);
    c.st_(c.a[13] + 0x130, 0, c.a[10]);
    c.a[9] = c.ld(c.a[13] + 0x150, 0);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFB8_2490) {  // menu_box
        return;
    }
    menu_text_proc_2490(c);
}

fn menu_text_proc_2490(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[13] + 0x160, 1);
    let a = c.a[2];
    c.a[2] = c.a[2].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    c.st_(c.a[13] + 0x160, 1, c.a[2]);
    c.a[0] = c.clr();
    c.a[1] = c.ld(c.a[13] + 0x100, 1);
    c.a[5] = c.ld(c.a[13] + 0x150, 0);
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[9] = c.ld(c.a[13] + 0x130, 0);
    c.a[9] = c.sll(c.a[9], 0x10);
    c.a[10] = c.ld(c.a[13] + 0x120, 0);
    c.a[9] = c.add(c.a[9], c.a[10]);
    c.a[10] = c.movi(0x1);
    c.a[11] = c.movi(0xFFB6_3650);
    super::pstk_call(c, 0xFFB8_25F0, 0xFFB9_A070);  // text_print_2
}

pub fn menu_text_proc_b(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[13] + 0x130, 0);
    c.a[9] = c.add(c.a[9], 0xC);
    c.st_(c.a[13] + 0x130, 0, c.a[9]);
    c.a[0] = c.ld(c.a[13] + 0x140, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(c.a[13] + 0x140, 0, c.a[0]);
    if c.cc(Cc::Ne) {
        return menu_text_proc_2490(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// the cursor item's +40h kind: 1 nothing, 2 loc_FFBBD070, 3 / 4 their handlers, else menu_item_text_proc
pub fn menu_item_select(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    if super::call_ptr(c, 0xFFB8_08A0, 0xFFB8_09A0) {  // menu_item_entry
        return;
    }
    c.a[8] = c.ld(c.a[1] + 0x40, 1);
    c.cmp(c.a[8], 0x1);
    if c.cc(Cc::Eq) {
        return;
    }
    c.cmp(c.a[8], 0x2);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFBB_D070);
    }
    c.cmp(c.a[8], 0x3);
    if c.cc(Cc::Eq) {
        return menu_item_select_0ad0(c);
    }
    c.cmp(c.a[8], 0x4);
    if c.cc(Cc::Eq) {
        return menu_item_select_0c10(c);
    }
    if super::call_ptr(c, 0xFFB8_1DD0, 0xFFB8_0AC0) {  // menu_item_text_proc
        return;
    }
}

fn menu_item_select_0ad0(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_A440, 0);
    if c.cc(Cc::Eq) {
        return menu_item_select_0be0(c);
    }
    c.a[0] = c.clr();
    c.st_(0x010B_A440, 0, c.a[0]);
    c.st_(0x010B_A480, 0, c.a[0]);
    c.st_(0x010B_A490, 0, c.a[0]);
    if super::call_ptr(c, 0xFFB5_A470, 0xFFB8_0BE0) {  // sound_reset_send
        return;
    }
    menu_item_select_0be0(c);
}

fn menu_item_select_0be0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_1090, 0xFFB8_0C00) {  // menu_area_clear
        return;
    }
}

fn menu_item_select_0c10(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_1090, 0xFFB8_0C30) {  // menu_area_clear
        return;
    }
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Eq) {
        return menu_item_select_0c80(c);
    }
    c.a[1] = c.clr();
    menu_item_select_0ff0(c);
}

fn menu_item_select_0c80(c: &mut Ctx) {
    c.a[1] = c.ld(0x010B_A490, 0);
    c.a[0] = c.clr();
    c.st_(0x010B_A490, 0, c.a[0]);
    c.a[0] = c.ld(0x010B_A480, 0);
    if c.cc(Cc::Eq) {
        return menu_item_select_0ff0(c);
    }
    c.a[1] = c.movi(0xFFB8_3F50);
    if super::call_ptr(c, 0xFFB7_D530, 0xFFB8_0D80) {  // menu_box_mid
        return;
    }
    c.a[4] = c.add(c.a[4], 0x00C8_0000);
    c.a[5] = c.add(c.a[5], 0x0101_0000);
    c.a[9] = c.movi(0x202);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFB8_0E20) {  // menu_box
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.a[2] = c.ld(c.a[1], 1);
    c.a[8] = c.movi(0xFFB8_3B30);
    super::pstk_call(c, 0xFFB8_0E90, 0xFFB7_1510);  // text_block_next
}

pub fn menu_item_select_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_3E90);
    if c.call(super::text::text_block_load, 0xFFB8_0F60) {
        return;
    }
    c.a[8] = c.mov(c.a[2]);
    super::pstk_call(c, 0xFFB8_0F70, 0xFFB9_A070);  // text_print_2
}

pub fn menu_item_select_c(_c: &mut Ctx) {
}

fn menu_item_select_0ff0(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[1]);
    if c.cc(Cc::Eq) {
        return;
    }
    if super::call_ptr(c, 0xFFB5_A470, 0xFFB8_1040) {  // sound_reset_send
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x010B_A440, 0, c.a[0]);
}

/// grid_cursor_loop over the letters (edge masks FFB68BC0), then cell A11 + 61h: a letter is
pub fn initials_take_letter(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[2]);
    c.a[0] = c.movi(0x001C_001A);
    c.a[2] = c.movi(0x3);
    c.a[3] = c.movi(0x0009_0001);
    c.a[4] = c.movi(0x1B);
    c.a[5] = c.movi(0x1A);
    c.a[6] = c.movi(0xFFB6_8BC0);
    super::pstk_call(c, 0xFFB6_7770, 0xFFB6_7E90);  // grid_cursor_loop
}

pub fn initials_take_letter_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.add(c.a[0], 0x61);
    c.st_(0x0106_2240, 0, c.a[0]);
    c.a[8] = c.movi(0xFFB6_6B20);
    c.a[2] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.cmp(c.a[0], 0x7B);
    if c.cc(Cc::Ne) {
        return initials_take_letter_7a90(c);
    }
    c.a[0] = c.ld(c.a[12], 1);
    c.cmp(c.a[0], 0xFFB6_73D0);
    if c.cc(Cc::Eq) {
        return initials_take_letter(c);
    }
    c.a[2] = c.sub(c.a[2], 0x13);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[2]);
    c.a[3] = c.mov(c.a[2]);
    c.a[3] = c.sub(c.a[3], 0xA);
    c.a[2] = c.movi(0x0011_0014);
    c.a[4] = c.movi(0x0200_0000);
    c.a[5] = c.movi(0x800C);
    c.a[1] = c.movi(0x0F0F_0000);
    if c.call(super::boot::blit_queue_add_jr, 0xFFB6_7A60) {
        return;
    }
    c.mmfm_sp(&[2]);
    initials_take_letter_7bc0(c);
}

fn initials_take_letter_7a90(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[0]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[1]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[2]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[9]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[11]); c.wl(a, v); }
    if c.call(super::text::text_block_load, 0xFFB6_7AE0) {
        return;
    }
    c.a[9] = c.mov(c.a[2]);
    super::pstk_call(c, 0xFFB6_7AF0, 0xFFB6_C200);  // text_print
}

pub fn initials_take_letter_c(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_D830, 1, c.a[0]);
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[2] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[1] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    initials_take_letter_7bc0(c);
}

fn initials_take_letter_7bc0(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB6_7BC0, 0xFFB6_7C60);  // initials_wait_release
}

pub fn initials_take_letter_d(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB6_7C50);
}

/// "CUSTOM MULTIPLIERS" draw: adj_digits_9a 6, text FFDE34A0 centred (C0Ch) ...
pub fn adj_custom_mult_draw(c: &mut Ctx) {
    c.a[4] = c.clr();
    c.a[1] = c.movk(0x6);
    if super::call_ptr(c, 0xFFBB_E6C0, 0xFFBB_AA00) {  // adj_digits_9a
        return;
    }
    c.a[8] = c.movi(0xFFDE_34A0);
    c.a[11] = c.movi(0xC0C);
    super::pstk_call(c, 0xFFBB_AA50, 0xFFBB_CE60);  // adj_text_centred
}

pub fn adj_custom_mult_draw_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x202);
    c.a[10] = c.add(c.a[10], 0xF);
    c.a[8] = c.movi(0xFFDE_3530);
    c.a[0] = c.movi(0x1A);
    super::pstk_call(c, 0xFFBB_AB40, 0xFFBB_B4A0);  // adj_num_str
}

pub fn adj_custom_mult_draw_c(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xB);
    c.a[8] = c.movi(0xFFDE_35E0);
    c.a[0] = c.movi(0x1C);
    super::pstk_call(c, 0xFFBB_AC10, 0xFFBB_B4A0);  // adj_num_str
}

pub fn adj_custom_mult_draw_d(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xB);
    c.a[8] = c.movi(0xFFDE_3690);
    c.a[0] = c.movi(0x1B);
    super::pstk_call(c, 0xFFBB_ACE0, 0xFFBB_B4A0);  // adj_num_str
}

pub fn adj_custom_mult_draw_e(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xB);
    c.a[8] = c.movi(0xFFDE_3740);
    c.a[0] = c.movi(0x1D);
    super::pstk_call(c, 0xFFBB_ADB0, 0xFFBB_B4A0);  // adj_num_str
}

pub fn adj_custom_mult_draw_f(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xB);
    c.a[8] = c.movi(0xFFDE_37F0);
    c.a[0] = c.movi(0x1E);
    super::pstk_call(c, 0xFFBB_AE80, 0xFFBB_B4A0);  // adj_num_str
}

pub fn adj_custom_mult_draw_g(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFBB_AF10);
}

/// test menu: "BOOKKEEPING" title (FFB89400), its items (FFB897A0), diag_menu_pick (FFB89520:
pub fn bookkeeping_menu(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB7_81F0) {
        return;
    }
    c.a[2] = c.movi(0xFFB8_9400);
    c.a[3] = c.movi(0x202);
    super::pstk_call(c, 0xFFB7_8240, 0xFFB7_CEC0);  // menu_title
}

pub fn bookkeeping_menu_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB8_97A0);
    super::pstk_call(c, 0xFFB7_82E0, 0xFFB7_9570);  // menu_layout
}

pub fn bookkeeping_menu_c(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_9520);
    c.a[9] = c.movi(0x1);
    super::pstk_call(c, 0xFFB7_83A0, 0xFFB7_D910);  // diag_menu_pick
}

pub fn bookkeeping_menu_d(c: &mut Ctx) {
    c.cmp(c.a[8], 0x1);
    if c.cc(Cc::Ne) {
        return bookkeeping_menu_88f0(c);
    }
    bookkeeping_menu_8440(c);
}

fn bookkeeping_menu_8440(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB7_8470) {
        return;
    }
    c.a[2] = c.movi(0xFFB8_9500);
    c.a[3] = c.movi(0x202);
    super::pstk_call(c, 0xFFB7_84C0, 0xFFB7_CEC0);  // menu_title
}

pub fn bookkeeping_menu_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x010B_A520, 0, c.a[0]);
    c.a[2] = c.movi(0xFFB8_A4A0);
    c.a[0] = c.movi(0x9);
    if c.call(super::cmos::adj_get, 0xFFB7_85F0) {
        return;
    }
    if c.cc(Cc::Ne) {
        return bookkeeping_menu_8630(c);
    }
    c.a[2] = c.movi(0xFFB8_A6E0);
    bookkeeping_menu_8630(c);
}

fn bookkeeping_menu_8630(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[2]);
    super::pstk_call(c, 0xFFB7_8640, 0xFFB7_9570);  // menu_layout
}

pub fn bookkeeping_menu_f(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x010B_A520, 0, c.a[0]);
    c.a[8] = c.movi(0xFFB8_A980);
    c.a[9] = c.movi(0x2);
    super::pstk_call(c, 0xFFB7_8740, 0xFFB7_D910);  // diag_menu_pick
}

pub fn bookkeeping_menu_g(c: &mut Ctx) {
    c.cmp(c.a[8], 0x1);
    if c.cc(Cc::Ne) {
        return bookkeeping_menu_88f0(c);
    }
    c.a[8] = c.movi(0xFFB8_A8F0);
    c.a[9] = c.movi(0xFFB7_BC10);
    c.a[10] = c.movi(0xFFB8_A910);
    super::pstk_call(c, 0xFFB7_8870, 0xFFB8_2800);  // menu_screen
}

pub fn bookkeeping_menu_h(c: &mut Ctx) {
    bookkeeping_menu_8440(c);
}

fn bookkeeping_menu_88f0(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_8910);
}

/// menu_cursor_proc: 10BA460 = A2; with 10BA480 / 10BA490 clear: enter sound, item box 505h, menu_item_text 202h ...
pub fn menu_item_enter(c: &mut Ctx) {
    c.st_(0x010B_A460, 1, c.a[2]);
    c.a[0] = c.ld(0x010B_A480, 0);
    c.a[1] = c.ld(0x010B_A490, 0);
    c.a[1] = c.or(c.a[1], c.a[0]);
    if c.cc(Cc::Ne) {
        return menu_item_enter_ee30(c);
    }
    if super::call_ptr(c, 0xFFB7_EA60, 0xFFB7_EB80) {  // menu_sound_enter
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[1] = c.movi(0x505);
    if super::call_ptr(c, 0xFFB7_F520, 0xFFB7_EBE0) {  // menu_item_box_draw
        return;
    }
    if super::call_ptr(c, 0xFFB8_07D0, 0xFFB7_EC00) {  // menu_item_xy
        return;
    }
    c.a[1] = c.movi(0x202);
    super::pstk_call(c, 0xFFB7_EC20, 0xFFB7_F880);  // menu_item_text
}

pub fn menu_item_enter_b(c: &mut Ctx) {
    c.a[8] = c.ld(0x010B_A460, 1);
    c.a[9] = c.movi(0x8);
    c.a[10] = c.movi(0x2A);
    menu_item_enter_ed00(c);
}

fn menu_item_enter_ed00(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB7_ED50) {
        return;
    }
    menu_item_enter_c(c);
}

pub fn menu_item_enter_c(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[9]);
    if c.cc(Cc::Eq) {
        return menu_item_enter_ed80(c);
    }
    c.a[9] = c.sub(c.a[9], 0x1);
    menu_item_enter_ed80(c);
}

fn menu_item_enter_ed80(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_0740, 0xFFB7_EDA0) {  // menu_input_latch
        return;
    }
    c.a[0] = c.and(c.a[0], c.a[8]);
    if c.cc(Cc::Ne) {
        return menu_item_enter_ed00(c);
    }
    c.a[9] = c.add(c.a[9], 0x1);
    menu_item_enter_edd0(c);
}

fn menu_item_enter_edd0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB7_EE20) {
        return;
    }
    menu_item_enter_d(c);
}

pub fn menu_item_enter_d(c: &mut Ctx) {
    c.a[9] = c.a[9].wrapping_sub(1);
    if c.a[9] != 0 {
        return menu_item_enter_edd0(c);
    }
    menu_item_enter_ee30(c);
}

fn menu_item_enter_ee30(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFFB7_F520, 0xFFB7_EE80) {  // menu_item_box_draw
        return;
    }
    if super::call_ptr(c, 0xFFB8_07D0, 0xFFB7_EEA0) {  // menu_item_xy
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x180, 0);
    super::pstk_call(c, 0xFFB7_EEC0, 0xFFB7_F880);  // menu_item_text
}

pub fn menu_item_enter_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB7_EF80) {
        return;
    }
    menu_item_enter_f(c);
}

pub fn menu_item_enter_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_EFA0);
}

/// adj_digits_b8 4, adj_status_line, adj_number_print FFDE39E0 ...
pub fn adj_coin_draw(c: &mut Ctx) {
    c.a[1] = c.movi(0x4);
    c.a[4] = c.movk(0x5);
    if super::call_ptr(c, 0xFFBB_E710, 0xFFBB_AF70) {  // adj_digits_b8
        return;
    }
    c.a[10] = c.sub(c.a[10], 0x3);
    if super::call_ptr(c, 0xFFBB_C440, 0xFFBB_AFB0) {  // adj_status_line
        return;
    }
    c.a[8] = c.movi(0xFFDE_39E0);
    super::pstk_call(c, 0xFFBB_AFE0, 0xFFBB_B550);  // adj_number_print
}

pub fn adj_coin_draw_b(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xC);
    c.a[2] = c.movi(0xFFDE_4700);
    c.a[0] = c.movi(0x12);
    if c.call(super::cmos::adj_get, 0xFFBB_B0F0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return adj_coin_draw_b130(c);
    }
    c.a[2] = c.movi(0xFFDE_4720);
    adj_coin_draw_b130(c);
}

fn adj_coin_draw_b130(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFDE_3A00);
    super::pstk_call(c, 0xFFBB_B160, 0xFFBB_B550);  // adj_number_print
}

pub fn adj_coin_draw_c(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xC);
    c.a[0] = c.movi(0x11);
    c.a[8] = c.movi(0xFFDE_3A30);
    super::pstk_call(c, 0xFFBB_B240, 0xFFBB_B4A0);  // adj_num_str
}

pub fn adj_coin_draw_d(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xC);
    c.a[0] = c.movi(0xB);
    c.a[8] = c.movi(0xFFDE_3A90);
    super::pstk_call(c, 0xFFBB_B320, 0xFFBB_B4A0);  // adj_num_str
}

pub fn adj_coin_draw_e(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0xC);
    c.a[0] = c.movi(0xC);
    c.a[8] = c.movi(0xFFDE_3AF0);
    super::pstk_call(c, 0xFFBB_B400, 0xFFBB_B4A0);  // adj_num_str
}

pub fn adj_coin_draw_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFBB_B490);
}

/// one per entering side (+210h = side: initials_side_regs picks P1 / P2 values): moves the
pub fn initials_cursor_proc(c: &mut Ctx) {
    c.b[0] = c.movi(0x0007_0070);
    c.b[1] = c.movi(0x0070_7000);
    if super::call_ptr(c, 0xFFB6_70B0, 0xFFB6_7180) {  // initials_side_regs
        return;
    }
    c.a[0] = c.mov(c.b[0]);
    c.st_(c.a[13] + 0x310, 1, c.a[0]);
    c.b[0] = c.movi(0x0187_FF80);
    c.b[1] = c.movi(0x0187_FF88);
    if super::call_ptr(c, 0xFFB6_70B0, 0xFFB6_7230) {  // initials_side_regs
        return;
    }
    c.a[6] = c.mov(c.b[0]);
    c.st_(c.a[13] + 0x2D0, 1, c.a[6]);
    c.a[9] = c.movi(0x0050_005D);
    c.a[0] = c.movi(0x0006_000D);
    c.a[9] = c.subxy(c.a[9], c.a[0]);
    c.a[1] = c.movi(0x0D0D_0000);
    c.st_(c.a[13] + 0x2F0, 1, c.a[1]);
    c.a[2] = c.movi(0x00A8_00A0);
    c.a[11] = c.clr();
    initials_cursor_proc_b(c);
}

pub fn initials_cursor_proc_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB6_7360, 0xFFB6_7670);  // initials_take_letter
}

pub fn initials_cursor_proc_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB6_7DD0, 0xFFB6_73F0) {  // initials_rubout
        return;
    }
    c.st_(c.a[13] + 0x290, 0, c.a[11]);
    c.a[2] = c.add(c.a[2], 0x13);
    initials_cursor_proc_d(c);
}

pub fn initials_cursor_proc_d(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB6_7430, 0xFFB6_7670);  // initials_take_letter
}

pub fn initials_cursor_proc_e(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFB6_7360);
    if super::call_ptr(c, 0xFFB6_7DD0, 0xFFB6_74F0) {  // initials_rubout
        return;
    }
    c.st_(c.a[13] + 0x2A0, 0, c.a[11]);
    c.a[2] = c.add(c.a[2], 0x13);
    super::pstk_call(c, 0xFFB6_7530, 0xFFB6_7670);  // initials_take_letter
}

pub fn initials_cursor_proc_f(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFB6_7430);
    if super::call_ptr(c, 0xFFB6_7DD0, 0xFFB6_75F0) {  // initials_rubout
        return;
    }
    c.st_(c.a[13] + 0x1F0, 0, c.a[11]);
    initials_cursor_proc_7610(c);
}

fn initials_cursor_proc_7610(c: &mut Ctx) {
    loop {
        c.a[0] = c.movi(0x40);
        if c.call(super::process::process_sleep, 0xFFB6_7660) {
            return;
        }
        continue;
    }
}

/// the highlight box at the cursor: 4 blit_queue_add_jr edges (A4: colour F0F0000h)
pub fn initials_box(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x250, 1);
    c.a[2] = c.ld(c.a[13] + 0x1B0, 0);
    c.a[1] = c.ld(c.a[13] + 0x2F0, 1);
    c.a[4] = c.mov(c.a[4]);
    if c.cc(Cc::Eq) {
        return initials_box_88e0(c);
    }
    c.a[1] = c.movi(0x0F0F_0000);
    initials_box_88e0(c);
}

fn initials_box_88e0(c: &mut Ctx) {
    c.a[3] = c.mov(c.a[9]);
    c.mmtm_sp(&[0, 2, 3, 4, 5, 6, 7, 8]);
    c.a[5] = c.movi(0x800C);
    c.a[4] = c.movi(0x0200_0000);
    c.a[7] = c.mov(c.a[3]);
    c.a[8] = c.mov(c.a[2]);
    c.a[2] = c.sll(c.a[2], 0x10);
    c.a[2] = c.movx(c.a[0], c.a[2]);
    c.a[6] = c.mov(c.a[2]);
    if c.call(super::boot::blit_queue_add_jr, 0xFFB6_89F0) {
        return;
    }
    c.a[2] = c.rl_(c.a[2], 0x10);
    c.a[2] = c.movy(c.a[0], c.a[2]);
    c.a[0] = c.mov(c.a[2]);
    if c.call(super::boot::blit_queue_add_jr, 0xFFB6_8A50) {
        return;
    }
    c.a[2] = c.srl(c.a[2], 0x10);
    c.a[2] = c.sll(c.a[2], 0x10);
    c.a[8] = c.rl_(c.a[8], 0x10);
    c.a[2] = c.subxy(c.a[2], c.a[8]);
    c.a[3] = c.addxy(c.a[3], c.a[2]);
    c.a[2] = c.mov(c.a[6]);
    if c.call(super::boot::blit_queue_add_jr, 0xFFB6_8AE0) {
        return;
    }
    c.a[2] = c.zext(c.a[2], 0);
    c.a[2] = c.sub(c.a[2], 0x1);
    c.a[8] = c.rl_(c.a[8], 0x10);
    c.a[8] = c.sub(c.a[8], 0x1);
    c.a[2] = c.subxy(c.a[2], c.a[8]);
    c.a[7] = c.addxy(c.a[7], c.a[2]);
    c.a[3] = c.mov(c.a[7]);
    c.a[2] = c.mov(c.a[0]);
    if c.call(super::boot::blit_queue_add_jr, 0xFFB6_8B90) {
        return;
    }
    c.mmfm_sp(&[0, 2, 3, 4, 5, 6, 7, 8]);
}

/// A4 / A5 = the corners (XY), A0 = line thickness (XY), A9 = colour: 4 fill_rect_queue
pub fn rect_outline(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    c.a[1] = c.mov(c.a[9]);
    c.a[1] = c.sll(c.a[1], 0x10);
    c.a[2] = c.mov(c.a[0]);
    c.a[0] = c.and(c.a[0], 0xFFFF);
    c.a[2] = c.and(c.a[2], 0xFFFF_0000);
    c.a[6] = c.mov(c.a[4]);
    c.a[7] = c.mov(c.a[4]);
    c.a[8] = c.mov(c.a[5]);
    c.a[9] = c.mov(c.a[5]);
    c.a[6] = c.and(c.a[6], 0xFFFF);
    c.a[8] = c.and(c.a[8], 0xFFFF);
    c.a[7] = c.and(c.a[7], 0xFFFF_0000);
    c.a[9] = c.and(c.a[9], 0xFFFF_0000);
    c.a[3] = c.mov(c.a[4]);
    c.a[4] = c.movx(c.a[8], c.a[4]);
    c.a[4] = c.movy(c.a[7], c.a[4]);
    c.a[4] = c.addxy(c.a[4], c.a[2]);
    if super::call_ptr(c, 0xFFB8_1C90, 0xFFB8_1B30) {  // fill_rect_xy
        return;
    }
    c.a[3] = c.movx(c.a[8], c.a[3]);
    c.a[3] = c.subxy(c.a[3], c.a[0]);
    c.a[3] = c.movy(c.a[7], c.a[3]);
    c.a[4] = c.movx(c.a[8], c.a[4]);
    c.a[4] = c.movy(c.a[9], c.a[4]);
    if super::call_ptr(c, 0xFFB8_1C90, 0xFFB8_1BA0) {  // fill_rect_xy
        return;
    }
    c.a[3] = c.movx(c.a[6], c.a[3]);
    c.a[3] = c.movy(c.a[9], c.a[3]);
    c.a[3] = c.subxy(c.a[3], c.a[2]);
    if super::call_ptr(c, 0xFFB8_1C90, 0xFFB8_1BF0) {  // fill_rect_xy
        return;
    }
    c.a[3] = c.movx(c.a[6], c.a[3]);
    c.a[3] = c.movy(c.a[7], c.a[3]);
    c.a[4] = c.movx(c.a[6], c.a[4]);
    c.a[4] = c.addxy(c.a[4], c.a[0]);
    c.a[4] = c.movy(c.a[9], c.a[4]);
    if super::call_ptr(c, 0xFFB8_1C90, 0xFFB8_1C60) {  // fill_rect_xy
        return;
    }
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
}

/// the fourth: game adjustments (adj_verify, FFDE18A0 / FFDE2F20 text)
pub fn test_adjust_menu(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFDE_18A0);
    c.a[14] = c.movi(0x202);
    c.st_(0x010B_A530, 0, c.a[14]);
    test_adjust_menu_b(c);
}

pub fn test_adjust_menu_b(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    if c.call(super::cmos::adj_verify, 0xFFBB_8830) {
        return;
    }
    if c.cc(Cc::Eq) {
        return test_adjust_menu_88b0(c);
    }
    if super::call_ptr(c, 0xFFB9_1220, 0xFFBB_8870) {  // cmos_factory_reset
        return;
    }
    if c.call(super::cmos::adj_verify, 0xFFBB_88A0) {
        return;
    }
    if c.cc(Cc::Ne) {
        return test_adjust_menu_8bc0(c);
    }
    test_adjust_menu_88b0(c);
}

fn test_adjust_menu_88b0(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(0));
    c.st_(c.a[12], 0, c.a[0]);
    if c.call(super::boot::vram_clear, 0xFFBB_8900) {
        return;
    }
    c.a[8] = c.movi(0xFFDE_2F20);
    super::pstk_call(c, 0xFFBB_8930, 0xFFB7_1510);  // text_block_next
}

pub fn test_adjust_menu_c(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[12] + 0x10, 1);
    super::pstk_call(c, 0xFFBB_89C0, 0xFFB7_CE80);  // menu_title_xy
}

pub fn test_adjust_menu_d(c: &mut Ctx) {
    c.a[9] = c.movi(0x101);
    if super::call_ptr(c, 0xFFB7_D440, 0xFFBB_8A80) {  // menu_cursor_box_2
        return;
    }
    c.a[9] = c.ld(c.a[12], 0);
    super::pstk_call(c, 0xFFBB_8A90, 0xFFB7_D910);  // diag_menu_pick
}

pub fn test_adjust_menu_e(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[9]);
    if c.cc(Cc::Eq) {
        return test_adjust_menu_8ba0(c);
    }
    c.st_(c.a[12], 0, c.a[8]);
    c.a[0] = c.ld(c.a[9], 1);
    c.a[7] = c.movi(0xFFBB_88D0);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[7]);
    c.jump = Some(c.a[0]);
}

fn test_adjust_menu_8ba0(c: &mut Ctx) {
    c.a[12] = c.add(c.a[12], 0x10);
    test_adjust_menu_8bc0(c);
}

fn test_adjust_menu_8bc0(c: &mut Ctx) {
    c.a[12] = c.add(c.a[12], 0x20);
    super::pstk_ret(c, 0xFFBB_8C00);
}

/// IN2 bit 4 (event 84): the test menu (seen: test_menu_0.txt frame 602); returns at once if IN2
pub fn test_button(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.and(c.a[0], 0x2000);
    if c.cc(Cc::Ne) {
        return test_button_1950(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

fn test_button_1950(c: &mut Ctx) {
    if c.call(super::sound::sound_send_clear, 0xFFB7_1980) {
        return;
    }
    c.a[0] = c.movi(0x2000);
    test_button_19a0(c);
}

fn test_button_19a0(c: &mut Ctx) {
    loop {
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            continue;
        }
        if super::call_ptr(c, 0xFF81_CEE0, 0xFFB7_19E0) {  // sound_board_init
            return;
        }
        c.a[0] = c.ld(0x0106_0960, 0);
        c.cmp(c.a[0], 0x8);
        if c.cc(Cc::Ne) {
            return test_button_1a70(c);
        }
        return super::jump_ptr(c, 0xFF96_9950);  // process_die
    }
}

fn test_button_1a70(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x010B_A520, 0, c.a[0]);
    if super::call_ptr(c, 0xFFB7_2DA0, 0xFFB7_1AD0) {  // test_mode_start
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x010B_A420, 0, c.a[0]);
    c.st_(0x010B_A430, 0, c.a[0]);
    test_button_b(c);
}

pub fn test_button_b(c: &mut Ctx) {
    c.b[4] = c.clr();
    c.a[8] = c.movi(0xFFB8_67A0);
    super::pstk_call(c, 0xFFB7_1B80, 0xFFB7_C7D0);  // menu_run
}

pub fn test_button_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB7_1C40) {
        return;
    }
    test_button_d(c);
}

pub fn test_button_d(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB7_1C70) {
        return;
    }
    if c.call(super::cmos::adj_verify, 0xFFB7_1CA0) {
        return;
    }
    if super::call_ptr(c, 0xFFB7_C530, 0xFFB7_1CD0) {  // dip_check_nop
        return;
    }
    if c.call(super::cmos::dsw_read_bits, 0xFFB7_1D00) {
        return;
    }
    c.a[0] = c.and(c.a[0], 0x8000);
    if c.cc(Cc::Ne) {
        return test_button_1df0(c);
    }
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.not(c.a[0]);
    c.a[0] = c.and(c.a[0], 0x50);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF81_7C00);  // warm_start
    }
    test_button_1fa0(c);
}

fn test_button_1df0(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB7_25E0);
    if c.call(super::text::text_block_load, 0xFFB7_1E50) {
        return;
    }
    super::pstk_call(c, 0xFFB7_1E50, 0xFFB6_C200);  // text_print
}

pub fn test_button_e(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB7_2920);
    if c.call(super::text::text_block_load, 0xFFB7_1F20) {
        return;
    }
    super::pstk_call(c, 0xFFB7_1F20, 0xFFB6_C200);  // text_print
}

pub fn test_button_f(c: &mut Ctx) {
    test_button_h(c);
}

fn test_button_1fa0(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB7_2760);
    if c.call(super::text::text_block_load, 0xFFB7_2000) {
        return;
    }
    super::pstk_call(c, 0xFFB7_2000, 0xFFB6_C200);  // text_print
}

pub fn test_button_g(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB7_2BB0);
    if c.call(super::text::text_block_load, 0xFFB7_20D0) {
        return;
    }
    super::pstk_call(c, 0xFFB7_20D0, 0xFFB6_C200);  // text_print
}

pub fn test_button_h(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.and(c.a[0], 0xF0FF_F0F0);
    c.st_(0x010B_A4B0, 1, c.a[0]);
    c.a[0] = c.ld(0x0187_FFA0, 1);
    c.a[0] = c.and(c.a[0], 0x1874_0001);
    c.st_(0x010B_A4D0, 1, c.a[0]);
    test_button_2260(c);
}

fn test_button_2260(c: &mut Ctx) {
    loop {
        c.a[0] = c.movi(0x1);
        if c.call(super::process::process_sleep, 0xFFB7_22B0) {
            return;
        }
        if super::call_ptr(c, 0xFFB7_C530, 0xFFB7_22D0) {  // dip_check_nop
            return;
        }
        c.a[0] = c.ld(0x0187_FF80, 1);
        c.a[1] = c.ld(0x010B_A4B0, 1);
        c.a[3] = c.mov(c.a[0]);
        c.a[0] = c.and(c.a[0], 0xF0FF_F0F0);
        c.a[1] = c.and(c.a[1], 0xF0FF_F0F0);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Ne) {
            return test_button_25a0(c);
        }
        c.a[3] = c.ld(0x0187_FFA0, 1);
        c.a[1] = c.ld(0x010B_A4D0, 1);
        c.a[1] = c.and(c.a[1], 0x1874_0000);
        c.a[3] = c.and(c.a[3], 0x1874_0000);
        c.cmp(c.a[3], c.a[1]);
        if c.cc(Cc::Ne) {
            return test_button_25a0(c);
        }
        c.a[3] = c.ld(0x0187_FFA0, 1);
        c.a[1] = c.ld(0x010B_A4D0, 1);
        c.a[1] = c.and(c.a[1], 0x0050_0001);
        c.a[3] = c.and(c.a[3], 0x0050_0001);
        c.cmp(c.a[3], c.a[1]);
        if c.cc(Cc::Ne) {
            return test_button_c(c);
        }
        continue;
    }
}

fn test_button_25a0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_C530, 0xFFB7_25C0) {  // dip_check_nop
        return;
    }
    test_button_1a70(c);
}

/// A0 = item layout: +120h/+130h from it, x margins 28h (Fh with 10BA520), item list (+100h);
pub fn menu_layout(c: &mut Ctx) {
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.st_(c.a[13] + 0x120, 0, c.a[1]);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.st_(c.a[13] + 0x130, 0, c.a[1]);
    c.a[14] = c.movi(0x28);
    c.a[1] = c.ld(0x010B_A520, 0);
    if c.cc(Cc::Eq) {
        return menu_layout_9650(c);
    }
    c.a[14] = c.movi(0xF);
    menu_layout_9650(c);
}

fn menu_layout_9650(c: &mut Ctx) {
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[1] = c.add(c.a[1], c.a[14]);
    c.st_(c.a[13] + 0x140, 0, c.a[1]);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.a[1] = c.sub(c.a[1], c.a[14]);
    c.st_(c.a[13] + 0x150, 0, c.a[1]);
    c.st_(c.a[13] + 0x100, 1, c.a[0]);
    menu_layout_96f0(c);
}

fn menu_layout_96f0(c: &mut Ctx) {
    c.a[14] = c.ld(0x010B_A530, 1);
    c.cmp(c.a[14], 0x0505_0000);
    if c.cc(Cc::Eq) {
        return menu_layout_97a0(c);
    }
    c.a[14] = c.movi(0x0505_0000);
    menu_layout_97d0(c);
}

fn menu_layout_97a0(c: &mut Ctx) {
    c.a[14] = c.movi(0x0606_0000);
    menu_layout_97d0(c);
}

fn menu_layout_97d0(c: &mut Ctx) {
    c.st_(0x010B_A530, 1, c.a[14]);
    super::pstk_call(c, 0xFFB7_9800, 0xFFB7_9AA0);  // menu_layout_item
}

pub fn menu_layout_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x100, 1);
    c.a[0] = c.add(c.a[0], 0x50);
    c.st_(c.a[13] + 0x100, 1, c.a[0]);
    if super::call_ptr(c, 0xFFB7_9950, 0xFFB7_9900) {  // menu_layout_next_y
        return;
    }
    c.a[1] = c.ld(c.a[0], 1);
    if c.cc(Cc::Ne) {
        return menu_layout_96f0(c);
    }
    super::pstk_ret(c, 0xFFB7_9940);
}

/// adjustments 1Fh, 20h, 21h pushed on the process stack ...
pub fn adj_1f_21_push(c: &mut Ctx) {
    c.mmtm_sp(&[0, 8]);
    c.a[0] = c.movi(0x1F);
    if c.call(super::cmos::adj_get, 0xFFB7_74F0) {
        return;
    }
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    c.a[0] = c.movi(0x20);
    if c.call(super::cmos::adj_get, 0xFFB7_7550) {
        return;
    }
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    c.a[0] = c.movi(0x21);
    if c.call(super::cmos::adj_get, 0xFFB7_75B0) {
        return;
    }
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    c.mmfm_sp(&[0, 8]);
    c.st_(0x010B_A4A0, 0, c.a[0]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    let a = c.a[12];
    c.a[12] = c.a[12].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    c.a[9] = c.movi(0xFFB7_7950);
    c.a[10] = c.movi(0xFFB8_FD40);
    super::pstk_call(c, 0xFFB7_7690, 0xFFB8_2800);  // menu_screen
}

pub fn adj_1f_21_push_b(c: &mut Ctx) {
    c.a[1] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x21);
    if c.call(super::cmos::adj_set, 0xFFB7_7770) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFB7_77A0) {
        return;
    }
    c.a[1] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x20);
    if c.call(super::cmos::adj_set, 0xFFB7_7810) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFB7_7840) {
        return;
    }
    c.a[1] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x1F);
    if c.call(super::cmos::adj_set, 0xFFB7_78B0) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFB7_78E0) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_7900);
}

/// B0 = code: "SYSTEM LOCK UP - %d" (5 bad process_kill, 0Ch illegal trap)
pub fn fatal_lockup(c: &mut Ctx) {
    c.b[1] = c.movi(0xFFB6_1830);
    c.b[2] = c.movi(0x22);
    fatal_lockup_b(c);
}

pub fn fatal_lockup_b(c: &mut Ctx) {
    c.st_(0x0106_2DD0, 1, c.b[1]);
    c.st_(0x0106_2240, 1, c.b[0]);
    c.b[0] = c.rl(c.sp);
    c.sp = c.sp.wrapping_add(0x20);
    c.st_(0x0106_2DF0, 1, c.b[0]);
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    c.a[0] = c.mov(c.b[2]);
    c.b[0] = c.ld(0x0106_2240, 1);
    c.cmp(c.b[0], 0x63);
    if c.cc(Cc::Eq) {
        return fatal_lockup_14f0(c);
    }
    if c.call(super::stats::cmos_stat_inc, 0xFFB6_14F0) {
        return;
    }
    fatal_lockup_14f0(c);
}

fn fatal_lockup_14f0(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_7C00);  // warm_start
}

/// "FULL FACTORY RESTORE": adjustments 1Fh-21h kept on the process stack ...
pub fn factory_restore(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F);
    if c.call(super::cmos::adj_get, 0xFFB7_7040) {
        return;
    }
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    c.a[0] = c.movi(0x20);
    if c.call(super::cmos::adj_get, 0xFFB7_70A0) {
        return;
    }
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    c.a[0] = c.movi(0x21);
    if c.call(super::cmos::adj_get, 0xFFB7_7100) {
        return;
    }
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    c.a[8] = c.movi(0xFFB8_DD30);
    c.a[0] = c.movk(0x1);
    super::pstk_call(c, 0xFFB7_7150, 0xFFB7_7480);  // adj_1f_21_push
}

pub fn factory_restore_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB7_71C0, 0xFFB7_7E50);  // audits_clear_all
}

pub fn factory_restore_c(c: &mut Ctx) {
    c.a[1] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x21);
    if c.call(super::cmos::adj_set, 0xFFB7_72A0) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFB7_72D0) {
        return;
    }
    c.a[1] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x20);
    if c.call(super::cmos::adj_set, 0xFFB7_7340) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFB7_7370) {
        return;
    }
    c.a[1] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.movi(0x1F);
    if c.call(super::cmos::adj_set, 0xFFB7_73E0) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFB7_7410) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_7430);
}

/// as menu_input (IN0 187FF80 / 187FF90, IN2 187FFB0 bits) -> A13 +230h, +250h, then menu_items_draw
pub fn menu_input_2(c: &mut Ctx) {
    c.mmtm_sp(&[2]);
    c.a[2] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.ld(0x0187_FF90, 0);
    c.a[0] = c.sll(c.a[0], 0x4);
    c.a[0] = c.or(c.a[0], 0xFFFF_FF0F);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FF90, 0);
    c.a[0] = c.or(c.a[0], 0xFFFF_FF0F);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.srl(c.a[0], 0xC);
    c.a[0] = c.or(c.a[0], 0xFFFF_FFFE);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.srl(c.a[0], 0xA);
    c.a[0] = c.or(c.a[0], 0xFFFF_FFFD);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.or(c.a[0], 0xFFFF_FF8F);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.ld(0x0187_FFB0, 0);
    c.a[0] = c.sll(c.a[0], 0x2);
    c.a[0] = c.or(c.a[0], 0xFFFF_FFEF);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[0] = c.mov(c.a[2]);
    c.mmfm_sp(&[2]);
    c.st_(c.a[13] + 0x230, 1, c.a[0]);
    c.a[0] = c.ld(0x0187_FFA0, 1);
    c.a[0] = c.and(c.a[0], 0x77);
    c.st_(c.a[13] + 0x250, 1, c.a[0]);
    super::pstk_ret(c, 0xFFB7_FE40);
}

/// the yes action of the factory-settings menu_screen (FFB77630): spoils the adjustment checksum (1408B00), adj_verify fails -> cmos_factory_reset, text
pub fn factory_settings_yes(c: &mut Ctx) {
    if c.call(super::cmos::nop_a0, 0xFFB7_7980) {
        return;
    }
    if c.call(super::cmos::adj_checksum_ok, 0xFFB7_79B0) {
        return;
    }
    c.a[0] = c.mov(c.a[1]);
    c.a[7] = c.movi(0x0140_8B00);
    c.a[0] = c.add(c.a[0], 0x1);
    if c.call(super::cmos::cmos_write_word, 0xFFB7_7A30) {
        return;
    }
    if c.call(super::cmos::nop_a0, 0xFFB7_7A60) {
        return;
    }
    if c.call(super::cmos::adj_verify, 0xFFB7_7A90) {
        return;
    }
    if c.cc(Cc::Eq) {
        return factory_settings_yes_c(c);
    }
    if super::call_ptr(c, 0xFFB9_1220, 0xFFB7_7AD0) {  // cmos_factory_reset
        return;
    }
    if c.call(super::cmos::adj_verify, 0xFFB7_7B00) {
        return;
    }
    if c.cc(Cc::Ne) {
        return factory_settings_yes_c(c);
    }
    c.a[8] = c.movi(0xFFB7_7DF0);
    c.a[0] = c.ld(0x010B_A4A0, 0);
    if c.cc(Cc::Eq) {
        return factory_settings_yes_7d20(c);
    }
    c.a[8] = c.movi(0xFFB8_F180);
    if c.call(super::boot::vram_clear, 0xFFB7_7BE0) {
        return;
    }
    c.a[8] = c.movi(0xFFB8_F0B8);
    super::pstk_call(c, 0xFFB7_7C10, 0xFFB7_1510);  // text_block_next
}

pub fn factory_settings_yes_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_7CA0);
}

pub fn factory_settings_yes_c(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_DDE0);
    factory_settings_yes_7d20(c);
}

fn factory_settings_yes_7d20(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB7_7D50) {
        return;
    }
    super::pstk_call(c, 0xFFB7_7D50, 0xFFB8_2D60);  // menu_footer_text
}

pub fn factory_settings_yes_d(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_7DE0);
}

/// test menu: vram_clear, proc +100h = A9, title block FFB83870, the list A8, menu loop
pub fn menu_screen(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB8_2830) {
        return;
    }
    c.st_(c.a[13] + 0x100, 1, c.a[9]);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[10]);
    if super::call_ptr(c, 0xFFB8_2E80, 0xFFB8_2880) {  // menu_frame
        return;
    }
    c.a[2] = c.mov(c.a[8]);
    c.a[8] = c.movi(0xFFB8_3870);
    if c.call(super::text::text_block_load, 0xFFB8_28F0) {
        return;
    }
    c.a[8] = c.mov(c.a[2]);
    super::pstk_call(c, 0xFFB8_2900, 0xFFB9_A070);  // text_print_2
}

pub fn menu_screen_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_3930);
    super::pstk_call(c, 0xFFB8_29A0, 0xFFB7_1510);  // text_block_next
}

pub fn menu_screen_c(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_AB60);
    c.a[9] = c.movi(0x2);
    super::pstk_call(c, 0xFFB8_2A60, 0xFFB7_D910);  // diag_menu_pick
}

pub fn menu_screen_d(c: &mut Ctx) {
    c.cmp(c.a[8], 0x1);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFB8_2CF0);
    }
    if c.call(super::boot::vram_clear, 0xFFB8_2B30) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x100, 1);
    c.a[7] = c.movi(0xFFB8_2BA0);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[7]);
    c.jump = Some(c.a[0]);
}

/// an item's text box (text width, centred for text_draw_1), colour A1
pub fn menu_item_box_draw(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 3, 4, 5, 6, 7, 8]);
    c.mmtm_sp(&[1]);
    if super::call_ptr(c, 0xFFB8_07D0, 0xFFB7_F580) {  // menu_item_xy
        return;
    }
    if super::call_ptr(c, 0xFFB7_F9A0, 0xFFB7_F5A0) {  // menu_text_args
        return;
    }
    if c.call(super::text::text_line_width, 0xFFB7_F5D0) {
        return;
    }
    c.a[3] = c.ld(c.a[13] + 0x150, 0);
    c.a[6] = c.ld(c.a[13] + 0x130, 1);
    c.a[6] = c.ld(c.a[6] + 0x20, 1);
    c.cmp(c.a[6], 0xFFB6_C330);
    if c.cc(Cc::Ne) {
        return menu_item_box_draw_f6d0(c);
    }
    c.a[7] = c.ld(c.a[13] + 0x1C0, 0);
    c.a[4] = c.mov(c.a[7]);
    c.a[4] = c.srl(c.a[4], 0x1);
    c.a[3] = c.sub(c.a[3], c.a[4]);
    menu_item_box_draw_f720(c);
}

fn menu_item_box_draw_f6d0(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[13] + 0x1B0, 0);
    c.a[3] = c.sub(c.a[3], c.a[4]);
    c.a[4] = c.sll(c.a[4], 0x1);
    c.a[7] = c.add(c.a[7], c.a[4]);
    menu_item_box_draw_f720(c);
}

fn menu_item_box_draw_f720(c: &mut Ctx) {
    c.a[3] = c.sub(c.a[3], 0x1);
    if super::call_ptr(c, 0xFFB8_1120, 0xFFB7_F760) {  // menu_item_ptr
        return;
    }
    c.a[6] = c.ld(c.a[13] + 0x1A0, 0);
    c.a[5] = c.add(c.a[5], c.a[6]);
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[3] = c.add(c.a[3], c.a[5]);
    c.a[4] = c.ld(c.a[13] + 0x190, 0);
    c.a[4] = c.sll(c.a[4], 0x10);
    c.a[4] = c.add(c.a[4], c.a[7]);
    c.mmfm_sp(&[1]);
    c.a[1] = c.sll(c.a[1], 0x10);
    if super::call_ptr(c, 0xFF96_A840, 0xFFB7_F850) {  // fill_rect_queue
        return;
    }
    c.mmfm_sp(&[0, 1, 3, 4, 5, 6, 7, 8]);
}

/// FFB79A10, then the item's +20h handler (trc_FFB7A590, audit_time_line ...) or cmos_stat_get(+40h) -> FFB7A3B0
pub fn menu_layout_item(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_9A10, 0xFFB7_9AC0) {  // audit_mark_clear
        return;
    }
    c.a[3] = c.ld(c.a[13] + 0x100, 1);
    c.a[4] = c.ld(c.a[3] + 0x20, 1);
    if c.cc(Cc::Eq) {
        return menu_layout_item_9b60(c);
    }
    c.a[7] = c.movi(0xFFB7_9C30);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[7]);
    c.jump = Some(c.a[4]);
}

fn menu_layout_item_9b60(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[3] + 0x40, 0);
    if c.call(super::stats::cmos_stat_get, 0xFFB7_9BB0) {
        return;
    }
    c.a[3] = c.mov(c.a[1]);
    super::pstk_call(c, 0xFFB7_9BC0, 0xFFB7_A3B0);  // audit_value_print
}

pub fn menu_layout_item_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_A210);
    c.a[14] = c.ld(0x010B_A520, 0);
    if c.cc(Cc::Eq) {
        return menu_layout_item_9cd0(c);
    }
    c.a[8] = c.movi(0xFFB8_A2D0);
    menu_layout_item_9cd0(c);
}

fn menu_layout_item_9cd0(c: &mut Ctx) {
    if c.call(super::text::text_block_load, 0xFFB7_9D00) {
        return;
    }
    c.a[5] = c.ld(0x010B_A530, 1);
    c.a[3] = c.ld(c.a[13] + 0x100, 1);
    c.a[8] = c.ld(c.a[3], 1);
    super::pstk_call(c, 0xFFB7_9D70, 0xFFB7_9E10);  // audit_line_draw
}

pub fn menu_layout_item_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_9E00);
}

/// test menu "GENERAL SOUNDS" (FFB87D00: "SOUND IRQ NOT DETECTED" / "... FUNCTIONAL", lists)
pub fn sound_test_menu(c: &mut Ctx) {
    c.a[3] = c.clr();
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFB7_6820) {
        return;
    }
    sound_test_menu_b(c);
}

pub fn sound_test_menu_b(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB7_6850) {
        return;
    }
    c.a[2] = c.movi(0xFFB8_7D00);
    c.a[3] = c.movi(0x707);
    super::pstk_call(c, 0xFFB7_68A0, 0xFFB7_CEC0);  // menu_title
}

pub fn sound_test_menu_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_2E80, 0xFFB7_6940) {  // menu_frame
        return;
    }
    c.a[0] = c.movi(0xFE00);
    c.st_(0x0168_0000, 0, c.a[0]);
    c.a[14] = c.movi(0x8);
    sound_test_menu_69c0(c);
}

fn sound_test_menu_69c0(c: &mut Ctx) {
    loop {
        c.a[14] = c.a[14].wrapping_sub(1);
        if c.a[14] != 0 {
            continue;
        }
        c.a[0] = c.movi(0xFF00);
        c.st_(0x0168_0000, 0, c.a[0]);
        c.a[14] = c.movi(0x8);
        return sound_test_menu_6a50(c);
    }
}

fn sound_test_menu_6a50(c: &mut Ctx) {
    loop {
        c.a[14] = c.a[14].wrapping_sub(1);
        if c.a[14] != 0 {
            continue;
        }
        return sound_test_menu_6c00(c);
    }
}

fn sound_test_menu_6c00(c: &mut Ctx) {
    if c.call(super::boot::sound_reset_pulse, 0xFFB7_6C30) {
        return;
    }
    c.a[8] = c.movi(0xFFB8_8120);
    super::pstk_call(c, 0xFFB7_6C60, 0xFFB7_1510);  // text_block_next
}

pub fn sound_test_menu_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB7_C130);  // diag_menu_main
}

/// adj_custom_mark, value + the step (A8 +B0h), adj_value_bcd, FFBBE470 ...
pub fn adj_value_up(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3]);
    if super::call_ptr(c, 0xFFBB_9610, 0xFFBB_9920) {  // adj_custom_mark
        return;
    }
    if c.cc(Cc::Eq) {
        return adj_value_up_b(c);
    }
    c.a[3] = c.mov(c.a[0]);
    c.a[1] = c.ld(c.a[8] + 0xB0, 1);
    if super::call_ptr(c, 0xFFBB_9D40, 0xFFBB_9980) {  // adj_value_bin
        return;
    }
    c.a[0] = c.add(c.a[0], c.a[1]);
    adj_value_up_b(c);
}

pub fn adj_value_up_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFBB_9E70, 0xFFBB_99B0) {  // adj_value_bcd
        return;
    }
    if super::call_ptr(c, 0xFFBB_E470, 0xFFBB_99D0) {  // adj_value_clamp
        return;
    }
    c.a[1] = c.ld(c.a[8] + 0xD0, 1);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Ne) {
        return adj_value_up_9a20(c);
    }
    c.a[0] = c.clr();
    adj_value_up_9a20(c);
}

fn adj_value_up_9a20(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[2]);
    if c.call(super::cmos::adj_set, 0xFFBB_9A70) {
        return;
    }
    c.cmp(c.a[3], c.a[1]);
    if c.cc(Cc::Eq) {
        return adj_value_up_9b10(c);
    }
    if super::call_ptr(c, 0xFFBB_9BD0, 0xFFBB_9AB0) {  // adj_side_effects
        return;
    }
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return adj_value_up_9b10(c);
    }
    if super::call_ptr(c, 0xFFB9_83A0, 0xFFBB_9B10) {  // coin_cmos_checksum_spoil
        return;
    }
    adj_value_up_9b10(c);
}

fn adj_value_up_9b10(c: &mut Ctx) {
    if c.call(super::cmos::nop_a0, 0xFFBB_9B40) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFBB_9B70) {
        return;
    }
    if c.call(super::cmos::nop_a0, 0xFFBB_9BA0) {
        return;
    }
    c.mmfm_sp(&[0, 1, 2, 3]);
}

/// the reverse (A0-A4 -> record A7)
pub fn streak_entry_write(c: &mut Ctx) {
    c.mmtm_sp(&[3, 4]);
    if super::call_ptr(c, 0xFFB6_C150, 0xFFB6_B050) {  // streak_byte_put
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    if super::call_ptr(c, 0xFFB6_C0E0, 0xFFB6_B080) {  // streak_byte_put_a1
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    if super::call_ptr(c, 0xFFB6_C0B0, 0xFFB6_B0B0) {  // streak_byte_put_a2
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    if super::call_ptr(c, 0xFFB6_C080, 0xFFB6_B0E0) {  // streak_byte_put_a3
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[3] = c.srl(c.a[3], 0x8);
    if super::call_ptr(c, 0xFFB6_C080, 0xFFB6_B120) {  // streak_byte_put_a3
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    if super::call_ptr(c, 0xFFB6_C050, 0xFFB6_B150) {  // streak_byte_put_a4
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[4] = c.srl(c.a[4], 0x8);
    if super::call_ptr(c, 0xFFB6_C050, 0xFFB6_B190) {  // streak_byte_put_a4
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[4] = c.srl(c.a[4], 0x8);
    if super::call_ptr(c, 0xFFB6_C050, 0xFFB6_B1D0) {  // streak_byte_put_a4
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[4] = c.srl(c.a[4], 0x8);
    if super::call_ptr(c, 0xFFB6_C050, 0xFFB6_B210) {  // streak_byte_put_a4
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[4] = c.srl(c.a[4], 0x8);
    c.mmfm_sp(&[3, 4]);
}

/// cursor at menu_item_xy of item +1E0h
pub fn menu_cursor_place(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 8]);
    c.a[0] = c.mov(c.a[13]);
    c.a[0] = c.add(c.a[0], 0x130);
    c.st_(c.a[0], 1, c.a[8]);
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[8] = c.add(c.a[8], 0x70);
    c.a[2] = c.movi(0x9);
    menu_cursor_place_f050(c);
}

fn menu_cursor_place_f050(c: &mut Ctx) {
    loop {
        let a = c.a[8];
        c.a[8] = c.a[8].wrapping_add(c.fsize(0));
        c.a[1] = c.ld(a, 0);
        c.st_(c.a[0], 0, c.a[1]);
        c.a[0] = c.a[0].wrapping_add(c.fsize(0));
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] != 0 {
            continue;
        }
        c.st_(c.a[13] + 0x1E0, 1, c.a[8]);
        c.a[0] = c.clr();
        return menu_cursor_place_f0b0(c);
    }
}

fn menu_cursor_place_f0b0(c: &mut Ctx) {
    loop {
        c.a[0] = c.add(c.a[0], 0x1);
        if super::call_ptr(c, 0xFFB8_07D0, 0xFFB7_F0E0) {  // menu_item_xy
            return;
        }
        c.a[2] = c.mov(c.a[2]);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[0] = c.sub(c.a[0], 0x1);
        c.st_(c.a[13] + 0x200, 0, c.a[0]);
        c.a[9] = c.mov(c.a[9]);
        if c.cc(Cc::Eq) {
            return menu_cursor_place_f180(c);
        }
        c.cmp(c.a[9], c.a[0]);
        if c.cc(Cc::Hi) {
            return menu_cursor_place_f180(c);
        }
        c.a[0] = c.mov(c.a[9]);
        return menu_cursor_place_f180(c);
    }
}

fn menu_cursor_place_f180(c: &mut Ctx) {
    c.st_(c.a[13] + 0x210, 0, c.a[0]);
    c.mmfm_sp(&[0, 1, 2, 3, 8]);
}

/// number at x DCh, line A10 (font FFB63650, colour 2020000h) ...
pub fn adj_number_print(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[3]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[6]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[9]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[10]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[11]); c.wl(a, v); }
    c.a[5] = c.movi(0x0202_0000);
    c.a[11] = c.movi(0xFFB6_3650);
    c.a[9] = c.movi(0xDC);
    c.a[3] = c.mov(c.a[10]);
    c.a[3] = c.sll(c.a[3], 0x10);
    c.a[9] = c.movy(c.a[3], c.a[9]);
    c.a[10] = c.movi(0x1);
    c.a[0] = c.clr();
    if c.call(super::text::text_format, 0xFFBB_B690) {
        return;
    }
    super::pstk_call(c, 0xFFBB_B690, 0xFFB6_C2E0);  // text_draw_0
}

pub fn adj_number_print_b(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[2]);
    c.a[9] = c.movi(0x174);
    c.a[9] = c.movy(c.a[3], c.a[9]);
    if c.call(super::text::text_format, 0xFFBB_B770) {
        return;
    }
    super::pstk_call(c, 0xFFBB_B770, 0xFFB6_C380);  // text_draw_2
}

pub fn adj_number_print_c(c: &mut Ctx) {
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[6] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[3] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::pstk_ret(c, 0xFFBB_B820);
}

/// adjustments and audits set to defaults (pages 1408000 / 1408B20), streak_table_defaults
pub fn cmos_factory_reset(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 7]);
    if c.call(super::cmos::nop_a0, 0xFFB9_1260) {
        return;
    }
    if super::call_ptr(c, 0xFFB9_83A0, 0xFFB9_1290) {  // coin_cmos_checksum_spoil
        return;
    }
    if c.call(super::cmos::cmos_page_adj, 0xFFB9_12B0) {
        return;
    }
    c.a[1] = c.movi(0xFFB9_15B0);
    c.a[7] = c.movi(0x0140_8000);
    c.a[2] = c.movi(0x1E);
    cmos_factory_reset_1330(c);
}

fn cmos_factory_reset_1330(c: &mut Ctx) {
    loop {
        let a = c.a[1];
        c.a[1] = c.a[1].wrapping_add(c.fsize(1));
        c.a[0] = c.ld(a, 1);
        if super::call_ptr(c, 0xFFB9_2070, 0xFFB9_1370) {  // cmos_write_long_40
            return;
        }
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] != 0 {
            continue;
        }
        if c.call(super::cmos::adj_fix_checksum, 0xFFB9_13A0) {
            return;
        }
        c.a[7] = c.movi(0x0140_8B20);
        c.a[1] = c.movi(0xFFB8_42D0);
        c.a[2] = c.movi(0x1E);
        return cmos_factory_reset_1420(c);
    }
}

fn cmos_factory_reset_1420(c: &mut Ctx) {
    loop {
        c.a[0] = c.ldb(c.a[1]);
        if c.call(super::cmos::cmos_poke_byte_next, 0xFFB9_1460) {
            return;
        }
        c.a[1] = c.add(c.a[1], 0x8);
        c.a[0] = c.mov(c.a[0]);
        if c.cc(Cc::Eq) {
            return cmos_factory_reset_14b0(c);
        }
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] != 0 {
            continue;
        }
        return cmos_factory_reset_14b0(c);
    }
}

fn cmos_factory_reset_14b0(c: &mut Ctx) {
    if c.call(super::cmos::nop_a0, 0xFFB9_14D0) {
        return;
    }
    if super::call_ptr(c, 0xFFB6_B300, 0xFFB9_1500) {  // streak_table_defaults
        return;
    }
    c.mmfm_sp(&[0, 1, 2, 7]);
}

/// 10BA4B0 = 187FF80 & 247070h, 10BA4D0 = 187FFA0 & 77h (switch test)
pub fn test_inputs_latch(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.and(c.a[0], 0x0024_7070);
    c.st_(0x010B_A4B0, 1, c.a[0]);
    c.a[0] = c.ld(0x0187_FFA0, 1);
    c.a[0] = c.and(c.a[0], 0x77);
    c.st_(0x010B_A4D0, 1, c.a[0]);
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFB7_C320) {
        return;
    }
    test_inputs_latch_b(c);
}

pub fn test_inputs_latch_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_C530, 0xFFB7_C340) {  // dip_check_nop
        return;
    }
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.and(c.a[0], 0x0024_7070);
    c.a[1] = c.ld(0x010B_A4B0, 1);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Ne) {
        return test_inputs_latch_c500(c);
    }
    c.a[0] = c.ld(0x0187_FFA0, 1);
    c.a[1] = c.ld(0x010B_A4D0, 1);
    c.a[0] = c.and(c.a[0], 0x77);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Ne) {
        return test_inputs_latch_c500(c);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB7_C4F0) {
        return;
    }
    test_inputs_latch_c(c);
}

pub fn test_inputs_latch_c(c: &mut Ctx) {
    test_inputs_latch_b(c);
}

fn test_inputs_latch_c500(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_C520);
}

/// text at x CBh centred (menu_centre_x), line A10, colour A11 (font FFB63650) ...
pub fn adj_text_centred(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[6]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[9]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[10]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[11]); c.wl(a, v); }
    c.a[5] = c.mov(c.a[11]);
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[11] = c.movi(0xFFB6_3650);
    c.a[9] = c.movi(0xCB);
    if super::call_ptr(c, 0xFFBB_DA20, 0xFFBB_CF20) {  // menu_centre_x
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    c.a[0] = c.sll(c.a[0], 0x10);
    c.a[9] = c.movy(c.a[0], c.a[9]);
    c.a[10] = c.movi(0x1);
    c.a[0] = c.clr();
    if c.call(super::text::text_format, 0xFFBB_CFB0) {
        return;
    }
    super::pstk_call(c, 0xFFBB_CFB0, 0xFFB6_C330);  // text_draw_1
}

pub fn adj_text_centred_b(c: &mut Ctx) {
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[9] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[6] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::pstk_ret(c, 0xFFBB_D060);
}

pub fn adj_text_centred_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_1F40, 0xFFBB_D0A0) {  // menu_rect_clear
        return;
    }
    c.a[8] = c.mov(c.a[1]);
    c.a[7] = c.movi(0xFFBB_D120);
    if c.call(super::misc::process_create_same, 0xFFBB_D110) {
        return;
    }
}

/// adj_draw_value; above +90h: text FFDE3B70, else (value - +70h) * 20h into +120h's list ...
pub fn adj_draw_scale(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFBB_E0C0, 0xFFBB_DE00) {  // adj_draw_value
        return;
    }
    c.a[1] = c.ld(c.a[8] + 0x90, 1);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Ls) {
        return adj_draw_scale_de80(c);
    }
    c.a[2] = c.movi(0xFFDE_3B70);
    adj_draw_scale_e000(c);
}

fn adj_draw_scale_de80(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x70, 1);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[1] = c.movi(0x20);
    c.a[1] = c.mpyu(c.a[0], c.a[1]) as u32;
    c.a[0] = c.ld(c.a[8] + 0x120, 1);
    c.cmp(c.a[8], 0xFFDE_1740);
    if c.cc(Cc::Ne) {
        return adj_draw_scale_dfe0(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if super::call_ptr(c, 0xFFBB_C670, 0xFFBB_DF80) {  // dip_test_mode
        return;
    }
    c.mmfm_sp(&[0]);
    if c.cc(Cc::Ne) {
        return adj_draw_scale_dfe0(c);
    }
    c.a[0] = c.movi(0xFFDE_46C0);
    adj_draw_scale_dfe0(c);
}

fn adj_draw_scale_dfe0(c: &mut Ctx) {
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[2] = c.ld(c.a[0], 1);
    adj_draw_scale_e000(c);
}

fn adj_draw_scale_e000(c: &mut Ctx) {
    c.a[10] = c.sub(c.a[10], 0x4);
    super::pstk_call(c, 0xFFBB_E020, 0xFFBB_E190);  // adj_value_text
}

pub fn adj_draw_scale_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFBB_E0B0);
}

/// A0-A4 = a record: written at the first empty entry or the first with fewer wins (the
pub fn streak_insert(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5, 8]);
    c.a[5] = c.mov(c.a[0]);
    c.a[6] = c.mov(c.a[1]);
    c.a[8] = c.mov(c.a[2]);
    c.a[9] = c.mov(c.a[3]);
    c.a[10] = c.mov(c.a[4]);
    c.a[7] = c.movi(0x0140_C000);
    streak_insert_a9e0(c);
}

fn streak_insert_a9e0(c: &mut Ctx) {
    loop {
        if c.call(super::attract::streak_entry_read, 0xFFB6_AA00) {
            return;
        }
        if c.cc(Cc::Eq) {
            return streak_insert_aac0(c);
        }
        c.cmp(c.a[3], c.a[9]);
        if c.cc(Cc::Lo) {
            return streak_insert_aaa0(c);
        }
        c.a[7] = c.add(c.a[7], 0x90);
        c.cmp(c.a[7], 0x0140_C870);
        if c.cc(Cc::Lo) {
            continue;
        }
        return streak_insert_ab30(c);
    }
}

fn streak_insert_aaa0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB6_AB60, 0xFFB6_AAC0) {  // streak_shift_down
        return;
    }
    streak_insert_aac0(c);
}

fn streak_insert_aac0(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[5]);
    c.a[1] = c.mov(c.a[6]);
    c.a[2] = c.mov(c.a[8]);
    c.a[3] = c.mov(c.a[9]);
    c.a[4] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFFB6_B010, 0xFFB6_AB30) {  // streak_entry_write
        return;
    }
    streak_insert_ab30(c);
}

fn streak_insert_ab30(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5, 8]);
}

/// A0 against the item's limits (+70h max, +90h min; +110h bit 0: wrap) ...
pub fn adj_value_clamp(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3]);
    c.a[1] = c.ld(c.a[8] + 0x70, 1);
    c.a[2] = c.ld(c.a[8] + 0x90, 1);
    c.a[3] = c.ld(c.a[8] + 0x110, 0);
    c.btst(c.a[3], 0x0);
    if c.cc(Cc::Ne) {
        return adj_value_clamp_e5c0(c);
    }
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Hs) {
        return adj_value_clamp_e540(c);
    }
    adj_value_clamp_e530(c);
}

fn adj_value_clamp_e530(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[1]);
    adj_value_clamp_e540(c);
}

fn adj_value_clamp_e540(c: &mut Ctx) {
    c.cmp(c.a[0], 0x9000_0000);
    if c.cc(Cc::Hi) {
        return adj_value_clamp_e530(c);
    }
    c.cmp(c.a[0], c.a[2]);
    if c.cc(Cc::Ls) {
        return adj_value_clamp_e640(c);
    }
    adj_value_clamp_e5a0(c);
}

fn adj_value_clamp_e5a0(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[2]);
    adj_value_clamp_e640(c);
}

fn adj_value_clamp_e5c0(c: &mut Ctx) {
    c.cmp(c.a[0], 0x9000_0000);
    if c.cc(Cc::Hi) {
        return adj_value_clamp_e5a0(c);
    }
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Lo) {
        return adj_value_clamp_e5a0(c);
    }
    c.cmp(c.a[0], c.a[2]);
    if c.cc(Cc::Hi) {
        return adj_value_clamp_e530(c);
    }
    adj_value_clamp_e640(c);
}

fn adj_value_clamp_e640(c: &mut Ctx) {
    c.mmfm_sp(&[1, 2, 3]);
}

/// at x D4h (A4 = 0): A1 = 2 -> 8 digits ... (adj_draw_value)
pub fn adj_digits(c: &mut Ctx) {
    c.mmtm_sp(&[0, 4, 5, 9]);
    c.a[10] = c.movi(0xD4);
    c.a[4] = c.clr();
    adj_digits_b(c);
}

pub fn adj_digits_b(c: &mut Ctx) {
    c.cmp(c.a[1], 0x2);
    if c.cc(Cc::Ne) {
        return adj_digits_e800(c);
    }
    c.a[5] = c.movk(0x8);
    adj_digits_e830(c);
}

fn adj_digits_e800(c: &mut Ctx) {
    c.a[5] = c.movi(0xC);
    c.a[5] = c.mpyu(c.a[1], c.a[5]) as u32;
    adj_digits_e830(c);
}

fn adj_digits_e830(c: &mut Ctx) {
    c.a[5] = c.add(c.a[5], c.a[4]);
    c.a[5] = c.add(c.a[5], 0x12);
    c.a[4] = c.mov(c.a[10]);
    c.a[4] = c.sll(c.a[4], 0x10);
    c.a[4] = c.add(c.a[4], 0xCB);
    c.a[5] = c.add(c.a[5], c.a[10]);
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[5] = c.add(c.a[5], 0x185);
    c.a[10] = c.add(c.a[10], 0xB);
    c.a[9] = c.movi(0x505);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFBB_E960) {  // menu_box
        return;
    }
    c.mmfm_sp(&[0, 4, 5, 9]);
}

/// (unless 187FF80 bits 1 and 9 are set) clear, then the 15 defaults from FFB6B570 ("MK4"
pub fn streak_table_defaults(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.btst(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return streak_table_defaults_b390(c);
    }
    c.btst(c.a[0], 0x9);
    if c.cc(Cc::Eq) {
        return streak_table_defaults_b390(c);
    }
}

fn streak_table_defaults_b390(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB6_A600, 0xFFB6_B3B0) {  // streak_table_clear
        return;
    }
    if c.call(super::cmos::cmos_page_c0, 0xFFB6_B3D0) {
        return;
    }
    c.a[8] = c.movi(0xFFB6_B570);
    streak_table_defaults_b400(c);
}

fn streak_table_defaults_b400(c: &mut Ctx) {
    loop {
        let a = c.a[8];
        c.a[8] = c.a[8].wrapping_add(c.fsize(0));
        c.a[0] = c.ld(a, 0);
        c.a[0] = c.sub(c.a[0], 0x41);
        let a = c.a[8];
        c.a[8] = c.a[8].wrapping_add(c.fsize(0));
        c.a[1] = c.ld(a, 0);
        c.a[1] = c.sub(c.a[1], 0x41);
        let a = c.a[8];
        c.a[8] = c.a[8].wrapping_add(c.fsize(0));
        c.a[2] = c.ld(a, 0);
        c.a[2] = c.sub(c.a[2], 0x41);
        let a = c.a[8];
        c.a[8] = c.a[8].wrapping_add(c.fsize(0));
        c.a[3] = c.ld(a, 0);
        c.a[4] = c.clr();
        if super::call_ptr(c, 0xFFB6_A940, 0xFFB6_B4E0) {  // streak_insert
            return;
        }
        c.cmp(c.a[8], 0xFFB6_B930);
        if c.cc(Cc::Ne) {
            continue;
        }
        if super::call_ptr(c, 0xFFB6_B930, 0xFFB6_B540) {  // streak_sum_update
            return;
        }
        if c.call(super::cmos::cmos_page_0_ret, 0xFFB6_B560) {
            return;
        }
        return;
    }
}

/// "... SOUNDS": sound_send_clear, 10BA480 (menu_count_extra) ...
pub fn sound_list_test(c: &mut Ctx) {
    if c.call(super::sound::sound_send_clear, 0xFFB7_6D30) {
        return;
    }
    c.a[3] = c.ld(0x010B_A480, 0);
    if super::call_ptr(c, 0xFFB7_6720, 0xFFB7_6D80) {  // menu_count_extra
        return;
    }
    c.cmp(c.a[3], 0x5);
    if c.cc(Cc::Ls) {
        return sound_list_test_6dd0(c);
    }
    c.a[3] = c.movk(0x1);
    sound_list_test_6dd0(c);
}

fn sound_list_test_6dd0(c: &mut Ctx) {
    c.st_(0x010B_A480, 0, c.a[3]);
    c.a[0] = c.movi(0xFFB8_41B0);
    c.a[3] = c.sub(c.a[3], 0x1);
    c.a[3] = c.sll(c.a[3], 0x4);
    c.a[0] = c.add(c.a[0], c.a[3]);
    c.a[3] = c.ld(c.a[0], 0);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[3]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB7_6ED0) {
        return;
    }
    sound_list_test_b(c);
}

pub fn sound_list_test_b(c: &mut Ctx) {
    c.a[3] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    if c.call(super::boot::sound_send, 0xFFB7_6F20) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x010B_A450, 0, c.a[0]);
    super::pstk_ret(c, 0xFFB7_6F80);
}

/// item +210h's text (menu_item_text) highlighted
pub fn menu_item_draw(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_07D0, 0xFFB7_F1F0) {  // menu_item_xy
        return;
    }
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Eq) {
        return menu_item_draw_c(c);
    }
    c.a[1] = c.ld(c.a[13] + 0x180, 0);
    super::pstk_call(c, 0xFFB7_F230, 0xFFB7_F880);  // menu_item_text
}

pub fn menu_item_draw_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_F2C0);
}

pub fn menu_item_draw_c(c: &mut Ctx) {
    c.a[1] = c.movi(0x202);
    if super::call_ptr(c, 0xFFB7_F520, 0xFFB7_F310) {  // menu_item_box_draw
        return;
    }
    if super::call_ptr(c, 0xFFB8_07D0, 0xFFB7_F330) {  // menu_item_xy
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x1D0, 0);
    super::pstk_call(c, 0xFFB7_F350, 0xFFB7_F880);  // menu_item_text
}

pub fn menu_item_draw_d(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_F3E0);
}

/// box FFBBE990 at 4Dh, text FFDE2E60 and the item's help (+140h) ...
pub fn adj_help_text(c: &mut Ctx) {
    c.a[2] = c.mov(c.a[8]);
    c.a[4] = c.movi(0x004D_0000);
    c.a[4] = c.add(c.a[4], 0x5);
    c.a[5] = c.movi(0x0080_0000);
    c.a[5] = c.add(c.a[5], 0xC6);
    if super::call_ptr(c, 0xFFBB_E990, 0xFFBB_A800) {  // adj_box_202
        return;
    }
    c.a[8] = c.movi(0xFFDE_2E60);
    if c.call(super::text::text_block_load, 0xFFBB_A860) {
        return;
    }
    c.a[8] = c.ld(c.a[2] + 0x140, 1);
    super::pstk_call(c, 0xFFBB_A880, 0xFFB9_A070);  // text_print_2
}

pub fn adj_help_text_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFDE_2D40);
    super::pstk_call(c, 0xFFBB_A920, 0xFFB7_1510);  // text_block_next
}

pub fn adj_help_text_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFBB_A9B0);
}

/// text at x CBh centred, line A10, from A2 ...
pub fn adj_value_text(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[8]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[10]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[11]); c.wl(a, v); }
    c.a[5] = c.mov(c.a[11]);
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[9] = c.movi(0xCB);
    if super::call_ptr(c, 0xFFBB_DA20, 0xFFBB_E220) {  // menu_centre_x
        return;
    }
    c.a[10] = c.sll(c.a[10], 0x10);
    c.a[9] = c.movy(c.a[10], c.a[9]);
    c.a[8] = c.mov(c.a[2]);
    c.a[0] = c.clr();
    c.a[10] = c.movi(0x1);
    c.a[11] = c.movi(0xFFB6_3650);
    if c.call(super::text::text_format, 0xFFBB_E2E0) {
        return;
    }
    super::pstk_call(c, 0xFFBB_E2E0, 0xFFB6_C330);  // text_draw_1
}

pub fn adj_value_text_b(c: &mut Ctx) {
    c.a[11] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[10] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::pstk_ret(c, 0xFFBB_E390);
}

/// cast_of_characters, design_team, credits_pages
pub fn ejb_credits(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFFB8_5420) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB8_5450) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFB8_54A0) {
        return;
    }
    ejb_credits_b(c);
}

pub fn ejb_credits_b(c: &mut Ctx) {
    c.a[3] = c.movi(0x11);
    if c.call(super::boot::sound_send, 0xFFB8_54F0) {
        return;
    }
    super::pstk_call(c, 0xFFB8_54F0, 0xFF99_2E60);  // cast_of_characters
}

pub fn ejb_credits_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB8_5560, 0xFF99_7EC0);  // design_team
}

pub fn ejb_credits_d(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB8_55D0, 0xFF99_5AE0);  // credits_pages
}

pub fn ejb_credits_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFFB8_5690) {
        return;
    }
    super::jump_ptr(c, 0xFF81_7C00);  // warm_start
}

/// process: adj_help_text, ...
pub fn adj_help_proc(c: &mut Ctx) {
    super::pstk_call(c, 0xFFBB_A3A0, 0xFFBB_A720);  // adj_help_text
}

pub fn adj_help_proc_b(c: &mut Ctx) {
    c.a[3] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFFBB_A5E0, 0xFFBB_A440) {  // adj_help_box
        return;
    }
    c.a[8] = c.movi(0xFFDE_27F0);
    super::pstk_call(c, 0xFFBB_A470, 0xFFB7_1510);  // text_block_next
}

pub fn adj_help_proc_c(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFDE_3250);
    if c.call(super::text::text_block_load, 0xFFBB_A540) {
        return;
    }
    super::pstk_call(c, 0xFFBB_A540, 0xFFB6_C200);  // text_print
}

pub fn adj_help_proc_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// test-menu screen title: menu_title_box, text_block_load FFB836F0, text_print_2 of A2 in colour
pub fn menu_title(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    if super::call_ptr(c, 0xFFB7_D1C0, 0xFFB7_CEF0) {  // menu_title_box
        return;
    }
    c.a[8] = c.movi(0xFFB8_36F0);
    if c.call(super::text::text_block_load, 0xFFB7_CF50) {
        return;
    }
    c.a[8] = c.mov(c.a[2]);
    c.a[6] = c.mov(c.a[3]);
    super::pstk_call(c, 0xFFB7_CF70, 0xFFB9_A070);  // text_print_2
}

pub fn menu_title_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB7_CFE0, 0xFFB7_D090);  // menu_title_text
}

pub fn menu_title_c(c: &mut Ctx) {
    let a = c.a[12];
    c.a[12] = c.a[12].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    super::pstk_ret(c, 0xFFB7_D080);
}

/// move the entries from A7 down one, the last dropped
pub fn streak_shift_down(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[7]);
    c.a[11] = c.sub(c.a[11], 0x90);
    c.cmp(c.a[7], 0x0140_C7E0);
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[7] = c.movi(0x0140_C750);
    c.a[14] = c.movi(0x0140_C7E0);
    streak_shift_down_ac30(c);
}

fn streak_shift_down_ac30(c: &mut Ctx) {
    loop {
        if c.call(super::attract::streak_entry_read, 0xFFB6_AC50) {
            return;
        }
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[7]);
        c.a[7] = c.mov(c.a[14]);
        if super::call_ptr(c, 0xFFB6_B010, 0xFFB6_AC90) {  // streak_entry_write
            return;
        }
        c.mmfm_sp(&[7]);
        c.a[7] = c.sub(c.a[7], 0x90);
        c.a[14] = c.sub(c.a[14], 0x90);
        c.cmp(c.a[11], c.a[7]);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[7] = c.add(c.a[7], 0x90);
        return;
    }
}

/// menu_cursor_box_2 101h, the item's text FFB83070, FFB831C0 ...
pub fn menu_item_box_text(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    c.a[9] = c.movi(0x101);
    if super::call_ptr(c, 0xFFB7_D440, 0xFFB7_D2C0) {  // menu_cursor_box_2
        return;
    }
    c.a[8] = c.movi(0xFFB8_3070);
    super::pstk_call(c, 0xFFB7_D2F0, 0xFFB7_D5B0);  // menu_text_at_box
}

pub fn menu_item_box_text_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_31C0);
    super::pstk_call(c, 0xFFB7_D390, 0xFFB7_D5B0);  // menu_text_at_box
}

pub fn menu_item_box_text_c(c: &mut Ctx) {
    let a = c.a[12];
    c.a[12] = c.a[12].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    super::pstk_ret(c, 0xFFB7_D430);
}

/// CMOS adjustments 1Fh-21h = EDB0h (mileena_unlocked ...), restart
pub fn ejb_enable_hiddens(c: &mut Ctx) {
    c.a[1] = c.movi(0xEDB0);
    ejb_enable_hiddens_b(c);
}

pub fn ejb_enable_hiddens_b(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[0] = c.movi(0x1F);
    if super::call_ptr(c, 0xFFB8_51B0, 0xFFB8_5050) {  // adj_set_keep
        return;
    }
    c.mmfm_sp(&[1]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[0] = c.movi(0x20);
    if super::call_ptr(c, 0xFFB8_51B0, 0xFFB8_50C0) {  // adj_set_keep
        return;
    }
    c.mmfm_sp(&[1]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[0] = c.movi(0x21);
    if super::call_ptr(c, 0xFFB8_51B0, 0xFFB8_5130) {  // adj_set_keep
        return;
    }
    c.mmfm_sp(&[1]);
    if c.call(super::cmos::adj_fix_checksum, 0xFFB8_5180) {
        return;
    }
    super::jump_ptr(c, 0xFF81_7C00);  // warm_start
}

/// A6 = box x + width - 1 + 5, A5 = its y + the item's offset + A13 +190h + 5
pub fn menu_box_wh(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3]);
    if super::call_ptr(c, 0xFFB8_1310, 0xFFB8_1500) {  // menu_box_get
        return;
    }
    c.a[6] = c.mov(c.a[0]);
    c.a[6] = c.add(c.a[6], c.a[1]);
    c.a[6] = c.sub(c.a[6], 0x1);
    c.a[0] = c.ld(c.a[13] + 0x200, 0);
    if super::call_ptr(c, 0xFFB8_1120, 0xFFB8_1580) {  // menu_item_ptr
        return;
    }
    c.a[5] = c.add(c.a[5], c.a[3]);
    c.a[7] = c.ld(c.a[13] + 0x190, 0);
    c.a[5] = c.add(c.a[5], c.a[7]);
    c.a[5] = c.add(c.a[5], 0x5);
    c.a[6] = c.add(c.a[6], 0x5);
    c.mmfm_sp(&[0, 1, 2, 3]);
}

/// menu_rect_clear, then (with a text list A8) process menu_text_proc at the item's x / centre
pub fn menu_item_text_proc(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_1F40, 0xFFB8_1DF0) {  // menu_rect_clear
        return;
    }
    c.a[8] = c.mov(c.a[8]);
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[11] = c.mov(c.a[0]);
    if super::call_ptr(c, 0xFFB8_1120, 0xFFB8_1E60) {  // menu_item_ptr
        return;
    }
    c.a[10] = c.ld(c.a[13] + 0x1A0, 0);
    c.a[10] = c.add(c.a[10], c.a[5]);
    c.a[5] = c.ld(c.a[13] + 0x190, 0);
    c.a[5] = c.srl(c.a[5], 0x1);
    c.a[10] = c.add(c.a[10], c.a[5]);
    c.a[7] = c.movi(0xFFB8_2130);
    if c.call(super::misc::process_create_same, 0xFFB8_1F30) {
        return;
    }
}

/// the test-menu frame: menu_box 3D0015h..F6017Ah, colour 505h
pub fn menu_frame(c: &mut Ctx) {
    c.a[9] = c.movi(0x505);
    c.a[4] = c.movi(0x003D_0015);
    c.a[5] = c.movi(0x00F6_017A);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFB8_2F20) {  // menu_box
        return;
    }
}

/// (text_draw_proc_pick) A5 = A2 * 4 + 6 (bit 31 of A4) or (A2 - A3) * 4 + 0Ah ...
pub fn text_char_xstep(c: &mut Ctx) {
    c.a[5] = c.mov(c.a[2]);
    c.btst(c.a[4], 0x1F);
    if c.cc(Cc::Eq) {
        return text_char_xstep_e520(c);
    }
    c.a[5] = c.sll(c.a[5], 0x2);
    c.a[5] = c.add(c.a[5], 0x6);
    text_char_xstep_e560(c);
}

fn text_char_xstep_e520(c: &mut Ctx) {
    c.a[5] = c.sub(c.a[5], c.a[3]);
    c.a[5] = c.sll(c.a[5], 0x2);
    c.a[5] = c.add(c.a[5], 0xA);
    c.a[3] = c.sub(c.a[3], 0x1);
    text_char_xstep_e560(c);
}

fn text_char_xstep_e560(c: &mut Ctx) {
    c.a[4] = c.add(c.a[4], c.a[5]);
    c.a[2] = c.add(c.a[2], 0x1);
    super::jump_ptr(c, 0xFFB9_E480);
}

pub fn text_char_xstep_b(c: &mut Ctx) {
    let r = c.b[6];
    c.b[6] = 0xFFB9_E5A0;
    c.jump = Some(r);
}

/// text FFB8A090 (FFB8A150 when 10BA520 set), num_to_str(A3) in 10BA530's style, audit_line_print
pub fn audit_value_print(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_A090);
    c.a[14] = c.ld(0x010B_A520, 0);
    if c.cc(Cc::Eq) {
        return audit_value_print_a450(c);
    }
    c.a[8] = c.movi(0xFFB8_A150);
    audit_value_print_a450(c);
}

fn audit_value_print_a450(c: &mut Ctx) {
    if c.call(super::text::text_block_load, 0xFFB7_A480) {
        return;
    }
    c.a[5] = c.ld(0x010B_A530, 1);
    c.a[8] = c.mov(c.a[3]);
    if c.call(super::text::num_to_str, 0xFFB7_A4F0) {
        return;
    }
    super::pstk_call(c, 0xFFB7_A4F0, 0xFFB7_9F10);  // audit_line_print
}

pub fn audit_value_print_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_A580);
}

/// the value box (CBh .. 185h), not for items FFDDB2A0 / FFDDC850 ...
pub fn adj_value_area(c: &mut Ctx) {
    c.mmtm_sp(&[3, 4]);
    c.a[4] = c.ld(c.a[13] + 0x100, 1);
    c.cmp(c.a[4], 0xFFDD_B2A0);
    if c.cc(Cc::Eq) {
        return adj_value_area_a160(c);
    }
    c.cmp(c.a[4], 0xFFDD_C850);
    if c.cc(Cc::Eq) {
        return adj_value_area_a160(c);
    }
    c.a[3] = c.movi(0xCB);
    c.a[4] = c.movi(0x185);
    c.a[4] = c.sub(c.a[4], c.a[3]);
    c.a[3] = c.add(c.a[3], 0x00D4_0000);
    c.a[4] = c.add(c.a[4], 0x00BC_0000);
    if super::call_ptr(c, 0xFF96_A870, 0xFFBB_A160) {  // clear_rect_queue
        return;
    }
    adj_value_area_a160(c);
}

fn adj_value_area_a160(c: &mut Ctx) {
    c.mmfm_sp(&[3, 4]);
}

/// A8 past a string: align to 16 bits, load the next block and run its draw routine
pub fn text_block_next(c: &mut Ctx) {
    c.a[8] = c.add(c.a[8], 0xF);
    c.a[8] = c.srl(c.a[8], 0x4);
    c.a[8] = c.sll(c.a[8], 0x4);
    c.a[11] = c.rl(c.a[8]);
    c.a[8] = c.a[8].wrapping_add(0x20);
    c.a[10] = c.rl(c.a[8]);
    c.a[8] = c.a[8].wrapping_add(0x20);
    c.a[9] = c.rl(c.a[8]);
    c.a[8] = c.a[8].wrapping_add(0x20);
    c.a[5] = c.rl(c.a[8]);
    c.a[8] = c.a[8].wrapping_add(0x20);
    c.a[1] = c.rl(c.a[8]);
    c.a[8] = c.a[8].wrapping_add(0x20);
    c.a[0] = c.rl(c.a[8]);
    c.a[8] = c.a[8].wrapping_add(0x20);
    c.a[7] = 0xFFB7_15A0;
    c.a[7] = c.add(c.a[7], 0x40);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[7]);
    c.jump = Some(c.a[1]);
}

pub fn text_block_next_b(c: &mut Ctx) {
    c.a[0] = c.ldb(c.a[8]);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFFB7_14F0);  // text_block_skip8
    }
    super::pstk_ret(c, 0xFFB7_1620);
}

/// "COLOR BARS": frame_task_off, vram_clear, diag_colour_bars ...
pub fn color_bars_test(c: &mut Ctx) {
    c.mmtm_sp(&[12, 13]);
    if c.call(super::obj::frame_task_off, 0xFFB7_6410) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB7_6440) {
        return;
    }
    if super::call_ptr(c, 0xFFBA_70F0, 0xFFB7_6470) {  // diag_colour_bars
        return;
    }
    c.mmfm_sp(&[12, 13]);
    super::pstk_call(c, 0xFFB7_6490, 0xFFB7_C1B0);  // test_inputs_latch
}

pub fn color_bars_test_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_2F90, 0xFFB7_6530) {  // diag_screen_init
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB7_6560) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_6580);
}

/// each frame until no button of A13 +310h is down (IN0 187FF80) ...
pub fn initials_wait_release(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[0]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[2]); c.wl(a, v); }
    initials_wait_release_7c80(c);
}

fn initials_wait_release_7c80(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB6_7CD0) {
        return;
    }
    initials_wait_release_b(c);
}

pub fn initials_wait_release_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[1] = c.ld(c.a[13] + 0x310, 1);
    c.a[0] = c.and(c.a[0], c.a[1]);
    if c.cc(Cc::Ne) {
        return initials_wait_release_7c80(c);
    }
    c.a[4] = c.movk(0x1);
    if super::call_ptr(c, 0xFFB6_8830, 0xFFB6_7D80) {  // initials_box
        return;
    }
    c.a[2] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[0] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::pstk_ret(c, 0xFFB6_7DC0);
}

pub fn unref_octopus_bookkeeping(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFB7_8050) {
        return;
    }
    c.a[2] = c.movi(0xFFB8_9460);
    super::pstk_call(c, 0xFFB7_8080, 0xFFB7_CEC0);  // menu_title
}

pub fn unref_octopus_bookkeeping_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB8_AD40);
    super::pstk_call(c, 0xFFB7_8120, 0xFFB7_9570);  // menu_layout
}

pub fn unref_octopus_bookkeeping_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_81B0);
}

/// adj1_apply(A8), then 5 lines from A6 +C0h: FFB7B910, FFB7B8B0
pub fn coin_book_lines(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 3, 4, 6]);
    c.a[0] = c.mov(c.a[8]);
    c.a[2] = c.clr();
    if c.call(super::game::adj1_apply, 0xFFB7_B7D0) {
        return;
    }
    c.a[6] = c.add(c.a[6], 0xC0);
    c.a[4] = c.movi(0x5);
    coin_book_lines_b810(c);
}

fn coin_book_lines_b810(c: &mut Ctx) {
    loop {
        let a = c.a[6];
        c.a[6] = c.a[6].wrapping_add(c.fsize(0));
        c.a[3] = c.ld(a, 0);
        if super::call_ptr(c, 0xFFB7_B910, 0xFFB7_B840) {  // coin_book_free_one
            return;
        }
        if super::call_ptr(c, 0xFFB7_B8B0, 0xFFB7_B860) {  // coin_book_add
            return;
        }
        c.a[0] = c.add(c.a[0], 0x1);
        c.a[4] = c.a[4].wrapping_sub(1);
        if c.a[4] != 0 {
            continue;
        }
        c.mmfm_sp(&[0, 1, 3, 4, 6]);
        return;
    }
}

/// volume_adjust's process: sound_send 0 and 28h, then after 40h frames the list FFB756A0 one every 20h frames
pub fn volume_adjust_sounds(c: &mut Ctx) {
    c.a[3] = c.clr();
    if c.call(super::boot::sound_send, 0xFFB7_5520) {
        return;
    }
    c.a[3] = c.movi(0x28);
    if c.call(super::boot::sound_send, 0xFFB7_5570) {
        return;
    }
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFFB7_55C0) {
        return;
    }
    volume_adjust_sounds_b(c);
}

pub fn volume_adjust_sounds_b(c: &mut Ctx) {
    c.a[10] = c.movi(0xFFB7_56A0);
    volume_adjust_sounds_55f0(c);
}

fn volume_adjust_sounds_55f0(c: &mut Ctx) {
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[3] = c.ld(a, 0);
    if c.cc(Cc::Eq) {
        return volume_adjust_sounds_b(c);
    }
    if c.call(super::boot::sound_send, 0xFFB7_5640) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFB7_5690) {
        return;
    }
    volume_adjust_sounds_c(c);
}

pub fn volume_adjust_sounds_c(c: &mut Ctx) {
    volume_adjust_sounds_55f0(c);
}

/// MOVI A7 at FFB82B50 (MOVE   A7,-*A12,1 JUMP   A0)
pub fn menu_screen_ret(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_2E80, 0xFFB8_2BC0) {  // menu_frame
        return;
    }
    let a = c.a[12];
    c.a[12] = c.a[12].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    super::pstk_call(c, 0xFFB8_2BD0, 0xFFB8_2D60);  // menu_footer_text
}

pub fn menu_screen_ret_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB8_2C40, 0xFFB7_C130);  // diag_menu_main
}

pub fn menu_screen_ret_c(c: &mut Ctx) {
    c.a[0] = c.clr();
    super::pstk_ret(c, 0xFFB8_2CE0);
}

pub fn menu_screen_ret_d(c: &mut Ctx) {
    c.a[12] = c.add(c.a[12], 0x20);
    c.a[0] = c.movi(0x2);
    super::pstk_ret(c, 0xFFB8_2D50);
}

/// menu_cursor_place, the item's rect (menu_box_xy / menu_box_wh), menu_box with colour A13 +180h
pub fn menu_cursor_box(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    if super::call_ptr(c, 0xFFB7_EFB0, 0xFFB8_1220) {  // menu_cursor_place
        return;
    }
    if super::call_ptr(c, 0xFFB8_13B0, 0xFFB8_1240) {  // menu_box_xy
        return;
    }
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[4] = c.add(c.a[4], c.a[5]);
    if super::call_ptr(c, 0xFFB8_14C0, 0xFFB8_1280) {  // menu_box_wh
        return;
    }
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[5] = c.add(c.a[5], c.a[6]);
    c.a[9] = c.ld(c.a[13] + 0x180, 0);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFB8_12E0) {  // menu_box
        return;
    }
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
}

/// "CROSSHATCH PATTERN": vram_clear, diag_rects_a ...
pub fn crosshatch_test(c: &mut Ctx) {
    c.mmtm_sp(&[12, 13]);
    if c.call(super::boot::vram_clear, 0xFFB7_6270) {
        return;
    }
    if super::call_ptr(c, 0xFFBA_6EB0, 0xFFB7_62A0) {  // diag_rects_a
        return;
    }
    c.mmfm_sp(&[12, 13]);
    super::pstk_call(c, 0xFFB7_62C0, 0xFFB7_C1B0);  // test_inputs_latch
}

pub fn crosshatch_test_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_2F90, 0xFFB7_6360) {  // diag_screen_init
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB7_6390) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_63B0);
}

/// A2 = cmos_stat 2Ah + 20h + 21h
pub fn audit_sum_2a_20_21(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.movi(0x2A);
    if c.call(super::stats::cmos_stat_get, 0xFFB7_A660) {
        return;
    }
    c.a[2] = c.mov(c.a[1]);
    c.a[0] = c.movi(0x20);
    if c.call(super::stats::cmos_stat_get, 0xFFB7_A6C0) {
        return;
    }
    c.a[2] = c.add(c.a[2], c.a[1]);
    c.a[0] = c.movi(0x21);
    if c.call(super::stats::cmos_stat_get, 0xFFB7_A720) {
        return;
    }
    c.a[2] = c.add(c.a[2], c.a[1]);
    c.mmfm_sp(&[0]);
}

/// adj1_apply, then the status text FFDE3450 / FFDE3440 (dip_test_mode, adjustment 15h) ...
pub fn adj_status_line(c: &mut Ctx) {
    c.mmtm_sp(&[6]);
    if c.call(super::game::adj1_apply, 0xFFBB_C490) {
        return;
    }
    c.a[2] = c.movi(0xFFDE_3450);
    if super::call_ptr(c, 0xFFBB_C670, 0xFFBB_C4E0) {  // dip_test_mode
        return;
    }
    if c.cc(Cc::Eq) {
        return adj_status_line_c5a0(c);
    }
    c.a[2] = c.movi(0xFFDE_3440);
    c.a[0] = c.movi(0x15);
    if c.call(super::cmos::adj_get, 0xFFBB_C570) {
        return;
    }
    if c.cc(Cc::Eq) {
        return adj_status_line_c5a0(c);
    }
    c.a[2] = c.ld(c.a[6] + 0x170, 1);
    adj_status_line_c5a0(c);
}

fn adj_status_line_c5a0(c: &mut Ctx) {
    c.mmfm_sp(&[6]);
}

/// adj_draw_bcd / adj_draw_bcd_min: hex_to_str of the BCD value A0 (one digit at least), then
pub fn adj_value_print_bcd(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[0]);
    c.a[3] = c.movk(0x1);
    if super::call_ptr(c, 0xFFB7_0AA0, 0xFFBB_DBB0) {  // hex_to_str
        return;
    }
    adj_value_print_bcd_b(c);
}

pub fn adj_value_print_bcd_b(c: &mut Ctx) {
    c.a[2] = c.mov(c.a[8]);
    c.mmfm_sp(&[8]);
    c.a[10] = c.sub(c.a[10], 0x4);
    super::pstk_call(c, 0xFFBB_DC00, 0xFFBB_E190);  // adj_value_text
}

pub fn adj_value_print_bcd_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFBB_DC90);
}

/// reads three inline args after the call (A11, A9, A10)
pub fn inline_args3(c: &mut Ctx) {
    let a = c.sp;
    c.sp = c.sp.wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[11] = c.ld(a, 1);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[9] = c.ld(a, 1);
    c.a[10] = c.ld(c.a[0], 0);
    inline_args3_3e80(c);
}

fn inline_args3_3e80(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[11]);
    inline_args3_b(c);
}

pub fn inline_args3_b(c: &mut Ctx) {
    let a = c.a[8];
    c.a[8] = c.a[8].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.cc(Cc::Mi) {
        return inline_args3_3e80(c);
    }
    c.st_(c.a[9], 0, c.a[0]);
    c.a[0] = c.mov(c.a[10]);
    c.a[7] = c.movi(0xFFB7_3E90);
    super::jump_ptr(c, 0xFF96_9800);  // process_sleep_a7
}

/// item +210h's text drawn plain (FFB7F520)
pub fn menu_item_undraw(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFFB7_F520, 0xFFB7_F440) {  // menu_item_box_draw
        return;
    }
    if super::call_ptr(c, 0xFFB8_07D0, 0xFFB7_F460) {  // menu_item_xy
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x180, 0);
    super::pstk_call(c, 0xFFB7_F480, 0xFFB7_F880);  // menu_item_text
}

pub fn menu_item_undraw_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_F510);
}

/// text_print_2 of an item's string at its place (y from FFB81120)
pub fn menu_item_text(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_1120, 0xFFB7_F8A0) {  // menu_item_ptr
        return;
    }
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[9] = c.ld(c.a[13] + 0x150, 0);
    c.a[9] = c.add(c.a[9], c.a[5]);
    c.a[5] = c.mov(c.a[1]);
    c.a[5] = c.sll(c.a[5], 0x10);
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFB7_F9A0, 0xFFB7_F930) {  // menu_text_args
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x130, 1);
    c.a[1] = c.ld(c.a[1] + 0x20, 1);
    super::jump_ptr(c, 0xFFB9_A070);  // text_print_2
}

/// from FFB81310: A4 / A5 = the box's corner (less 5 each)
pub fn menu_box_xy(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3]);
    if super::call_ptr(c, 0xFFB8_1310, 0xFFB8_13F0) {  // menu_box_get
        return;
    }
    c.a[4] = c.mov(c.a[0]);
    c.a[4] = c.sub(c.a[4], c.a[1]);
    c.a[4] = c.sub(c.a[4], 0x1);
    c.a[5] = c.mov(c.a[2]);
    c.a[5] = c.add(c.a[5], c.a[3]);
    c.a[4] = c.sub(c.a[4], 0x5);
    c.a[5] = c.sub(c.a[5], 0x5);
    c.mmfm_sp(&[0, 1, 2, 3]);
}

/// clear_rect_queue for the menu box (menu_box_wh) out to x 185h, y 190h
pub fn menu_rect_clear(c: &mut Ctx) {
    c.mmtm_sp(&[3, 4, 5, 6]);
    if super::call_ptr(c, 0xFFB8_14C0, 0xFFB8_1F80) {  // menu_box_wh
        return;
    }
    c.a[9] = c.mov(c.a[6]);
    c.a[3] = c.mov(c.a[6]);
    c.a[3] = c.add(c.a[3], 0x003B_0000);
    c.a[4] = c.movi(0x0190_0185);
    c.a[4] = c.subxy(c.a[4], c.a[3]);
    if super::call_ptr(c, 0xFF96_A870, 0xFFB8_2040) {  // clear_rect_queue
        return;
    }
    c.a[9] = c.add(c.a[9], 0x5);
    c.mmfm_sp(&[3, 4, 5, 6]);
}

/// draw character A0 at A2 (text block FFB66B20, 1062240 = the character)
pub fn initials_letter(c: &mut Ctx) {
    c.mmtm_sp(&[0, 3, 4]);
    c.st_(0x0106_2240, 0, c.a[0]);
    c.a[8] = c.movi(0xFFB6_6B20);
    if c.call(super::text::text_block_load, 0xFFB6_69A0) {
        return;
    }
    c.a[9] = c.mov(c.a[2]);
    super::pstk_call(c, 0xFFB6_69B0, 0xFFB6_C200);  // text_print
}

pub fn initials_letter_b(c: &mut Ctx) {
    c.mmfm_sp(&[0, 3, 4]);
}

/// an audit line: label, value, position, text_print_2
pub fn audit_line_print(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_A160, 0xFFB7_9F30) {  // audit_line_style
        return;
    }
    if super::call_ptr(c, 0xFFB7_A220, 0xFFB7_9F50) {  // audit_line_y
        return;
    }
    if super::call_ptr(c, 0xFFB7_A330, 0xFFB7_9F70) {  // audit_line_x2
        return;
    }
    super::pstk_call(c, 0xFFB7_9F70, 0xFFB9_A070);  // text_print_2
}

pub fn audit_line_print_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_A590, 0);
    if c.cc(Cc::Eq) {
        return audit_line_print_a130(c);
    }
    c.a[8] = c.movi(0xFFB8_9FB0);
    if c.call(super::text::text_block_load, 0xFFB7_A080) {
        return;
    }
    if super::call_ptr(c, 0xFFB7_A220, 0xFFB7_A0A0) {  // audit_line_y
        return;
    }
    if super::call_ptr(c, 0xFFB7_A330, 0xFFB7_A0C0) {  // audit_line_x2
        return;
    }
    super::pstk_call(c, 0xFFB7_A0C0, 0xFFB9_A070);  // text_print_2
}

fn audit_line_print_a130(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_A150);
}

/// box 5 .. C6h at y 7Dh (+80h) (FFBBE990) ...
pub fn adj_help_box(c: &mut Ctx) {
    c.mmtm_sp(&[10]);
    c.a[10] = c.movi(0x7D);
    c.a[10] = c.sll(c.a[10], 0x10);
    c.a[4] = c.movi(0x5);
    c.a[4] = c.movy(c.a[10], c.a[4]);
    c.a[5] = c.movi(0xC6);
    c.a[5] = c.movy(c.a[10], c.a[5]);
    c.a[5] = c.add(c.a[5], 0x0080_0000);
    if super::call_ptr(c, 0xFFBB_E990, 0xFFBB_A6F0) {  // adj_box_202
        return;
    }
    c.mmfm_sp(&[10]);
}

/// adjusting item FFDDB2A0 (pricing) with adjustment 15h clear: set it, adj1_apply ...
pub fn adj_custom_mark(c: &mut Ctx) {
    c.cmp(c.a[8], 0xFFDD_B2A0);
    if c.cc(Cc::Ne) {
        return;
    }
    c.mmtm_sp(&[0, 1, 6]);
    c.a[0] = c.movi(0x15);
    if c.call(super::cmos::adj_get, 0xFFBB_96C0) {
        return;
    }
    if c.cc(Cc::Ne) {
        return adj_custom_mark_97d0(c);
    }
    c.a[0] = c.movi(0x15);
    c.a[1] = c.movk(0x1);
    if c.call(super::cmos::adj_set, 0xFFBB_9730) {
        return;
    }
    if c.call(super::game::adj1_apply, 0xFFBB_9750) {
        return;
    }
    if super::call_ptr(c, 0xFFBB_C6F0, 0xFFBB_9770) {  // coin_adj_set
        return;
    }
    c.mmfm_sp(&[0, 1, 6]);
    c.a[3] = c.mov(c.a[0]);
    c.a[0] = c.add(c.a[0], 0x1);
    c.a[14] = c.clr();
}

fn adj_custom_mark_97d0(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 6]);
    c.a[14] = c.clr();
    c.a[14] = c.not(c.a[14]);
}

/// text FFB83A70, text_print_2, back
pub fn menu_footer_text(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[8]);
    c.a[8] = c.movi(0xFFB8_3A70);
    if c.call(super::text::text_block_load, 0xFFB8_2DD0) {
        return;
    }
    let a = c.a[12];
    c.a[12] = c.a[12].wrapping_add(c.fsize(1));
    c.a[8] = c.ld(a, 1);
    super::pstk_call(c, 0xFFB8_2DE0, 0xFFB9_A070);  // text_print_2
}

pub fn menu_footer_text_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB8_2E70);
}

/// IN2 bits 11 / 12 (the volume buttons): unless in game_state 8, game_state 8 and volume_adjust
pub fn volume_buttons(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 0x8);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF81_C890);
    }
    if c.call(super::misc::process_kill_transient, 0xFF81_ACE0) {
        return;
    }
    c.a[0] = c.movi(0x8);
    c.st_(0x0106_0960, 0, c.a[0]);
    super::pstk_call(c, 0xFF81_AD30, 0xFFB7_4050);  // volume_adjust
}

pub fn volume_buttons_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_7C00);  // warm_start
}

pub fn streak_table_clear(c: &mut Ctx) {
    if c.call(super::cmos::cmos_page_c0, 0xFFB6_A620) {
        return;
    }
    c.a[0] = c.clr();
    c.a[7] = c.movi(0x0140_C000);
    streak_table_clear_a660(c);
}

fn streak_table_clear_a660(c: &mut Ctx) {
    loop {
        if super::call_ptr(c, 0xFFB6_C150, 0xFFB6_A680) {  // streak_byte_put
            return;
        }
        c.a[7] = c.add(c.a[7], 0x10);
        c.cmp(c.a[7], 0x0140_C870);
        if c.cc(Cc::Ne) {
            continue;
        }
        if c.call(super::cmos::cmos_page_0_ret, 0xFFB6_A6F0) {
            return;
        }
        return;
    }
}

/// store streak_table_sum
pub fn streak_sum_update(c: &mut Ctx) {
    if c.call(super::cmos::streak_table_sum, 0xFFB6_B950) {
        return;
    }
    if c.call(super::cmos::cmos_page_c0, 0xFFB6_B970) {
        return;
    }
    c.a[7] = c.movi(0x0140_C870);
    if super::call_ptr(c, 0xFFB6_C020, 0xFFB6_B9C0) {  // streak_byte_put_a5
        return;
    }
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[5] = c.srl(c.a[5], 0x8);
    if super::call_ptr(c, 0xFFB6_C020, 0xFFB6_BA00) {  // streak_byte_put_a5
        return;
    }
    if c.call(super::cmos::cmos_page_0_ret, 0xFFB6_BA20) {
        return;
    }
}

/// the same as text_print
pub fn text_print_2(c: &mut Ctx) {
    if c.call(super::text::text_format, 0xFFB9_A0A0) {
        return;
    }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[1]); c.wl(a, v); }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    { let (a, v) = (c.a[12], c.a[3]); c.wl(a, v); }
    c.a[7] = 0xFFB9_A0D0;
    c.a[7] = c.add(c.a[7], 0x40);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[7]);
    c.jump = Some(c.a[1]);
}

pub fn text_print_2_b(c: &mut Ctx) {
    c.a[8] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.a[1] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    super::pstk_ret(c, 0xFFB9_A150);
}

/// process_kill_class 0, id 800Dh, game_state 8 (test menu), sound_muted = 0
pub fn test_mode_enter(c: &mut Ctx) {
    c.a[1] = c.clr();
    if c.call(super::process::process_kill_class, 0xFFB7_2EA0) {
        return;
    }
    c.a[1] = c.movi(0x800D);
    c.st_(c.a[13] + 0x20, 0, c.a[1]);
    c.a[0] = c.movi(0x8);
    c.st_(0x0106_0960, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0106_2100, 0, c.a[0]);
}

/// reads DIP bit 15 except in game_state 0Ch, and does nothing with it
pub fn dip_check_nop(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 0xC);
    if c.cc(Cc::Eq) {
        return dip_check_nop_c610(c);
    }
    if c.call(super::cmos::dsw_read_bits, 0xFFB7_C5D0) {
        return;
    }
    c.a[0] = c.and(c.a[0], 0x8000);
    dip_check_nop_c610(c);
}

fn dip_check_nop_c610(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
}

/// text FFB837B0, then text_print_2 FFB842D0
pub fn menu_title_text(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_37B0);
    if c.call(super::text::text_block_load, 0xFFB7_D0F0) {
        return;
    }
    c.a[8] = c.movi(0xFFB8_42D0);
    super::pstk_call(c, 0xFFB7_D120, 0xFFB9_A070);  // text_print_2
}

pub fn menu_title_text_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_D1B0);
}

/// FFB7A160, FFB7A220, FFB7A2B0, text_print_2
pub fn audit_line_draw(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_A160, 0xFFB7_9E30) {  // audit_line_style
        return;
    }
    if super::call_ptr(c, 0xFFB7_A220, 0xFFB7_9E50) {  // audit_line_y
        return;
    }
    if super::call_ptr(c, 0xFFB7_A2B0, 0xFFB7_9E70) {  // audit_line_x
        return;
    }
    super::pstk_call(c, 0xFFB7_9E70, 0xFFB9_A070);  // text_print_2
}

pub fn audit_line_draw_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_9F00);
}

/// clear_rect_queue x 5 .. CBh, y 3Bh .. 155h
pub fn adj_text_area_clear(c: &mut Ctx) {
    c.mmtm_sp(&[3, 4]);
    c.a[3] = c.movi(0x5);
    c.a[4] = c.movi(0xCB);
    c.a[4] = c.sub(c.a[4], c.a[3]);
    c.a[3] = c.add(c.a[3], 0x003B_0000);
    c.a[4] = c.add(c.a[4], 0x0155_0000);
    if super::call_ptr(c, 0xFF96_A870, 0xFFBB_A2A0) {  // clear_rect_queue
        return;
    }
    c.mmfm_sp(&[3, 4]);
}

/// A8 -> upper-case hex string (A8 = num_str_buf)
pub fn hex_to_str(c: &mut Ctx) {
    c.mmtm_sp(&[3, 4, 14]);
    c.a[3] = c.clr();
    c.a[4] = c.clr();
    c.a[14] = c.movk(0x1);
    c.a[14] = c.sll(c.a[14], 0x7);
    c.a[4] = c.or(c.a[4], c.a[14]);
    if c.call(super::text::fmt_hex, 0xFFB7_0B30) {
        return;
    }
    c.mmfm_sp(&[3, 4, 14]);
}

/// 1401B10 = coin_cmos_checksum + 1 (bad on purpose: the next check clears them)
pub fn coin_cmos_checksum_spoil(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 7]);
    if c.call(super::coin::coin_cmos_checksum, 0xFFB9_83E0) {
        return;
    }
    c.a[7] = c.movi(0x0140_1B10);
    c.a[0] = c.mov(c.a[1]);
    c.a[0] = c.add(c.a[0], 0x1);
    if c.call(super::cmos::cmos_poke_byte, 0xFFB9_8460) {
        return;
    }
    c.mmfm_sp(&[0, 1, 7]);
}

/// "DIP SWITCH TEST": diag_video_off, diag_lines_b, diag_screen_init ...
pub fn dip_switch_test(c: &mut Ctx) {
    c.mmtm_sp(&[12, 13]);
    if super::call_ptr(c, 0xFFB7_6080, 0xFFB7_5FA0) {  // diag_video_off
        return;
    }
    if super::call_ptr(c, 0xFFBA_75A0, 0xFFB7_5FD0) {  // diag_lines_b
        return;
    }
    c.mmfm_sp(&[12, 13]);
    if super::call_ptr(c, 0xFFB7_2F90, 0xFFB7_6020) {  // diag_screen_init
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB7_6050) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_6070);
}

/// fill_rect_queue with colour 0
pub fn clear_rect_queue(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 4, 5]);
    c.a[1] = c.clr();
    clear_rect_queue_b(c);
}

pub fn clear_rect_queue_b(c: &mut Ctx) {
    c.a[2] = c.mov(c.a[4]);
    c.a[4] = c.movi(0x0200_0000);
    c.a[5] = c.movi(0xE00C);
    if c.call(super::boot::blit_queue_add, 0xFF96_A940) {
        return;
    }
    c.mmfm_sp(&[1, 2, 4, 5]);
}

/// A1 = A13 +1E0h + (A0 - 1) * 60h (menu item A0's entry)
pub fn menu_item_entry(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[1] = c.movi(0x60);
    c.a[1] = c.mpyu(c.a[0], c.a[1]) as u32;
    c.a[0] = c.ld(c.a[13] + 0x1E0, 1);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.mmfm_sp(&[0]);
}

/// A5 = item A0 (1-based) of the list at proc +160h, size +170h
pub fn menu_item_ptr(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[5] = c.ld(c.a[13] + 0x160, 0);
    c.a[1] = c.ld(c.a[13] + 0x170, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[1] = c.mpyu(c.a[0], c.a[1]) as u32;
    c.a[5] = c.add(c.a[5], c.a[1]);
    c.mmfm_sp(&[0, 1]);
}

/// game_state 0Ch, then ejb_menu
pub fn ejb_menu_enter(c: &mut Ctx) {
    if c.call(super::misc::screen_reset, 0xFFB6_0820) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2120, 0, c.a[0]);
    c.st_(0x0106_2100, 0, c.a[0]);
    if c.call(super::sound::sound_send_clear, 0xFFB6_08C0) {
        return;
    }
    c.a[0] = c.movk(0xC);
    c.st_(0x0106_0960, 0, c.a[0]);
    super::jump_ptr(c, 0xFFB8_4340);  // ejb_menu
}

/// adj_custom_mark, value (BCD-aware: adj_value_bin) - the step (A8 +B0h) ...
pub fn adj_value_down(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3]);
    if super::call_ptr(c, 0xFFBB_9610, 0xFFBB_9860) {  // adj_custom_mark
        return;
    }
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFBB_9990);
    }
    c.a[3] = c.mov(c.a[0]);
    c.a[1] = c.ld(c.a[8] + 0xB0, 1);
    if super::call_ptr(c, 0xFFBB_9D40, 0xFFBB_98C0) {  // adj_value_bin
        return;
    }
    c.a[0] = c.sub(c.a[0], c.a[1]);
    super::jump_ptr(c, 0xFFBB_9990);
}

/// by the item's +110h flags: bit 2 adjustment 13h = 0, bit 3 ...
pub fn adj_side_effects(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2]);
    c.a[2] = c.ld(c.a[8] + 0x110, 0);
    c.btst(c.a[2], 0x2);
    if c.cc(Cc::Eq) {
        return adj_side_effects_9c90(c);
    }
    c.a[0] = c.movi(0x13);
    c.a[1] = c.clr();
    if c.call(super::cmos::adj_set, 0xFFBB_9C90) {
        return;
    }
    adj_side_effects_9c90(c);
}

fn adj_side_effects_9c90(c: &mut Ctx) {
    c.btst(c.a[2], 0x3);
    if c.cc(Cc::Eq) {
        return adj_side_effects_9d10(c);
    }
    c.a[0] = c.movi(0x15);
    c.a[1] = c.clr();
    if c.call(super::cmos::adj_set, 0xFFBB_9D10) {
        return;
    }
    adj_side_effects_9d10(c);
}

fn adj_side_effects_9d10(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2]);
}

/// volume_send's bar: +150h = A11, 3 frames, = A9, 3 frames ...
pub fn volume_blink(c: &mut Ctx) {
    c.st_(c.a[8] + 0x150, 0, c.a[11]);
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFB7_5440) {
        return;
    }
    volume_blink_b(c);
}

pub fn volume_blink_b(c: &mut Ctx) {
    c.st_(c.a[8] + 0x150, 0, c.a[9]);
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFB7_54B0) {
        return;
    }
    volume_blink_c(c);
}

pub fn volume_blink_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB7_54D0);
}

/// cmos_page_adj, CMOS word 1408AE0 (custom message magic, EABCh = on) = 0, adj_fix_checksum
pub fn custom_msg_off(c: &mut Ctx) {
    c.mmtm_sp(&[0, 7]);
    if c.call(super::cmos::cmos_page_adj, 0xFFB7_7F50) {
        return;
    }
    c.a[0] = c.clr();
    c.a[7] = c.movi(0x0140_8AE0);
    if c.call(super::cmos::cmos_write_word, 0xFFB7_7FC0) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFB7_7FF0) {
        return;
    }
    c.mmfm_sp(&[0, 7]);
}

/// menu_cursor_place, menu_box_mid, +100h = A6, menu_box (+3Bh, +58h)
pub fn menu_cursor_box_2(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_EFB0, 0xFFB7_D460) {  // menu_cursor_place
        return;
    }
    if super::call_ptr(c, 0xFFB7_D530, 0xFFB7_D480) {  // menu_box_mid
        return;
    }
    c.st_(c.a[13] + 0x100, 0, c.a[6]);
    c.a[4] = c.add(c.a[4], 0x003B_0000);
    c.a[5] = c.add(c.a[5], 0x0058_0000);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFB7_D520) {  // menu_box
        return;
    }
}

/// A2, A3 = the item's x / y (FFB808A0's entry), A1 = proc +210h (colour)
pub fn menu_item_xy(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    if super::call_ptr(c, 0xFFB8_08A0, 0xFFB8_0810) {  // menu_item_entry
        return;
    }
    c.a[2] = c.ld(c.a[1], 1);
    c.a[3] = c.ld(c.a[1] + 0x20, 1);
    c.a[1] = c.ld(c.a[13] + 0x210, 0);
    c.mmfm_sp(&[0]);
}

/// A10 (<= FFFFh) -= A5 / 2
pub fn text_center_x(c: &mut Ctx) {
    c.mmtm_sp(&[5]);
    c.cmp(c.a[10], 0xFFFF);
    if c.cc(Cc::Hi) {
        return text_center_x_27d0(c);
    }
    c.a[5] = c.srl(c.a[5], 0x1);
    c.a[10] = c.sub(c.a[10], c.a[5]);
    text_center_x_27d0(c);
}

fn text_center_x_27d0(c: &mut Ctx) {
    c.mmfm_sp(&[5]);
}

/// A3 nonzero: A3 + 1 when 10BA460 = 2
pub fn menu_count_extra(c: &mut Ctx) {
    c.a[3] = c.mov(c.a[3]);
    if c.cc(Cc::Eq) {
        return menu_count_extra_67a0(c);
    }
    c.a[0] = c.ld(0x010B_A460, 1);
    c.cmp(c.a[0], 0x2);
    if c.cc(Cc::Ne) {
        return;
    }
    menu_count_extra_67a0(c);
}

fn menu_count_extra_67a0(c: &mut Ctx) {
    c.a[3] = c.add(c.a[3], 0x1);
}

/// next byte of A10 'D': pop A0, jump A11 (ejb_menu_enter)
pub fn ejb_code_last(c: &mut Ctx) {
    c.a[10] = c.add(c.a[10], 0x8);
    c.a[1] = c.ldb(c.a[10]);
    c.cmp(c.a[1], 0x44);
    if c.cc(Cc::Ne) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.jump = Some(c.a[11]);
}

/// A11 = 1Ah (the rub-out square): sound 1Ch, pop the return, jump A1 = back to the previous
pub fn initials_rubout(c: &mut Ctx) {
    c.cmp(c.a[11], 0x1A);
    if c.cc(Cc::Ne) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.a[0] = c.movi(0x1C);
    if c.call(super::sound::sound_call, 0xFFB6_7E70) {
        return;
    }
    c.jump = Some(c.a[1]);
}

/// sound Ch, initials_box
pub fn initials_box_sound(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movi(0xC);
    if c.call(super::sound::sound_call, 0xFFB6_87D0) {
        return;
    }
    c.a[4] = c.movk(0x1);
    if super::call_ptr(c, 0xFFB6_8830, 0xFFB6_8800) {  // initials_box
        return;
    }
    c.mmfm_sp(&[0]);
}

/// CMOS word 1401AD0 += A8
pub fn coin_total_add(c: &mut Ctx) {
    c.mmtm_sp(&[0, 7]);
    c.a[7] = c.movi(0x0140_1AD0);
    if c.call(super::cmos::cmos_read_word, 0xFFB9_7EA0) {
        return;
    }
    c.a[0] = c.add(c.a[0], c.a[8]);
    if c.call(super::cmos::cmos_write_word, 0xFFB9_7EE0) {
        return;
    }
    c.mmfm_sp(&[0, 7]);
}

/// A13 +120h += +130h (next line's y)
pub fn menu_layout_next_y(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2]);
    c.a[1] = c.ld(c.a[13] + 0x120, 0);
    c.a[2] = c.ld(c.a[13] + 0x130, 0);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.st_(c.a[13] + 0x120, 0, c.a[1]);
    c.mmfm_sp(&[1, 2]);
}

/// A0 = adj_get(A0), or the item's +D0h when that's 0 and +D0h is set
pub fn adj_value_shown(c: &mut Ctx) {
    c.mmtm_sp(&[1]);
    if c.call(super::cmos::adj_get, 0xFFBB_E3F0) {
        return;
    }
    if c.cc(Cc::Ne) {
        return adj_value_shown_e440(c);
    }
    c.a[1] = c.ld(c.a[8] + 0xD0, 1);
    if c.cc(Cc::Eq) {
        return adj_value_shown_e440(c);
    }
    c.a[0] = c.mov(c.a[1]);
    adj_value_shown_e440(c);
}

fn adj_value_shown_e440(c: &mut Ctx) {
    c.mmfm_sp(&[1]);
}

/// A0 = adjustment -> num_to_str of its value (A2), A8 kept
pub fn adj_num_str(c: &mut Ctx) {
    c.a[3] = c.mov(c.a[8]);
    if c.call(super::cmos::adj_get, 0xFFBB_B4E0) {
        return;
    }
    c.a[8] = c.mov(c.a[0]);
    if c.call(super::text::num_to_str, 0xFFBB_B520) {
        return;
    }
    c.a[2] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[3]);
    super::jump_ptr(c, 0xFFBB_B550);  // adj_number_print
}

/// FFBBE760 width 2, A10 += 2, value adj_value_shown(+60h), FFBBE470
pub fn adj_draw_value(c: &mut Ctx) {
    c.a[1] = c.movi(0x2);
    if super::call_ptr(c, 0xFFBB_E760, 0xFFBB_E100) {  // adj_digits
        return;
    }
    c.a[10] = c.add(c.a[10], 0x2);
    c.a[0] = c.ld(c.a[8] + 0x60, 0);
    if super::call_ptr(c, 0xFFBB_E3A0, 0xFFBB_E160) {  // adj_value_shown
        return;
    }
    if super::call_ptr(c, 0xFFBB_E470, 0xFFBB_E180) {  // adj_value_clamp
        return;
    }
}

/// cmos_stats_clear 1..46h (all audits)
pub fn cmos_stats_clear_all(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.movi(0x1);
    c.a[1] = c.movi(0x46);
    if c.call(super::stats::cmos_stats_clear, 0xFFB9_0850) {
        return;
    }
    c.mmfm_sp(&[0, 1]);
}

/// 105BB10 = VIDEO_CONTROL = 1880h (soft_reset)
pub fn video_control_init(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movi(0x1880);
    c.st_(0x0105_BB10, 0, c.a[0]);
    c.st_(0x01B0_0000, 0, c.a[0]);
    c.mmfm_sp(&[0]);
}

/// menu_box_xy, menu_box_wh, A6 = (A4 + A6) / 2, A5 = A6 (old)
pub fn menu_box_mid(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB8_13B0, 0xFFB7_D550) {  // menu_box_xy
        return;
    }
    if super::call_ptr(c, 0xFFB8_14C0, 0xFFB7_D570) {  // menu_box_wh
        return;
    }
    c.a[5] = c.mov(c.a[6]);
    c.a[6] = c.add(c.a[6], c.a[4]);
    c.a[6] = c.srl(c.a[6], 0x1);
}

/// A0 / A1 (half width) / A2 / A3 = A13 +150h, +1C0h, +160h, +1A0h
pub fn menu_box_get(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x150, 0);
    c.a[1] = c.ld(c.a[13] + 0x1C0, 0);
    c.a[1] = c.srl(c.a[1], 0x1);
    c.a[2] = c.ld(c.a[13] + 0x160, 0);
    c.a[3] = c.ld(c.a[13] + 0x1A0, 0);
}

/// "BLUE SCREEN": colour_screen 303h
pub fn blue_screen(c: &mut Ctx) {
    c.a[1] = c.movi(0x303);
    super::jump_ptr(c, 0xFFB7_C080);  // colour_screen
}

/// sound_send_clear, sound_muted = 1 (DIP bit 3)
pub fn attract_mute(c: &mut Ctx) {
    if c.call(super::sound::sound_send_clear, 0xFF9C_0DB0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2100, 0, c.a[0]);
    c.a[0] = c.clr();
    c.stb(c.a[13] + 0x390, c.a[0]);
}

/// supreme_demo
pub fn ejb_fatality_demo(c: &mut Ctx) {
    c.a[0] = c.movi(0x5);
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    super::pstk_call(c, 0xFFB8_4A80, 0xFF97_1CB0);  // supreme_demo
}

pub fn ejb_fatality_demo_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_7C00);  // warm_start
}

/// A9's y = A13 +120h
pub fn audit_line_y(c: &mut Ctx) {
    c.mmtm_sp(&[3]);
    c.a[3] = c.ld(c.a[13] + 0x120, 0);
    c.a[3] = c.sll(c.a[3], 0x10);
    c.a[9] = c.movy(c.a[3], c.a[9]);
    c.mmfm_sp(&[3]);
}

/// FFBB9FB0, then FFBBDA80 with A11 = 202h
pub fn adj_item_redraw(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFBB_9FB0, 0xFFBB_9560) {  // adj_value_area
        return;
    }
    c.a[11] = c.movi(0x202);
    super::jump_ptr(c, 0xFFBB_DA80);  // adj_item_draw
}

pub fn adj_item_redraw_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_EA60, 0xFFBB_95E0) {  // menu_sound_enter
        return;
    }
    super::pstk_ret(c, 0xFFBB_9600);
}

/// flag bit 1 (+110h): A0 / A1 from BCD (from_bcd)
pub fn adj_value_bin(c: &mut Ctx) {
    c.mmtm_sp(&[2]);
    c.a[2] = c.ld(c.a[8] + 0x110, 0);
    c.btst(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return adj_value_bin_9e40(c);
    }
    if super::call_ptr(c, 0xFFBB_8620, 0xFFBB_9DD0) {  // from_bcd
        return;
    }
    c.a[2] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[1]);
    if super::call_ptr(c, 0xFFBB_8620, 0xFFBB_9E20) {  // from_bcd
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[2]);
    adj_value_bin_9e40(c);
}

fn adj_value_bin_9e40(c: &mut Ctx) {
    c.mmfm_sp(&[2]);
}

/// flag bit 1: A0 to_bcd
pub fn adj_value_bcd(c: &mut Ctx) {
    c.mmtm_sp(&[2]);
    c.a[2] = c.ld(c.a[8] + 0x110, 0);
    c.btst(c.a[2], 0x1);
    if c.cc(Cc::Eq) {
        return adj_value_bcd_9f00(c);
    }
    if c.call(super::cmos::to_bcd, 0xFFBB_9F00) {
        return;
    }
    adj_value_bcd_9f00(c);
}

fn adj_value_bcd_9f00(c: &mut Ctx) {
    c.mmfm_sp(&[2]);
}

/// streak_byte_put with A0 = A1
pub fn streak_byte_put_a1(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.mov(c.a[1]);
    streak_byte_put_a1_b(c);
}

pub fn streak_byte_put_a1_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB6_C150, 0xFFB6_C120) {  // streak_byte_put
        return;
    }
    c.mmfm_sp(&[0]);
}

/// test_mode_enter, soft_reset, FFB5A470, diag_screen_init
pub fn test_mode_start(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_2E60, 0xFFB7_2DC0) {  // test_mode_enter
        return;
    }
    if super::call_ptr(c, 0xFF81_D1E0, 0xFFB7_2DF0) {  // soft_reset
        return;
    }
    if super::call_ptr(c, 0xFFB5_A470, 0xFFB7_2E20) {  // sound_reset_send
        return;
    }
    if super::call_ptr(c, 0xFFB7_2F90, 0xFFB7_2E50) {  // diag_screen_init
        return;
    }
}

/// menu_box 120005h..380185h, colour 505h
pub fn menu_title_box(c: &mut Ctx) {
    c.a[4] = c.movi(0x0012_0005);
    c.a[5] = c.movi(0x0038_0185);
    c.a[9] = c.movi(0x505);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFB7_D260) {  // menu_box
        return;
    }
}

/// text_block_load, y kept, x + A13 +100h, text_print_2
pub fn menu_text_at_box(c: &mut Ctx) {
    if c.call(super::text::text_block_load, 0xFFB7_D5E0) {
        return;
    }
    c.a[9] = c.and(c.a[9], 0xFFFF_0000);
    c.a[3] = c.ld(c.a[13] + 0x100, 0);
    c.a[9] = c.add(c.a[9], c.a[3]);
    super::jump_ptr(c, 0xFFB9_A070);  // text_print_2
}

/// A8 = A2, A10 = 1, A11 = *(A13 +130h)
pub fn menu_text_args(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[2]);
    c.a[10] = c.movi(0x1);
    c.a[11] = c.ld(c.a[13] + 0x130, 1);
    c.a[11] = c.ld(c.a[11], 1);
}

/// A1 = A13 +230h (last), +230h = IN0 187FF80 inverted
pub fn menu_input_latch(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[13] + 0x230, 1);
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.st_(c.a[13] + 0x230, 1, c.a[0]);
}

/// fill_rect_queue with A4 - A3 (corners to size)
pub fn fill_rect_xy(c: &mut Ctx) {
    c.mmtm_sp(&[4]);
    c.a[4] = c.subxy(c.a[4], c.a[3]);
    if super::call_ptr(c, 0xFF96_A840, 0xFFB8_1CF0) {  // fill_rect_queue
        return;
    }
    c.mmfm_sp(&[4]);
}

/// rect_outline with thickness 3,3 (test-menu boxes)
pub fn menu_box(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.movi(0x0003_0003);
    if super::call_ptr(c, 0xFFB8_1920, 0xFFB8_1DA0) {  // rect_outline
        return;
    }
    c.mmfm_sp(&[0]);
}

/// "SOUND BOARD TEST": 10BA480 / 10BA490 = 0, menu_run FFB87A60
pub fn sound_board_menu(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x010B_A480, 0, c.a[0]);
    c.st_(0x010B_A490, 0, c.a[0]);
    c.a[8] = c.movi(0xFFB8_7A60);
    super::jump_ptr(c, 0xFFB7_C7D0);  // menu_run
}

/// kill process id 13h, become it
pub fn ejb_proc_claim(c: &mut Ctx) {
    c.a[0] = c.movi(0x13);
    if c.call(super::process::process_kill_id, 0xFFB6_07A0) {
        return;
    }
    c.a[0] = c.movi(0x13);
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
}

/// text block FFB66C20: "PLAYER n\nINCREDIBLE WINNING STREAK", "ENTER YOUR INITIALS ..."
pub fn initials_prompt(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.movi(0xFFB6_6C20);
    if c.call(super::text::text_block_load, 0xFFB6_6AD0) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
    super::jump_ptr(c, 0xFFB6_C200);  // text_print
}

/// enter_initials_test, then a restart
pub fn ejb_enter_initials(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB8_5350, 0xFFB6_59A0);  // enter_initials_test
}

pub fn ejb_enter_initials_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_7C00);  // warm_start
}

/// 10BA590 = 0
pub fn audit_mark_clear(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.clr();
    c.st_(0x010B_A590, 0, c.a[0]);
    c.mmfm_sp(&[0]);
}

/// 10BA590 set: A5 = 1010000h
pub fn audit_line_style(c: &mut Ctx) {
    c.mmtm_sp(&[3]);
    c.a[3] = c.ld(0x010B_A590, 0);
    if c.cc(Cc::Eq) {
        return audit_line_style_a1f0(c);
    }
    c.a[5] = c.movi(0x0101_0000);
    audit_line_style_a1f0(c);
}

fn audit_line_style_a1f0(c: &mut Ctx) {
    c.mmfm_sp(&[3]);
}

/// A9's x = A13 +140h
pub fn audit_line_x(c: &mut Ctx) {
    c.mmtm_sp(&[3]);
    c.a[3] = c.ld(c.a[13] + 0x140, 0);
    c.a[9] = c.movx(c.a[3], c.a[9]);
    c.mmfm_sp(&[3]);
}

/// A9's x = A13 +150h
pub fn audit_line_x2(c: &mut Ctx) {
    c.mmtm_sp(&[3]);
    c.a[3] = c.ld(c.a[13] + 0x150, 0);
    c.a[9] = c.movx(c.a[3], c.a[9]);
    c.mmfm_sp(&[3]);
}

/// adj_get(15h), A0 kept
pub fn adj_get_15(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.movi(0x15);
    if c.call(super::cmos::adj_get, 0xFFBB_C640) {
        return;
    }
    c.mmfm_sp(&[0]);
}

/// menu_box with colour 202h
pub fn adj_box_202(c: &mut Ctx) {
    c.mmtm_sp(&[9]);
    c.a[9] = c.movi(0x202);
    if super::call_ptr(c, 0xFFB8_1D20, 0xFFBB_EA00) {  // menu_box
        return;
    }
    c.mmfm_sp(&[9]);
}

/// adj_get 15h, A0 kept
pub fn adj_free_play_15(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.movi(0x15);
    if c.call(super::cmos::adj_get, 0xFFB7_B9D0) {
        return;
    }
    c.mmfm_sp(&[0]);
}

/// the yes action of the bookkeeping clear menu_screen (FFB78810, FFB7BB80): cmos_stats_clear 1..7, back
pub fn bookkeeping_clear_yes(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    c.a[1] = c.movi(0x7);
    if c.call(super::stats::cmos_stats_clear, 0xFFB7_BC80) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_BCA0);
}

/// the yes action of audits_clear_menu_2: cmos_stats_clear 8..47h, back
pub fn audits_clear_yes(c: &mut Ctx) {
    c.a[0] = c.movi(0x8);
    c.a[1] = c.movi(0x47);
    if c.call(super::stats::cmos_stats_clear, 0xFFB7_BDE0) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_BE00);
}

/// cmos_stats_clear_all, custom_msg_off, vram_clear, back
pub fn audits_clear_all(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_07D0, 0xFFB7_7E80) {  // cmos_stats_clear_all
        return;
    }
    if super::call_ptr(c, 0xFFB7_7F00, 0xFFB7_7EA0) {  // custom_msg_off
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB7_7ED0) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_7EF0);
}

/// fatal_lockup 63h
pub fn ejb_error_test(c: &mut Ctx) {
    c.b[0] = c.movi(0x63);
    if super::call_ptr(c, 0xFFB6_1330, 0xFFB8_4FB0) {  // fatal_lockup
        return;
    }
    super::jump_ptr(c, 0xFFB8_4FB0);  // hiddens_disable
}

/// adj_set with A1 kept
pub fn adj_set_keep(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::cmos::adj_set, 0xFFB8_51F0) {
        return;
    }
    c.mmfm_sp(&[1]);
}

/// process dptr_FFBBA3A0 (adj_help_text) for item A13 +100h
pub fn adj_help_spawn(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[13] + 0x100, 1);
    c.a[7] = c.movi(0xFFBB_A3A0);
    if c.call(super::misc::process_create_same, 0xFFBB_A390) {
        return;
    }
}

/// dsw_read_bits & 100h (the test switch)
pub fn dip_test_mode(c: &mut Ctx) {
    if c.call(super::cmos::dsw_read_bits, 0xFFBB_C6A0) {
        return;
    }
    c.a[0] = c.and(c.a[0], 0x100);
    c.a[0] = c.mov(c.a[0]);
}

/// A9 = (A9 + 185h) / 2 + 1
pub fn menu_centre_x(c: &mut Ctx) {
    c.a[9] = c.add(c.a[9], 0x185);
    c.a[9] = c.srl(c.a[9], 0x1);
    c.a[9] = c.add(c.a[9], 0x1);
}

/// adj_draw_value, to_bcd ...
pub fn adj_draw_bcd(c: &mut Ctx) {
    c.mmtm_sp(&[8]);
    if super::call_ptr(c, 0xFFBB_E0C0, 0xFFBB_DDA0) {  // adj_draw_value
        return;
    }
    if c.call(super::cmos::to_bcd, 0xFFBB_DDD0) {
        return;
    }
    super::jump_ptr(c, 0xFFBB_DB60);  // adj_value_print_bcd
}

/// game adjustment item 2 (seen: test_adjust_2): the CUSTOM MULTIPLIERS menu, items FFDE12E0, through test_adjust_menu's body
pub fn custom_mult_menu(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFDE_12E0);
    c.a[14] = c.movi(0x303);
    c.st_(0x010B_A530, 0, c.a[14]);
    super::jump_ptr(c, 0xFFBB_87F0);
}

/// game adjustment item 3 (seen: test_adjust_3): the CUSTOM PRICING menu, items FFDE0C80, through test_adjust_menu's body
pub fn custom_pricing_menu(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFDE_0C80);
    c.a[14] = c.movi(0x303);
    c.st_(0x010B_A530, 0, c.a[14]);
    super::jump_ptr(c, 0xFFBB_87F0);
}

/// A2 += cmos_stat_get(A0) * A3
pub fn coin_book_add(c: &mut Ctx) {
    if c.call(super::stats::cmos_stat_get, 0xFFB7_B8E0) {
        return;
    }
    c.a[3] = c.mpyu(c.a[1], c.a[3]) as u32;
    c.a[2] = c.add(c.a[2], c.a[3]);
}

/// menu_screen FFB8DC90 / FFB8DCB0 with ptr_FFB7BAF0 (coin_cmos_checksum_spoil: the credits reset)
pub fn menu_coins_reset(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_DC90);
    c.a[9] = c.movi(0xFFB7_BAF0);
    c.a[10] = c.movi(0xFFB8_DCB0);
    super::jump_ptr(c, 0xFFB8_2800);  // menu_screen
}

/// menu_screen FFB8DCE0 with bookkeeping_clear_yes (cmos_stats_clear 1..7) and FFB8F340
pub fn audits_clear_menu(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_DCE0);
    c.a[9] = c.movi(0xFFB7_BC10);
    c.a[10] = c.movi(0xFFB8_F340);
    super::jump_ptr(c, 0xFFB8_2800);  // menu_screen
}

/// menu_screen FFB8DD00 with audits_clear_yes and FFB8F4C0
pub fn audits_clear_menu_2(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_DD00);
    c.a[9] = c.movi(0xFFB7_BD70);
    c.a[10] = c.movi(0xFFB8_F4C0);
    super::jump_ptr(c, 0xFFB8_2800);  // menu_screen
}

/// "RESET HIGH SCORES": menu_screen FFB87960 with high_scores_reset_yes and FFB8F630
pub fn reset_high_scores(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_7960);
    c.a[9] = c.movi(0xFFB7_BED0);
    c.a[10] = c.movi(0xFFB8_F630);
    super::jump_ptr(c, 0xFFB8_2800);  // menu_screen
}

/// cmos_write_long, A7 += 40h
pub fn cmos_write_long_40(c: &mut Ctx) {
    if c.call(super::cmos::cmos_write_long, 0xFFB9_2090) {
        return;
    }
    c.a[7] = c.add(c.a[7], 0x40);
}

/// streak_byte_put with A0 = A5
pub fn streak_byte_put_a5(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.mov(c.a[5]);
    super::jump_ptr(c, 0xFFB6_C100);
}

/// streak_byte_put with A0 = A4
pub fn streak_byte_put_a4(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.mov(c.a[4]);
    super::jump_ptr(c, 0xFFB6_C100);
}

/// streak_byte_put with A0 = A3
pub fn streak_byte_put_a3(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.mov(c.a[3]);
    super::jump_ptr(c, 0xFFB6_C100);
}

/// streak_byte_put with A0 = A2
pub fn streak_byte_put_a2(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.mov(c.a[2]);
    super::jump_ptr(c, 0xFFB6_C100);
}

/// cmos_unlock, byte *A7 = A0
pub fn streak_byte_put(c: &mut Ctx) {
    c.stb(0x0148_0000, c.a[0]);
    c.stb(c.a[7], c.a[0]);
}

/// sound_reset_pulse, then sound_send 0
pub fn sound_reset_send(c: &mut Ctx) {
    if c.call(super::boot::sound_reset_pulse, 0xFFB5_A490) {
        return;
    }
    c.a[3] = c.clr();
    super::jump_ptr(c, 0xFFB5_A110);  // sound_send
}

/// clear_rect_queue C80020h .. 3901E0h
pub fn menu_area_clear(c: &mut Ctx) {
    c.a[3] = c.movi(0x00C8_0020);
    c.a[4] = c.movi(0x0039_01E0);
    super::jump_ptr(c, 0xFF96_A870);  // clear_rect_queue
}

/// B0 = B1 when proc +210h (the side) is nonzero
pub fn initials_side_regs(c: &mut Ctx) {
    c.a[7] = c.ld(c.a[13] + 0x210, 0);
    if c.cc(Cc::Eq) {
        return;
    }
    c.b[0] = c.mov(c.b[1]);
}

/// audit value audit_sum_2a_20_21 (menu item handler)
pub fn audit_sum_line(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_A5F0, 0xFFB7_A5B0) {  // audit_sum_2a_20_21
        return;
    }
    c.a[3] = c.mov(c.a[2]);
    super::jump_ptr(c, 0xFFB7_A3B0);  // audit_value_print
}

/// as text_draw_18001 with A14 = 30002h (seen: make random)
pub fn text_draw_30002(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.movi(0x0003_0002);
    super::jump_ptr(c, 0xFFB6_C980);
}

/// adj_digits at x A2h
pub fn adj_digits_a2(c: &mut Ctx) {
    c.mmtm_sp(&[0, 4, 5, 9]);
    c.a[10] = c.movi(0xA2);
    super::jump_ptr(c, 0xFFBB_E7B0);
}

/// adj_digits at x 9Ah
pub fn adj_digits_9a(c: &mut Ctx) {
    c.mmtm_sp(&[0, 4, 5, 9]);
    c.a[10] = c.movi(0x9A);
    super::jump_ptr(c, 0xFFBB_E7B0);
}

/// adj_digits at x B8h
pub fn adj_digits_b8(c: &mut Ctx) {
    c.mmtm_sp(&[0, 4, 5, 9]);
    c.a[10] = c.movi(0xB8);
    super::jump_ptr(c, 0xFFBB_E7B0);
}

/// adj_free_play_15 clear: A3 = 1
pub fn coin_book_free_one(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_B960, 0xFFB7_B930) {  // adj_free_play_15
        return;
    }
    if c.cc(Cc::Ne) {
        return;
    }
    c.a[3] = c.movk(0x1);
}

/// the yes action of menu_screen FFB7BA60: coin_cmos_checksum_spoil (the credits are reset), back
pub fn coins_clear_yes(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_83A0, 0xFFB7_BB20) {  // coin_cmos_checksum_spoil
        return;
    }
    super::pstk_ret(c, 0xFFB7_BB40);
}

/// the yes action of reset_high_scores: streak_defaults_call, back
pub fn high_scores_reset_yes(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_BF20, 0xFFB7_BEF0) {  // streak_defaults_call
        return;
    }
    super::pstk_ret(c, 0xFFB7_BF10);
}

/// video_reset, hud_hide, then display_restart
pub fn display_reset_hud(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF80_6050, 0xFF9B_1FA0) {  // video_reset
        return;
    }
    if c.call(super::hud::hud_hide, 0xFF9B_1FC0) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_1FC0);  // display_restart
}

/// sound_send 43Dh (menu cursor); FFB7EA10 1095h
pub fn menu_sound_move(c: &mut Ctx) {
    c.a[3] = c.movi(0x43D);
    super::jump_ptr(c, 0xFFB5_A110);  // sound_send
}

/// "DIAGNOSTICS"
pub fn test_diagnostics(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_8CE0);
    super::jump_ptr(c, 0xFFB7_C7D0);  // menu_run
}

/// A3 = top-left (XY), A4 = bottom-right: a fill of colour A1 (control 2000000h, E00Ch)
pub fn fill_rect_queue(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 4, 5]);
    super::jump_ptr(c, 0xFF96_A8A0);
}

/// A2 / A3 = A8 +40h / +60h, then menu_title
pub fn menu_title_xy(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[8] + 0x40, 1);
    c.a[3] = c.ld(c.a[8] + 0x60, 0);
    super::jump_ptr(c, 0xFFB7_CEC0);  // menu_title
}

/// sound_send 447h
pub fn menu_sound_enter(c: &mut Ctx) {
    c.a[3] = c.movi(0x447);
    super::jump_ptr(c, 0xFFB5_A110);  // sound_send
}

/// "MONITOR PATTERNS": menu_run FFB8F700
pub fn monitor_patterns(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_F700);
    super::jump_ptr(c, 0xFFB7_C7D0);  // menu_run
}

/// "RED SCREEN": colour_screen 101h
pub fn red_screen(c: &mut Ctx) {
    c.a[1] = c.movi(0x101);
    super::jump_ptr(c, 0xFFB7_C080);  // colour_screen
}

/// "GREEN SCREEN": colour_screen 707h
pub fn green_screen(c: &mut Ctx) {
    c.a[1] = c.movi(0x707);
    super::jump_ptr(c, 0xFFB7_C080);  // colour_screen
}

pub fn unref_ejb_endings_menu(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_57B0);
    super::jump_ptr(c, 0xFFB7_C7D0);  // menu_run
}

/// audit line of cmos_stat 45h
pub fn audit_stat_45_line(c: &mut Ctx) {
    c.a[0] = c.movi(0x45);
    super::jump_ptr(c, 0xFFB7_AA60);
}

/// audit line of cmos_stat 24h
pub fn audit_stat_24_line(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    super::jump_ptr(c, 0xFFB7_AA60);
}

/// jump the item's draw handler (+F0h)
pub fn adj_item_draw(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0xF0, 1);
    c.jump = Some(c.a[0]);
}

pub fn adj_item_draw_b(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[8] + 0x120, 1);
    super::jump_ptr(c, 0xFFBB_DBB0);
}

/// "UTILITIES"
pub fn test_utilities(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_D8D0);
    super::jump_ptr(c, 0xFFB7_C7D0);  // menu_run
}

/// streak_table_defaults
pub fn streak_defaults_call(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB6_B300, 0xFFB7_BF50) {  // streak_table_defaults
        return;
    }
}

/// "... DEFAULT ...": FFB8DED0, A0 = 0, adj_1f_21_push ...
pub fn defaults_restore(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_DED0);
    c.a[0] = c.clr();
    super::jump_ptr(c, 0xFFB7_7480);  // adj_1f_21_push
}

/// "CPU BOARD TEST": diag_restart
pub fn cpu_board_test(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFBA_1DA0);  // diag_restart
}

/// A8 += 8, then text_block_next
pub fn text_block_skip8(c: &mut Ctx) {
    c.a[8] = c.add(c.a[8], 0x8);
    super::jump_ptr(c, 0xFFB7_1510);  // text_block_next
}

/// "BURN-IN TEST": cmos_stat 29h = 0, then the diagnostics (burn_in_start)
pub fn burn_in_test(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFBA_1BD0);  // burn_in_start
}
