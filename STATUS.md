# Status

Checked with `umk3 natcheck ... 600000000 --bot (a bot-played Novice tower, ~14700 frames), plus natcheck of each of the decomp's 125 make-specials input scripts (150.8M each)`.

calls: times the original ran; bad: mismatches; irq: mismatches in calls an interrupt came into
(the interrupt changed what the original read; not counted as failures); cycles: the original's average.

## air

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| human_jump_kick | FF8264C0 | not called | | | |
| human_jump_punch | FF826570 | not called | | | |
| jump_kick | FFACADB0 | 22 | 0 | 0 | 237 |
| jump_kick_done | FFACAFE0 | 19 | 0 | 0 | 2 |
| jump_punch | FFACB230 | not called | | | |
| jump_punch_done | FFACB460 | not called | | | |
| jump_attack_air | FFACBF70 | 24 | 0 | 0 | 153 |
| jump_attack_wait | FFACC050 | 459 | 0 | 0 | 93 |
| jump_attack_frame | FFACC0A0 | 458 | 0 | 0 | 647 |
| jump_attack_landed | FFACC460 | 11 | 0 | 0 | 12 |

## anim

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_set_frame | FF9BA1A0 | 77422 | 0 | 0 | 117 |
| anim_step | FF9BA590 | 93711 | 0 | 0 | 100 |
| char_anim_step | FF9BA4A0 | 280 | 0 | 0 | 54 |
| anim_set_rate | FF9BBB00 | 3840 | 0 | 0 | 17 |
| anim_tick | FF9BBCB0 | 374869 | 0 | 0 | 37 |

## animcmd

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_cmd_goto | FF9BAF50 | 6930 | 0 | 0 | 36 |
| anim_cmd_flip_x | FF9BAF80 | 57 | 0 | 0 | 302 |
| anim_cmd_nudge_x | FF9BAFC0 | 207 | 0 | 0 | 196 |
| anim_cmd_nudge | FF9BB030 | 4 | 0 | 0 | 175 |
| anim_cmd_last_frame | FF9BB0A0 | 15 | 0 | 0 | 182 |
| anim_cmd_call | FF9BAF10 | 78 | 0 | 0 | 6 |
| anim_cmd_called | FF9BAF30 | 78 | 0 | 0 | 128 |
| anim_cmd_sound | FF9BAEB0 | not called | | | |
| anim_cmd_if_char | FF9BAE20 | 6556 | 0 | 0 | 125 |
| anim_cmd_flip_y | FF9BADE0 | not called | | | |
| anim_cmd_at_opp | FF9BAC90 | 104 | 0 | 0 | 154 |
| anim_cmd_spawn_obj | FF9BA9C0 | 84 | 0 | 0 | 2050 |
| anim_cmd_attached | FF9BAB80 | 844 | 0 | 0 | 520 |
| attached_anim_step | FF9BABB0 | 4819 | 0 | 0 | 170 |
| anim_cmd_palette | FF9BA940 | 18 | 0 | 0 | 922 |
| anim_cmd_attached_end | FF9BA8E0 | 3975 | 0 | 0 | 185 |
| anim_cmd_char_sound | FF9BA890 | 120 | 0 | 0 | 147 |
| obj_flip_y | FF9BC7B0 | not called | | | |
| obj_copy_pos | FF9BCD40 | 5180 | 0 | 0 | 43 |
| palette_temp | FFB04290 | 66 | 0 | 0 | 841 |
| attached_follow | FFAEB7B0 | 144 | 0 | 0 | 14 |
| stage_anim_obj_proc | FF95A530 | 8879 | 0 | 0 | 414 |
| stage_anim_obj_played | FF95A5C0 | 8623 | 0 | 0 | 423 |
| char_case_inline | FFB3A240 | 172 | 0 | 0 | 21 |

## attack

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| throw_try | FF825520 | 15 | 0 | 0 | 197 |
| throw_try_tail | FF825780 | 7 | 0 | 0 | 202 |
| human_lp | FF824760 | 15 | 0 | 0 | 409 |
| human_lp_swing | FF824860 | 5 | 0 | 0 | 260 |
| human_lp_swung | FF8249E0 | 4 | 0 | 0 | 829 |
| human_lp_pressed | FF824B30 | 4 | 0 | 0 | 5 |
| human_close_kick | FF825D90 | 14 | 0 | 0 | 81 |
| human_hk | FF8261A0 | 12 | 0 | 0 | 200 |
| human_lk | FF826330 | 2 | 0 | 0 | 158 |
| human_close_hp | FF8253F0 | 28 | 0 | 0 | 75 |
| human_hp | FF823BB0 | 28 | 0 | 0 | 266 |
| human_hp_swing | FF823C70 | 13 | 0 | 0 | 257 |
| human_hp_swung | FF823DF0 | 13 | 0 | 0 | 1012 |
| human_hp_pressed | FF823F00 | 13 | 0 | 0 | 5 |

## bg

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| bg_block_search | FF9669A0 | 71711 | 0 | 0 | 94 |
| bg_layer_stream | FF966C60 | 71711 | 0 | 0 | 775 |
| bg_modules_spawn | FF966E80 | 71711 | 0 | 0 | 400 |
| bg_module_spawn | FF967250 | 71711 | 0 | 0 | 321 |
| bg_block_obj | FF967840 | 5226 | 0 | 0 | 1090 |
| bg_cull | FF967DA0 | 353887 | 0 | 0 | 115 |

## camera

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| camera_proc | FF948800 | 131 | 0 | 0 | 87 |
| camera_start | FF948860 | 131 | 0 | 0 | 125 |
| camera_frame | FF9488E0 | 109765 | 0 | 0 | 251 |
| camera_after_layers | FF949050 | 2118 | 0 | 0 | 166 |
| camera_y_track | FF9490E0 | 109765 | 0 | 0 | 72 |
| camera_speeds_clear | FF94B110 | 109204 | 0 | 0 | 35 |
| world_scroll | FF9A2E20 | 110436 | 0 | 0 | 43 |
| run_meter_tick | FF8191E0 | 766756 | 0 | 0 | 38 |
| bar_follow | FF8192B0 | 1533512 | 0 | 0 | 21 |
| sound_slot_play | FFB59570 | not called | | | |
| sound_slot_timers | FFB59A20 | 383379 | 0 | 0 | 43 |
| sound_slot_timers_1 | FFB59B40 | not called | | | |
| sound_slot_timers_2 | FFB59CA0 | not called | | | |
| sound_slot_timers_3 | FFB59E00 | not called | | | |

