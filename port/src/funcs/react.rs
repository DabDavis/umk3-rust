//! Recovering from a hit reaction (FFAF1480-FFAF1A30): the recovery
//! animation (21h, or 22h), ending early into a crouch or a jump when the
//! stick says so (human), else back to the fight (ROM, FFAF2300).

use super::process::process_sleep;
use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

const REACT_LOW_PUNCH_BLOCK: u32 = 0xFFAE_AF80;

pub static FUNCS: &[Func] = &[
    f!(0xFFAF_1020, wait_opp_action_change),
    f!(0xFFAF_10B0, wait_opp_action_slept),
    f!(0xFFAF_1F50, shake_6_6),
    f!(0xFFAF_21A0, anim_play_repeat),
    f!(0xFFAF_22A0, anim_play_repeat_played),
    f!(0xFFAE_BD20, block_count_inc),
    f!(0xFFAE_B880, hit_react_begin),
    f!(0xFFAE_B960, block_react_begin),
    f!(0xFFAE_BB80, react_begin_after),
    f!(0xFFAF_1DD0, react_stop_if_over),
    f!(0xFFAF_1480, react_recover_22),
    f!(0xFFAF_14B0, react_recover),
    f!(0xFFAF_16D0, react_recover_frame),
    f!(0xFFAF_18B0, react_recover_done),
    f!(0xFFAF_2300, react_to_neutral),
    f!(0xFFB0_DF70, blood_effect),
    f!(0xFFB5_8140, pick_random_inline2),
    f!(0xFFAF_2330, sound_group_6),
    f!(0xFFAE_9A50, react_low_punch),
    f!(0xFFAE_9A70, react_low_punch_counted),
    f!(0xFFAE_9B00, react_low_punch_begun),
    f!(0xFFAE_9B60, react_low_punch_sounded),
    f!(0xFFAE_9B90, react_low_punch_counted2),
    f!(0xFFAE_9C30, react_low_punch_anim),
    f!(0xFFAE_9CE0, react_low_punch_done),
    f!(0xFFAE_8BB0, react_sweep),
    f!(0xFFAE_8C20, react_sweep_begun),
    f!(0xFFAE_8C50, react_sweep_sounded),
    f!(0xFFAE_8C90, react_sweep_fall),
    f!(0xFFAE_8D30, react_sweep_down),
    f!(0xFFAE_8D50, react_sweep_shaken),
    f!(0xFFAE_8E10, react_sweep_cpu),
    f!(0xFFAE_8E70, react_sweep_cpu_1),
    f!(0xFFAE_8EC0, react_sweep_cpu_2),
    f!(0xFFAE_8EF0, react_sweep_cpu_3),
    f!(0xFFAE_8F40, react_sweep_cpu_4),
    f!(0xFFAE_8F70, react_sweep_cpu_5),
    f!(0xFFAE_8FC0, react_sweep_cpu_done),
    f!(0xFFAE_9050, react_sweep_get_up),
    f!(0xFFAE_97D0, react_high_punch),
    f!(0xFFAE_97F0, react_high_punch_counted),
    f!(0xFFAE_9880, react_high_punch_begun),
    f!(0xFFAE_98E0, react_high_punch_sounded),
    f!(0xFFAE_9910, react_high_punch_counted2),
    f!(0xFFAE_9A30, react_high_punch_done),
    f!(0xFFAD_D070, react_low_kick),
    f!(0xFFAD_D0A0, react_low_kick_sounded),
    f!(0xFFAD_D140, react_low_kick_begun),
    f!(0xFFAD_D200, react_low_kick_anim),
    f!(0xFFAD_D2B0, react_low_kick_done),
    f!(0xFFAE_85A0, react_f_lk),
    f!(0xFFAE_85D0, react_f_lk_sounded),
    f!(0xFFAE_86A0, react_f_lk_shaken),
    f!(0xFFAE_8710, react_f_lk_begun),
    f!(0xFFAE_8840, react_f_lk_done),
    f!(0xFFAE_B310, corner_pushback_hop),
    f!(0xFFAE_B4E0, corner_pushback_hop_landed),
    f!(0xFFAE_B590, corner_pushback_slide),
    f!(0xFFAE_B610, corner_pushback_slow),
    f!(0xFFAE_B790, corner_pushback_done),
    f!(0xFF9B_0BF0, wait_opp_height),
    f!(0xFF9B_0C40, wait_opp_height_tick),
    f!(0xFFAD_A100, react_smoke_bb_lp),
    f!(0xFFAD_A120, react_smoke_bb_lp_go),
    f!(0xFFAD_A2B0, react_smoke_bb_lp_wait),
    f!(0xFFAF_1370, react_shake_repeat),
    f!(0xFFAF_1420, react_shake_repeated),
    f!(0xFFAF_1470, react_shake_done),
    f!(0xFFAE_E340, react_push_back),
    f!(0xFFAE_E450, react_push_back_done),
    f!(0xFFAE_E560, react_push_back_played),
    f!(0xFFAE_E5E0, react_push_back_waited),
    f!(0xFFAE_6B20, react_kombo_14),
    f!(0xFFAE_6C10, react_kombo_14_blood),
    f!(0xFFAE_6E00, react_kombo_14_flown),
    f!(0xFFAE_A060, react_jade_df_lk),
    f!(0xFFAE_A2A0, react_jade_df_lk_flown),
    f!(0xFFAE_9D00, react_punch_air),
    f!(0xFFAE_9F50, react_punch_air_flown),
    f!(0xFFAD_95A0, react_jade_bf),
    f!(0xFFAE_BFD0, react_knock_hard),
    f!(0xFFAE_C030, react_knock_fly),
    f!(0xFFAE_C160, react_knock_flown),
    f!(0xFFAD_A0E0, react_scorpion_bb_lp),
    f!(0xFFAE_AF80, react_low_punch_block),
    f!(0xFFAE_AF50, react_high_punch_block),
    f!(0xFFAE_AFA0, block_count_check),
    f!(0xFFAE_B0F0, block_count_pushed),
    f!(0xFFAE_84E0, react_close_hp),
    f!(0xFFAE_66E0, react_kombo_13),
    f!(0xFFAE_67D0, react_kombo_slide),
    f!(0xFFAE_6970, react_kombo_slid),
    f!(0xFFAE_6A00, react_kombo_slide_done),
    f!(0xFFAE_64E0, react_kombo_11),
    f!(0xFFAD_9040, react_scorpion_db_hp),
    f!(0xFFAE_E310, react_push_back_3),
    f!(0xFFAE_B2B0, react_knock_proc),
    f!(0xFFAD_BB00, kahn_no_override),
    f!(0xFFAE_9090, react_jump_kick),
    f!(0xFFAE_9150, react_jump_kick_begun),
    f!(0xFFAE_91D0, react_kunglao_ud_hk),
    f!(0xFFAE_9270, react_up_hit),
    f!(0xFFAE_9410, react_up_hit_landed),
    f!(0xFFAE_9540, react_up_hit_played),
    f!(0xFFAE_9590, react_up_hit_recover),
    f!(0xFFAE_9630, react_up_hit_cpu),
    f!(0xFFAE_9660, react_up_hit_cpu_1),
    f!(0xFFAE_96B0, react_up_hit_cpu_2),
    f!(0xFFAE_96E0, react_up_hit_cpu_3),
    f!(0xFFAE_9730, react_up_hit_cpu_4),
    f!(0xFFAE_9760, react_up_hit_cpu_5),
    f!(0xFFAE_97B0, react_up_hit_cpu_done),
    f!(0xFFAF_23A0, sound_group_pick_jmp),
    f!(0xFFAE_E020, react_kunglao_bf_lp),
    f!(0xFFAE_E090, react_kunglao_bf_lp_begun),
    f!(0xFFAE_E220, react_kunglao_bf_lp_frame),
    f!(0xFFAD_9DC0, react_kitana_ff_hplp),
    f!(0xFFAD_9E30, react_kitana_ff_hplp_begun),
    f!(0xFFAD_91D0, react_reptile_ff_hp),
    f!(0xFFAD_92D0, react_reptile_ff_hp_begun),
    f!(0xFFAD_9330, react_reptile_forceball),
    f!(0xFFAD_93C0, react_reptile_forceball_begun),
    f!(0xFFAD_9550, react_reptile_forceball_landed),
    f!(0xFFAD_ED20, react_uppercut),
    f!(0xFFAD_EDE0, react_uppercut_begun),
    f!(0xFFAD_EEF0, react_uppercut_fly),
    f!(0xFFAD_F1A0, react_uppercut_up),
    f!(0xFFAD_F310, react_uppercut_landed),
    f!(0xFFAF_1220, react_fall_shake),
    f!(0xFFAF_1310, react_fall_shake_played),
    f!(0xFFAF_1360, react_fall_shake_done),
    f!(0xFFAE_3110, fall_speed_cap),
    f!(0xFFAE_46D0, uppercut_fly_up),
    f!(0xFFAE_4910, uppercut_fly_up_slept),
    f!(0xFFAE_4AA0, uppercut_fly_up_gone),
    f!(0xFFAE_6A20, react_kombo_10),
    f!(0xFFAD_A820, react_slide),
    f!(0xFFAD_AA40, react_slide_landed),
    f!(0xFFAF_0780, block_special),
    f!(0xFFAE_5E70, level_change_start),
    f!(0xFFAE_5840, smoke_level_puff),
    f!(0xFFAE_58F0, level_attacker_drop),
    f!(0xFFAE_5BF0, level_attacker_drop_slept),
    f!(0xFFAE_5D40, level_attacker_landed),
    f!(0xFFAE_4D50, level_change_sounds),
    f!(0xFFAE_4DF0, level_change_sounds_2),
    f!(0xFFAE_4E90, level_change_sounds_3),
    f!(0xFFAE_4F30, level_change_sounds_4),
    f!(0xFFAE_4FD0, level_change_sounds_5),
    f!(0xFFAD_7B10, react_pop_up),
    f!(0xFFAD_7BF0, react_pop_up_slept),
    f!(0xFFAE_CBA0, react_blast),
    f!(0xFFAE_CCC0, react_proj_blast),
    f!(0xFFAE_CA30, react_shang_bb_hp),
    f!(0xFFAE_C9E0, react_liukang_ff_hplk),
    f!(0xFFAE_8860, react_jump_punch),
    f!(0xFFAE_8A90, react_jump_punch_done),
    f!(0xFFAC_7600, jax_ff_lplk_shake),
    f!(0xFFAC_7710, jax_ff_lplk_shake_done),
    f!(0xFFAD_7A70, react_anim_20),
    f!(0xFFAD_7980, react_ermac_bdb_hk_land),
    f!(0xFFAD_7CA0, react_drop_land),
    f!(0xFFAD_7D40, react_drop_land_slept),
    f!(0xFFAD_7410, react_ermac_bdb_hk),
    f!(0xFFAD_74D0, react_ermac_bdb_hk_2),
    f!(0xFFAD_7550, react_ermac_bdb_hk_3),
    f!(0xFFAD_75C0, react_ermac_bdb_hk_4),
    f!(0xFFAD_7800, react_ermac_bdb_hk_5),
    f!(0xFFAD_7930, react_ermac_bdb_hk_6),
    f!(0xFFAE_ACC0, react_blood_fly_back),
    f!(0xFFAE_AF00, react_blood_fly_back_2),
    f!(0xFFAD_C410, react_jax_ff_hklk),
    f!(0xFFAD_C670, react_jax_ff_hklk_2),
    f!(0xFFAE_D550, react_jax_bf_hplplk),
    f!(0xFFAD_DE40, react_sektor_ff_lk),
    f!(0xFFAD_E160, react_sektor_ff_lk_2),
    f!(0xFFAE_CA90, react_sheeva_df_hp),
    f!(0xFFAE_CAE0, react_6e),
    f!(0xFFAD_A580, react_stryker_ff_hkbl),
    f!(0xFFAE_CB60, react_sonya_df_lp),
    f!(0xFFAE_CD30, react_proj_push),
    f!(0xFFAE_C180, react_kabal_bf_lk),
    f!(0xFFAE_C440, react_kabal_bf_lk_b),
    f!(0xFFAE_C860, react_kabal_bf_lk_c),
    f!(0xFFAD_7E30, react_stryker_bf_hp),
    f!(0xFFAD_80D0, react_stryker_bf_hp_b),
    f!(0xFFAE_A520, react_kano_fdf_hklk),
    f!(0xFFAE_A760, react_kano_fdf_hklk_b),
    f!(0xFFAD_B030, react_liukang_ff_hklk),
    f!(0xFFAD_B270, react_liukang_ff_hklk_b),
    f!(0xFFAE_C880, react_kabal_bb_hp),
    f!(0xFFAE_CE30, react_quake),
    f!(0xFFAE_D030, react_quake_b),
    f!(0xFFAE_CA40, react_kano_db_hplk),
    f!(0xFFAD_8AB0, react_mileena_bbd_hkhp),
    f!(0xFFAD_8D00, react_mileena_bbd_hkhp_b),
    f!(0xFFAE_8AB0, react_stryker_fb_lp),
    f!(0xFFAD_ACF0, react_sheeva_du),
    f!(0xFFAD_AEB0, react_sheeva_du_b),
    f!(0xFFAD_AF30, react_sheeva_du_c),
    f!(0xFFAD_B010, react_sheeva_du_d),
    f!(0xFFAD_AA60, react_stomp_bounce),
    f!(0xFFAD_AC00, react_stomp_bounce_b),
    f!(0xFFAD_ACC0, react_stomp_bounce_c),
    f!(0xFFAE_D730, react_subzero_df_hp),
    f!(0xFFAE_DD00, react_freeze_b),
    f!(0xFFAE_DDB0, react_freeze_c),
    f!(0xFFAE_DE00, react_freeze_thaw),
    f!(0xFFAE_DF90, react_freeze_thaw_b),
    f!(0xFFAD_CB60, react_high_kick),
    f!(0xFFAD_CDB0, react_high_kick_b),
    f!(0xFFAD_CE30, react_high_kick_c),
    f!(0xFFAD_CE90, react_high_kick_d),
    f!(0xFFAD_D050, react_high_kick_e),
    f!(0xFFAD_B3A0, react_cyrax_bb_lk),
    f!(0xFFAD_B740, react_cyrax_bb_lk_b),
    f!(0xFFAD_B8E0, react_cyrax_bb_lk_c),
    f!(0xFFAD_BA30, react_cyrax_bb_lk_d),
    f!(0xFFAD_BA50, react_3e_tick),
    f!(0xFFAD_BAA0, react_3e_tick_b),
    f!(0xFFAD_8EB0, react_reptile_bf_lk),
    f!(0xFFAD_8FE0, react_reptile_bf_lk_b),
    f!(0xFFAE_A2C0, react_nightwolf_charge),
    f!(0xFFAE_A500, react_nightwolf_charge_b),
    f!(0xFFAD_C930, react_shang_fbb_lk),
    f!(0xFFAD_CB40, react_shang_fbb_lk_b),
    f!(0xFFAD_81C0, clamp_to_ground),
    f!(0xFFAD_9780, react_kitana_bbb_hp),
    f!(0xFFAD_99F0, react_kitana_bbb_hp_b),
    f!(0xFFAD_9BE0, react_kitana_bbb_hp_c),
    f!(0xFFAD_8250, react_csubzero_db_lk),
    f!(0xFFAD_8710, react_csubzero_db_lk_b),
    f!(0xFFAD_8800, react_csubzero_db_lk_c),
    f!(0xFFAD_8880, react_csubzero_db_lk_tick),
    f!(0xFFAD_8900, react_csubzero_db_lk_tick_b),
    f!(0xFFAD_C690, react_nightwolf_df_hp),
    f!(0xFFAD_C910, react_nightwolf_df_hp_b),
    f!(0xFFAE_AA50, react_sonya_kitana_207),
    f!(0xFFAE_ACA0, react_sonya_kitana_207_b),
    f!(0xFFAD_EA10, react_kunglao_fdf_rn),
    f!(0xFFAD_ED00, react_kunglao_fdf_rn_b),
    f!(0xFFAD_9D20, opp_obj_f0_clear),
    f!(0xFFAD_A340, react_kabal_bbb_rn),
    f!(0xFFAD_A560, react_kabal_bbb_rn_b),
    f!(0xFFAD_89D0, side_x07_find),
    f!(0xFFAD_8D20, react_mileena_ff_air),
    f!(0xFFAE_D1A0, react_sonya_bbd_hk),
    f!(0xFFAE_D2D0, react_sonya_bbd_hk_b),
    f!(0xFFAD_A030, spear_victim_hit),
    f!(0xFFAC_BDE0, jump_attack_grab_pos),
    f!(0xFFAE_B1F0, block_low_punch_proc),
    f!(0xFFAD_5BA0, reaction_dispatch),
    f!(0xFFAE_D6B0, ice_clone_touch_proc),
];

