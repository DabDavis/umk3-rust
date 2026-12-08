//! Per-character special moves (the handlers make-specials runs).

#![allow(unused_imports)]
use crate::ctx::{Cc, Ctx};
use crate::Func;

use super::obj::{move_to_opponent, process_must_exist};
use super::process::process_sleep;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFA5_1D10, scorpion_db_hp),
    f!(0xFFA5_2070, scorpion_db_hp_done),
    f!(0xFFA5_26F0, camera_proc_retarget),
    f!(0xFFA5_20D0, scorpion_tele_air),
    f!(0xFFA5_2390, scorpion_tele_hit),
    f!(0xFFA5_2600, scorpion_tele_hit_slept),
    f!(0xFFA5_26D0, scorpion_tele_hit_done),
    f!(0xFFA5_4040, scorpion_tele_blocked),
    f!(0xFFA5_4340, scorpion_tele_blocked_up),
    f!(0xFFAC_CCB0, land_to_neutral),
    f!(0xFFAC_CD20, land_to_neutral_done),
    f!(0xFFA5_4720, stryker_ff_hkbl_land),
    f!(0xFFAD_A5F0, stryker_ff_hkbl_victim),
    f!(0xFFAD_A700, stryker_ff_hkbl_victim_2),
    f!(0xFFA5_D330, sindel_bbf_anim),
    f!(0xFFA5_D490, sindel_bbf_fly),
    f!(0xFFA5_D5E0, sindel_bbf_fly_landed),
    f!(0xFFA5_2FD0, stryker_fb_lp),
    f!(0xFFA5_3170, stryker_fb_lp_2),
    f!(0xFFA5_3270, stryker_fb_lp_3),
    f!(0xFFA5_32F0, stryker_fb_lp_4),
    f!(0xFFA5_33F0, stryker_fb_lp_5),
    f!(0xFFAC_55F0, smoke_uu_rnbl),
    f!(0xFFAC_56E0, smoke_uu_rnbl_2),
    f!(0xFFAC_5780, smoke_uu_rnbl_3),
    f!(0xFFAC_0600, reptile_ud_hk),
    f!(0xFFAC_06E0, reptile_ud_hk_b),
    f!(0xFFAC_07C0, reptile_ud_hk_c),
    f!(0xFFA5_08A0, jade_df_lk),
    f!(0xFFA5_0B20, jade_df_lk_b),
    f!(0xFFA5_0BB0, jade_df_lk_c),
    f!(0xFFA5_0CA0, jade_df_lk_d),
    f!(0xFFA5_0E00, jade_df_lk_e),
    f!(0xFFA5_0EB0, jade_df_lk_f),
    f!(0xFFA5_1040, jade_df_lk_g),
    f!(0xFFAC_0820, jade_bf_hk),
    f!(0xFFAC_0970, jade_glow_proc),
    f!(0xFFAC_0A40, jade_glow_proc_b),
    f!(0xFFAC_0A80, jade_glow_proc_c),
    f!(0xFFAC_0B00, jade_glow_wait),
    f!(0xFFAC_0B70, jade_glow_wait_b),
    f!(0xFFAC_0C00, jade_glow_pal_back),
    f!(0xFFA5_8560, sonya_kitana_207),
    f!(0xFFA5_8700, sonya_kitana_207_b),
    f!(0xFFA5_8950, sonya_kitana_207_c),
    f!(0xFFA5_8B70, sonya_kitana_207_d),
    f!(0xFFA5_8C80, sonya_kitana_207_e),
    f!(0xFFA5_BF50, teleport_behind),
    f!(0xFFA5_4690, xvel_damp_64),
    f!(0xFFAC_4360, kano_df_hplk),
    f!(0xFFAC_4500, kano_df_hplk_b),
    f!(0xFFAC_4610, kano_df_hplk_c),
    f!(0xFFAC_4680, kano_df_hplk_d),
    f!(0xFFAC_4700, kano_df_hplk_e),
    f!(0xFFA5_27F0, kabal_bf_lk),
    f!(0xFFA5_29F0, kabal_bf_lk_b),
    f!(0xFFA5_2C30, kabal_bf_lk_c),
    f!(0xFFA5_2C50, kabal_dash_hit_at),
    f!(0xFFA5_2DA0, kabal_dash_hit_b),
    f!(0xFFA5_2E60, kabal_dash_hit_c),
    f!(0xFFA5_2F00, kabal_dash_hit_d),
    f!(0xFFA5_2F20, kabal_dash_hit),
    f!(0xFFA5_B190, kunglao_ud_hk),
    f!(0xFFA5_B3C0, kunglao_ud_hk_b),
    f!(0xFFA5_B3F0, air_cb_kunglao_ud_hk),
    f!(0xFFA5_B590, air_cb_kunglao_ud_hk_b),
    f!(0xFFA5_B7B0, air_cb_kunglao_ud_hk_c),
    f!(0xFFA4_FE30, mileena_ff_lkhp),
    f!(0xFFA4_FFD0, mileena_ff_lkhp_b),
    f!(0xFFA5_0420, mileena_ff_lkhp_c),
    f!(0xFFA5_04C0, mileena_ff_lkhp_d),
    f!(0xFFA5_0510, mileena_ff_lkhp_e),
    f!(0xFFA5_0540, mileena_ff_air),
    f!(0xFFA5_0870, mileena_ff_air_b),
    f!(0xFFA5_6690, air_cb_sheeva_land),
    f!(0xFFAC_89A0, sindel_fff_hp),
    f!(0xFFAC_8AA0, sindel_fff_hp_b),
    f!(0xFFAC_8CB0, sindel_scream_frame),
    f!(0xFFAC_9180, sindel_scream_hold_frame),
    f!(0xFFA5_67A0, sheeva_stomp_pin),
    f!(0xFFA5_3430, stryker_ff_hkbl),
    f!(0xFFA5_36B0, stryker_ff_hkbl_b),
    f!(0xFFA5_39E0, stryker_ff_hkbl_c),
    f!(0xFFA5_3EA0, stryker_ff_hkbl_d),
    f!(0xFFA5_3FA0, stryker_ff_hkbl_e),
    f!(0xFFA5_4020, stryker_ff_hkbl_f),
    f!(0xFFA5_B050, tele_upper_hit_chk),
    f!(0xFFA5_B020, air_cb_sektor_ff_lk),
    f!(0xFFA5_B7E0, kunglao_du),
    f!(0xFFA5_B9F0, kunglao_du_b),
    f!(0xFFA5_BC30, kunglao_du_c),
    f!(0xFFA5_BE70, kunglao_du_d),
    f!(0xFFAC_8900, kunglao_spin_tick),
    f!(0xFFA4_F090, xvel_damp_8),
    f!(0xFFA5_6850, liukang_ff_hklk),
    f!(0xFFA5_6BF0, liukang_ff_hklk_b),
    f!(0xFFA5_6DC0, liukang_ff_hklk_c),
    f!(0xFFA5_6E80, liukang_ff_hklk_d),
    f!(0xFFA5_6F70, liukang_ff_hklk_e),
    f!(0xFFA5_7030, liukang_ff_hklk_f),
    f!(0xFFA5_7110, liukang_ff_hklk_g),
    f!(0xFFAC_7A70, kano_df_lplk),
    f!(0xFFAC_7B80, kano_df_lplk_b),
    f!(0xFFAC_7C80, kano_df_lplk_c),
    f!(0xFFAC_7CE0, kano_df_lplk_d),
    f!(0xFFAC_7F80, kano_df_lplk_e),
    f!(0xFFAC_8050, kano_df_lplk_f),
    f!(0xFFAC_8160, kano_df_lplk_g),
    f!(0xFFAC_81E0, kano_df_lplk_h),
    f!(0xFFAC_8290, kano_df_lplk_i),
    f!(0xFFAC_8350, kano_df_lplk_j),
    f!(0xFFAC_8370, kano_grab_victim_wait),
    f!(0xFFAC_8400, kano_grab_victim_wait_b),
    f!(0xFFAC_8480, kunglao_fdf_rn),
    f!(0xFFAC_85E0, kunglao_fdf_rn_b),
    f!(0xFFAC_8680, kunglao_fdf_rn_c),
    f!(0xFFAC_88B0, kunglao_fdf_rn_d),
    f!(0xFFAC_94D0, close_hp_special),
    f!(0xFFAC_9580, nightwolf_df_hp),
    f!(0xFFAC_95C0, swing_attack),
    f!(0xFFAC_96D0, swing_attack_b),
    f!(0xFFAC_9790, swing_attack_c),
    f!(0xFFAC_9940, swing_attack_d),
    f!(0xFFAC_00E0, stryker_bf_hp),
    f!(0xFFAC_01C0, stryker_bf_hp_b),
    f!(0xFFAC_0270, stryker_bf_hp_c),
    f!(0xFFAC_05B0, stryker_bf_hp_d),
    f!(0xFFAC_5E40, jax_ff_lplk),
    f!(0xFFAC_5FB0, jax_ff_lplk_b),
    f!(0xFFAC_6070, jax_ff_lplk_c),
    f!(0xFFAC_6110, jax_ff_lplk_d),
    f!(0xFFAC_6200, jax_ff_lplk_e),
    f!(0xFFAC_6290, jax_ff_lplk_f),
    f!(0xFFAC_6550, jax_ff_lplk_g),
    f!(0xFFAC_6630, jax_ff_lplk_h),
    f!(0xFFAC_6700, jax_ff_lplk_i),
    f!(0xFFAC_67E0, jax_ff_lplk_j),
    f!(0xFFAC_68B0, jax_ff_lplk_k),
    f!(0xFFAC_6990, jax_ff_lplk_l),
    f!(0xFFAC_6D50, jax_ff_lplk_m),
    f!(0xFFAC_6E00, jax_ff_lplk_n),
    f!(0xFFAC_6E70, jax_ff_lplk_o),
    f!(0xFFAC_6ED0, jax_ff_lplk_blood),
    f!(0xFFAC_6F10, jax_ff_lplk_hold_pos),
    f!(0xFFAC_7380, jax_lp_mash),
    f!(0xFFAC_7530, jax_ff_lplk_p),
    f!(0xFFAC_75D0, jax_ff_lplk_q),
    f!(0xFFAC_7740, jax_grab_victim),
    f!(0xFFAC_77D0, jax_grab_victim_b),
    f!(0xFFAC_7850, jax_gotcha_wall),
    f!(0xFFAC_79C0, jax_gotcha_wall_b),
    f!(0xFFA4_F350, mileena_bbd_hkhp),
    f!(0xFFA4_F480, mileena_bbd_hkhp_b),
    f!(0xFFA4_F720, mileena_bbd_hkhp_c),
    f!(0xFFA4_F860, mileena_bbd_hkhp_d),
    f!(0xFFA4_FCB0, mileena_bbd_hkhp_e),
    f!(0xFFA4_FE00, mileena_bbd_hkhp_f),
    f!(0xFFA5_DB40, sonya_bbd_hk),
    f!(0xFFA5_DCA0, sonya_bbd_hk_b),
    f!(0xFFA5_DE60, sonya_bbd_hk_c),
    f!(0xFFA5_E1A0, sonya_bbd_hk_d),
    f!(0xFFA5_E680, sonya_bbd_hk_e),
    f!(0xFFA5_E890, sonya_bbd_hk_f),
    f!(0xFFA5_EAB0, sonya_bbd_hk_g),
    f!(0xFFA5_EC40, sonya_bbd_hk_h),
    f!(0xFFA5_ED60, sonya_bbd_hk_i),
    f!(0xFFA5_ED90, air_cb_sonya_bbd_hk),
    f!(0xFFA5_EDE0, sonya_bbd_hit),
    f!(0xFFA5_F080, sonya_bbd_opp_action),
    f!(0xFFA5_14F0, reptile_bf_lk),
    f!(0xFFA5_1650, reptile_bf_lk_b),
    f!(0xFFA5_1810, reptile_bf_lk_c),
    f!(0xFFA5_1900, reptile_bf_lk_d),
    f!(0xFFA5_1A00, reptile_bf_lk_e),
    f!(0xFFA5_1AC0, reptile_bf_lk_f),
    f!(0xFFA5_1BB0, reptile_bf_lk_g),
    f!(0xFFA5_1C30, reptile_bf_lk_h),
    f!(0xFFA5_D640, nightwolf_charge),
    f!(0xFFA5_D810, nightwolf_charge_b),
    f!(0xFFA5_D890, nightwolf_charge_c),
    f!(0xFFA5_D990, nightwolf_charge_d),
    f!(0xFFA5_DAC0, nightwolf_charge_e),
    f!(0xFFA5_55A0, sheeva_du),
    f!(0xFFA5_57B0, sheeva_du_b),
    f!(0xFFA5_59A0, sheeva_du_c),
    f!(0xFFA5_5A10, sheeva_du_d),
    f!(0xFFA5_5AF0, sheeva_du_e),
    f!(0xFFA5_5BF0, sheeva_du_f),
    f!(0xFFA5_5C70, sheeva_du_g),
    f!(0xFFA5_5D50, sheeva_du_h),
    f!(0xFFA5_5DD0, sheeva_du_i),
    f!(0xFFA5_5EB0, sheeva_du_j),
    f!(0xFFA5_5F30, sheeva_du_k),
    f!(0xFFA5_5FD0, sheeva_du_l),
    f!(0xFFA5_5FF0, sheeva_stomp_land),
    f!(0xFFA5_61F0, sheeva_stomp_land_b),
    f!(0xFFA5_6240, sheeva_stomp_impact),
    f!(0xFFA5_6400, sheeva_stomp_impact_b),
    f!(0xFFA5_8CF0, cyrax_fd_bl),
    f!(0xFFA5_8EC0, cyrax_fd_bl_b),
    f!(0xFFA5_9270, cyrax_fd_bl_c),
    f!(0xFFA5_9400, cyrax_parts_proc),
    f!(0xFFA5_97C0, cyrax_parts_proc_b),
    f!(0xFFAC_0C80, kitana_bbb_hp),
    f!(0xFFAC_0D80, kitana_bbb_hp_b),
    f!(0xFFAC_0EC0, kitana_bbb_hp_c),
    f!(0xFFAC_10B0, kitana_bbb_hp_d),
    f!(0xFFAC_12B0, kitana_bbb_hp_e),
    f!(0xFFAC_1310, kitana_bbb_hp_trail),
    f!(0xFFAC_14E0, kitana_bbb_hp_trail_b),
    f!(0xFFA5_9900, cyrax_part_fly),
    f!(0xFFA5_9BE0, cyrax_part_fly_b),
    f!(0xFFA5_9CF0, cyrax_part_fly_c),
    f!(0xFFA5_9D60, cyrax_tele_piece),
    f!(0xFFA5_9E80, cyrax_tele_piece_b),
    f!(0xFFA4_E930, kano_fdf_hklk),
    f!(0xFFA4_ECB0, kano_fdf_hklk_b),
    f!(0xFFA4_EE60, kano_fdf_hklk_c),
    f!(0xFFA4_F060, kano_fdf_hklk_d),
    f!(0xFFA4_F320, kano_fdf_hklk_e),
    f!(0xFFA5_F720, jax_ff_hklk),
    f!(0xFFA5_F870, jax_ff_hklk_b),
    f!(0xFFA5_F970, jax_ff_hklk_c),
    f!(0xFFA5_FA80, jax_ff_hklk_d),
    f!(0xFFA5_FE20, jax_ff_hklk_e),
    f!(0xFFA5_FEE0, jax_ff_hklk_f),
    f!(0xFFA5_FF80, jax_ff_hklk_g),
    f!(0xFFA5_FF90, subzero_db_lp),
    f!(0xFFA6_0380, subzero_clone_land),
    f!(0xFFA6_04B0, subzero_clone_land_b),
    f!(0xFFA6_04D0, ice_clone_proc),
    f!(0xFFA6_0870, ice_clone_proc_b),
    f!(0xFFA6_0990, ice_clone_proc_c),
    f!(0xFFA6_0A50, ice_clone_shatter),
    f!(0xFFA6_0B40, ice_clone_shatter_b),
    f!(0xFFA6_0C50, ice_clone_shake),
    f!(0xFFA6_0D00, ice_clone_shake_b),
    f!(0xFFA6_0DF0, ice_clone_shake_c),
    f!(0xFFA6_0E70, ice_clone_touch),
    f!(0xFFA5_A7B0, sektor_smoke_ff_lk),
    f!(0xFFA5_A9E0, sektor_smoke_ff_lk_b),
    f!(0xFFA5_AD40, sektor_smoke_ff_lk_c),
    f!(0xFFA5_AFF0, sektor_smoke_ff_lk_d),
    f!(0xFFA5_C290, sindel_bbf_hk),
    f!(0xFFA5_C440, sindel_bbf_hk_b),
    f!(0xFFA5_C620, sindel_bbf_hk_c),
    f!(0xFFA5_CC60, sindel_bbf_hk_d),
    f!(0xFFA5_CC70, sindel_fly_descend),
    f!(0xFFA5_CC90, sindel_fly_descend_b),
    f!(0xFFA5_CD80, sindel_fly_descend_c),
    f!(0xFFA5_CE20, sindel_bbf_fast),
    f!(0xFFA5_D060, sindel_bbf_accel),
    f!(0xFFA5_D1D0, sindel_bbf_hold),
    f!(0xFFA5_D290, sindel_bbf_hold_b),
    f!(0xFFAB_FC60, ermac_bdb_hk),
    f!(0xFFAB_FD40, ermac_bdb_hk_b),
    f!(0xFFAB_FE60, ermac_bdb_hk_c),
    f!(0xFFAB_FFA0, ermac_bdb_hk_d),
    f!(0xFFAC_0080, ermac_bdb_hk_e),
    f!(0xFFA5_1C50, ermac_db_hp),
    f!(0xFFA9_E7F0, smoke_bb_lp),
    f!(0xFFA9_ED50, spear_proc_smoke),
    f!(0xFFB5_E080, robot_dizzy_sparks),
    f!(0xFFA5_6430, air_cb_sheeva_du),
    f!(0xFFA5_5000, sheeva_stomp),
    f!(0xFFA5_5170, sheeva_stomp_b),
    f!(0xFFA5_5470, sheeva_stomp_c),
    f!(0xFFA5_5500, sheeva_stomp_d),
    f!(0xFFA5_5580, sheeva_stomp_e),
    f!(0xFFAC_99D0, nightwolf_bbb_hk),
    f!(0xFFAC_9B00, nightwolf_bbb_hk_b),
    f!(0xFFAC_9B80, nightwolf_bbb_hk_c),
    f!(0xFFAC_9CE0, nightwolf_bbb_hk_d),
    f!(0xFFAC_9CF0, force_reaction),
];

/// Scorpion's teleport punch (D B HP): action 215h, a jump through the
/// screen side (air routine scorpion_tele_air), the camera following.
pub fn scorpion_db_hp(c: &mut Ctx) {
    c.a[1] = c.movi(0x215);
    let (a, v) = (c.a[13] + 0x1F0, c.a[1]);
    c.st_(a, 0, v);
    if c.call(super::misc::move_begin_air, 0xFFA5_1D80) {
        return;
    }
    c.a[0] = c.movi(0x0106_2C50);
    if c.call(super::obj::stamp_frame, 0xFFA5_1DE0) {
        return;
    }
    c.a[0] = c.movi(0xC);
    if c.call(super::sound::char_sound, 0xFFA5_1E30) {
        return;
    }
    c.a[7] = c.movi(0xFF94_BA50);
    if c.call(camera_proc_retarget, 0xFFA5_1E80) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA5_1EB0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFA5_1EE0) {
        return;
    }
    if c.call(super::obj::flags_set_free_x, 0xFFA5_1F10) {
        return;
    }
    c.a[0] = c.movi(0xA0000);
    c.a[1] = c.movi(0xFFFD_0000);
    c.a[2] = c.movi(0x5000);
    c.a[3] = c.movk(3);
    c.a[9] = c.movi(0x1_0008);
    c.a[6] = c.movi(0xFFA5_20D0);
    super::pstk_call(c, 0xFFA5_2000, 0xFF9B_41F0);
}