## cmos

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| cmos_page | FFB91A40 | 191481 | 0 | 0 | 7 |
| cmos_page_adj | FFB910C0 | 20157 | 0 | 0 | 33 |
| cmos_page_0 | FFB91160 | 46007 | 0 | 0 | 43 |
| nop_a0 | FFB91530 | 756 | 0 | 0 | 16 |
| nop_a0 | FFB91570 | 756 | 0 | 0 | 16 |
| cmos_peek_byte | FFB91A50 | 2196223 | 0 | 0 | 13 |
| cmos_poke_byte | FFB91AA0 | 131314 | 0 | 0 | 9 |
| cmos_read_byte | FFB91AF0 | 2062767 | 0 | 0 | 26 |
| cmos_read_word | FFB91B50 | 117361 | 0 | 0 | 82 |
| cmos_read_word_next | FFB91C70 | 31169 | 0 | 0 | 95 |
| cmos_read_long | FFB91CD0 | 31169 | 0 | 0 | 222 |
| cmos_poke_byte_next | FFB91E50 | 64904 | 0 | 0 | 21 |
| cmos_write_word | FFB91EA0 | 64904 | 0 | 0 | 75 |
| cmos_write_word_next | FFB91F60 | 21342 | 0 | 0 | 87 |
| cmos_write_long | FFB91FB0 | 21342 | 0 | 0 | 207 |
| adj_checksum_ok | FFB908E0 | 9952 | 0 | 0 | 6165 |
| adj_fix_checksum | FFB90AB0 | not called | | | |
| adj_addr | FFB90E50 | 9952 | 0 | 0 | 70 |
| adj_get | FFB90B90 | 9826 | 0 | 0 | 6564 |
| adj_set | FFB90D20 | 126 | 0 | 0 | 398 |

## combo

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| combo_end | FF9AECE0 | 1206 | 0 | 0 | 157 |
| combo_end_tail | FF9AEF90 | 1206 | 0 | 0 | 73 |
| spawn_misc_proc | FFB3B6C0 | 369 | 0 | 0 | 95 |
| flags_200_by_char | FFB041B0 | 1496 | 0 | 0 | 34 |
| fighter_palette | FFB04340 | 3177 | 0 | 0 | 9 |

## cpu

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| round_end_jump_jmp | FFB39FD0 | 1463 | 0 | 0 | 17 |
| anim_tick_stub | FFB3A120 | 3203 | 0 | 0 | 69 |
| x_distance_stub | FFB3A180 | 3043 | 0 | 0 | 29 |
| char_anim_stub | FFB3A1B0 | 174 | 0 | 0 | 28 |
| fighter_stop_jmp2 | FFB3A060 | 162 | 0 | 0 | 75 |
| cpu_walk_fwd_start | FFB28E60 | 99 | 0 | 0 | 146 |
| cpu_walk_to | FFB22890 | 99 | 0 | 0 | 361 |
| cpu_walk_loop | FFB228E0 | 945 | 0 | 0 | 154 |
| cpu_walk_frame | FFB22980 | 940 | 0 | 0 | 103 |
| cpu_walk_reacted | FFB229E0 | 940 | 0 | 0 | 184 |

## create

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_create_image_pal | FF9B2E60 | 8603 | 0 | 0 | 717 |
| obj_create_image_nopal | FF9B2F50 | 14 | 0 | 0 | 170 |
| obj_create_at | FF9B2FA0 | 353 | 0 | 0 | 828 |
| obj_create_xy | FF9B3030 | not called | | | |
| obj_create_flag1 | FF9B30A0 | 3645 | 0 | 0 | 1253 |
| obj_create | FF9B30E0 | 7088 | 0 | 0 | 847 |
| obj_create_nopal | FF9B3120 | 14 | 0 | 0 | 197 |
| stage_obj_alloc | FF9B31A0 | not called | | | |
| proc_obj_create | FF9B3440 | 1626 | 0 | 0 | 1710 |
| obj_create_parts | FF9B3A90 | 1893 | 0 | 0 | 1398 |
| obj_alloc_image | FF9B3C10 | 10510 | 0 | 0 | 764 |

## fade

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fade_step_proc | FF96D700 | 7160 | 0 | 0 | 5035 |
| fade_step_slept | FF96D870 | 56101 | 0 | 0 | 4106 |
| fade_step_done | FF96D8D0 | 7160 | 0 | 0 | 125 |
| fade_palette_step | FF96D900 | 56101 | 0 | 0 | 4393 |
| colour_scale | FF96E990 | 25462 | 0 | 0 | 113 |

## floor

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| floor_draw | FF800000 | 110423 | 0 | 0 | 2145 |
| floor_rows | FF800160 | 110423 | 0 | 0 | 2091 |
| floor_hook_std | FF9622E0 | 110423 | 0 | 0 | 2104 |

## fx

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| blood_drop_fall | FFB12490 | 344 | 0 | 0 | 62 |
| blood_drop_slept | FFB12590 | 17352 | 0 | 0 | 135 |
| human_angled_jump_chk | FF822ED0 | 2755 | 0 | 0 | 42 |
| blood_hit | FFB10E10 | 79 | 0 | 0 | 736 |
| blood_high_kick | FFB11040 | 10 | 0 | 0 | 1310 |
| blood_spray_drop | FFB112B0 | 198 | 0 | 0 | 1498 |
| blood_spray_done | FFB11560 | 198 | 0 | 0 | 442 |
| blood_high_punch | FFB11580 | 6 | 0 | 0 | 1790 |
| blood_high_punch_done | FFB119F0 | 6 | 0 | 0 | 343 |
| blood_drops | FFB11E30 | 15 | 0 | 0 | 800 |
| blood_drop_spawn | FFB11E90 | 216 | 0 | 0 | 196 |
| blood_drop_spawn_flip | FFB11F10 | 15 | 0 | 0 | 192 |
| blood_drop_proc | FFB120F0 | 216 | 0 | 0 | 1122 |
| blood_drop_proc_flip | FFB12160 | 15 | 0 | 0 | 1752 |
| blood_drop_init | FFB122F0 | 231 | 0 | 0 | 793 |
| blood_drop_create | FFB126B0 | 247 | 0 | 0 | 443 |
| blood_drop_create2 | FFB126F0 | 424 | 0 | 0 | 422 |
| blood_drop_landed | FFB12DD0 | 231 | 0 | 0 | 489 |
| blood_drop_splashed | FFB12EF0 | 231 | 0 | 0 | 111 |
| blood_obj_done | FFB12F70 | 671 | 0 | 0 | 419 |
| copy_pos_nudge | FFB12FE0 | 226 | 0 | 0 | 55 |