/// Collapsing (+210h bit 6), or the round won by the other side (not
/// over, not 3): drop the return address, the shadow off, idle (ROM).
pub fn react_stop_if_over(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[13] + 0x210, 0);
    if !c.btst(c.a[4], 6) {
        c.a[0] = c.ld(0x0106_22A0, 0);
        if c.z() {
            return;
        }
        c.cmp(c.a[0], 3);
        if c.z() {
            return;
        }
        c.a[1] = c.ld(c.a[13] + 0x20, 0);
        c.cmp(c.a[1], c.a[0]);
        if c.z() {
            return;
        }
    }
    c.a[0] = c.pop();
    super::obj::flags_clr_shadow(c);
    c.jump = Some(0xFF9B_8550);
}

pub fn react_recover_22(c: &mut Ctx) {
    c.a[9] = c.movi(0x22);
    recover(c);
}

pub fn react_recover(c: &mut Ctx) {
    c.a[9] = c.movi(0x21);
    recover(c);
}

/// A9 = the recovery animation (A10 keeps it), at the rate from the
/// table FFAF1A60 (A11). Down held: crouch at once (ROM, FFAF1990).
/// Without process flag 0: ROM (FFB27DC0).
fn recover(c: &mut Ctx) {
    c.a[11] = c.movi(0xFFAF_1A60);
    c.a[10] = c.mov(c.a[9]);
    if c.call(react_stop_if_over, 0xFFAF_1530) {
        return;
    }
    if c.call(super::human::round_end_jump, 0xFFAF_1560) {
        return;
    }
    if c.call(super::combo::combo_end, 0xFFAF_1590) {
        return;
    }
    super::obj::proc_flag0(c);
    if !c.c() {
        c.jump = Some(0xFFB2_7DC0);
        return;
    }
    super::input::down_held(c);
    if c.c() {
        c.jump = Some(0xFFAF_1990);
        return;
    }
    if c.call(super::obj::char_anim, 0xFFAF_1660) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    super::input::char_word(c);
    if c.call(super::anim::anim_set_rate, 0xFFAF_16D0) {
        return;
    }
    react_recover_frame(c);
}

/// Each frame: the animation; at its end, 2 more frames then ROM. Down
/// or up held (not in animation 17h): crouch or jump, with the palette
/// put back.
pub fn react_recover_frame(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAF_1700) {
        return;
    }
    c.a[0] = c.ld(c.a[9], 1);
    if c.z() {
        c.a[0] = c.movi(2);
        c.call(super::process::process_sleep, 0xFFAF_18B0);
        return;
    }
    c.cmp(c.a[10], 0x17);
    if !c.z() {
        super::input::down_held(c);
        if c.c() {
            if c.call(super::combo::fighter_palette, 0xFFAF_1900) {
                return;
            }
            c.jump = Some(0xFF82_0000);
            return;
        }
        super::input::stick_held(c);
        if c.btst(c.a[0], 0) {
            if c.call(super::combo::fighter_palette, 0xFFAF_1960) {
                return;
            }
            c.jump = Some(0xFF81_FD70);
            return;
        }
    }
    c.a[0] = c.movi(1);
    c.a[7] = c.movi(0xFFAF_16D0);
    super::process::process_sleep_a7(c);
}

pub fn react_recover_done(c: &mut Ctx) {
    c.jump = Some(0xFFAF_2300);
}

pub fn react_to_neutral(c: &mut Ctx) {
    super::human::fighter_neutral(c);
}

/// A0 = blood effect (below Dh; none with no_blood): its process
/// (class 201h, table FFB0E0F0); A0 = it, Z: none.
pub fn blood_effect(c: &mut Ctx) {
    c.push(c.a[2]);
    c.a[2] = c.ld(0x0106_21D0, 0);
    if c.z() {
        c.a[2] = c.movi(0xD);
        c.cmp(c.a[0], c.a[2]);
        if c.c() {
            c.a[0] = c.sll(c.a[0], 5);
            c.a[0] = c.add(c.a[0], 0xFFB0_E0F0);
            c.a[7] = c.ld(c.a[0], 1);
            c.a[1] = c.movi(0x201);
            if c.call(super::process::process_create, 0xFFB0_E0B0) {
                return;
            }
        }
    }
    c.a[2] = c.pop();
    c.a[0] = c.mov(c.a[0]);
}

/// One of two sounds (the inline table after the call).
pub fn pick_random_inline2(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.push(0xFFB5_8170);
    super::sound::pick_random_inline(c);
}


pub fn sound_group_6(c: &mut Ctx) {
    c.a[0] = c.movk(6);
    super::sound::sound_group_pick(c);
}

/// Hit by a low punch. block_count_inc, hit_react_begin, hit_sound_low,
/// hit_count_dec, fighter_low and char_anim_play are ROM; the rest is
/// glue: action 509h, animation 1Dh (7 when low), then neutral.
pub fn react_low_punch(c: &mut Ctx) {
    if c.call(block_count_inc, 0xFFAE_9A70) {
        return;
    }
    react_low_punch_counted(c);
}

pub fn react_low_punch_counted(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    c.a[5] = c.movi(0xFFAE_9D00);
    c.a[7] = c.movi(REACT_LOW_PUNCH_BLOCK);
    rom(c, 0xFFAE_B880, 0xFFAE_9B00);
}

pub fn react_low_punch_begun(c: &mut Ctx) {
    if c.call(sound_group_6, 0xFFAE_9B30) {
        return;
    }
    c.push(0xFFAE_9B60);
    c.jump = Some(0xFFB5_82D0);
}

pub fn react_low_punch_sounded(c: &mut Ctx) {
    c.push(0xFFAE_9B90);
    c.jump = Some(0xFF9A_F3D0);
}

pub fn react_low_punch_counted2(c: &mut Ctx) {
    c.a[0] = c.movi(0x509);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movi(0x3_001D);
    c.push(0xFFAE_9C30);
    c.jump = Some(0xFF9B_1910);
}

