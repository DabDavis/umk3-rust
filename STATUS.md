# Status

Checked with `umk3 natcheck ... 600000000 --bot (a bot-played Novice tower, ~14700 frames), plus natcheck of each of the decomp's 125 make-specials input scripts (150.8M each) and 250 make-cpuvs scripts (every special against the CPU, and at skill 9; 200M each)`.

calls: times the original ran; bad: mismatches; irq: mismatches in calls an interrupt came into
(the interrupt changed what the original read; not counted as failures); cycles: the original's average.

## air

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| human_jump_kick | FF8264C0 | not called | | | |
| human_jump_punch | FF826570 | not called | | | |
| jump_kick | FFACADB0 | 1076 | 0 | 0 | 192 |
| jump_kick_done | FFACAFE0 | 1055 | 0 | 0 | 1 |
| jump_punch | FFACB230 | not called | | | |
| jump_punch_done | FFACB460 | not called | | | |
| jump_attack_air | FFACBF70 | 1128 | 0 | 0 | 143 |
| jump_attack_wait | FFACC050 | 13401 | 0 | 0 | 82 |
| jump_attack_frame | FFACC0A0 | 13378 | 0 | 0 | 515 |
| jump_attack_landed | FFACC460 | 121 | 0 | 0 | 12 |
| jump_kick_land_wait | FFACC480 | 978 | 0 | 0 | 165 |
| jump_kick_land_slept | FFACC510 | 974 | 0 | 0 | 9 |
| jump_attack_hit_stamp | FFACB6D0 | 978 | 0 | 0 | 10 |

## anim

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_set_frame | FF9BA1A0 | 341380 | 0 | 0 | 112 |
| anim_step | FF9BA590 | 394661 | 0 | 0 | 98 |
| char_anim_step | FF9BA4A0 | 1404 | 0 | 0 | 48 |
| anim_set_rate | FF9BBB00 | 55634 | 0 | 0 | 17 |
| anim_tick | FF9BBCB0 | 1703751 | 0 | 0 | 27 |
| anim_step_stub | FFB3A1E0 | 174 | 0 | 0 | 137 |

## animcmd

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_cmd_goto | FF9BAF50 | 21516 | 0 | 0 | 35 |
| anim_cmd_flip_x | FF9BAF80 | 703 | 0 | 0 | 296 |
| anim_cmd_nudge_x | FF9BAFC0 | 819 | 0 | 0 | 141 |
| anim_cmd_nudge | FF9BB030 | 26 | 0 | 0 | 160 |
| anim_cmd_last_frame | FF9BB0A0 | 143 | 0 | 0 | 141 |
| anim_cmd_call | FF9BAF10 | 676 | 0 | 0 | 6 |
| anim_cmd_called | FF9BAF30 | 676 | 0 | 0 | 78 |
| anim_cmd_sound | FF9BAEB0 | not called | | | |
| anim_cmd_if_char | FF9BAE20 | 22918 | 0 | 0 | 97 |
| anim_cmd_flip_y | FF9BADE0 | not called | | | |
| anim_cmd_at_opp | FF9BAC90 | 552 | 0 | 0 | 138 |
| anim_cmd_spawn_obj | FF9BA9C0 | 638 | 0 | 0 | 1394 |
| anim_cmd_attached | FF9BAB80 | 2332 | 0 | 0 | 382 |
| attached_anim_step | FF9BABB0 | 7787 | 0 | 0 | 170 |
| anim_cmd_palette | FF9BA940 | 96 | 0 | 0 | 916 |
| anim_cmd_attached_end | FF9BA8E0 | 5455 | 0 | 0 | 185 |
| anim_cmd_char_sound | FF9BA890 | 408 | 0 | 0 | 147 |
| obj_flip_y | FF9BC7B0 | not called | | | |
| obj_copy_pos | FF9BCD40 | 10692 | 0 | 0 | 43 |
| palette_temp | FFB04290 | 524 | 0 | 0 | 700 |
| attached_follow | FFAEB7B0 | 576 | 0 | 0 | 14 |
| stage_anim_obj_proc | FF95A530 | 56003 | 0 | 0 | 413 |
| stage_anim_obj_played | FF95A5C0 | 54775 | 0 | 0 | 423 |
| char_case_inline | FFB3A240 | 2180 | 0 | 6 | 8405 |

## attack

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| do_attack | FFAFEFE0 | 1295 | 0 | 0 | 494 |
| do_attack_noanim | FFAFEE60 | 52 | 0 | 0 | 543 |
| do_attack_behind | FFAFEEC0 | 442 | 0 | 0 | 600 |
| do_attack_check | FFAFF110 | 2935 | 0 | 0 | 1025 |
| do_attack_slept | FFAFF1A0 | 1415 | 0 | 0 | 628 |
| shake_screen | FFB53F20 | 3101 | 0 | 0 | 245 |
| projectile_hit | FFAB5AF0 | 8357 | 0 | 0 | 732 |
| opp_is_motaro | FFAB5CC0 | 8661 | 0 | 0 | 32 |
| opp_jade_glow | FFAB5040 | 8929 | 0 | 0 | 23 |
| opp_char_word | FF9B94A0 | 150 | 0 | 0 | 59 |
| opp_proc_flag2 | FFAB5E70 | 64 | 0 | 0 | 21 |
| close_kick | FF9F22F0 | 162 | 0 | 0 | 807 |
| close_kick_done | FF9F2410 | 159 | 0 | 0 | 41 |
| close_kick_recover | FF9F2590 | 6 | 0 | 0 | 177 |
| close_hp | FF9F2650 | 123 | 0 | 0 | 696 |
| close_hp_anim | FF9F27B0 | 123 | 0 | 0 | 378 |
| close_hp_done | FF9F2880 | 110 | 0 | 0 | 31 |
| close_hp_recover | FF9F29C0 | 3 | 0 | 0 | 39 |
| close_hp_end | FF9F85E0 | not called | | | |
| anim_rock | FFAF0D30 | 112 | 0 | 0 | 273 |
| anim_rock_half | FFAF0DF0 | 338 | 0 | 0 | 254 |
| anim_rock_back | FFAF0E60 | 328 | 0 | 0 | 202 |
| banner_scale_pos | FFB4B4C0 | 10630 | 0 | 0 | 105 |
| kombo_press_clear | FF9F80C0 | 297 | 0 | 0 | 31 |
| throw_try | FF825520 | 129 | 0 | 0 | 131 |
| throw_try_tail | FF825780 | 9 | 0 | 0 | 200 |
| human_lp | FF824760 | 129 | 0 | 0 | 531 |
| human_lp_swing | FF824860 | 117 | 0 | 0 | 259 |
| human_lp_swung | FF8249E0 | 108 | 0 | 0 | 884 |
| human_lp_pressed | FF824B30 | 108 | 0 | 0 | 2 |
| human_close_kick | FF825D90 | 206 | 0 | 0 | 40 |
| human_hk | FF8261A0 | 66 | 0 | 0 | 165 |
| human_lk | FF826330 | 140 | 0 | 0 | 155 |
| human_close_hp | FF8253F0 | 186 | 0 | 0 | 65 |
| human_hp | FF823BB0 | 186 | 0 | 0 | 414 |
| human_hp_swing | FF823C70 | 151 | 0 | 0 | 255 |
| human_hp_swung | FF823DF0 | 137 | 0 | 0 | 842 |
| human_hp_pressed | FF823F00 | 133 | 0 | 0 | 2 |
| block_close_hp | FFAEFD10 | 21 | 0 | 0 | 1165 |
| fight_banner | FFB4AD00 | 618 | 0 | 0 | 1866 |
| finish_him_banner | FFB4AD80 | 42 | 0 | 0 | 1248 |
| finish_her_banner | FFB4AE10 | 8 | 0 | 0 | 969 |
| banner_zoom | FFB4AE90 | 668 | 0 | 0 | 1730 |
| banner_zoom_step | FFB4B180 | 10622 | 0 | 0 | 279 |
| banner_flash_dark | FFB4B300 | 3940 | 0 | 0 | 368 |
| banner_flash_next | FFB4B3B0 | 3934 | 0 | 0 | 341 |
| banner_done | FFB4B460 | 638 | 0 | 0 | 276 |

## bg

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| bg_block_search | FF9669A0 | 431355 | 0 | 0 | 94 |
| bg_layer_stream | FF966C60 | 431355 | 0 | 0 | 767 |
| bg_stream | FF947A90 | 91086 | 0 | 0 | 3972 |
| bg_layer_window | FF947C30 | 431355 | 0 | 0 | 781 |
| bg_modules_spawn | FF966E80 | 431355 | 0 | 0 | 391 |
| bg_module_spawn | FF967250 | 431355 | 0 | 0 | 312 |
| bg_block_obj | FF967840 | 24290 | 0 | 0 | 1061 |
| bg_cull | FF967DA0 | 2127809 | 0 | 0 | 108 |
| bg_clear | FF966600 | 4886 | 0 | 0 | 5040 |
| scroll_all_set | FF9B62A0 | 6653 | 0 | 0 | 34 |
| stage_bg_finish | FF961FD0 | 632 | 0 | 0 | 1275 |
| obj_set_xy_scrolled | FF95A460 | 1228 | 0 | 0 | 41 |
| stage_bg_setup | FF9480F0 | 1767 | 0 | 0 | 141 |
| stage_bg_load | FF947900 | 1001 | 0 | 0 | 152 |

## buttons

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| p1_press_hp | FF81ADD0 | 1965 | 0 | 0 | 283 |
| p1_press_lp | FF81AE30 | 1106 | 0 | 0 | 458 |
| p1_press_bl_go | FF81AF00 | 1063 | 0 | 0 | 291 |
| p1_press_hk | FF81AF50 | 572 | 0 | 0 | 552 |
| p1_press_lk | FF81AFA0 | 950 | 0 | 0 | 483 |
| p1_press_up | FF81AFF0 | 475 | 0 | 0 | 413 |
| p1_press_down | FF81B050 | 2166 | 0 | 0 | 209 |
| p1_press_left | FF81B0B0 | 1918 | 0 | 0 | 284 |
| p1_press_right | FF81B110 | 3767 | 0 | 0 | 126 |
| p2_press_hp | FF81B170 | not called | | | |
| p2_press_lp | FF81B1D0 | not called | | | |
| p2_press_bl_go | FF81B2A0 | not called | | | |
| p2_press_hk | FF81B2F0 | not called | | | |
| p2_press_lk | FF81B340 | not called | | | |
| p2_press_up | FF81B390 | not called | | | |
| p2_press_down | FF81B3F0 | not called | | | |
| p2_press_right | FF81B450 | not called | | | |
| p2_press_left | FF81B4B0 | not called | | | |
| p1_press_rn | FF81B510 | 677 | 0 | 0 | 493 |
| p2_press_rn | FF81B560 | not called | | | |
| p1_release_hp | FF81B610 | 1952 | 0 | 0 | 141 |
| p1_release_lp | FF81B670 | 1100 | 0 | 0 | 235 |
| p1_release_bl | FF81B6D0 | 976 | 0 | 0 | 223 |
| p1_release_hk | FF81B730 | 569 | 0 | 0 | 234 |
| p1_release_lk | FF81B790 | 950 | 0 | 0 | 196 |
| p1_release_rn | FF81B7F0 | 675 | 0 | 0 | 434 |
| p2_release_rn | FF81B850 | not called | | | |
| p2_release_hp | FF81B8B0 | not called | | | |
| p2_release_lp | FF81B910 | not called | | | |
| p2_release_bl | FF81B970 | not called | | | |
| p2_release_hk | FF81B9D0 | not called | | | |
| p2_release_lk | FF81BA30 | not called | | | |
| p1_press_bl | FF81AE80 | 1063 | 0 | 0 | 302 |
| p2_press_bl | FF81B220 | not called | | | |
| button_event | FF81BAF0 | 20881 | 0 | 0 | 198 |
| button_gate_p1 | FF81C720 | 20881 | 0 | 0 | 36 |
| button_gate_p2 | FF81C6D0 | not called | | | |

## camera

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| camera_proc | FF948800 | 633 | 0 | 0 | 87 |
| camera_start | FF948860 | 633 | 0 | 0 | 125 |
| camera_frame | FF9488E0 | 675045 | 0 | 0 | 261 |
| camera_after_layers | FF949050 | 42986 | 0 | 0 | 166 |
| camera_y_track | FF9490E0 | 675045 | 0 | 0 | 72 |
| camera_speeds_clear | FF94B110 | 637950 | 0 | 0 | 35 |
| world_scroll | FF9A2E20 | 682376 | 0 | 0 | 43 |
| run_meter_tick | FF8191E0 | 2950000 | 0 | 0 | 38 |
| bar_follow | FF8192B0 | 5900000 | 0 | 0 | 21 |
| sound_slot_play | FFB59570 | not called | | | |
| sound_slot_timers | FFB59A20 | 1475001 | 0 | 0 | 43 |
| sound_slot_timers_1 | FFB59B40 | not called | | | |
| sound_slot_timers_2 | FFB59CA0 | not called | | | |
| sound_slot_timers_3 | FFB59E00 | not called | | | |

## cmos

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| cmos_page | FFB91A40 | 634583 | 0 | 0 | 7 |
| cmos_page_adj | FFB910C0 | 46705 | 0 | 0 | 33 |
| cmos_page_0 | FFB91160 | 141207 | 0 | 0 | 43 |
| nop_a0 | FFB91530 | 2256 | 0 | 0 | 16 |
| nop_a0 | FFB91570 | 2256 | 0 | 0 | 16 |
| cmos_peek_byte | FFB91A50 | 5562445 | 0 | 0 | 13 |
| cmos_poke_byte | FFB91AA0 | 487678 | 0 | 0 | 9 |
| cmos_read_byte | FFB91AF0 | 5128157 | 0 | 0 | 26 |
| cmos_read_word | FFB91B50 | 393411 | 0 | 0 | 82 |
| cmos_read_word_next | FFB91C70 | 102637 | 0 | 0 | 95 |
| cmos_read_long | FFB91CD0 | 102637 | 0 | 0 | 220 |
| cmos_poke_byte_next | FFB91E50 | 242336 | 0 | 0 | 21 |
| cmos_write_word | FFB91EA0 | 242336 | 0 | 0 | 75 |
| cmos_write_word_next | FFB91F60 | 80236 | 0 | 0 | 87 |
| cmos_write_long | FFB91FB0 | 80236 | 0 | 0 | 207 |
| adj_checksum_ok | FFB908E0 | 22976 | 0 | 0 | 6086 |
| adj_fix_checksum | FFB90AB0 | not called | | | |
| adj_addr | FFB90E50 | 22976 | 0 | 0 | 69 |
| adj_get | FFB90B90 | 22600 | 0 | 0 | 6481 |
| adj_set | FFB90D20 | 376 | 0 | 0 | 398 |
| streak_table_sum | FFB6BB30 | 376 | 0 | 0 | 1751 |
| cmos_page_c0 | FFB6BC50 | 752 | 0 | 0 | 49 |
| cmos_page_0_ret | FFB6BD10 | 752 | 0 | 0 | 66 |
| dsw_read_bits | FFBAA5C0 | 2884 | 0 | 0 | 247 |
| to_bcd | FFBB8480 | 752 | 0 | 0 | 216 |
| adj_names_match | FFB90EE0 | 376 | 0 | 0 | 667 |
| adj_get_page40 | FFB97AA0 | 3006 | 0 | 0 | 6676 |
| streak_sum_get | FFB6BA30 | 376 | 0 | 0 | 143 |
| dip_options | FF81D4D0 | 376 | 0 | 0 | 278 |
| test_mode_wanted | FFB7C640 | 376 | 0 | 0 | 273 |
| credits_take_nop | FF81D4C0 | 501 | 0 | 0 | 7 |