## hit

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_top_y | FF9BD210 | 2356 | 0 | 0 | 88 |
| obj_bottom_y | FF9BD380 | 2093 | 0 | 0 | 93 |
| obj_left_x | FF9BD500 | 2681 | 0 | 0 | 86 |
| obj_right_x | FF9BD670 | 2155 | 0 | 0 | 101 |
| attack_desc | FFAF23D0 | 2413 | 0 | 0 | 24 |
| hit_motaro_check | FFB009A0 | 1841 | 0 | 0 | 30 |
| opp_blocks | FF9B10B0 | 305 | 0 | 0 | 127 |
| bl_held | FF823120 | 166131 | 0 | 0 | 27 |
| attack_check | FFAFF400 | 1784 | 0 | 0 | 722 |
| attack_hit | FFAFF950 | 227 | 0 | 0 | 697 |
| damage_player | FFB000B0 | 247 | 0 | 0 | 82 |
| damage_player_hooked | FFB00290 | 244 | 0 | 0 | 32 |
| damage_char_hook | FFB003E0 | 244 | 0 | 0 | 15 |
| damage_3_4 | FFB007A0 | not called | | | |
| opp_hit_damage_add | FF9AF330 | 179 | 0 | 0 | 44 |
| opp_handler_p | FF8267E0 | 264 | 0 | 0 | 67 |
| opp_proc_restart | FFAFFD30 | 182 | 0 | 0 | 329 |
| opp_process_set_entry | FF9B8D60 | 231 | 0 | 0 | 47 |
| side_health | FF9B4FE0 | 142 | 0 | 0 | 21 |

## hud

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| hud_pos_init | FF9A3250 | 383508 | 0 | 0 | 33 |

## human

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| human_stand | FF81F920 | 877 | 0 | 0 | 348 |
| human_stand_loop | FF81FA80 | 165131 | 0 | 0 | 166 |
| human_stand_frame | FF81FC00 | 164649 | 0 | 0 | 307 |
| proc_stack_reset | FF9B2200 | 1898 | 0 | 0 | 10 |
| obj_height | FF9AFAA0 | 357 | 0 | 0 | 113 |
| round_end_jump | FF826620 | 169724 | 0 | 0 | 14 |
| is_shang | FF9B5760 | 165112 | 0 | 0 | 17 |
| morph_timeout | FF9B55F0 | 165108 | 0 | 0 | 31 |
| human_walk_left | FF8210B0 | 105 | 0 | 0 | 264 |
| human_walk_right | FF821160 | 139 | 0 | 0 | 285 |
| human_walk_frame | FF821470 | 2755 | 0 | 0 | 360 |
| human_turn_if_needed | FF821670 | 2755 | 0 | 0 | 65 |
| walk_back_params | FFB03610 | 92 | 0 | 0 | 58 |
| walk_fwd_params | FFB03690 | 287 | 0 | 0 | 55 |
| walk_params_get | FFB03750 | 379 | 0 | 0 | 33 |
| human_crouch | FF820000 | 98 | 0 | 0 | 451 |
| crouch_hold | FF820090 | 95 | 0 | 0 | 125 |
| crouch_wait | FF8200E0 | 169 | 0 | 0 | 91 |
| crouch_frame | FF820170 | 169 | 0 | 0 | 366 |
| crouch_turned | FF820220 | not called | | | |
| crouch_release | FF8202E0 | 94 | 0 | 0 | 336 |
| crouch_begin | FF8204B0 | 98 | 0 | 0 | 407 |
| char_anim5_play | FFACA450 | not called | | | |
| back_to_neutral | FF825A10 | 416 | 0 | 0 | 682 |
| fighter_neutral | FF9CD3D0 | 800 | 0 | 0 | 580 |
| attack_check_mark | FF8246F0 | 64 | 0 | 0 | 762 |
| wait_new_press | FF825FC0 | 64 | 0 | 0 | 87 |
| wait_new_press_frame | FF826010 | 64 | 0 | 0 | 586 |
| human_crouch_lk | FF820E10 | not called | | | |
| crouch_lk_done | FF820E80 | not called | | | |
| crouch_lk_slept | FF820F60 | not called | | | |
| crouch_lk_recovered | FF820FE0 | not called | | | |
| anim_play_action0 | FFAC9D90 | not called | | | |
| anim_play_action_combo | FFAC9DA0 | 45 | 0 | 0 | 266 |
| anim_play_action_combo_end | FFAC9E10 | 44 | 0 | 0 | 172 |
| human_jump_up | FF81FD70 | 3 | 0 | 0 | 222 |
| randper_stick_wait | FF822CD0 | 3 | 0 | 0 | 122 |
| randper_stick_slept | FF822E20 | 9 | 0 | 0 | 86 |
| human_jump_up_go | FF81FE30 | 3 | 0 | 0 | 275 |
| jump_up_begin | FFACC540 | 3 | 0 | 0 | 209 |
| land_begin | FFACC720 | 8 | 0 | 0 | 108 |
| land_after_sound | FFACC7B0 | 8 | 0 | 0 | 505 |
| land_slept | FFACC930 | 8 | 0 | 0 | 243 |
| land_done | FFACC9C0 | 8 | 0 | 0 | 9 |
| land_handler_q | FFACCD40 | 41 | 0 | 0 | 199 |

## image

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| image_blit_regs_b | FF8079C0 | 5226 | 0 | 0 | 26 |
| image_blit_regs | FF807A30 | 132560 | 0 | 0 | 24 |
| obj_set_image_keep | FF807AD0 | 6665 | 0 | 0 | 243 |
| obj_set_image | FF807AF0 | 90683 | 0 | 0 | 286 |
| obj_redraw_parts | FF807F00 | 413 | 0 | 0 | 284 |
| image_clip_setup | FF807F70 | 220879 | 0 | 0 | 48 |

## input

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| stick_held_masked | FF823040 | 2755 | 0 | 0 | 35 |
| stick_held | FF8230A0 | 320381 | 0 | 0 | 19 |
| stick_up_held | FF826C60 | 570 | 0 | 0 | 39 |
| stick_left_held | FF826C90 | 570 | 0 | 0 | 37 |
| stick_toward_held | FF826CC0 | not called | | | |
| stick_back_held | FF826D50 | 65 | 0 | 0 | 67 |
| stick_right_held | FF826DB0 | 589 | 0 | 0 | 35 |
| down_held | FF826E50 | 1051 | 0 | 0 | 32 |
| crouch_time_inc | FF8203C0 | 169 | 0 | 0 | 16 |
| stand_up | FF820420 | 94 | 0 | 0 | 236 |
| run_meter_empty | FF821E00 | 39 | 0 | 0 | 43 |
| run_meter_use | FF821EC0 | 180 | 0 | 0 | 50 |
| run_meter_ptrs | FF821FA0 | 219 | 0 | 0 | 23 |
| press_last | FF826140 | 91 | 0 | 0 | 44 |
| press_hist_of_a8 | FF9D88A0 | 175 | 0 | 0 | 22 |
| stick_hist_of_a8 | FF9D8960 | 881 | 0 | 0 | 22 |
| hist_prev | FF9D8820 | 1527 | 0 | 0 | 15 |
| draw_in_front | FF826A80 | 640 | 0 | 0 | 22 |
| draw_behind | FF826B30 | 26 | 0 | 0 | 22 |
| a2_flags_set_8 | FF826BE0 | 228 | 0 | 0 | 18 |
| run_button_ok | FF8219C0 | 2831 | 0 | 0 | 28 |
| edge_distances | FF9B0D20 | 1946 | 0 | 0 | 30 |
| opp_wall_dists | FF9B0D50 | not called | | | |
| char_word | FF9B3F50 | 2216 | 0 | 0 | 17 |
| fighter_stance | FFB03210 | 2062 | 0 | 0 | 125 |