pub fn scorpion_db_hp_done(c: &mut Ctx) {
    if c.call(super::obj::flags_clr_20, 0xFFA5_20A0) {
        return;
    }
    super::pstk_ret(c, 0xFFA5_20C0);
}

/// The camera process (6) gets entry A7, following this fighter's
/// opponent (+230h) for this process (+250h).
pub fn camera_proc_retarget(c: &mut Ctx) {
    let v = c.a[7];
    c.push(v);
    c.a[0] = c.movi(6);
    if c.call(process_must_exist, 0xFFA5_2750) {
        return;
    }
    let v = c.rf(c.a[13] + 0x140, 32);
    let a = c.a[0] + 0x230;
    c.wf(a, 32, v);
    let (a, v) = (c.a[0] + 0x250, c.a[13]);
    c.st_(a, 1, v);
    c.mmfm_sp(&[7]);
    super::process::process_set_entry(c);
}

/// Air routine: once past the screen edge it is flying toward, reappear
/// at the other edge and switch to scorpion_tele_hit.
pub fn scorpion_tele_air(c: &mut Ctx) {
    if c.call(super::throw::push_off_3, 0xFFA5_2100) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.ld(0x0105_DAE0, 0);
    c.a[3] = c.mov(c.a[1]);
    c.a[1] = c.add(c.a[1], 0);
    c.a[3] = c.add(c.a[3], 0x18F);
    c.a[2] = c.ld(c.a[8] + 0x40, 1);
    if c.z() {
        return;
    }
    if !c.cc(Cc::Mi) {
        c.a[1] = c.add(c.a[1], 0x18F);
        c.a[1] = c.sub(c.a[1], 0);
        c.a[3] = c.sub(c.a[3], 0x18F);
        c.a[1] = c.xor(c.a[1], c.a[0]);
        c.a[0] = c.xor(c.a[0], c.a[1]);
        c.a[1] = c.xor(c.a[1], c.a[0]);
    }
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Lt) {
        return;
    }
    let (a, v) = (c.a[8] + 0x90, c.a[3]);
    c.st_(a, 0, v);
    c.a[6] = c.movi(0xFFA5_2390);
    let (a, v) = (c.a[13] + 0x290, c.a[6]);
    c.st_(a, 1, v);
    if c.call(super::obj::flags_clr_20, 0xFFA5_2350) {
        return;
    }
    c.call(super::obj::flags_clr_free_x, 0xFFA5_2380);
}

/// Air routine: the punch (attack 17h) connected: leave the jump; blocked
/// -> scorpion_tele_blocked, else stop, pause and drop.
pub fn scorpion_tele_hit(c: &mut Ctx) {
    if c.call(super::throw::push_off_3, 0xFFA5_23C0) {
        return;
    }
    c.a[0] = c.movi(0x17);
    if c.call(super::hit::attack_check, 0xFFA5_2410) {
        return;
    }
    if !c.c() {
        return;
    }
    c.mmfm_sp(&[0]);
    c.mmfm_sp(&[0]);
    if c.call(super::human::proc_stack_reset, 0xFFA5_24A0) {
        return;
    }
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        c.jump = Some(0xFFA5_4040);
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFFA5_2500) {
        return;
    }
    c.a[10] = c.movk(6);
    c.a[11] = c.movi(0x8000);
    if c.call(super::obj::opp_grounded, 0xFFA5_2570) {
        return;
    }
    if c.c() {
        c.a[10] = c.movk(4);
        c.a[11] = c.movi(0xC000);
    }
    c.a[0] = c.mov(c.a[10]);
    c.call(process_sleep, 0xFFA5_2600);
}

pub fn scorpion_tele_hit_slept(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x10000);
    c.a[2] = c.mov(c.a[11]);
    c.a[3] = c.movk(0x1E);
    super::pstk_call(c, 0xFFA5_2660, 0xFF9B_41E0);
}

pub fn scorpion_tele_hit_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}

/// Blocked: action 61Eh, onto the opponent, pushed back 10h, bounce off
/// (animation 1Ah's second part), land.
pub fn scorpion_tele_blocked(c: &mut Ctx) {
    c.a[0] = c.movi(0x61E);
    let (a, v) = (c.a[13] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    if c.call(move_to_opponent, 0xFFA5_40B0) {
        return;
    }
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFEF);
    let (a, v) = (c.a[8] + 0xF0, c.a[4]);
    c.st_(a, 0, v);
    c.a[0] = c.movk(0x10);
    c.a[3] = c.ld(c.a[8] + 0x40, 1);
    if !c.cc(Cc::Mi) {
        c.a[0] = c.neg(c.a[0]);
    }
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFA5_41B0) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFFA5_41E0) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    if c.call(super::misc::char_anim_jmp, 0xFFA5_4220) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movi(0x10000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(2);
    super::pstk_call(c, 0xFFA5_42D0, 0xFF9B_41E0);
}

pub fn scorpion_tele_blocked_up(c: &mut Ctx) {
    land_to_neutral(c);
}

/// land_begin (process-stack call), then neutral.
pub fn land_to_neutral(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAC_CCB0, 0xFFAC_C720);
}

pub fn land_to_neutral_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}

/// Air callback: on reaching the ground, A8 placed on it and stopped
/// falling, and the opponent's y speed cleared.
pub fn stryker_ff_hkbl_land(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[1] = c.ld(a8 + 0xB0, 0);
    c.a[0] = c.ld(a13 + 0x200, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(crate::ctx::Cc::Lt) {
        return;
    }
    c.a[1] = c.ld(a13 + 0x140, 1);
    c.st_(a8 + 0xB0, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(a8 + 0x20, 1, c.a[0]);
    let a1 = c.a[1];
    c.st_(a1 + 0x60, 1, c.a[0]);
}

/// The victim of Stryker's flip: flies back, damaged 20h (8 past 3
/// hits), shakes.
pub fn stryker_ff_hkbl_victim(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFF8_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(4);
    super::pstk_call(c, 0xFFAD_A690, 0xFF9B_41E0);
}

pub fn stryker_ff_hkbl_victim_2(c: &mut Ctx) {
    c.a[10] = c.movi(0x20);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x390, 0);
    c.cmp(c.a[0], 3);
    if !c.cc(crate::ctx::Cc::Ls) {
        c.a[10] = c.sra(c.a[10], 2);
    }
    if c.call(super::hit::damage_obj, 0xFFAD_A7B0) {
        return;
    }
    let a13 = c.a[13];
    c.a[1] = c.ld(a13 + 0x370, 0);
    c.a[1] = c.add(c.a[1], c.a[10]);
    c.st_(a13 + 0x370, 0, c.a[1]);
    super::jump_ptr(c, 0xFFAF_1370);
}

/// Sindel's flight animation A0 (alt A0 + 2, kept in 270h) at its rate
/// (table FFA5D440).
pub fn sindel_bbf_anim(c: &mut Ctx) {
    let a0 = c.a[0];
    c.push(a0);
    let a13 = c.a[13];
    c.st_(a13 + 0x270, 0, a0);
    c.a[0] = c.add(c.a[0], 2);
    c.a[9] = c.mov(c.a[0]);
    if c.call(super::misc::char_anim_alt_jmp, 0xFFA5_D3A0) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFFA5_D440);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0, 0);
    super::anim::anim_set_rate(c);
}

/// The flight's end: animation 0, facing, a short hop down, neutral.
pub fn sindel_bbf_fly(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(sindel_bbf_anim, 0xFFA5_D4C0) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_D4F0) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.movi(0xD);
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movk(4);
    super::pstk_call(c, 0xFFA5_D570, 0xFF9B_41E0);
}

pub fn sindel_bbf_fly_landed(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_2200, 0xFFA5_D610) {
        return;
    }
    super::jump_ptr(c, 0xFFAC_CCB0);
}

/// Stryker's baton trip (move 212h): toward 6 px/tick swinging; a
/// connecting hit (17h, B2 clear) holds 6 + 10h ticks, a miss action
/// 614h for 20h.
pub fn stryker_fb_lp(c: &mut Ctx) {
    c.a[1] = c.movi(0x212);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_3020) {
        return;
    }
    c.a[0] = c.movk(3);
    if c.call(super::sound::char_sound, 0xFFA5_3060) {
        return;
    }
    c.a[0] = c.movi(0x6_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFA5_30C0) {
        return;
    }
    c.a[9] = c.movk(2);
    if c.call(super::misc::char_anim_alt_jmp, 0xFFA5_30F0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFA5_3100, 0xFF9B_B540);
}

pub fn stryker_fb_lp_2(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFA5_31A0) {
        return;
    }
    c.a[0] = c.movi(0x17);
    if c.call(super::hit::attack_check, 0xFFA5_31F0) {
        return;
    }
    if c.c() {
        c.b[2] = c.mov(c.b[2]);
        if c.z() {
            c.a[0] = c.movi(6);
            c.call(super::process::process_sleep, 0xFFA5_3270);
            return;
        }
    }
    c.a[0] = c.movi(0x614);
    let a13 = c.a[13];
    c.st_(a13 + 0x1F0, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFA5_33A0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.call(super::process::process_sleep, 0xFFA5_33F0);
}

pub fn stryker_fb_lp_3(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_A590, 0xFFA5_32A0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.call(super::process::process_sleep, 0xFFA5_32F0);
}

pub fn stryker_fb_lp_4(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B540);
}

pub fn stryker_fb_lp_5(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Smoke's invisibility toggle: animation Bh, smoke (misc 1Eh), 6
/// ticks, then visible <-> invisible (flags bit 5) with its shadow.
pub fn smoke_uu_rnbl(c: &mut Ctx) {
    if c.call(super::misc::move_begin_jmp, 0xFFAC_5610) {
        return;
    }
    c.a[9] = c.movi(0xB);
    if c.call(super::obj::char_anim_alt, 0xFFAC_5660) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAC_5670, 0xFF9B_B540);
}

pub fn smoke_uu_rnbl_2(c: &mut Ctx) {
    c.a[0] = c.movi(0x1E);
    if c.call(super::combo::spawn_misc_proc, 0xFFAC_5730) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(super::process::process_sleep, 0xFFAC_5780);
}

pub fn smoke_uu_rnbl_3(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[4] = c.ld(a8 + 0x160, 0);
    if c.btst(c.a[4], 5) {
        if c.call(super::obj::flags_clr_20, 0xFFAC_5870) || c.call(super::obj::flags_set_shadow, 0xFFAC_58A0) {
            return;
        }
    } else if c.call(super::obj::flags_no_shadow, 0xFFAC_57F0) || c.call(super::obj::flags_clr_shadow, 0xFFAC_5820) {
        return;
    }
    super::jump_ptr(c, 0xFFAC_9EE0);
}

/// Reptile's up-down HK: action 30Ch, alternate animation 30001h, a misc
/// process (1Eh), sound 9, 0Ah frames, then the shadow back off.
pub fn reptile_ud_hk(c: &mut Ctx) {
    c.a[1] = c.movi(0x30C);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAC_0640) {
        return;
    }
    c.a[9] = c.movi(0x30001);
    super::pstk_call(c, 0xFFAC_0670, 0xFF9B_B1A0);
}

pub fn reptile_ud_hk_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1E);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAC_0730) {
        return;
    }
    c.a[0] = c.movk(9);
    if super::call_ptr(c, 0xFFAC_9E70, 0xFFAC_0770) {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFAC_07C0);
}

pub fn reptile_ud_hk_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_0550, 0xFFAC_07F0) {
        return;
    }
    super::pstk_ret(c, 0xFFAC_0810);
}

/// Jade's shadow kick: action 217h, a glow palette, sound 6, slide
/// toward the opponent (80000h) checking for a hit (10h) from frame 6
/// for 8 frames, then slow down; a hit ends it at the animation's end.
pub fn jade_df_lk(c: &mut Ctx) {
    c.a[1] = c.movi(0x217);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_08F0) {
        return;
    }
    c.a[0] = c.movi(0xFFA5_10E0);
    if super::call_ptr(c, 0xFFB0_4290, 0xFFA5_0950) {
        return;
    }
    c.a[0] = c.movk(6);
    if c.call(super::sound::char_sound, 0xFFA5_0990) {
        return;
    }
    c.a[0] = c.movi(0x30);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFA5_09E0) {
        return;
    }
    c.a[9] = c.movi(0x12);
    if super::call_ptr(c, 0xFFA6_1370, 0xFFA5_0A20) {
        return;
    }
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA5_0A60) {
        return;
    }
    c.a[0] = c.movi(0x80000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_0AC0) {
        return;
    }
    c.a[10] = c.movk(5);
    jade_sleep(c, 0xFFA5_0B20);
}

fn jade_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

fn dsjs10(c: &mut Ctx) -> bool {
    c.a[10] = c.a[10].wrapping_sub(1);
    c.a[10] != 0
}

pub fn jade_df_lk_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_0B50) {
        return;
    }
    if dsjs10(c) {
        return jade_sleep(c, 0xFFA5_0B20);
    }
    jade_sleep(c, 0xFFA5_0BB0);
}

pub fn jade_df_lk_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_0BE0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_0C30) {
        return;
    }
    if c.c() {
        return jade_df_lk_hit(c);
    }
    c.a[10] = c.movk(7);
    jade_sleep(c, 0xFFA5_0CA0);
}

pub fn jade_df_lk_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA5_1060, 0xFFA5_0CC0) || super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_0CF0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_0D40) {
        return;
    }
    if c.c() {
        return jade_df_lk_hit(c);
    }
    if dsjs10(c) {
        return jade_sleep(c, 0xFFA5_0CA0);
    }
    c.a[0] = c.movi(0x605);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[10] = c.movk(8);
    jade_sleep(c, 0xFFA5_0E00);
}

pub fn jade_df_lk_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA5_1060, 0xFFA5_0E20) {
        return;
    }
    if dsjs10(c) {
        return jade_sleep(c, 0xFFA5_0E00);
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_0E60) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.call(super::process::process_sleep, 0xFFA5_0EB0);
}

pub fn jade_df_lk_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

fn jade_df_lk_hit(c: &mut Ctx) {
    c.a[9] = c.movi(0x12);
    if super::call_ptr(c, 0xFF9B_A4A0, 0xFFA5_0F20)
        || super::call_ptr(c, 0xFF9B_A150, 0xFFA5_0F50)
        || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_0F80)
        || super::call_ptr(c, 0xFF82_2B40, 0xFFA5_0FB0)
    {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        c.a[0] = c.movi(0x20);
    }
    c.call(super::process::process_sleep, 0xFFA5_1040);
}

pub fn jade_df_lk_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

/// Jade's glow (projectiles pass): a process flashing her palette, the
/// frame stamped (1062C70).
pub fn jade_bf_hk(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_9F10, 0xFFAC_0840) {
        return;
    }
    c.a[1] = c.movi(0x11F);
    c.a[7] = c.movi(0xFFAC_0970);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFAC_08C0) {
        return;
    }
    let a = c.a[0] + 0x80;
    c.st_(a, 1, c.a[13]);
    c.a[0] = c.movi(0x0106_2C70);
    if super::call_ptr(c, 0xFF9B_84A0, 0xFFAC_0940) {
        return;
    }
    super::pstk_ret(c, 0xFFAC_0960);
}

/// 0Ah times: glow palette on Jade (A10), 3 frames, palette back, 3
/// frames, sound 0Ch; Jade's process flag 2 (210h) ends it early.
pub fn jade_glow_proc(c: &mut Ctx) {
    c.a[9] = c.movk(0xA);
    jade_glow_on(c);
}

fn jade_glow_on(c: &mut Ctx) {
    c.push(c.a[13]);
    c.a[13] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFB0_7DF0);
    if super::call_ptr(c, 0xFFB0_4290, 0xFFAC_0A00) {
        return;
    }
    c.a[13] = c.pop();
    c.push(0xFFAC_0A40);
    jade_glow_wait(c);
}

pub fn jade_glow_proc_b(c: &mut Ctx) {
    if c.call(jade_glow_pal_back, 0xFFAC_0A60) {
        return;
    }
    c.push(0xFFAC_0A80);
    jade_glow_wait(c);
}

pub fn jade_glow_proc_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xC);
    if c.call(super::sound::char_sound, 0xFFAC_0AD0) {
        return;
    }
    c.a[9] = c.a[9].wrapping_sub(1);
    if c.a[9] != 0 {
        return jade_glow_on(c);
    }
    super::jump_ptr(c, 0xFFAC_7710);
}

/// Called: 3 frames, then back to the caller (its return kept in A11).
pub fn jade_glow_wait(c: &mut Ctx) {
    c.a[11] = c.pop();
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFAC_0B70);
}

pub fn jade_glow_wait_b(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[10] + 0x210, 0);
    c.btst(c.a[4], 2);
    if c.z() {
        return super::jump_ptr(c, c.a[11]);
    }
    if c.call(jade_glow_pal_back, 0xFFAC_0BE0) {
        return;
    }
    super::jump_ptr(c, 0xFFAC_7710);
}

pub fn jade_glow_pal_back(c: &mut Ctx) {
    c.push(c.a[13]);
    c.a[13] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFFB0_4340, 0xFFAC_0C50) {
        return;
    }
    c.a[13] = c.pop();
}

/// Action 207h: rise (yvel -C0000h) to 60h above the ground, then dive
/// at the opponent (A0000h) for 1Ah frames checking a hit (11h); hit:
/// hold, bounce back; then jump down and land.
pub fn sonya_kitana_207(c: &mut Ctx) {
    c.a[1] = c.movi(0x207);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_85B0) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_85E0) {
        return;
    }
    c.a[9] = c.movi(0x16);
    if super::call_ptr(c, 0xFF9B_A120, 0xFFA5_8630) || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_8660) {
        return;
    }
    c.a[0] = c.movi(0xFFF4_0000);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[0]);
    sk_sleep(c, 0xFFA5_8700);
}

fn sk_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn sonya_kitana_207_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_48B0, 0xFFA5_8730) {
        return;
    }
    c.cmp(c.a[0], 0x60);
    if c.c() {
        return sk_sleep(c, 0xFFA5_8700);
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFB5_6560, 0xFFA5_87A0) {
        return;
    }
    c.a[0] = c.clr();
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[0]);
    c.a[9] = c.movk(3);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFA5_8810) {
        return;
    }
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA5_8850) {
        return;
    }
    c.a[0] = c.movi(0xA0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_88B0) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_88E0) {
        return;
    }
    c.a[11] = c.movi(0x1A);
    sk_sleep(c, 0xFFA5_8950);
}

pub fn sonya_kitana_207_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_8980) {
        return;
    }
    c.a[0] = c.movk(0x11);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_89C0) {
        return;
    }
    if c.c() {
        if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_8BD0) {
            return;
        }
        c.a[9] = c.movi(0x20018);
        if super::call_ptr(c, 0xFF9B_B240, 0xFFA5_8C30) {
            return;
        }
        c.a[0] = c.movi(0xA);
        c.call(super::process::process_sleep, 0xFFA5_8C80);
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return sk_sleep(c, 0xFFA5_8950);
    }
    sk_jump_down(c);
}

fn sk_jump_down(c: &mut Ctx) {
    c.a[9] = c.movi(0x10016);
    if super::call_ptr(c, 0xFF9B_B240, 0xFFA5_8A40) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_8A70) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x20000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFA5_8B00, 0xFF9B_41E0);
}