## coin

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| coin_debounce | FFB99500 | 1522543 | 0 | 0 | 22 |
| coin_units_get | FFB97CC0 | 3885 | 0 | 0 | 109 |
| free_play | FFB95B80 | 2635 | 0 | 0 | 6554 |
| coin_cmos_checksum | FFB97F10 | 6642 | 0 | 0 | 361 |
| coin_units_set | FFB97D70 | 2004 | 0 | 0 | 102 |
| coin_meter_on | FFB92710 | 1002 | 0 | 0 | 31 |
| coin_meter_off | FFB92820 | 1002 | 0 | 0 | 31 |
| slam_proc_find | FFB99C30 | 2004 | 0 | 0 | 124 |
| coin_sound | FFB96C60 | 1002 | 0 | 0 | 93 |
| credits_max | FFB976D0 | 2004 | 0 | 0 | 6885 |
| coin_units_adjs | FFB97940 | 1002 | 0 | 0 | 19178 |
| coin_cmos_checksum_write | FFB980E0 | 1503 | 0 | 0 | 391 |
| coin_units_addto | FFB97C20 | 1002 | 0 | 0 | 246 |
| coin_meter_proc | FFB92430 | 2004 | 0 | 0 | 118 |
| coin_meter_ticked | FFB92640 | 1002 | 0 | 0 | 101 |
| coin_meter_next | FFB926D0 | 1002 | 0 | 0 | 103 |
| coin_cmos_check | FFB981C0 | 5139 | 0 | 0 | 425 |
| coin_in_game | FFB96C10 | 625 | 0 | 0 | 96 |
| coin_proc_die | FFB96C30 | 625 | 0 | 0 | 74 |

## combo

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| combo_end | FF9AECE0 | 24022 | 0 | 0 | 155 |
| combo_end_tail | FF9AEF90 | 24022 | 0 | 0 | 72 |
| spawn_misc_proc | FFB3B6C0 | 2627 | 0 | 0 | 95 |
| flags_200_by_char | FFB041B0 | 25398 | 0 | 0 | 34 |
| fighter_palette | FFB04340 | 44897 | 0 | 0 | 9 |

## cpu

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| round_end_jump_jmp | FFB39FD0 | 147455 | 0 | 0 | 17 |
| anim_tick_stub | FFB3A120 | 182437 | 0 | 0 | 53 |
| char_anim_stub | FFB3A1B0 | 6186 | 0 | 0 | 28 |
| fighter_stop_jmp2 | FFB3A060 | 7318 | 0 | 0 | 75 |
| cpu_walk_fwd_start | FFB28E60 | 3477 | 0 | 0 | 146 |
| cpu_walk_to | FFB22890 | 3427 | 0 | 0 | 344 |
| cpu_walk_loop | FFB228E0 | 76009 | 0 | 0 | 140 |
| cpu_walk_frame | FFB22980 | 75820 | 0 | 0 | 292 |
| cpu_walk_reacted | FFB229E0 | 75736 | 0 | 0 | 172 |
| cpu_react | FFB2BBF0 | 331562 | 0 | 0 | 44 |
| cpu_walk_back_to | FFB22D80 | 1373 | 0 | 0 | 350 |
| cpu_walkb_loop | FFB22DD0 | 29224 | 0 | 0 | 141 |
| cpu_walkb_frame | FFB22E70 | 29182 | 0 | 0 | 332 |
| cpu_walkb_reacted | FFB22EB0 | 29153 | 0 | 0 | 218 |
| cpu_walk_back_start | FFB28E20 | 1906 | 0 | 0 | 151 |
| cpu_walk_start_tail | FFB28E90 | 5383 | 0 | 0 | 87 |
| run_begin | FF821CD0 | 82 | 0 | 0 | 325 |
| cpu_run_to | FFB22A40 | 64 | 0 | 0 | 330 |
| cpu_run_frame | FFB22B10 | 614 | 0 | 0 | 368 |
| cpu_run_reacted | FFB22BA0 | 614 | 0 | 0 | 169 |
| cpu_move_end | FFB22F70 | 4523 | 0 | 0 | 87 |
| cpu_turn_around | FFB27B00 | 111 | 0 | 0 | 323 |
| cpu_turned | FFB27B90 | 109 | 0 | 0 | 347 |
| cpu_turn | FFB27BB0 | 117 | 0 | 0 | 299 |
| cpu_turn_frame | FFB27D30 | 575 | 0 | 0 | 207 |
| cpu_turn_reacted | FFB27D50 | 575 | 0 | 0 | 166 |
| cpu_return | FFB3A210 | 2964 | 0 | 0 | 9 |
| cpu_stance | FFB28C30 | 2678 | 0 | 0 | 232 |
| cpu_stance_wait | FFB24DA0 | 768 | 0 | 0 | 411 |
| cpu_stance_loop | FFB24DC0 | 70971 | 0 | 0 | 252 |
| cpu_stance_reacted | FFB24E00 | 70925 | 0 | 0 | 157 |
| cpu_stance_slept | FFB24EC0 | 70787 | 0 | 0 | 250 |
| cpu_wait_until | FFB24FE0 | 1577 | 0 | 0 | 234 |
| cpu_wait_loop | FFB25000 | 133754 | 0 | 0 | 276 |
| cpu_wait_reacted | FFB25050 | 133736 | 0 | 0 | 183 |
| cpu_wait_tested | FFB25070 | 133736 | 0 | 0 | 89 |
| cpu_wait_slept | FFB25100 | 132965 | 0 | 0 | 275 |
| cpu_wait_until_2 | FFB25120 | 333 | 0 | 0 | 235 |
| cpu_wait2_loop | FFB25140 | 5320 | 0 | 0 | 226 |
| cpu_wait2_reacted | FFB25190 | 5320 | 0 | 0 | 123 |
| cpu_wait2_tested | FFB251B0 | 5320 | 0 | 0 | 84 |
| cpu_wait2_slept | FFB25240 | 4987 | 0 | 0 | 214 |
| cpu_fighter_proc | FFB20CB0 | 495 | 0 | 0 | 293 |
| char_round_hook | FF826ED0 | 1240 | 0 | 0 | 33 |
| cpu_proc_init | FFB2BB30 | 495 | 0 | 0 | 22 |
| wait_fight_start | FF9B09B0 | 1240 | 0 | 0 | 219 |
| wait_fight_slept | FF9B0A30 | 117875 | 0 | 0 | 138 |
| cpu_round_open | FFB20D80 | 109 | 0 | 0 | 260 |
| jump_inline_table | FFB26FD0 | 213 | 0 | 0 | 163 |
| jump_random_inline | FFB27050 | 4059 | 0 | 0 | 532 |
| cpu_think | FFB210E0 | 2373 | 0 | 6 | 2798 |
| cpu_think_reacted | FFB21180 | 1970 | 0 | 6 | 5576 |
| cpu_think_case | FFB21230 | 2095 | 0 | 8 | 13287 |
| cpu_think_upright | FFB212E0 | 2290 | 0 | 2 | 1642 |
| cpu_think_paused | FFB21300 | 2610 | 0 | 0 | 713 |
| cpu_think_range | FFB21340 | 2338 | 0 | 0 | 761 |
| cpu_mid | FFB216A0 | 1945 | 0 | 0 | 646 |
| cpu_near | FFB217E0 | 1050 | 0 | 18 | 23857 |
| cpu_close | FFB21B50 | 131 | 0 | 0 | 879 |
| cpu_maybe_wait | FFB21C90 | 2691 | 0 | 0 | 120 |
| opp_approaching | FFB29730 | 243 | 0 | 0 | 20 |
| fighter_low | FF9B1910 | 8601 | 0 | 0 | 117 |
| cpu_vs_kano_charge | FFB39350 | 1107 | 0 | 0 | 35 |
| cpu_opp_ninja_run | FFB2E320 | not called | | | |
| cpu_jump_far | FFB24270 | 74 | 0 | 0 | 480 |
| cpu_to_neutral_a | FFB242E0 | 68 | 0 | 0 | 349 |
| cpu_air_crossup_kick | FFB26050 | 9477 | 0 | 0 | 45 |
| cpu_to_neutral_b | FFB26230 | 581 | 0 | 0 | 347 |
| cpu_jump_kick_in_call | FFB26250 | 48 | 0 | 0 | 8 |
| cpu_to_neutral_c | FFB262C0 | not called | | | |
| cpu_to_neutral | FFB3A090 | 4816 | 0 | 0 | 343 |
| jump_angled_begin | FF8221F0 | 1428 | 0 | 0 | 343 |
| jump_angled_landed | FF8225E0 | 334 | 0 | 0 | 3 |
| cpu_jump_params | FFB24600 | 1806 | 0 | 0 | 47 |
| cpu_jump_go_none | FFB241C0 | 117 | 0 | 0 | 410 |
| cpu_jump_go | FFB241D0 | 1211 | 0 | 0 | 409 |
| cpu_jump_at | FFB24300 | 117 | 0 | 0 | 470 |
| cpu_jump_at_air | FFB243C0 | not called | | | |
| cpu_to_neutral_d | FFB24550 | not called | | | |
| cpu_sweep | FFB26550 | 442 | 0 | 0 | 920 |
| cpu_sweep_done | FFB265C0 | 92 | 0 | 0 | 602 |
| cpu_uppercut | FFB26670 | 26 | 0 | 0 | 442 |
| cpu_to_neutral_e | FFB266E0 | 16 | 0 | 0 | 350 |
| cpu_hk | FFB26700 | 4 | 0 | 0 | 8 |
| cpu_to_neutral_f | FFB26770 | 4 | 0 | 0 | 349 |
| cpu_lp | FFB26790 | 488 | 0 | 0 | 591 |
| cpu_hp | FFB267F0 | 2 | 0 | 0 | 594 |
| cpu_to_neutral_g | FFB268B0 | 444 | 0 | 0 | 347 |
| cpu_attack | FFB268D0 | 490 | 0 | 0 | 576 |
| cpu_attack_play | FFB26990 | 1250 | 0 | 0 | 246 |
| cpu_attack_active | FFB26A10 | 1228 | 0 | 0 | 1376 |
| cpu_attack_slept | FFB26B20 | 1020 | 0 | 0 | 246 |
| cpu_attack_active2 | FFB26BA0 | 1018 | 0 | 0 | 1360 |
| cpu_attack_slept2 | FFB26CB0 | 760 | 0 | 0 | 248 |
| cpu_attack_done | FFB26EC0 | 444 | 0 | 0 | 31 |
| cpu_step_in | FFB22730 | 434 | 0 | 0 | 360 |
| cpu_step_in_done | FFB227E0 | 434 | 0 | 0 | 347 |
| cpu_walk_in_40 | FFB25F00 | 578 | 0 | 0 | 358 |
| cpu_walk_in_40_done | FFB25FB0 | 564 | 0 | 0 | 463 |
| cpu_jump_in_crossup | FFB25FE0 | 568 | 0 | 0 | 460 |
| cpu_jump_go_call | FFB240E0 | 616 | 0 | 0 | 416 |
| cpu_to_neutral_h | FFB24150 | 2 | 0 | 0 | 349 |
| cpu_air_kick_near80 | FFB255A0 | 10047 | 0 | 0 | 48 |
| cpu_to_neutral_i | FFB25700 | 460 | 0 | 0 | 347 |
| cpu_jump_back_params | FFB24710 | 434 | 0 | 0 | 46 |
| cpu_jump_back | FFB23F80 | 217 | 0 | 0 | 518 |
| cpu_jump_back_go | FFB24170 | 217 | 0 | 0 | 410 |
| cpu_jump_back_do | FFB23EF0 | 217 | 0 | 0 | 526 |
| cpu_to_neutral_j | FFB23F60 | 217 | 0 | 0 | 347 |
| cpu_close_punch | FFB25C90 | 99 | 0 | 0 | 944 |
| cpu_to_neutral_k | FFB25D80 | 77 | 0 | 0 | 347 |
| cpu_close_kick | FFB25DA0 | 144 | 0 | 0 | 859 |
| cpu_to_neutral_l | FFB25E50 | 136 | 0 | 0 | 340 |
| cpu_lk | FFB25E70 | 818 | 0 | 0 | 432 |
| cpu_to_neutral_m | FFB25EE0 | 774 | 0 | 0 | 347 |
| opp_low | FF9B19B0 | 143 | 0 | 0 | 159 |
| opp_attacking | FFB295B0 | 242 | 0 | 0 | 37 |
| cpu_block_hold | FFB274D0 | 135 | 0 | 0 | 87 |
| cpu_block_slept | FFB27520 | 125 | 0 | 0 | 127 |
| cpu_pause | FFB24C20 | 752 | 0 | 0 | 532 |
| cpu_to_neutral_n | FFB24D80 | 570 | 0 | 0 | 347 |
| cpu_to_neutral_o | FFB230D0 | 311 | 0 | 0 | 347 |
| cpu_to_neutral_p | FFB231A0 | 334 | 0 | 0 | 341 |
| cpu_to_neutral_q | FFB233D0 | 2 | 0 | 0 | 349 |
| cpu_to_neutral_r | FFB234B0 | not called | | | |
| cpu_to_neutral_s | FFB23CA0 | not called | | | |
| cpu_to_neutral_t | FFB25C70 | 90 | 0 | 0 | 347 |
| cpu_to_neutral_u | FFB287B0 | not called | | | |
| cpu_cornered | FFB224C0 | 85 | 0 | 0 | 489 |
| cpu_punish | FFB22FC0 | 454 | 0 | 0 | 284 |
| cpu_back_off | FFB230F0 | 348 | 0 | 0 | 365 |
| cpu_walk_in | FFB231C0 | 2351 | 0 | 0 | 356 |
| cpu_walk_in_done | FFB23270 | 492 | 0 | 30 | 130558 |
| cpu_jump_in | FFB23290 | 1106 | 0 | 0 | 412 |
| cpu_jump_punch_in | FFB233F0 | not called | | | |
| cpu_run_in | FFB234D0 | 631 | 0 | 0 | 407 |
| cpu_run_in_40 | FFB23530 | 50 | 0 | 0 | 343 |
| cpu_run_in_done | FFB235E0 | 32 | 0 | 0 | 1080 |
| cpu_special_try | FFB23830 | 1029 | 0 | 0 | 407 |
| cpu_special_2 | FFB23890 | 11 | 0 | 0 | 38 |
| cpu_special_near | FFB23910 | 1579 | 0 | 0 | 398 |
| cpu_projectile | FFB23B00 | 553 | 0 | 0 | 408 |
| cpu_projectile_go | FFB23B30 | 80 | 0 | 0 | 36 |
| cpu_move_3_2b | FFB23C10 | not called | | | |
| cpu_skill_2plus | FFB23CC0 | 555 | 0 | 0 | 18 |
| cpu_move_2 | FFB39F60 | 11 | 0 | 0 | 8 |
| cpu_close_throw | FFB25B80 | 92 | 0 | 0 | 325 |
| cpu_block_now | FFB28680 | 29 | 0 | 0 | 435 |
| cpu_block_now_held | FFB28720 | 10 | 0 | 0 | 107 |
| cpu_stand_up | FFB258F0 | 42 | 0 | 0 | 255 |
| cpu_stand_up_1 | FFB25A00 | 42 | 0 | 0 | 176 |
| cpu_stand_up_1r | FFB25A20 | 40 | 0 | 0 | 244 |
| cpu_stand_up_2 | FFB25AC0 | 40 | 0 | 0 | 292 |
| cpu_stand_up_2r | FFB25AE0 | 40 | 0 | 0 | 242 |
| cpu_stand_up_3 | FFB25B60 | 40 | 0 | 0 | 12 |
| cpu_close_punish | FFB37F40 | 37 | 0 | 0 | 17 |
| cpu_jump_away_or_at | FFB27FB0 | 219 | 0 | 0 | 580 |
| cpu_jump_up_wait | FFB24040 | not called | | | |
| skill_word | FFB39E70 | 1239 | 0 | 0 | 17 |
| cpu_skill_set | FF816370 | 267 | 0 | 0 | 17 |
| cpu_jump_at_then_back | FFB28130 | 41 | 0 | 0 | 477 |
| cpu_jump_at_back | FFB281A0 | 41 | 0 | 0 | 520 |
| cpu_skill_next | FF816420 | 8 | 0 | 0 | 79 |
| cpu_level_get | FF816230 | 261 | 0 | 0 | 16 |
| cpu_answer_chance | FFB39A00 | 1558 | 0 | 0 | 118 |
| cpu_react_resume | FFB390F0 | 4478 | 0 | 0 | 204 |
| cpu_vs_615_623 | FFB341B0 | 8 | 0 | 0 | 371 |
| cpu_vs_615_623_walked | FFB34260 | 8 | 0 | 0 | 261 |
| cpu_vs_615_623_waited | FFB34320 | 8 | 0 | 0 | 1078 |
| cpu_ans_throw_or_block | FFB37DA0 | 6 | 0 | 0 | 567 |
| cpu_skill_add | FF816330 | 8 | 0 | 0 | 23 |
| cpu_vs_jump_kicked | FFB2DAA0 | 141 | 0 | 0 | 1423 |
| cpu_jump_a14 | FFB25850 | 1498 | 0 | 0 | 707 |
| cpu_stand_then_neutral | FFB25860 | 32 | 0 | 0 | 267 |
| cpu_stood_neutral | FFB258D0 | 30 | 0 | 0 | 348 |
| x_distance_stub | FFB3A180 | 255191 | 0 | 0 | 29 |
| cpu_rets | FFB29B50 | 30488 | 0 | 0 | 7 |
| cpu_answer_pick | FFB397A0 | 397 | 0 | 1 | 730 |
| cpu_answer_pick_a1 | FFB397C0 | 486 | 0 | 0 | 496 |
| cpu_vs_hp | FFB38620 | 1672 | 0 | 0 | 246 |
| cpu_vs_lp | FFB38650 | 1516 | 0 | 0 | 271 |
| cpu_vs_punch | FFB38670 | 3194 | 0 | 0 | 250 |
| cpu_react_clear | FFB390C0 | 3160 | 0 | 0 | 199 |
| cpu_vs_close_attack | FFB37D20 | 18 | 0 | 0 | 520 |
| cpu_vs_stryker_dbhp | FFB31140 | 12 | 0 | 0 | 551 |
| cpu_walk_in_long | FFB22870 | 44 | 0 | 0 | 367 |