## jump

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fighter_jump0 | FF9B41E0 | 56 | 0 | 0 | 230 |
| fighter_jump | FF9B41F0 | 103 | 0 | 0 | 235 |
| fighter_air_wait | FF9B44F0 | 2705 | 0 | 0 | 86 |
| fighter_air_frame | FF9B4540 | 2697 | 0 | 0 | 96 |
| fighter_air_after_routine | FF9B4590 | 893 | 0 | 0 | 172 |
| fighter_air_after_tick | FF9B45E0 | 2673 | 0 | 0 | 99 |

## misc

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_image_keep_pos | FF953E00 | 6227 | 0 | 0 | 332 |
| nearest_edge | FFB28F30 | 1709 | 0 | 0 | 44 |
| opp_action_stub | FFB3A0F0 | 4161 | 0 | 0 | 20 |
| anim_last_frame | FF9BA150 | 975 | 0 | 0 | 29 |
| obj_kill_class | FF9B71E0 | 809 | 0 | 0 | 973 |
| obj_kill_class_loop | FF9B7330 | 34799 | 0 | 0 | 229 |
| hit_count_inc | FFAEEC70 | 228 | 0 | 0 | 16 |
| hit_history | FFAEF350 | 255 | 0 | 0 | 28 |
| shake_proc | FFB54020 | 2151 | 0 | 0 | 95 |
| shake_slept | FFB540E0 | 2133 | 0 | 0 | 96 |
| die_jmp | FFB54100 | 1555 | 0 | 0 | 111 |
| health_fill_step | FFB47F10 | 10660 | 0 | 0 | 27 |
| special_scan_next | FF9CCEA0 | 973 | 0 | 0 | 222 |
| special_move_scan | FF9CCEC0 | 1456 | 0 | 0 | 284 |
| special_scan_checked | FF9CCFB0 | 81 | 0 | 0 | 94 |
| tower_proj_x_add | FFA87020 | 636 | 0 | 0 | 52 |
| cmos_page_40 | FFB98300 | 18731 | 0 | 0 | 33 |
| back_to_edge | FFB29AC0 | 149 | 0 | 0 | 66 |
| room_behind | FFB29000 | 158 | 0 | 0 | 51 |
| edge_distances_stub | FFB3A030 | 168 | 0 | 0 | 33 |
| move_begin | FF9D92A0 | 591 | 0 | 0 | 265 |
| move_begin_face | FF9D9300 | 597 | 0 | 0 | 175 |
| puff_obj | FFB4EC70 | 1065 | 0 | 0 | 458 |
| puff_random | FFB46AE0 | 192 | 0 | 0 | 1229 |
| obj_offscreen | FFAB5860 | 897 | 0 | 0 | 109 |
| anim_step_sleep | FFAF0EF0 | 293 | 0 | 0 | 248 |
| anim_step_slept | FFAF0F60 | 288 | 0 | 0 | 9 |
| zero_longs_list | FF9B82C0 | 1530 | 0 | 0 | 247 |
| zero_words_list | FF9B8260 | 1530 | 0 | 0 | 80 |
| air_cb_jump_angled | FF822610 | 780 | 0 | 0 | 32 |
| air_cb_called | FF822690 | 212 | 0 | 0 | 9 |
| angled_jump_sound | FF8227E0 | not called | | | |
| side_word | FF9B8320 | 54 | 0 | 0 | 17 |
| anim_step_both | FF9BC5F0 | 130 | 0 | 0 | 160 |
| anim_skip_segments | FF9BA0C0 | 837 | 0 | 0 | 77 |
| char_jump_nz | FF9B3ED0 | 488 | 0 | 0 | 27 |
| process_replace | FF9B6C10 | 343 | 0 | 0 | 246 |
| hit_repeats_one | FFB39E20 | 162 | 0 | 0 | 13 |
| opp_hit_react | FFB294C0 | 408 | 0 | 0 | 35 |
| dark_flash | FF9A98C0 | 226 | 0 | 0 | 21 |
| credits_get | FFB97B20 | 12955 | 0 | 0 | 123 |
| cpu_reset | FFB28BC0 | 188 | 0 | 0 | 176 |
| finish_him_wait | FF812C80 | 92 | 0 | 0 | 96 |
| finish_him_slept | FF812CD0 | 92 | 0 | 0 | 107 |
| call_as_opponent | FF9B9050 | 58 | 0 | 0 | 121 |
| call_as_opponent_back | FF9B90C0 | 58 | 0 | 0 | 20 |
| pop_a8_a13 | FF9B9530 | 157 | 0 | 0 | 18 |
| lk_press_age_opp | FFB39690 | not called | | | |
| cpu_opp_kano_charge | FFB39430 | 161 | 0 | 0 | 23 |
| close_hp_buttons | FF9F7B10 | 189 | 0 | 0 | 60 |
| close_hp_cond_back | FF9F7EB0 | not called | | | |
| react_common | FFAEE630 | 175 | 0 | 0 | 366 |
| react_hist_shift | FFAEE9F0 | 175 | 0 | 0 | 94 |
| jade_df_lk_puff | FFB46600 | 144 | 0 | 0 | 1501 |
| jade_puff_done | FFB466D0 | 144 | 0 | 0 | 636 |
| cpu_hold_range_test | FFB21FF0 | 124 | 0 | 0 | 102 |
| cpu_chance | FFB26F00 | 38 | 0 | 0 | 114 |
| chance_jump_inline | FFB271D0 | 28 | 0 | 0 | 118 |
| cpu_maybe_pause | FFB25720 | 157 | 0 | 0 | 41 |
| cpu_vs_air | FFB225F0 | 192 | 0 | 0 | 55 |
| count_if_1 | FF812330 | 88 | 0 | 0 | 12 |
| back_to_wall | FF9B1B00 | 56 | 0 | 0 | 82 |
| corner_pushback | FFAE9F70 | 50 | 0 | 0 | 106 |
| block_pushback | FFAF0610 | 46 | 0 | 0 | 142 |
| hit_repeats | FFB39CD0 | 27 | 0 | 0 | 148 |
| danger_step | FFB54E90 | 52 | 0 | 0 | 108 |
| danger_slept | FFB54F30 | 50 | 0 | 0 | 9 |
| hit_count_clear | FF9AF220 | 50 | 0 | 0 | 20 |
| thud_sound | FFB58340 | 69 | 0 | 0 | 135 |
| swing_sound_big | FFB584A0 | 41 | 0 | 0 | 134 |
| obj_kill_id | FF9B6B70 | 55 | 0 | 0 | 494 |
| process_find_id | FF9B6D80 | 30 | 0 | 0 | 81 |
| process_kill_transient | FF9B6570 | 25 | 0 | 0 | 160 |

