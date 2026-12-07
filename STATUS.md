# Status

Checked with `umk3 natcheck ... 600000000 --bot (a bot-played Novice tower, ~14700 frames)`.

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
| jump_attack_air | FFACBF70 | 22 | 0 | 0 | 155 |
| jump_attack_wait | FFACC050 | 416 | 0 | 0 | 95 |
| jump_attack_frame | FFACC0A0 | 415 | 0 | 0 | 646 |
| jump_attack_landed | FFACC460 | 9 | 0 | 0 | 12 |

## anim

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_set_frame | FF9BA1A0 | 5460 | 0 | 0 | 136 |
| anim_step | FF9BA590 | 6463 | 0 | 0 | 129 |
| char_anim_step | FF9BA4A0 | 13 | 0 | 0 | 87 |
| anim_set_rate | FF9BBB00 | 1517 | 0 | 0 | 17 |
| anim_tick | FF9BBCB0 | 22345 | 0 | 0 | 37 |

## attack

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| throw_try | FF825520 | 13 | 0 | 0 | 208 |
| throw_try_tail | FF825780 | 7 | 0 | 0 | 202 |
| human_lp | FF824760 | 13 | 0 | 0 | 386 |
| human_lp_swing | FF824860 | 3 | 0 | 0 | 255 |
| human_lp_swung | FF8249E0 | 3 | 0 | 0 | 839 |
| human_lp_pressed | FF824B30 | 3 | 0 | 0 | 7 |
| human_close_kick | FF825D90 | 12 | 0 | 0 | 89 |
| human_hk | FF8261A0 | 12 | 0 | 0 | 200 |
| human_lk | FF826330 | not called | | | |
| human_close_hp | FF8253F0 | 26 | 0 | 0 | 75 |
| human_hp | FF823BB0 | 26 | 0 | 0 | 248 |
| human_hp_swing | FF823C70 | 11 | 0 | 0 | 257 |
| human_hp_swung | FF823DF0 | 11 | 0 | 0 | 1049 |
| human_hp_pressed | FF823F00 | 11 | 0 | 0 | 7 |

## bg

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| bg_block_search | FF9669A0 | 7751 | 0 | 0 | 94 |
| bg_layer_stream | FF966C60 | 7751 | 0 | 0 | 739 |
| bg_modules_spawn | FF966E80 | 7751 | 0 | 0 | 360 |
| bg_module_spawn | FF967250 | 7751 | 0 | 0 | 280 |
| bg_block_obj | FF967840 | 223 | 0 | 0 | 985 |
| bg_cull | FF967DA0 | 38361 | 0 | 0 | 116 |

## camera

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| camera_proc | FF948800 | 5 | 0 | 0 | 87 |
| camera_start | FF948860 | 5 | 0 | 0 | 125 |
| camera_frame | FF9488E0 | 11424 | 0 | 0 | 245 |
| camera_after_layers | FF949050 | 1553 | 0 | 0 | 169 |
| camera_y_track | FF9490E0 | 11424 | 0 | 0 | 73 |
| camera_speeds_clear | FF94B110 | 9904 | 0 | 0 | 35 |
| world_scroll | FF9A2E20 | 11552 | 0 | 0 | 43 |
| run_meter_tick | FF8191E0 | 29022 | 0 | 0 | 38 |
| bar_follow | FF8192B0 | 58044 | 0 | 0 | 23 |
| sound_slot_play | FFB59570 | not called | | | |
| sound_slot_timers | FFB59A20 | 14511 | 0 | 0 | 49 |
| sound_slot_timers_1 | FFB59B40 | not called | | | |
| sound_slot_timers_2 | FFB59CA0 | not called | | | |
| sound_slot_timers_3 | FFB59E00 | not called | | | |