## create

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_create_image_pal | FF9B2E60 | 59897 | 0 | 0 | 536 |
| obj_create_image_nopal | FF9B2F50 | 42 | 0 | 0 | 170 |
| obj_create_at | FF9B2FA0 | 1235 | 0 | 0 | 807 |
| obj_create_xy | FF9B3030 | not called | | | |
| obj_create_flag1 | FF9B30A0 | 30043 | 0 | 0 | 846 |
| obj_create | FF9B30E0 | 56132 | 0 | 0 | 577 |
| obj_create_nopal | FF9B3120 | 42 | 0 | 0 | 197 |
| stage_obj_alloc | FF9B31A0 | not called | | | |
| proc_obj_create | FF9B3440 | 3868 | 0 | 0 | 1483 |
| obj_create_parts | FF9B3A90 | 5169 | 0 | 0 | 1065 |
| obj_alloc_image | FF9B3C10 | 65108 | 0 | 0 | 518 |
| box_obj_create | FF9B2370 | 3765 | 0 | 0 | 306 |

## fade

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fade_step_proc | FF96D700 | 27934 | 0 | 0 | 5430 |
| fade_step_slept | FF96D870 | 200265 | 0 | 0 | 4432 |
| fade_step_done | FF96D8D0 | 27854 | 0 | 0 | 112 |
| fade_palette_step | FF96D900 | 200345 | 0 | 0 | 4827 |
| colour_scale | FF96E990 | 90614 | 0 | 0 | 113 |
| fade_out_proc | FF96E630 | 623 | 0 | 0 | 182 |
| fade_out_next | FF96E760 | 19305 | 0 | 0 | 177 |
| fade_proc | FF96E7A0 | 1501 | 0 | 0 | 209 |
| fade_next | FF96E880 | 69185 | 0 | 0 | 214 |

## fighter

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| char_anim_play | FF9BB100 | 3522 | 0 | 0 | 277 |
| char_anim_last | FF9BA120 | 459 | 0 | 0 | 57 |
| turn_around | FFACA240 | 607 | 0 | 0 | 406 |
| turn_around_back | FFACA3C0 | 575 | 0 | 0 | 13 |
| turn_around_ret | FFACA420 | 575 | 0 | 0 | 9 |
| block_release | FFAC9F70 | 437 | 0 | 0 | 306 |
| block_release_2 | FFACA0B0 | 433 | 0 | 0 | 236 |
| block_release_ret | FFACA140 | 421 | 0 | 0 | 9 |
| char_anim_at | FF9BB240 | 78 | 0 | 0 | 190 |
| char_anim_alt_at | FF9BB2C0 | not called | | | |
| opp_char_anim_at | FF9BB380 | 5 | 0 | 0 | 195 |
| stand_on_floor | FFB050B0 | 3435 | 0 | 0 | 28 |
| dark_flash_38 | FF9A9950 | 248 | 0 | 0 | 21 |
| proc_vars_clear | FF9B2240 | 1248 | 0 | 0 | 466 |
| grab_wait_release | FFABF4D0 | 102 | 0 | 0 | 111 |
| grab_wait_release_tick | FFABF550 | 2613 | 0 | 0 | 101 |
| health_fill_proc | FFB47C90 | 620 | 0 | 0 | 141 |
| health_fill_next | FFB47E80 | 50100 | 0 | 0 | 121 |
| combo_number | FFB47150 | 292 | 0 | 0 | 2446 |
| char_parts_list | FFB040D0 | 3276 | 0 | 0 | 29 |
| fighter_start_x | FFB02700 | 1248 | 0 | 0 | 36 |
| spawn_side_proc | FFAB5540 | 503 | 0 | 0 | 139 |
| throw_anim | FFABEAE0 | 102 | 0 | 0 | 158 |
| fighter_shadow_y | FFB02880 | 1248 | 0 | 0 | 15 |
| fighter_alt_palette | FFB04460 | 5 | 0 | 0 | 1445 |
| fighter_obj_make | FFB03E50 | 1248 | 0 | 0 | 527 |
| char_palette_obj | FFB02670 | 1290 | 0 | 0 | 1153 |
| obj_a0_shadow_on | FF9AF9D0 | 1248 | 0 | 0 | 18 |
| p1_fighter_obj | FFB022E0 | 624 | 0 | 0 | 649 |
| p2_fighter_obj | FFB02490 | 624 | 0 | 0 | 654 |
| both_shadows_on | FF9AF910 | 624 | 0 | 0 | 53 |
| p1_fighter_create | FFB01AF0 | 624 | 0 | 0 | 1868 |
| picker_stance_create | FFA6B650 | 2028 | 0 | 0 | 1852 |
| process_die_jmp | FFAB60D0 | 1116 | 0 | 0 | 98 |
| rets_only | FFAB5F10 | 17605 | 0 | 0 | 7 |
| z_set_51_a8 | FFAB5440 | 14 | 0 | 0 | 12 |
| endurance_title_ret | FFB00F80 | 624 | 0 | 0 | 7 |
| action_604 | FFAB5F20 | 192 | 0 | 0 | 12 |
| stryker_victory | FFB5F550 | 34 | 0 | 0 | 300 |
| stryker_victory_played | FFB5F620 | 34 | 0 | 0 | 98 |
| stryker_victory_slept | FFB5F680 | 102 | 0 | 0 | 122 |
| stryker_victory_next | FFB5F750 | 102 | 0 | 0 | 338 |
| stryker_victory_done | FFB5F810 | 10 | 0 | 0 | 87 |
| victory_idle | FFB5FE30 | 794 | 0 | 0 | 81 |

## floor

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| floor_draw | FF800000 | 682341 | 0 | 0 | 2206 |
| floor_rows | FF800160 | 682341 | 0 | 0 | 2152 |
| floor_hook_std | FF9622E0 | 682341 | 0 | 0 | 2165 |

## fx

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| blood_drop_fall | FFB12490 | 6120 | 0 | 0 | 62 |
| blood_drop_slept | FFB12590 | 329578 | 0 | 0 | 127 |
| human_angled_jump_chk | FF822ED0 | 7313 | 0 | 0 | 42 |
| blood_hit | FFB10E10 | 439 | 0 | 0 | 704 |
| blood_high_kick | FFB11040 | 974 | 0 | 0 | 1278 |
| blood_spray_drop | FFB112B0 | 4774 | 0 | 0 | 1460 |
| blood_spray_done | FFB11560 | 4642 | 0 | 0 | 340 |
| blood_high_punch | FFB11580 | 22 | 0 | 0 | 2147 |
| blood_high_punch_done | FFB119F0 | 22 | 0 | 0 | 319 |
| blood_drops | FFB11E30 | 201 | 0 | 0 | 796 |
| blood_drop_spawn | FFB11E90 | 4986 | 0 | 0 | 194 |
| blood_drop_spawn_flip | FFB11F10 | 201 | 0 | 0 | 192 |
| blood_drop_proc | FFB120F0 | 4986 | 0 | 0 | 1203 |
| blood_drop_proc_flip | FFB12160 | 201 | 0 | 0 | 1561 |
| blood_drop_init | FFB122F0 | 5187 | 0 | 0 | 926 |
| blood_drop_create | FFB126B0 | 5343 | 0 | 0 | 576 |
| blood_drop_create2 | FFB126F0 | 6640 | 0 | 0 | 410 |
| blood_drop_landed | FFB12DD0 | 4947 | 0 | 0 | 476 |
| blood_drop_splashed | FFB12EF0 | 4899 | 0 | 0 | 98 |
| blood_obj_done | FFB12F70 | 11519 | 0 | 0 | 325 |
| copy_pos_nudge | FFB12FE0 | 1866 | 0 | 0 | 55 |
| blood_6A_drop | FFB0E430 | 147 | 0 | 0 | 1942 |
| blood_6A_dropped | FFB0E700 | 147 | 0 | 0 | 397 |
| blood_6A_spurt | FFB0E720 | 147 | 0 | 0 | 1705 |
| blood_fall_call | FFB13070 | 933 | 0 | 0 | 70 |
| blood_fell | FFB130E0 | 933 | 0 | 0 | 174 |
| blood_fell_played | FFB131E0 | 933 | 0 | 0 | 118 |
| blood_wait_12 | FFB12F20 | 5832 | 0 | 0 | 95 |
| jade_boomerang_trail | FFAA2F00 | 461 | 0 | 0 | 60 |
| blood_spray_drip | FFB0FCB0 | 618 | 0 | 0 | 2019 |
| blood_spray_drip_go | FFB0FD40 | 786 | 0 | 0 | 1460 |
| blood_41 | FFB0F8D0 | 14 | 0 | 0 | 274 |
| blood_41_next | FFB0FA30 | 168 | 0 | 0 | 258 |
| jade_df_lk_fx | FFB46480 | 28 | 0 | 0 | 850 |
| jade_df_lk_fx_next | FFB465C0 | 164 | 0 | 0 | 734 |
| jade_boomerang_ghost | FFAA3000 | 222 | 0 | 0 | 1145 |
| jade_boomerang_ghost_done | FFAA31E0 | 222 | 0 | 0 | 382 |
| blood_fatality_drop | FFB107C0 | 62 | 0 | 0 | 1335 |
| blood_obj_anim | FFB10830 | 134 | 0 | 0 | 660 |
| blood_obj_anim_done | FFB10910 | 118 | 0 | 0 | 493 |
| blood_fatality | FFB10520 | 62 | 0 | 0 | 3716 |
| blood_6A | FFB0E290 | 21 | 0 | 0 | 271 |
| blood_6A_next | FFB0E3F0 | 147 | 0 | 0 | 250 |

## hit

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_top_y | FF9BD210 | 34518 | 0 | 0 | 81 |
| obj_bottom_y | FF9BD380 | 26143 | 0 | 0 | 84 |
| obj_left_x | FF9BD500 | 33085 | 0 | 0 | 84 |
| obj_right_x | FF9BD670 | 27515 | 0 | 0 | 92 |
| attack_desc | FFAF23D0 | 33093 | 0 | 0 | 24 |
| hit_motaro_check | FFB009A0 | 25307 | 0 | 0 | 27 |
| opp_blocks | FF9B10B0 | 5127 | 0 | 0 | 98 |
| bl_held | FF823120 | 455619 | 0 | 0 | 27 |
| attack_check | FFAFF400 | 24468 | 0 | 0 | 712 |
| attack_hit | FFAFF950 | 4925 | 0 | 0 | 688 |
| damage_player | FFB000B0 | 4967 | 0 | 0 | 70 |
| damage_player_hooked | FFB00290 | 4818 | 0 | 0 | 31 |
| damage_char_hook | FFB003E0 | 4818 | 0 | 0 | 15 |
| damage_3_4 | FFB007A0 | not called | | | |
| opp_hit_damage_add | FF9AF330 | 4747 | 0 | 0 | 44 |
| opp_handler_p | FF8267E0 | 5102 | 0 | 0 | 66 |
| opp_proc_restart | FFAFFD30 | 4750 | 0 | 0 | 291 |
| opp_process_set_entry | FF9B8D60 | 5045 | 0 | 0 | 47 |
| side_health | FF9B4FE0 | 1148 | 0 | 0 | 21 |
| opp_hit_count_inc | FF9AF4C0 | not called | | | |
| damage_obj | FF9B2B50 | 108 | 0 | 0 | 86 |
| opp_hit_count_dec | FF9AF410 | 6 | 0 | 0 | 40 |
| hit_count_dec | FF9AF3D0 | 1475 | 0 | 0 | 43 |