## moves

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| input_hist_push | FF81C5B0 | 1431 | 0 | 0 | 26 |
| held_buttons_of_a8 | FF9D7060 | 1127 | 0 | 0 | 25 |
| move_buttons_ok | FF9D6FA0 | 1082 | 0 | 0 | 46 |
| match_input_seq | FF9CD0B0 | 1082 | 0 | 0 | 168 |

## obj

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_stop | FF96B150 | 2974 | 0 | 0 | 35 |
| fighter_stop | FF822B40 | 2566 | 0 | 0 | 63 |
| set_xvel_want | FF822BA0 | 3402 | 0 | 0 | 19 |
| set_xvel_back | FF9B4700 | 372 | 0 | 0 | 54 |
| set_xvel_toward | FF9B47A0 | 36 | 0 | 0 | 54 |
| obj_set_xy | FF9B2560 | 3644 | 0 | 0 | 17 |
| x_distance | FF825EC0 | 6345 | 0 | 0 | 26 |
| x_distance | FFB3A180 | 6345 | 0 | 0 | 26 |
| x_distance | FFB20B90 | 6345 | 0 | 0 | 26 |
| y_distance | FF825F30 | not called | | | |
| opp_action | FF9AFA50 | 4898 | 0 | 0 | 17 |
| set_on_ground | FF9BD1D0 | 711 | 0 | 0 | 12 |
| char_long | FF9B3E60 | 2352 | 0 | 0 | 18 |
| z_set_51 | FF9B9860 | 27 | 0 | 0 | 14 |
| z_set_4e | FF9B9890 | 2 | 0 | 0 | 12 |
| obj_nudge | FF9BCBA0 | 2405 | 0 | 0 | 42 |
| opp_nudge | FF9B8EA0 | 1 | 0 | 0 | 67 |
| opp_nudge_x | FF9B8E50 | not called | | | |
| opp_stop | FF9B8DB0 | 82 | 0 | 0 | 92 |
| opp_is_right | FF9B4120 | 174718 | 0 | 0 | 25 |
| fighter_grounded | FF9B1510 | 1055 | 0 | 0 | 28 |
| opp_grounded | FF9B1400 | 726 | 0 | 0 | 35 |
| opp_is_human | FF9B1550 | 317 | 0 | 0 | 20 |
| proc_flag0 | FF9B15F0 | 1084 | 0 | 0 | 15 |
| facing_opponent | FF9B1650 | 171792 | 0 | 0 | 51 |
| opp_is_boss | FFB291E0 | 142 | 0 | 0 | 29 |
| eq_either | FF9B2330 | 62 | 0 | 0 | 10 |
| height_above_floor | FF9B4840 | 645 | 0 | 0 | 18 |
| height_above_ground | FF9B48B0 | 54 | 0 | 0 | 20 |
| frames_since_press | FF9B83A0 | 7757 | 0 | 0 | 23 |
| stamp_frame | FF9B84A0 | 37 | 0 | 0 | 22 |
| anim_skip_segment | FF9B9FC0 | 7775 | 0 | 0 | 19 |
| char_anim | FFB02AD0 | 4373 | 0 | 0 | 25 |
| char_anim_alt | FFB02A90 | 220 | 0 | 0 | 27 |
| char_anim_skip | FF9B9F90 | 141 | 0 | 0 | 60 |
| char_anim_alt_skip | FF9B9F50 | 16 | 0 | 0 | 76 |
| set_handler_p | FF826890 | 1283 | 0 | 0 | 33 |
| set_handler_q | FF8268D0 | 918 | 0 | 0 | 31 |
| set_side_handler | FF826900 | 2591 | 0 | 0 | 28 |
| push_off_500 | FFA27460 | not called | | | |
| frame_task_on | FF9B26A0 | 1012 | 0 | 0 | 11 |
| flags_set_half_damage | FF9AFF10 | 18 | 0 | 0 | 21 |
| flags_set_quarter_damage | FF9AFF80 | not called | | | |
| flags_set_free_x | FF9AFFF0 | 4 | 0 | 0 | 21 |
| flags_clr_free_x | FF9B0060 | 1 | 0 | 0 | 21 |
| flags_clr_200 | FF9B00D0 | 371 | 0 | 0 | 20 |
| flags_set_200 | FF9B0130 | 1140 | 0 | 0 | 20 |
| flags_set_4 | FF9B0190 | 667 | 0 | 0 | 20 |
| flags_set_shadow | FF9B01F0 | 5 | 0 | 0 | 20 |
| flags_clr_shadow | FF9B0250 | 21 | 0 | 0 | 20 |
| flags_set_1 | FF9B04F0 | 6247 | 0 | 0 | 20 |
| flags_clr_20 | FF9B05D0 | 42 | 0 | 0 | 20 |
| flags_clr_unhittable | FF9B0710 | 2 | 0 | 0 | 20 |
| flags_set_unhittable | FF9B0770 | 2 | 0 | 0 | 20 |
| flags_set_cam_ground | FF9B07D0 | 2 | 0 | 0 | 20 |
| obj_flip_x | FF9BC6F0 | 1371 | 0 | 0 | 148 |
| face_opponent | FF9B3FB0 | 1323 | 0 | 0 | 57 |
| obj_palette_release | FF968570 | 14694 | 0 | 0 | 98 |
| obj_delete | FF9B6FF0 | 2661 | 0 | 0 | 190 |
| obj_delete_list1 | FF9B7050 | 2 | 0 | 0 | 261 |
| delete_attached_obj | FF9B5FB0 | 2026 | 0 | 0 | 14 |