pub fn sonya_kitana_207_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);
}

pub fn sonya_kitana_207_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x20000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFA5_8CE0) {
        return;
    }
    sk_jump_down(c);
}

/// To the opponent, then 54h past (behind) them, or in front if that
/// is within 80h of a world edge.
pub fn teleport_behind(c: &mut Ctx) {
    c.a[9] = c.movi(0x54);
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[3] = c.ld(c.a[0] + 0x90, 0);
    c.a[1] = c.ld(0x0105_F490, 0);
    c.a[1] = c.add(c.a[1], 0x18F);
    c.a[1] = c.sub(c.a[1], c.a[3]);
    c.a[1] = c.abs(c.a[1]);
    c.cmp(c.a[1], 0x80);
    if !c.cc(crate::ctx::Cc::Ls) {
        c.a[1] = c.ld(0x0105_F480, 0);
        c.a[1] = c.sub(c.a[1], c.a[3]);
        c.a[1] = c.abs(c.a[1]);
        c.cmp(c.a[1], 0x80);
        if !c.cc(crate::ctx::Cc::Ls) {
            c.a[9] = c.neg(c.a[9]);
        }
    }
    if super::call_ptr(c, 0xFF9B_86B0, 0xFFA5_C110) {
        return;
    }
    c.a[1] = c.clr();
    c.a[0] = c.mov(c.a[9]);
    super::jump_ptr(c, 0xFF9B_CBA0);
}

/// x velocity less 1/64th (set_xvel_want).
pub fn xvel_damp_64(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 6);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    super::call_ptr(c, 0xFF82_2BA0, 0xFFA5_4710);
}

/// Kano's DF HPLK (choke): action 117h, sound 0, 380h byte 4, attack
/// 12h, alternate animation 1; the grab check, action 618h, the rest.
pub fn kano_df_hplk(c: &mut Ctx) {
    c.a[1] = c.movi(0x117);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAC_43A0) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFAC_9E70, 0xFFAC_43D0) {
        return;
    }
    c.a[0] = c.movk(4);
    let a = c.a[13] + 0x380;
    c.stb(a, c.a[0]);
    c.a[0] = c.movi(0x12);
    let a = c.a[13] + 0x350;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_4480) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAC_4490, 0xFF9B_B540);
}

pub fn kano_df_hplk_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFAC_4550) {
        return;
    }
    c.a[0] = c.movi(0x618);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAC_45A0, 0xFF9B_B540);
}

pub fn kano_df_hplk_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_9EA0, 0xFFAC_4630) {
        return;
    }
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFAC_4680);
}

pub fn kano_df_hplk_d(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAC_4690, 0xFF9B_B540);
}

pub fn kano_df_hplk_e(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAC_4720);
}

/// Kabal's dash: action 213h, alternate animation 1, D0000h toward the
/// opponent at rate 1, sound 2, 1Ah frames checking a hit (12h) once;
/// a hit with B2 set stops it there (kabal_dash_hit), else the dash
/// runs on; then the stop.
pub fn kabal_bf_lk(c: &mut Ctx) {
    c.a[1] = c.movi(0x213);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_2840) {
        return;
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_2870) {
        return;
    }
    c.a[0] = c.movi(0xD0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_28D0) {
        return;
    }
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA5_2910) {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(super::sound::char_sound, 0xFFA5_2950) {
        return;
    }
    c.a[0] = c.clr();
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    c.a[10] = c.movi(0x1A);
    kabal_sleep(c);
}

fn kabal_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA5_29F0);
}

pub fn kabal_bf_lk_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    if c.z() {
        c.a[0] = c.movi(0x12);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_2A70) {
            return;
        }
        if c.c() {
            c.b[2] = c.mov(c.b[2]);
            if !c.z() {
                if c.call(kabal_dash_hit, 0xFFA5_2D00) {
                    return;
                }
                c.a[0] = c.ld(c.a[9], 1);
                if !c.z() {
                    c.a[0] = c.movk(1);
                    return super::pstk_call(c, 0xFFA5_2D30, 0xFF9B_B540);
                }
                return kabal_dash_hit_b(c);
            }
            c.a[0] = c.movk(1);
            let a = c.a[13] + 0x230;
            c.st_(a, 0, c.a[0]);
        }
    }
    if super::call_ptr(c, 0xFF9B_5570, 0xFFA5_2B00) || super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_2B30) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kabal_sleep(c);
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_9F50, 0xFFA5_2B80) || super::call_ptr(c, 0xFF82_2B40, 0xFFA5_2BB0) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFA5_2BC0, 0xFF9B_B540);
}

pub fn kabal_bf_lk_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

pub fn kabal_dash_hit_at(c: &mut Ctx) {
    if c.call(kabal_dash_hit, 0xFFA5_2C70) {
        return;
    }
    c.a[9] = c.movi(0x30046);
    if super::call_ptr(c, 0xFF9B_B240, 0xFFA5_2CD0) {
        return;
    }
    kabal_dash_hit_c(c);
}

pub fn kabal_dash_hit_b(c: &mut Ctx) {
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_9F50, 0xFFA5_2DE0) {
        return;
    }
    c.a[0] = c.movk(1);
    super::pstk_call(c, 0xFFA5_2DF0, 0xFF9B_B540);
}

pub fn kabal_dash_hit_c(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    c.a[1] = c.movk(3);
    c.a[2] = c.movk(4);
    super::pstk_call(c, 0xFFA5_2E90, 0xFF9B_87F0);
}

pub fn kabal_dash_hit_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

/// Action 61Fh, flag 4, stop.
pub fn kabal_dash_hit(c: &mut Ctx) {
    c.a[1] = c.movi(0x61F);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF9B_0190, 0xFFA5_2F90) {
        return;
    }
    super::call_ptr(c, 0xFF82_2B40, 0xFFA5_2FC0);
}

/// Kung Lao's spin-up kick: action 20Ch in the air, a jump (x -80000h,
/// y 30000h, gravity 4000h) checking a hit each frame.
pub fn kunglao_ud_hk(c: &mut Ctx) {
    c.a[1] = c.movi(0x20C);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF9D_9240, 0xFFA5_B200) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFB5_6560, 0xFFA5_B240) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_B270) {
        return;
    }
    c.a[9] = c.movi(0x19);
    c.a[0] = c.movi(0xFFF8_0000);
    c.a[1] = c.movi(0x30000);
    c.a[2] = c.movi(0x4000);
    c.a[3] = c.movk(2);
    c.a[6] = c.movi(0xFFA5_B3F0);
    super::pstk_call(c, 0xFFA5_B350, 0xFF9B_41F0);
}

pub fn kunglao_ud_hk_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);
}

/// Air callback: a hit (12h) ends the jump (both returns dropped): 6
/// frames and down, or (B2) action 60Fh and a bounce off.
pub fn air_cb_kunglao_ud_hk(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 1);
    if !c.z() {
        return;
    }
    c.a[0] = c.movi(0x12);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_B460) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    if super::call_ptr(c, 0xFF9B_2200, 0xFFA5_B4F0) || super::call_ptr(c, 0xFF82_2B40, 0xFFA5_B520) {
        return;
    }
    c.b[2] = c.mov(c.b[2]);
    if c.z() {
        c.a[0] = c.movi(6);
        c.call(super::process::process_sleep, 0xFFA5_B590);
        return;
    }
    c.a[0] = c.movi(0x60F);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.movk(0x1A);
    if super::call_ptr(c, 0xFFA6_1370, 0xFFA5_B6A0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movi(0x4000);
    c.a[1] = c.movi(0xFFF9_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(3);
    super::pstk_call(c, 0xFFA5_B740, 0xFF9B_41E0);
}

pub fn air_cb_kunglao_ud_hk_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.clr();
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::jump_ptr(c, 0xFFAC_CBD0);
}

pub fn air_cb_kunglao_ud_hk_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_CCB0);
}

/// Mileena's teleport kick: action 218h, sound 7, she drops through
/// the floor (yvel 50000h, +6000h a frame) to DDh below shake_y, then
/// reappears over the opponent, flipped, and kicks down at
/// them (mileena_ff_air).
pub fn mileena_ff_lkhp(c: &mut Ctx) {
    c.a[1] = c.movi(0x218);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA4_FE80) {
        return;
    }
    c.a[0] = c.movk(7);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA4_FEB0) {
        return;
    }
    c.a[9] = c.movi(0x12);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFA4_FF00) || super::call_ptr(c, 0xFF9B_A590, 0xFFA4_FF30) {
        return;
    }
    c.a[0] = c.movi(0x50000);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[0]);
    mileena_sleep(c);
}

fn mileena_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA4_FFD0);
}

pub fn mileena_ff_lkhp_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(0x0105_D8A0, 0);
    c.a[1] = c.add(c.a[1], 0xDD);
    c.cmp(c.a[0], c.a[1]);
    if !c.cc(crate::ctx::Cc::Hi) {
        let a = c.a[8] + 0x60;
        c.a[0] = c.ld(a, 1);
        c.a[0] = c.add(c.a[0], 0x6000);
        c.st_(a, 1, c.a[0]);
        return mileena_sleep(c);
    }
    if super::call_ptr(c, 0xFF9B_86B0, 0xFFA5_0100) || super::call_ptr(c, 0xFF9B_C6F0, 0xFFA5_0130) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFB0);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFA5_0190) {
        return;
    }
    c.a[1] = c.ld(0x0105_D8A0, 0);
    c.a[1] = c.sub(c.a[1], 0x20);
    let a = c.a[8] + 0xB0;
    c.st_(a, 0, c.a[1]);
    c.a[9] = c.movi(0x19);
    if super::call_ptr(c, 0xFF9B_A120, 0xFFA5_0250) || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_0280) {
        return;
    }
    c.a[0] = c.movi(0x40000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_02E0) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.mov(c.a[0]);
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movi(0xFFF);
    c.a[6] = c.movi(0xFFA5_0540);
    c.a[9] = c.movi(0x19);
    super::pstk_call(c, 0xFFA5_03B0, 0xFF9B_41F0);
}

pub fn mileena_ff_lkhp_c(c: &mut Ctx) {
    c.a[9] = c.movi(0x30004);
    super::pstk_call(c, 0xFFA5_0450, 0xFF9B_B100);
}

pub fn mileena_ff_lkhp_d(c: &mut Ctx) {
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFA5_0510);
}

pub fn mileena_ff_lkhp_e(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA5_0530);
}

/// Air callback of the teleport kick: a hit (15h) ends the jump: action
/// 627h, bounce off (B2: farther).
pub fn mileena_ff_air(c: &mut Ctx) {
    c.a[0] = c.movi(0x15);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_0590) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    if super::call_ptr(c, 0xFF9B_2200, 0xFFA5_0620) {
        return;
    }
    c.a[0] = c.movi(0x627);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[2] = c.movi(0x5000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.b[2] = c.mov(c.b[2]);
    if c.z() {
        c.a[2] = c.movi(0xA000);
        c.a[1] = c.movi(0xFFFB_0000);
    }
    c.push(c.a[1]);
    c.a[9] = c.movi(0x19);
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFA5_07A0) {
        return;
    }
    c.a[1] = c.pop();
    c.a[0] = c.movi(0x10000);
    c.a[3] = c.movk(6);
    super::pstk_call(c, 0xFFA5_0800, 0xFF9B_41E0);
}

pub fn mileena_ff_air_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_CCB0);
}

/// Air callback of Sheeva's stomp: the opponent down: held under her
/// (20h below); else sheeva_stomp_pin.
pub fn air_cb_sheeva_land(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1400, 0xFFA5_66C0) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFA5_67A0);
    }
    if super::call_ptr(c, 0xFF9B_8DB0, 0xFFA5_6700) || super::call_ptr(c, 0xFF9B_8660, 0xFFA5_6730) {
        return;
    }
    c.a[0] = c.movi(0);
    c.a[1] = c.movi(0x20);
    super::jump_ptr(c, 0xFF9B_8EA0);
}

/// Sindel's scream: action 10Fh, alternate animation 0 (an opponent in
/// 615h: FFADBB70); a shake process; 50h frames screaming with a sound
/// every 58h and a wave process every 10h; a catch (11h) holds the
/// opponent 20h frames; with B2 set, 28h frames in place.
pub fn sindel_fff_hp(c: &mut Ctx) {
    c.a[1] = c.movi(0x10F);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAC_89E0) {
        return;
    }
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_8A20) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAC_8A30, 0xFF9B_B540);
}

pub fn sindel_fff_hp_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_FA50, 0xFFAC_8AD0) {
        return;
    }
    c.cmp(c.a[1], 0x615);
    if c.z() {
        return super::jump_ptr(c, 0xFFAD_BB70);
    }
    let a13 = c.a[13];
    c.a[0] = c.clr();
    c.st_(a13 + 0x250, 0, c.a[0]);
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAC_8B90) {
        return;
    }
    c.a[0] = c.movk(1);
    let a13 = c.a[13];
    c.st_(a13 + 0x270, 0, c.a[0]);
    c.a[10] = c.mov(c.a[13]);
    c.a[0] = c.movk(6);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAC_8C10) {
        return;
    }
    c.a[11] = c.movk(1);
    c.a[0] = c.movi(0x50);
    scream_tick(c);
}

fn scream_tick(c: &mut Ctx) {
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_8CB0);
}

/// Every 10h frames (A11) a wave process; true if ended in ROM.
fn scream_wave(c: &mut Ctx, ret: u32) -> bool {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return false;
    }
    c.a[11] = c.movi(0x10);
    c.a[1] = c.movi(0x105);
    c.a[7] = c.movi(0xFFAC_9280);
    super::call_ptr(c, 0xFF96_9DD0, ret)
}

pub fn sindel_scream_frame(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAC_8CE0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x270, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        c.a[0] = c.movk(1);
        if super::call_ptr(c, 0xFFAC_9E70, 0xFFAC_8D50) {
            return;
        }
        c.a[0] = c.movi(0x58);
    }
    let a = c.a[13] + 0x270;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    if c.z() {
        c.a[0] = c.movi(0x11);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFAC_8E10) {
            return;
        }
        if c.c() {
            c.b[2] = c.mov(c.b[2]);
            if !c.z() {
                if super::call_ptr(c, 0xFF9B_0190, 0xFFAC_9110) {
                    return;
                }
                c.a[10] = c.movi(0x28);
                return scream_hold_sleep(c);
            }
            let a13 = c.a[13];
            c.a[0] = c.movk(1);
            c.st_(a13 + 0x250, 0, c.a[0]);
            c.a[0] = c.movi(0x20);
            c.st_(a13 + 0x230, 0, c.a[0]);
            if super::call_ptr(c, 0xFF9A_F410, 0xFFAC_8EE0) {
                return;
            }
        }
    }
    if scream_wave(c, 0xFFAC_8F90) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return scream_tick(c);
    }
    scream_end(c);
}

fn scream_end(c: &mut Ctx) {
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_9010)
        || super::call_ptr(c, 0xFF9B_9FC0, 0xFFAC_9040)
        || super::call_ptr(c, 0xFF9B_9FC0, 0xFFAC_9070)
        || super::call_ptr(c, 0xFF9B_5FB0, 0xFFAC_90A0)
    {
        return;
    }
    c.a[0] = c.movk(3);
    super::jump_ptr(c, 0xFF9B_B540);
}

fn scream_hold_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_9180);
}

pub fn sindel_scream_hold_frame(c: &mut Ctx) {
    if scream_wave(c, 0xFFAC_9230) || super::call_ptr(c, 0xFF9B_BCB0, 0xFFAC_9260) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return scream_hold_sleep(c);
    }
    scream_end(c);
}

/// The opponent stopped, put at Sheeva's x, on the ground.
pub fn sheeva_stomp_pin(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_8DB0, 0xFFA5_67D0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    let (s, d) = (c.a[8] + 0x90, c.a[0] + 0x90);
    c.mvm(s, d, 0);
    super::jump_ptr(c, 0xFF9B_90D0);
}

/// Stryker's flip: action 211h, sound 2, a hop at the opponent (C0000h,
/// yvel -20000h, gravity 2400h) checking a hit (15h, not on a boss);
/// landed: the stop. A hit: carry the opponent to a wall or 30h off,
/// then the slam (the victim's process: stryker_ff_hkbl_victim); with
/// B2 set: bounce off (FFA54040).
pub fn stryker_ff_hkbl(c: &mut Ctx) {
    c.a[1] = c.movi(0x211);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_3480) {
        return;
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_34B0) || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_34E0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_3510) {
        return;
    }
    c.a[0] = c.movi(0xC0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_3570) {
        return;
    }
    let a8 = c.a[8];
    c.a[0] = c.movi(0xFFFE_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x2400);
    c.st_(a8 + 0x20, 1, c.a[0]);
    if super::call_ptr(c, 0xFF9B_5570, 0xFFA5_3630) {
        return;
    }
    c.a[0] = c.clr();
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    stryker_sleep(c, 0xFFA5_36B0);
}

fn stryker_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn stryker_ff_hkbl_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5570, 0xFFA5_36E0)
        || c.call(xvel_damp_64, 0xFFA5_3700)
        || super::call_ptr(c, 0xFFB2_91E0, 0xFFA5_3730)
    {
        return;
    }
    if !c.c() {
        c.a[0] = c.movi(0x15);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_3790) {
            return;
        }
        if c.c() {
            return stryker_flip_hit(c);
        }
    }
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(crate::ctx::Cc::Lt) {
        return stryker_sleep(c, 0xFFA5_36B0);
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_3830) || super::call_ptr(c, 0xFF9B_D1D0, 0xFFA5_3860) {
        return;
    }
    super::jump_ptr(c, 0xFFA6_1460);
}

fn stryker_flip_hit(c: &mut Ctx) {
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        return super::jump_ptr(c, 0xFFA5_4040);
    }
    if super::call_ptr(c, 0xFFB2_8FA0, 0xFFA5_38D0) {
        return;
    }
    c.cmp(c.a[5], 0xE0);
    if !c.cc(crate::ctx::Cc::Hi) && super::call_ptr(c, 0xFF9A_FE90, 0xFFA5_3930) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_3960) || super::call_ptr(c, 0xFF9B_8DB0, 0xFFA5_3990) {
        return;
    }
    stryker_sleep(c, 0xFFA5_39E0);
}

pub fn stryker_ff_hkbl_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5570, 0xFFA5_3A10)
        || c.call(stryker_ff_hkbl_land, 0xFFA5_3A30)
        || super::call_ptr(c, 0xFF9B_0CC0, 0xFFA5_3A60)
    {
        return;
    }
    c.cmp(c.a[5], 0x60);
    if !c.c() {
        if c.call(super::obj::x_distance, 0xFFA5_3AC0) {
            return;
        }
        c.cmp(c.a[3], 0x30);
        if c.c() {
            return stryker_sleep(c, 0xFFA5_39E0);
        }
    }
    if super::call_ptr(c, 0xFF9B_85B0, 0xFFA5_3B20) {
        return;
    }
    c.a[9] = c.movi(0x1001E);
    if super::call_ptr(c, 0xFF9B_B380, 0xFFA5_3B80) {
        return;
    }
    c.a[0] = c.movi(0xFFA5_4370);
    if super::call_ptr(c, 0xFF9B_9400, 0xFFA5_3BE0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.sext(c.a[0], 0);
    c.a[1] = c.sra(c.a[1], 0x10);
    if super::call_ptr(c, 0xFF9B_8EA0, 0xFFA5_3C40)
        || super::call_ptr(c, 0xFF82_2B40, 0xFFA5_3C70)
        || super::call_ptr(c, 0xFF9B_D1D0, 0xFFA5_3CA0)
        || super::call_ptr(c, 0xFF9B_8DB0, 0xFFA5_3CD0)
    {
        return;
    }
    c.a[9] = c.movi(0x42);
    if super::call_ptr(c, 0xFF9B_92C0, 0xFFA5_3D20) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_3D80) || super::call_ptr(c, 0xFF9B_9FC0, 0xFFA5_3DB0) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFA5_3DF0) || super::call_ptr(c, 0xFFB5_84A0, 0xFFA5_3E20) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFA5_3E30, 0xFF9B_C550);
}