pub fn react_low_punch_anim(c: &mut Ctx) {
    if c.c() {
        c.a[9] = c.movi(0x3_0007);
    }
    c.a[7] = c.add(0xFFAE_9C80, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    c.jump = Some(0xFF9B_B100);
}

pub fn react_low_punch_done(c: &mut Ctx) {
    react_to_neutral(c);
}

/// GETPC A7 at `at`; ADDI 60h,A7; MOVE A7,-*A12.
fn pstk(c: &mut Ctx, at: u32) {
    c.a[7] = c.add(at + 0x10, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
}

/// CALL `to` (a rewrite if there is one, else ROM), coming back at
/// `ret` (its rewrite if there is one).
fn rom(c: &mut Ctx, to: u32, ret: u32) {
    if !super::call_ptr(c, to, ret) {
        super::jump_ptr(c, ret);
    }
}

/// Swept: react_knock_hard, sounds, the fall (animation 1Fh, step 5), a
/// shake, then on the floor: a human waits out the animation; the CPU
/// waits (cpu_react_wait) and gets 4 frames of cpu_react. Then the
/// recovery (animation 22h). Most calls are ROM.
pub fn react_sweep(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    rom(c, 0xFFAE_B880, 0xFFAE_8C20);
}

pub fn react_sweep_begun(c: &mut Ctx) {
    rom(c, 0xFFB5_82D0, 0xFFAE_8C50);
}

pub fn react_sweep_sounded(c: &mut Ctx) {
    c.a[0] = c.movk(5);
    if c.call(super::sound::sound_group_pick, 0xFFAE_8C90) {
        return;
    }
    react_sweep_fall(c);
}

pub fn react_sweep_fall(c: &mut Ctx) {
    c.a[9] = c.movi(0x5_001F);
    pstk(c, 0xFFAE_8CC0);
    c.jump = Some(0xFF9B_B100);
}

pub fn react_sweep_down(c: &mut Ctx) {
    rom(c, 0xFFAF_1F50, 0xFFAE_8D50);
}

pub fn react_sweep_shaken(c: &mut Ctx) {
    super::obj::proc_flag0(c);
    c.a[0] = c.movk(4);
    if c.c() {
        pstk(c, 0xFFAE_8FE0);
        return super::play::anim_play(c);
    }
    pstk(c, 0xFFAE_8DA0);
    c.jump = Some(0xFFB3_9200);
}

pub fn react_sweep_cpu(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x160, 0, c.a[0]);
    rom(c, 0xFFB2_BBF0, 0xFFAE_8E70);
}

fn sleep1(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn react_sweep_cpu_1(c: &mut Ctx) {
    sleep1(c, 0xFFAE_8EC0);
}
pub fn react_sweep_cpu_2(c: &mut Ctx) {
    rom(c, 0xFFB2_BBF0, 0xFFAE_8EF0);
}
pub fn react_sweep_cpu_3(c: &mut Ctx) {
    sleep1(c, 0xFFAE_8F40);
}
pub fn react_sweep_cpu_4(c: &mut Ctx) {
    rom(c, 0xFFB2_BBF0, 0xFFAE_8F70);
}
pub fn react_sweep_cpu_5(c: &mut Ctx) {
    sleep1(c, 0xFFAE_8FC0);
}

pub fn react_sweep_get_up(c: &mut Ctx) {
    if c.call(react_stop_if_over, 0xFFAE_9070) {
        return;
    }
    react_recover_22(c);
}

pub fn react_sweep_cpu_done(c: &mut Ctx) {
    react_sweep_get_up(c);
}

/// Hit by a high punch: as the low punch, with blood 3 and animation 1Ch.
pub fn react_high_punch(c: &mut Ctx) {
    if c.call(block_count_inc, 0xFFAE_97F0) {
        return;
    }
    react_high_punch_counted(c);
}

pub fn react_high_punch_counted(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    c.a[5] = c.movi(0xFFAE_9D00);
    c.a[7] = c.movi(0xFFAE_AF50);
    rom(c, 0xFFAE_B880, 0xFFAE_9880);
}

pub fn react_high_punch_begun(c: &mut Ctx) {
    if c.call(sound_group_6, 0xFFAE_98B0) {
        return;
    }
    rom(c, 0xFFB5_7FD0, 0xFFAE_98E0);
}

pub fn react_high_punch_sounded(c: &mut Ctx) {
    rom(c, 0xFF9A_F3D0, 0xFFAE_9910);
}

pub fn react_high_punch_counted2(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    if c.call(blood_effect, 0xFFAE_9950) {
        return;
    }
    c.a[0] = c.movi(0x509);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movi(0x3_001C);
    pstk(c, 0xFFAE_99C0);
    c.jump = Some(0xFF9B_B100);
}

pub fn react_high_punch_done(c: &mut Ctx) {
    react_to_neutral(c);
}

/// Hit by a low kick: sounds, react_knock_hard, knocked back 4 px a
/// frame, animation 1Dh (7 when low), step 4, then neutral.
pub fn react_low_kick(c: &mut Ctx) {
    rom(c, 0xFFB5_82D0, 0xFFAD_D0A0);
}

pub fn react_low_kick_sounded(c: &mut Ctx) {
    if c.call(sound_group_6, 0xFFAD_D0D0) {
        return;
    }
    c.a[6] = c.movk(1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    rom(c, 0xFFAE_B880, 0xFFAD_D140);
}

pub fn react_low_kick_begun(c: &mut Ctx) {
    c.a[0] = c.movi(0x40000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_D1A0) {
        return;
    }
    c.a[9] = c.movi(0x4_001D);
    rom(c, 0xFF9B_1910, 0xFFAD_D200);
}

pub fn react_low_kick_anim(c: &mut Ctx) {
    if c.c() {
        c.a[9] = c.movi(0x4_0007);
    }
    pstk(c, 0xFFAD_D240);
    c.jump = Some(0xFF9B_B100);
}

pub fn react_low_kick_done(c: &mut Ctx) {
    react_to_neutral(c);
}

/// Hit by a forward low kick: hard hit sound, blood 4, a screen shake,
/// react_knock_hard, knocked back 1 px a frame, animation 1Ch, neutral.
pub fn react_f_lk(c: &mut Ctx) {
    rom(c, 0xFFB5_8040, 0xFFAE_85D0);
}

pub fn react_f_lk_sounded(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    if c.call(blood_effect, 0xFFAE_8610) {
        return;
    }
    if c.call(sound_group_6, 0xFFAE_8640) {
        return;
    }
    c.a[11] = c.movi(0x4_0004);
    rom(c, 0xFFB5_3F20, 0xFFAE_86A0);
}

pub fn react_f_lk_shaken(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    rom(c, 0xFFAE_B880, 0xFFAE_8710);
}

pub fn react_f_lk_begun(c: &mut Ctx) {
    if c.call(super::obj::flags_set_4, 0xFFAE_8740) {
        return;
    }
    c.a[0] = c.movi(0x10000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_87A0) {
        return;
    }
    c.a[9] = c.movi(0x4_001C);
    pstk(c, 0xFFAE_87D0);
    c.jump = Some(0xFF9B_B100);
}

pub fn react_f_lk_done(c: &mut Ctx) {
    react_to_neutral(c);
}

/// The block count byte (+388h) up 1.
pub fn block_count_inc(c: &mut Ctx) {
    let a = c.a[13].wrapping_add(0x388);
    c.a[0] = c.ldb(a);
    c.a[0] = c.inc(c.a[0], 1);
    c.stb(a, c.a[0]);
}

/// Start a hit reaction (action 503h): react_common, the char's hook
/// (FFAEF010 table), then as block_react_begin's tail.
pub fn hit_react_begin(c: &mut Ctx) {
    c.a[0] = c.movi(0x503);
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[0]);
    c.mmtm_sp(&[5, 6, 7]);
    if c.call(super::misc::react_common, 0xFFAE_B900) {
        return;
    }
    c.mmfm_sp(&[5, 6, 7]);
    c.a[0] = c.movi(0xFFAE_F010);
    react_begin_tail(c);
}

/// Start a block reaction: react_common, hit count cleared, block count
/// up, the char's hook (FFAEECD0 table).
pub fn block_react_begin(c: &mut Ctx) {
    c.mmtm_sp(&[5, 6, 7]);
    if c.call(super::misc::react_common, 0xFFAE_B9A0) {
        return;
    }
    c.mmfm_sp(&[5, 6, 7]);
    if c.call(super::misc::hit_count_clear, 0xFFAE_B9F0) {
        return;
    }
    if c.call(block_count_inc, 0xFFAE_BA10) {
        return;
    }
    c.a[5] = c.clr();
    c.a[0] = c.movi(0xFFAE_ECD0);
    react_begin_tail(c);
}

/// The char's hook (A0 table) if any, dark_flash; A5 (in the air): drop
/// the caller and jump to it; A7: call it (with A6 kept); then A6 for a
/// boss: drop the caller and jump to its reaction (boss table by A6).
fn react_begin_tail(c: &mut Ctx) {
    if c.call(super::misc::char_jump_nz, 0xFFAE_BA80) {
        return;
    }
    if c.call(super::misc::dark_flash, 0xFFAE_BAB0) {
        return;
    }
    c.a[5] = c.mov(c.a[5]);
    if !c.z() {
        if c.call(super::obj::fighter_grounded, 0xFFAE_BB00) {
            return;
        }
        if c.c() {
            c.a[0] = c.pop();
            return super::jump_ptr(c, c.a[5]);
        }
    }
    c.a[7] = c.mov(c.a[7]);
    if !c.z() {
        c.push(c.a[6]);
        if super::call_ptr(c, c.a[7], 0xFFAE_BB80) {
            return;
        }
        return react_begin_after(c);
    }
    react_begin_boss(c);
}

pub fn react_begin_after(c: &mut Ctx) {
    c.a[6] = c.pop();
    react_begin_boss(c);
}

fn react_begin_boss(c: &mut Ctx) {
    c.a[6] = c.mov(c.a[6]);
    if c.z() {
        return;
    }
    c.a[1] = c.movi(0xFFB1_3E30);
    c.a[7] = c.ld(c.a[8].wrapping_add(0x1F0), 0);
    c.cmp(c.a[7], 0x18);
    if !c.z() {
        c.a[1] = c.movi(0xFFB1_3BD0);
        c.cmp(c.a[7], 0x19);
        if !c.z() {
            return;
        }
    }
    c.a[0] = c.pop();
    c.a[6] = c.sll(c.a[6], 5);
    c.a[6] = c.add(c.a[6], c.a[1]);
    c.a[6] = c.ld(c.a[6], 1);
    super::jump_ptr(c, c.a[6]);
}

/// A process-stack call: wait (2 frames at a time) until the opponent's
/// action changes.
pub fn wait_opp_action_change(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFFAF_1050) {
        return;
    }
    c.a[11] = c.mov(c.a[1]);
    wait_opp_action_sleep(c);
}

fn wait_opp_action_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFAF_10B0);
}

pub fn wait_opp_action_slept(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFFAF_10E0) {
        return;
    }
    c.cmp(c.a[11], c.a[1]);
    if c.z() {
        return wait_opp_action_sleep(c);
    }
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFFAF_1130;
    c.jump = Some(r);
}

/// Shake the screen 6x6 and thud.
pub fn shake_6_6(c: &mut Ctx) {
    c.a[11] = c.movi(0x60006);
    if c.call(super::attack::shake_screen, 0xFFAF_1FB0) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_8340);
}

/// A process-stack call: animation 1Eh from its next segment, played A10
/// times at rate A0.
pub fn anim_play_repeat(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[0]);
    c.wl(a, v);
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAF_2200) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    anim_play_repeat_go(c);
}

fn anim_play_repeat_go(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[11]);
    c.a[0] = c.ld(c.a[12], 1);
    c.a[7] = c.add(0xFFAF_2240, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    super::play::anim_play(c);
}

pub fn anim_play_repeat_played(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return anim_play_repeat_go(c);
    }
    let a12 = c.a[12];
    c.a[0] = c.rl(a12);
    let a12 = a12.wrapping_add(0x20);
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFFAF_2300;
    c.jump = Some(r);
}

/// Pushed out of a corner: in the air a hop back (fighter_jump0, then
/// FFAF1370); on the ground slide back 0Ah ticks, keep sliding until the
/// speed drops under 2000h, then wait for the opponent to be at most 50h
/// up and back to neutral. The attached object follows.
pub fn corner_pushback_hop(c: &mut Ctx) {
    c.a[0] = c.movi(0x7_0000);
    c.push(c.a[0]);
    if c.call(super::obj::fighter_grounded, 0xFFAE_B380) {
        return;
    }
    c.a[0] = c.pop();
    if c.c() {
        c.a[0] = c.movi(0x3_8000);
        c.a[1] = c.movi(0xFFFA_0000);
        c.a[2] = c.movi(0x8000);
        c.a[3] = c.movk(5);
        c.a[9] = c.movi(0x1E);
        return super::pstk_call(c, 0xFFAE_B470, 0xFF9B_41E0);
    }
    if c.call(super::obj::set_xvel_back, 0xFFAE_B530) {
        return;
    }
    c.a[11] = c.movk(0xA);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAE_B590);
}

pub fn corner_pushback_hop_landed(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

pub fn corner_pushback_slide(c: &mut Ctx) {
    if c.call(super::animcmd::attached_follow, 0xFFAE_B5B0) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    c.a[0] = c.movi(1);
    let ret = if c.a[11] != 0 { 0xFFAE_B590 } else { 0xFFAE_B610 };
    c.call(process_sleep, ret);
}

pub fn corner_pushback_slow(c: &mut Ctx) {
    if c.call(super::animcmd::attached_follow, 0xFFAE_B630) {
        return;
    }
    c.a[0] = c.ld(c.a[8].wrapping_add(0x40), 1);
    c.a[0] = c.sra(c.a[0], 1);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0x1000);
    if !c.c() {
        if c.call(super::obj::set_xvel_back, 0xFFAE_B6D0) {
            return;
        }
        c.a[0] = c.movi(1);
        c.call(process_sleep, 0xFFAE_B610);
        return;
    }
    if c.call(super::animcmd::attached_follow, 0xFFAE_B700) {
        return;
    }
    c.a[10] = c.movi(0x50);
    super::pstk_call(c, 0xFFAE_B720, 0xFF9B_0BF0);
}

pub fn corner_pushback_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_2300);
}

/// Process-stack call: sleep until the opponent is at most A10 up.
pub fn wait_opp_height(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF9B_0C40);
}

pub fn wait_opp_height_tick(c: &mut Ctx) {
    if c.call(super::normals::opp_height, 0xFF9B_0C70) {
        return;
    }
    c.cmp(c.a[0], c.a[10]);
    if c.cc(crate::ctx::Cc::Hi) {
        return wait_opp_height(c);
    }
    super::pstk_ret(c, 0xFF9B_0CB0);
}

/// Hit by Smoke's spear-like move: a sound, action 1Dh, the hit
/// reaction, blood; held while the opponent's action is 11Ah.
pub fn react_smoke_bb_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F);
    react_smoke_bb_lp_go(c);
}

pub fn react_smoke_bb_lp_go(c: &mut Ctx) {
    if c.call(super::sound::opp_char_sound, 0xFFAD_A150) {
        return;
    }
    c.a[0] = c.movi(0x1D);
    c.st_(c.a[13] + 0x360, 0, c.a[0]);
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_A1E0) {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_A220) {
        return;
    }
    c.a[0] = c.movk(0xC);
    if c.call(blood_effect, 0xFFAD_A260) {
        return;
    }
    smoke_bb_lp_hold(c);
}

fn smoke_bb_lp_hold(c: &mut Ctx) {
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFAD_A2B0);
}

pub fn react_smoke_bb_lp_wait(c: &mut Ctx) {
    c.a[11] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[11] + 0x1F0, 0);
    c.cmp(c.a[0], 0x11A);
    if c.z() {
        return smoke_bb_lp_hold(c);
    }
    react_to_neutral(c);
}

/// A 6,6 shake, the animation repeated (rate 3, once), 4 frames, then
/// the recovery (react_recover).
pub fn react_shake_repeat(c: &mut Ctx) {
    if c.call(shake_6_6, 0xFFAF_1390) {
        return;
    }
    c.a[0] = c.movk(3);
    c.a[10] = c.movk(1);
    super::pstk_call(c, 0xFFAF_13B0, 0xFFAF_21A0);
}

pub fn react_shake_repeated(c: &mut Ctx) {
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFAF_1470);
}

pub fn react_shake_done(c: &mut Ctx) {
    react_recover(c);
}

/// Knocked back (A0): a fighter with flag 0 plays 40020h to neutral;
/// otherwise animation 20h (40003h frames), then the CPU waits 4.
pub fn react_push_back(c: &mut Ctx) {
    if c.call(super::obj::set_xvel_back, 0xFFAE_E370) || c.call(super::obj::proc_flag0, 0xFFAE_E3A0) {
        return;
    }
    if c.c() {
        c.a[9] = c.movi(0x0004_0020);
        return super::pstk_call(c, 0xFFAE_E3E0, 0xFF9B_B100);
    }
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim, 0xFFAE_E4C0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0003);
    super::pstk_call(c, 0xFFAE_E4F0, 0xFF9B_B840);
}

pub fn react_push_back_done(c: &mut Ctx) {
    react_to_neutral(c);
}

pub fn react_push_back_played(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAE_E570, 0xFFB3_9200);
}

pub fn react_push_back_waited(c: &mut Ctx) {
    react_to_neutral(c);
}

/// Knocked flying by a kombo hit: shaken, reaction 9, flag 4, a cry,
/// blood, half damage, misc 0Eh, a jump back (40000h, -80000h), then
/// the shake and recovery.
pub fn react_kombo_14(c: &mut Ctx) {
    if c.call(super::sound::sound_2_shake, 0xFFAE_6B40) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BD80);
    c.a[7] = c.clr();
    c.a[6] = c.movk(9);
    if c.call(hit_react_begin, 0xFFAE_6BB0) || c.call(super::obj::flags_set_4, 0xFFAE_6BE0) || c.call(pick_random_inline2, 0xFFAE_6C10) {
        return;
    }
    react_kombo_14_blood(c);
}

pub fn react_kombo_14_blood(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    if c.call(blood_effect, 0xFFAE_6C50) || c.call(super::obj::flags_set_half_damage, 0xFFAE_6C80) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::combo::spawn_misc_proc, 0xFFAE_6CD0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_6D90, 0xFF9B_41E0);
}

pub fn react_kombo_14_flown(c: &mut Ctx) {
    react_shake_repeat(c);
}

/// Hit by Jade's flash kick: shaken, a cry, knocked up (60000h, -40000h).
pub fn react_jade_df_lk(c: &mut Ctx) {
    c.a[6] = c.movk(3);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_A0B0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_A110) {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_A150) || c.call(pick_random_inline2, 0xFFAE_A180) {
        return;
    }
    c.a[0] = c.movi(0x0006_0000);
    c.a[1] = c.movi(0xFFFC_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_A230, 0xFF9B_41E0);
}

pub fn react_jade_df_lk_flown(c: &mut Ctx) {
    react_shake_repeat(c);
}