## objfx

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_step_b | FF9BC0F0 | 84018 | 0 | 0 | 309 |
| anim_play_b | FF9BBDE0 | 11341 | 0 | 0 | 372 |
| anim_play_b_slept | FF9BBE60 | 69647 | 0 | 0 | 406 |
| anim_play_b_done | FF9BBEE0 | 10810 | 0 | 0 | 9 |
| obj_align_to | FF9B5290 | 1713 | 0 | 0 | 81 |
| align_nudge | FFB10930 | 439 | 0 | 0 | 141 |
| set_xvel_forward | FFAB5390 | 766 | 0 | 0 | 32 |
| obj_set_palette | FF9B7690 | 7522 | 0 | 0 | 383 |
| obj_flip_x_parts | FF9BC870 | 413 | 0 | 0 | 311 |

## objlist

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_alloc | FF806E80 | 59977 | 0 | 0 | 101 |
| obj_insert_list1 | FF8070B0 | 45759 | 0 | 0 | 604 |
| obj_insert_list | FF807170 | 5482 | 0 | 0 | 105 |
| obj_insert | FF8071B0 | 8623 | 0 | 0 | 209 |
| obj_insert_a8 | FF9B6660 | 8420 | 0 | 0 | 213 |
| obj_remove_list2 | FF807350 | not called | | | |
| obj_remove_list1 | FF8073B0 | 2 | 0 | 0 | 153 |
| obj_remove_list_a4 | FF807410 | not called | | | |
| obj_remove | FF807440 | 2668 | 0 | 0 | 79 |
| obj_list0_free_flags | FF807650 | not called | | | |
| obj_lists_sort | FF805A70 | 81478809 | 0 | 124 | 398 |
| obj_list_sort | FF805BB0 | 244436509 | 0 | 3401 | 93 |

## palette

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| pal_queue_add | FF968150 | 136758 | 0 | 0 | 232 |
| palette_get | FF968A30 | 64826 | 0 | 0 | 250 |
| palette_get_bg | FF968C50 | 5226 | 0 | 0 | 709 |
| palette_release | FF969050 | 17362 | 0 | 0 | 74 |

## play

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_play_action | FF9BB520 | 348 | 0 | 0 | 235 |
| anim_play | FF9BB540 | 1258 | 0 | 0 | 138 |
| anim_play_stepped | FF9BB570 | 11163 | 0 | 0 | 80 |
| anim_play_slept | FF9BB5D0 | 9890 | 0 | 0 | 82 |
| char_anim_alt_pstk | FF9BB630 | 7 | 0 | 0 | 324 |
| char_anim_pstk | FF9BB6A0 | 99 | 0 | 0 | 226 |
| anim_back_slept | FF9BB7D0 | 232 | 0 | 0 | 155 |
| anim_play_n | FF9BB840 | 8 | 0 | 0 | 241 |
| anim_play_n_stepped | FF9BB8D0 | 40 | 0 | 0 | 94 |
| anim_play_n_slept | FF9BB920 | 40 | 0 | 0 | 194 |

## process

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| process_kill | FF969C10 | 1119 | 0 | 0 | 114 |
| process_create | FF969DD0 | 20684 | 0 | 0 | 83 |
| process_kill_class | FF969FA0 | 2095 | 0 | 0 | 149 |
| process_kill_id | FF9B6BC0 | 695 | 0 | 0 | 172 |
| process_find | FF96A170 | 80546 | 0 | 0 | 109 |
| process_set_entry | FF9B6980 | 1157 | 0 | 0 | 39 |
| process_sleep | FF9697F0 | 1180811 | 0 | 0 | 85 |
| process_sleep_a7 | FF969800 | 1181800 | 0 | 0 | 82 |
| process_die | FF969950 | 15307 | 0 | 0 | 108 |
| process_main_dispatch | FF9697A0 | 383381 | 0 | 0 | 63 |

## push

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fighter_push_proc | FF96EBE0 | 110442 | 0 | 0 | 102 |
| fighter_push_frame | FF96EC30 | 110312 | 0 | 0 | 443 |
| push_overlap | FF96F8B0 | 220625 | 0 | 0 | 110 |
| fighters_overlap | FF96F760 | 110312 | 0 | 0 | 43 |
| obj_x_add_a5 | FF96F700 | 142 | 0 | 0 | 16 |
| fighter_clamp_x | FF805810 | 220872 | 0 | 0 | 25 |

## random

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| random_bits | FF96A4D0 | 389879 | 0 | 0 | 39 |
| random | FF96A630 | 6320 | 0 | 0 | 80 |
| random_signed | FF96A6C0 | 1966 | 0 | 0 | 107 |
| random_permille | FF96A770 | 181 | 0 | 0 | 96 |
| random_range | FF9AF680 | 1884 | 0 | 0 | 94 |

## react

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| react_stop_if_over | FFAF1DD0 | 87 | 0 | 0 | 21 |
| react_recover_22 | FFAF1480 | 21 | 0 | 0 | 605 |
| react_recover | FFAF14B0 | 45 | 0 | 0 | 558 |
| react_recover_frame | FFAF16D0 | 1039 | 0 | 0 | 214 |
| react_recover_done | FFAF18B0 | 43 | 0 | 0 | 3 |
| react_to_neutral | FFAF2300 | 131 | 0 | 0 | 612 |
| blood_effect | FFB0DF70 | 121 | 0 | 0 | 124 |
| pick_random_inline2 | FFB58140 | 15 | 0 | 0 | 133 |
| sound_group_6 | FFAF2330 | 81 | 0 | 0 | 205 |
| react_low_punch | FFAE9A50 | 30 | 0 | 0 | 3 |
| react_low_punch_counted | FFAE9A70 | 30 | 0 | 0 | 10 |
| react_low_punch_begun | FFAE9B00 | 24 | 0 | 0 | 211 |
| react_low_punch_sounded | FFAE9B60 | 24 | 0 | 0 | 4 |
| react_low_punch_counted2 | FFAE9B90 | 24 | 0 | 0 | 12 |
| react_low_punch_anim | FFAE9C30 | 24 | 0 | 0 | 10 |
| react_low_punch_done | FFAE9CE0 | not called | | | |
| react_sweep | FFAE8BB0 | 21 | 0 | 0 | 8 |
| react_sweep_begun | FFAE8C20 | 21 | 0 | 0 | 4 |
| react_sweep_sounded | FFAE8C50 | 21 | 0 | 0 | 209 |
| react_sweep_fall | FFAE8C90 | 22 | 0 | 0 | 11 |
| react_sweep_down | FFAE8D30 | 21 | 0 | 0 | 3 |
| react_sweep_shaken | FFAE8D50 | 21 | 0 | 0 | 226 |
| react_sweep_cpu | FFAE8E10 | not called | | | |
| react_sweep_cpu_1 | FFAE8E70 | not called | | | |
| react_sweep_cpu_2 | FFAE8EC0 | not called | | | |
| react_sweep_cpu_3 | FFAE8EF0 | not called | | | |
| react_sweep_cpu_4 | FFAE8F40 | not called | | | |
| react_sweep_cpu_5 | FFAE8F70 | not called | | | |
| react_sweep_cpu_done | FFAE8FC0 | not called | | | |
| react_sweep_get_up | FFAE9050 | 21 | 0 | 0 | 632 |
| react_high_punch | FFAE97D0 | 8 | 0 | 0 | 3 |
| react_high_punch_counted | FFAE97F0 | 8 | 0 | 0 | 10 |
| react_high_punch_begun | FFAE9880 | 6 | 0 | 0 | 211 |
| react_high_punch_sounded | FFAE98E0 | 6 | 0 | 0 | 4 |
| react_high_punch_counted2 | FFAE9910 | 6 | 0 | 0 | 150 |
| react_high_punch_done | FFAE9A30 | 6 | 0 | 0 | 354 |
| react_low_kick | FFADD070 | 7 | 0 | 0 | 4 |
| react_low_kick_sounded | FFADD0A0 | 7 | 0 | 0 | 204 |
| react_low_kick_begun | FFADD140 | 7 | 0 | 0 | 67 |
| react_low_kick_anim | FFADD200 | 7 | 0 | 0 | 10 |
| react_low_kick_done | FFADD2B0 | 7 | 0 | 0 | 721 |
| react_f_lk | FFAE85A0 | 11 | 0 | 0 | 4 |
| react_f_lk_sounded | FFAE85D0 | 27 | 0 | 0 | 338 |
| react_f_lk_shaken | FFAE86A0 | 27 | 0 | 0 | 8 |
| react_f_lk_begun | FFAE8710 | 26 | 0 | 0 | 106 |
| react_f_lk_done | FFAE8840 | 12 | 0 | 0 | 349 |