## hud

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| hud_pos_init | FF9A3250 | 1475624 | 0 | 0 | 33 |
| hud_bars_blink_proc | FF815270 | 632 | 0 | 0 | 87 |
| hud_bars_blink_off | FF815470 | 34111 | 0 | 0 | 66 |
| hud_bars_blink_on | FF815560 | 33783 | 0 | 0 | 83 |
| winner_hud_wait | FF99F820 | 280 | 0 | 0 | 95 |
| winner_hud_slept | FF99F8B0 | 30492 | 0 | 0 | 124 |
| combo_digit | FFB47730 | 438 | 0 | 0 | 1035 |
| combo_slide | FFB47860 | 292 | 0 | 0 | 88 |
| combo_slide_frame | FFB478D0 | 6120 | 0 | 0 | 108 |
| combo_slide_stop | FFB479E0 | 290 | 0 | 0 | 103 |
| combo_slide_out | FFB47AA0 | 272 | 0 | 0 | 101 |
| combo_slide_done | FFB47B80 | 268 | 0 | 0 | 581 |
| river_layers_proc | FF953A80 | 53 | 0 | 0 | 5467 |
| river_layers_slept | FF953D90 | 420 | 0 | 0 | 5494 |
| hud_setup | FF99F9C0 | 3009 | 0 | 0 | 894 |
| hud_name_width | FF9A3000 | 6018 | 0 | 0 | 17 |
| hud_idle_side | FF9A2560 | 2388 | 0 | 0 | 18646 |
| hud_idle_image | FF9A2B80 | 4019 | 0 | 0 | 10859 |
| hud_idle_regs | FF9A2C30 | 4776 | 0 | 0 | 26 |
| hud_idle_store | FF9A2AE0 | 4776 | 0 | 0 | 20 |
| credits_short_start | FFB986F0 | 4523 | 0 | 0 | 11216 |
| combo_display | FFB46C70 | 146 | 0 | 0 | 659 |
| combo_display_slept | FFB46E60 | 146 | 0 | 0 | 2616 |
| combo_damage_display | FFB46F20 | 146 | 0 | 0 | 2532 |
| match_wins_digit_at | FF9A0FA0 | 1598 | 0 | 0 | 46 |
| wins_icons_show | FF9A22C0 | 925 | 0 | 0 | 98 |
| bars_reset | FF9A3090 | 624 | 0 | 0 | 61 |
| hud_hide | FF9B2E10 | 1133 | 0 | 0 | 11 |
| match_wins_digits | FF9A0D10 | 799 | 0 | 0 | 206 |
| match_wins_show | FF9A0990 | 674 | 0 | 0 | 253 |
| hud_show | FF9B2DF0 | 624 | 0 | 0 | 13 |
| hud_on_set | FF9B2E20 | 1757 | 0 | 0 | 10 |

## human

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| human_stand | FF81F920 | 8385 | 0 | 0 | 359 |
| human_stand_loop | FF81FA80 | 452601 | 0 | 0 | 167 |
| human_stand_frame | FF81FC00 | 448343 | 0 | 0 | 301 |
| proc_stack_reset | FF9B2200 | 29042 | 0 | 0 | 10 |
| obj_height | FF9AFAA0 | 8655 | 0 | 0 | 101 |
| round_end_jump | FF826620 | 615892 | 0 | 0 | 14 |
| is_shang | FF9B5760 | 457502 | 0 | 0 | 17 |
| morph_timeout | FF9B55F0 | 457220 | 0 | 0 | 31 |
| human_walk_left | FF8210B0 | 1061 | 0 | 0 | 264 |
| human_walk_right | FF821160 | 1503 | 0 | 0 | 263 |
| human_walk_frame | FF821470 | 7313 | 0 | 0 | 365 |
| human_turn_if_needed | FF821670 | 7313 | 0 | 0 | 65 |
| walk_back_params | FFB03610 | 3034 | 0 | 0 | 58 |
| walk_fwd_params | FFB03690 | 4913 | 0 | 0 | 55 |
| walk_params_get | FFB03750 | 7947 | 0 | 0 | 33 |
| human_crouch | FF820000 | 1070 | 0 | 0 | 443 |
| crouch_hold | FF820090 | 1019 | 0 | 0 | 125 |
| crouch_wait | FF8200E0 | 1095 | 0 | 0 | 91 |
| crouch_frame | FF820170 | 1091 | 0 | 0 | 471 |
| crouch_turned | FF820220 | 4 | 0 | 0 | 133 |
| crouch_release | FF8202E0 | 1004 | 0 | 0 | 337 |
| crouch_begin | FF8204B0 | 1152 | 0 | 0 | 399 |
| char_anim5_play | FFACA450 | 8 | 0 | 0 | 295 |
| back_to_neutral | FF825A10 | 4632 | 0 | 0 | 697 |
| fighter_neutral | FF9CD3D0 | 12902 | 0 | 0 | 506 |
| attack_check_mark | FF8246F0 | 1164 | 0 | 0 | 689 |
| wait_new_press | FF825FC0 | 1144 | 0 | 0 | 86 |
| wait_new_press_frame | FF826010 | 1140 | 0 | 0 | 746 |
| human_crouch_lk | FF820E10 | not called | | | |
| crouch_lk_done | FF820E80 | not called | | | |
| crouch_lk_slept | FF820F60 | not called | | | |
| crouch_lk_recovered | FF820FE0 | not called | | | |
| anim_play_action0 | FFAC9D90 | 8 | 0 | 0 | 223 |
| anim_play_action_combo | FFAC9DA0 | 1417 | 0 | 0 | 201 |
| anim_play_action_combo_end | FFAC9E10 | 1376 | 0 | 0 | 172 |
| human_jump_up | FF81FD70 | 77 | 0 | 0 | 222 |
| randper_stick_wait | FF822CD0 | 77 | 0 | 0 | 122 |
| randper_stick_slept | FF822E20 | 225 | 0 | 0 | 86 |
| human_jump_up_go | FF81FE30 | 75 | 0 | 0 | 272 |
| jump_up_begin | FFACC540 | 77 | 0 | 0 | 204 |
| land_begin | FFACC720 | 116 | 0 | 0 | 103 |
| land_after_sound | FFACC7B0 | 116 | 0 | 0 | 472 |
| land_slept | FFACC930 | 108 | 0 | 0 | 236 |
| land_done | FFACC9C0 | 108 | 0 | 0 | 9 |
| land_handler_q | FFACCD40 | 1487 | 0 | 0 | 197 |
| throw_escape_chance | FF825A40 | 9 | 0 | 0 | 129 |
| throw_escaped | FF825CB0 | not called | | | |
| human_uppercut | FF820770 | 2 | 0 | 0 | 619 |
| human_uppercut_done | FF820800 | not called | | | |

## image

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| image_blit_regs_b | FF8079C0 | 24290 | 0 | 0 | 26 |
| image_blit_regs | FF807A30 | 731010 | 0 | 0 | 24 |
| obj_set_image_keep | FF807AD0 | 7309 | 0 | 0 | 136 |
| obj_set_image | FF807AF0 | 617439 | 0 | 0 | 274 |
| obj_redraw_parts | FF807F00 | 2385 | 0 | 0 | 283 |
| image_clip_setup | FF807F70 | 1326403 | 0 | 0 | 48 |

## input

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| stick_held_masked | FF823040 | 7307 | 0 | 0 | 35 |
| stick_held | FF8230A0 | 730207 | 0 | 0 | 19 |
| stick_up_held | FF826C60 | 570 | 0 | 0 | 39 |
| stick_left_held | FF826C90 | 570 | 0 | 0 | 37 |
| stick_toward_held | FF826CC0 | not called | | | |
| stick_back_held | FF826D50 | 2333 | 0 | 0 | 66 |
| stick_right_held | FF826DB0 | 1199 | 0 | 0 | 34 |
| down_held | FF826E50 | 25455 | 0 | 0 | 32 |
| crouch_time_inc | FF8203C0 | 1083 | 0 | 0 | 16 |
| stand_up | FF820420 | 1004 | 0 | 0 | 237 |
| run_meter_empty | FF821E00 | 51 | 0 | 0 | 42 |
| run_meter_use | FF821EC0 | 740 | 0 | 0 | 50 |
| run_meter_ptrs | FF821FA0 | 791 | 0 | 0 | 21 |
| press_last | FF826140 | 1417 | 0 | 0 | 44 |
| press_hist_of_a8 | FF9D88A0 | 2985 | 0 | 0 | 22 |
| stick_hist_of_a8 | FF9D8960 | 7213 | 0 | 0 | 22 |
| hist_prev | FF9D8820 | 16049 | 0 | 0 | 15 |
| draw_in_front | FF826A80 | 7408 | 0 | 0 | 22 |
| draw_behind | FF826B30 | 476 | 0 | 0 | 22 |
| a2_flags_set_8 | FF826BE0 | 4884 | 0 | 0 | 18 |
| run_button_ok | FF8219C0 | 6535 | 0 | 0 | 28 |
| edge_distances | FF9B0D20 | 170384 | 0 | 0 | 30 |
| opp_wall_dists | FF9B0D50 | not called | | | |
| char_word | FF9B3F50 | 22448 | 0 | 0 | 17 |
| fighter_stance | FFB03210 | 20388 | 0 | 0 | 124 |

## jump

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fighter_jump0 | FF9B41E0 | 1352 | 0 | 0 | 223 |
| fighter_jump | FF9B41F0 | 2927 | 0 | 0 | 224 |
| fighter_air_wait | FF9B44F0 | 88273 | 0 | 0 | 84 |
| fighter_air_frame | FF9B4540 | 88119 | 0 | 0 | 61 |
| fighter_air_after_routine | FF9B4590 | 32915 | 0 | 0 | 158 |
| fighter_air_after_tick | FF9B45E0 | 87027 | 0 | 0 | 97 |

## layers

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| layers_left_1 | FF949A70 | 657 | 0 | 0 | 117 |
| layers_right_1 | FF949B00 | 278 | 0 | 0 | 106 |
| layers_left_2 | FF949C20 | 297 | 0 | 0 | 104 |
| layers_right_2 | FF949C90 | 143 | 0 | 0 | 95 |
| layers_left_2_5 | FF949D00 | 3013 | 0 | 0 | 135 |
| layers_right_2_5 | FF949D90 | 2389 | 0 | 0 | 124 |
| layers_left_3 | FF949FD0 | 6567 | 0 | 0 | 135 |
| layers_right_3 | FF94A060 | 1930 | 0 | 0 | 124 |
| layers_left_8 | FF94A2A0 | 171 | 0 | 0 | 117 |
| layers_right_8 | FF94A330 | 158 | 0 | 0 | 106 |
| layers_left_4 | FF94A450 | 18297 | 0 | 0 | 117 |
| layers_right_4 | FF94A4E0 | 8387 | 0 | 0 | 106 |
| layers_left_6 | FF94A600 | 261 | 0 | 0 | 135 |
| layers_right_6 | FF94A690 | 148 | 0 | 0 | 124 |
| layers_left_7 | FF94A8D0 | 5 | 0 | 0 | 187 |
| layers_right_7 | FF94A960 | 28 | 0 | 0 | 151 |
| layers_left_10 | FF94AD50 | 46 | 0 | 0 | 135 |
| layers_right_10 | FF94ADE0 | 211 | 0 | 0 | 124 |
| layers_neg | FF94B020 | 29314 | 0 | 0 | 57 |
| layers_set | FF94B0B0 | 42986 | 0 | 0 | 48 |

## menu

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| mode_select | FFA614D0 | 377 | 0 | 0 | 28 |
| mode_slide | FFA63610 | 6016 | 0 | 0 | 217 |
| mode_credits_watch | FFA63A90 | 1378 | 0 | 0 | 205 |
| mode_credits_tick | FFA63B20 | 23169 | 0 | 0 | 216 |
| mode_credits_redraw | FFA63B70 | 1001 | 0 | 0 | 1107 |
| mode_credits_again | FFA63C40 | 1001 | 0 | 0 | 202 |
| picker_slot_of | FFA69D60 | 3054 | 0 | 0 | 52 |
| mode_set_palette | FFA634F0 | 377 | 0 | 0 | 4069 |
| team_slot_taken | FFA6E8E0 | 1527 | 0 | 0 | 123 |
| picker_fighter_swap | FFA6FCD0 | 1527 | 0 | 0 | 534 |
| team_slot_join | FFA69A70 | 1002 | 0 | 0 | 109 |
| pick_announce | FFA6E670 | 501 | 0 | 0 | 86 |
| pick_announce_wait | FFA6E6C0 | 501 | 0 | 0 | 242 |
| pick_announce_slept | FFA6E7F0 | not called | | | |
| pick_announce_done | FFA6E8B0 | 501 | 0 | 0 | 82 |
| mode_pick_normal | FFA672A0 | 376 | 0 | 0 | 21 |
| portrait_setup | FFA68CF0 | 8272 | 0 | 0 | 110 |
| picker_start_teams | FFA69240 | 501 | 0 | 0 | 255 |
| text_to_list | FFA63EC0 | 377 | 0 | 0 | 1032 |
| text_to_list_done | FFA63FC0 | 1885 | 0 | 0 | 29 |
| mode_boxes_create | FF9AE380 | 377 | 0 | 0 | 2114 |
| picker_fighter_proc | FFA6AFD0 | 2028 | 0 | 0 | 1915 |
| picker_fighter_tick | FFA6B370 | 217566 | 0 | 0 | 121 |
| mode_text_list | FFA63DB0 | 1508 | 0 | 0 | 1379 |
| mode_text_list_done | FFA63EB0 | 1508 | 0 | 0 | 31 |
| mode_pick_shake | FFA63740 | 376 | 0 | 0 | 325 |
| picker_start | FFA69170 | 501 | 0 | 0 | 282 |