/// Hit in the air: sounds, action 619h, the opponent's run meter
/// emptied, a corner pushback, knocked away (30000h, -60000h).
pub fn react_punch_air(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAE_9D30) || c.call(sound_group_6, 0xFFAE_9D60) {
        return;
    }
    c.a[0] = c.movi(0x619);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0xFF82_1E00);
    if c.call(super::misc::call_as_opponent, 0xFFAE_9E00) {
        return;
    }
    c.a[1] = c.movk(2);
    if c.call(super::misc::corner_pushback, 0xFFAE_9E30) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x7000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_9EE0, 0xFF9B_41E0);
}

pub fn react_punch_air_flown(c: &mut Ctx) {
    react_shake_repeat(c);
}

/// Hit by Jade's boomerang: shaken, sounds, blood, pushed back 40000h
/// (the knock flight on a knockdown).
pub fn react_jade_bf(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_9600) {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_9640) {
        return;
    }
    c.a[0] = c.movk(5);
    if c.call(super::sound::opp_char_sound, 0xFFAD_9680) {
        return;
    }
    c.a[0] = c.movk(0xB);
    if c.call(blood_effect, 0xFFAD_96C0) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_C030);
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_9730) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    react_push_back(c);
}

/// Knocked away hard: sounds, then the flight.
pub fn react_knock_hard(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAE_C000) || c.call(sound_group_6, 0xFFAE_C030) {
        return;
    }
    react_knock_fly(c);
}

/// Flight 38000h, -60000h, then the shake and recovery.
pub fn react_knock_fly(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_8000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_C0F0, 0xFF9B_41E0);
}

pub fn react_knock_flown(c: &mut Ctx) {
    react_shake_repeat(c);
}

/// Scorpion's teleport punch: as Smoke's, with sound 11h.
pub fn react_scorpion_bb_lp(c: &mut Ctx) {
    c.a[0] = c.movk(0x11);
    react_smoke_bb_lp_go(c);
}

/// A low punch blocked: past 3 blocks (5 if holding back with flag 0)
/// pushed away.
pub fn react_low_punch_block(c: &mut Ctx) {
    c.a[5] = c.movk(5);
    c.a[6] = c.movk(3);
    block_count_check(c);
}

pub fn react_high_punch_block(c: &mut Ctx) {
    c.a[5] = c.movk(6);
    c.a[6] = c.movk(4);
    block_count_check(c);
}

/// Back to the caller while the block count is below A6; else the
/// three calls up are dropped and the blocker is pushed away (a hop off
/// a wall instead with its back to it).
pub fn block_count_check(c: &mut Ctx) {
    if c.call(super::obj::proc_flag0, 0xFFAE_AFD0) {
        return;
    }
    if c.c() {
        if c.call(super::input::stick_back_held, 0xFFAE_B010) {
            return;
        }
        if !c.c() {
            c.a[6] = c.mov(c.a[5]);
        }
    }
    c.a[0] = c.ldb(c.a[13] + 0x388);
    c.cmp(c.a[6], c.a[0]);
    if c.cc(crate::ctx::Cc::Hi) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    c.jump = Some(0xFFAE_B0F0);
}

pub fn block_count_pushed(c: &mut Ctx) {
    if c.call(super::misc::back_to_wall, 0xFFAE_B120) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if !c.c() {
        return react_push_back(c);
    }
    c.a[7] = c.movi(0xFFAE_B310);
    if c.call(super::throw::opp_set_entry, 0xFFAE_B1D0) {
        return;
    }
    super::normals::block_react_end(c);
}

/// Hit by a close high punch: blood twice, a cry.
pub fn react_close_hp(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    if c.call(blood_effect, 0xFFAE_8520) {
        return;
    }
    c.a[0] = c.movk(4);
    if c.call(blood_effect, 0xFFAE_8560) || c.call(super::sound::pick_random_inline4, 0xFFAE_8590) {
        return;
    }
    react_f_lk_sounded(c);
}

/// A kombo hit: shaken, reaction 5, flag 4, a cry, then the slide.
pub fn react_kombo_13(c: &mut Ctx) {
    if c.call(super::sound::sound_2_shake, 0xFFAE_6700) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BD80);
    c.a[7] = c.clr();
    c.a[6] = c.movk(5);
    if c.call(hit_react_begin, 0xFFAE_6770) || c.call(super::obj::flags_set_4, 0xFFAE_67A0) || c.call(pick_random_inline2, 0xFFAE_67D0) {
        return;
    }
    react_kombo_slide(c);
}

/// Blood, slid back 20000h in animation 1Ch (a step, 3 frames, then the
/// rest at rate 4), back to neutral.
pub fn react_kombo_slide(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    if c.call(blood_effect, 0xFFAE_6810) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_6870) {
        return;
    }
    c.a[9] = c.movi(0x1C);
    if c.call(super::obj::char_anim, 0xFFAE_68C0) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x60);
    if c.call(super::anim::anim_step, 0xFFAE_6920) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFAE_6970);
}

pub fn react_kombo_slid(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAE_6990, 0xFF9B_B540);
}

pub fn react_kombo_slide_done(c: &mut Ctx) {
    react_to_neutral(c);
}

pub fn react_kombo_11(c: &mut Ctx) {
    if c.call(super::sound::sound_2_shake, 0xFFAE_6500) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BD80);
    c.a[7] = c.clr();
    c.a[6] = c.movk(5);
    if c.call(hit_react_begin, 0xFFAE_6570) || c.call(super::obj::flags_set_4, 0xFFAE_65A0) || c.call(super::sound::pick_random_inline4, 0xFFAE_65D0) {
        return;
    }
    react_kombo_slide(c);
}

/// Hit by Scorpion's air throw punch: a cry, half damage, shaken 3,3,
/// pushed back 30000h (the hard knock on a knockdown).
pub fn react_scorpion_db_hp(c: &mut Ctx) {
    if c.call(pick_random_inline2, 0xFFAD_9070) || c.call(super::obj::flags_set_half_damage, 0xFFAD_90A0) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_9110) {
        return;
    }
    c.a[11] = c.movi(0x0003_0003);
    if c.call(super::attack::shake_screen, 0xFFAD_9170) {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_91B0) {
        return;
    }
    react_push_back_3(c);
}

pub fn react_push_back_3(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_0000);
    react_push_back(c);
}

pub fn react_knock_proc(c: &mut Ctx) {
    c.a[1] = c.movk(1);
    super::misc::corner_pushback(c);
}

/// No knock-back (A6 = 0) for a Kahn (char 19h).
pub fn kahn_no_override(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0x19);
    if c.z() {
        c.a[6] = c.clr();
    }
}

/// Hit by a jump kick: half damage, action 507h, then knocked up as by
/// Kung Lao's U D HK.
pub fn react_jump_kick(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAE_90C0) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.movk(8);
    if c.call(kahn_no_override, 0xFFAE_9120) {
        return;
    }
    c.a[7] = c.clr();
    rom(c, 0xFFAE_B880, 0xFFAE_9150);
}

pub fn react_jump_kick_begun(c: &mut Ctx) {
    if c.call(super::obj::flags_set_half_damage, 0xFFAE_9180) {
        return;
    }
    c.a[0] = c.movi(0x507);
    let (a, v) = (c.a[13] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    react_up_hit(c);
}

pub fn react_kunglao_ud_hk(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFAE_9200) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.movk(1);
    c.a[7] = c.clr();
    rom(c, 0xFFAE_B880, 0xFFAE_9270);
}

/// Knocked up and back (fighter_jump0, animation 1Eh step 5), a shake,
/// then a human plays out the fall; the CPU waits then gets 3 frames of
/// cpu_react. Then the recovery.
pub fn react_up_hit(c: &mut Ctx) {
    if c.call(sound_group_6, 0xFFAE_92A0) {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(blood_effect, 0xFFAE_92E0) {
        return;
    }
    c.a[0] = c.movi(0x30000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_93A0, 0xFF9B_41E0);
}

pub fn react_up_hit_landed(c: &mut Ctx) {
    if c.call(shake_6_6, 0xFFAE_9430) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAE_9480) {
        return;
    }
    if c.call(super::obj::proc_flag0, 0xFFAE_94B0) {
        return;
    }
    if c.c() {
        c.a[0] = c.movk(5);
        return super::pstk_call(c, 0xFFAE_94D0, 0xFF9B_B540);
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAE_95C0, 0xFFB3_9200);
}

pub fn react_up_hit_played(c: &mut Ctx) {
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFAE_9590);
}

pub fn react_up_hit_recover(c: &mut Ctx) {
    react_recover(c);
}

pub fn react_up_hit_cpu(c: &mut Ctx) {
    rom(c, 0xFFB2_BBF0, 0xFFAE_9660);
}
pub fn react_up_hit_cpu_1(c: &mut Ctx) {
    sleep1(c, 0xFFAE_96B0);
}
pub fn react_up_hit_cpu_2(c: &mut Ctx) {
    rom(c, 0xFFB2_BBF0, 0xFFAE_96E0);
}
pub fn react_up_hit_cpu_3(c: &mut Ctx) {
    sleep1(c, 0xFFAE_9730);
}
pub fn react_up_hit_cpu_4(c: &mut Ctx) {
    rom(c, 0xFFB2_BBF0, 0xFFAE_9760);
}
pub fn react_up_hit_cpu_5(c: &mut Ctx) {
    sleep1(c, 0xFFAE_97B0);
}
pub fn react_up_hit_cpu_done(c: &mut Ctx) {
    react_recover(c);
}

pub fn sound_group_pick_jmp(c: &mut Ctx) {
    super::sound::sound_group_pick(c);
}

/// Hit by Kung Lao's hat: 24h frames knocked back at 3 (blood when the
/// animation count is 1), then neutral.
pub fn react_kunglao_bf_lp(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    if c.call(kahn_no_override, 0xFFAE_E050) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    rom(c, 0xFFAE_B880, 0xFFAE_E090);
}

pub fn react_kunglao_bf_lp_begun(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(sound_group_pick_jmp, 0xFFAE_E0C0) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFAE_E110) {
        return;
    }
    c.a[0] = c.movi(0x30000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_E170) {
        return;
    }
    c.a[0] = c.movk(6);
    if c.call(super::anim::anim_set_rate, 0xFFAE_E1B0) {
        return;
    }
    c.a[10] = c.movi(0x24);
    sleep1(c, 0xFFAE_E220);
}

pub fn react_kunglao_bf_lp_frame(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        c.a[0] = c.movk(5);
        if c.call(blood_effect, 0xFFAE_E2B0) {
            return;
        }
    }
    if c.call(super::anim::anim_tick, 0xFFAE_E2E0) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return sleep1(c, 0xFFAE_E220);
    }
    react_to_neutral(c);
}


/// Hit by Kitana's fan: half damage, lifted as by Kung Lao's hat.
pub fn react_kitana_ff_hplp(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    if c.call(kahn_no_override, 0xFFAD_9DF0) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    rom(c, 0xFFAE_B880, 0xFFAD_9E30);
}

pub fn react_kitana_ff_hplp_begun(c: &mut Ctx) {
    if c.call(super::obj::flags_set_half_damage, 0xFFAD_9E60) {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(sound_group_pick_jmp, 0xFFAD_9E90) {
        return;
    }
    c.a[0] = c.movk(1);
    if c.call(super::sound::opp_char_sound, 0xFFAD_9ED0) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if c.call(super::obj::char_anim_skip, 0xFFAD_9F20) {
        return;
    }
    c.a[0] = c.movi(0x30000);
    if c.call(super::obj::set_xvel_back, 0xFFAD_9F80) {
        return;
    }
    c.a[0] = c.movk(6);
    if c.call(super::anim::anim_set_rate, 0xFFAD_9FC0) {
        return;
    }
    c.a[10] = c.movi(0x24);
    react_kunglao_bf_lp_frame(c);
}

/// Hit by Reptile's slow forceball (F F HP): action 626h, knocked back.
pub fn react_reptile_ff_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x626);
    let (a, v) = (c.a[13] + 0x360, c.a[0]);
    c.st_(a, 0, v);
    c.a[0] = c.movi(0x10);
    if c.call(super::sound::opp_char_sound, 0xFFAD_9260) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    rom(c, 0xFFAE_B880, 0xFFAD_92D0);
}

pub fn react_reptile_ff_hp_begun(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_9310) {
        return;
    }
    react_push_back_3(c);
}

/// Hit by Reptile's forceball (action 625h): half damage, knocked up
/// (animation 43h step 4), then shaken.
pub fn react_reptile_forceball(c: &mut Ctx) {
    c.a[1] = c.movi(0x625);
    let (a, v) = (c.a[13] + 0x360, c.a[1]);
    c.st_(a, 0, v);
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    rom(c, 0xFFAE_B880, 0xFFAD_93C0);
}

pub fn react_reptile_forceball_begun(c: &mut Ctx) {
    if c.call(sound_group_6, 0xFFAD_93F0) {
        return;
    }
    if c.call(super::obj::flags_set_half_damage, 0xFFAD_9420) {
        return;
    }
    c.a[0] = c.movi(0xFFFC_8000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(4);
    c.a[6] = c.clr();
    c.a[9] = c.movi(0x43);
    super::pstk_call(c, 0xFFAD_94E0, 0xFF9B_41E0);
}

pub fn react_reptile_forceball_landed(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFAD_9580) {
        return;
    }
    super::jump_ptr(c, 0xFFAF_1370);
}

/// Uppercut: knocked up (knock proc unless A10 = EDB00h, the stage
/// fatality uppercut), blood, a screen shake; on stages 0, 0Ch and 6 (not
/// in game state 1, opponent still alive, no level change running: procs
/// 1Dh/21h) to the level-change code (ROM); else up and down, shaken.
pub fn react_uppercut(c: &mut Ctx) {
    c.a[6] = c.movk(4);
    c.a[5] = c.clr();
    c.a[7] = c.movi(0xFFAE_B2B0);
    c.cmp(c.a[10], 0xE_DB00);
    if c.z() {
        c.a[7] = c.clr();
    }
    rom(c, 0xFFAE_B880, 0xFFAD_EDE0);
}

pub fn react_uppercut_begun(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if c.call(blood_effect, 0xFFAD_EE20) {
        return;
    }
    c.a[11] = c.movi(0x6_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_EE80) {
        return;
    }
    if c.call(pick_random_inline2, 0xFFAD_EEB0) {
        return;
    }
    c.cmp(c.a[10], 0xE_DB00);
    if c.z() {
        return super::jump_ptr(c, 0xFFAD_F330);
    }
    react_uppercut_fly(c);
}