## render

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fighter_shadow | FF801480 | 220731 | 0 | 0 | 5992 |

## sound

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| sound_call | FFB58650 | 2253 | 0 | 0 | 88 |
| char_sound | FFB5A5F0 | 352 | 0 | 0 | 90 |
| opp_char_sound | FFB5A6C0 | 14 | 0 | 0 | 131 |
| char_sound_random | FFB5A7B0 | not called | | | |
| sound_slots_clear | FFB594D0 | 1522 | 0 | 0 | 130 |
| pick_random_inline | FFB58550 | 859 | 0 | 0 | 129 |
| attack_sound | FFB583F0 | 63 | 0 | 0 | 133 |
| sound_group_table | FFB567C0 | 365 | 0 | 0 | 14 |
| sound_group_pick | FFB56560 | 365 | 0 | 0 | 197 |
| sound_group_done | FFB56710 | 365 | 0 | 0 | 26 |

## specials

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| ermac_hk | FF9CF620 | not called | | | |
| ermac_lk | FF9CF670 | not called | | | |
| ermac_hp | FF9CF6C0 | not called | | | |
| ermac_lp | FF9CF710 | not called | | | |
| ermac_bl | FF9CF760 | not called | | | |
| scorpion_hp | FF9CF7B0 | 1 | 0 | 0 | 258 |
| scorpion_lp | FF9CF800 | 2 | 0 | 0 | 375 |
| scorpion_bl | FF9CF850 | 1 | 0 | 0 | 105 |
| scorpion_hk | FF9CF8A0 | not called | | | |
| scorpion_lk | FF9CF8F0 | not called | | | |
| scorpion_run | FF9CF940 | not called | | | |
| reptile_hp | FF9CF990 | 5 | 0 | 0 | 375 |
| reptile_lp | FF9CF9E0 | 7 | 0 | 0 | 325 |
| reptile_bl | FF9CFA30 | 6 | 0 | 0 | 105 |
| reptile_lk | FF9CFA80 | 4 | 0 | 0 | 212 |
| reptile_hk | FF9CFAD0 | 1 | 0 | 0 | 273 |
| kitana_lp | FF9CFB20 | 33 | 0 | 0 | 518 |
| kitana_hp | FF9CFB70 | 172 | 0 | 0 | 723 |
| kitana_hk | FF9CFBC0 | 22 | 0 | 0 | 567 |
| kitana_lk | FF9CFC10 | 1 | 0 | 0 | 520 |
| kitana_run | FF9CFC60 | not called | | | |
| mileena_lk | FF9CFCB0 | not called | | | |
| mileena_hk | FF9CFD00 | not called | | | |
| mileena_hp | FF9CFD50 | not called | | | |
| mileena_lp | FF9CFDA0 | not called | | | |
| mileena_hp_up | FF9CFDF0 | not called | | | |
| jade_hp | FF9CFE40 | 1 | 0 | 0 | 273 |
| jade_lp | FF9CFE90 | 2 | 0 | 0 | 409 |
| jade_run | FF9CFEE0 | 1 | 0 | 0 | 520 |
| jade_lk | FF9CFF30 | 2 | 0 | 0 | 507 |
| jade_hk | FF9CFF80 | 1 | 0 | 0 | 258 |
| sheeva_bl | FF9CFFD0 | 1 | 0 | 0 | 172 |
| sheeva_hk_up | FF9D0020 | 2 | 0 | 0 | 308 |
| sheeva_lp | FF9D0070 | 2 | 0 | 0 | 422 |
| sheeva_hk | FF9D00C0 | 2 | 0 | 0 | 279 |
| sheeva_up | FF9D0110 | 1 | 0 | 0 | 258 |
| sheeva_hp | FF9D0160 | 2 | 0 | 0 | 266 |
| liukang_down | FF9D01B0 | not called | | | |
| liukang_up | FF9D0200 | not called | | | |
| liukang_bl | FF9D0250 | 2 | 0 | 0 | 301 |
| liukang_lk | FF9D02A0 | 4 | 0 | 0 | 324 |
| liukang_hp | FF9D02F0 | 1 | 0 | 0 | 289 |
| liukang_lp | FF9D0340 | 1 | 0 | 0 | 289 |
| liukang_hk | FF9D0390 | 1 | 0 | 0 | 289 |
| liukang_lk_up | FF9D03E0 | 4 | 0 | 0 | 105 |
| shangtsung_hp_up | FF9D0430 | 4 | 0 | 0 | 304 |
| shangtsung_lp_up | FF9D0480 | 4 | 0 | 0 | 529 |
| shangtsung_lk_up | FF9D04D0 | 2 | 0 | 0 | 308 |
| shangtsung_run | FF9D0520 | 9 | 0 | 0 | 850 |
| shangtsung_hk | FF9D0570 | 4 | 0 | 0 | 662 |
| shangtsung_lk | FF9D05C0 | 2 | 0 | 0 | 416 |
| shang_up | FF9D0610 | 7 | 0 | 0 | 533 |
| shangtsung_hp | FF9D07E0 | 4 | 0 | 0 | 627 |
| kabal_up | FF9D0880 | not called | | | |
| kabal_hk | FF9D08D0 | 1 | 0 | 0 | 573 |
| kabal_bl | FF9D0920 | 2 | 0 | 0 | 309 |
| kabal_run | FF9D0970 | 1 | 0 | 0 | 284 |
| kabal_lk | FF9D09C0 | 1 | 0 | 0 | 258 |
| kabal_hp | FF9D0A30 | 1 | 0 | 0 | 273 |
| kabal_hp_up | FF9D0A80 | 1 | 0 | 0 | 293 |
| smoke_lk | FF9D0AD0 | 2 | 0 | 0 | 375 |
| smoke_up | FF9D0B20 | 2 | 0 | 0 | 334 |
| smoke_down | FF9D0B70 | 1 | 0 | 0 | 345 |
| smoke_hk | FF9D0BC0 | not called | | | |
| smoke_run | FF9D0C10 | 1 | 0 | 0 | 273 |
| smoke_lp | FF9D0C60 | 1 | 0 | 0 | 258 |
| kano_lp | FF9D0FA0 | 1 | 0 | 0 | 289 |
| kano_hk | FF9D0FF0 | 1 | 0 | 0 | 300 |
| kano_lp_up | FF9D1040 | 1 | 0 | 0 | 362 |
| sonya_down | FF9D1090 | 2 | 0 | 0 | 340 |
| sonya_run | FF9D10E0 | not called | | | |
| sonya_lp_up | FF9D1130 | 1 | 0 | 0 | 346 |
| sonya_lk | FF9D1180 | not called | | | |
| sonya_hp | FF9D1340 | 1 | 0 | 0 | 273 |
| sindel_up | FF9D1810 | not called | | | |
| sindel_bl | FF9D1860 | not called | | | |
| sindel_lp | FF9D18B0 | 3 | 0 | 0 | 418 |
| sindel_hp | FF9D1C40 | 3 | 0 | 0 | 283 |
| kunglao_lk | FF9D1C90 | 2 | 0 | 0 | 402 |
| kunglao_bl | FF9D1CE0 | 1 | 0 | 0 | 172 |
| kunglao_down | FF9D1D30 | 5 | 0 | 0 | 310 |
| kunglao_hp | FF9D1D80 | 1 | 0 | 0 | 259 |
| kunglao_run | FF9D1DD0 | 1 | 0 | 0 | 284 |
| button_run_up_common | FF9D2670 | 27 | 0 | 0 | 300 |
| jax_lk | FF9D4340 | 4 | 0 | 0 | 346 |
| jax_bl_up | FF9D4650 | not called | | | |
| jax_lp_up | FF9D46A0 | 4 | 0 | 0 | 313 |
| jax_hp | FF9D46F0 | 2 | 0 | 0 | 388 |
| jax_lp | FF9D4740 | 4 | 0 | 0 | 321 |
| jax_hk | FF9D4790 | 1 | 0 | 0 | 258 |
| kano_hp | FF9D4BA0 | 2 | 0 | 0 | 385 |
| kano_lk | FF9D4BF0 | 5 | 0 | 0 | 281 |
| kano_hp_up | FF9D4E00 | 2 | 0 | 0 | 310 |
| nightwolf_bl | FF9D4E50 | 1 | 0 | 0 | 285 |
| nightwolf_down | FF9D4EA0 | 2 | 0 | 0 | 561 |
| nightwolf_hp | FF9D4EF0 | 1 | 0 | 0 | 273 |
| nightwolf_hp_up | FF9D4F40 | 1 | 0 | 0 | 293 |
| nightwolf_lp | FF9D4F90 | 1 | 0 | 0 | 273 |
| nightwolf_lk | FF9D4FE0 | 1 | 0 | 0 | 258 |
| nightwolf_hk | FF9D5030 | 1 | 0 | 0 | 299 |
| humansmoke_lp | FF9D5080 | not called | | | |
| humansmoke_hk | FF9D50D0 | not called | | | |
| classicsz_hp | FF9D5120 | not called | | | |
| classicsz_lp | FF9D5170 | not called | | | |
| classicsz_lk | FF9D51C0 | not called | | | |
| classicsz_bl | FF9D5210 | not called | | | |
| subzero_run | FF9D5260 | not called | | | |
| subzero_up | FF9D52B0 | not called | | | |
| subzero_hk | FF9D5300 | 1 | 0 | 0 | 310 |
| stryker_bl | FF9D59A0 | 2 | 0 | 0 | 394 |
| stryker_lk | FF9D59F0 | 1 | 0 | 0 | 570 |
| stryker_hk | FF9D5A40 | 3 | 0 | 0 | 422 |
| stryker_lp | FF9D5A90 | 3 | 0 | 0 | 351 |
| stryker_hp | FF9D5AE0 | 3 | 0 | 0 | 411 |
| cyrax_up | FF9D5B30 | not called | | | |
| cyrax_down | FF9D5B80 | 7 | 0 | 0 | 339 |
| sektor_hk | FF9D5BD0 | not called | | | |
| sektor_bl | FF9D5C20 | not called | | | |
| cyrax_run | FF9D5C70 | 2 | 0 | 0 | 415 |
| cyrax_hp | FF9D5CC0 | 2 | 0 | 0 | 516 |
| sektor_down | FF9D6A90 | 2 | 0 | 0 | 423 |
| sektor_up | FF9D6AE0 | not called | | | |
| cyrax_lk | FF9D6D20 | 5 | 0 | 0 | 218 |