## misc

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_image_keep_pos | FF953E00 | 6227 | 0 | 0 | 332 |
| nearest_edge | FFB28F30 | 164557 | 0 | 0 | 44 |
| opp_action_stub | FFB3A0F0 | 342359 | 0 | 0 | 20 |
| anim_last_frame | FF9BA150 | 29555 | 0 | 0 | 22 |
| obj_kill_class | FF9B71E0 | 3837 | 0 | 0 | 532 |
| obj_kill_class_loop | FF9B7330 | 104707 | 0 | 0 | 180 |
| hit_count_inc | FFAEEC70 | 4886 | 0 | 0 | 16 |
| hit_history | FFAEF350 | 5541 | 0 | 0 | 27 |
| shake_proc | FFB54020 | 18395 | 0 | 0 | 95 |
| shake_slept | FFB540E0 | 18279 | 0 | 0 | 96 |
| die_jmp | FFB54100 | 12471 | 0 | 0 | 82 |
| health_fill_step | FFB47F10 | 50720 | 0 | 0 | 27 |
| special_scan_next | FF9CCEA0 | 9397 | 0 | 0 | 119 |
| special_move_scan | FF9CCEC0 | 15346 | 0 | 0 | 195 |
| special_scan_checked | FF9CCFB0 | 1619 | 0 | 0 | 76 |
| tower_proj_x_add | FFA87020 | 493542 | 0 | 0 | 52 |
| cmos_page_40 | FFB98300 | 46265 | 0 | 0 | 33 |
| back_to_edge | FFB29AC0 | 4811 | 0 | 0 | 66 |
| room_behind | FFB29000 | 5028 | 0 | 0 | 51 |
| edge_distances_stub | FFB3A030 | 5252 | 0 | 0 | 33 |
| move_begin | FF9D92A0 | 6085 | 0 | 0 | 258 |
| move_begin_face | FF9D9300 | 6127 | 0 | 0 | 170 |
| puff_obj | FFB4EC70 | 8473 | 0 | 0 | 451 |
| puff_random | FFB46AE0 | 1328 | 0 | 0 | 1247 |
| obj_offscreen | FFAB5860 | 9777 | 0 | 0 | 83 |
| anim_step_sleep | FFAF0EF0 | 677 | 0 | 0 | 245 |
| anim_step_slept | FFAF0F60 | 666 | 0 | 0 | 9 |
| zero_longs_list | FF9B82C0 | 5506 | 0 | 0 | 245 |
| zero_words_list | FF9B8260 | 5506 | 0 | 0 | 80 |
| air_cb_jump_angled | FF822610 | 33124 | 0 | 0 | 29 |
| air_cb_called | FF822690 | 19106 | 0 | 0 | 9 |
| angled_jump_sound | FF8227E0 | not called | | | |
| side_word | FF9B8320 | 1552 | 0 | 0 | 17 |
| anim_step_both | FF9BC5F0 | 778 | 0 | 0 | 120 |
| anim_skip_segments | FF9BA0C0 | 6851 | 0 | 0 | 33 |
| char_jump_nz | FF9B3ED0 | 6122 | 0 | 0 | 27 |
| process_replace | FF9B6C10 | 3109 | 0 | 0 | 216 |
| hit_repeats_one | FFB39E20 | 3942 | 0 | 0 | 13 |
| opp_hit_react | FFB294C0 | 10890 | 0 | 0 | 35 |
| dark_flash | FF9A98C0 | 4840 | 0 | 0 | 21 |
| credits_get | FFB97B20 | 34235 | 0 | 0 | 123 |
| cpu_reset | FFB28BC0 | 6522 | 0 | 0 | 174 |
| finish_him_wait | FF812C80 | 2918 | 0 | 0 | 87 |
| finish_him_slept | FF812CD0 | 2910 | 0 | 0 | 99 |
| call_as_opponent | FF9B9050 | 328 | 0 | 0 | 115 |
| call_as_opponent_back | FF9B90C0 | 328 | 0 | 0 | 20 |
| pop_a8_a13 | FF9B9530 | 1097 | 0 | 0 | 18 |
| lk_press_age_opp | FFB39690 | 2 | 0 | 0 | 40 |
| cpu_opp_kano_charge | FFB39430 | 3803 | 0 | 0 | 23 |
| close_hp_buttons | FF9F7B10 | 303 | 0 | 0 | 55 |
| close_hp_cond_back | FF9F7EB0 | not called | | | |
| react_common | FFAEE630 | 4884 | 0 | 0 | 336 |
| react_hist_shift | FFAEE9F0 | 4884 | 0 | 0 | 92 |
| jade_df_lk_puff | FFB46600 | 1328 | 0 | 0 | 1493 |
| jade_puff_done | FFB466D0 | 1248 | 0 | 0 | 666 |
| cpu_hold_range_test | FFB21FF0 | 133014 | 0 | 0 | 101 |
| cpu_chance | FFB26F00 | 2620 | 0 | 0 | 112 |
| chance_jump_inline | FFB271D0 | 1729 | 0 | 0 | 804 |
| cpu_maybe_pause | FFB25720 | 3651 | 0 | 8 | 4173 |
| cpu_vs_air | FFB225F0 | 6612 | 0 | 0 | 51 |
| count_if_1 | FF812330 | 16288 | 0 | 0 | 12 |
| back_to_wall | FF9B1B00 | 536 | 0 | 0 | 79 |
| corner_pushback | FFAE9F70 | 136 | 0 | 0 | 92 |
| block_pushback | FFAF0610 | 84 | 0 | 0 | 127 |
| hit_repeats | FFB39CD0 | 657 | 0 | 0 | 147 |
| danger_step | FFB54E90 | 1358 | 0 | 0 | 95 |
| danger_slept | FFB54F30 | 1274 | 0 | 0 | 9 |
| hit_count_clear | FF9AF220 | 156 | 0 | 0 | 20 |
| thud_sound | FFB58340 | 1852 | 0 | 0 | 133 |
| swing_sound_big | FFB584A0 | 1260 | 0 | 0 | 133 |
| obj_kill_id | FF9B6B70 | 3837 | 0 | 0 | 537 |
| process_find_id | FF9B6D80 | 101919 | 0 | 0 | 77 |
| process_kill_transient | FF9B6570 | 4898 | 0 | 0 | 137 |
| switch_inline | FF9AE220 | 3428 | 0 | 0 | 59 |
| react_knock_proc_2 | FFAEB280 | 68 | 0 | 0 | 131 |
| danger_proc | FFB54A60 | 115 | 0 | 0 | 1728 |
| danger_stepped_1 | FFB54D80 | 655 | 0 | 0 | 105 |
| danger_stepped_2 | FFB54E10 | 619 | 0 | 0 | 107 |
| move_begin_jmp | FFAC9F10 | 1565 | 0 | 0 | 257 |
| move_begin_flip | FFAA8260 | not called | | | |
| proc_stack_reset_jmp | FFB3A0C0 | 1189 | 0 | 0 | 13 |
| finisher_input_go | FF9D8350 | not called | | | |
| finisher_input_air | FF9D84C0 | 1141 | 0 | 0 | 189 |
| finisher_input_flags | FF9D8550 | 1116 | 0 | 0 | 154 |
| finisher_input_health | FF9D85D0 | 976 | 0 | 0 | 162 |
| lookup_inline | FF9AE2B0 | 376 | 0 | 0 | 21 |
| char_anim_alt_stub2 | FFAB6040 | 598 | 0 | 0 | 30 |
| char_sound_stub | FFAB6070 | 966 | 0 | 0 | 87 |
| char_word_stub | FFB3A150 | 91 | 0 | 0 | 20 |
| credits_get_checked | FFB97B00 | 4137 | 0 | 0 | 581 |
| credits_set | FFB99060 | 501 | 0 | 0 | 504 |
| coin_meter_find | FFB92930 | 1002 | 0 | 0 | 124 |
| cmos_stat_inc_a0 | FFB97000 | 1002 | 0 | 0 | 1647 |
| process_create_same | FFB82090 | 377 | 0 | 0 | 112 |
| move_begin_action | FF9D9280 | 1047 | 0 | 0 | 256 |
| move_begin_air | FF9D9240 | 42 | 0 | 0 | 240 |
| char_anim_alt_jmp | FFA613A0 | 190 | 0 | 0 | 30 |
| char_anim_jmp | FFA61370 | 87 | 0 | 0 | 28 |
| cmos_count_every | FF9AF580 | 44 | 0 | 0 | 2320 |
| opp_set_on_ground | FF9B90D0 | 44 | 0 | 0 | 56 |
| credits_room | FFB97780 | 1002 | 0 | 0 | 8065 |
| coin_stat_inc | FFB96F80 | 1002 | 0 | 0 | 1671 |
| select_mode_spawn | FFB95600 | 377 | 0 | 0 | 128 |

## moves

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| input_hist_push | FF81C5B0 | 16641 | 0 | 0 | 26 |
| held_buttons_of_a8 | FF9D7060 | 11841 | 0 | 0 | 25 |
| move_buttons_ok | FF9D6FA0 | 11308 | 0 | 0 | 46 |
| match_input_seq | FF9CD0B0 | 11308 | 0 | 0 | 111 |
| move_dispatch_1 | FFABF7E0 | 1741 | 0 | 0 | 411 |
| move_1_0 | FF9D7490 | 15 | 0 | 0 | 13 |
| move_dispatch_1_jmp | FF9D74A0 | 1691 | 0 | 0 | 434 |
| do_move_lk | FF9D72D0 | 952 | 0 | 0 | 415 |
| do_move_sweep | FF9D72B0 | 442 | 0 | 0 | 912 |
| do_move_uppercut | FF9D7230 | 52 | 0 | 0 | 429 |

## normals

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| move_lk | FFAC3FE0 | 952 | 0 | 0 | 399 |
| move_hk | FFAC4230 | 56 | 0 | 0 | 404 |
| move_kick_done | FFAC4180 | 985 | 0 | 0 | 87 |
| move_kick_end | FFAC41E0 | 978 | 0 | 0 | 207 |
| move_sweep | FFAC32E0 | 442 | 0 | 0 | 897 |
| move_sweep_done | FFAC3450 | 431 | 0 | 0 | 88 |
| move_sweep_slept | FFAC34C0 | 427 | 0 | 0 | 207 |
| move_roundhouse | FFAC2EA0 | not called | | | |
| move_roundhouse_done | FFAC30B0 | not called | | | |
| move_roundhouse_end | FFAC3110 | not called | | | |
| move_crouch_lp | FFAC3510 | 2 | 0 | 0 | 209 |
| move_crouch_lp_done | FFAC36A0 | 2 | 0 | 0 | 380 |
| move_crouch_hk | FFAC36D0 | not called | | | |
| move_crouch_lk | FFAC3850 | not called | | | |
| move_uppercut | FFAC39A0 | 52 | 0 | 0 | 414 |
| move_uppercut_2 | FFAC3A80 | 52 | 0 | 0 | 197 |
| move_uppercut_3 | FFAC3B00 | 52 | 0 | 0 | 562 |
| move_uppercut_done | FFAC3BF0 | 52 | 0 | 0 | 91 |
| move_uppercut_wait | FFAC3D20 | 32 | 0 | 0 | 238 |
| move_uppercut_tick | FFAC3DB0 | 154 | 0 | 0 | 164 |
| move_uppercut_end | FFAC3F80 | 32 | 0 | 0 | 174 |
| block_sweep | FFAF0850 | not called | | | |
| block_rock | FFAF0920 | 112 | 0 | 0 | 444 |
| block_react_end | FFAF09B0 | 121 | 0 | 0 | 279 |
| hit_anim_low_pick | FFAF0B20 | 112 | 0 | 0 | 158 |
| hit_anim_low_test | FFAF0CD0 | 112 | 0 | 0 | 136 |
| opp_height | FF9B8FC0 | 320 | 0 | 0 | 63 |
| block_begin | FFACA170 | 523 | 0 | 0 | 344 |
| crouch_block_begin | FF8205A0 | 18 | 0 | 0 | 366 |
| block_kombo_a | FFAEFEB0 | 3 | 0 | 0 | 1169 |
| block_kombo_b | FFAEFD70 | 33 | 0 | 0 | 827 |
| block_kick | FFAEFB20 | 32 | 0 | 0 | 137 |
| block_jump_attack | FFAEFB90 | 16 | 0 | 0 | 137 |
| block_react_04 | FFAEFBC0 | 16 | 0 | 0 | 1431 |
| block_react_pushed | FFAEFBD0 | 48 | 0 | 0 | 1496 |

## obj

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_stop | FF96B150 | 49836 | 0 | 0 | 35 |
| fighter_stop | FF822B40 | 42542 | 0 | 0 | 63 |
| set_xvel_want | FF822BA0 | 56684 | 0 | 0 | 19 |
| set_xvel_back | FF9B4700 | 5438 | 0 | 0 | 51 |
| set_xvel_toward | FF9B47A0 | 256 | 0 | 0 | 52 |
| obj_set_xy | FF9B2560 | 11200 | 0 | 0 | 17 |
| x_distance | FF825EC0 | 522121 | 0 | 0 | 26 |
| x_distance | FFB3A180 | 522121 | 0 | 0 | 26 |
| x_distance | FFB20B90 | 522121 | 0 | 0 | 26 |
| y_distance | FF825F30 | not called | | | |
| opp_action | FF9AFA50 | 352116 | 0 | 0 | 17 |
| set_on_ground | FF9BD1D0 | 9161 | 0 | 0 | 12 |
| char_long | FF9B3E60 | 19996 | 0 | 0 | 18 |
| z_set_51 | FF9B9860 | 219 | 0 | 0 | 14 |
| z_set_4e | FF9B9890 | 6 | 0 | 0 | 12 |
| obj_nudge | FF9BCBA0 | 25375 | 0 | 0 | 42 |
| opp_nudge | FF9B8EA0 | 5 | 0 | 0 | 67 |
| opp_nudge_x | FF9B8E50 | not called | | | |
| opp_stop | FF9B8DB0 | 326 | 0 | 0 | 88 |
| opp_is_right | FF9B4120 | 692488 | 0 | 0 | 25 |
| fighter_grounded | FF9B1510 | 18713 | 0 | 0 | 27 |
| opp_grounded | FF9B1400 | 12672 | 0 | 0 | 34 |
| opp_is_human | FF9B1550 | 5153 | 0 | 0 | 20 |
| proc_flag0 | FF9B15F0 | 38992 | 0 | 0 | 15 |
| facing_opponent | FF9B1650 | 649308 | 0 | 0 | 51 |
| opp_is_boss | FFB291E0 | 992 | 0 | 0 | 29 |
| eq_either | FF9B2330 | 4778 | 0 | 0 | 10 |
| height_above_floor | FF9B4840 | 1535 | 0 | 0 | 18 |
| height_above_ground | FF9B48B0 | 1144 | 0 | 0 | 20 |
| frames_since_press | FF9B83A0 | 26259 | 0 | 0 | 23 |
| stamp_frame | FF9B84A0 | 335 | 0 | 0 | 22 |
| anim_skip_segment | FF9B9FC0 | 87527 | 0 | 0 | 19 |
| char_anim | FFB02AD0 | 53791 | 0 | 0 | 25 |
| char_anim_alt | FFB02A90 | 1978 | 0 | 0 | 27 |
| char_anim_skip | FF9B9F90 | 2365 | 0 | 0 | 55 |
| char_anim_alt_skip | FF9B9F50 | 186 | 0 | 0 | 68 |
| set_handler_p | FF826890 | 16681 | 0 | 0 | 33 |
| set_handler_q | FF8268D0 | 9872 | 0 | 0 | 31 |
| set_side_handler | FF826900 | 29829 | 0 | 0 | 28 |
| push_off_500 | FFA27460 | not called | | | |
| frame_task_on | FF9B26A0 | 2760 | 0 | 0 | 11 |
| flags_set_half_damage | FF9AFF10 | 1042 | 0 | 0 | 21 |
| flags_set_quarter_damage | FF9AFF80 | not called | | | |
| flags_set_free_x | FF9AFFF0 | 142 | 0 | 0 | 21 |
| flags_clr_free_x | FF9B0060 | 5 | 0 | 0 | 21 |
| flags_clr_200 | FF9B00D0 | 5379 | 0 | 0 | 20 |
| flags_set_200 | FF9B0130 | 20082 | 0 | 0 | 20 |
| flags_set_4 | FF9B0190 | 6595 | 0 | 0 | 20 |
| flags_set_shadow | FF9B01F0 | 289 | 0 | 0 | 20 |
| flags_clr_shadow | FF9B0250 | 467 | 0 | 0 | 20 |
| flags_set_1 | FF9B04F0 | 35541 | 0 | 0 | 20 |
| flags_clr_20 | FF9B05D0 | 500 | 0 | 0 | 20 |
| flags_clr_unhittable | FF9B0710 | 14 | 0 | 0 | 20 |
| flags_set_unhittable | FF9B0770 | 6 | 0 | 0 | 20 |
| flags_set_cam_ground | FF9B07D0 | 10 | 0 | 0 | 20 |
| obj_flip_x | FF9BC6F0 | 6591 | 0 | 0 | 99 |
| face_opponent | FF9B3FB0 | 21907 | 0 | 0 | 51 |
| obj_palette_release | FF968570 | 64556 | 0 | 0 | 98 |
| obj_delete | FF9B6FF0 | 25357 | 0 | 0 | 190 |
| obj_delete_list1 | FF9B7050 | 502 | 0 | 0 | 261 |
| delete_attached_obj | FF9B5FB0 | 30952 | 0 | 0 | 14 |
| opp_grounded_jmp | FFB29490 | 391 | 0 | 0 | 36 |
| opp_anim_step | FF9BC430 | 14 | 0 | 0 | 226 |
| char_anim_alt_play | FF9BB1A0 | 255 | 0 | 0 | 260 |
| frame_task_off | FF9B2680 | 2504 | 0 | 0 | 13 |
| frame_task_set | FF9B26B0 | 5264 | 0 | 0 | 10 |
| char_jump | FF9B3F20 | 861 | 0 | 0 | 23 |