pub fn stryker_ff_hkbl_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAD_A5F0);
    if super::call_ptr(c, 0xFF9B_8D60, 0xFFA5_3F00) {
        return;
    }
    let a = c.a[0] + 0xA0;
    c.st_(a, 1, c.a[11]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFA5_3F50) {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFA5_3FA0);
}

pub fn stryker_ff_hkbl_e(c: &mut Ctx) {
    c.a[0] = c.movk(6);
    super::pstk_call(c, 0xFFA5_3FB0, 0xFF9B_B540);
}

pub fn stryker_ff_hkbl_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_1460);
}

/// Once per move (230h): action 622h and a hit check (13h); a hit: B2
/// kept in 250h, 230h set.
pub fn tele_upper_hit_chk(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    if !c.z() {
        return;
    }
    c.a[0] = c.movi(0x622);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x13);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_B110) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[0] = c.mov(c.b[2]);
    let a13 = c.a[13];
    c.st_(a13 + 0x250, 0, c.a[0]);
    c.a[0] = c.movk(1);
    c.st_(a13 + 0x230, 0, c.a[0]);
}

/// Air callback: rising: nothing; falling: tele_upper_hit_chk.
pub fn air_cb_sektor_ff_lk(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    if !c.cc(crate::ctx::Cc::Mi) {
        return;
    }
    tele_upper_hit_chk(c);
}

/// Kung Lao's teleport: action 206h, sound 4, up (yvel -80000h) till
/// E8h above the ground, behind the opponent 60h above the floor, down
/// (-A0000h, gravity 8000h); near the ground: with proc_flag0 the side
/// handler FF823780 and a fall, else an attack (dive kick or up kick by
/// the seed's sign).
pub fn kunglao_du(c: &mut Ctx) {
    c.a[1] = c.movi(0x206);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_B830) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_B860) {
        return;
    }
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_B890) || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_B8C0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA5_B900) {
        return;
    }
    let a8 = c.a[8];
    c.a[0] = c.movi(0xFFF8_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0xFFFF_0000);
    c.st_(a8 + 0x20, 1, c.a[0]);
    kl_sleep(c, 0xFFA5_B9F0);
}

fn kl_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn kunglao_du_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_BA20) || super::call_ptr(c, 0xFF9B_48B0, 0xFFA5_BA50) {
        return;
    }
    c.cmp(c.a[0], 0xE8);
    if c.cc(crate::ctx::Cc::Lt) {
        return kl_sleep(c, 0xFFA5_B9F0);
    }
    if c.call(teleport_behind, 0xFFA5_BAA0) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_BAD0) {
        return;
    }
    let a8 = c.a[8];
    c.a[1] = c.ld(super::sym::FLOOR_Y, 0);
    c.a[1] = c.sub(c.a[1], 0x60);
    c.st_(a8 + 0xB0, 0, c.a[1]);
    c.a[0] = c.movi(0x8000);
    c.st_(a8 + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(0xFFF6_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    kl_sleep(c, 0xFFA5_BC30);
}

pub fn kunglao_du_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.sub(c.a[0], 0x10);
    c.a[1] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(crate::ctx::Cc::Hi) {
        return kl_sleep(c, 0xFFA5_BC30);
    }
    if super::call_ptr(c, 0xFF9B_15F0, 0xFFA5_BCE0) {
        return;
    }
    if !c.c() {
        c.a[7] = c.movi(0xFFAC_A810);
        c.a[0] = c.ld(0x0105_B950, 1);
        if !c.cc(crate::ctx::Cc::Mi) {
            c.a[7] = c.movi(0xFFAC_A970);
        }
        return super::jump_ptr(c, c.a[7]);
    }
    c.b[0] = c.movi(0xFF82_3780);
    if super::call_ptr(c, 0xFF82_6900, 0xFFA5_BD50) {
        return;
    }
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFF9B_9F50, 0xFFA5_BD90) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.ld(c.a[8] + 0x60, 1);
    c.a[2] = c.ld(c.a[8] + 0x20, 1);
    c.a[3] = c.movi(5);
    super::pstk_call(c, 0xFFA5_BE00, 0xFF9B_41E0);
}

pub fn kunglao_du_d(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA5_BE90);
}

/// A frame of the spin; every 1Eh a sound (6).
pub fn kunglao_spin_tick(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAC_8930) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return;
    }
    c.a[0] = c.movk(6);
    if c.call(super::sound::char_sound, 0xFFAC_8980) {
        return;
    }
    c.a[10] = c.movk(0x1E);
}

/// x velocity less 1/8th (set_xvel_want).
pub fn xvel_damp_8(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 3);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    super::call_ptr(c, 0xFF82_2BA0, 0xFFA4_F110);
}

/// Liu Kang's flying kick: action 20Eh, sounds 2 and 5, x velocity
/// A0000h toward; frames = (distance - 0Ah) / 0Ah (at least 1), rising
/// 200000h / frames (at most 40000h). Each frame after the 8th a hit
/// check (13h): a hit: action 306h (blocked: 612h and the recoil
/// animation); no hit: a fall (gravity A000h) and the landing.
pub fn liukang_ff_hklk(c: &mut Ctx) {
    c.a[1] = c.movi(0x20E);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_68A0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_68D0) {
        return;
    }
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_6910) {
        return;
    }
    c.a[0] = c.movi(0xA_0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_6970) || super::call_ptr(c, 0xFF82_5EC0, 0xFFA5_69A0) {
        return;
    }
    c.a[3] = c.dec(c.a[3], 0xA);
    if !c.cc(crate::ctx::Cc::P) {
        c.a[3] = c.movk(1);
    }
    c.a[3] = c.sll(c.a[3], 0x10);
    c.a[1] = c.movk(0xA);
    c.a[3] = c.divs_odd(c.a[1], c.a[3]);
    c.a[3] = c.srl(c.a[3], 0x10);
    if !c.cc(crate::ctx::Cc::P) {
        c.a[3] = c.movk(1);
    }
    c.a[11] = c.mov(c.a[3]);
    c.a[1] = c.movi(0x20_0000);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
    c.cmp(c.a[1], 0x4_0000);
    if c.cc(crate::ctx::Cc::Hi) {
        c.a[1] = c.movi(0x4_0000);
    }
    c.a[1] = c.neg(c.a[1]);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[1]);
    c.a[9] = c.movk(3);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_6B50) {
        return;
    }
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA5_6B90) {
        return;
    }
    c.a[10] = c.movk(8);
    lk_sleep(c, 0xFFA5_6BF0);
}

fn lk_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn liukang_ff_hklk_b(c: &mut Ctx) {
    c.a[10] = c.dec(c.a[10], 1);
    if c.z() {
        c.a[10] = c.movk(1);
        c.a[0] = c.movi(0x13);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_6C70) {
            return;
        }
        if c.c() {
            return lk_hit(c);
        }
    }
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_6CB0) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return lk_sleep(c, 0xFFA5_6BF0);
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.mov(c.a[0]);
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movi(0xFFF);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFA5_6D50, 0xFF9B_41F0);
}

pub fn liukang_ff_hklk_c(c: &mut Ctx) {
    c.a[9] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_9F50, 0xFFA5_6E00) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFA5_6E10, 0xFF9B_B540);
}

pub fn liukang_ff_hklk_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

fn lk_hit(c: &mut Ctx) {
    c.a[0] = c.movi(0x306);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.b[2] = c.mov(c.b[2]);
    if c.z() {
        return super::pstk_call(c, 0xFFA5_6F00, 0xFFA5_7130);
    }
    c.a[1] = c.movi(0x612);
    c.st_(a, 0, c.a[1]);
    super::pstk_call(c, 0xFFA5_6FC0, 0xFFA5_7130);
}

pub fn liukang_ff_hklk_e(c: &mut Ctx) {
    liukang_ff_hklk_g(c);
}

pub fn liukang_ff_hklk_f(c: &mut Ctx) {
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFA6_1370, 0xFFA5_7060)
        || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_7090)
        || super::call_ptr(c, 0xFF9B_0190, 0xFFA5_70C0)
    {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFA5_7110);
}

pub fn liukang_ff_hklk_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

/// Kano's choke: action 111h, attack 10h; 6 frames of grab checks (not
/// against a boss). Caught (unblocked): the victim holds (wait while
/// Kano's action is 111h), drawn in front, shaken 4 times for 8 damage
/// each, three steps, the victim's reaction, the release. Missed: back
/// after 0Ah frames.
pub fn kano_df_lplk(c: &mut Ctx) {
    c.a[1] = c.movi(0x111);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAC_7AB0) {
        return;
    }
    c.a[0] = c.movk(0x10);
    let a = c.a[13] + 0x350;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.movi(0x3_0002);
    super::pstk_call(c, 0xFFAC_7B10, 0xFF9B_B1A0);
}

pub fn kano_df_lplk_b(c: &mut Ctx) {
    c.a[11] = c.movk(6);
    kano_grab_check(c);
}

fn kano_grab_check(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_91E0, 0xFFAC_7BC0) {
        return;
    }
    if !c.c() {
        c.a[0] = c.movi(0x10);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFAC_7C20) {
            return;
        }
        if c.c() {
            return kano_grab(c);
        }
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_7C80);
}

pub fn kano_df_lplk_c(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return kano_grab_check(c);
    }
    kano_grab_miss(c);
}

fn kano_grab_miss(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFAC_7CE0);
}

pub fn kano_df_lplk_d(c: &mut Ctx) {
    c.a[9] = c.movk(2);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_7D20) {
        return;
    }
    c.a[0] = c.movk(5);
    super::jump_ptr(c, 0xFF9B_B6A0);
}

fn kano_grab(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_98C0, 0xFFAC_7D90) {
        return;
    }
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        return kano_grab_miss(c);
    }
    c.a[7] = c.movi(0xFFAC_8370);
    if super::call_ptr(c, 0xFF9B_8B20, 0xFFAC_7E10)
        || super::call_ptr(c, 0xFF9B_85B0, 0xFFAC_7E40)
        || super::call_ptr(c, 0xFF82_6A80, 0xFFAC_7E70)
    {
        return;
    }
    c.a[11] = c.movi(0x40);
    if super::call_ptr(c, 0xFF9B_9210, 0xFFAC_7EC0) {
        return;
    }
    c.a[0] = c.movk(8);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFAC_7F00) {
        return;
    }
    c.a[0] = c.movk(5);
    super::pstk_call(c, 0xFFAC_7F10, 0xFF9B_C550);
}

pub fn kano_df_lplk_e(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    kano_shake(c);
}

fn kano_shake(c: &mut Ctx) {
    let a = c.a[13] + 0x1E0;
    c.st_(a, 0, c.a[0]);
    super::cpu::mmtm12(c, &[9, 11]);
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAC_7FE0, 0xFF9B_C550);
}

pub fn kano_df_lplk_f(c: &mut Ctx) {
    super::cpu::mmfm12(c, &[9, 11]);
    c.a[0] = c.movk(8);
    if super::call_ptr(c, 0xFF9B_2AA0, 0xFFAC_80B0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return kano_shake(c);
    }
    if super::call_ptr(c, 0xFF9B_C5F0, 0xFFAC_8110) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFAC_8160);
}

pub fn kano_df_lplk_g(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_C5F0, 0xFFAC_8190) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFAC_81E0);
}

pub fn kano_df_lplk_h(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_C5F0, 0xFFAC_8210) {
        return;
    }
    c.a[10] = c.clr();
    if super::call_ptr(c, 0xFFAC_9CF0, 0xFFAC_8240) {
        return;
    }
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFAC_8290);
}

pub fn kano_df_lplk_i(c: &mut Ctx) {
    c.a[9] = c.movk(2);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_82D0) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAC_82E0, 0xFF9B_B6A0);
}

pub fn kano_df_lplk_j(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_9EE0);
}

/// The choked victim: push-off held off (4), every 2 frames while
/// Kano's action is 111h; then FFAC9EE0.
pub fn kano_grab_victim_wait(c: &mut Ctx) {
    c.a[7] = c.movk(4);
    c.st_(0x0106_2140, 0, c.a[7]);
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFAC_8400);
}

pub fn kano_grab_victim_wait_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_FA50, 0xFFAC_8430) {
        return;
    }
    c.cmp(c.a[1], 0x111);
    if c.z() {
        return kano_grab_victim_wait(c);
    }
    super::jump_ptr(c, 0xFFAC_9EE0);
}

/// Kung Lao's spin: action 119h, 6 frames of spin; then while run was
/// pressed within 0Eh frames, a hit check (13h) each frame; then 20h
/// frames winding down (30h blocked).
pub fn kunglao_fdf_rn(c: &mut Ctx) {
    c.a[1] = c.movi(0x119);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAC_84C0) {
        return;
    }
    c.a[9] = c.movk(2);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_8500) {
        return;
    }
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAC_8540) {
        return;
    }
    c.a[11] = c.movk(1);
    c.a[10] = c.movk(1);
    c.a[0] = c.movk(6);
    spin_start(c);
}

fn spin_start(c: &mut Ctx) {
    let a = c.a[13] + 0x230;
    c.st_(a, 1, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_85E0);
}

fn spin_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn kunglao_fdf_rn_b(c: &mut Ctx) {
    if c.call(kunglao_spin_tick, 0xFFAC_8600) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return spin_start(c);
    }
    spin_sleep(c, 0xFFAC_8680);
}

pub fn kunglao_fdf_rn_c(c: &mut Ctx) {
    if c.call(kunglao_spin_tick, 0xFFAC_86A0) {
        return;
    }
    c.a[0] = c.movi(0x0106_2570);
    if super::call_ptr(c, 0xFF9B_83A0, 0xFFAC_8700) {
        return;
    }
    c.cmp(c.a[1], 0xE);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[0] = c.movi(0x13);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFAC_8780) {
            return;
        }
        if !c.c() {
            return spin_sleep(c, 0xFFAC_8680);
        }
    }
    c.a[11] = c.movi(0x20);
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        if super::call_ptr(c, 0xFF9B_0190, 0xFFAC_8800) {
            return;
        }
        c.a[11] = c.movi(0x30);
    }
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAC_8860) {
        return;
    }
    spin_sleep(c, 0xFFAC_88B0);
}

pub fn kunglao_fdf_rn_d(c: &mut Ctx) {
    if c.call(kunglao_spin_tick, 0xFFAC_88D0) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return spin_sleep(c, 0xFFAC_88B0);
    }
    super::jump_ptr(c, 0xFFAC_9EE0);
}

/// A close HP special: the opponent takes half damage; a swing (A9
/// 20002h, 4 frames held).
pub fn close_hp_special(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9A_FF10);
    if super::call_ptr(c, 0xFF9B_9050, 0xFFAC_9530) {
        return;
    }
    c.a[9] = c.movi(0x2_0002);
    c.a[11] = c.movk(4);
    swing_attack(c);
}

/// Nightwolf's hatchet: a swing (A9 30002h, 0Ah frames held).
pub fn nightwolf_df_hp(c: &mut Ctx) {
    c.a[11] = c.movk(0xA);
    c.a[9] = c.movi(0x3_0002);
    swing_attack(c);
}

/// Action 115h, sound 5, 380h = 4, animation A9 to its active part;
/// each frame till it ends one hit check (15h); action 61Ch, held A11
/// frames, the recovery.
pub fn swing_attack(c: &mut Ctx) {
    c.a[1] = c.movi(0x115);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAC_9600) {
        return;
    }
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFAC_9E70, 0xFFAC_9630) {
        return;
    }
    c.a[0] = c.movk(4);
    let a = c.a[13] + 0x380;
    c.stb(a, c.a[0]);
    super::pstk_call(c, 0xFFAC_9660, 0xFF9B_B1A0);
}

pub fn swing_attack_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAC_9740) {
        return;
    }
    swing_sleep(c);
}

fn swing_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_9790);
}

pub fn swing_attack_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    if c.z() {
        c.a[0] = c.movi(0x15);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFAC_9810) {
            return;
        }
        if c.c() {
            c.a[0] = c.movk(1);
            let a = c.a[13] + 0x230;
            c.st_(a, 0, c.a[0]);
        }
    }
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAC_9880) {
        return;
    }
    c.a[0] = c.ld(c.a[9], 1);
    if !c.z() {
        return swing_sleep(c);
    }
    c.a[1] = c.movi(0x61C);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFFAC_9EA0, 0xFFAC_9900) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    c.call(super::process::process_sleep, 0xFFAC_9940);
}

pub fn swing_attack_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5FB0, 0xFFAC_9970) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movk(2);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Stryker's baton trip: action 11Ch, the swing to its active part,
/// then 20h frames each checking a hit (18h; not on an opponent in
/// action 18h). A hit: action 629h, held 20h frames (8 if the opponent
/// is grounded). Then the baton gone, the frame stamped (1062D30), the
/// recovery.
pub fn stryker_bf_hp(c: &mut Ctx) {
    c.a[1] = c.movi(0x11C);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAC_0120) {
        return;
    }
    c.a[9] = c.movi(0x2_0005);
    super::pstk_call(c, 0xFFAC_0150, 0xFF9B_B1A0);
}

pub fn stryker_bf_hp_b(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAC_0200) {
        return;
    }
    c.a[11] = c.movi(0x20);
    baton_sleep(c);
}

fn baton_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_0270);
}

pub fn stryker_bf_hp_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAC_02A0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    c.cmp(c.a[0], 0x18);
    if !c.z() {
        c.a[0] = c.movi(0x18);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFAC_0360) {
            return;
        }
        if c.c() {
            c.a[0] = c.movi(0x629);
            let a = c.a[13] + 0x1F0;
            c.st_(a, 0, c.a[0]);
            c.a[11] = c.movi(0x20);
            if super::call_ptr(c, 0xFF9B_1400, 0xFFAC_0530) {
                return;
            }
            if c.c() {
                c.a[11] = c.movi(8);
            }
            return hit_sleep(c);
        }
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return baton_sleep(c);
    }
    baton_end(c);
}

fn hit_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_05B0);
}

pub fn stryker_bf_hp_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAC_05E0) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return hit_sleep(c);
    }
    baton_end(c);
}

fn baton_end(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5FB0, 0xFFAC_03B0) {
        return;
    }
    c.a[0] = c.movi(0x0106_2D30);
    if super::call_ptr(c, 0xFF9B_84A0, 0xFFAC_0410) {
        return;
    }
    c.a[9] = c.movk(5);
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_A060, 0xFFAC_0460) {
        return;
    }
    c.a[0] = c.movk(2);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Jax's gotcha grab: attack 14h, action 112h, 6 frames of grab checks.
/// Caught (unblocked): the victim held (waits while Jax's action is
/// 112h) in front, pulled off the wall if near one, shaken, lifted;
/// then up to 5 punches of 7 damage, each with blood and a screen
/// shake; another needs LP within 8 frames. The last: the victim
/// knocked away (react_kunglao_ud_hk). Missed: action 61Bh, recovery.
pub fn jax_ff_lplk(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_9F10, 0xFFAC_5E60) {
        return;
    }
    c.a[0] = c.movk(0x14);
    let a = c.a[13] + 0x350;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFB5_6560, 0xFFAC_5ED0) {
        return;
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_5F10) {
        return;
    }
    c.a[0] = c.movk(3);
    c.a[1] = c.movi(0x112);
    super::pstk_call(c, 0xFFAC_5F40, 0xFF9B_B520);
}