## cmos

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| cmos_page | FFB91A40 | 6269 | 0 | 0 | 7 |
| cmos_page_adj | FFB910C0 | 157 | 0 | 0 | 33 |
| cmos_page_0 | FFB91160 | 1555 | 0 | 0 | 43 |
| nop_a0 | FFB91530 | 3 | 0 | 0 | 16 |
| nop_a0 | FFB91570 | 3 | 0 | 0 | 16 |
| cmos_peek_byte | FFB91A50 | 27116 | 0 | 0 | 13 |
| cmos_poke_byte | FFB91AA0 | 4602 | 0 | 0 | 9 |
| cmos_read_byte | FFB91AF0 | 23093 | 0 | 0 | 26 |
| cmos_read_word | FFB91B50 | 3303 | 0 | 0 | 83 |
| cmos_read_word_next | FFB91C70 | 842 | 0 | 0 | 96 |
| cmos_read_long | FFB91CD0 | 842 | 0 | 0 | 223 |
| cmos_poke_byte_next | FFB91E50 | 2298 | 0 | 0 | 21 |
| cmos_write_word | FFB91EA0 | 2298 | 0 | 0 | 76 |
| cmos_write_word_next | FFB91F60 | 765 | 0 | 0 | 88 |
| cmos_write_long | FFB91FB0 | 765 | 0 | 0 | 212 |
| adj_checksum_ok | FFB908E0 | 77 | 0 | 0 | 6040 |
| adj_fix_checksum | FFB90AB0 | not called | | | |
| adj_addr | FFB90E50 | 77 | 0 | 0 | 69 |
| adj_get | FFB90B90 | 76 | 0 | 0 | 6426 |
| adj_set | FFB90D20 | 1 | 0 | 0 | 398 |

## combo

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| combo_end | FF9AECE0 | 842 | 0 | 0 | 164 |
| combo_end_tail | FF9AEF90 | 842 | 0 | 0 | 74 |
| spawn_misc_proc | FFB3B6C0 | 36 | 0 | 0 | 97 |
| flags_200_by_char | FFB041B0 | 852 | 0 | 0 | 35 |
| fighter_palette | FFB04340 | 1352 | 0 | 0 | 15 |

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

## fade

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fade_step_proc | FF96D700 | 160 | 0 | 0 | 5817 |
| fade_step_slept | FF96D870 | 976 | 0 | 0 | 4776 |
| fade_step_done | FF96D8D0 | 160 | 0 | 0 | 122 |
| fade_palette_step | FF96D900 | 976 | 0 | 0 | 5371 |
| colour_scale | FF96E990 | 462 | 0 | 0 | 113 |

## floor

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| floor_draw | FF800000 | 11552 | 0 | 0 | 1999 |
| floor_rows | FF800160 | 11552 | 0 | 0 | 1945 |
| floor_hook_std | FF9622E0 | 11552 | 0 | 0 | 1958 |

## fx

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| blood_drop_fall | FFB12490 | 208 | 0 | 0 | 62 |
| blood_drop_slept | FFB12590 | 11979 | 0 | 0 | 137 |
| human_angled_jump_chk | FF822ED0 | 2493 | 0 | 0 | 42 |

## hit

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_top_y | FF9BD210 | 932 | 0 | 0 | 90 |
| obj_bottom_y | FF9BD380 | 577 | 0 | 0 | 95 |
| obj_left_x | FF9BD500 | 636 | 0 | 0 | 93 |
| obj_right_x | FF9BD670 | 610 | 0 | 0 | 103 |
| attack_desc | FFAF23D0 | 561 | 0 | 0 | 24 |
| hit_motaro_check | FFB009A0 | 577 | 0 | 0 | 31 |
| opp_blocks | FF9B10B0 | 175 | 0 | 0 | 121 |
| bl_held | FF823120 | 946 | 0 | 0 | 27 |
| attack_check | FFAFF400 | 542 | 0 | 0 | 827 |
| attack_hit | FFAFF950 | 175 | 0 | 0 | 691 |
| damage_player | FFB000B0 | 193 | 0 | 0 | 82 |
| damage_player_hooked | FFB00290 | 190 | 0 | 0 | 33 |
| damage_char_hook | FFB003E0 | 190 | 0 | 0 | 15 |
| damage_3_4 | FFB007A0 | not called | | | |
| opp_hit_damage_add | FF9AF330 | 127 | 0 | 0 | 44 |
| opp_handler_p | FF8267E0 | 211 | 0 | 0 | 67 |
| opp_proc_restart | FFAFFD30 | 130 | 0 | 0 | 361 |
| opp_process_set_entry | FF9B8D60 | 174 | 0 | 0 | 47 |
| side_health | FF9B4FE0 | 48 | 0 | 0 | 21 |