pub fn react_uppercut_fly(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_EF30) {
        return;
    }
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return react_uppercut_up(c);
    }
    if c.call(super::hit::side_health, 0xFFAD_EFC0) {
        return;
    }
    if c.z() {
        return react_uppercut_up(c);
    }
    for (id, r) in [(0x1D, 0xFFAD_F040), (0x21, 0xFFAD_F0C0)] {
        c.a[0] = c.movi(id);
        c.a[1] = c.clr();
        c.a[1] = c.not(c.a[1]);
        if c.call(super::process::process_find, r) {
            return;
        }
        if !c.z() {
            return react_uppercut_up(c);
        }
    }
    c.a[0] = c.ld(0x0106_2260, 0);
    if c.z() {
        return super::jump_ptr(c, 0xFFAE_5190);
    }
    c.cmp(c.a[0], 0xC);
    if c.z() {
        return super::jump_ptr(c, 0xFFAE_50F0);
    }
    c.cmp(c.a[0], 6);
    if c.z() {
        return super::jump_ptr(c, 0xFFAE_5050);
    }
    react_uppercut_up(c);
}

pub fn react_uppercut_up(c: &mut Ctx) {
    c.a[0] = c.movi(0xE);
    if c.call(super::combo::spawn_misc_proc, 0xFFAD_F1F0) {
        return;
    }
    c.a[0] = c.movi(0x20000);
    c.a[1] = c.movi(0xFFF4_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_F2A0, 0xFF9B_41E0);
}

pub fn react_uppercut_landed(c: &mut Ctx) {
    react_fall_shake(c);
}

/// Landed: shake, animation 1Eh's next part (step 4), 3 frames, recover.
pub fn react_fall_shake(c: &mut Ctx) {
    if c.call(shake_6_6, 0xFFAF_1240) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAF_1290) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAF_12A0, 0xFF9B_B540);
}

pub fn react_fall_shake_played(c: &mut Ctx) {
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFAF_1360);
}

pub fn react_fall_shake_done(c: &mut Ctx) {
    react_recover(c);
}

/// A11 = xvel; falling faster than 13h px/tick: gravity off, yvel 13h.
pub fn fall_speed_cap(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[11] = c.ld(a8 + 0x40, 1);
    c.a[0] = c.ld(a8 + 0x60, 1);
    c.cmp(c.a[0], 0x13_0000);
    if !c.cc(crate::ctx::Cc::Lt) {
        c.a[0] = c.clr();
        c.st_(a8 + 0x20, 1, c.a[0]);
        c.a[0] = c.movi(0x13_0000);
        c.st_(a8 + 0x60, 1, c.a[0]);
    }
}

/// Process-stack call: uppercut through the ceiling: x kept (2D0h), a
/// sound, processes 6 and 9 killed, up 10h px/tick (animation 1Eh) until
/// 100h above the ground; stopped, no shadow, misc process 29h; after
/// 50h ticks a fresh fighter object (by character, FFA285E0) becomes the
/// side's object, with its palettes.
pub fn uppercut_fly_up(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.mvm(a8 + 0x90, a13 + 0x2D0, 0);
    c.a[0] = c.movk(9);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAE_4740) {
        return;
    }
    c.a[0] = c.movi(6);
    if c.call(super::process::process_kill_id, 0xFFAE_4790) {
        return;
    }
    c.a[0] = c.movi(9);
    if c.call(super::process::process_kill_id, 0xFFAE_47E0) {
        return;
    }
    c.a[0] = c.movi(0xFFF0_0000);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim, 0xFFAE_4880) {
        return;
    }
    c.a[0] = c.movk(6);
    if c.call(super::anim::anim_set_rate, 0xFFAE_48C0) {
        return;
    }
    fly_up_sleep(c);
}

fn fly_up_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAE_4910);
}

pub fn uppercut_fly_up_slept(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAE_4940) || super::call_ptr(c, 0xFF9B_48B0, 0xFFAE_4970) {
        return;
    }
    c.cmp(c.a[0], 0x100);
    if c.c() {
        return fly_up_sleep(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFAE_49D0) || c.call(super::obj::flags_clr_shadow, 0xFFAE_4A00) {
        return;
    }
    c.a[0] = c.movi(0x29);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAE_4A50) {
        return;
    }
    c.a[0] = c.movi(0x50);
    c.call(process_sleep, 0xFFAE_4AA0);
}

pub fn uppercut_fly_up_gone(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    let a10 = c.a[10];
    c.a[5] = c.ld(a10 + 0x1F0, 0);
    c.a[5] = c.sll(c.a[5], 5);
    c.a[5] = c.add(c.a[5], 0xFFA2_85E0);
    c.a[5] = c.ld(c.a[5], 1);
    let a13 = c.a[13];
    c.st_(a13 + 0x2F0, 1, c.a[5]);
    if c.call(super::create::obj_create, 0xFFAE_4B70) || c.call(super::obj::flags_clr_shadow, 0xFFAE_4BA0) {
        return;
    }
    let (a8, a10) = (c.a[8], c.a[10]);
    c.mvm(a10 + 0x1F0, a8 + 0x1F0, 0);
    c.mvm(a10 + 0x1C0, a8 + 0x1C0, 0);
    c.a[4] = c.movi(0x0106_09D0);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x20, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[4] = c.movi(0x0106_1580);
    }
    let a4 = c.a[4];
    c.st_(a4, 1, a8);
    if c.call(super::fighter::char_palette_set, 0xFFAE_4CF0) || c.call(super::combo::fighter_palette, 0xFFAE_4D20) {
        return;
    }
    super::pstk_ret(c, 0xFFAE_4D40);
}

/// Kombo hit 10: sound and shake, knocked (react_knock_shake), flags
/// bit 4, a random sound, then as kombo hit 14.
pub fn react_kombo_10(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAE_7510, 0xFFAE_6A40) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BD80);
    c.a[7] = c.clr();
    c.a[6] = c.movk(9);
    if c.call(hit_react_begin, 0xFFAE_6AB0) || c.call(super::obj::flags_set_4, 0xFFAE_6AE0) {
        return;
    }
    if super::call_ptr(c, 0xFFB5_7D90, 0xFFAE_6B10) {
        return;
    }
    super::jump_ptr(c, 0xFFAE_6C10);
}

/// Swept by a slide: knocked back 3 px/tick, then thrown (3.5 back, 6
/// up, gravity 6000h, animation 1Eh), then the shake-repeat ending.
pub fn react_slide(c: &mut Ctx) {
    c.a[6] = c.movk(7);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_A870) {
        return;
    }
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_A8B0) {
        return;
    }
    c.a[0] = c.movi(0x3_0000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAD_A910) {
        return;
    }
    c.a[0] = c.movi(0x3_8000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(4);
    c.a[6] = c.clr();
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_A9D0, 0xFF9B_41E0);
}

pub fn react_slide_landed(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// A blocked special: a sound, then block_react_05.
pub fn block_special(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB5_7F60, 0xFFAF_07B0) {
        return;
    }
    super::jump_ptr(c, 0xFFAF_07B0);
}

/// The level change begins: the opponent, process 5 and the 109h
/// processes held while transient processes are killed and
/// level_change_proc (110h) is made with A4-A7 (2B0h, 310h, 2F0h,
/// 2D0h); then all released again.
pub fn level_change_start(c: &mut Ctx) {
    c.mmtm_sp(&[4, 5, 6, 7]);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x170, 1);
    if c.call(super::obj::obj20_bit15_set, 0xFFAE_5EE0) {
        return;
    }
    c.a[0] = c.movi(5);
    if super::call_ptr(c, 0xFF9B_2D00, 0xFFAE_5F30)
        || c.call(super::obj::obj20_bit15_set, 0xFFAE_5F60)
        || c.call(super::obj::procs_109_hold, 0xFFAE_5F90)
        || super::call_ptr(c, 0xFF9B_6570, 0xFFAE_5FC0)
    {
        return;
    }
    c.a[1] = c.movi(0x110);
    c.a[7] = c.movi(0xFF94_CE50);
    if c.call(super::process::process_create, 0xFFAE_6040) {
        return;
    }
    c.mmfm_sp(&[4, 5, 6, 7]);
    let a0 = c.a[0];
    c.st_(a0 + 0x2B0, 0, c.a[4]);
    c.st_(a0 + 0x310, 1, c.a[5]);
    c.st_(a0 + 0x2F0, 1, c.a[6]);
    c.st_(a0 + 0x2D0, 0, c.a[7]);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x170, 1);
    if c.call(super::obj::obj20_bit15_clear, 0xFFAE_6130) {
        return;
    }
    c.a[0] = c.movi(0x8005);
    if super::call_ptr(c, 0xFF9B_2D00, 0xFFAE_6190) || c.call(super::obj::obj20_bit15_clear, 0xFFAE_61C0) {
        return;
    }
    c.call(super::obj::procs_109_resume, 0xFFAE_61F0);
}

/// Smoke (char Eh) arrives with his smoke (misc process 1Fh).
pub fn smoke_level_puff(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x1F0, 0);
    c.cmp(c.a[0], 0xE);
    if c.z() {
        c.a[0] = c.movi(0x1F);
        super::call_ptr(c, 0xFFB3_B6C0, 0xFFAE_58E0);
    }
}

/// Process: the attacker drops into the new level from the top, on the
/// side away from the opponent, lands and goes on (land_begin, then
/// FF9CD3D0).
pub fn level_attacker_drop(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[5] = c.ld(a13 + 0x140, 1);
    if c.call(super::obj::obj_a5_screen_xy, 0xFFAE_5940) {
        return;
    }
    c.a[4] = c.movi(0x40);
    c.cmp(c.a[0], 0xC7);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[4] = c.movi(0x14F);
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x90, 0, c.a[4]);
    c.a[4] = c.movi(0xFD);
    c.st_(a8 + 0xB0, 0, c.a[4]);
    c.a[5] = c.mov(c.a[8]);
    if c.call(super::obj::obj_to_screen_a5, 0xFFAE_5A50) {
        return;
    }
    c.a[9] = c.movi(0x16);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAE_5AA0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAE_5AF0) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFAE_5B20) {
        return;
    }
    c.a[0] = c.clr();
    let a8 = c.a[8];
    c.st_(a8 + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(0xFFF4_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    drop_sleep(c);
}

fn drop_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAE_5BF0);
}

pub fn level_attacker_drop_slept(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[0] = c.ld(a8 + 0xB0, 0);
    c.a[1] = c.ld(a13 + 0x200, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(crate::ctx::Cc::Hi) {
        return drop_sleep(c);
    }
    c.a[0] = c.clr();
    c.a[1] = c.ld(a8 + 0x60, 1);
    c.a[2] = c.movi(0x1_0000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFAE_5CD0, 0xFF9B_41E0);
}

pub fn level_attacker_landed(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB0_50B0, 0xFFAE_5D70) {
        return;
    }
    let (a8, a13) = (c.a[8], c.a[13]);
    c.mvm(a8 + 0xB0, a13 + 0x200, 0);
    if super::call_ptr(c, 0xFF9B_0710, 0xFFAE_5DD0) || c.call(smoke_level_puff, 0xFFAE_5E00) {
        return;
    }
    c.a[0] = c.movi(0xFF9C_D3D0);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a12, a0) = (c.a[12], c.a[0]);
    c.wl(a12, a0);
    super::jump_ptr(c, 0xFFAC_C720);
}

/// Process: the level-change sounds (84h, 85h three times, 86h).
pub fn level_change_sounds(c: &mut Ctx) {
    lc_sound(c, 0x84, 0xFFAE_4DA0, 0x10, 0xFFAE_4DF0);
}

pub fn level_change_sounds_2(c: &mut Ctx) {
    lc_sound(c, 0x85, 0xFFAE_4E40, 0x38, 0xFFAE_4E90);
}

pub fn level_change_sounds_3(c: &mut Ctx) {
    lc_sound(c, 0x85, 0xFFAE_4EE0, 0x38, 0xFFAE_4F30);
}

pub fn level_change_sounds_4(c: &mut Ctx) {
    lc_sound(c, 0x85, 0xFFAE_4F80, 0x38, 0xFFAE_4FD0);
}

fn lc_sound(c: &mut Ctx, s: u32, ret: u32, ticks: u32, next: u32) {
    c.a[0] = c.movi(s);
    if c.call(super::sound::sound_call, ret) {
        return;
    }
    c.a[0] = c.movi(ticks);
    c.call(process_sleep, next);
}

pub fn level_change_sounds_5(c: &mut Ctx) {
    c.a[0] = c.movi(0x86);
    if c.call(super::sound::sound_call, 0xFFAE_5020) {
        return;
    }
    super::process::process_die(c);
}

/// Process-stack call: popped up (y speed -4, gravity... FFFD0000) for
/// A10 ticks, then animation 1Eh skipped to its next segment.
pub fn react_pop_up(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFC_0000);
    c.a[1] = c.movi(0xFFFD_0000);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.st_(a8 + 0x20, 1, c.a[1]);
    c.a[0] = c.mov(c.a[10]);
    c.call(process_sleep, 0xFFAD_7BF0);
}

pub fn react_pop_up_slept(c: &mut Ctx) {
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAD_7C40) || super::call_ptr(c, 0xFF9B_A590, 0xFFAD_7C70) {
        return;
    }
    super::pstk_ret(c, 0xFFAD_7C90);
}

/// Knocked hard (6) with a 60006h shake, pushed back 4.
pub fn react_blast(c: &mut Ctx) {
    c.a[6] = c.movk(6);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_CC10) {
        return;
    }
    c.a[11] = c.movi(0x6_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_CC70) {
        return;
    }
    c.a[0] = c.movi(0x4_0000);
    react_push_back(c);
}

pub fn react_proj_blast(c: &mut Ctx) {
    c.a[11] = c.movi(0x6_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_CD20) {
        return;
    }
    react_blast(c);
}