## stats

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| cmos_stat_addr | FFB8FDF0 | 106334 | 0 | 0 | 59 |
| cmos_stat_checksum_ok | FFB8FEF0 | 42559 | 0 | 0 | 341 |
| cmos_stat_sum_put | FFB900C0 | 21216 | 0 | 0 | 173 |
| cmos_stat_sum_fix | FFB90190 | 21216 | 0 | 0 | 558 |
| cmos_stat_get | FFB90260 | 21343 | 0 | 0 | 663 |
| cmos_stat_set | FFB903A0 | 21216 | 0 | 0 | 858 |
| cmos_stats_clear | FFB904A0 | not called | | | |
| cmos_stat_set_plain | FFB90590 | not called | | | |
| cmos_stat_add | FFB90640 | 21216 | 0 | 0 | 1609 |
| cmos_stat_inc | FFB90750 | 20589 | 0 | 0 | 1634 |
| audit_time_tick | FFB99180 | 383381 | 0 | 0 | 136 |
| process_main_loop | FF969610 | 383504 | 0 | 0 | 3 |
| process_main_idle | FF969640 | 81478681 | 0 | 373919 | 423 |

## tower

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| tower_item_place | FFA86430 | 1744 | 0 | 0 | 720 |

638 rewrites; 558 called and matching in this run.