## objfx

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_step_b | FF9BC0F0 | 610130 | 0 | 0 | 302 |
| anim_play_b | FF9BBDE0 | 79289 | 0 | 0 | 357 |
| anim_play_b_slept | FF9BBE60 | 426635 | 0 | 0 | 404 |
| anim_play_b_done | FF9BBEE0 | 77064 | 0 | 0 | 9 |
| obj_align_to | FF9B5290 | 20421 | 0 | 0 | 81 |
| align_nudge | FFB10930 | 10095 | 0 | 0 | 139 |
| set_xvel_forward | FFAB5390 | 12828 | 0 | 0 | 32 |
| obj_set_palette | FF9B7690 | 29344 | 0 | 0 | 371 |
| obj_flip_x_parts | FF9BC870 | 2385 | 0 | 0 | 310 |
| proj_cb_stryker_db_hp | FFAA7770 | 1120 | 0 | 0 | 17 |
| obj_center_at_x | FF9B2610 | 1588 | 0 | 0 | 17 |
| obj_center_x | FF9B25F0 | 1580 | 0 | 0 | 19 |

## objlist

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_alloc | FF806E80 | 225043 | 0 | 0 | 101 |
| obj_insert_list1 | FF8070B0 | 139667 | 0 | 0 | 574 |
| obj_insert_list | FF807170 | 25548 | 0 | 0 | 105 |
| obj_insert | FF8071B0 | 39465 | 0 | 0 | 186 |
| obj_insert_a8 | FF9B6660 | 37902 | 0 | 0 | 194 |
| obj_remove_list2 | FF807350 | not called | | | |
| obj_remove_list1 | FF8073B0 | 502 | 0 | 0 | 153 |
| obj_remove_list_a4 | FF807410 | not called | | | |
| obj_remove | FF807440 | 25394 | 0 | 0 | 79 |
| obj_list0_free_flags | FF807650 | not called | | | |
| obj_lists_sort | FF805A70 | 377384505 | 0 | 2022 | 288 |
| obj_list_sort | FF805BB0 | 1132153735 | 0 | 58427 | 65 |
| obj_side_change | FF9B7110 | 277 | 0 | 0 | 168 |
| obj_list_free | FF9B6EB0 | 1079 | 0 | 0 | 945 |
| list_append | FF9AE190 | 15080 | 0 | 0 | 77 |
| obj_insert_a8_list1 | FF9B6620 | 4022 | 0 | 0 | 105 |
| objects_reset | FF9B60F0 | 252 | 0 | 0 | 2237 |

## palette

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| pal_queue_add | FF968150 | 340428 | 0 | 0 | 232 |
| palette_get | FF968A30 | 239372 | 0 | 0 | 255 |
| palette_get_bg | FF968C50 | 24290 | 0 | 0 | 674 |
| palette_release | FF969050 | 74764 | 0 | 0 | 74 |
| palette_init | FF968780 | 4882 | 0 | 0 | 1836 |
| pal_queue_clear | FF9680B0 | 4882 | 0 | 0 | 416 |
| palette_fade_all | FF96D470 | 375 | 0 | 0 | 1682 |
| pal_queue_reset | FF9685F0 | 882 | 0 | 0 | 54 |
| palette_fade_slots | FF96D4C0 | 3625 | 0 | 0 | 1967 |
| palette_fade_in0 | FF96D030 | 1501 | 0 | 0 | 1987 |
| palette_fade_round | FF96D260 | 624 | 0 | 0 | 2601 |
| palette_fade_b | FF96D140 | 877 | 0 | 0 | 1631 |
| palette_fade_out2 | FF96D2F0 | 248 | 0 | 0 | 2737 |
| fade_out_all | FF96CE10 | 375 | 0 | 0 | 1782 |
| fade_in_screen | FF96C630 | 877 | 0 | 0 | 3489 |
| round_fade_in | FF96BC90 | 624 | 0 | 0 | 5439 |
| fade_out_wait | FF96BB30 | 248 | 0 | 0 | 2926 |
| screen_fade_out | FF96BC30 | 375 | 0 | 0 | 1877 |
| fade_wait | FF96C830 | 2124 | 0 | 0 | 72 |
| fade_waited | FF96C890 | 1991 | 0 | 0 | 12 |
| fade_pstk_ret | FF96EB70 | 2116 | 0 | 0 | 9 |

## picture

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| huff_get | FF803340 | 18138000 | 0 | 0 | 212 |
| lz_decode | FF802E50 | 0 | 0 | 0 | 0 |
| bitmap_row | FF8034C0 | 96000 | 0 | 0 | 1220 |

## play

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_play_action | FF9BB520 | 5236 | 0 | 0 | 207 |
| anim_play | FF9BB540 | 17034 | 0 | 0 | 131 |
| anim_play_stepped | FF9BB570 | 86297 | 0 | 0 | 73 |
| anim_play_slept | FF9BB5D0 | 69120 | 0 | 0 | 110 |
| char_anim_alt_pstk | FF9BB630 | 77 | 0 | 0 | 310 |
| char_anim_pstk | FF9BB6A0 | 1069 | 0 | 0 | 226 |
| anim_back_slept | FF9BB7D0 | 2544 | 0 | 0 | 150 |
| anim_play_n | FF9BB840 | 310 | 0 | 0 | 244 |
| anim_play_n_stepped | FF9BB8D0 | 906 | 0 | 0 | 88 |
| anim_play_n_slept | FF9BB920 | 904 | 0 | 0 | 171 |
| anim_play_sleep | FFB5F9C0 | 15 | 0 | 0 | 272 |
| anim_play_sleep_played | FFB5FA50 | 15 | 0 | 0 | 93 |
| anim_play_sleep_slept | FFB5FAC0 | 15 | 0 | 0 | 288 |

## process

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| process_kill | FF969C10 | 4069 | 0 | 0 | 78 |
| process_create | FF969DD0 | 101172 | 0 | 0 | 83 |
| process_kill_class | FF969FA0 | 14531 | 0 | 0 | 149 |
| process_kill_id | FF9B6BC0 | 9633 | 0 | 0 | 167 |
| process_find | FF96A170 | 110028 | 0 | 0 | 75 |
| process_set_entry | FF9B6980 | 8897 | 0 | 0 | 39 |
| process_sleep | FF9697F0 | 5170327 | 0 | 0 | 81 |
| process_sleep_a7 | FF969800 | 5194358 | 0 | 0 | 78 |
| process_die | FF969950 | 83707 | 0 | 0 | 98 |
| process_main_dispatch | FF9697A0 | 1475011 | 0 | 0 | 57 |
| process_create_once | FF9B6C70 | 626 | 0 | 0 | 165 |
| process_init | FF969A70 | 376 | 0 | 0 | 1069 |
| process_idle | FF9B8550 | 2678 | 0 | 0 | 75 |
| process_idle_slept | FF9B85A0 | 1743 | 0 | 0 | 78 |

## push

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fighter_push_proc | FF96EBE0 | 678316 | 0 | 0 | 95 |
| fighter_push_frame | FF96EC30 | 677688 | 0 | 0 | 430 |
| push_overlap | FF96F8B0 | 1355379 | 0 | 0 | 105 |
| fighters_overlap | FF96F760 | 677688 | 0 | 0 | 43 |
| obj_x_add_a5 | FF96F700 | 546 | 0 | 0 | 16 |
| fighter_clamp_x | FF805810 | 1364750 | 0 | 0 | 25 |

## random

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| random_bits | FF96A4D0 | 1570661 | 0 | 0 | 39 |
| random | FF96A630 | 84314 | 0 | 0 | 80 |
| random_signed | FF96A6C0 | 15810 | 0 | 0 | 107 |
| random_permille | FF96A770 | 11347 | 0 | 0 | 95 |
| random_range | FF9AF680 | 17194 | 0 | 0 | 93 |

## react

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| wait_opp_action_change | FFAF1020 | 15 | 0 | 0 | 108 |
| wait_opp_action_slept | FFAF10B0 | 232 | 0 | 0 | 108 |
| shake_6_6 | FFAF1F50 | 1852 | 0 | 0 | 492 |
| anim_play_repeat | FFAF21A0 | 246 | 0 | 0 | 274 |
| anim_play_repeat_played | FFAF22A0 | 246 | 0 | 0 | 19 |
| block_count_inc | FFAEBD20 | 1930 | 0 | 0 | 16 |
| hit_react_begin | FFAEB880 | 4728 | 0 | 0 | 501 |
| block_react_begin | FFAEB960 | 112 | 0 | 0 | 609 |
| react_begin_after | FFAEBB80 | 1538 | 0 | 0 | 21 |
| react_stop_if_over | FFAF1DD0 | 2023 | 0 | 0 | 21 |
| react_recover_22 | FFAF1480 | 405 | 0 | 0 | 648 |
| react_recover | FFAF14B0 | 1191 | 0 | 0 | 499 |
| react_recover_frame | FFAF16D0 | 25141 | 0 | 0 | 213 |
| react_recover_done | FFAF18B0 | 977 | 0 | 0 | 3 |
| react_to_neutral | FFAF2300 | 2597 | 0 | 0 | 611 |
| blood_effect | FFB0DF70 | 1747 | 0 | 0 | 124 |
| pick_random_inline2 | FFB58140 | 121 | 0 | 0 | 133 |
| sound_group_6 | FFAF2330 | 3447 | 0 | 0 | 200 |
| react_low_punch | FFAE9A50 | 1790 | 0 | 0 | 805 |
| react_low_punch_counted | FFAE9A70 | 1790 | 0 | 0 | 786 |
| react_low_punch_begun | FFAE9B00 | 1388 | 0 | 0 | 204 |
| react_low_punch_sounded | FFAE9B60 | 1388 | 0 | 0 | 4 |
| react_low_punch_counted2 | FFAE9B90 | 1388 | 0 | 0 | 12 |
| react_low_punch_anim | FFAE9C30 | 1388 | 0 | 0 | 10 |
| react_low_punch_done | FFAE9CE0 | 22 | 0 | 0 | 462 |
| react_sweep | FFAE8BB0 | 427 | 0 | 0 | 661 |
| react_sweep_begun | FFAE8C20 | 425 | 0 | 0 | 137 |
| react_sweep_sounded | FFAE8C50 | 425 | 0 | 0 | 201 |
| react_sweep_fall | FFAE8C90 | 432 | 0 | 0 | 11 |
| react_sweep_down | FFAE8D30 | 429 | 0 | 0 | 466 |
| react_sweep_shaken | FFAE8D50 | 429 | 0 | 0 | 219 |
| react_sweep_cpu | FFAE8E10 | 4 | 0 | 0 | 128 |
| react_sweep_cpu_1 | FFAE8E70 | 4 | 0 | 0 | 101 |
| react_sweep_cpu_2 | FFAE8EC0 | 4 | 0 | 0 | 135 |
| react_sweep_cpu_3 | FFAE8EF0 | 4 | 0 | 0 | 86 |
| react_sweep_cpu_4 | FFAE8F40 | 4 | 0 | 0 | 150 |
| react_sweep_cpu_5 | FFAE8F70 | 4 | 0 | 0 | 101 |
| react_sweep_cpu_done | FFAE8FC0 | 4 | 0 | 0 | 266 |
| react_sweep_get_up | FFAE9050 | 427 | 0 | 0 | 632 |
| react_high_punch | FFAE97D0 | 28 | 0 | 0 | 815 |
| react_high_punch_counted | FFAE97F0 | 28 | 0 | 0 | 796 |
| react_high_punch_begun | FFAE9880 | 22 | 0 | 0 | 209 |
| react_high_punch_sounded | FFAE98E0 | 22 | 0 | 0 | 192 |
| react_high_punch_counted2 | FFAE9910 | 22 | 0 | 0 | 145 |
| react_high_punch_done | FFAE9A30 | 12 | 0 | 0 | 350 |
| react_low_kick | FFADD070 | 735 | 0 | 0 | 137 |
| react_low_kick_sounded | FFADD0A0 | 735 | 0 | 0 | 204 |
| react_low_kick_begun | FFADD140 | 711 | 0 | 0 | 186 |
| react_low_kick_anim | FFADD200 | 711 | 0 | 0 | 10 |
| react_low_kick_done | FFADD2B0 | 703 | 0 | 0 | 679 |
| react_f_lk | FFAE85A0 | 149 | 0 | 0 | 137 |
| react_f_lk_sounded | FFAE85D0 | 239 | 0 | 0 | 333 |
| react_f_lk_shaken | FFAE86A0 | 239 | 0 | 0 | 615 |
| react_f_lk_begun | FFAE8710 | 236 | 0 | 0 | 93 |
| react_f_lk_done | FFAE8840 | 220 | 0 | 0 | 637 |
| corner_pushback_hop | FFAEB310 | 32 | 0 | 0 | 199 |
| corner_pushback_hop_landed | FFAEB4E0 | not called | | | |
| corner_pushback_slide | FFAEB590 | 320 | 0 | 0 | 105 |
| corner_pushback_slow | FFAEB610 | 224 | 0 | 0 | 174 |
| corner_pushback_done | FFAEB790 | 30 | 0 | 0 | 351 |
| wait_opp_height | FF9B0BF0 | 168 | 0 | 0 | 86 |
| wait_opp_height_tick | FF9B0C40 | 166 | 0 | 0 | 137 |
| react_smoke_bb_lp | FFADA100 | 3 | 0 | 0 | 123 |
| react_smoke_bb_lp_go | FFADA120 | 14 | 0 | 0 | 120 |
| react_smoke_bb_lp_wait | FFADA2B0 | 196 | 0 | 0 | 100 |
| react_shake_repeat | FFAF1370 | 246 | 0 | 0 | 473 |
| react_shake_repeated | FFAF1420 | 246 | 0 | 0 | 86 |
| react_shake_done | FFAF1470 | 246 | 0 | 0 | 451 |
| react_push_back | FFAEE340 | 620 | 0 | 0 | 346 |
| react_push_back_done | FFAEE450 | 337 | 0 | 0 | 708 |
| react_push_back_played | FFAEE560 | 212 | 0 | 0 | 9 |
| react_push_back_waited | FFAEE5E0 | 202 | 0 | 0 | 349 |
| react_kombo_14 | FFAE6B20 | 1 | 0 | 0 | 222 |
| react_kombo_14_blood | FFAE6C10 | 1 | 0 | 0 | 527 |
| react_kombo_14_flown | FFAE6E00 | 1 | 0 | 0 | 669 |
| react_jade_df_lk | FFAEA060 | 15 | 0 | 0 | 1414 |
| react_jade_df_lk_flown | FFAEA2A0 | 15 | 0 | 0 | 856 |
| react_punch_air | FFAE9D00 | 8 | 0 | 0 | 137 |
| react_punch_air_flown | FFAE9F50 | 8 | 0 | 0 | 497 |
| react_jade_bf | FFAD95A0 | 21 | 0 | 0 | 610 |
| react_knock_hard | FFAEBFD0 | 55 | 0 | 0 | 137 |
| react_knock_fly | FFAEC030 | 57 | 0 | 0 | 270 |
| react_knock_flown | FFAEC160 | 57 | 0 | 0 | 507 |
| react_scorpion_bb_lp | FFADA0E0 | 11 | 0 | 0 | 123 |
| react_low_punch_block | FFAEAF80 | 1786 | 0 | 0 | 104 |
| react_high_punch_block | FFAEAF50 | 24 | 0 | 0 | 76 |
| block_count_check | FFAEAFA0 | 1810 | 0 | 0 | 98 |
| block_count_pushed | FFAEB0F0 | 400 | 0 | 0 | 446 |
| react_close_hp | FFAE84E0 | 90 | 0 | 0 | 395 |
| react_kombo_13 | FFAE66E0 | 5 | 0 | 0 | 211 |
| react_kombo_slide | FFAE67D0 | 19 | 0 | 0 | 510 |
| react_kombo_slid | FFAE6970 | 19 | 0 | 0 | 294 |
| react_kombo_slide_done | FFAE6A00 | 14 | 0 | 0 | 524 |
| react_kombo_11 | FFAE64E0 | 14 | 0 | 0 | 211 |
| react_scorpion_db_hp | FFAD9040 | 3 | 0 | 0 | 138 |
| react_push_back_3 | FFAEE310 | 18 | 0 | 0 | 407 |
| react_knock_proc | FFAEB2B0 | 44 | 0 | 0 | 96 |