pub fn react_shang_bb_hp(c: &mut Ctx) {
    react_blast(c);
}

pub fn react_liukang_ff_hplk(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_CA20) {
        return;
    }
    react_blast(c);
}

/// Hit by a jump punch: knocked back, animation 4001Ch, then neutral.
pub fn react_jump_punch(c: &mut Ctx) {
    if c.call(sound_group_6, 0xFFAE_8890) {
        return;
    }
    c.a[11] = c.movi(0x4_0004);
    if c.call(super::attack::shake_screen, 0xFFAE_88F0) {
        return;
    }
    c.a[6] = c.movk(1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_8960) || c.call(super::sound::hit_sound_hard, 0xFFAE_8990) {
        return;
    }
    c.a[0] = c.movi(0x1_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_89F0) {
        return;
    }
    c.a[9] = c.movi(0x4_001C);
    super::pstk_call(c, 0xFFAE_8A20, 0xFF9B_B100);
}

pub fn react_jump_punch_done(c: &mut Ctx) {
    react_to_neutral(c);
}

/// Process: Jax's ground pound shake: the screen (90006h) and the
/// opponent (5, 3 times, 4 ticks).
pub fn jax_ff_lplk_shake(c: &mut Ctx) {
    c.a[11] = c.movi(0x9_0006);
    if c.call(super::attack::shake_screen, 0xFFAC_7660) {
        return;
    }
    c.a[0] = c.movi(5);
    c.a[1] = c.movk(3);
    c.a[2] = c.movk(4);
    super::pstk_call(c, 0xFFAC_76A0, 0xFF9B_8780);
}

pub fn jax_ff_lplk_shake_done(c: &mut Ctx) {
    super::process::process_die(c);
}

/// Animation 20h at its start, a hit sound (group 2).
pub fn react_anim_20(c: &mut Ctx) {
    c.a[9] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_B240, 0xFFAD_7AC0) {
        return;
    }
    c.a[0] = c.movk(2);
    c.call(super::sound::sound_group_pick, 0xFFAD_7B00);
}

/// Process-stack call: lifted (react_anim_20, up 2 px/tick) and shaken
/// (30003h, twice, 4 ticks).
pub fn react_ermac_bdb_hk_land(c: &mut Ctx) {
    if c.call(react_anim_20, 0xFFAD_79A0) {
        return;
    }
    c.a[0] = c.movi(0xFFFE_0000);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x3_0003);
    c.a[1] = c.movk(2);
    c.a[2] = c.movk(4);
    super::obj::obj_shake(c);
}

/// Process-stack call: falls (gravity 8) to the ground, stopped there.
pub fn react_drop_land(c: &mut Ctx) {
    c.a[1] = c.movi(0x8_0000);
    let a8 = c.a[8];
    c.st_(a8 + 0x20, 1, c.a[1]);
    land_drop_sleep(c);
}

fn land_drop_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAD_7D40);
}

pub fn react_drop_land_slept(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[0] = c.ld(a8 + 0xB0, 0);
    c.a[1] = c.ld(a13 + 0x200, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(crate::ctx::Cc::Lt) {
        return land_drop_sleep(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFAD_7DD0) || c.call(super::obj::set_on_ground, 0xFFAD_7E00) {
        return;
    }
    super::pstk_ret(c, 0xFFAD_7E20);
}

/// Ermac's slam: lifted and shaken, popped up 8, dropped, damaged (9),
/// slammed (shake 8000Ch, thud), 8 ticks, bounced back up and shaken
/// on landing.
pub fn react_ermac_bdb_hk(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_7460) {
        return;
    }
    super::pstk_call(c, 0xFFAD_7460, 0xFFAD_7980);
}

pub fn react_ermac_bdb_hk_2(c: &mut Ctx) {
    c.a[10] = c.movk(8);
    super::pstk_call(c, 0xFFAD_74E0, 0xFFAD_7B10);
}

pub fn react_ermac_bdb_hk_3(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAD_7550, 0xFFAD_7CA0);
}

pub fn react_ermac_bdb_hk_4(c: &mut Ctx) {
    c.a[10] = c.movi(9);
    if c.call(super::hit::damage_obj, 0xFFAD_7610) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAD_7660) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAD_76B0) {
        return;
    }
    c.a[11] = c.movi(0x8_000C);
    if c.call(super::attack::shake_screen, 0xFFAD_7710)
        || c.call(super::hit::hit_count_dec, 0xFFAD_7740)
        || c.call(super::misc::thud_sound, 0xFFAD_7770)
    {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_77B0) {
        return;
    }
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFAD_7800);
}

pub fn react_ermac_bdb_hk_5(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFC_8000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(4);
    c.a[6] = c.clr();
    c.a[9] = c.movi(0x43);
    super::pstk_call(c, 0xFFAD_78C0, 0xFF9B_41E0);
}

pub fn react_ermac_bdb_hk_6(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFAD_7960) {
        return;
    }
    react_shake_repeat(c);
}

/// Knocked back bleeding: sounds, blood 1, knocked (FFAEC030),
/// animation 20h, back 6 px/tick for 8 ticks, then pushed back 4.
pub fn react_blood_fly_back(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_AD00) {
        return;
    }
    c.a[0] = c.movi(0xF);
    if c.call(super::sound::sound_call, 0xFFAE_AD50) {
        return;
    }
    c.a[0] = c.movk(1);
    if c.call(blood_effect, 0xFFAE_AD90) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_C030);
    c.a[6] = c.movk(1);
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_AE00) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_B240, 0xFFAE_AE50) {
        return;
    }
    c.a[0] = c.movi(0x6_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_AEB0) {
        return;
    }
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFAE_AF00);
}

pub fn react_blood_fly_back_2(c: &mut Ctx) {
    c.a[0] = c.movi(0x4_0000);
    react_push_back(c);
}

/// Hit by Jax's dash punch: knocked (2) and launched forward-up.
pub fn react_jax_ff_hklk(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    c.a[6] = c.movk(2);
    if c.call(hit_react_begin, 0xFFAD_C460) {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_C4A0) || c.call(pick_random_inline2, 0xFFAD_C4D0) {
        return;
    }
    c.a[11] = c.movi(0x6_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_C530) {
        return;
    }
    let (a0, a8) = (c.a[0], c.a[8]);
    c.st_(a0 + 0x140, 1, a8);
    c.a[0] = c.movi(0x8_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_C600, 0xFF9B_41E0);
}

pub fn react_jax_ff_hklk_2(c: &mut Ctx) {
    react_fall_shake(c);
}

/// Hit by Jax's missile: knocked (FFAEC030) and pushed back 4.
pub fn react_jax_bf_hplplk(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_D590) {
        return;
    }
    c.a[11] = c.movi(0x6_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_D5F0) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_C030);
    c.a[6] = c.movk(1);
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_D660) {
        return;
    }
    c.a[0] = c.movi(0x4_0000);
    react_push_back(c);
}

/// Hit by Sektor's teleport uppercut: the attacker's run meter emptied,
/// 360h = 208h, knocked (4), action 616h, launched up.
pub fn react_sektor_ff_lk(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAD_DE80) || c.call(pick_random_inline2, 0xFFAD_DEB0) {
        return;
    }
    c.a[11] = c.movi(0x6_0006);
    if c.call(super::attack::shake_screen, 0xFFAD_DF10) {
        return;
    }
    c.a[0] = c.movi(0xFF82_1E00);
    if c.call(super::misc::call_as_opponent, 0xFFAD_DF70) {
        return;
    }
    c.a[1] = c.movi(0x208);
    let a13 = c.a[13];
    c.st_(a13 + 0x360, 0, c.a[1]);
    c.a[6] = c.movk(4);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_E000) {
        return;
    }
    c.a[0] = c.movi(0x616);
    let a13 = c.a[13];
    c.st_(a13 + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x1_0000);
    c.a[1] = c.movi(0xFFF5_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_E0F0, 0xFF9B_41E0);
}

pub fn react_sektor_ff_lk_2(c: &mut Ctx) {
    react_fall_shake(c);
}

pub fn react_sheeva_df_hp(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(super::sound::opp_char_sound, 0xFFAE_CAD0) {
        return;
    }
    react_blast(c);
}

/// Opponent sound 9, half damage, the blast.
pub fn react_6e(c: &mut Ctx) {
    c.a[0] = c.movk(9);
    if c.call(super::sound::opp_char_sound, 0xFFAE_CB20) || c.call(super::obj::flags_set_half_damage, 0xFFAE_CB50) {
        return;
    }
    react_blast(c);
}

/// Hit by Stryker's flip: knocked (1), then FFAF0F90.
pub fn react_stryker_ff_hkbl(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_A5D0) {
        return;
    }
    super::jump_ptr(c, 0xFFAF_0F90);
}

pub fn react_sonya_df_lp(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if c.call(super::sound::opp_char_sound, 0xFFAE_CBA0) {
        return;
    }
    react_blast(c);
}

/// Pushed by a projectile: sound group 2, knocked (1), 40000h back.
pub fn react_proj_push(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAE_CD70) {
        return;
    }
    c.a[6] = c.movk(1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_CDE0) {
        return;
    }
    c.a[0] = c.movi(0x40000);
    super::jump_ptr(c, 0xFFAE_E340);
}

/// Hit by Kabal's dash: spun (character 6's alternate animation 8) for 30h double frames with a sound every 4th, the combo
/// ended (count kept), then down (or the air reaction).
pub fn react_kabal_bf_lk(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    if super::call_ptr(c, 0xFFAD_BB00, 0xFFAE_C1B0) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_C1F0)
        || super::call_ptr(c, 0xFF82_2B40, 0xFFAE_C220)
        || super::call_ptr(c, 0xFF9B_0190, 0xFFAE_C250)
    {
        return;
    }
    c.a[0] = c.movi(0x617);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x1F0, 0);
    c.push(c.a[0]);
    c.a[0] = c.movk(6);
    c.st_(a8 + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movk(8);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAE_C330) {
        return;
    }
    c.a[0] = c.pop();
    c.st_(a8 + 0x1F0, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAE_C3A0) {
        return;
    }
    c.a[0] = c.movk(4);
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    c.a[10] = c.movi(0x30);
    kabal_spin_sleep(c);
}

fn kabal_spin_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFAE_C440);
}

pub fn react_kabal_bf_lk_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAE_C470) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        if super::call_ptr(c, 0xFFB5_83F0, 0xFFAE_C4E0) {
            return;
        }
        c.a[0] = c.movk(4);
    }
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kabal_spin_sleep(c);
    }
    let a13 = c.a[13];
    c.a[0] = c.ldb(a13 + 0x390);
    c.a[1] = c.ld(a13 + 0x370, 0);
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.clr();
    c.st_(a13 + 0x390, 0, c.a[0]);
    c.st_(a13 + 0x370, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9A_ECE0, 0xFFAE_C600) {
        return;
    }
    c.mmfm_sp(&[0, 1]);
    let a13 = c.a[13];
    c.stb(a13 + 0x390, c.a[0]);
    c.st_(a13 + 0x370, 0, c.a[1]);
    c.a[0] = c.movi(0x617);
    c.st_(a13 + 0x1F0, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_1510, 0xFFAE_C6D0) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFFAF_1130);
    }
    if super::call_ptr(c, 0xFF9B_D1D0, 0xFFAE_C720) || super::call_ptr(c, 0xFFB2_91C0, 0xFFAE_C750) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFFAF_2300);
    }
    c.a[9] = c.movi(0x25);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAE_C7C0) {
        return;
    }
    c.a[0] = c.movi(0x5000C);
    super::pstk_call(c, 0xFFAE_C7F0, 0xFF9B_B840);
}

pub fn react_kabal_bf_lk_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_2300);
}

/// Hit by Stryker's baton charge: half damage, a shake, 30000h back,
/// 30h frames of the hit animation with blood every 6th.
pub fn react_stryker_bf_hp(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_7E80)
        || super::call_ptr(c, 0xFFAD_81C0, 0xFFAD_7EA0)
        || super::call_ptr(c, 0xFF9A_FF10, 0xFFAD_7ED0)
    {
        return;
    }
    c.a[11] = c.movi(0x5000A);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAD_7F30) {
        return;
    }
    c.a[0] = c.movi(0x30000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAD_7F90) || super::call_ptr(c, 0xFFA1_B040, 0xFFAD_7FC0) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFAD_8010) {
        return;
    }
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAD_8050) {
        return;
    }
    c.a[11] = c.movi(0x30);
    c.a[10] = c.movk(6);
    stryker_hit_sleep(c);
}

fn stryker_hit_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAD_80D0);
}

pub fn react_stryker_bf_hp_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] == 0 {
        c.a[0] = c.movk(5);
        if super::call_ptr(c, 0xFFB0_DF70, 0xFFAD_8120) || super::call_ptr(c, 0xFFB5_7D90, 0xFFAD_8150) {
            return;
        }
        c.a[10] = c.movk(6);
    }
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAD_8190) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return stryker_hit_sleep(c);
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

/// Knocked (A6), a shake, sound group 2, a random hit sound, launched
/// (x, y, gravity 4000h), then react_shake_repeat.
fn react_launch(c: &mut Ctx, rets: [u32; 4], x: u32, y: u32, at: u32) {
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, rets[0]) {
        return;
    }
    c.a[11] = c.movi(0x60006);
    if super::call_ptr(c, 0xFFB5_3F20, rets[1]) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, rets[2]) || super::call_ptr(c, 0xFFB5_8140, rets[3]) {
        return;
    }
    c.a[0] = c.movi(x);
    c.a[1] = c.movi(y);
    c.a[2] = c.movi(0x4000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, at, 0xFF9B_41E0);
}

pub fn react_kano_fdf_hklk(c: &mut Ctx) {
    c.a[6] = c.movk(3);
    react_launch(c, [0xFFAE_A570, 0xFFAE_A5D0, 0xFFAE_A610, 0xFFAE_A640], 0x40000, 0xFFFC_0000, 0xFFAE_A6F0);
}

pub fn react_kano_fdf_hklk_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