pub fn jax_ff_lplk_b(c: &mut Ctx) {
    c.a[11] = c.movk(6);
    jax_grab_check(c);
}

fn jax_grab_check(c: &mut Ctx) {
    c.a[0] = c.movi(0x14);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFAC_6010) {
        return;
    }
    if c.c() {
        return jax_grab(c);
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_6070);
}

pub fn jax_ff_lplk_c(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return jax_grab_check(c);
    }
    jax_grab_miss(c);
}

fn jax_grab_miss(c: &mut Ctx) {
    c.a[0] = c.movi(0x61B);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0xD);
    c.call(super::process::process_sleep, 0xFFAC_6110);
}

pub fn jax_ff_lplk_d(c: &mut Ctx) {
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_6150) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x20);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAC_61B0) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(super::process::process_sleep, 0xFFAC_6200);
}

pub fn jax_ff_lplk_e(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAC_6240) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(super::process::process_sleep, 0xFFAC_6290);
}

pub fn jax_ff_lplk_f(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAC_62B0);
}

fn jax_grab(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_98C0, 0xFFAC_62F0) {
        return;
    }
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        return jax_grab_miss(c);
    }
    c.a[0] = c.movk(6);
    if super::call_ptr(c, 0xFFAC_9E70, 0xFFAC_6340) || super::call_ptr(c, 0xFF82_6A80, 0xFFAC_6370) {
        return;
    }
    c.a[7] = c.movi(0xFFAC_7740);
    if super::call_ptr(c, 0xFF9B_8B20, 0xFFAC_63D0) {
        return;
    }
    c.push(c.a[9]);
    c.a[9] = c.movi(0x1C);
    if super::call_ptr(c, 0xFF9B_92C0, 0xFFAC_6430) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x20);
    if super::call_ptr(c, 0xFF9B_C3B0, 0xFFAC_6490) {
        return;
    }
    c.a[9] = c.pop();
    c.a[10] = c.movi(0xFFAC_6F10);
    super::pstk_call(c, 0xFFAC_64E0, 0xFFAC_7850);
}

pub fn jax_ff_lplk_g(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.movi(0x3_0003);
    c.a[1] = c.movk(3);
    c.a[2] = c.movk(3);
    super::pstk_call(c, 0xFFAC_65C0, 0xFF9B_8780);
}

fn nudge_step(c: &mut Ctx, nudge: Option<u32>, r1: u32, r2: u32, next: u32) -> bool {
    match nudge {
        Some(v) => {
            c.a[0] = c.movi(v);
            if super::call_ptr(c, 0xFF9B_8F60, r1) {
                return true;
            }
        }
        None => {
            c.a[0] = c.movi(0x1C);
            if super::call_ptr(c, 0xFF9B_C430, r1) {
                return true;
            }
        }
    }
    if super::call_ptr(c, 0xFF9B_A590, r2) {
        return true;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, next);
    true
}

pub fn jax_ff_lplk_h(c: &mut Ctx) {
    nudge_step(c, Some(0x10), 0xFFAC_6680, 0xFFAC_66B0, 0xFFAC_6700);
}

pub fn jax_ff_lplk_i(c: &mut Ctx) {
    nudge_step(c, Some(0x5_0010), 0xFFAC_6760, 0xFFAC_6790, 0xFFAC_67E0);
}

pub fn jax_ff_lplk_j(c: &mut Ctx) {
    nudge_step(c, None, 0xFFAC_6830, 0xFFAC_6860, 0xFFAC_68B0);
}

pub fn jax_ff_lplk_k(c: &mut Ctx) {
    c.a[0] = c.clr();
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movk(5);
    jax_punch(c);
}

fn jax_punch(c: &mut Ctx) {
    let a = c.a[13] + 0x1E0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAC_6920, 0xFF9B_B540);
}

pub fn jax_ff_lplk_l(c: &mut Ctx) {
    c.a[0] = c.movk(7);
    c.a[14] = c.mov(c.a[0]);
    if super::call_ptr(c, 0xFF9A_F330, 0xFFAC_69E0)
        || super::call_ptr(c, 0xFF9B_2AA0, 0xFFAC_6A10)
        || super::call_ptr(c, 0xFF9A_F4C0, 0xFFAC_6A40)
    {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_6740, 0xFFAC_6A80) {
        return;
    }
    c.a[0] = c.movi(0x83);
    if super::call_ptr(c, 0xFFB5_8650, 0xFFAC_6AD0) {
        return;
    }
    c.a[0] = c.movk(0xC);
    if super::call_ptr(c, 0xFFB5_A5F0, 0xFFAC_6B10) {
        return;
    }
    c.a[0] = c.movi(0xFFAC_6ED0);
    if super::call_ptr(c, 0xFF9B_9050, 0xFFAC_6B70) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFAC_7600);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFAC_6BF0) {
        return;
    }
    let v = c.ld(c.a[13] + 0x140, 1);
    let a = c.a[0] + 0x80;
    c.st_(a, 1, v);
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return jax_final(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    if !c.z() {
        return jax_final(c);
    }
    super::cpu::mmtm12(c, &[9, 11]);
    c.a[9] = c.mov(c.a[11]);
    opp_step(c);
}

fn opp_step(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_C3B0, 0xFFAC_6D00) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFAC_6D50);
}

pub fn jax_ff_lplk_m(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 1);
    if !c.z() {
        return opp_step(c);
    }
    super::cpu::mmfm12(c, &[9, 11]);
    if c.call(jax_lp_mash, 0xFFAC_6DB0) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFAC_6E00);
}

pub fn jax_ff_lplk_n(c: &mut Ctx) {
    if c.call(jax_lp_mash, 0xFFAC_6E20) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFAC_6E70);
}

pub fn jax_ff_lplk_o(c: &mut Ctx) {
    if c.call(jax_lp_mash, 0xFFAC_6E90) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.dec(c.a[0], 1);
    jax_punch(c);
}

/// Run as the victim: blood (1).
pub fn jax_ff_lplk_blood(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    super::jump_ptr(c, 0xFFB0_DF70);
}

/// The victim flipped to Jax and placed by its action (table FFAC7000).
pub fn jax_ff_lplk_hold_pos(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_85B0, 0xFFAC_6F40) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x1F0, 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFAC_7000);
    c.a[0] = c.ld(c.a[0], 1);
    super::jump_ptr(c, 0xFF9B_8F60);
}

/// LP pressed within 8 frames: 230h set (no more punches).
pub fn jax_lp_mash(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2470);
    if super::call_ptr(c, 0xFF9B_83A0, 0xFFAC_73E0) {
        return;
    }
    c.cmp(c.a[1], 8);
    if !c.c() {
        c.a[0] = c.movk(1);
        let a = c.a[13] + 0x230;
        c.st_(a, 0, c.a[0]);
    }
}

fn jax_final(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAE_91D0);
    if super::call_ptr(c, 0xFF9B_8D60, 0xFFAC_74B0) || super::call_ptr(c, 0xFF9A_F410, 0xFFAC_74E0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.call(super::process::process_sleep, 0xFFAC_7530);
}

pub fn jax_ff_lplk_p(c: &mut Ctx) {
    c.a[0] = c.movi(0x4_0004);
    super::pstk_call(c, 0xFFAC_7560, 0xFF9B_B840);
}

pub fn jax_ff_lplk_q(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAC_75F0);
}

/// The held victim: push-off held off, every 2 frames while Jax's
/// action is 112h; then FFAC9EE0.
pub fn jax_grab_victim(c: &mut Ctx) {
    c.a[7] = c.movk(4);
    c.st_(0x0106_2140, 0, c.a[7]);
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFAC_77D0);
}

pub fn jax_grab_victim_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_FA50, 0xFFAC_7800) {
        return;
    }
    c.cmp(c.a[1], 0x112);
    if c.z() {
        return jax_grab_victim(c);
    }
    super::jump_ptr(c, 0xFFAC_9EE0);
}

/// A process-stack call: hold the victim (A10); within 40h of a wall
/// (either side of the victim): back off at 60000h for 8 frames.
pub fn jax_gotcha_wall(c: &mut Ctx) {
    let f = c.a[10];
    if super::call_ptr(c, f, 0xFFAC_7860) || super::call_ptr(c, 0xFF9B_0D50, 0xFFAC_7890) {
        return;
    }
    c.cmp(c.a[5], 0x40);
    if !c.c() {
        c.cmp(c.a[6], 0x40);
        if c.cc(crate::ctx::Cc::Hi) {
            return super::pstk_ret(c, 0xFFAC_7A60);
        }
    }
    c.a[0] = c.movi(0x6_0000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAC_7950) {
        return;
    }
    super::cpu::mmtm12(c, &[11]);
    c.a[11] = c.movk(8);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAC_79C0);
}

pub fn jax_gotcha_wall_b(c: &mut Ctx) {
    let f = c.a[10];
    if super::call_ptr(c, f, 0xFFAC_79D0) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFAC_79C0);
        return;
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFAC_7A10) {
        return;
    }
    let f = c.a[10];
    if super::call_ptr(c, f, 0xFFAC_7A20) {
        return;
    }
    super::cpu::mmfm12(c, &[11]);
    super::pstk_ret(c, 0xFFAC_7A60);
}

/// Mileena's roll: action 219h, sound 0Ah, curled up, rolling at A0000h
/// toward with a hit check (16h) each frame, 5 frames then up to 18h
/// more. A clean hit (not a boss): 0Bh frames more; then stopped, on the
/// ground, facing, the frame stamped (1062CD0), standing up. Blocked or
/// a boss: action 61Eh, bounced up (B0000h) and back (A000h) off the
/// opponent, landing.
pub fn mileena_bbd_hkhp(c: &mut Ctx) {
    c.a[1] = c.movi(0x219);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA4_F3A0) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if super::call_ptr(c, 0xFFB5_A5F0, 0xFFA4_F3F0) {
        return;
    }
    c.a[9] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_A4A0, 0xFFA4_F430) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFA4_F480);
}

pub fn mileena_bbd_hkhp_b(c: &mut Ctx) {
    c.a[9] = c.movk(0x1A);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFA4_F4C0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x4A);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFA4_F540) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA4_F580) {
        return;
    }
    c.a[11] = c.movk(5);
    c.a[10] = c.movi(0x18);
    c.a[0] = c.movi(0xA_0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA4_F610) {
        return;
    }
    roll(c);
}

fn roll(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA4_F640) || super::call_ptr(c, 0xFF9B_5570, 0xFFA4_F670) {
        return;
    }
    c.a[0] = c.movi(0x16);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA4_F6C0) {
        return;
    }
    if c.c() {
        return roll_hit(c);
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA4_F720);
}

pub fn mileena_bbd_hkhp_c(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return roll(c);
    }
    c.a[11] = c.movk(1);
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return roll(c);
    }
    roll_end(c);
}

fn roll_end(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_2B40, 0xFFA4_F8A0)
        || super::call_ptr(c, 0xFF9B_D1D0, 0xFFA4_F8D0)
        || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA4_F900)
    {
        return;
    }
    c.a[0] = c.movi(0x0106_2CD0);
    if super::call_ptr(c, 0xFF9B_84A0, 0xFFA4_F960) {
        return;
    }
    super::jump_ptr(c, 0xFF82_0420);
}

fn roll_hit(c: &mut Ctx) {
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        return roll_bounce(c);
    }
    if super::call_ptr(c, 0xFFB2_91E0, 0xFFA4_F7B0) {
        return;
    }
    if c.c() {
        return roll_bounce(c);
    }
    c.a[10] = c.movi(0xB);
    roll_hold(c);
}

fn roll_hold(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA4_F810) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA4_F860);
}

pub fn mileena_bbd_hkhp_d(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return roll_hold(c);
    }
    roll_end(c);
}

fn roll_bounce(c: &mut Ctx) {
    c.a[0] = c.movi(0x61E);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[11] = c.ld(c.a[8] + 0xB0, 0);
    if super::call_ptr(c, 0xFF9B_86B0, 0xFFA4_FA20) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFA4_FA80) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA4_FAB0) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0xB0, 0, c.a[11]);
    c.a[9] = c.movk(0x1A);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFA4_FB10) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    let a8 = c.a[8];
    c.a[0] = c.movi(0xFFF5_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[2] = c.movi(0x6000);
    c.st_(a8 + 0x20, 1, c.a[2]);
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA4_FC00) {
        return;
    }
    c.a[0] = c.movi(0xA000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFA4_FC60) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA4_FCB0);
}

pub fn mileena_bbd_hkhp_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA4_FCE0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(crate::ctx::Cc::Hi) {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFA4_FCB0);
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.mov(c.a[0]);
    c.a[2] = c.mov(c.a[0]);
    c.a[3] = c.movk(2);
    super::pstk_call(c, 0xFFA4_FD90, 0xFF9B_41E0);
}

pub fn mileena_bbd_hkhp_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_CCB0);
}

/// Sonya's bicycle kick: action 204h, sounds 3 and 5, up and forward
/// (40000h, rising 20000h, gravity -C000h), unhittable, a hit check
/// (14h) each frame (not on an opponent in 302h or 701h) till C0h above
/// the floor; then action 611h and a fall. A hit: blocked: bounce back
/// and land. Else a shake, the victim carried up (30000h toward,
/// 30000h up) 20h frames or till E0h up, then down (10000h, 8000h) for
/// 10h frames, kicked with a hit sound every 7 frames; then released
/// (action 61Ah), the recovery and a hop back.
pub fn sonya_bbd_hk(c: &mut Ctx) {
    c.a[1] = c.movi(0x204);
    if super::call_ptr(c, 0xFFA6_1430, 0xFFA5_DB80) {
        return;
    }
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_DBC0) {
        return;
    }
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_DC00) {
        return;
    }
    c.a[9] = c.movi(0x2_0001);
    super::pstk_call(c, 0xFFA5_DC30, 0xFF9B_B1A0);
}

fn sleep1(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn sonya_bbd_hk_b(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA5_DCE0) {
        return;
    }
    c.a[0] = c.movi(0x4_0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_DD40) {
        return;
    }
    let a8 = c.a[8];
    c.a[0] = c.movi(0xFFFE_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0xFFFF_4000);
    c.st_(a8 + 0x20, 1, c.a[0]);
    if super::call_ptr(c, 0xFF9B_0770, 0xFFA5_DE10) {
        return;
    }
    sleep1(c, 0xFFA5_DE60);
}

pub fn sonya_bbd_hk_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5570, 0xFFA5_DE90) || super::call_ptr(c, 0xFF9A_FA50, 0xFFA5_DEC0) {
        return;
    }
    c.cmp(c.a[1], 0x302);
    let skip = c.z() || {
        c.cmp(c.a[1], 0x701);
        c.z()
    };
    if !skip {
        c.a[0] = c.movi(0x14);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_DF70) {
            return;
        }
        if c.c() {
            return bbd_hit(c);
        }
    }
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_DFB0) || super::call_ptr(c, 0xFF9B_4840, 0xFFA5_DFE0) {
        return;
    }
    c.cmp(c.a[0], 0xC0);
    if c.c() {
        return sleep1(c, 0xFFA5_DE60);
    }
    c.a[0] = c.movi(0x611);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_0710, 0xFFA5_E080) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.movi(0xD);
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movk(4);
    c.a[6] = c.movi(0xFFA5_ED90);
    super::pstk_call(c, 0xFFA5_E130, 0xFF9B_41F0);
}

pub fn sonya_bbd_hk_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_1460);
}

fn bbd_hit(c: &mut Ctx) {
    c.a[1] = c.movi(0x611);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    c.a[0] = c.movi(0xFF9B_05D0);
    if super::call_ptr(c, 0xFF9B_9050, 0xFFA5_E260) {
        return;
    }
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        c.a[0] = c.clr();
        c.a[1] = c.movi(0xFFFA_0000);
        c.a[2] = c.movi(0x8000);
        c.a[3] = c.movk(4);
        return super::pstk_call(c, 0xFFA5_ECF0, 0xFF9B_41E0);
    }
    c.a[11] = c.movi(0x3_0030);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFA5_E2F0) {
        return;
    }
    c.push(c.a[9]);
    c.a[11] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_9210, 0xFFA5_E350) {
        return;
    }
    c.a[9] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFF9B_9FC0, 0xFFA5_E390) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[9] = c.pop();
    if super::call_ptr(c, 0xFF9B_C5F0, 0xFFA5_E3F0)
        || super::call_ptr(c, 0xFFAB_F3D0, 0xFFA5_E420)
        || super::call_ptr(c, 0xFF9A_F4C0, 0xFFA5_E450)
        || super::call_ptr(c, 0xFF82_2B40, 0xFFA5_E480)
        || super::call_ptr(c, 0xFF9B_8DB0, 0xFFA5_E4B0)
    {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA5_E4F0) {
        return;
    }
    c.a[0] = c.movk(1);
    let a = c.a[13] + 0x250;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x3_0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_E580) {
        return;
    }
    c.a[0] = c.movi(0xFFFD_0000);
    let (a8, a10) = (c.a[8], c.a[10]);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.st_(a10 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x20);
    carry_up(c);
}

fn carry_up(c: &mut Ctx) {
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    sleep1(c, 0xFFA5_E680);
}

pub fn sonya_bbd_hk_e(c: &mut Ctx) {
    if c.call(sonya_bbd_hit, 0xFFA5_E6A0) || super::call_ptr(c, 0xFF9B_4840, 0xFFA5_E6D0) {
        return;
    }
    c.cmp(c.a[0], 0xE0);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[0] = c.ld(c.a[13] + 0x230, 0);
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            return carry_up(c);
        }
    }
    c.a[0] = c.movi(0x1_0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_E790) {
        return;
    }
    c.a[0] = c.movi(0x8000);
    let (a8, a10) = (c.a[8], c.a[10]);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.st_(a10 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x10);
    carry_down(c);
}

fn carry_down(c: &mut Ctx) {
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    sleep1(c, 0xFFA5_E890);
}

pub fn sonya_bbd_hk_f(c: &mut Ctx) {
    if c.call(sonya_bbd_hit, 0xFFA5_E8B0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return carry_down(c);
    }
    c.a[0] = c.movi(0x103);
    if super::call_ptr(c, 0xFF9B_6BC0, 0xFFA5_E930) {
        return;
    }
    c.a[10] = c.movk(1);
    if super::call_ptr(c, 0xFFAC_9CF0, 0xFFA5_E970) {
        return;
    }
    c.a[1] = c.movi(0x61A);
    if c.call(sonya_bbd_opp_action, 0xFFA5_E9C0) {
        return;
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_E9F0) {
        return;
    }
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_A0C0, 0xFFA5_EA30) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFA5_EA40, 0xFF9B_B540);
}

pub fn sonya_bbd_hk_g(c: &mut Ctx) {
    c.a[9] = c.movi(0x1_0016);
    if super::call_ptr(c, 0xFF9B_B240, 0xFFA5_EB10) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_EB40) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x2_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFA5_EBD0, 0xFF9B_41E0);
}

pub fn sonya_bbd_hk_h(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);
}

pub fn sonya_bbd_hk_i(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);
}

/// Air callback: push-off held off (3).
pub fn air_cb_sonya_bbd_hk(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    c.st_(0x0106_2140, 0, c.a[0]);
}