## hud

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| hud_pos_init | FF9A3250 | 14516 | 0 | 0 | 33 |

## human

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| human_stand | FF81F920 | 290 | 0 | 0 | 347 |
| human_stand_loop | FF81FA80 | 427 | 0 | 0 | 160 |
| human_stand_frame | FF81FC00 | 308 | 0 | 0 | 171 |
| proc_stack_reset | FF9B2200 | 971 | 0 | 0 | 10 |
| obj_height | FF9AFAA0 | 355 | 0 | 0 | 114 |
| round_end_jump | FF826620 | 4714 | 0 | 0 | 14 |
| is_shang | FF9B5760 | 642 | 0 | 0 | 19 |
| morph_timeout | FF9B55F0 | 638 | 0 | 0 | 31 |
| human_walk_left | FF8210B0 | 49 | 0 | 0 | 297 |
| human_walk_right | FF821160 | 64 | 0 | 0 | 288 |
| human_walk_frame | FF821470 | 2493 | 0 | 0 | 360 |
| human_turn_if_needed | FF821670 | 2493 | 0 | 0 | 65 |
| walk_back_params | FFB03610 | 36 | 0 | 0 | 58 |
| walk_fwd_params | FFB03690 | 212 | 0 | 0 | 55 |
| walk_params_get | FFB03750 | 248 | 0 | 0 | 33 |
| human_crouch | FF820000 | 47 | 0 | 0 | 465 |
| crouch_hold | FF820090 | 50 | 0 | 0 | 128 |
| crouch_wait | FF8200E0 | 124 | 0 | 0 | 93 |
| crouch_frame | FF820170 | 124 | 0 | 0 | 330 |
| crouch_turned | FF820220 | not called | | | |
| crouch_release | FF8202E0 | 49 | 0 | 0 | 340 |
| crouch_begin | FF8204B0 | 47 | 0 | 0 | 421 |
| char_anim5_play | FFACA450 | not called | | | |
| back_to_neutral | FF825A10 | 229 | 0 | 0 | 681 |
| fighter_neutral | FF9CD3D0 | 463 | 0 | 0 | 550 |
| attack_check_mark | FF8246F0 | 47 | 0 | 0 | 784 |
| wait_new_press | FF825FC0 | 49 | 0 | 0 | 90 |
| wait_new_press_frame | FF826010 | 49 | 0 | 0 | 510 |
| human_crouch_lk | FF820E10 | not called | | | |
| crouch_lk_done | FF820E80 | not called | | | |
| crouch_lk_slept | FF820F60 | not called | | | |
| crouch_lk_recovered | FF820FE0 | not called | | | |
| anim_play_action0 | FFAC9D90 | not called | | | |
| anim_play_action_combo | FFAC9DA0 | 43 | 0 | 0 | 268 |
| anim_play_action_combo_end | FFAC9E10 | 42 | 0 | 0 | 173 |
| human_jump_up | FF81FD70 | not called | | | |
| randper_stick_wait | FF822CD0 | not called | | | |
| randper_stick_slept | FF822E20 | not called | | | |
| human_jump_up_go | FF81FE30 | not called | | | |
| jump_up_begin | FFACC540 | not called | | | |
| land_begin | FFACC720 | not called | | | |
| land_after_sound | FFACC7B0 | not called | | | |
| land_slept | FFACC930 | not called | | | |
| land_done | FFACC9C0 | not called | | | |
| land_handler_q | FFACCD40 | 33 | 0 | 0 | 203 |