pub fn react_liukang_ff_hklk(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_B080) || super::call_ptr(c, 0xFFB5_8040, 0xFFAD_B0B0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_B0F0) {
        return;
    }
    c.a[11] = c.movi(0x50005);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAD_B150) {
        return;
    }
    c.a[0] = c.movi(0x60000);
    c.a[1] = c.movi(0xFFFD_0000);
    c.a[2] = c.movi(0x4000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_B200, 0xFF9B_41E0);
}

pub fn react_liukang_ff_hklk_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

pub fn react_kabal_bb_hp(c: &mut Ctx) {
    c.a[11] = c.movi(0x60006);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAE_C8E0) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.movk(1);
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_C950) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::opp_char_sound, 0xFFAE_C990) {
        return;
    }
    c.a[0] = c.movi(0x40000);
    react_push_back(c);
}

/// Thrown by a quake: knocked hard (6), 28000h back, 14h frames of
/// animation 40020h.
pub fn react_quake(c: &mut Ctx) {
    c.a[0] = c.movi(0x113);
    let a = c.a[13] + 0x360;
    c.st_(a, 0, c.a[0]);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.movk(6);
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_CEE0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAE_CF20) {
        return;
    }
    c.a[0] = c.movi(0x28000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAE_CF80) {
        return;
    }
    c.a[10] = c.movk(0x14);
    c.a[9] = c.movi(0x40020);
    super::pstk_call(c, 0xFFAE_CFC0, 0xFF9B_B100);
}

pub fn react_quake_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_2300);
}

pub fn react_kano_db_hplk(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(super::sound::opp_char_sound, 0xFFAE_CA80) {
        return;
    }
    react_blast(c);
}

/// Hit by Mileena's roll: half damage, launched back (A1 written to 360h
/// as the original does, A0 219h unused).
pub fn react_mileena_bbd_hkhp(c: &mut Ctx) {
    c.a[0] = c.movi(0x219);
    let a = c.a[13] + 0x360;
    c.st_(a, 0, c.a[1]);
    c.a[5] = c.clr();
    c.a[6] = c.movk(1);
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_8B40)
        || super::call_ptr(c, 0xFFAF_2330, 0xFFAD_8B70)
        || super::call_ptr(c, 0xFF9A_FF10, 0xFFAD_8BA0)
        || super::call_ptr(c, 0xFFB5_8140, 0xFFAD_8BD0)
    {
        return;
    }
    c.a[0] = c.movi(0xFFFC_8000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(4);
    c.a[6] = c.clr();
    c.a[9] = c.movi(0x43);
    super::pstk_call(c, 0xFFAD_8C90, 0xFF9B_41E0);
}

pub fn react_mileena_bbd_hkhp_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

pub fn react_stryker_fb_lp(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.movk(1);
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAE_8B00) || super::call_ptr(c, 0xFFB5_82D0, 0xFFAE_8B30) {
        return;
    }
    c.a[0] = c.movk(6);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAE_8B70) || super::call_ptr(c, 0xFF9B_D1D0, 0xFFAE_8BA0) {
        return;
    }
    super::jump_ptr(c, 0xFFAE_8C90);
}

/// Stomped by Sheeva: action 30Bh, animation 1Eh; then while Sheeva's
/// action is 20Fh wait for it to change; then the recovery (FFAF14B0).
pub fn react_sheeva_du(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    if super::call_ptr(c, 0xFFAD_BB00, 0xFFAD_AD20) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(hit_react_begin, 0xFFAD_AD60) {
        return;
    }
    c.a[0] = c.movi(0x30B);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_ADE0) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAD_AE30) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAD_AE40, 0xFF9B_B540);
}

pub fn react_sheeva_du_b(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAD_AEC0, 0xFF9B_B540);
}

pub fn react_sheeva_du_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_FA50, 0xFFAD_AF60) {
        return;
    }
    c.cmp(c.a[1], 0x20F);
    if !c.z() {
        return super::jump_ptr(c, 0xFFAF_14B0);
    }
    super::pstk_call(c, 0xFFAD_AFA0, 0xFFAF_1020);
}

pub fn react_sheeva_du_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_14B0);
}

/// Bounced 3 times on the floor by the stomp (animation 1Eh frames).
pub fn react_stomp_bounce(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_AAA0) {
        return;
    }
    c.a[11] = c.movk(3);
    stomp_bounce(c);
}

fn stomp_bounce(c: &mut Ctx) {
    c.a[9] = c.movi(0x1E);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFAD_AB00) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[10] = c.add(c.a[10], 0x20);
    c.a[9] = c.sub(c.a[9], 0x40);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAD_AB80) || super::call_ptr(c, 0xFF9B_CA70, 0xFFAD_ABB0) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFAD_AC00);
}

pub fn react_stomp_bounce_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB0_50B0, 0xFFAD_AC30) {
        return;
    }
    c.a[9] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAD_AC70) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFAD_ACC0);
}

pub fn react_stomp_bounce_c(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return stomp_bounce(c);
    }
    react_sheeva_du_c(c);
}

/// Frozen by Sub-Zero: a dark flash, the hit counted off. Already
/// frozen (610h): the opponent's process gets this reaction and this one
/// thaws at once. Else stop, drawn behind, a frost process when health
/// is 8 or less, action 610h, the frozen palette (character 0Ah: frame
/// 1 on four frames), two shakes, 60h frames; thawed on the ground: to
/// neutral, in the air: a fall.
pub fn react_subzero_df_hp(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_9950, 0xFFAE_D760) {
        return;
    }
    c.a[1] = c.movi(6);
    let a = c.a[13] + 0x360;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFFAE_E630, 0xFFAE_D7C0) || super::call_ptr(c, 0xFF9A_F3D0, 0xFFAE_D7F0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x1F0, 0);
    c.cmp(c.a[0], 0x610);
    if c.z() {
        c.a[7] = c.movi(0xFFAE_D730);
        if super::call_ptr(c, 0xFF9B_8B20, 0xFFAE_E010) {
            return;
        }
        return react_freeze_thaw(c);
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFAE_D870)
        || super::call_ptr(c, 0xFF9B_0190, 0xFFAE_D8A0)
        || super::call_ptr(c, 0xFF82_6B30, 0xFFAE_D8D0)
        || super::call_ptr(c, 0xFF9B_4FE0, 0xFFAE_D900)
    {
        return;
    }
    c.cmp(c.a[0], 8);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[0] = c.movi(0x17);
        if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAE_D980) {
            return;
        }
        c.a[2] = c.movi(0x1C);
        let a = c.a[0] + 0x60;
        c.st_(a, 1, c.a[2]);
    }
    c.a[0] = c.movi(0x610);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    let a = c.a[8] + 0x160;
    c.a[4] = c.ld(a, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFF7);
    c.st_(a, 0, c.a[4]);
    if super::call_ptr(c, 0xFFB0_7A30, 0xFFAE_DAA0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0xA);
    if c.z() {
        c.a[0] = c.ld(c.a[8] + 0x1D0, 1);
        let hit = [0xFF8D_4A00, 0xFF8D_49C0, 0xFF8D_4980, 0xFF8D_4940].iter().any(|&f| {
            c.cmp(c.a[0], f);
            c.z()
        });
        if hit {
            c.a[9] = c.movk(1);
            if super::call_ptr(c, 0xFF9B_B2C0, 0xFFAE_DC50) {
                return;
            }
        }
    }
    c.a[0] = c.movi(4);
    c.a[1] = c.movk(3);
    c.a[2] = c.movk(2);
    super::pstk_call(c, 0xFFAE_DC90, 0xFF9B_87F0);
}

pub fn react_freeze_b(c: &mut Ctx) {
    c.a[0] = c.movi(4);
    c.a[1] = c.movk(3);
    c.a[2] = c.movk(8);
    super::pstk_call(c, 0xFFAE_DD40, 0xFF9B_87F0);
}

pub fn react_freeze_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x60);
    c.call(process_sleep, 0xFFAE_DE00);
}

pub fn react_freeze_thaw(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB0_4340, 0xFFAE_DE30) || super::call_ptr(c, 0xFF9B_1510, 0xFFAE_DE60) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFAF_2300);
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x10000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_DF20, 0xFF9B_41E0);
}

pub fn react_freeze_thaw_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// Hit by a high kick: blood (2), a hit sound, the reaction (A5
/// react_knock_hard), pushed back at 48000h, two frames of the
/// stagger, 0Ah frames slowing (x velocity less 1/64th each), stopped,
/// the recovery; then to neutral.
pub fn react_high_kick(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB0_DF70, 0xFFAD_CBA0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_CBE0) || super::call_ptr(c, 0xFFB5_8140, 0xFFAD_CC10) {
        return;
    }
    c.a[6] = c.movk(1);
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_CC80) {
        return;
    }
    c.a[0] = c.movi(0x4_8000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAD_CCE0) {
        return;
    }
    c.a[9] = c.movi(0x1C);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAD_CD30) || super::call_ptr(c, 0xFF9B_A590, 0xFFAD_CD60) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFAD_CDB0);
}

pub fn react_high_kick_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAD_CDE0) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(process_sleep, 0xFFAD_CE30);
}

pub fn react_high_kick_c(c: &mut Ctx) {
    c.a[10] = c.movk(0xA);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAD_CE90);
}

pub fn react_high_kick_d(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.abs(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 6);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAD_CF20) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        c.a[0] = c.movi(1);
        c.call(process_sleep, 0xFFAD_CE90);
        return;
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFAD_CF60) {
        return;
    }
    c.a[9] = c.movi(0x1C);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAD_CFB0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAD_CFE0, 0xFF9B_B540);
}

pub fn react_high_kick_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_2300);
}

/// Caught in Cyrax's net: 360h = 0Ah, the reaction (Kahn excepted), the
/// hit taken back, sound group 8, action 607h; dragged in (30000h, less
/// 2000h each frame) up to 50h frames, after 28h of them stopping
/// within 46h; 20h frames held; then to neutral, or a fall in the air.
pub fn react_cyrax_bb_lk(c: &mut Ctx) {
    c.a[1] = c.movi(0xA);
    let a = c.a[13] + 0x360;
    c.st_(a, 0, c.a[1]);
    c.a[6] = c.movk(1);
    if c.call(kahn_no_override, 0xFFAD_B410) {
        return;
    }
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_B450) || super::call_ptr(c, 0xFF9A_F3D0, 0xFFAD_B480) {
        return;
    }
    c.a[0] = c.movk(8);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_B4C0)
        || super::call_ptr(c, 0xFF9B_0310, 0xFFAD_B4F0)
        || super::call_ptr(c, 0xFF9B_0190, 0xFFAD_B520)
    {
        return;
    }
    c.a[1] = c.movi(0x607);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    c.a[9] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFAD_B5B0) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAD_B5F0) {
        return;
    }
    c.a[11] = c.movi(0x3_0000);
    c.a[10] = c.movi(0x2000);
    c.a[0] = c.movi(0x50);
    net_drag(c);
}

fn net_drag(c: &mut Ctx) {
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    c.a[11] = c.sub(c.a[11], c.a[10]);
    c.a[0] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAD_B6D0) {
        return;
    }
    super::pstk_call(c, 0xFFAD_B6D0, 0xFFAD_BA50);
}

pub fn react_cyrax_bb_lk_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.cmp(c.a[0], 0x28);
    let mut stop = false;
    if !c.cc(crate::ctx::Cc::Hi) {
        if super::call_ptr(c, 0xFF82_5EC0, 0xFFAD_B7C0) {
            return;
        }
        c.cmp(c.a[3], 0x46);
        stop = c.c();
    }
    if !stop {
        c.a[0] = c.ld(c.a[13] + 0x230, 0);
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            return net_drag(c);
        }
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFAD_B850) {
        return;
    }
    c.a[10] = c.movi(0x20);
    super::pstk_call(c, 0xFFAD_B870, 0xFFAD_BA50);
}

pub fn react_cyrax_bb_lk_c(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return super::pstk_call(c, 0xFFAD_B870, 0xFFAD_BA50);
    }
    if super::call_ptr(c, 0xFF9B_1510, 0xFFAD_B920) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFAF_2300);
    }
    c.a[0] = c.clr();
    c.a[1] = c.clr();
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_B9C0, 0xFF9B_41E0);
}

pub fn react_cyrax_bb_lk_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

/// A process-stack call: a frame and an animation tick.
pub fn react_3e_tick(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAD_BAA0);
}

pub fn react_3e_tick_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAD_BAD0) {
        return;
    }
    super::pstk_ret(c, 0xFFAD_BAF0);
}

/// Hit by Reptile's slide: grounded goes neutral at once; in the air
/// stance anim for 14h frames first.
pub fn react_reptile_bf_lk(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1510, 0xFFAD_8EE0) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFFAF_2300);
    }
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_8F50) || super::call_ptr(c, 0xFFB0_3210, 0xFFAD_8F80) {
        return;
    }
    c.a[10] = c.movk(0x14);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAD_8FE0);
}

pub fn react_reptile_bf_lk_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAD_9010) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFAD_8FE0);
        return;
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

/// Hit by Nightwolf's charge: shake, a sound, knocked back flying
/// (4, -3, gravity 6000h).
pub fn react_nightwolf_charge(c: &mut Ctx) {
    c.a[6] = c.movk(3);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAE_A310) {
        return;
    }
    c.a[11] = c.movi(0x6_0006);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAE_A370) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAE_A3B0) || super::call_ptr(c, 0xFFB5_8140, 0xFFAE_A3E0) {
        return;
    }
    c.a[0] = c.movi(0x4_0000);
    c.a[1] = c.movi(0xFFFD_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_A490, 0xFF9B_41E0);
}

pub fn react_nightwolf_charge_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// Hit by Shang's ground flame: thrown up (-3, -9, gravity 6000h).
pub fn react_shang_fbb_lk(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.movk(1);
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_C980) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_C9C0)
        || super::call_ptr(c, 0xFF9B_3FB0, 0xFFAD_C9F0)
        || super::call_ptr(c, 0xFF9B_C6F0, 0xFFAD_CA20)
    {
        return;
    }
    c.a[0] = c.movi(0xFFFD_0000);
    c.a[1] = c.movi(0xFFF7_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_CAD0, 0xFF9B_41E0);
}