/// A frame carrying the victim (A10): push-off held off, a hit sound
/// every 7 frames (250h), the victim flipped to face, placed (-30h x,
/// -20h y), given Sonya's motion, and stepped when her frame changes.
pub fn sonya_bbd_hit(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    c.st_(0x0106_2140, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        if super::call_ptr(c, 0xFFB5_7FD0, 0xFFA5_EE90) {
            return;
        }
        c.a[0] = c.movk(7);
    }
    let a = c.a[13] + 0x250;
    c.st_(a, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_85B0, 0xFFA5_EEF0) {
        return;
    }
    c.a[0] = c.movi(0xFFE0_FFD0);
    if super::call_ptr(c, 0xFF9B_8F60, 0xFFA5_EF50) {
        return;
    }
    for off in [0x20, 0x40, 0x60] {
        let v = c.ld(c.a[8] + off, 1);
        let a = c.a[10] + off;
        c.st_(a, 1, v);
    }
    c.a[5] = c.mov(c.a[9]);
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_F020) {
        return;
    }
    c.cmp(c.a[5], c.a[9]);
    if c.z() {
        return;
    }
    super::call_ptr(c, 0xFF9A_EBA0, 0xFFA5_F070);
}

/// The opponent's action set to A1 (61Ah).
pub fn sonya_bbd_opp_action(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[1] = c.movi(0x61A);
    let a = c.a[0] + 0x1F0;
    c.st_(a, 0, c.a[1]);
}

/// Reptile's slide: action 216h, sliding at D0000h toward 10h frames
/// with a hit check (15h; not on a grounded opponent). Blocked: Kabal's
/// dash-blocked ending. A hit: 0Eh more frames, stopped, 6 frames,
/// facing, a second slide (D0000h, up to 14h frames, hit check 16h),
/// stopped 14h frames, the recovery.
pub fn reptile_bf_lk(c: &mut Ctx) {
    c.a[1] = c.movi(0x216);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_1540) {
        return;
    }
    c.a[9] = c.movi(0x46);
    if super::call_ptr(c, 0xFFA6_1370, 0xFFA5_1580) {
        return;
    }
    c.a[0] = c.movi(0xD_0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_15E0) {
        return;
    }
    c.a[10] = c.movi(0x10);
    rep_sleep(c, 0xFFA5_1650);
}

fn rep_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn reptile_bf_lk_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_A590, 0xFFA5_1680)
        || super::call_ptr(c, 0xFF9B_5570, 0xFFA5_16B0)
        || super::call_ptr(c, 0xFF9B_1400, 0xFFA5_16E0)
    {
        return;
    }
    if !c.c() {
        c.a[0] = c.movi(0x15);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_1740) {
            return;
        }
        if c.c() {
            c.b[2] = c.mov(c.b[2]);
            if !c.z() {
                return super::jump_ptr(c, 0xFFA5_2C50);
            }
            c.a[10] = c.movk(0xE);
            return rep_sleep(c, 0xFFA5_1810);
        }
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return rep_sleep(c, 0xFFA5_1650);
    }
    super::jump_ptr(c, 0xFFA6_13D0);
}

pub fn reptile_bf_lk_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_A590, 0xFFA5_1840) || super::call_ptr(c, 0xFF9B_5570, 0xFFA5_1870) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return rep_sleep(c, 0xFFA5_1810);
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_18B0) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(super::process::process_sleep, 0xFFA5_1900);
}

pub fn reptile_bf_lk_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_1930) {
        return;
    }
    c.a[9] = c.movi(0xB);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFA5_1980) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFA5_1990, 0xFF9B_B540);
}

pub fn reptile_bf_lk_e(c: &mut Ctx) {
    c.a[0] = c.movi(0xD_0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_1A60) {
        return;
    }
    c.a[10] = c.movk(0x14);
    rep_sleep(c, 0xFFA5_1AC0);
}

pub fn reptile_bf_lk_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x16);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_1B10) {
        return;
    }
    if !c.c() {
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            return rep_sleep(c, 0xFFA5_1AC0);
        }
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_1B60) {
        return;
    }
    c.a[0] = c.movi(0x14);
    c.call(super::process::process_sleep, 0xFFA5_1BB0);
}

pub fn reptile_bf_lk_g(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFA5_1BC0, 0xFF9B_B540);
}

pub fn reptile_bf_lk_h(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

/// Nightwolf's shadow charge: action 214h, sound 8, a misc process (1),
/// no shadow, two frames creeping, then 90000h toward up to 14h frames
/// with a hit check (11h); stopped, action 605h, 10h frames, recovery.
pub fn nightwolf_charge(c: &mut Ctx) {
    c.a[1] = c.movi(0x214);
    if super::call_ptr(c, 0xFFA6_1430, 0xFFA5_D680) {
        return;
    }
    c.a[9] = c.movk(4);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_D6B0) {
        return;
    }
    c.a[0] = c.movk(8);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_D6E0) {
        return;
    }
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFA5_D720) || super::call_ptr(c, 0xFF9B_0250, 0xFFA5_D750) {
        return;
    }
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_D790) || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_D7C0) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFA5_D810);
}

pub fn nightwolf_charge_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_A590, 0xFFA5_D840) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFA5_D890);
}

pub fn nightwolf_charge_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x9_0000);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_D8F0) || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_D920) {
        return;
    }
    c.a[11] = c.movi(0x14);
    rep_sleep(c, 0xFFA5_D990);
}

pub fn nightwolf_charge_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x11);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_D9E0) {
        return;
    }
    if !c.c() {
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            return rep_sleep(c, 0xFFA5_D990);
        }
    }
    if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_DA30) {
        return;
    }
    c.a[0] = c.movi(0x605);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x10);
    c.call(super::process::process_sleep, 0xFFA5_DAC0);
}

pub fn nightwolf_charge_e(c: &mut Ctx) {
    c.a[9] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_9F50, 0xFFA5_DB00) {
        return;
    }
    c.a[0] = c.movk(3);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Sheeva's stomp: action 20Fh, up (yvel -80000h) till E8h above the
/// ground, over the opponent's x, down (60000h, gravity 8000h; the air
/// callback checks the hit), the impact. The opponent knocked down
/// (30Bh): pinned, bounced (react_stomp_bounce) and a second stomp
/// away from the far wall. Missed: action 62Fh, 0Ch frames, a step;
/// 8 frames more against a boss.
pub fn sheeva_du(c: &mut Ctx) {
    c.a[1] = c.movi(0x20F);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_55F0) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_5620) {
        return;
    }
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_5650) || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_5680) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[11] = c.ld(c.a[0] + 0x90, 0);
    let a8 = c.a[8];
    c.a[0] = c.movi(0xFFF8_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0xFFFF_0000);
    c.st_(a8 + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA5_57B0);
}

pub fn sheeva_du_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_48B0, 0xFFA5_57E0) {
        return;
    }
    c.cmp(c.a[0], 0xE8);
    if c.cc(crate::ctx::Cc::Lt) {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFA5_57B0);
        return;
    }
    let a = c.a[8] + 0x90;
    c.st_(a, 0, c.a[11]);
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_5860) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x40);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x6_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(2);
    c.a[6] = c.movi(0xFFA5_6430);
    super::pstk_call(c, 0xFFA5_5930, 0xFF9B_41F0);
}

pub fn sheeva_du_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA5_59A0, 0xFFA5_6240);
}

fn step_sleep(c: &mut Ctx, r1: u32, next: u32) {
    if super::call_ptr(c, 0xFF9B_A590, r1) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, next);
}

pub fn sheeva_du_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_FA50, 0xFFA5_5A40) {
        return;
    }
    c.cmp(c.a[1], 0x30B);
    if !c.z() {
        c.a[0] = c.movi(0x62F);
        let a = c.a[13] + 0x1F0;
        c.st_(a, 0, c.a[0]);
        if super::call_ptr(c, 0xFF9B_0190, 0xFFA5_5E60) {
            return;
        }
        c.a[0] = c.movi(0xC);
        c.call(super::process::process_sleep, 0xFFA5_5EB0);
        return;
    }
    step_sleep(c, 0xFFA5_5AA0, 0xFFA5_5AF0);
}

pub fn sheeva_du_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_07D0, 0xFFA5_5B20) || c.call(sheeva_stomp_pin, 0xFFA5_5B40) {
        return;
    }
    c.a[0] = c.clr();
    c.a[11] = c.movi(0xFFAD_AA60);
    super::pstk_call(c, 0xFFA5_5B80, 0xFFA5_5FF0);
}

pub fn sheeva_du_f(c: &mut Ctx) {
    step_sleep(c, 0xFFA5_5C20, 0xFFA5_5C70);
}

pub fn sheeva_du_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x6_0000);
    if super::call_ptr(c, 0xFF9B_0F00, 0xFFA5_5CD0) {
        return;
    }
    c.a[11] = c.clr();
    super::pstk_call(c, 0xFFA5_5CE0, 0xFFA5_5FF0);
}

pub fn sheeva_du_h(c: &mut Ctx) {
    step_sleep(c, 0xFFA5_5D80, 0xFFA5_5DD0);
}

pub fn sheeva_du_i(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

pub fn sheeva_du_j(c: &mut Ctx) {
    step_sleep(c, 0xFFA5_5EE0, 0xFFA5_5F30);
}

pub fn sheeva_du_k(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_91E0, 0xFFA5_5F60) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFA6_13D0);
    }
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFA5_5FD0);
}

pub fn sheeva_du_l(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

/// A process-stack call: a landing shake (80008h), a step, x velocity
/// A0, a hop (up A0000h, gravity C000h); then (A11 set) the opponent's
/// process to A11, and the impact.
pub fn sheeva_stomp_land(c: &mut Ctx) {
    c.mmtm_sp(&[0, 11]);
    c.a[11] = c.movi(0x8_0008);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFA5_6070) || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_60A0) {
        return;
    }
    c.mmfm_sp(&[0, 11]);
    if super::call_ptr(c, 0xFF82_2BA0, 0xFFA5_60F0) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0xC000);
    c.a[3] = c.movk(2);
    super::pstk_call(c, 0xFFA5_6180, 0xFF9B_41E0);
}

pub fn sheeva_stomp_land_b(c: &mut Ctx) {
    c.a[7] = c.mov(c.a[11]);
    if !c.z() && super::call_ptr(c, 0xFF9B_8D60, 0xFFA5_6240) {
        return;
    }
    sheeva_stomp_impact(c);
}

/// A process-stack call: sound 1, a shake (70004h), push-off held off
/// 12h, the landing frames.
pub fn sheeva_stomp_impact(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_6270) {
        return;
    }
    c.a[11] = c.movi(0x7_0004);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFA5_62D0) {
        return;
    }
    c.a[7] = c.movi(0x12);
    c.st_(0x0106_2140, 0, c.a[7]);
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_6350) || super::call_ptr(c, 0xFF9B_9FC0, 0xFFA5_6380) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFA5_6390, 0xFF9B_B540);
}

pub fn sheeva_stomp_impact_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA5_6420);
}

/// Cyrax's teleport: action 20Ah in the air keeping his motion, a step;
/// split into parts 2..8 (cyrax_tele_piece), a sound (8); stopped,
/// unhittable, no shadow, behind the opponent facing them, on the
/// ground; 0Ah frames later reassembled (cyrax_parts_proc).
pub fn cyrax_fd_bl(c: &mut Ctx) {
    c.a[5] = c.ld(c.a[8] + 0x40, 1);
    c.a[6] = c.ld(c.a[8] + 0x60, 1);
    c.mmtm_sp(&[5, 6]);
    c.a[1] = c.movi(0x20A);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF9D_9240, 0xFFA5_8DC0) {
        return;
    }
    c.mmfm_sp(&[5, 6]);
    let a8 = c.a[8];
    c.st_(a8 + 0x40, 1, c.a[5]);
    c.st_(a8 + 0x60, 1, c.a[6]);
    c.a[9] = c.movi(0x3_0007);
    super::pstk_call(c, 0xFFA5_8E50, 0xFF9B_B1A0);
}

/// Parts A11..8 of animation 7, each an object (Cyrax's palette, z 51h,
/// aligned to him) and a process `proc` (A8 the part, A9 its frame);
/// `d` shifts the return addresses (0 from cyrax_fd_bl, 540h from
/// cyrax_parts_proc). True: ended in the ROM.
fn cyrax_parts(c: &mut Ctx, proc: u32, d: u32) -> bool {
    loop {
        c.a[9] = c.movk(7);
        if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_8F10 + d) {
            return true;
        }
        c.a[14] = c.mov(c.a[11]);
        if super::call_ptr(c, 0xFF9B_A0C0, 0xFFA5_8F50 + d) {
            return true;
        }
        c.a[5] = c.ld(c.a[9], 1);
        if super::call_ptr(c, 0xFF9B_3120, 0xFFA5_8F90 + d) {
            return true;
        }
        let v = c.ld(c.a[10] + 0x1F0, 0);
        let a = c.a[8] + 0x1F0;
        c.st_(a, 0, v);
        c.a[0] = c.movi(0xFFB0_48E0);
        if super::call_ptr(c, 0xFFB0_2670, 0xFFA5_9020 + d) {
            return true;
        }
        c.a[0] = c.movi(0x200);
        let a = c.a[8] + 0x1C0;
        c.st_(a, 0, c.a[0]);
        if super::call_ptr(c, 0xFF9B_9860, 0xFFA5_9090 + d) {
            return true;
        }
        c.a[0] = c.mov(c.a[8]);
        c.a[1] = c.mov(c.a[10]);
        if super::call_ptr(c, 0xFF9B_5290, 0xFFA5_90E0 + d) || super::call_ptr(c, 0xFF9B_6660, 0xFFA5_9110 + d) {
            return true;
        }
        c.a[1] = c.movi(0x112);
        c.a[7] = c.movi(proc);
        if super::call_ptr(c, 0xFF96_9DD0, 0xFFA5_9190 + d) {
            return true;
        }
        c.a[8] = c.mov(c.a[10]);
        c.a[11] = c.inc(c.a[11], 1);
        c.cmp(c.a[11], 9);
        if c.z() {
            return false;
        }
    }
}

pub fn cyrax_fd_bl_b(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[11] = c.movk(2);
    if cyrax_parts(c, 0xFFA5_9D60, 0) {
        return;
    }
    c.a[0] = c.movk(8);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFA5_9220) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA5_9270);
}

pub fn cyrax_fd_bl_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_92A0)
        || super::call_ptr(c, 0xFF9B_0770, 0xFFA5_92D0)
        || super::call_ptr(c, 0xFF9B_0550, 0xFFA5_9300)
        || super::call_ptr(c, 0xFF9B_0250, 0xFFA5_9330)
        || c.call(teleport_behind, 0xFFA5_9350)
        || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_9380)
        || super::call_ptr(c, 0xFF9B_D1D0, 0xFFA5_93B0)
    {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFA5_9400);
}

/// Cyrax reassembled: parts 2..8 fly in (cyrax_part_fly), a sound (9);
/// when the last part's process is at FFA59CF0: hittable, flag 20h
/// clear, his shadow back, char_anim_alt_pstk (A9 7, A0 3).
pub fn cyrax_parts_proc(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[11] = c.movk(2);
    if cyrax_parts(c, 0xFFA5_9900, 0x540) {
        return;
    }
    c.a[11] = c.mov(c.a[0]);
    c.a[0] = c.movk(9);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFA5_9770) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA5_97C0);
}

pub fn cyrax_parts_proc_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[11] + 0xE0, 1);
    c.cmp(c.a[0], 0xFFA5_9CF0);
    if !c.z() {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFA5_97C0);
        return;
    }
    if super::call_ptr(c, 0xFF9B_0710, 0xFFA5_9850)
        || super::call_ptr(c, 0xFF9B_05D0, 0xFFA5_9880)
        || super::call_ptr(c, 0xFF9B_01F0, 0xFFA5_98B0)
    {
        return;
    }
    c.a[9] = c.movk(7);
    c.a[0] = c.movk(3);
    super::jump_ptr(c, 0xFF9B_B630);
}

/// Kitana's fan lift: action 11Bh, the swing, sound 2; up to C0h frames
/// with a hit check (12h) and a trail process every 0Ch frames; then
/// held 10h frames (50h on a hit), trails going on; the recovery, the
/// combo over.
pub fn kitana_bbb_hp(c: &mut Ctx) {
    c.a[1] = c.movi(0x11B);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAC_0CC0) {
        return;
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_0D00) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAC_0D10, 0xFF9B_B540);
}

fn lift_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn kitana_bbb_hp_b(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAC_0DC0) || super::call_ptr(c, 0xFF9B_0190, 0xFFAC_0DF0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB5_A5F0, 0xFFAC_0E30) {
        return;
    }
    c.a[11] = c.movi(1);
    c.a[10] = c.movi(0xC0);
    lift_sleep(c, 0xFFAC_0EC0);
}

/// Every 0Ch frames (A11) a trail process; `r1`/`r2` the return points.
fn lift_trail(c: &mut Ctx, r1: u32, r2: u32) -> bool {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] == 0 {
        c.a[11] = c.movk(0xC);
        c.a[1] = c.movi(0x10E);
        c.a[7] = c.movi(0xFFAC_1310);
        if super::call_ptr(c, 0xFF96_9DD0, r1) {
            return true;
        }
    }
    super::call_ptr(c, 0xFF9B_BCB0, r2)
}

pub fn kitana_bbb_hp_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFAC_0F10) {
        return;
    }
    if !c.c() {
        if lift_trail(c, 0xFFAC_0FC0, 0xFFAC_0FF0) {
            return;
        }
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            return lift_sleep(c, 0xFFAC_0EC0);
        }
    }
    c.a[10] = c.movi(0x10);
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        c.a[10] = c.movi(0x50);
    }
    lift_sleep(c, 0xFFAC_10B0);
}

pub fn kitana_bbb_hp_d(c: &mut Ctx) {
    if lift_trail(c, 0xFFAC_1150, 0xFFAC_1180) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return lift_sleep(c, 0xFFAC_10B0);
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_11D0)
        || super::call_ptr(c, 0xFF9B_9FC0, 0xFFAC_1200)
        || super::call_ptr(c, 0xFF9B_9FC0, 0xFFAC_1230)
    {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAC_1240, 0xFF9B_B540);
}

pub fn kitana_bbb_hp_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_ECE0, 0xFFAC_12E0) {
        return;
    }
    super::pstk_ret(c, 0xFFAC_1300);
}

/// A fan-lift trail: an image of the swing's 4th segment aligned to
/// Kitana, played, then deleted.
pub fn kitana_bbb_hp_trail(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_1360) {
        return;
    }
    c.a[14] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_A0C0, 0xFFAC_13A0) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if super::call_ptr(c, 0xFF9B_30E0, 0xFFAC_13E0) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFF9B_5290, 0xFFAC_1430) || super::call_ptr(c, 0xFF9B_6660, 0xFFAC_1460) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAC_1470, 0xFF9B_BDE0);
}

pub fn kitana_bbb_hp_trail_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_6FF0, 0xFFAC_1520) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);
}