## image

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| image_blit_regs_b | FF8079C0 | 223 | 0 | 0 | 26 |
| image_blit_regs | FF807A30 | 14147 | 0 | 0 | 24 |
| obj_set_image_keep | FF807AD0 | 6279 | 0 | 0 | 305 |
| obj_set_image | FF807AF0 | 13956 | 0 | 0 | 292 |
| obj_redraw_parts | FF807F00 | 20 | 0 | 0 | 287 |
| image_clip_setup | FF807F70 | 27553 | 0 | 0 | 48 |

## input

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| stick_held_masked | FF823040 | 2493 | 0 | 0 | 35 |
| stick_held | FF8230A0 | 7625 | 0 | 0 | 19 |
| stick_up_held | FF826C60 | not called | | | |
| stick_left_held | FF826C90 | not called | | | |
| stick_toward_held | FF826CC0 | not called | | | |
| stick_back_held | FF826D50 | 49 | 0 | 0 | 67 |
| stick_right_held | FF826DB0 | 19 | 0 | 0 | 35 |
| down_held | FF826E50 | 757 | 0 | 0 | 32 |
| crouch_time_inc | FF8203C0 | 124 | 0 | 0 | 16 |
| stand_up | FF820420 | 49 | 0 | 0 | 239 |
| run_meter_empty | FF821E00 | 37 | 0 | 0 | 45 |
| run_meter_use | FF821EC0 | 180 | 0 | 0 | 50 |
| run_meter_ptrs | FF821FA0 | 217 | 0 | 0 | 25 |
| press_last | FF826140 | 72 | 0 | 0 | 44 |
| press_hist_of_a8 | FF9D88A0 | 72 | 0 | 0 | 22 |
| stick_hist_of_a8 | FF9D8960 | 594 | 0 | 0 | 22 |
| hist_prev | FF9D8820 | 829 | 0 | 0 | 15 |
| draw_in_front | FF826A80 | 281 | 0 | 0 | 22 |
| draw_behind | FF826B30 | 24 | 0 | 0 | 22 |
| a2_flags_set_8 | FF826BE0 | 175 | 0 | 0 | 18 |
| run_button_ok | FF8219C0 | 2606 | 0 | 0 | 28 |
| edge_distances | FF9B0D20 | 1939 | 0 | 0 | 30 |
| opp_wall_dists | FF9B0D50 | not called | | | |
| char_word | FF9B3F50 | 569 | 0 | 0 | 17 |
| fighter_stance | FFB03210 | 465 | 0 | 0 | 130 |

## jump

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fighter_jump0 | FF9B41E0 | 35 | 0 | 0 | 238 |
| fighter_jump | FF9B41F0 | 71 | 0 | 0 | 255 |
| fighter_air_wait | FF9B44F0 | 1860 | 0 | 0 | 93 |
| fighter_air_frame | FF9B4540 | 1855 | 0 | 0 | 95 |
| fighter_air_after_routine | FF9B4590 | 758 | 0 | 0 | 178 |
| fighter_air_after_tick | FF9B45E0 | 1833 | 0 | 0 | 107 |

## moves

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| input_hist_push | FF81C5B0 | 759 | 0 | 0 | 26 |
| held_buttons_of_a8 | FF9D7060 | 610 | 0 | 0 | 25 |
| move_buttons_ok | FF9D6FA0 | 610 | 0 | 0 | 46 |
| match_input_seq | FF9CD0B0 | 610 | 0 | 0 | 194 |