## render

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fighter_shadow | FF801480 | 1356505 | 0 | 0 | 5148 |

## round

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fight_start | FF80D840 | 614 | 0 | 0 | 213 |
| timer_digit | FF80D9F0 | 17715 | 0 | 0 | 163 |
| timer_slept | FF80DBD0 | 191282 | 0 | 0 | 108 |
| health_outcome | FF80DD20 | 301 | 0 | 0 | 467 |
| round_over | FF80DEB0 | 302 | 0 | 0 | 447 |
| set_game_state | FF9AF290 | 1987 | 0 | 0 | 18 |
| kill_id_100 | FF9B26F0 | 302 | 0 | 0 | 402 |
| round_draw_check | FF812120 | 302 | 0 | 0 | 29 |
| match_wins_show_c8 | FF9A1170 | 17715 | 0 | 0 | 54 |
| match_wins_show_bb | FF9A11B0 | 1468 | 0 | 0 | 52 |
| humans_playing | FF8122A0 | 4072 | 0 | 0 | 38 |
| count_if_1 | FF812330 | 16288 | 0 | 0 | 12 |
| round_winner_char2 | FF99DE80 | 551 | 0 | 0 | 42 |
| round_result_clear | FF99DBC0 | 277 | 0 | 0 | 1606 |
| game_vars_reset_quiet | FF8168F0 | 501 | 0 | 0 | 26 |
| finish_him_allowed | FF810230 | 50 | 0 | 0 | 81 |
| vs_kode_clear | FF8170A0 | 875 | 0 | 0 | 26 |
| stage_next | FF810E00 | 385 | 0 | 0 | 39 |
| fighters_both | FF9AFB20 | not called | | | |
| finish_banner_pick | FF816E40 | 50 | 0 | 0 | 129 |
| game_vars_reset | FF813FA0 | 377 | 0 | 0 | 141 |
| match_wins_clear | FF814420 | 753 | 0 | 0 | 29 |
| round_outcome | FF80F120 | 302 | 0 | 0 | 10 |
| round_winner_char_mode | FF99DDB0 | 551 | 0 | 0 | 69 |
| both_chars | FF816DD0 | 624 | 0 | 0 | 17 |
| winner_text | FF99E3A0 | 277 | 0 | 0 | 96 |
| hist_clear | FF814C40 | 4992 | 0 | 0 | 167 |
| human_side | FF813630 | 998 | 0 | 0 | 25 |
| human_char_ptr | FF816800 | 499 | 0 | 0 | 51 |
| endurance_next | FF816700 | 499 | 0 | 0 | 101 |
| round_announce | FF811C10 | 620 | 0 | 0 | 97 |
| round_announce_shown | FF811D90 | 620 | 0 | 0 | 86 |
| round_announce_done | FF811DE0 | 618 | 0 | 0 | 879 |
| round_intro_proc | FF8119E0 | 620 | 0 | 0 | 206 |
| round_intro_announced | FF811AA0 | 618 | 0 | 0 | 187 |
| round_intro_fight | FF811B40 | 616 | 0 | 0 | 102 |
| round_intro_done | FF811BE0 | 614 | 0 | 0 | 82 |
| round_start_reset | FF814600 | 624 | 0 | 0 | 2160 |
| clrc_ret | FF810450 | 800 | 0 | 0 | 8 |
| endurance_pair_next | FF80C9C0 | 800 | 0 | 0 | 75 |
| loser_out | FF812390 | 8 | 0 | 0 | 27 |
| round_end_by_health | FF80C130 | 26 | 0 | 0 | 18 |
| kodes_clear | FF814590 | 376 | 0 | 0 | 40 |
| round_setup_nop | FF8172B0 | 624 | 0 | 0 | 7 |
| word_inc | FF817070 | 604 | 0 | 0 | 15 |
| word_inc_at | FF9AFDB0 | 604 | 0 | 0 | 12 |
| match_win_count | FF815BA0 | 50 | 0 | 0 | 35 |
| p1_start | FF808420 | 377 | 0 | 0 | 106 |
| p2_start | FF808470 | 125 | 0 | 0 | 36 |
| start_press | FF8084B0 | 502 | 0 | 0 | 73 |

## sound

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| sound_call | FFB58650 | 8691 | 0 | 0 | 84 |
| char_sound | FFB5A5F0 | 2596 | 0 | 0 | 84 |
| opp_char_sound | FFB5A6C0 | 118 | 0 | 0 | 131 |
| char_sound_random | FFB5A7B0 | not called | | | |
| sound_slots_clear | FFB594D0 | 4760 | 0 | 0 | 130 |
| pick_random_inline | FFB58550 | 19951 | 0 | 0 | 129 |
| attack_sound | FFB583F0 | 1443 | 0 | 0 | 133 |
| sound_group_table | FFB567C0 | 8801 | 0 | 0 | 14 |
| sound_group_pick | FFB56560 | 8801 | 0 | 0 | 196 |
| sound_group_done | FFB56710 | 8801 | 0 | 0 | 26 |
| sound_pick_3b | FFB57BA0 | not called | | | |
| sound_pick_5 | FFB57C30 | not called | | | |
| sound_pick_3c | FFB57D00 | 933 | 0 | 0 | 133 |
| pick_random_inline4 | FFB57D90 | 136 | 0 | 0 | 133 |
| sound_pick_4 | FFB57E40 | 34 | 0 | 0 | 133 |
| pick_random_inline2b | FFB57EF0 | 84 | 0 | 0 | 133 |
| hit_sound_mid | FFB57FD0 | 22 | 0 | 0 | 135 |
| hit_sound_hard | FFB58040 | 1197 | 0 | 0 | 133 |
| sound_pick_2b | FFB580D0 | not called | | | |
| pick_random_inline5 | FFB581B0 | 1392 | 0 | 0 | 135 |
| hit_sound_low | FFB582D0 | 2555 | 0 | 0 | 133 |
| sound_2_shake | FFAE7510 | 20 | 0 | 0 | 209 |
| char_sound_jmp | FFA61490 | 207 | 0 | 0 | 87 |
| swing_sound_group | FFB58280 | 195 | 0 | 0 | 136 |

## spear

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| spear_attach | FFAA0820 | 104 | 0 | 0 | 570 |
| spear_nudge_pair | FFAA0D00 | 168 | 0 | 0 | 210 |
| spear_nudge_pair_ret | FFAA0E10 | 168 | 0 | 0 | 9 |
| spear_rope_len | FFAA0620 | 104 | 0 | 0 | 87 |
| spear_rope_x | FFAA0720 | 104 | 0 | 0 | 28 |
| spear_rope_obj | FFAA0A20 | 39 | 0 | 0 | 104 |
| spear_pull_in | FFAA0FE0 | 14 | 0 | 0 | 180 |
| spear_pull_in_tick | FFAA10C0 | 106 | 0 | 0 | 159 |
| spear_pull_in_held | FFAA1290 | 586 | 0 | 0 | 210 |
| attached_obj_create | FFAB45F0 | 219 | 0 | 0 | 864 |
| obj_nudge_a5 | FF9BCB30 | 407 | 0 | 0 | 62 |
| spear_pull | FFA9FCF0 | 14 | 0 | 0 | 1791 |
| spear_pull_up | FFAA00F0 | 84 | 0 | 0 | 218 |
| spear_pull_down | FFAA0170 | 84 | 0 | 0 | 238 |
| spear_pull_hand_over | FFAA0260 | 14 | 0 | 0 | 146 |
| spear_pull_reel | FFAA0310 | 14 | 0 | 0 | 283 |
| spear_pull_tick | FFAA0410 | 90 | 0 | 0 | 978 |
| spear_proc | FFA9EDA0 | 36 | 0 | 0 | 2231 |
| spear_fly_tick | FFA9F460 | 935 | 0 | 0 | 949 |
| spear_blink_1 | FFA9F970 | not called | | | |
| spear_blink_2 | FFA9F9F0 | not called | | | |
| spear_blink_3 | FFA9FA70 | not called | | | |
| spear_blink_4 | FFA9FAF0 | not called | | | |
| spear_blink_5 | FFA9FB70 | not called | | | |
| spear_blink_end | FFA9FBF0 | not called | | | |
| spear_step | FFA9FC50 | not called | | | |
| spear_step_ret | FFA9FCC0 | not called | | | |
| set_action_500 | FFAB56C0 | 110 | 0 | 0 | 12 |
| projectile_end | FFAB51E0 | 744 | 0 | 0 | 423 |

## specials

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| ermac_hk | FF9CF620 | not called | | | |
| ermac_lk | FF9CF670 | not called | | | |
| ermac_hp | FF9CF6C0 | not called | | | |
| ermac_lp | FF9CF710 | not called | | | |
| ermac_bl | FF9CF760 | not called | | | |
| scorpion_hp | FF9CF7B0 | 25 | 0 | 0 | 481 |
| scorpion_lp | FF9CF800 | 62 | 0 | 0 | 404 |
| scorpion_bl | FF9CF850 | 23 | 0 | 0 | 105 |
| scorpion_hk | FF9CF8A0 | not called | | | |
| scorpion_lk | FF9CF8F0 | not called | | | |
| scorpion_run | FF9CF940 | not called | | | |
| reptile_hp | FF9CF990 | 97 | 0 | 0 | 406 |
| reptile_lp | FF9CF9E0 | 135 | 0 | 0 | 340 |
| reptile_bl | FF9CFA30 | 146 | 0 | 0 | 105 |
| reptile_lk | FF9CFA80 | 88 | 0 | 0 | 219 |
| reptile_hk | FF9CFAD0 | 39 | 0 | 0 | 514 |
| kitana_lp | FF9CFB20 | 81 | 0 | 0 | 421 |
| kitana_hp | FF9CFB70 | 268 | 0 | 0 | 653 |
| kitana_hk | FF9CFBC0 | 22 | 0 | 0 | 567 |
| kitana_lk | FF9CFC10 | 25 | 0 | 0 | 519 |
| kitana_run | FF9CFC60 | 16 | 0 | 0 | 302 |
| mileena_lk | FF9CFCB0 | not called | | | |
| mileena_hk | FF9CFD00 | not called | | | |
| mileena_hp | FF9CFD50 | not called | | | |
| mileena_lp | FF9CFDA0 | not called | | | |
| mileena_hp_up | FF9CFDF0 | not called | | | |
| jade_hp | FF9CFE40 | 25 | 0 | 0 | 292 |
| jade_lp | FF9CFE90 | 50 | 0 | 0 | 649 |
| jade_run | FF9CFEE0 | 25 | 0 | 0 | 570 |
| jade_lk | FF9CFF30 | 50 | 0 | 0 | 511 |
| jade_hk | FF9CFF80 | 25 | 0 | 0 | 258 |
| sheeva_bl | FF9CFFD0 | 25 | 0 | 0 | 172 |
| sheeva_hk_up | FF9D0020 | 50 | 0 | 0 | 309 |
| sheeva_lp | FF9D0070 | 50 | 0 | 0 | 407 |
| sheeva_hk | FF9D00C0 | 50 | 0 | 0 | 373 |
| sheeva_up | FF9D0110 | 25 | 0 | 0 | 258 |
| sheeva_hp | FF9D0160 | 48 | 0 | 0 | 263 |
| liukang_down | FF9D01B0 | 18 | 0 | 0 | 315 |
| liukang_up | FF9D0200 | 18 | 0 | 0 | 337 |
| liukang_bl | FF9D0250 | 56 | 0 | 0 | 309 |
| liukang_lk | FF9D02A0 | 90 | 0 | 0 | 312 |
| liukang_hp | FF9D02F0 | 25 | 0 | 0 | 275 |
| liukang_lp | FF9D0340 | 25 | 0 | 0 | 296 |
| liukang_hk | FF9D0390 | 21 | 0 | 0 | 274 |
| liukang_lk_up | FF9D03E0 | 90 | 0 | 0 | 105 |
| shangtsung_hp_up | FF9D0430 | 88 | 0 | 0 | 305 |
| shangtsung_lp_up | FF9D0480 | 52 | 0 | 0 | 519 |
| shangtsung_lk_up | FF9D04D0 | 30 | 0 | 0 | 323 |
| shangtsung_run | FF9D0520 | 107 | 0 | 0 | 923 |
| shangtsung_hk | FF9D0570 | 48 | 0 | 0 | 703 |
| shangtsung_lk | FF9D05C0 | 30 | 0 | 0 | 674 |
| shang_up | FF9D0610 | 89 | 0 | 0 | 555 |
| shangtsung_hp | FF9D07E0 | 88 | 0 | 0 | 672 |
| kabal_up | FF9D0880 | not called | | | |
| kabal_hk | FF9D08D0 | 43 | 0 | 0 | 594 |
| kabal_bl | FF9D0920 | 68 | 0 | 0 | 309 |
| kabal_run | FF9D0970 | 17 | 0 | 0 | 286 |
| kabal_lk | FF9D09C0 | 25 | 0 | 0 | 484 |
| kabal_hp | FF9D0A30 | 21 | 0 | 0 | 273 |
| kabal_hp_up | FF9D0A80 | 21 | 0 | 0 | 304 |
| smoke_lk | FF9D0AD0 | 42 | 0 | 0 | 484 |
| smoke_up | FF9D0B20 | 46 | 0 | 0 | 369 |
| smoke_down | FF9D0B70 | 23 | 0 | 0 | 363 |
| smoke_hk | FF9D0BC0 | not called | | | |
| smoke_run | FF9D0C10 | 23 | 0 | 0 | 273 |
| smoke_lp | FF9D0C60 | 23 | 0 | 0 | 286 |
| kano_lp | FF9D0FA0 | 25 | 0 | 0 | 285 |
| kano_hk | FF9D0FF0 | 25 | 0 | 0 | 286 |
| kano_lp_up | FF9D1040 | 25 | 0 | 0 | 334 |
| sonya_down | FF9D1090 | 50 | 0 | 0 | 345 |
| sonya_run | FF9D10E0 | not called | | | |
| sonya_lp_up | FF9D1130 | 25 | 0 | 0 | 338 |
| sonya_lk | FF9D1180 | not called | | | |
| sonya_hp | FF9D1340 | 25 | 0 | 0 | 445 |
| sindel_up | FF9D1810 | not called | | | |
| sindel_bl | FF9D1860 | not called | | | |
| sindel_lp | FF9D18B0 | 71 | 0 | 0 | 413 |
| sindel_hp | FF9D1C40 | 71 | 0 | 0 | 275 |
| kunglao_lk | FF9D1C90 | 42 | 0 | 0 | 415 |
| kunglao_bl | FF9D1CE0 | 39 | 0 | 0 | 295 |
| kunglao_down | FF9D1D30 | 109 | 0 | 0 | 310 |
| kunglao_hp | FF9D1D80 | 19 | 0 | 0 | 259 |
| kunglao_run | FF9D1DD0 | 81 | 0 | 0 | 299 |
| button_run_up_common | FF9D2670 | 619 | 0 | 0 | 300 |
| jax_lk | FF9D4340 | 100 | 0 | 0 | 346 |
| jax_bl_up | FF9D4650 | not called | | | |
| jax_lp_up | FF9D46A0 | 118 | 0 | 0 | 305 |
| jax_hp | FF9D46F0 | 50 | 0 | 0 | 420 |
| jax_lp | FF9D4740 | 118 | 0 | 0 | 359 |
| jax_hk | FF9D4790 | 25 | 0 | 0 | 273 |
| kano_hp | FF9D4BA0 | 50 | 0 | 0 | 339 |
| kano_lk | FF9D4BF0 | 125 | 0 | 0 | 277 |
| kano_hp_up | FF9D4E00 | 50 | 0 | 0 | 309 |
| nightwolf_bl | FF9D4E50 | 43 | 0 | 0 | 385 |
| nightwolf_down | FF9D4EA0 | 50 | 0 | 0 | 553 |
| nightwolf_hp | FF9D4EF0 | 25 | 0 | 0 | 278 |
| nightwolf_hp_up | FF9D4F40 | 25 | 0 | 0 | 304 |
| nightwolf_lp | FF9D4F90 | 25 | 0 | 0 | 333 |
| nightwolf_lk | FF9D4FE0 | 23 | 0 | 0 | 270 |
| nightwolf_hk | FF9D5030 | 25 | 0 | 0 | 308 |
| humansmoke_lp | FF9D5080 | not called | | | |
| humansmoke_hk | FF9D50D0 | not called | | | |
| classicsz_hp | FF9D5120 | not called | | | |
| classicsz_lp | FF9D5170 | not called | | | |
| classicsz_lk | FF9D51C0 | not called | | | |
| classicsz_bl | FF9D5210 | not called | | | |
| subzero_run | FF9D5260 | not called | | | |
| subzero_up | FF9D52B0 | not called | | | |
| subzero_hk | FF9D5300 | 23 | 0 | 0 | 325 |
| stryker_bl | FF9D59A0 | 50 | 0 | 0 | 407 |
| stryker_lk | FF9D59F0 | 19 | 0 | 0 | 572 |
| stryker_hk | FF9D5A40 | 87 | 0 | 0 | 498 |
| stryker_lp | FF9D5A90 | 65 | 0 | 0 | 371 |
| stryker_hp | FF9D5AE0 | 75 | 0 | 0 | 590 |
| cyrax_up | FF9D5B30 | not called | | | |
| cyrax_down | FF9D5B80 | 167 | 0 | 0 | 341 |
| sektor_hk | FF9D5BD0 | not called | | | |
| sektor_bl | FF9D5C20 | not called | | | |
| cyrax_run | FF9D5C70 | 50 | 0 | 0 | 415 |
| cyrax_hp | FF9D5CC0 | 50 | 0 | 0 | 519 |
| sektor_down | FF9D6A90 | 70 | 0 | 0 | 483 |
| sektor_up | FF9D6AE0 | not called | | | |
| cyrax_lk | FF9D6D20 | 119 | 0 | 0 | 207 |