/// A reassembling part (A11 its number): placed back along its table
/// vector (FFA59F60, x24), flying in at -1.5 times it, 10h frames; then
/// stopped on its frame (230h) 3 frames and deleted.
pub fn cyrax_part_fly(c: &mut Ctx) {
    let a = c.a[13] + 0x230;
    c.st_(a, 1, c.a[9]);
    c.a[11] = c.dec(c.a[11], 2);
    c.a[11] = c.sll(c.a[11], 6);
    c.a[11] = c.add(c.a[11], 0xFFA5_9F60);
    c.a[5] = c.mov(c.a[11]);
    let x24 = |c: &mut Ctx, v: u32| -> u32 {
        let mut r = c.sll(v, 3);
        c.a[2] = c.mov(r);
        r = c.sll(r, 1);
        r = c.add(r, c.a[2]);
        r
    };
    let v = c.ld(c.a[5], 1);
    c.a[5] = c.a[5].wrapping_add(0x20);
    c.a[0] = x24(c, v);
    let v = c.ld(c.a[5], 1);
    c.a[1] = x24(c, v);
    c.a[0] = c.sra(c.a[0], 0x10);
    c.a[1] = c.sra(c.a[1], 0x10);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFA5_9A70) {
        return;
    }
    c.a[0] = c.ld(c.a[11], 1);
    c.a[11] = c.a[11].wrapping_add(0x20);
    c.a[1] = c.ld(c.a[11], 1);
    c.a[2] = c.mov(c.a[0]);
    c.a[3] = c.mov(c.a[1]);
    c.a[2] = c.sra(c.a[2], 1);
    c.a[3] = c.sra(c.a[3], 1);
    c.a[0] = c.add(c.a[0], c.a[2]);
    c.a[1] = c.add(c.a[1], c.a[3]);
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.neg(c.a[1]);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[1]);
    c.a[1] = c.movk(2);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFA5_9B70) {
        return;
    }
    c.a[11] = c.movi(0x10);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA5_9BE0);
}

pub fn cyrax_part_fly_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_9C10) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFA5_9BE0);
        return;
    }
    if super::call_ptr(c, 0xFF96_B150, 0xFFA5_9C50) {
        return;
    }
    c.a[9] = c.ld(c.a[13] + 0x230, 1);
    if super::call_ptr(c, 0xFF9B_C0F0, 0xFFA5_9CA0) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFA5_9CF0);
}

pub fn cyrax_part_fly_c(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_6FF0, 0xFFA5_9D30) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);
}

/// A teleport part (A11 its number) flying off along its table vector
/// (FFA59F60) till off screen; then removed.
pub fn cyrax_tele_piece(c: &mut Ctx) {
    c.a[11] = c.dec(c.a[11], 2);
    c.a[11] = c.sll(c.a[11], 6);
    c.a[11] = c.add(c.a[11], 0xFFA5_9F60);
    c.a[0] = c.ld(c.a[11], 1);
    c.a[11] = c.a[11].wrapping_add(0x20);
    c.a[1] = c.ld(c.a[11], 1);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[1]);
    c.a[1] = c.movk(2);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFA5_9E30) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA5_9E80);
}

pub fn cyrax_tele_piece_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_9EB0) || c.call(super::objlist::obj_screen_pos, 0xFFA5_9EE0) {
        return;
    }
    if c.z() {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFA5_9E80);
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF80_7440, 0xFFA5_9F30) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);
}

/// Kano's upward ball: action 21Ah, sound 4, no throw; forward at 70000h
/// (90000h against a grounded opponent) and up (30000h, gravity
/// -10000h), curled, 0Ah frames with a hit check (13h). Missed: action
/// 62Dh, slowing while rising (gravity 18000h), then a fall and the
/// landing. A hit: action 602h, a sound, bounced off (x 30000h and
/// 80000h up; blocked 90000h straight up) and landing.
pub fn kano_fdf_hklk(c: &mut Ctx) {
    c.a[1] = c.movi(0x21A);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA4_E980) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA4_E9B0) || super::call_ptr(c, 0xFF9B_02B0, 0xFFA4_E9E0) {
        return;
    }
    c.a[9] = c.movi(0x7_0000);
    if super::call_ptr(c, 0xFF9B_1400, 0xFFA4_EA40) {
        return;
    }
    if c.c() {
        c.a[9] = c.movi(0x9_0000);
    }
    c.a[0] = c.mov(c.a[9]);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA4_EAC0) {
        return;
    }
    let a8 = c.a[8];
    c.a[0] = c.movi(0xFFFD_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0xFFFF_0000);
    c.st_(a8 + 0x20, 1, c.a[0]);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x18);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFA4_EBC0) {
        return;
    }
    c.a[9] = c.movk(0x1A);
    if super::call_ptr(c, 0xFFA6_1370, 0xFFA4_EBF0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA4_EC50) {
        return;
    }
    c.a[11] = c.movk(0xA);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA4_ECB0);
}

pub fn kano_fdf_hklk_b(c: &mut Ctx) {
    c.cmp(c.a[11], 0x14);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[0] = c.movi(0x13);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFA4_ED30) {
            return;
        }
        if c.c() {
            return ball_hit(c);
        }
    }
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA4_ED70) {
        return;
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFA4_ECB0);
        return;
    }
    c.a[1] = c.movi(0x62D);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    c.a[0] = c.movi(0x1_8000);
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA4_EE60);
}

pub fn kano_fdf_hklk_c(c: &mut Ctx) {
    if c.call(xvel_damp_8, 0xFFA4_EE80) || super::call_ptr(c, 0xFF9B_BCB0, 0xFFA4_EEB0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    if c.cc(crate::ctx::Cc::Mi) {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFA4_EE60);
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFF82_2BA0, 0xFFA4_EF20) {
        return;
    }
    c.a[0] = c.movi(0x5000);
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[0]);
    c.a[0] = c.movi(0xD);
    c.a[1] = c.mov(c.a[0]);
    c.a[2] = c.mov(c.a[0]);
    c.a[3] = c.movk(2);
    c.a[6] = c.movi(0xFFA4_F090);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFA4_EFF0, 0xFF9B_41F0);
}

pub fn kano_fdf_hklk_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_CCB0);
}

fn ball_hit(c: &mut Ctx) {
    c.a[0] = c.movi(0x602);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x7_0008);
    if super::call_ptr(c, 0xFFB5_A4F0, 0xFFA4_F1C0) {
        return;
    }
    c.a[0] = c.movi(0x3_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        c.a[0] = c.clr();
        c.a[1] = c.movi(0xFFF7_0000);
    }
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(2);
    super::pstk_call(c, 0xFFA4_F2B0, 0xFF9B_41E0);
}

pub fn kano_fdf_hklk_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);
}

/// Jax's dash punch: action 205h, sound 3, the wind-up; A0000h toward,
/// 8 frames with a hit check (10h), then 10h frames slowing by 1/32nd
/// (stopped if it turned), checking till 5 are left, then action 62Ch.
/// A hit: at most 40000h on, push-off held off 20h, 4 frames; blocked:
/// stopped 4 frames. Then the recovery.
pub fn jax_ff_hklk(c: &mut Ctx) {
    c.a[1] = c.movi(0x205);
    if super::call_ptr(c, 0xFFA6_1430, 0xFFA5_F760) {
        return;
    }
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_F790) {
        return;
    }
    c.a[9] = c.movk(2);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_F7C0) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[0] = c.movi(0x3_0002);
    super::pstk_call(c, 0xFFA5_F800, 0xFF9B_B840);
}

fn dash_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn jax_ff_hklk_b(c: &mut Ctx) {
    c.a[11] = c.movi(0xA_0000);
    c.a[0] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_F8E0) || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_F910) {
        return;
    }
    c.a[10] = c.movk(8);
    dash_sleep(c, 0xFFA5_F970);
}

pub fn jax_ff_hklk_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_F9C0) {
        return;
    }
    if c.c() {
        return dash_hit(c);
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return dash_sleep(c, 0xFFA5_F970);
    }
    let v = c.ld(c.a[8] + 0x40, 1);
    let a = c.a[13] + 0x230;
    c.st_(a, 1, v);
    c.a[10] = c.movi(0x10);
    dash_sleep(c, 0xFFA5_FA80);
}

pub fn jax_ff_hklk_d(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[6] = c.mov(c.a[0]);
    c.a[5] = c.ld(c.a[13] + 0x230, 1);
    c.a[6] = c.sra(c.a[6], 0x1F);
    c.a[5] = c.sra(c.a[5], 0x1F);
    c.cmp(c.a[6], c.a[5]);
    if !c.z() {
        c.a[0] = c.clr();
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 5);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    if super::call_ptr(c, 0xFF82_2BA0, 0xFFA5_FB80) {
        return;
    }
    c.cmp(c.a[10], 5);
    if c.c() {
        c.a[0] = c.movi(0x62C);
        let a = c.a[13] + 0x1F0;
        c.st_(a, 0, c.a[0]);
    } else {
        c.a[0] = c.movi(0x10);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_FC00) {
            return;
        }
        if c.c() {
            return dash_hit(c);
        }
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return dash_sleep(c, 0xFFA5_FA80);
    }
    jax_ff_hklk_e(c);
}

fn dash_hit(c: &mut Ctx) {
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_FF30) {
            return;
        }
        c.a[0] = c.movi(4);
        c.call(super::process::process_sleep, 0xFFA5_FF80);
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0x4_0000);
    if !c.c() {
        c.a[0] = c.movi(0x4_0000);
        if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_FD80) {
            return;
        }
    }
    c.a[0] = c.movi(0x20);
    c.st_(0x0106_2140, 0, c.a[0]);
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFFA5_FE20);
}

pub fn jax_ff_hklk_e(c: &mut Ctx) {
    c.a[9] = c.movk(2);
    if super::call_ptr(c, 0xFF9B_9F50, 0xFFA5_FE60) {
        return;
    }
    c.a[0] = c.movk(5);
    super::pstk_call(c, 0xFFA5_FE70, 0xFF9B_B540);
}

pub fn jax_ff_hklk_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_1460);
}

pub fn jax_ff_hklk_g(c: &mut Ctx) {
    jax_ff_hklk_e(c);
}

/// Sub-Zero's ice clone (in the air): action 202h, the frame stamped
/// (1062B20), the clone process (ice_clone_proc, A3 the distance in its
/// 60h), sound 4, a hop back (60000h, up 60000h) and the landing.
pub fn subzero_db_lp(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9D_9240, 0xFFA5_FFC0) {
        return;
    }
    c.a[1] = c.movi(0x202);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    c.a[0] = c.movi(0x0106_2B20);
    if super::call_ptr(c, 0xFF9B_84A0, 0xFFA6_0060) {
        return;
    }
    c.a[0] = c.movi(0x0204_0205);
    if super::call_ptr(c, 0xFF9B_8320, 0xFFA6_00C0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[7] = c.movi(0xFFA6_04D0);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFA6_0130) {
        return;
    }
    for off in [0x140, 0x170] {
        let v = c.ld(c.a[13] + off, 1);
        let a = c.a[0] + off;
        c.st_(a, 1, v);
    }
    if super::call_ptr(c, 0xFF82_5EC0, 0xFFA6_01C0) {
        return;
    }
    let a = c.a[0] + 0x60;
    c.st_(a, 1, c.a[3]);
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA6_0210) {
        return;
    }
    c.a[9] = c.movi(0x1B);
    if super::call_ptr(c, 0xFFA6_1370, 0xFFA6_0250) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.movi(0x6_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(3);
    super::pstk_call(c, 0xFFA6_0310, 0xFF9B_41E0);
}

/// Landed: action 304h, facing, a step, 3 frames, recovery.
pub fn subzero_clone_land(c: &mut Ctx) {
    c.a[1] = c.movi(0x304);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFA6_03F0) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    if super::call_ptr(c, 0xFFA6_1370, 0xFFA6_0430) || super::call_ptr(c, 0xFF9B_A590, 0xFFA6_0460) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFA6_04B0);
}

pub fn subzero_clone_land_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_1460);
}

/// The clone (A11 Sub-Zero's distance; under 50h: just a puff): a copy
/// of Sub-Zero's frame and palette, sliding back 4 a frame for 0Ah
/// frames; then 20h frames (2Ah against a human; a boss shatters it at
/// once) waiting for a touch, six shakes; then it shatters.
pub fn ice_clone_proc(c: &mut Ctx) {
    c.cmp(c.a[11], 0x50);
    if c.c() {
        c.a[0] = c.movk(3);
        if super::call_ptr(c, 0xFFB3_B6C0, 0xFFA6_0C40) {
            return;
        }
        return super::jump_ptr(c, 0xFF96_9950);
    }
    let v = c.ld(c.a[8] + 0x1C0, 0);
    let a = c.a[13] + 0x230;
    c.st_(a, 0, v);
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFA6_1370, 0xFFA6_0570) {
        return;
    }
    c.a[11] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_3440, 0xFFA6_05B0) {
        return;
    }
    let a = c.a[13] + 0x270;
    c.st_(a, 1, c.a[0]);
    c.mmtm_sp(&[8, 11]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFF9B_CD40, 0xFFA6_0640) {
        return;
    }
    c.mmfm_sp(&[8, 11]);
    for off in [0xF0, 0x1F0] {
        let v = c.ld(c.a[11] + off, 0);
        let a = c.a[8] + off;
        c.st_(a, 0, v);
    }
    c.a[0] = c.ld(c.a[11] + 0x1D0, 1);
    if super::call_ptr(c, 0xFF9B_A1A0, 0xFFA6_0710)
        || super::call_ptr(c, 0xFFB0_7A30, 0xFFA6_0740)
        || super::call_ptr(c, 0xFF9B_6660, 0xFFA6_0770)
    {
        return;
    }
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFA6_07B0) {
        return;
    }
    c.a[10] = c.movk(0xA);
    clone_slide(c);
}

fn clone_slide(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_FFFC);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFA6_0820) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA6_0870);
}

fn clone_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn ice_clone_proc_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return clone_slide(c);
    }
    if super::call_ptr(c, 0xFFB2_91E0, 0xFFA6_08B0) {
        return;
    }
    if c.c() {
        return ice_clone_shatter(c);
    }
    c.a[11] = c.movi(0x2A);
    if super::call_ptr(c, 0xFF9B_1550, 0xFFA6_0910) {
        return;
    }
    if !c.c() {
        c.a[11] = c.movi(0x20);
    }
    clone_sleep(c, 0xFFA6_0990);
}

pub fn ice_clone_proc_c(c: &mut Ctx) {
    if c.call(ice_clone_touch, 0xFFA6_09B0) {
        return;
    }
    if c.c() {
        return ice_clone_shatter(c);
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return clone_sleep(c, 0xFFA6_0990);
    }
    c.a[9] = c.movk(6);
    super::pstk_call(c, 0xFFA6_09E0, 0xFFA6_0C50);
}

/// The process stack reset, sound 4, a puff, 0Ch frames; the image
/// process killed, the clone deleted.
pub fn ice_clone_shatter(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_2200, 0xFFA6_0A80) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA6_0AB0) {
        return;
    }
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFA6_0AF0) {
        return;
    }
    c.a[0] = c.movi(0xC);
    c.call(super::process::process_sleep, 0xFFA6_0B40);
}

pub fn ice_clone_shatter_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x270, 1);
    if super::call_ptr(c, 0xFF96_9C10, 0xFFA6_0B90) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_6FF0, 0xFFA6_0BD0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);
}

/// A process-stack call: A9 shakes (3 frames 3 right, 3 back), each
/// frame checking a touch (shattering at once).
pub fn ice_clone_shake(c: &mut Ctx) {
    let a = c.a[8] + 0x90;
    c.a[0] = c.ld(a, 0);
    c.a[0] = c.inc(c.a[0], 3);
    c.st_(a, 0, c.a[0]);
    c.a[11] = c.movk(3);
    clone_sleep(c, 0xFFA6_0D00);
}

pub fn ice_clone_shake_b(c: &mut Ctx) {
    if c.call(ice_clone_touch, 0xFFA6_0D20) {
        return;
    }
    if c.c() {
        return ice_clone_shatter(c);
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return clone_sleep(c, 0xFFA6_0D00);
    }
    let a = c.a[8] + 0x90;
    c.a[0] = c.ld(a, 0);
    c.a[0] = c.dec(c.a[0], 3);
    c.st_(a, 0, c.a[0]);
    c.a[11] = c.movk(3);
    clone_sleep(c, 0xFFA6_0DF0);
}

pub fn ice_clone_shake_c(c: &mut Ctx) {
    if c.call(ice_clone_touch, 0xFFA6_0E10) {
        return;
    }
    if c.c() {
        return ice_clone_shatter(c);
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return clone_sleep(c, 0xFFA6_0DF0);
    }
    c.a[9] = c.a[9].wrapping_sub(1);
    if c.a[9] != 0 {
        return ice_clone_shake(c);
    }
    super::pstk_ret(c, 0xFFA6_0E60);
}

/// The box shrunk by 3/8ths each way overlaps the opponent's box
/// (who isn't blocking or in Jade's glow): the opponent's process to
/// FFAED6B0 (frozen), C set.
pub fn ice_clone_touch(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_10B0, 0xFFA6_0EA0) {
        return;
    }
    if c.c() {
        return c.setc(false);
    }
    if super::call_ptr(c, 0xFFAB_5040, 0xFFA6_0EE0) {
        return;
    }
    if c.c() {
        return c.setc(false);
    }
    c.push(c.a[8]);
    if box4(c, [0xFFA6_0F30, 0xFFA6_0F60, 0xFFA6_0F90, 0xFFA6_0FC0]) {
        return;
    }
    let shrink = |c: &mut Ctx, lo: usize, hi: usize| {
        c.a[4] = c.mov(c.a[lo]);
        c.a[4] = c.sub(c.a[4], c.a[hi]);
        c.a[4] = c.abs(c.a[4]);
        c.a[7] = c.mov(c.a[4]);
        c.a[7] = c.srl(c.a[7], 3);
        c.a[4] = c.srl(c.a[4], 2);
        c.a[4] = c.add(c.a[4], c.a[7]);
        c.a[lo] = c.add(c.a[lo], c.a[4]);
        c.a[hi] = c.sub(c.a[hi], c.a[4]);
    };
    shrink(c, 2, 3);
    shrink(c, 0, 1);
    c.mmtm_sp(&[0, 1, 2, 3]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if box4(c, [0xFFA6_1150, 0xFFA6_1180, 0xFFA6_11B0, 0xFFA6_11E0]) {
        return;
    }
    c.mmfm_sp(&[4, 5, 6, 7]);
    c.a[8] = c.pop();
    use crate::ctx::Cc;
    c.cmp(c.a[1], c.a[4]);
    if c.cc(Cc::Lt) {
        return c.setc(false);
    }
    c.cmp(c.a[0], c.a[5]);
    if c.cc(Cc::Gt) {
        return c.setc(false);
    }
    c.cmp(c.a[3], c.a[6]);
    if c.cc(Cc::Lt) {
        return c.setc(false);
    }
    c.cmp(c.a[2], c.a[7]);
    if c.cc(Cc::Gt) {
        return c.setc(false);
    }
    if super::call_ptr(c, 0xFF82_67E0, 0xFFA6_12D0) {
        return;
    }
    c.a[7] = c.movi(0xFFAE_D6B0);
    if super::call_ptr(c, 0xFF9B_8D60, 0xFFA6_1330) {
        return;
    }
    c.setc(true);
}

/// obj_top_y, obj_bottom_y, obj_left_x, obj_right_x of A8. True: ended
/// in the ROM.
fn box4(c: &mut Ctx, r: [u32; 4]) -> bool {
    super::call_ptr(c, 0xFF9B_D210, r[0])
        || super::call_ptr(c, 0xFF9B_D380, r[1])
        || super::call_ptr(c, 0xFF9B_D500, r[2])
        || super::call_ptr(c, 0xFF9B_D670, r[3])
}