pub fn react_shang_fbb_lk_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

/// Not below the ground line.
pub fn clamp_to_ground(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[1], c.a[0]);
    if !c.cc(crate::ctx::Cc::Gt) {
        let a = c.a[8] + 0xB0;
        c.st_(a, 0, c.a[1]);
    }
}

/// Lifted by Kitana's fan (action 624h, half damage): shaken, rising
/// slowly while low, drifting 2 away, wobbling for 40h frames.
pub fn react_kitana_bbb_hp(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_97D0) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_A4A0, 0xFFAD_9820) {
        return;
    }
    c.a[1] = c.movi(0x624);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF9A_FF10, 0xFFAD_9890) {
        return;
    }
    c.a[6] = c.clr();
    if super::call_ptr(c, 0xFF9B_4840, 0xFFAD_98D0) {
        return;
    }
    c.cmp(c.a[0], 0xA8);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[6] = c.movi(0xFFFF_0000);
    }
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[6]);
    c.a[0] = c.movk(4);
    c.a[1] = c.movk(3);
    c.a[2] = c.movk(8);
    super::pstk_call(c, 0xFFAD_9980, 0xFF9B_87F0);
}

pub fn react_kitana_bbb_hp_b(c: &mut Ctx) {
    c.a[6] = c.clr();
    if super::call_ptr(c, 0xFF9B_4840, 0xFFAD_9A30) {
        return;
    }
    c.cmp(c.a[0], 0xF0);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[6] = c.movi(0xFFFF_0000);
    }
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[6]);
    c.a[0] = c.movi(0x2_0000);
    if super::call_ptr(c, 0xFFAD_9D20, 0xFFAD_9B00) {
        return;
    }
    if !c.c() {
        c.a[0] = c.neg(c.a[0]);
    }
    if super::call_ptr(c, 0xFF82_2BA0, 0xFFAD_9B50) {
        return;
    }
    c.a[10] = c.movk(3);
    c.a[9] = c.movk(4);
    c.a[11] = c.movi(0x40);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAD_9BE0);
}

pub fn react_kitana_bbb_hp_c(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] == 0 {
        c.a[10] = c.movk(3);
        c.a[9] = c.neg(c.a[9]);
        c.a[0] = c.mov(c.a[9]);
        c.a[1] = c.mov(c.a[9]);
        if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAD_9C60) {
            return;
        }
    }
    if super::call_ptr(c, 0xFF9B_4840, 0xFFAD_9C90) {
        return;
    }
    c.cmp(c.a[0], 0xF0);
    if !c.cc(crate::ctx::Cc::Ls) {
        c.a[0] = c.clr();
        let a = c.a[8] + 0x60;
        c.st_(a, 1, c.a[0]);
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        c.a[0] = c.movi(1);
        c.call(process_sleep, 0xFFAD_9BE0);
        return;
    }
    super::jump_ptr(c, 0xFFAF_2300);
}

/// Frozen on classic Sub-Zero's ice (action 628h, 50h frames, 38h for
/// proc flag 0 clear... ): slides between A10 and A11 (x) at 1 until
/// the time runs out (react_to_neutral). Without proc flag 0 only when
/// the ice (side_x07_find) is more than 20h along.
pub fn react_csubzero_db_lk(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_82A0) || super::call_ptr(c, 0xFF9B_15F0, 0xFFAD_82D0) {
        return;
    }
    if !c.c() {
        if super::call_ptr(c, 0xFFAD_89D0, 0xFFAD_8300) {
            return;
        }
        if c.z() {
            return super::jump_ptr(c, 0xFF9C_D3D0);
        }
        c.a[1] = c.ld(c.a[0] + 0x60, 1);
        c.cmp(c.a[1], 0x20);
        if !c.cc(crate::ctx::Cc::Hi) {
            return super::jump_ptr(c, 0xFF9C_D3D0);
        }
    }
    c.a[1] = c.movi(0x26);
    let a = c.a[13] + 0x360;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF9B_0190, 0xFFAD_8420) || super::call_ptr(c, 0xFF9B_D1D0, 0xFFAD_8450) {
        return;
    }
    c.a[0] = c.movi(0x628);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFAD_84E0) {
        return;
    }
    c.a[14] = c.movi(0x50);
    if super::call_ptr(c, 0xFF9B_15F0, 0xFFAD_8530) {
        return;
    }
    if !c.c() {
        c.a[14] = c.movi(0x38);
    }
    let a = c.a[13] + 0x310;
    c.st_(a, 0, c.a[14]);
    c.a[0] = c.movk(8);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_85C0) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAD_8600) {
        return;
    }
    c.a[2] = c.ld(c.a[8] + 0x90, 0);
    c.a[3] = c.mov(c.a[2]);
    c.a[2] = c.sub(c.a[2], c.a[10]);
    c.a[3] = c.sub(c.a[3], c.a[11]);
    c.a[2] = c.abs(c.a[2]);
    c.a[3] = c.abs(c.a[3]);
    c.cmp(c.a[3], c.a[2]);
    if c.c() {
        return csz_slide_back(c);
    }
    csz_slide_fwd(c)
}

/// FFAD8690: toward A11.
fn csz_slide_fwd(c: &mut Ctx) {
    c.a[0] = c.movi(0x1_0000);
    if super::call_ptr(c, 0xFF82_2BA0, 0xFFAD_86F0) {
        return;
    }
    c.call(react_csubzero_db_lk_tick, 0xFFAD_8710);
}

/// FFAD8780: toward A10.
fn csz_slide_back(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_0000);
    if super::call_ptr(c, 0xFF82_2BA0, 0xFFAD_87E0) {
        return;
    }
    c.call(react_csubzero_db_lk_tick, 0xFFAD_8800);
}

pub fn react_csubzero_db_lk_b(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[8] + 0x90, 0);
    c.a[2] = c.sub(c.a[2], c.a[11]);
    c.a[2] = c.abs(c.a[2]);
    c.cmp(c.a[2], 5);
    if c.cc(crate::ctx::Cc::Hi) {
        c.call(react_csubzero_db_lk_tick, 0xFFAD_8710);
        return;
    }
    csz_slide_back(c)
}

pub fn react_csubzero_db_lk_c(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[8] + 0x90, 0);
    c.a[2] = c.sub(c.a[2], c.a[10]);
    c.a[2] = c.abs(c.a[2]);
    c.cmp(c.a[2], 5);
    if c.cc(crate::ctx::Cc::Hi) {
        c.call(react_csubzero_db_lk_tick, 0xFFAD_8800);
        return;
    }
    csz_slide_fwd(c)
}

/// A frame (the CALLR return moved to the process stack): anim, count
/// down 310h; at 0 back to neutral.
pub fn react_csubzero_db_lk_tick(c: &mut Ctx) {
    c.a[0] = c.pop();
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[0]);
    c.wl(a, v);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAD_8900);
}

pub fn react_csubzero_db_lk_tick_b(c: &mut Ctx) {
    let a12 = c.a[12];
    c.a[14] = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAD_8950) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x310, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        return super::jump_ptr(c, 0xFFAF_2300);
    }
    let a = c.a[13] + 0x310;
    c.st_(a, 0, c.a[0]);
    super::jump_ptr(c, c.a[14]);
}

/// Hit by Nightwolf's hatchet uppercut: blood, a sound, half damage,
/// knocked up (1, -8, gravity 6000h).
pub fn react_nightwolf_df_hp(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_DF70, 0xFFAD_C6D0) {
        return;
    }
    c.a[0] = c.movk(9);
    if super::call_ptr(c, 0xFFB5_A6C0, 0xFFAD_C710) || super::call_ptr(c, 0xFF9A_FF10, 0xFFAD_C740) {
        return;
    }
    c.a[6] = c.movk(1);
    c.a[5] = c.clr();
    c.a[7] = c.movi(0xFFAE_B2B0);
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_C7B0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_C7F0) {
        return;
    }
    c.a[0] = c.movi(0x1_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_C8A0, 0xFF9B_41E0);
}

pub fn react_nightwolf_df_hp_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

/// Hit by Sonya/Kitana's air dive (207h): shake, knocked away (5, -5,
/// gravity 8000h).
pub fn react_sonya_kitana_207(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAE_AA90) || super::call_ptr(c, 0xFFB5_8140, 0xFFAE_AAC0) {
        return;
    }
    c.a[11] = c.movi(0x8_0008);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAE_AB20) {
        return;
    }
    c.a[6] = c.movk(1);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAE_AB70) {
        return;
    }
    c.a[0] = c.movi(0x5_0000);
    c.a[1] = c.movi(0xFFFB_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_AC30, 0xFF9B_41E0);
}

pub fn react_sonya_kitana_207_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// Hit by Kung Lao's dive kick (action 62Bh, half damage): blood,
/// shake, knocked up (2, -C, gravity 6000h).
pub fn react_kunglao_fdf_rn(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.movk(4);
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_EA60) || super::call_ptr(c, 0xFF9A_FF10, 0xFFAD_EA90) {
        return;
    }
    c.a[0] = c.movi(0x62B);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_DF70, 0xFFAD_EB10) {
        return;
    }
    c.a[11] = c.movi(0x6_0006);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAD_EB70) || super::call_ptr(c, 0xFFB5_8140, 0xFFAD_EBA0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_EBE0) {
        return;
    }
    c.a[0] = c.movi(0x2_0000);
    c.a[1] = c.movi(0xFFF4_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAD_EC90, 0xFF9B_41E0);
}

pub fn react_kunglao_fdf_rn_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

/// C: the opponent's object flag bit 4 (flipped) clear.
pub fn opp_obj_f0_clear(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[13] + 0x140, 1);
    c.a[4] = c.ld(c.a[4] + 0xF0, 0);
    c.btst(c.a[4], 4);
    let z = c.z();
    c.setc(z);
}

/// Hit by Kabal's spin: blood 9, a sound, the spin anim, shake; then
/// neutral.
pub fn react_kabal_bbb_rn(c: &mut Ctx) {
    c.a[6] = c.clr();
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_A390) {
        return;
    }
    c.a[0] = c.movk(9);
    if super::call_ptr(c, 0xFFB0_DF70, 0xFFAD_A3D0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAD_A410) {
        return;
    }
    c.a[9] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFAD_A460) {
        return;
    }
    c.a[11] = c.movi(0x3_000C);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAD_A4C0) {
        return;
    }
    c.a[0] = c.movi(0x4_000D);
    super::pstk_call(c, 0xFFAD_A4F0, 0xFF9B_B840);
}

pub fn react_kabal_bbb_rn_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_2300);
}

/// The other side's process 707h/807h (classic Sub-Zero's ice).
pub fn side_x07_find(c: &mut Ctx) {
    c.a[0] = c.movi(0x807);
    c.a[1] = c.ld(c.a[8] + 0x1C0, 0);
    c.cmp(c.a[1], 1);
    if !c.z() {
        c.a[0] = c.movi(0x707);
    }
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    super::jump_ptr(c, 0xFF96_A170);
}

/// Hit by Mileena's roll in the air (360h = 218h): knocked hard, shake,
/// then the push-back reaction.
pub fn react_mileena_ff_air(c: &mut Ctx) {
    c.a[0] = c.movi(0x218);
    let a = c.a[13] + 0x360;
    c.st_(a, 0, c.a[0]);
    if super::call_ptr(c, 0xFFB5_8140, 0xFFAD_8D90) {
        return;
    }
    c.a[5] = c.movi(0xFFAE_BFD0);
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_8E00) || super::call_ptr(c, 0xFFAF_2330, 0xFFAD_8E30) {
        return;
    }
    c.a[11] = c.movi(0x4_0004);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAD_8E90) {
        return;
    }
    super::jump_ptr(c, 0xFFAE_E310);
}

/// Released from Sonya's leg grab: flung (4, -6, gravity A000h).
pub fn react_sonya_bbd_hk(c: &mut Ctx) {
    c.a[0] = c.movi(0x4_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movk(5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_D260, 0xFF9B_41E0);
}

pub fn react_sonya_bbd_hk_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

/// Hit by the spear: the reaction start, then pushed back by 4.
pub fn spear_victim_hit(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.clr();
    if super::call_ptr(c, 0xFFAE_B880, 0xFFAD_A080) {
        return;
    }
    c.a[0] = c.movi(0x4_0000);
    super::jump_ptr(c, 0xFFAE_E340);
}

/// Air grab: (the opponent flagged 4 unless 230h), both on the ground,
/// moved onto the opponent, flipped, 40h back.
pub fn jump_attack_grab_pos(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    if c.z() {
        c.a[0] = c.movi(0xFF9B_0190);
        if super::call_ptr(c, 0xFF9B_9050, 0xFFAC_BE70) {
            return;
        }
    }
    if super::call_ptr(c, 0xFF9B_D1D0, 0xFFAC_BEA0)
        || super::call_ptr(c, 0xFF9B_86B0, 0xFFAC_BED0)
        || super::call_ptr(c, 0xFF9B_C6F0, 0xFFAC_BF00)
    {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFC0);
    c.a[1] = c.clr();
    super::call_ptr(c, 0xFF9B_CBA0, 0xFFAC_BF60);
}

/// Blocking a low punch: pushed back 3,3.
pub fn block_low_punch_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x3_0000);
    c.a[1] = c.movi(0x3_0000);
    c.a[7] = c.clr();
    super::jump_ptr(c, 0xFFAF_1C00);
}

/// Process entry for a forced reaction: A10 indexes reaction_table.
pub fn reaction_dispatch(c: &mut Ctx) {
    c.a[10] = c.sll(c.a[10], 5);
    c.a[10] = c.add(c.a[10], 0xFFAD_5C00);
    c.a[10] = c.ld(c.a[10], 1);
    super::jump_ptr(c, c.a[10]);
}

/// Touching Sub-Zero's ice clone: frost (spawn_misc 3), sound, then
/// frozen like by the ice ball.
pub fn ice_clone_touch_proc(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAE_D6F0) {
        return;
    }
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFB5_A6C0, 0xFFAE_D730) {
        return;
    }
    react_subzero_df_hp(c)
}