## stats

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| cmos_stat_addr | FFB8FDF0 | 399654 | 0 | 0 | 59 |
| cmos_stat_checksum_ok | FFB8FEF0 | 159897 | 0 | 0 | 341 |
| cmos_stat_sum_put | FFB900C0 | 79860 | 0 | 0 | 172 |
| cmos_stat_sum_fix | FFB90190 | 79860 | 0 | 0 | 556 |
| cmos_stat_get | FFB90260 | 80037 | 0 | 0 | 663 |
| cmos_stat_set | FFB903A0 | 79860 | 0 | 0 | 856 |
| cmos_stats_clear | FFB904A0 | not called | | | |
| cmos_stat_set_plain | FFB90590 | not called | | | |
| cmos_stat_add | FFB90640 | 79860 | 0 | 0 | 1607 |
| cmos_stat_inc | FFB90750 | 78733 | 0 | 0 | 1631 |
| audit_time_tick | FFB99180 | 1475011 | 0 | 0 | 136 |
| process_main_loop | FF969610 | 1475376 | 0 | 0 | 3 |
| process_main_idle | FF969640 | 377383961 | 0 | 1433829 | 406 |

## text

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fmt_getc | FFB6FDA0 | 335861 | 0 | 0 | 21 |
| text_line_width | FFB702B0 | 12741 | 0 | 0 | 651 |
| text_width | FFB9E110 | 2632 | 0 | 0 | 351 |
| text_justify | FFB6F490 | 12741 | 0 | 0 | 680 |
| str_copy | FFB95540 | 5643 | 0 | 0 | 112 |
| fmt_decimal | FFB70650 | 3275 | 0 | 0 | 136 |
| to_decimal_digits | FFBBED20 | 1128 | 0 | 0 | 629 |
| nibbles_to_digits | FFBBEE20 | 752 | 0 | 0 | 414 |
| font_spacing | FFB6F5B0 | 7066 | 0 | 0 | 27 |
| text_format | FFB6E210 | 7066 | 0 | 0 | 1440 |
| text_format_nested | FFB6E250 | 7820 | 0 | 0 | 1322 |
| fmt_next | FFB6FFE0 | 7823 | 0 | 0 | 42 |
| fmt_flags | FFB6F7B0 | 2148 | 0 | 0 | 30 |
| fmt_width | FFB6FAA0 | 2148 | 0 | 0 | 29 |
| fmt_size | FFB6FC50 | 2148 | 0 | 0 | 22 |
| fmt_arg | FFB70080 | 1394 | 0 | 0 | 19 |
| fmt_ctrl_arg | FFB70180 | not called | | | |
| fmt_bcd | FFB710B0 | not called | | | |
| fmt_hex | FFB70B60 | not called | | | |
| text_macro | FFB9A300 | not called | | | |
| text_print | FFB6C200 | 7066 | 0 | 0 | 1460 |
| text_print_ret | FFB6C290 | 7066 | 0 | 0 | 20 |
| text_block_load | FFB71630 | 7070 | 0 | 0 | 37 |
| hw_info_str_cat | FFBC1980 | 376 | 0 | 0 | 100 |
| hw_info_line_end | FFBC1880 | 376 | 0 | 0 | 86 |
| num_to_str | FFB70590 | 1881 | 0 | 0 | 178 |
| num_str_capped | FFBC1250 | 752 | 0 | 0 | 306 |
| text_style_a | FFB62D70 | 3161 | 0 | 0 | 888 |
| num_str_copy | FFB95480 | 1881 | 0 | 0 | 244 |
| text_style_c | FFB62FE0 | 2144 | 0 | 0 | 2522 |
| text_block_print | FFB71690 | 381 | 0 | 0 | 3785 |

## throw

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| throw_begin | FFABEB90 | 102 | 0 | 0 | 205 |
| throw_grab_start | FFABF3D0 | 102 | 0 | 0 | 349 |
| throw_hold_victim | FF9B8B40 | 102 | 0 | 0 | 315 |
| push_off_40 | FF9B5590 | 102 | 0 | 0 | 12 |
| kode_flag_test | FF9ADF70 | 726 | 0 | 0 | 13 |
| opp_char_anim | FF9B92C0 | 107 | 0 | 0 | 69 |
| throw_sound_3 | FFABF610 | 102 | 0 | 0 | 202 |
| throw_sound_4 | FFABF630 | 102 | 0 | 0 | 200 |
| char_anim_segment | FF9B9FF0 | 492 | 0 | 0 | 96 |
| char_anim_alt_segment | FF9BA060 | 245 | 0 | 0 | 138 |
| close_anim_segment | FF9F7FD0 | 284 | 0 | 0 | 92 |
| anim_play_c | FF9BC550 | 124 | 0 | 0 | 135 |
| anim_play_c_slept | FF9BC5E0 | 648 | 0 | 0 | 142 |
| push_off_3 | FF9B5570 | 629 | 0 | 0 | 13 |
| attack_desc_save | FFAB5C30 | 7821 | 0 | 0 | 47 |
| throw_victim_land | FFABD220 | 58 | 0 | 0 | 402 |
| opp_set_entry | FF9B8B20 | 135 | 0 | 0 | 302 |
| opp_set_entry_a11 | FFABEA60 | 102 | 0 | 0 | 321 |
| kitana_throw | FFAB6F50 | 47 | 0 | 0 | 208 |
| kitana_throw_1 | FFAB6FF0 | 47 | 0 | 0 | 86 |
| kitana_throw_2 | FFAB7040 | 47 | 0 | 0 | 203 |
| kitana_throw_3 | FFAB70E0 | 47 | 0 | 0 | 564 |
| kitana_throw_4 | FFAB71B0 | 47 | 0 | 0 | 235 |
| kitana_throw_5 | FFAB7230 | 47 | 0 | 0 | 9 |
| ninja_throw | FFAB9530 | 46 | 0 | 0 | 211 |
| ninja_throw_anim | FFAB9550 | 46 | 0 | 0 | 294 |
| ninja_throw_1 | FFAB95D0 | 46 | 0 | 0 | 86 |
| ninja_throw_2 | FFAB9620 | 46 | 0 | 0 | 206 |
| ninja_throw_3 | FFAB96C0 | 46 | 0 | 0 | 413 |
| ninja_throw_4 | FFAB9760 | 46 | 0 | 0 | 250 |
| ninja_throw_5 | FFAB97E0 | 46 | 0 | 0 | 9 |
| jade_throw | FFAB6990 | 4 | 0 | 0 | 217 |
| jade_throw_1 | FFAB6A30 | 4 | 0 | 0 | 90 |
| jade_throw_2 | FFAB6A80 | 4 | 0 | 0 | 211 |
| jade_throw_3 | FFAB6B20 | 4 | 0 | 0 | 432 |
| jade_throw_4 | FFAB6BC0 | 4 | 0 | 0 | 358 |
| jade_throw_5 | FFAB6C40 | 4 | 0 | 0 | 9 |
| nightwolf_throw | FFABAF30 | 3 | 0 | 0 | 215 |
| nightwolf_throw_1 | FFABAFD0 | 3 | 0 | 0 | 86 |
| nightwolf_throw_2 | FFABB020 | 3 | 0 | 0 | 210 |
| nightwolf_throw_play | FFABB050 | 3 | 0 | 0 | 304 |
| nightwolf_throw_3 | FFABB0C0 | 3 | 0 | 0 | 428 |
| nightwolf_throw_4 | FFABB160 | 3 | 0 | 0 | 315 |
| nightwolf_throw_5 | FFABB1E0 | 3 | 0 | 0 | 9 |
| throw_victim_fly | FFABD050 | 54 | 0 | 0 | 408 |
| throw_victim_fly_land | FFABD070 | 56 | 0 | 0 | 405 |
| throw_victim_flown | FFABD1F0 | 56 | 0 | 0 | 469 |
| throw_victim_fly_8 | FFABC760 | not called | | | |
| throw_victim_flown_8 | FFABC840 | 46 | 0 | 0 | 652 |
| throw_victim_fly_9 | FFABC670 | 46 | 0 | 0 | 238 |
| throw_victim_flown_9 | FFABC750 | 46 | 0 | 0 | 654 |
| throw | FFAB6160 | 102 | 0 | 0 | 228 |

## tower

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| tower_item_place | FFA86430 | 658952 | 0 | 0 | 1275 |
| tower_project | FFA86040 | 164738 | 0 | 0 | 5569 |
| tower_proj_x_add2 | FFA86F90 | not called | | | |
| tower_proj_x_sub | FFA870A0 | not called | | | |
| tower_proj_x_sub2 | FFA87120 | not called | | | |
| tower_slot_create | FFA871B0 | 9554 | 0 | 0 | 1493 |
| tower_column | FFA83A10 | 1006 | 0 | 0 | 14685 |
| tower_centre | FFA84910 | 251 | 0 | 0 | 72 |
| tower_centre_tick | FFA84A80 | 15562 | 0 | 0 | 63 |
| tower_table_get | FFA84C30 | 502 | 0 | 0 | 13 |
| tower_flash_step | FFA84860 | 3514 | 0 | 0 | 477 |
| tower_flash_slept | FFA84900 | 3514 | 0 | 0 | 352 |
| tower_climb_piece | FFA85B70 | 753 | 0 | 0 | 936 |
| tower_player_portrait | FFA856B0 | 253 | 0 | 0 | 28 |
| tower_frame_box | FFA85580 | 253 | 0 | 0 | 340 |
| tower_picked_flash | FFA847D0 | 3514 | 0 | 0 | 481 |
| tower_picked_flash_next | FFA84800 | 3514 | 0 | 0 | 350 |
| tower_picked_anim | FFA844F0 | 251 | 0 | 0 | 1814 |
| tower_picked_anim_2 | FFA846F0 | 251 | 0 | 0 | 312 |
| tower_picked_anim_done | FFA847A0 | 251 | 0 | 0 | 48 |
| tower_title | FFA83070 | 251 | 0 | 0 | 89 |
| tower_climb_objs | FFA857D0 | 251 | 0 | 0 | 2829 |
| tower_pstk_ret | FFA839E0 | 1508 | 0 | 0 | 9 |
| tower_zoom | FFA84D80 | 251 | 0 | 0 | 52 |
| tower_zoom_start | FFA84DD0 | 251 | 0 | 0 | 112 |
| tower_zoom_step | FFA84F30 | 12048 | 0 | 0 | 63 |
| tower_zoom_held | FFA850C0 | 251 | 0 | 0 | 52 |
| tower_zoom_done | FFA85110 | 251 | 0 | 0 | 16 |
| tower_climb_anim | FFA85170 | 251 | 0 | 0 | 3846 |
| tower_climb_anim_step | FFA85390 | 50564 | 0 | 0 | 81 |
| tower_skill_set | FFA87610 | 251 | 0 | 0 | 44 |
| tower_list_set | FFA87750 | 251 | 0 | 0 | 46 |

1453 rewrites; 1324 called and matching in this run.