/// Smoke/Sektor teleport uppercut (action 208h): up (yvel 70000h,
/// gravity B000h) until off the floor... then over the opponent, drop
/// from the floor line (yvel -90000h), checking a hit while within 30h
/// of the ground; then jump down and land.
pub fn sektor_smoke_ff_lk(c: &mut Ctx) {
    c.a[1] = c.movi(0x208);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF9D_9240, 0xFFA5_A820) {
        return;
    }
    c.a[0] = c.movk(7);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_A850) {
        return;
    }
    c.a[9] = c.movi(0xD);
    if super::call_ptr(c, 0xFFA6_1370, 0xFFA5_A890)
        || super::call_ptr(c, 0xFF9B_A150, 0xFFA5_A8C0)
        || super::call_ptr(c, 0xFF9B_A590, 0xFFA5_A8F0)
    {
        return;
    }
    c.a[0] = c.movi(0x7_0000);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[0]);
    c.a[0] = c.movi(0xB000);
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[0]);
    ssf_sleep(c, 0xFFA5_A9E0);
}

fn ssf_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn sektor_smoke_ff_lk_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_4840, 0xFFA5_AA10) {
        return;
    }
    c.cmp(c.a[0], 0);
    if c.cc(Cc::Gt) {
        return ssf_sleep(c, 0xFFA5_A9E0);
    }
    if super::call_ptr(c, 0xFF9B_86B0, 0xFFA5_AA70) {
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[1] + 0x40, 1);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[1] = c.sra(c.a[1], 0x10);
    c.a[0] = c.movi(0xFFFF_FFF0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFA5_AB40) || super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_AB70) {
        return;
    }
    c.a[1] = c.ld(super::sym::FLOOR_Y, 0);
    let a = c.a[8] + 0xB0;
    c.st_(a, 0, c.a[1]);
    c.a[0] = c.movi(0xFFF7_0000);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[0]);
    c.a[0] = c.movi(0xFFFF_A000);
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[0]);
    c.a[9] = c.movk(3);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_AC80) {
        return;
    }
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFA5_ACC0) {
        return;
    }
    c.a[0] = c.clr();
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    ssf_sleep(c, 0xFFA5_AD40);
}

pub fn sektor_smoke_ff_lk_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_AD70) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(c.a[13] + 0x200, 0);
    c.a[2] = c.mov(c.a[0]);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.cmp(c.a[2], 0x30);
    if !c.cc(Cc::Hi) {
        if super::call_ptr(c, 0xFFA5_B050, 0xFFA5_AE20) {
            return;
        }
    }
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Gt) {
        return ssf_sleep(c, 0xFFA5_AD40);
    }
    c.a[0] = c.movi(0xF000);
    c.a[1] = c.ld(c.a[13] + 0x250, 0);
    if !c.z() {
        c.a[0] = c.movi(0xB000);
    }
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[0]);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xD);
    c.a[2] = c.mov(c.a[1]);
    c.a[3] = c.ld(c.a[13] + 0x1D0, 0);
    c.a[6] = c.movi(0xFFA5_B020);
    super::pstk_call(c, 0xFFA5_AF80, 0xFF9B_41F0);
}

pub fn sektor_smoke_ff_lk_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);
}

/// Sindel's flight (action 203h): rise to C0h above the floor, then
/// float under stick control (left/right accelerate by 8000h up to 8,
/// up/down change the gravity, yvel kept within 3); BL lands her
/// (sindel_bbf_fly). sindel_bbf_hold is the per-frame wait: called
/// with CALLR, it moves the return address to the process stack.
pub fn sindel_bbf_hk(c: &mut Ctx) {
    c.a[1] = c.movi(0x203);
    if c.call(super::moves::move_begin_action_jmp2, 0xFFA5_C2D0) {
        return;
    }
    c.a[9] = c.movk(2);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_C300) || super::call_ptr(c, 0xFF9B_07D0, 0xFFA5_C330) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(sindel_bbf_anim, 0xFFA5_C360) {
        return;
    }
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_C390) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_A000);
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[0]);
    c.a[10] = c.movi(0x6_0000);
    c.a[11] = c.movi(0xD0);
    c.call(sindel_bbf_hold, 0xFFA5_C440);
}

pub fn sindel_bbf_hk_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_4840, 0xFFA5_C470) {
        return;
    }
    c.cmp(c.a[0], 0xC0);
    if c.cc(Cc::Lt) {
        c.call(sindel_bbf_hold, 0xFFA5_C440);
        return;
    }
    if super::call_ptr(c, 0xFF9A_ECE0, 0xFFA5_C4D0) {
        return;
    }
    c.a[1] = c.movi(0x203);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    c.a[0] = c.clr();
    if c.call(sindel_bbf_anim, 0xFFA5_C540) || super::call_ptr(c, 0xFF9B_9FC0, 0xFFA5_C570) {
        return;
    }
    c.a[0] = c.movi(0x5000);
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[0]);
    super::pstk_call(c, 0xFFA5_C5B0, 0xFFA5_CC70);
}

pub fn sindel_bbf_hk_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_4840, 0xFFA5_C650) {
        return;
    }
    c.a[5] = c.mov(c.a[0]);
    if super::call_ptr(c, 0xFF82_6DB0, 0xFFA5_C690) {
        return;
    }
    if c.c() {
        c.a[11] = c.movi(0x8000);
        if c.call(sindel_bbf_accel, 0xFFA5_C6F0) || c.call(sindel_bbf_fast, 0xFFA5_C710) {
            return;
        }
        return sindel_steer_y(c);
    }
    if super::call_ptr(c, 0xFF82_6C90, 0xFFA5_C750) {
        return;
    }
    if c.c() {
        c.a[11] = c.movi(0xFFFF_8000);
        if c.call(sindel_bbf_accel, 0xFFA5_C7A0) || c.call(sindel_bbf_fast, 0xFFA5_C7C0) {
            return;
        }
        return sindel_steer_y(c);
    }
    // neither: slow down by 1/16 (all of it when that is 0 or -1)
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    if !c.z() {
        c.a[1] = c.mov(c.a[0]);
        c.a[1] = c.sra(c.a[1], 4);
        let all = if c.z() {
            true
        } else {
            c.cmp(c.a[1], 0xFFFF_FFFF);
            c.z()
        };
        if all {
            c.a[1] = c.mov(c.a[0]);
        }
        c.a[0] = c.sub(c.a[0], c.a[1]);
        if super::call_ptr(c, 0xFF82_2BA0, 0xFFA5_C8B0) {
            return;
        }
    }
    c.a[2] = c.ld(c.a[13] + 0x270, 0);
    if c.z() {
        return sindel_steer_y(c);
    }
    c.cmp(c.a[2], 3);
    if c.z() {
        return sindel_steer_y(c);
    }
    c.a[0] = c.movk(3);
    c.cmp(c.a[2], 1);
    if !c.z() {
        c.a[0] = c.movk(4);
        c.cmp(c.a[2], 2);
        if !c.z() {
            return sindel_steer_y(c);
        }
    }
    if c.call(sindel_bbf_anim, 0xFFA5_C9B0) {
        return;
    }
    sindel_steer_y(c)
}

/// FFA5C9B0: gravity from the stick and the height (A5), yvel clamped.
fn sindel_steer_y(c: &mut Ctx) {
    c.a[6] = c.movi(0x4000);
    if super::call_ptr(c, 0xFF82_6C60, 0xFFA5_CA00) {
        return;
    }
    if c.c() {
        c.a[6] = c.movi(0xFFFF_4000);
        c.cmp(c.a[5], 0xE0);
        if !c.c() {
            c.a[6] = c.movi(0x2000);
        }
    } else {
        c.cmp(c.a[5], 0xD5);
        if !c.cc(Cc::Hi) {
            c.a[6] = c.movi(0xFFFF_D000);
        } else {
            c.cmp(c.a[5], 0xD8);
            if c.c() {
                c.call(sindel_bbf_hold, 0xFFA5_CC60);
                return;
            }
            c.a[6] = c.movi(0x3000);
        }
    }
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[6]);
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[1] = c.movi(0x3_0000);
    c.cmp(c.a[0], c.a[1]);
    let mut clamp = c.cc(Cc::Gt);
    if !clamp {
        c.a[1] = c.neg(c.a[1]);
        c.cmp(c.a[0], c.a[1]);
        clamp = c.cc(Cc::Lt);
    }
    if clamp {
        let a = c.a[8] + 0x60;
        c.st_(a, 1, c.a[1]);
    }
    c.call(sindel_bbf_hold, 0xFFA5_CC60);
}

pub fn sindel_bbf_hk_d(c: &mut Ctx) {
    sindel_bbf_hk_c(c)
}

/// Descend: wait while rising or above E0h, then gravity -6000h until
/// |yvel| <= 10000h; back to the caller on the process stack.
pub fn sindel_fly_descend(c: &mut Ctx) {
    c.call(sindel_bbf_hold, 0xFFA5_CC90);
}

pub fn sindel_fly_descend_b(c: &mut Ctx) {
    c.a[5] = c.ld(c.a[8] + 0x60, 1);
    if c.cc(Cc::Mi) {
        return sindel_fly_descend(c);
    }
    if super::call_ptr(c, 0xFF9B_4840, 0xFFA5_CCF0) {
        return;
    }
    c.cmp(c.a[0], 0xE0);
    if c.cc(Cc::Hi) {
        return sindel_fly_descend(c);
    }
    c.a[6] = c.movi(0xFFFF_A000);
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[6]);
    c.call(sindel_bbf_hold, 0xFFA5_CD80);
}

pub fn sindel_fly_descend_c(c: &mut Ctx) {
    c.a[5] = c.ld(c.a[8] + 0x60, 1);
    c.a[5] = c.abs(c.a[5]);
    c.cmp(c.a[5], 0x1_0000);
    if c.cc(Cc::Hi) {
        c.call(sindel_bbf_hold, 0xFFA5_CD80);
        return;
    }
    super::pstk_ret(c, 0xFFA5_CE10);
}

/// Moving fast (|xvel| >= 60000h) and not in pose 1/2: pose 1 when the
/// opponent is on the side she is accelerating to, else 2.
pub fn sindel_bbf_fast(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0x6_0000);
    if c.c() {
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x270, 0);
    c.cmp(c.a[1], 1);
    if c.z() {
        return;
    }
    c.cmp(c.a[1], 2);
    if c.z() {
        return;
    }
    c.a[0] = c.movk(1);
    c.a[6] = c.movi(0xFF9B_40D0);
    c.mov(c.a[11]);
    if !c.cc(Cc::Mi) {
        c.a[6] = c.movi(0xFF9B_4120);
    }
    if super::call_ptr(c, c.a[6], 0xFFA5_CFB0) {
        return;
    }
    if !c.c() {
        c.a[0] = c.movk(2);
    }
    c.push(c.a[0]);
    if super::call_ptr(c, 0xFF9B_3FB0, 0xFFA5_D010) {
        return;
    }
    c.a[0] = c.pop();
    c.call(sindel_bbf_anim, 0xFFA5_D050);
}

/// xvel + A11 within -8..8 (80000h), as the wanted xvel.
pub fn sindel_bbf_accel(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[1] = c.ld(c.a[8] + 0x40, 1);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.a[2] = c.movi(0xFFF8_0000);
    c.cmp(c.a[1], c.a[2]);
    if !c.cc(Cc::Gt) {
        c.a[1] = c.mov(c.a[2]);
    } else {
        c.cmp(c.a[1], 0x8_0000);
        if !c.cc(Cc::Lt) {
            c.a[1] = c.movi(0x8_0000);
        }
    }
    c.a[0] = c.mov(c.a[1]);
    super::call_ptr(c, 0xFF82_2BA0, 0xFFA5_D1C0);
}

pub fn sindel_bbf_hold(c: &mut Ctx) {
    c.a[0] = c.pop();
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[0]);
    c.wl(a, v);
    c.a[0] = c.movk(2);
    c.st_(super::sym::PUSH_OFF_TIMER, 0, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFA5_D290);
}

pub fn sindel_bbf_hold_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFA5_D2C0) {
        return;
    }
    let a12 = c.a[12];
    c.a[7] = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    if super::call_ptr(c, 0xFF82_3120, 0xFFA5_D310) {
        return;
    }
    if c.c() {
        return sindel_bbf_fly(c);
    }
    super::jump_ptr(c, c.a[7]);
}

/// Ermac's slam (move 11Dh): anim, sound Fh, shake; 10h frames checking
/// a hit (1Ah, not on bosses); a hit (B2 clear) holds 8 frames, a miss
/// is action 62Ah for 30h; then the recover anim.
pub fn ermac_bdb_hk(c: &mut Ctx) {
    c.a[1] = c.movi(0x11D);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAB_FCA0) {
        return;
    }
    c.a[9] = c.movi(0x2_000C);
    super::pstk_call(c, 0xFFAB_FCD0, 0xFF9B_B1A0);
}

pub fn ermac_bdb_hk_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xF);
    if super::call_ptr(c, 0xFFB5_A5F0, 0xFFAB_FD90) {
        return;
    }
    c.a[11] = c.movi(0x3_0008);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAB_FDF0) {
        return;
    }
    c.a[10] = c.movi(0x10);
    ebdb_sleep(c);
}

fn ebdb_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAB_FE60);
}

pub fn ermac_bdb_hk_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_91E0, 0xFFAB_FE90) {
        return;
    }
    if !c.c() {
        c.a[0] = c.movi(0x1A);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFAB_FEF0) {
            return;
        }
        if c.c() {
            c.a[0] = c.movi(0x0106_2D50);
            if super::call_ptr(c, 0xFF9B_84A0, 0xFFAC_0010) {
                return;
            }
            c.mov(c.b[2]);
            if c.z() {
                c.a[0] = c.movi(8);
                c.call(process_sleep, 0xFFAC_0080);
                return;
            }
            return ebdb_miss(c);
        }
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return ebdb_sleep(c);
    }
    ebdb_miss(c)
}

/// FFABFF10
fn ebdb_miss(c: &mut Ctx) {
    c.a[0] = c.movi(0x62A);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x30);
    c.call(process_sleep, 0xFFAB_FFA0);
}

pub fn ermac_bdb_hk_d(c: &mut Ctx) {
    ermac_bdb_hk_e(c)
}

pub fn ermac_bdb_hk_e(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.a[9] = c.movi(0xC);
    super::jump_ptr(c, 0xFF9B_B6A0);
}

/// Ermac's teleport: in the air a puff (spawn_misc 1Eh) first; no
/// shadow; then Scorpion's teleport.
pub fn ermac_db_hp(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1510, 0xFFA5_1C80) {
        return;
    }
    if !c.c() {
        c.a[0] = c.movi(0x1E);
        if super::call_ptr(c, 0xFFB3_B6C0, 0xFFA5_1CE0) {
            return;
        }
    }
    if super::call_ptr(c, 0xFF9B_0550, 0xFFA5_1D10) {
        return;
    }
    scorpion_db_hp(c)
}

/// Human Smoke's spear: spear_throw with the smoke spear process.
pub fn smoke_bb_lp(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA9_ED50);
    super::jump_ptr(c, 0xFFA9_E860);
}

pub fn spear_proc_smoke(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_FFB8);
    c.a[1] = c.movi(0x15);
    super::jump_ptr(c, 0xFFA9_EDC0);
}

/// Robot dizzy: the sparks process (spawn_misc 7) told whose they are.
pub fn robot_dizzy_sparks(c: &mut Ctx) {
    c.a[0] = c.movk(7);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFB5_E0C0) {
        return;
    }
    let a = c.a[0] + 0x230;
    c.st_(a, 1, c.a[13]);
}

/// Sheeva's jump stomp in the air: push-off, attack 12h (13h on a boss);
/// a hit drops the callback's and fighter_jump's returns and lands her
/// at once (air_cb_sheeva_land).
pub fn air_cb_sheeva_du(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5570, 0xFFA5_6460) {
        return;
    }
    c.a[0] = c.movi(0x12);
    if super::call_ptr(c, 0xFFB2_91E0, 0xFFA5_6500) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(0x13);
    }
    if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_6560) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[0] = c.pop();
    c.a[0] = c.pop();
    if super::call_ptr(c, 0xFF9B_2200, 0xFFA5_65F0) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xD);
    c.a[2] = c.mov(c.a[1]);
    c.a[3] = c.mov(c.a[1]);
    c.a[6] = c.movi(0xFFA5_6690);
    // the callers' returns are gone: into fighter_jump by address
    c.a[7] = c.add(0xFFA5_5940, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    c.jump = Some(0xFF9B_41F0);
}

/// Sheeva's ground stomp (move 118h): hop (yvel -A, gravity C000h),
/// land shaking; a grounded non-boss opponent takes 19h and quakes
/// (react_quake); recover after 10h (hit) or 1Ch.
pub fn sheeva_stomp(c: &mut Ctx) {
    c.a[1] = c.movi(0x118);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_5050) {
        return;
    }
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_5080) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0xC000);
    c.a[3] = c.movk(2);
    super::pstk_call(c, 0xFFA5_5100, 0xFF9B_41E0);
}

pub fn sheeva_stomp_b(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_51A0) {
        return;
    }
    c.a[11] = c.movi(0x8_0008);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFA5_5200) {
        return;
    }
    c.a[11] = c.clr();
    if super::call_ptr(c, 0xFF9B_1400, 0xFFA5_5240) {
        return;
    }
    if !c.c() {
        if super::call_ptr(c, 0xFFB2_91E0, 0xFFA5_5280) {
            return;
        }
        if !c.c() {
            c.a[0] = c.movi(0x19);
            if super::call_ptr(c, 0xFF9B_2AA0, 0xFFA5_52E0) {
                return;
            }
            c.a[7] = c.movi(0xFFAE_CE30);
            if super::call_ptr(c, 0xFF9B_8B20, 0xFFA5_5340) {
                return;
            }
            c.a[11] = c.movk(1);
        }
    }
    c.a[0] = c.movi(0x621);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_53C0) || super::call_ptr(c, 0xFF9B_9FC0, 0xFFA5_53F0) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFA5_5400, 0xFF9B_B540);
}

pub fn sheeva_stomp_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x1C);
    c.mov(c.a[11]);
    if !c.z() {
        c.a[0] = c.movi(0x10);
    }
    c.call(process_sleep, 0xFFA5_5500);
}

pub fn sheeva_stomp_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_A590, 0xFFA5_5530) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFA5_5580);
}

pub fn sheeva_stomp_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA6_13D0);
}

/// Nightwolf's reflector (move 402h): two plays of the shield anim,
/// then action 60Eh, the shield deleted, the end of the anim.
pub fn nightwolf_bbb_hk(c: &mut Ctx) {
    c.a[1] = c.movi(0x402);
    if super::call_ptr(c, 0xFFAC_9F40, 0xFFAC_9A10) {
        return;
    }
    c.a[0] = c.movk(7);
    if super::call_ptr(c, 0xFFAC_9E70, 0xFFAC_9A40) {
        return;
    }
    c.a[9] = c.movk(3);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFAC_9A80) {
        return;
    }
    c.a[0] = c.movk(5);
    super::pstk_call(c, 0xFFAC_9A90, 0xFF9B_B540);
}

pub fn nightwolf_bbb_hk_b(c: &mut Ctx) {
    c.a[0] = c.movk(5);
    super::pstk_call(c, 0xFFAC_9B10, 0xFF9B_B540);
}

pub fn nightwolf_bbb_hk_c(c: &mut Ctx) {
    c.a[1] = c.movi(0x60E);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF9B_5FB0, 0xFFAC_9BF0) {
        return;
    }
    c.a[9] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_9F50, 0xFFAC_9C30) || super::call_ptr(c, 0xFF9B_9FC0, 0xFFAC_9C60) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAC_9C70, 0xFF9B_B540);
}

pub fn nightwolf_bbb_hk_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_9EE0);
}

/// Makes the opponent run reaction A10 (reaction_dispatch).
pub fn force_reaction(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    let a = c.a[0] + 0x80;
    c.st_(a, 1, c.a[10]);
    c.a[7] = c.movi(0xFFAD_5BA0);
    super::jump_ptr(c, 0xFF9B_8B20);
}