## obj

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_stop | FF96B150 | 1724 | 0 | 0 | 35 |
| fighter_stop | FF822B40 | 1516 | 0 | 0 | 66 |
| set_xvel_want | FF822BA0 | 2016 | 0 | 0 | 24 |
| set_xvel_back | FF9B4700 | 232 | 0 | 0 | 60 |
| set_xvel_toward | FF9B47A0 | 19 | 0 | 0 | 65 |
| obj_set_xy | FF9B2560 | 119 | 0 | 0 | 17 |
| x_distance | FF825EC0 | 3043 | 0 | 0 | 29 |
| x_distance | FFB3A180 | 3043 | 0 | 0 | 29 |
| x_distance | FFB20B90 | 3043 | 0 | 0 | 29 |
| y_distance | FF825F30 | not called | | | |
| opp_action | FF9AFA50 | 4172 | 0 | 0 | 17 |
| set_on_ground | FF9BD1D0 | 321 | 0 | 0 | 12 |
| char_long | FF9B3E60 | 555 | 0 | 0 | 18 |
| z_set_51 | FF9B9860 | not called | | | |
| z_set_4e | FF9B9890 | not called | | | |
| obj_nudge | FF9BCBA0 | 732 | 0 | 0 | 42 |
| opp_nudge | FF9B8EA0 | not called | | | |
| opp_nudge_x | FF9B8E50 | not called | | | |
| opp_stop | FF9B8DB0 | 71 | 0 | 0 | 92 |
| opp_is_right | FF9B4120 | 8553 | 0 | 0 | 25 |
| fighter_grounded | FF9B1510 | 597 | 0 | 0 | 29 |
| opp_grounded | FF9B1400 | 443 | 0 | 0 | 35 |
| opp_is_human | FF9B1550 | 185 | 0 | 0 | 20 |
| proc_flag0 | FF9B15F0 | 1029 | 0 | 0 | 15 |
| facing_opponent | FF9B1650 | 6718 | 0 | 0 | 52 |
| opp_is_boss | FFB291E0 | 21 | 0 | 0 | 29 |
| eq_either | FF9B2330 | 62 | 0 | 0 | 10 |
| height_above_floor | FF9B4840 | not called | | | |
| height_above_ground | FF9B48B0 | 8 | 0 | 0 | 20 |
| frames_since_press | FF9B83A0 | not called | | | |
| stamp_frame | FF9B84A0 | not called | | | |
| anim_skip_segment | FF9B9FC0 | 2740 | 0 | 0 | 23 |
| char_anim | FFB02AD0 | 1661 | 0 | 0 | 25 |
| char_anim_alt | FFB02A90 | 17 | 0 | 0 | 27 |
| char_anim_skip | FF9B9F90 | 76 | 0 | 0 | 62 |
| char_anim_alt_skip | FF9B9F50 | not called | | | |
| set_handler_p | FF826890 | 727 | 0 | 0 | 33 |
| set_handler_q | FF8268D0 | 323 | 0 | 0 | 31 |
| set_side_handler | FF826900 | 1141 | 0 | 0 | 28 |
| push_off_500 | FFA27460 | not called | | | |
| frame_task_on | FF9B26A0 | 12 | 0 | 0 | 11 |
| flags_set_half_damage | FF9AFF10 | 11 | 0 | 0 | 21 |
| flags_set_quarter_damage | FF9AFF80 | not called | | | |
| flags_set_free_x | FF9AFFF0 | 3 | 0 | 0 | 21 |
| flags_clr_free_x | FF9B0060 | not called | | | |
| flags_clr_200 | FF9B00D0 | 155 | 0 | 0 | 20 |
| flags_set_200 | FF9B0130 | 697 | 0 | 0 | 20 |
| flags_set_4 | FF9B0190 | 290 | 0 | 0 | 20 |
| flags_set_shadow | FF9B01F0 | 4 | 0 | 0 | 20 |
| flags_clr_shadow | FF9B0250 | 4 | 0 | 0 | 20 |
| flags_set_1 | FF9B04F0 | 245 | 0 | 0 | 20 |
| flags_clr_20 | FF9B05D0 | 22 | 0 | 0 | 20 |
| flags_clr_unhittable | FF9B0710 | not called | | | |
| flags_set_unhittable | FF9B0770 | not called | | | |
| flags_set_cam_ground | FF9B07D0 | not called | | | |
| obj_flip_x | FF9BC6F0 | 88 | 0 | 0 | 136 |
| face_opponent | FF9B3FB0 | 777 | 0 | 0 | 57 |
| obj_palette_release | FF968570 | 817 | 0 | 0 | 100 |
| obj_delete | FF9B6FF0 | 663 | 0 | 0 | 261 |
| obj_delete_list1 | FF9B7050 | 2 | 0 | 0 | 261 |
| delete_attached_obj | FF9B5FB0 | 1071 | 0 | 0 | 14 |

## objlist

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| obj_alloc | FF806E80 | 1805 | 0 | 0 | 101 |
| obj_insert_list1 | FF8070B0 | 759 | 0 | 0 | 598 |
| obj_insert_list | FF807170 | 229 | 0 | 0 | 105 |
| obj_insert | FF8071B0 | 704 | 0 | 0 | 263 |
| obj_insert_a8 | FF9B6660 | 615 | 0 | 0 | 288 |
| obj_remove_list2 | FF807350 | not called | | | |
| obj_remove_list1 | FF8073B0 | 2 | 0 | 0 | 153 |
| obj_remove_list_a4 | FF807410 | not called | | | |
| obj_remove | FF807440 | 663 | 0 | 0 | 154 |
| obj_list0_free_flags | FF807650 | not called | | | |
| obj_lists_sort | FF805A70 | 4275447 | 0 | 76 | 286 |
| obj_list_sort | FF805BB0 | 12826342 | 0 | 1679 | 66 |

## palette

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| pal_queue_add | FF968150 | 1582 | 0 | 0 | 233 |
| palette_get | FF968A30 | 1778 | 0 | 0 | 239 |
| palette_get_bg | FF968C50 | 223 | 0 | 0 | 603 |
| palette_release | FF969050 | 978 | 0 | 0 | 75 |

## play

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| anim_play_action | FF9BB520 | 263 | 0 | 0 | 235 |
| anim_play | FF9BB540 | 649 | 0 | 0 | 228 |
| anim_play_stepped | FF9BB570 | 2723 | 0 | 0 | 81 |
| anim_play_slept | FF9BB5D0 | 2069 | 0 | 0 | 178 |
| char_anim_alt_pstk | FF9BB630 | 1 | 0 | 0 | 286 |
| char_anim_pstk | FF9BB6A0 | 49 | 0 | 0 | 229 |
| anim_back_slept | FF9BB7D0 | 131 | 0 | 0 | 169 |
| anim_play_n | FF9BB840 | not called | | | |
| anim_play_n_stepped | FF9BB8D0 | not called | | | |
| anim_play_n_slept | FF9BB920 | not called | | | |

## process

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| process_kill | FF969C10 | 4 | 0 | 0 | 84 |
| process_create | FF969DD0 | 2167 | 0 | 0 | 84 |
| process_kill_class | FF969FA0 | 350 | 0 | 0 | 263 |
| process_kill_id | FF9B6BC0 | 325 | 0 | 0 | 276 |
| process_find | FF96A170 | 51 | 0 | 0 | 77 |
| process_set_entry | FF9B6980 | 312 | 0 | 0 | 39 |
| process_sleep | FF9697F0 | 70359 | 0 | 0 | 88 |
| process_sleep_a7 | FF969800 | 71068 | 0 | 0 | 84 |
| process_die | FF969950 | 2090 | 0 | 0 | 117 |
| process_main_dispatch | FF9697A0 | 14511 | 0 | 0 | 63 |

## push

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| fighter_push_proc | FF96EBE0 | 11449 | 0 | 0 | 102 |
| fighter_push_frame | FF96EC30 | 11444 | 0 | 0 | 447 |
| push_overlap | FF96F8B0 | 22888 | 0 | 0 | 115 |
| fighters_overlap | FF96F760 | 11444 | 0 | 0 | 43 |
| obj_x_add_a5 | FF96F700 | not called | | | |
| fighter_clamp_x | FF805810 | 23104 | 0 | 0 | 26 |

## random

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| random_bits | FF96A4D0 | 16679 | 0 | 0 | 39 |
| random | FF96A630 | 1987 | 0 | 0 | 81 |
| random_signed | FF96A6C0 | 151 | 0 | 0 | 109 |
| random_permille | FF96A770 | 181 | 0 | 0 | 96 |
| random_range | FF9AF680 | 154 | 0 | 0 | 95 |

## react

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| react_stop_if_over | FFAF1DD0 | 72 | 0 | 0 | 21 |
| react_recover_22 | FFAF1480 | 20 | 0 | 0 | 602 |
| react_recover | FFAF14B0 | 32 | 0 | 0 | 528 |
| react_recover_frame | FFAF16D0 | 745 | 0 | 0 | 215 |
| react_recover_done | FFAF18B0 | 29 | 0 | 0 | 3 |
| react_to_neutral | FFAF2300 | 83 | 0 | 0 | 560 |
| blood_effect | FFB0DF70 | 96 | 0 | 0 | 124 |
| pick_random_inline2 | FFB58140 | 9 | 0 | 0 | 135 |
| sound_group_6 | FFAF2330 | 77 | 0 | 0 | 205 |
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
| react_sweep_fall | FFAE8C90 | 21 | 0 | 0 | 11 |
| react_sweep_down | FFAE8D30 | 20 | 0 | 0 | 3 |
| react_sweep_shaken | FFAE8D50 | 20 | 0 | 0 | 223 |
| react_sweep_cpu | FFAE8E10 | not called | | | |
| react_sweep_cpu_1 | FFAE8E70 | not called | | | |
| react_sweep_cpu_2 | FFAE8EC0 | not called | | | |
| react_sweep_cpu_3 | FFAE8EF0 | not called | | | |
| react_sweep_cpu_4 | FFAE8F40 | not called | | | |
| react_sweep_cpu_5 | FFAE8F70 | not called | | | |
| react_sweep_cpu_done | FFAE8FC0 | not called | | | |
| react_sweep_get_up | FFAE9050 | 20 | 0 | 0 | 629 |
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

## sound

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| sound_call | FFB58650 | 95 | 0 | 0 | 97 |
| char_sound | FFB5A5F0 | 14 | 0 | 0 | 131 |
| opp_char_sound | FFB5A6C0 | 1 | 0 | 0 | 117 |
| char_sound_random | FFB5A7B0 | not called | | | |
| sound_slots_clear | FFB594D0 | 22 | 0 | 0 | 130 |
| pick_random_inline | FFB58550 | 645 | 0 | 0 | 131 |
| attack_sound | FFB583F0 | 45 | 0 | 0 | 135 |
| sound_group_table | FFB567C0 | 310 | 0 | 0 | 14 |
| sound_group_pick | FFB56560 | 310 | 0 | 0 | 201 |
| sound_group_done | FFB56710 | 310 | 0 | 0 | 26 |

## stats

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| cmos_stat_addr | FFB8FDF0 | 3824 | 0 | 0 | 60 |
| cmos_stat_checksum_ok | FFB8FEF0 | 1530 | 0 | 0 | 347 |
| cmos_stat_sum_put | FFB900C0 | 764 | 0 | 0 | 177 |
| cmos_stat_sum_fix | FFB90190 | 764 | 0 | 0 | 567 |
| cmos_stat_get | FFB90260 | 766 | 0 | 0 | 674 |
| cmos_stat_set | FFB903A0 | 764 | 0 | 0 | 874 |
| cmos_stats_clear | FFB904A0 | not called | | | |
| cmos_stat_set_plain | FFB90590 | not called | | | |
| cmos_stat_add | FFB90640 | 764 | 0 | 0 | 1637 |
| cmos_stat_inc | FFB90750 | 762 | 0 | 0 | 1662 |
| audit_time_tick | FFB99180 | 14511 | 0 | 0 | 141 |
| process_main_loop | FF969610 | 14512 | 0 | 0 | 3 |
| process_main_idle | FF969640 | 4275447 | 0 | 14111 | 308 |

## tower

| function | address | calls | bad | irq | cycles |
|---|---|---:|---:|---:|---:|
| tower_item_place | FFA86430 | 1744 | 0 | 0 | 720 |

379 rewrites; 315 called and matching in this run.
