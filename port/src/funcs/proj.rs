//! Projectiles: the shared flight driver (projectile_fly_with) and the
//! per-character projectiles that use it.

use crate::ctx::Ctx;
use crate::Func;

use super::anim::anim_tick;
use super::misc::obj_offscreen;
use super::process::process_sleep;
use super::spear::projectile_end;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFAB_4A30, projectile_fly_with),
    f!(0xFFAB_4AD0, proj_fly_frame),
    f!(0xFFAB_4B40, proj_fly_check),
    f!(0xFFAB_4DD0, proj_flip_keep),
    f!(0xFFAB_5290, obj_front_x),
    f!(0xFFAB_5340, obj_left_x_a3),
    f!(0xFFAA_8220, move_begin_action_flip),
    f!(0xFFAA_2340, jade_bbf_lp),
    f!(0xFFAA_2360, jade_bf_lk),
    f!(0xFFAA_2390, jade_bf_hp),
    f!(0xFFAA_23D0, jade_bf_lp),
    f!(0xFFAA_25C0, jade_bf_lp_slept),
    f!(0xFFAA_2640, jade_bf_lp_thrown),
    f!(0xFFAA_27F0, jade_bf_lp_wait),
    f!(0xFFAA_2870, jade_bf_lp_done),
    f!(0xFFAA_28A0, jade_bf_lp_proj),
    f!(0xFFAA_2A20, jade_proj_flown),
    f!(0xFFAA_2B20, jade_proj_out_frame),
    f!(0xFFAA_2CD0, jade_proj_back_frame),
    f!(0xFFAA_2D20, proj_cb_jade_bf_lp),
    f!(0xFFAA_2F00, jade_boomerang_trail),
    f!(0xFFAA_3000, jade_boomerang_ghost),
    f!(0xFFAA_31E0, jade_boomerang_ghost_done),
    f!(0xFFAA_6FF0, stryker_db_lp),
    f!(0xFFAA_7060, stryker_db_hp),
    f!(0xFFAA_7190, stryker_grenade_wound),
    f!(0xFFAA_7440, stryker_grenade_thrown),
    f!(0xFFAA_7490, stryker_grenade_done),
    f!(0xFFAA_74E0, stryker_db_hp_proj),
    f!(0xFFAA_76E0, stryker_grenade_hit),
    f!(0xFFAA_77E0, proj_dir_flip),
    f!(0xFFAA_3240, kitana_ff_hplp),
    f!(0xFFAA_3410, kitana_fan_thrown),
    f!(0xFFAA_35B0, kitana_fan_played),
    f!(0xFFAA_3640, kitana_fan_wait),
    f!(0xFFAA_36C0, kitana_fan_done),
    f!(0xFFAA_3810, kitana_air_fan_thrown),
    f!(0xFFAA_39B0, kitana_air_fan_done),
    f!(0xFFAB_8500, air_move_drop),
    f!(0xFFAB_8600, air_move_land),
    f!(0xFFAA_81E0, move_begin_air_flip),
    f!(0xFFAA_39E0, kitana_fan_proj),
    f!(0xFFAA_3B90, kitana_fan_flown),
    f!(0xFFAA_3E50, kitana_fan_lift_frame),
    f!(0xFFAA_40D0, kitana_fan_out_frame),
    f!(0xFFAB_5BD0, proc_id_side),
    f!(0xFFAA_1C40, reptile_ff_hplp),
    f!(0xFFAA_1D30, reptile_bb_hplp),
    f!(0xFFAA_1EB0, reptile_ball_thrown),
    f!(0xFFAA_1F70, reptile_ball_wait),
    f!(0xFFAA_1FF0, reptile_ball_done),
    f!(0xFFAA_2020, reptile_bb_hplp_proj),
    f!(0xFFAA_2180, reptile_ball_hit),
    f!(0xFFAA_22B0, reptile_ball_end),
    f!(0xFFAA_22D0, proj_cb_reptile_bb),
    f!(0xFFAB_4A20, projectile_fly),
    f!(0xFFAA_1360, reptile_ff_hp),
    f!(0xFFAA_1480, reptile_ff_hp_thrown),
    f!(0xFFAA_1560, reptile_ff_hp_slept),
    f!(0xFFAA_15E0, reptile_ff_hp_done),
    f!(0xFFAA_1610, reptile_ff_hp_proj),
    f!(0xFFAA_16E0, reptile_ff_hp_proj_2),
    f!(0xFFAA_1760, reptile_ff_hp_proj_fly),
    f!(0xFFAA_1860, reptile_ff_hp_proj_hit),
    f!(0xFFAA_1AE0, reptile_ff_hp_proj_done),
    f!(0xFFAA_1B00, reptile_ff_hp_step),
    f!(0xFFAA_1BC0, reptile_ff_hp_step_slept),
    f!(0xFFAB_5D70, attack_obj_3f),
    f!(0xFFAA_9170, liukang_bike_hit),
    f!(0xFFAA_8DB0, liukang_ff_hplk_proj),
    f!(0xFFAA_8EA0, liukang_ff_hplk_proj_hit),
    f!(0xFFAA_4BC0, kabal_bbb_rn),
    f!(0xFFAA_4CE0, kabal_bbb_rn_2),
    f!(0xFFAA_4D30, kabal_bbb_rn_3),
    f!(0xFFAA_4EF0, kabal_bbb_rn_4),
    f!(0xFFAA_C680, kunglao_bf_lp),
    f!(0xFFAA_C7A0, kunglao_bf_lp_2),
    f!(0xFFAA_C870, kunglao_bf_lp_3),
    f!(0xFFA9_D2B0, csubzero_db_lk),
    f!(0xFFA9_D3F0, csubzero_db_lk_2),
    f!(0xFFAB_2CC0, jax_bf_hplplk),
    f!(0xFFAB_2D80, jax_bf_hplplk_2),
    f!(0xFFAB_2920, jax_ffbb_hplplk),
    f!(0xFFAB_29E0, jax_ffbb_hplplk_2),
    f!(0xFFAB_2A60, jax_ffbb_hplplk_3),
    f!(0xFFAB_2BF0, jax_ffbb_hplplk_4),
    f!(0xFFAA_A400, shang_eruption_next),
    f!(0xFFAA_A4F0, shang_eruption_next_slept),
    f!(0xFFAA_A1B0, shang_eruption_three),
    f!(0xFFAA_A2F0, shang_eruption_three_2),
    f!(0xFFAA_A360, shang_eruption_three_3),
    f!(0xFFAA_A3D0, shang_eruption_three_done),
    f!(0xFFAA_AC10, shang_eruption_burst),
    f!(0xFFAA_AD50, shang_eruption_burst_done),
    f!(0xFFAA_9E70, shang_fbb_lk),
    f!(0xFFAA_9F60, shang_fbb_lk_2),
    f!(0xFFAA_A0B0, shang_fbb_lk_3),
    f!(0xFFAA_A100, shang_fbb_lk_4),
    f!(0xFFAB_5F70, projectile_hit_box),
    f!(0xFFB4_DAB0, proj_flip_spark),
    f!(0xFFB4_DD40, proj_flip_spark_b),
    f!(0xFFAA_9290, shang_bb_hp),
    f!(0xFFAA_9310, shang_bbff_hp),
    f!(0xFFAA_9340, shang_fire_n),
    f!(0xFFAA_93F0, shang_fire_n_b),
    f!(0xFFAA_9460, shang_fire_n_c),
    f!(0xFFAA_94F0, shang_fire_n_d),
    f!(0xFFAA_9560, shang_fire_n_e),
    f!(0xFFAA_95F0, shang_fire_n_f),
    f!(0xFFAA_9640, shang_fire_end),
    f!(0xFFAA_96B0, shang_fire_end_b),
    f!(0xFFAA_97A0, shang_fire_end_c),
    f!(0xFFAA_9840, shang_fire_end_d),
    f!(0xFFAA_9870, shang_bbff_fire),
    f!(0xFFAA_9980, shang_bbff_fire_b),
    f!(0xFFAA_9A60, shang_bbff_proj),
    f!(0xFFAA_9D60, shang_bbff_proj_b),
    f!(0xFFAA_6350, subzero_iceball),
    f!(0xFFAA_6470, subzero_iceball_b),
    f!(0xFFAA_6500, subzero_iceball_c),
    f!(0xFFAA_6580, subzero_iceball_d),
    f!(0xFFAA_6600, subzero_iceball_e),
    f!(0xFFAA_6680, subzero_iceball_f),
    f!(0xFFAA_6700, subzero_iceball_g),
    f!(0xFFAA_6780, subzero_iceball_h),
    f!(0xFFAA_67D0, subzero_iceball_wait),
    f!(0xFFAA_6820, subzero_iceball_wait_b),
    f!(0xFFAA_6970, subzero_iceball_fly),
    f!(0xFFAA_6AE0, subzero_iceball_fly_b),
    f!(0xFFAA_6BB0, subzero_iceball_launch),
    f!(0xFFAB_0810, missile_trail),
    f!(0xFFAB_3720, proj_cb_misc_0f),
    f!(0xFFAB_3140, jax_backbreaker_hit),
    f!(0xFFAB_3290, jax_backbreaker_hit_b),
    f!(0xFFAB_33E0, jax_backbreaker_hit_c),
    f!(0xFFAB_3700, jax_backbreaker_hit_d),
    f!(0xFFAB_2E30, jax_bf_hplplk_hit),
    f!(0xFFAB_2ED0, jax_bf_hplplk_hit_b),
    f!(0xFFAB_2F80, jax_bf_hplplk_hit_c),
    f!(0xFFAB_30E0, jax_bf_hplplk_hit_d),
    f!(0xFFAA_85C0, liukang_ff_hplk),
    f!(0xFFAA_8720, liukang_bike_ride),
    f!(0xFFAA_88B0, liukang_bike_ride_b),
    f!(0xFFAA_8930, liukang_bike_ride_c),
    f!(0xFFAA_89B0, liukang_bike_ride_d),
    f!(0xFFAA_8A00, liukang_bike_end),
    f!(0xFFAA_8AF0, liukang_bike_end_b),
    f!(0xFFAA_8BE0, liukang_bike_end_c),
    f!(0xFFAA_8F40, liukang_bike_step),
    f!(0xFFAA_9000, liukang_bike_step_b),
    f!(0xFFB4_E9B0, missile_puff_2),
    f!(0xFFAA_F5F0, sektor_ff_lp),
    f!(0xFFAA_F670, sektor_missile_fire),
    f!(0xFFAA_F6F0, sektor_missile_fire_b),
    f!(0xFFAA_F880, sektor_missile_fire_c),
    f!(0xFFAB_1790, sektor_ff_lp_anim),
    f!(0xFFAB_2070, subzero_df_hp),
    f!(0xFFAB_2080, subzero_drop_throw),
    f!(0xFFAB_21A0, subzero_drop_throw_b),
    f!(0xFFAB_2220, subzero_drop_throw_c),
    f!(0xFFAB_22F0, subzero_drop_throw_d),
    f!(0xFFAB_23B0, subzero_drop_throw_e),
    f!(0xFFAB_23D0, subzero_df_hp_drop),
    f!(0xFFAB_2560, subzero_df_hp_drop_b),
    f!(0xFFAB_26E0, subzero_df_hp_drop_c),
    f!(0xFFAB_2900, subzero_df_hp_drop_d),
    f!(0xFFAB_3E60, kano_db_hplk),
    f!(0xFFAB_3F80, kano_db_hplk_b),
    f!(0xFFAB_4020, kano_db_hplk_c),
    f!(0xFFAB_40F0, kano_db_hplk_d),
    f!(0xFFAB_41A0, kano_db_hplk_proj),
    f!(0xFFAB_43E0, kano_db_hplk_proj_b),
    f!(0xFFAB_45D0, kano_db_hplk_proj_c),
    f!(0xFFAA_92D0, shang_bbf_hp),
    f!(0xFFAA_8450, liukang_ff_lplk),
    f!(0xFFAA_85B0, liukang_ff_lplk_b),
    f!(0xFFAA_F520, sektor_fdb_hp),
    f!(0xFFAB_0A30, missile_cb_none),
    f!(0xFFAC_9280, sindel_fff_hp_proj),
    f!(0xFFAC_94A0, sindel_fff_hp_proj_b),
    f!(0xFFB4_D950, sindel_fff_hp_fx),
    f!(0xFFB4_DA30, sindel_fff_hp_fx_b),
    f!(0xFFAA_5380, kabal_spin_hit),
    f!(0xFFAA_56D0, kabal_spin_hit_b),
    f!(0xFFAA_57F0, kabal_spin_hit_c),
    f!(0xFFB4_DD70, proj_hit_spark),
    f!(0xFFB4_DF60, proj_hit_spark_b),
    f!(0xFFAB_0BE0, proj_trail_delete),
    f!(0xFFAA_5890, sindel_ff_lp),
    f!(0xFFAA_5A60, sindel_ff_lp_b),
    f!(0xFFAA_5C50, sindel_ff_lp_c),
    f!(0xFFAB_1300, missile_face),
    f!(0xFFAB_0610, missile_marker),
    f!(0xFFAB_0050, homing_steer),
    f!(0xFFAB_04D0, homing_steer_b),
    f!(0xFFAA_7920, sheeva_df_hp),
    f!(0xFFAA_7A70, sheeva_df_hp_b),
    f!(0xFFAA_7B70, sheeva_df_hp_proj),
    f!(0xFFAA_7E40, sheeva_df_hp_proj_b),
    f!(0xFFAA_7E60, proj_cb_sheeva_df_hp),
    f!(0xFFAA_7F50, sheeva_df_hp_trail),
    f!(0xFFAA_80D0, sheeva_df_hp_trail_b),
    f!(0xFFAA_8180, sheeva_df_hp_trail_c),
    f!(0xFFAA_C8B0, kunglao_hat_fly),
    f!(0xFFAA_CB00, kunglao_hat_fly_b),
    f!(0xFFAA_CD90, kunglao_hat_fly_c),
    f!(0xFFAA_D0A0, kunglao_hat_back),
    f!(0xFFAA_D120, kunglao_hat_back_b),
    f!(0xFFAA_D170, proj_cb_kunglao_hat),
    f!(0xFFAA_D2D0, kunglao_hat_trail),
    f!(0xFFAA_D480, kunglao_hat_trail_b),
    f!(0xFFAA_F8B0, sektor_missile_proc),
    f!(0xFFAA_FD10, sektor_missile_proc_b),
    f!(0xFFAB_0920, missile_rise),
    f!(0xFFAB_11C0, proj_cb_sektor_missile),
    f!(0xFFAA_EF70, cyrax_bomb_fly),
    f!(0xFFAA_F0E0, cyrax_bomb_fly_b),
    f!(0xFFAA_F320, cyrax_bomb_fly_c),
    f!(0xFFAA_F500, cyrax_bomb_fly_d),
    f!(0xFFAA_A530, shang_eruption_proj),
    f!(0xFFAA_A720, shang_eruption_proj_b),
    f!(0xFFAA_AA40, shang_eruption_proj_c),
    f!(0xFFA9_CB40, ermac_db_lp),
    f!(0xFFA9_CCE0, ermac_db_lp_b),
    f!(0xFFA9_CFB0, ermac_fireball_proc),
    f!(0xFFA9_D100, ermac_fireball_proc_b),
    f!(0xFFAB_37F0, sonya_df_lp),
    f!(0xFFAB_3940, sonya_df_lp_b),
    f!(0xFFAB_39E0, sonya_df_lp_proj),
    f!(0xFFAB_3BC0, sonya_df_lp_proj_b),
    f!(0xFFAB_3E40, sonya_df_lp_proj_c),
    f!(0xFFAB_0EE0, sektor_ff_lp_proj),
    f!(0xFFAB_11B0, sektor_ff_lp_proj_b),
    f!(0xFFAB_1920, nightwolf_db_lp),
    f!(0xFFAB_1AA0, nightwolf_db_lp_b),
    f!(0xFFAB_1C30, nightwolf_db_lp_c),
    f!(0xFFAB_1C70, nightwolf_db_lp_proj),
    f!(0xFFAB_1E20, nightwolf_db_lp_proj_b),
    f!(0xFFAB_1F90, nightwolf_db_lp_proj_c),
    f!(0xFFAA_EB00, cyrax_bb_lk),
    f!(0xFFAA_EBC0, cyrax_bb_lk_b),
    f!(0xFFAA_EE80, cyrax_bb_lk_c),
    f!(0xFFAA_EF00, cyrax_bb_lk_d),
    f!(0xFFA9_DBA0, csubzero_df_lp),
    f!(0xFFA9_DCD0, csubzero_df_lp_b),
    f!(0xFFAA_AD70, kabal_bb_hp),
    f!(0xFFAA_AF00, kabal_bb_hp_b),
    f!(0xFFAA_B090, kabal_bb_hp_c),
    f!(0xFFAA_B170, kabal_bb_hp_d),
    f!(0xFFAA_B290, kabal_bb_hp_e),
    f!(0xFFAA_B450, kabal_bb_hp_f),
    f!(0xFFAA_B4C0, kabal_bb_hp_proj),
    f!(0xFFAA_B600, kabal_bb_hp_proj_b),
    f!(0xFFAA_5CB0, sindel_fireball_proj),
    f!(0xFFAA_5E60, sindel_fireball_proj_b),
    f!(0xFFAA_6330, sindel_fireball_proj_c),
    f!(0xFFA9_D580, csubzero_db_lk_proc),
    f!(0xFFA9_D6C0, csubzero_db_lk_proc_b),
    f!(0xFFA9_D730, csubzero_db_lk_proc_c),
    f!(0xFFA9_DA30, csubzero_db_lk_proc_d),
    f!(0xFFA9_DB80, csubzero_db_lk_proc_e),
    f!(0xFFAA_4F30, kabal_bbb_rn_proj),
    f!(0xFFAA_5230, kabal_bbb_rn_proj_b),
    f!(0xFFAA_5250, kabal_bbb_rn_proj_c),
    f!(0xFFAA_52E0, kabal_bbb_rn_proj_d),
    f!(0xFFAA_5300, kabal_bbb_rn_proj_e),
];

/// A projectile process's flight (process-stack call): A6 = per-frame
/// callback (kept in +230h), A11 = its attack. Each frame: animate, the
/// callback, gone off the screen -> projectile_end; a hit (or a reflect
/// by a Jax/Kahn-like opponent, action 402h or opponent char 18h, turns it
/// around) -> back to the caller.
pub fn projectile_fly_with(c: &mut Ctx) {
    let (a, v) = (c.a[13] + 0x230, c.a[6]);
    c.st_(a, 1, v);
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::throw::attack_desc_save, 0xFFAB_4A80) {
        return;
    }
    proj_fly_sleep(c);
}

fn proj_fly_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAB_4AD0);
}

pub fn proj_fly_frame(c: &mut Ctx) {
    if c.call(anim_tick, 0xFFAB_4B00) {
        return;
    }
    c.a[6] = c.ld(c.a[13] + 0x230, 1);
    if !c.z() && super::call_ptr(c, c.a[6], 0xFFAB_4B40) {
        return;
    }
    proj_fly_check(c);
}

pub fn proj_fly_check(c: &mut Ctx) {
    if c.call(obj_offscreen, 0xFFAB_4B60) {
        return;
    }
    if !c.c() {
        return projectile_end(c);
    }
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[1] + 0x1F0, 0);
    c.cmp(c.a[1], 0x18);
    let mut test = c.z();
    if !test {
        if c.call(super::obj::opp_action, 0xFFAB_4C10) {
            return;
        }
        c.cmp(c.a[1], 0x402);
        test = c.z();
    }
    if test {
        c.a[0] = c.mov(c.a[11]);
        if c.call(super::hit::attack_test, 0xFFAB_4C80) {
            return;
        }
        if c.c() {
            if c.call(proj_flip_keep, 0xFFAB_4D40) {
                return;
            }
            c.a[1] = c.ld(c.a[13] + 0x1D0, 0);
            c.a[0] = c.ld(c.a[8] + 0x40, 1);
            c.a[0] = c.abs(c.a[0]);
            if c.call(super::objfx::set_xvel_forward, 0xFFAB_4DC0) {
                return;
            }
            return proj_fly_sleep(c);
        }
    }
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::throw::attack_desc_save, 0xFFAB_4CC0) {
        return;
    }
    if c.call(super::attack::projectile_hit, 0xFFAB_4CE0) {
        return;
    }
    if !c.c() {
        return proj_fly_sleep(c);
    }
    super::pstk_ret(c, 0xFFAB_4D10);
}

/// Reflected: the projectile now belongs to the opponent's side (opp
/// obj/proc from the old opponent's process), flipped in place.
pub fn proj_flip_keep(c: &mut Ctx) {
    c.a[6] = c.ld(c.a[13] + 0x170, 1);
    let v = c.rf(c.a[6] + 0x140, 32);
    let a = c.a[13] + 0x140;
    c.wf(a, 32, v);
    let v = c.rf(c.a[6] + 0x170, 32);
    let a = c.a[13] + 0x170;
    c.wf(a, 32, v);
    if c.call(obj_front_x, 0xFFAB_4E70) {
        return;
    }
    let v = c.a[3];
    c.push(v);
    if c.call(super::obj::obj_flip_x, 0xFFAB_4EB0) {
        return;
    }
    if c.call(obj_front_x, 0xFFAB_4ED0) {
        return;
    }
    c.mmfm_sp(&[4]);
    c.a[3] = c.sub(c.a[3], c.a[4]);
    c.a[3] = c.abs(c.a[3]);
    c.a[3] = c.neg(c.a[3]);
    let v = c.a[3];
    c.push(v);
    if c.call(super::hit::obj_right_x, 0xFFAB_4F60) {
        return;
    }
    if c.call(super::hit::obj_left_x, 0xFFAB_4F90) {
        return;
    }
    c.a[2] = c.sub(c.a[2], c.a[3]);
    c.a[2] = c.abs(c.a[2]);
    c.mmfm_sp(&[3]);
    c.a[3] = c.add(c.a[3], c.a[2]);
    c.a[0] = c.mov(c.a[3]);
    c.a[1] = c.clr();
    c.call(super::obj::obj_nudge, 0xFFAB_5030);
}

/// A3 = the x of A8's front (right edge, or left if flipped).
pub fn obj_front_x(c: &mut Ctx) {
    c.a[14] = c.movi(0xFF9B_D670);
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    if !c.btst(c.a[4], 4) {
        return super::hit::obj_right_x(c);
    }
    c.a[14] = c.movi(0xFFAB_5340);
    obj_left_x_a3(c);
}

pub fn obj_left_x_a3(c: &mut Ctx) {
    if c.call(super::hit::obj_left_x, 0xFFAB_5370) {
        return;
    }
    c.a[3] = c.mov(c.a[2]);
}

/// move_begin_action, flipped if A10.
pub fn move_begin_action_flip(c: &mut Ctx) {
    if c.call(super::misc::move_begin_action, 0xFFAA_8250) {
        return;
    }
    c.a[10] = c.mov(c.a[10]);
    if !c.z() {
        c.call(super::obj::obj_flip_x, 0xFFAA_82E0);
    }
}

/// Jade's boomerangs: +310h = its curve (0 straight, 1 comes back, else
/// added to yvel each frame).
pub fn jade_bbf_lp(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    jade_boomerang(c);
}
pub fn jade_bf_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x5000);
    jade_boomerang(c);
}
pub fn jade_bf_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_4000);
    jade_boomerang(c);
}
pub fn jade_bf_lp(c: &mut Ctx) {
    c.a[0] = c.clr();
    jade_boomerang(c);
}

fn jade_boomerang(c: &mut Ctx) {
    let (a, v) = (c.a[13] + 0x310, c.a[0]);
    c.st_(a, 1, v);
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x20);
    if c.call(move_begin_action_flip, 0xFFAA_2450) {
        return;
    }
    for (k, r) in [(0, 0xFFAA_2490), (3, 0xFFAA_24D0), (4, 0xFFAA_2510)] {
        c.a[0] = if k == 0 { c.clr() } else { c.movk(k) };
        if c.call(super::sound::char_sound, r) {
            return;
        }
    }
    c.a[9] = c.movk(2);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_2540) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_2570) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(process_sleep, 0xFFAA_25C0);
}

pub fn jade_bf_lp_slept(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_25D0, 0xFF9B_B540);
}

pub fn jade_bf_lp_thrown(c: &mut Ctx) {
    let v = c.a[8];
    c.push(v);
    c.a[8] = c.ld(c.a[13] + 0x190, 1);
    c.a[0] = c.movi(0x90000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_26C0) {
        return;
    }
    c.mmfm_sp(&[8]);
    c.a[7] = c.movi(0xFFAA_28A0);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_2730) {
        return;
    }
    let v = c.rf(c.a[13] + 0x310, 32);
    let a = c.a[0] + 0x310;
    c.wf(a, 32, v);
    c.a[0] = c.movi(0x604);
    let (a, v) = (c.a[13] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    c.a[0] = c.movi(0x20);
    c.call(process_sleep, 0xFFAA_27F0);
}

pub fn jade_bf_lp_wait(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_2800, 0xFF9B_B540);
}

pub fn jade_bf_lp_done(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_2890);
}

/// The boomerang: flies forward at 9 (callback proj_cb_jade_bf_lp, attack
/// 14h); after a hit (B2 = 0) it keeps going behind the opponent, after a
/// block it bounces back up and away; off the screen it ends.
pub fn jade_bf_lp_proj(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    let (a, v) = (c.a[13] + 0x250, c.a[0]);
    c.st_(a, 0, v);
    c.a[9] = c.movk(4);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_2900) {
        return;
    }
    c.a[1] = c.movk(2);
    c.a[0] = c.movi(0x90000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_2960) {
        return;
    }
    c.a[11] = c.movi(0x14);
    c.a[6] = c.movi(0xFFAA_2D20);
    super::pstk_call(c, 0xFFAA_29B0, 0xFFAB_4A30);
}

pub fn jade_proj_flown(c: &mut Ctx) {
    c.b[2] = c.mov(c.b[2]);
    if c.z() {
        if c.call(super::spear::set_action_500, 0xFFAA_2A60) {
            return;
        }
        c.a[0] = c.movi(0x50);
        let (a, v) = (c.a[8] + 0xD0, c.a[0]);
        c.st_(a, 0, v);
        return jade_proj_out_tick(c);
    }
    c.a[0] = c.movk(2);
    if c.call(super::anim::anim_set_rate, 0xFFAA_2BB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFD_0000);
    let (a, v) = (c.a[8] + 0x60, c.a[1]);
    c.st_(a, 1, v);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    let (a, v) = (c.a[8] + 0x40, c.a[0]);
    c.st_(a, 1, v);
    jade_proj_back_tick(c);
}

fn jade_proj_out_tick(c: &mut Ctx) {
    if c.call(anim_tick, 0xFFAA_2AD0) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_2B20);
}

pub fn jade_proj_out_frame(c: &mut Ctx) {
    if c.call(obj_offscreen, 0xFFAA_2B50) {
        return;
    }
    if c.c() {
        return jade_proj_out_tick(c);
    }
    projectile_end(c);
}

fn jade_proj_back_tick(c: &mut Ctx) {
    if c.call(anim_tick, 0xFFAA_2C80) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_2CD0);
}

pub fn jade_proj_back_frame(c: &mut Ctx) {
    if c.call(obj_offscreen, 0xFFAA_2D00) {
        return;
    }
    if c.c() {
        return jade_proj_back_tick(c);
    }
    projectile_end(c);
}

/// Per frame: the ghost trail; then by +310h: 0 nothing, 1 turn back
/// once still on screen... (off screen: nothing), else yvel += it.
pub fn proj_cb_jade_bf_lp(c: &mut Ctx) {
    if c.call(jade_boomerang_trail, 0xFFAA_2D40) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x310, 1);
    if c.z() {
        return;
    }
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[1] = c.ld(c.a[8] + 0x60, 1);
        c.a[1] = c.add(c.a[1], c.a[0]);
        let (a, v) = (c.a[8] + 0x60, c.a[1]);
        c.st_(a, 1, v);
        return;
    }
    if c.call(obj_offscreen, 0xFFAA_2E50) {
        return;
    }
    if c.c() {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    let (a, v) = (c.a[8] + 0x40, c.a[0]);
    c.st_(a, 1, v);
    c.a[0] = c.movi(0xFFAA_2F00);
    let (a, v) = (c.a[13] + 0x230, c.a[0]);
    c.st_(a, 1, v);
}

/// Every second frame a ghost image process (11Eh).
pub fn jade_boomerang_trail(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        c.a[1] = c.movi(0x11E);
        c.a[7] = c.movi(0xFFAA_3000);
        if c.call(super::process::process_create, 0xFFAA_2FC0) {
            return;
        }
        c.a[0] = c.movk(2);
    }
    let (a, v) = (c.a[13] + 0x250, c.a[0]);
    c.st_(a, 0, v);
}

/// A copy of the boomerang's frame that plays animation 3 and goes.
pub fn jade_boomerang_ghost(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[0] = c.movk(0x10);
    let (a, v) = (c.a[8] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    c.a[9] = c.movk(4);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_3070) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFAA_30A0) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    c.a[9] = c.a[9].wrapping_add(0x20);
    if c.call(super::create::obj_create, 0xFFAA_30E0) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFAA_3130) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFAA_3160) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_3170, 0xFF9B_BDE0);
}

pub fn jade_boomerang_ghost_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFAA_3220) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_60D0);
}

/// Stryker's grenades: A11 = 1 high (D B HP, action 18h), 0 low (D B LP,
/// action 19h).
pub fn stryker_db_lp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x19);
    if c.call(move_begin_action_flip, 0xFFAA_7040) {
        return;
    }
    c.a[11] = c.clr();
    stryker_grenade(c);
}

pub fn stryker_db_hp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x18);
    if c.call(move_begin_action_flip, 0xFFAA_70B0) {
        return;
    }
    c.a[11] = c.movk(1);
    stryker_grenade(c);
}

fn stryker_grenade(c: &mut Ctx) {
    c.a[9] = c.clr();
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_70F0) {
        return;
    }
    c.a[0] = c.movi(0x3_0003);
    super::pstk_call(c, 0xFFAA_7120, 0xFF9B_B840);
}

pub fn stryker_grenade_wound(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAA_71D0) {
        return;
    }
    c.a[0] = c.movk(1);
    if c.call(super::misc::char_sound_stub, 0xFFAA_7200) {
        return;
    }
    let v = c.a[9];
    c.push(v);
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim_alt_skip, 0xFFAA_7250) {
        return;
    }
    if c.call(super::spear::attached_obj_create, 0xFFAA_7270) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.a[1] = c.movi(0x20);
    c.a[5] = c.mov(c.a[10]);
    if c.call(super::spear::obj_nudge_a5, 0xFFAA_72F0) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objlist::obj_insert, 0xFFAA_7330) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[7] = c.movi(0xFFAA_74E0);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_73A0) {
        return;
    }
    if c.call(super::fighter::action_604, 0xFFAA_73C0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_73D0, 0xFF9B_B540);
}

pub fn stryker_grenade_thrown(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.call(process_sleep, 0xFFAA_7490);
}

pub fn stryker_grenade_done(c: &mut Ctx) {
    c.a[9] = c.clr();
    c.a[0] = c.movk(3);
    super::play::char_anim_alt_pstk(c);
}

/// The grenade: lobbed (yvel -3, or -6 when high) at 8 forward,
/// gravity in proj_cb_stryker_db_hp, attack 10h; a hit explodes it.
pub fn stryker_db_hp_proj(c: &mut Ctx) {
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim_alt_skip, 0xFFAA_7520) {
        return;
    }
    c.a[0] = c.movi(0xFFFD_0000);
    c.a[11] = c.mov(c.a[11]);
    if !c.z() {
        c.a[0] = c.movi(0xFFFA_0000);
    }
    let (a, v) = (c.a[8] + 0x60, c.a[0]);
    c.st_(a, 1, v);
    c.a[0] = c.movi(0x80000);
    c.a[1] = c.movk(4);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_7620) {
        return;
    }
    c.a[11] = c.movi(0x10);
    c.a[6] = c.movi(0xFFAA_7770);
    super::pstk_call(c, 0xFFAA_7670, 0xFFAB_4A30);
}

pub fn stryker_grenade_hit(c: &mut Ctx) {
    c.a[11] = c.movi(0);
    if c.call(proj_dir_flip, 0xFFAA_7720) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::misc::char_sound_stub, 0xFFAA_7750) {
        return;
    }
    projectile_end(c);
}

/// An explosion (misc proc 10h) at A8's x/y, A11's x negated when A8 is
/// flipped.
pub fn proj_dir_flip(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    if c.btst(c.a[4], 4) {
        c.a[0] = c.mov(c.a[11]);
        c.a[0] = c.sext(c.a[0], 0);
        c.a[0] = c.neg(c.a[0]);
        c.a[0] = c.zext(c.a[0], 0);
        c.a[11] = c.movx(c.a[0], c.a[11]);
    }
    c.a[10] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.sll(c.a[0], 16);
    c.a[10] = c.or(c.a[10], c.a[0]);
    c.a[0] = c.movi(0x10);
    super::combo::spawn_misc_proc(c);
}

/// Kitana's fan throw (F F HP+LP): on the ground action 1Eh, in the air
/// 1Fh (then the drop and landing).
pub fn kitana_ff_hplp(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::char_sound, 0xFFAA_3280) {
        return;
    }
    c.a[0] = c.movi(0x0106_2C30);
    if c.call(super::obj::stamp_frame, 0xFFAA_32E0) {
        return;
    }
    if c.call(super::obj::fighter_grounded, 0xFFAA_3310) {
        return;
    }
    if c.c() {
        c.a[10] = c.clr();
        if c.call(move_begin_air_flip, 0xFFAA_3720) {
            return;
        }
        c.a[1] = c.movi(0x1F);
        let (a, v) = (c.a[13] + 0x1F0, c.a[1]);
        c.st_(a, 0, v);
        c.a[9] = c.clr();
        if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_3790) {
            return;
        }
        c.a[0] = c.movk(2);
        return super::pstk_call(c, 0xFFAA_37A0, 0xFF9B_B540);
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x1E);
    if c.call(move_begin_action_flip, 0xFFAA_3370) {
        return;
    }
    c.a[9] = c.movi(0x3_0024);
    super::pstk_call(c, 0xFFAA_33A0, 0xFF9B_B100);
}

fn kitana_fan_spawn(c: &mut Ctx, r: [u32; 3]) -> bool {
    c.a[0] = c.ld(c.a[13] + 0x190, 1);
    if c.call(super::animcmd::obj_copy_pos, r[0]) {
        return true;
    }
    c.a[5] = c.mov(c.a[0]);
    c.a[0] = c.movi(0);
    c.a[1] = c.movi(0x18);
    if c.call(super::spear::obj_nudge_a5, r[1]) {
        return true;
    }
    c.a[7] = c.movi(0xFFAA_39E0);
    if c.call(super::fighter::spawn_side_proc, r[2]) {
        return true;
    }
    c.a[0] = c.movk(3);
    false
}

pub fn kitana_fan_thrown(c: &mut Ctx) {
    if kitana_fan_spawn(c, [0xFFAA_3460, 0xFFAA_34E0, 0xFFAA_3530]) {
        return;
    }
    super::pstk_call(c, 0xFFAA_3540, 0xFF9B_B540);
}

pub fn kitana_fan_played(c: &mut Ctx) {
    c.a[0] = c.movi(0x604);
    let (a, v) = (c.a[13] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    c.a[0] = c.movi(0x20);
    c.call(process_sleep, 0xFFAA_3640);
}

pub fn kitana_fan_wait(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_3650, 0xFF9B_B540);
}

pub fn kitana_fan_done(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_36E0);
}

pub fn kitana_air_fan_thrown(c: &mut Ctx) {
    if kitana_fan_spawn(c, [0xFFAA_3860, 0xFFAA_38E0, 0xFFAA_3930]) {
        return;
    }
    super::pstk_call(c, 0xFFAA_3940, 0xFF9B_B540);
}

pub fn kitana_air_fan_done(c: &mut Ctx) {
    air_move_drop(c);
}

/// After an air special: drop (fighter_jump0) and land.
pub fn air_move_drop(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x18000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFAB_8590, 0xFF9B_41E0);
}

pub fn air_move_land(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);
}

/// move_begin_air, flipped if A10.
pub fn move_begin_air_flip(c: &mut Ctx) {
    if c.call(super::misc::move_begin_air, 0xFFAA_8210) {
        return;
    }
    c.a[10] = c.mov(c.a[10]);
    if !c.z() {
        c.call(super::obj::obj_flip_x, 0xFFAA_82E0);
    }
}

/// The fan: flies at 8 (attack 13h). A hit lifts the opponent (follows
/// it, 30h in front, while it is in react_kunglao_bf_lp's loop... the
/// lift), then it flies up and back off the screen; blocked: straight
/// up and back.
pub fn kitana_fan_proj(c: &mut Ctx) {
    c.a[0] = c.movi(0x0706_0806);
    if c.call(proc_id_side, 0xFFAA_3A30) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_3A90) {
        return;
    }
    c.a[1] = c.movk(1);
    c.a[0] = c.movi(0x80000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_3AF0) {
        return;
    }
    c.a[11] = c.movi(0x13);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFAA_3B20, 0xFFAB_4A30);
}

pub fn kitana_fan_flown(c: &mut Ctx) {
    if c.call(super::spear::set_action_500, 0xFFAA_3BB0) {
        return;
    }
    c.a[0] = c.movi(0x50);
    let (a, v) = (c.a[8] + 0xC0, c.a[0]);
    c.st_(a, 1, v);
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        return kitana_fan_away(c);
    }
    c.a[0] = c.movk(1);
    if c.call(super::misc::char_sound_stub, 0xFFAA_3C40) {
        return;
    }
    if c.call(super::obj::obj_stop, 0xFFAA_3C70) {
        return;
    }
    kitana_fan_lift(c);
}

fn kitana_fan_lift(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    let v = c.a[1];
    c.push(v);
    if c.call(super::obj::move_to_opponent, 0xFFAA_3CD0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_3D00) {
        return;
    }
    c.mmfm_sp(&[1]);
    let (a, v) = (c.a[8] + 0xB0, c.a[1]);
    c.st_(a, 0, v);
    c.a[0] = c.movi(0xFFD0);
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
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_3E50);
}

pub fn kitana_fan_lift_frame(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[0], 0xFFAE_E220);
    if c.z() {
        return kitana_fan_lift(c);
    }
    c.a[1] = c.movk(5);
    c.a[0] = c.movi(0xB0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_3F40) {
        return;
    }
    kitana_fan_away(c);
}

fn kitana_fan_away(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_3F70) {
        return;
    }
    c.a[0] = c.movk(1);
    if c.call(super::anim::anim_set_rate, 0xFFAA_3FB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    let (a, v) = (c.a[8] + 0x60, c.a[1]);
    c.st_(a, 1, v);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    let (a, v) = (c.a[8] + 0x40, c.a[0]);
    c.st_(a, 1, v);
    kitana_fan_out_tick(c);
}

fn kitana_fan_out_tick(c: &mut Ctx) {
    if c.call(anim_tick, 0xFFAA_4080) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_40D0);
}

pub fn kitana_fan_out_frame(c: &mut Ctx) {
    if c.call(obj_offscreen, 0xFFAA_40F0) {
        return;
    }
    if c.c() {
        return kitana_fan_out_tick(c);
    }
    projectile_end(c);
}

/// The process id (+20h) = A0 with this side's word.
pub fn proc_id_side(c: &mut Ctx) {
    if c.call(super::misc::side_word, 0xFFAB_5C00) {
        return;
    }
    let (a, v) = (c.a[13] + 0x20, c.a[0]);
    c.st_(a, 0, v);
}

/// Reptile's forceballs: F F HP+LP fast (7, action 22h), B B HP+LP slow
/// (3, action 21h); the speed goes to the ball's A10.
pub fn reptile_ff_hplp(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2D90);
    if c.call(super::obj::stamp_frame, 0xFFAA_1CA0) {
        return;
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x22);
    if c.call(move_begin_action_flip, 0xFFAA_1CF0) {
        return;
    }
    c.a[11] = c.movi(0x70000);
    reptile_ball(c);
}

pub fn reptile_bb_hplp(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2D70);
    if c.call(super::obj::stamp_frame, 0xFFAA_1D90) {
        return;
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x21);
    if c.call(move_begin_action_flip, 0xFFAA_1DE0) {
        return;
    }
    c.a[11] = c.movi(0x30000);
    reptile_ball(c);
}

fn reptile_ball(c: &mut Ctx) {
    c.a[9] = c.movi(0x3_0005);
    super::pstk_call(c, 0xFFAA_1E40, 0xFF9B_B1A0);
}

pub fn reptile_ball_thrown(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAA_2020);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_1F00) {
        return;
    }
    let (a, v) = (c.a[0] + 0x80, c.a[11]);
    c.st_(a, 1, v);
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFAA_1F70);
}

pub fn reptile_ball_wait(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_1F80, 0xFF9B_B540);
}

pub fn reptile_ball_done(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_2010);
}

/// The ball: attack 11h, a sound every 3 frames; on a hit or block it
/// stops and plays its burst.
pub fn reptile_bb_hplp_proj(c: &mut Ctx) {
    c.a[9] = c.movk(5);
    c.a[14] = c.movk(3);
    if c.call(super::throw::char_anim_alt_segment, 0xFFAA_2070) {
        return;
    }
    c.a[1] = c.movk(3);
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_20B0) {
        return;
    }
    c.a[11] = c.movi(0x11);
    c.a[10] = c.movk(3);
    c.a[6] = c.movi(0xFFAA_22D0);
    super::pstk_call(c, 0xFFAA_2110, 0xFFAB_4A30);
}

pub fn reptile_ball_hit(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFAA_21B0) {
        return;
    }
    c.a[0] = c.movk(5);
    if c.call(super::misc::char_sound_stub, 0xFFAA_21E0) {
        return;
    }
    c.a[9] = c.movk(5);
    c.a[14] = c.movk(4);
    if c.call(super::throw::char_anim_alt_segment, 0xFFAA_2230) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_2240, 0xFF9B_B540);
}

pub fn reptile_ball_end(c: &mut Ctx) {
    projectile_end(c);
}

pub fn proj_cb_reptile_bb(c: &mut Ctx) {
    c.a[10] = c.dec(c.a[10], 1);
    if !c.z() {
        return;
    }
    c.a[10] = c.movk(3);
    c.a[0] = c.movk(0x12);
    c.call(super::misc::char_sound_stub, 0xFFAA_2330);
}

/// projectile_fly_with no per-tick routine (A6 0).
pub fn projectile_fly(c: &mut Ctx) {
    c.a[6] = c.clr();
    super::jump_ptr(c, 0xFFAB_4A30);
}

/// Process-stack call: Reptile's FF HP (action 23h): the throw
/// animation, the projectile process, action 604h for 1Fh ticks, the
/// rest of the animation.
pub fn reptile_ff_hp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x23);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_13B0) {
        return;
    }
    c.a[0] = c.movk(8);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_13E0) {
        return;
    }
    c.a[9] = c.movi(0x3_0006);
    super::pstk_call(c, 0xFFAA_1410, 0xFF9B_B1A0);
}

pub fn reptile_ff_hp_thrown(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAA_1610);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_14D0) {
        return;
    }
    c.a[0] = c.movi(0x604);
    let a13 = c.a[13];
    c.st_(a13 + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x1F);
    c.call(process_sleep, 0xFFAA_1560);
}

pub fn reptile_ff_hp_slept(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_1570, 0xFF9B_B540);
}

pub fn reptile_ff_hp_done(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_1600);
}

/// Process: the projectile's two forming frames (each a hit box), then
/// it flies 8 px/tick; on a hit: stopped, action 500h, the hit
/// animation on the opponent (misc process 2Fh), gone.
pub fn reptile_ff_hp_proj(c: &mut Ctx) {
    c.a[9] = c.movk(6);
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_A060, 0xFFAA_1660) {
        return;
    }
    c.a[1] = c.movi(0x1C_005E);
    c.a[2] = c.movi(0xC_0034);
    c.call(reptile_ff_hp_step, 0xFFAA_16E0);
}

pub fn reptile_ff_hp_proj_2(c: &mut Ctx) {
    c.a[1] = c.movi(0x1C_0096);
    c.a[2] = c.movi(0xC_0034);
    c.call(reptile_ff_hp_step, 0xFFAA_1760);
}

pub fn reptile_ff_hp_proj_fly(c: &mut Ctx) {
    c.a[1] = c.movk(3);
    c.a[0] = c.movi(0x8_0000);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_17C0) {
        return;
    }
    c.a[11] = c.movi(0x12);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFAA_17F0, 0xFFAB_4A30);
}

pub fn reptile_ff_hp_proj_hit(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFAA_1890) || super::call_ptr(c, 0xFFAB_56C0, 0xFFAA_18B0) {
        return;
    }
    let a13 = c.a[13];
    c.a[10] = c.ld(a13 + 0x140, 1);
    c.a[9] = c.movk(7);
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_1900) {
        return;
    }
    c.a[0] = c.movi(0x2F);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAA_1950)
        || super::call_ptr(c, 0xFF9B_86B0, 0xFFAA_1980)
        || super::call_ptr(c, 0xFF9B_C6F0, 0xFFAA_19B0)
    {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF40);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_1A10) {
        return;
    }
    c.a[9] = c.movk(6);
    c.a[14] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_A060, 0xFFAA_1A60) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_1A70, 0xFF9B_B540);
}

pub fn reptile_ff_hp_proj_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// One forming frame (hit box A1/A2, kept on the process stack over 2
/// ticks); a hit goes to reptile_ff_hp_proj_hit, else back to the caller
/// (its return taken as A11).
pub fn reptile_ff_hp_step(c: &mut Ctx) {
    c.a[11] = c.pop();
    for r in [1, 2] {
        c.a[12] = c.a[12].wrapping_sub(0x20);
        let (a12, v) = (c.a[12], c.a[r]);
        c.wl(a12, v);
    }
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAA_1B70) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFAA_1BC0);
}

pub fn reptile_ff_hp_step_slept(c: &mut Ctx) {
    for r in [2, 1] {
        let a12 = c.a[12];
        c.a[r] = c.rl(a12);
        c.a[12] = a12.wrapping_add(0x20);
    }
    c.a[0] = c.movi(0x12);
    if super::call_ptr(c, 0xFFAB_5F70, 0xFFAA_1C20) {
        return;
    }
    if c.c() {
        return reptile_ff_hp_proj_hit(c);
    }
    c.jump = Some(c.a[11]);
}

/// The attack object: animation 3Fh, an attached object put in A10's
/// list (A9 kept).
pub fn attack_obj_3f(c: &mut Ctx) {
    let a9 = c.a[9];
    c.push(a9);
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAB_5DD0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if super::call_ptr(c, 0xFFAB_45F0, 0xFFAB_5E00) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF80_71B0, 0xFFAB_5E40) {
        return;
    }
    c.a[9] = c.pop();
}

/// The bicycle kick's hit: sound 1, A11 = 10h + the width between the
/// two objects' edges, the projectile direction flipped.
pub fn liukang_bike_hit(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if c.call(super::misc::char_sound_stub, 0xFFAA_91A0)
        || c.call(super::hit::obj_right_x, 0xFFAA_91D0)
        || c.call(super::hit::obj_left_x, 0xFFAA_9200)
    {
        return;
    }
    c.a[3] = c.sub(c.a[3], c.a[2]);
    c.a[3] = c.abs(c.a[3]);
    c.a[11] = c.movi(0x10_0000);
    c.a[11] = c.add(c.a[11], c.a[3]);
    c.call(proj_dir_flip, 0xFFAA_9280);
}

/// Process: the bicycle kick's hit box flying forward 8 px/tick.
pub fn liukang_ff_hplk_proj(c: &mut Ctx) {
    c.a[0] = c.movi(0x8_0000);
    c.a[1] = c.movk(4);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_8E10) {
        return;
    }
    c.a[11] = c.movi(0x11);
    super::pstk_call(c, 0xFFAA_8E30, 0xFFAB_4A20);
}

pub fn liukang_ff_hplk_proj_hit(c: &mut Ctx) {
    c.a[0] = c.movi(0x1_0003);
    if super::call_ptr(c, 0xFFB5_A4B0, 0xFFAA_8F00) || c.call(liukang_bike_hit, 0xFFAA_8F20) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Kabal's spin (move 1Ch): sound 6, animation, then his spin object
/// (alt 2, attached) and process FFAA4F30, the rest of the animation.
pub fn kabal_bbb_rn(c: &mut Ctx) {
    c.a[1] = c.movi(0x1C);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFAA_4C10) {
        return;
    }
    c.a[0] = c.movk(6);
    if c.call(super::misc::char_sound_stub, 0xFFAA_4C40) {
        return;
    }
    c.a[9] = c.movi(0x4_0003);
    super::pstk_call(c, 0xFFAA_4C70, 0xFF9B_B1A0);
}

pub fn kabal_bbb_rn_2(c: &mut Ctx) {
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFAA_4D30);
}

pub fn kabal_bbb_rn_3(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[10] = c.ld(a13 + 0x190, 1);
    c.mmtm_sp(&[9, 10]);
    c.a[0] = c.clr();
    c.st_(a13 + 0x190, 1, c.a[0]);
    c.a[9] = c.movk(2);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_4DD0)
        || c.call(super::spear::attached_obj_create, 0xFFAA_4DF0)
    {
        return;
    }
    c.a[7] = c.movi(0xFFAA_4F30);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_4E40) {
        return;
    }
    let (a0, a13) = (c.a[0], c.a[13]);
    c.st_(a0 + 0x230, 1, a13);
    c.mmfm_sp(&[9, 10]);
    c.st_(a13 + 0x190, 1, c.a[10]);
    c.a[0] = c.movi(0x18);
    c.call(super::process::process_sleep, 0xFFAA_4EF0);
}

pub fn kabal_bbb_rn_4(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Kung Lao's hat (move Ch): sound 1, the throw (30024h), the hat
/// process, the rest of the animation.
pub fn kunglao_bf_lp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0xC);
    if c.call(move_begin_action_flip, 0xFFAA_C6D0) {
        return;
    }
    c.a[0] = c.movk(1);
    if c.call(super::misc::char_sound_stub, 0xFFAA_C700) {
        return;
    }
    c.a[9] = c.movi(0x3_0024);
    super::pstk_call(c, 0xFFAA_C730, 0xFF9B_B100);
}

pub fn kunglao_bf_lp_2(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAA_C8B0);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_C7F0) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_C800, 0xFF9B_B540);
}

pub fn kunglao_bf_lp_3(c: &mut Ctx) {
    c.a[0] = c.movk(5);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Classic Sub-Zero's ground ice (move 26h): sound Eh, the animation,
/// the ice process (id 7070807h by side), LK stamped, action 604h for
/// 20h ticks.
pub fn csubzero_db_lk(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x26);
    if c.call(move_begin_action_flip, 0xFFA9_D300) {
        return;
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::sound::char_sound, 0xFFA9_D350) {
        return;
    }
    c.a[9] = c.movi(0x3_0010);
    super::pstk_call(c, 0xFFA9_D380, 0xFF9B_B1A0);
}

pub fn csubzero_db_lk_2(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA9_D580);
    if c.call(super::fighter::spawn_side_proc, 0xFFA9_D440) {
        return;
    }
    c.a[5] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x0707_0807);
    if c.call(super::misc::side_word, 0xFFA9_D4B0) {
        return;
    }
    let a5 = c.a[5];
    c.st_(a5 + 0x20, 0, c.a[0]);
    c.a[0] = c.movi(0x0106_2CF0);
    if c.call(super::obj::stamp_frame, 0xFFA9_D530) {
        return;
    }
    c.a[1] = c.movi(0x20);
    super::jump_ptr(c, 0xFFAB_5490);
}

/// Jax's missile (move 3): the shot, then HP stamped and action 604h
/// for 16h ticks.
pub fn jax_bf_hplplk(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(3);
    if c.call(move_begin_action_flip, 0xFFAB_2D10) {
        return;
    }
    super::pstk_call(c, 0xFFAB_2D10, 0xFFAB_2E30);
}

pub fn jax_bf_hplplk_2(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2C10);
    if c.call(super::obj::stamp_frame, 0xFFAB_2DE0) {
        return;
    }
    c.a[1] = c.movi(0x16);
    super::jump_ptr(c, 0xFFAB_5490);
}

/// Jax's double missile (move 4): the first shot, 6 ticks, a second
/// (process FFAB3140, 290h = 1) as he steps back 4, 20h ticks.
pub fn jax_ffbb_hplplk(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(4);
    if c.call(move_begin_action_flip, 0xFFAB_2970) {
        return;
    }
    super::pstk_call(c, 0xFFAB_2970, 0xFFAB_2E30);
}

pub fn jax_ffbb_hplplk_2(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAB_2A10) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(super::process::process_sleep, 0xFFAB_2A60);
}

pub fn jax_ffbb_hplplk_3(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::misc::char_sound_stub, 0xFFAB_2A90) {
        return;
    }
    c.a[7] = c.movi(0xFFAB_3140);
    if c.call(super::fighter::spawn_side_proc, 0xFFAB_2AE0) {
        return;
    }
    c.a[1] = c.movk(1);
    let a0 = c.a[0];
    c.st_(a0 + 0x290, 0, c.a[1]);
    c.a[0] = c.movi(0x4_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAB_2B70) || super::call_ptr(c, 0xFF9B_A590, 0xFFAB_2BA0) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.call(super::process::process_sleep, 0xFFAB_2BF0);
}

pub fn jax_ffbb_hplplk_4(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2C10);
    if c.call(super::obj::stamp_frame, 0xFFAB_2C50) || c.call(super::obj::fighter_stop, 0xFFAB_2C80) {
        return;
    }
    c.a[0] = c.movk(7);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Process-stack call: one eruption (process FFAAA530, 203h) at A11,
/// 12h ticks, A11 moved on by A10.
pub fn shang_eruption_next(c: &mut Ctx) {
    c.a[1] = c.movi(0x203);
    c.a[7] = c.movi(0xFFAA_A530);
    if c.call(super::process::process_create, 0xFFAA_A480) || c.call(super::obj::copy_opp_to_a0, 0xFFAA_A4A0) {
        return;
    }
    c.a[0] = c.movi(0x12);
    c.call(super::process::process_sleep, 0xFFAA_A4F0);
}

pub fn shang_eruption_next_slept(c: &mut Ctx) {
    c.a[11] = c.add(c.a[11], c.a[10]);
    super::pstk_ret(c, 0xFFAA_A520);
}

/// Process: three eruptions from 11Fh in front of Shang, 60h apart
/// toward the opponent.
pub fn shang_eruption_three(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[11] = c.ld(a8 + 0x90, 0);
    c.a[10] = c.movi(0xFFFF_FFA0);
    c.a[6] = c.movi(0x11F);
    if c.call(super::obj::opp_is_right, 0xFFAA_A240) {
        return;
    }
    if !c.c() {
        c.a[10] = c.neg(c.a[10]);
        c.a[6] = c.neg(c.a[6]);
    }
    c.a[11] = c.add(c.a[11], c.a[6]);
    super::pstk_call(c, 0xFFAA_A280, 0xFFAA_A400);
}

pub fn shang_eruption_three_2(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAA_A2F0, 0xFFAA_A400);
}

pub fn shang_eruption_three_3(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAA_A360, 0xFFAA_A400);
}

pub fn shang_eruption_three_done(c: &mut Ctx) {
    super::process::process_die(c);
}

/// An eruption bursts: char Ch, sound 0, shake 60006h, played out.
pub fn shang_eruption_burst(c: &mut Ctx) {
    c.a[0] = c.movk(0xC);
    let a8 = c.a[8];
    c.st_(a8 + 0x1F0, 0, c.a[0]);
    c.a[0] = c.clr();
    if c.call(super::misc::char_sound_stub, 0xFFAA_AC70) {
        return;
    }
    c.a[11] = c.movi(0x6_0006);
    if c.call(super::attack::shake_screen, 0xFFAA_ACD0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_ACE0, 0xFF9B_B540);
}

pub fn shang_eruption_burst_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Shang Tsung's eruption (move Fh): the animation, sound 1, the
/// eruptions process, then the rest after 10h ticks.
pub fn shang_fbb_lk(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0xF);
    if c.call(move_begin_action_flip, 0xFFAA_9EC0) {
        return;
    }
    c.a[9] = c.movi(0x3_0019);
    super::pstk_call(c, 0xFFAA_9EF0, 0xFF9B_B1A0);
}

pub fn shang_fbb_lk_2(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if c.call(super::misc::char_sound_stub, 0xFFAA_9F90) {
        return;
    }
    c.a[1] = c.movi(0x203);
    c.a[7] = c.movi(0xFFAA_A1B0);
    if c.call(super::process::process_create, 0xFFAA_A010) || c.call(super::obj::copy_opp_to_a0, 0xFFAA_A030) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_A040, 0xFF9B_B540);
}

pub fn shang_fbb_lk_3(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.call(super::process::process_sleep, 0xFFAA_A100);
}

pub fn shang_fbb_lk_4(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Attack box check for a projectile: never against Motaro or a glowing
/// Jade (FFAB5BB0).
pub fn projectile_hit_box(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_5CC0, 0xFFAB_5F90) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFFAB_5BB0);
    }
    c.mmtm_sp(&[0, 1, 2]);
    if super::call_ptr(c, 0xFFAB_5040, 0xFFAB_5FE0) {
        return;
    }
    c.mmfm_sp(&[0, 1, 2]);
    if c.c() {
        return super::jump_ptr(c, 0xFFAB_5BB0);
    }
    super::jump_ptr(c, 0xFFAF_F210);
}

/// A spark (id 10Bh, script FFB4DF90) at A10 nudged by A11 (y:x), its
/// animation, then the projectile's end.
pub fn proj_flip_spark(c: &mut Ctx) {
    c.mmtm_sp(&[10, 11]);
    c.a[0] = c.movi(0x10B);
    let a = c.a[13] + 0x20;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.movi(0xFFB4_DF90);
    if super::call_ptr(c, 0xFF9B_3440, 0xFFB4_DB70) {
        return;
    }
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[0]);
    if super::call_ptr(c, 0xFF9B_9860, 0xFFB4_DBC0) {
        return;
    }
    c.mmfm_sp(&[10, 11]);
    c.a[4] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_2560, 0xFFB4_DC20) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sext(c.a[0], 0);
    c.a[1] = c.mov(c.a[11]);
    c.a[1] = c.sra(c.a[1], 0x10);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFB4_DC90) || super::call_ptr(c, 0xFF9B_6660, 0xFFB4_DCC0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFB4_DCD0, 0xFF9B_B540);
}

pub fn proj_flip_spark_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Shang's one fireball (action 10h).
pub fn shang_bb_hp(c: &mut Ctx) {
    c.a[11] = c.movk(1);
    c.a[1] = c.movi(0x10);
    shang_fire_n(c);
}

/// Shang's three fireballs (action 12h).
pub fn shang_bbff_hp(c: &mut Ctx) {
    c.a[11] = c.movk(3);
    c.a[1] = c.movi(0x12);
    shang_fire_n(c);
}

/// A11 fireballs (the first from animation offset 0, the rest 60h), 8
/// frames apart, then action 604h and the recovery frames.
pub fn shang_fire_n(c: &mut Ctx) {
    c.a[10] = c.clr();
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_9370) {
        return;
    }
    c.a[10] = c.clr();
    super::pstk_call(c, 0xFFAA_9380, 0xFFAA_9870);
}

fn shang_fire_next(c: &mut Ctx, ret: u32) {
    c.a[11] = c.dec(c.a[11], 1);
    if c.z() {
        return shang_fire_end(c);
    }
    c.a[0] = c.movi(8);
    c.call(process_sleep, ret);
}

pub fn shang_fire_n_b(c: &mut Ctx) {
    shang_fire_next(c, 0xFFAA_9460);
}

pub fn shang_fire_n_c(c: &mut Ctx) {
    c.a[10] = c.movi(0x60);
    super::pstk_call(c, 0xFFAA_9480, 0xFFAA_9870);
}

pub fn shang_fire_n_d(c: &mut Ctx) {
    shang_fire_next(c, 0xFFAA_9560);
}

pub fn shang_fire_n_e(c: &mut Ctx) {
    c.a[10] = c.movi(0x60);
    super::pstk_call(c, 0xFFAA_9580, 0xFFAA_9870);
}

pub fn shang_fire_n_f(c: &mut Ctx) {
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFAA_9640);
}

pub fn shang_fire_end(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_5F20, 0xFFAA_9660) {
        return;
    }
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFAA_96B0);
}

pub fn shang_fire_end_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAA_9700) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAA_9750) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFAA_97A0);
}

pub fn shang_fire_end_c(c: &mut Ctx) {
    c.a[9] = c.sub(c.a[9], 0x40);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAA_97F0) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFAA_9840);
}

pub fn shang_fire_end_d(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_9860);
}

/// A process-stack call: sound 3, the throw animation (24h + A10), a
/// fireball process (shang_bbff_proj), HP stamped (1062DB0).
pub fn shang_bbff_fire(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_98A0) {
        return;
    }
    c.a[9] = c.movi(0x24);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAA_98F0) {
        return;
    }
    c.a[9] = c.add(c.a[9], c.a[10]);
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_9910, 0xFF9B_B540);
}

pub fn shang_bbff_fire_b(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAA_9A60);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_99D0) {
        return;
    }
    c.a[0] = c.movi(0x0106_2DB0);
    if super::call_ptr(c, 0xFF9B_84A0, 0xFFAA_9A30) {
        return;
    }
    super::pstk_ret(c, 0xFFAA_9A50);
}

/// Shang's fireball: attack 11h; point blank (not against Motaro or an
/// opponent in 402h) it may hit at once; else it flies (80000h).
pub fn shang_bbff_proj(c: &mut Ctx) {
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAA_9AB0) {
        return;
    }
    c.a[0] = c.movi(0x11);
    if super::call_ptr(c, 0xFFAB_5C30, 0xFFAA_9AF0) {
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[1] + 0x1F0, 0);
    c.cmp(c.a[1], 0x18);
    let mut fly = c.z();
    if !fly {
        if super::call_ptr(c, 0xFF9A_FA50, 0xFFAA_9B90) {
            return;
        }
        c.cmp(c.a[1], 0x402);
        fly = c.z();
    }
    if !fly {
        c.a[1] = c.movi(0x0015_0057);
        c.a[2] = c.movi(0x0016_0052);
        c.a[0] = c.movi(0x11);
        if c.call(projectile_hit_box, 0xFFAA_9C60) {
            return;
        }
        if c.c() {
            c.a[11] = c.movi(0x0023_0042);
            return shang_proj_end(c);
        }
    }
    c.a[0] = c.movi(0x80000);
    c.a[1] = c.movk(4);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_9CD0) {
        return;
    }
    c.a[11] = c.movi(0x11);
    super::pstk_call(c, 0xFFAA_9CF0, 0xFFAB_4A20);
}

pub fn shang_bbff_proj_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0023_0092);
    shang_proj_end(c);
}

fn shang_proj_end(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAA_77E0, 0xFFAA_9DF0) {
        return;
    }
    c.a[0] = c.movi(0x20006);
    if c.call(super::sound::char_sound_half, 0xFFAA_9E50) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Sub-Zero's iceball: action 1Ah, sound 0, the throw animation; the
/// ball grows over 5 steps (each 3 frames, can hit point blank), then
/// flies (subzero_iceball_launch); 10h frames and the recovery.
pub fn subzero_iceball(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x1A);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_63A0) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_63D0) {
        return;
    }
    c.a[9] = c.movi(0x30024);
    super::pstk_call(c, 0xFFAA_6400, 0xFF9B_B100);
}

pub fn subzero_iceball_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    c.a[1] = c.movi(0x38);
    c.a[5] = c.ld(c.a[13] + 0x190, 1);
    if super::call_ptr(c, 0xFF9B_CB30, 0xFFAA_6500) {
        return;
    }
    subzero_iceball_c(c);
}

fn iceball_step(c: &mut Ctx, a1: u32, a2: u32, ret: u32) {
    c.a[1] = c.movi(a1);
    c.a[2] = c.movi(a2);
    c.push(ret);
    subzero_iceball_fly(c);
}

pub fn subzero_iceball_c(c: &mut Ctx) {
    iceball_step(c, 0x002D_0060, 0x0010_0028, 0xFFAA_6580);
}

pub fn subzero_iceball_d(c: &mut Ctx) {
    iceball_step(c, 0x002D_0060, 0x0010_0028, 0xFFAA_6600);
}

pub fn subzero_iceball_e(c: &mut Ctx) {
    iceball_step(c, 0x002D_0088, 0x0010_0050, 0xFFAA_6680);
}

pub fn subzero_iceball_f(c: &mut Ctx) {
    iceball_step(c, 0x002D_00A4, 0x0010_006C, 0xFFAA_6700);
}

pub fn subzero_iceball_g(c: &mut Ctx) {
    iceball_step(c, 0x002D_00B5, 0x0010_0066, 0xFFAA_6780);
}

pub fn subzero_iceball_h(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAA_6BB0);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_67D0) {
        return;
    }
    subzero_iceball_wait(c);
}

pub fn subzero_iceball_wait(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.call(process_sleep, 0xFFAA_6820);
}

pub fn subzero_iceball_wait_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFAA_6880) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0x15);
    if c.z() {
        c.a[9] = c.movi(0x11);
        c.a[14] = c.movk(3);
        if super::call_ptr(c, 0xFF9B_A060, 0xFFAA_6930) {
            return;
        }
    }
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Called: the ball (A10) a frame on, the point-blank check (box A1/A2);
/// a hit: sound, the hit process, then the thrower's wait; else 3 frames
/// and back to the caller (kept in A11).
pub fn subzero_iceball_fly(c: &mut Ctx) {
    c.a[11] = c.pop();
    c.push(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    c.mmtm_sp(&[1, 2]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAA_6A00) {
        return;
    }
    c.mmfm_sp(&[1, 2]);
    c.a[8] = c.pop();
    c.a[0] = c.movi(0x13);
    if c.call(projectile_hit_box, 0xFFAA_6A80) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(0x40003);
        if c.call(super::sound::char_sound_half, 0xFFAA_6B50) {
            return;
        }
        c.a[7] = c.movi(0xFFAA_6CD0);
        if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_6BA0) {
            return;
        }
        return subzero_iceball_wait(c);
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFAA_6AE0);
}

pub fn subzero_iceball_fly_b(c: &mut Ctx) {
    super::jump_ptr(c, c.a[11]);
}

/// The flying iceball: rate 4, A0000h forward, projectile_fly (13h).
pub fn subzero_iceball_launch(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAA_6BF0) {
        return;
    }
    c.a[0] = c.movi(0xA0000);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_6C40) {
        return;
    }
    c.a[11] = c.movi(0x13);
    super::pstk_call(c, 0xFFAA_6C60, 0xFFAB_4A20);
}

/// Every other call: a trail puff (misc process 4 at A3).
pub fn missile_trail(c: &mut Ctx) {
    let a = c.a[13] + 0x270;
    c.a[0] = c.ld(a, 0);
    c.a[0] = c.xor(c.a[0], 1);
    c.st_(a, 0, c.a[0]);
    if c.z() {
        return;
    }
    c.push(c.a[11]);
    c.a[11] = c.mov(c.a[3]);
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAB_08F0) {
        return;
    }
    c.a[11] = c.pop();
}

/// Projectile callback: every 3rd frame a misc process 0Fh.
pub fn proj_cb_misc_0f(c: &mut Ctx) {
    let a = c.a[13] + 0x2B0;
    c.a[0] = c.ld(a, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        c.a[0] = c.movi(0xF);
        if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAB_37B0) {
            return;
        }
        c.a[0] = c.movk(3);
    }
    let a = c.a[13] + 0x2B0;
    c.st_(a, 0, c.a[0]);
}

/// Jax's ground-pound wave: attack 13h, a point-blank hit check, else it
/// flies (80000h, 12h) with puffs; a hit: a shake (unless B2), sound,
/// the hit animation at the opponent.
pub fn jax_backbreaker_hit(c: &mut Ctx) {
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAB_3190) || super::call_ptr(c, 0xFF9B_A590, 0xFFAB_31C0) {
        return;
    }
    c.a[0] = c.movi(0x13);
    if super::call_ptr(c, 0xFFAB_5C30, 0xFFAB_3200) || super::call_ptr(c, 0xFFAF_F400, 0xFFAB_3230) {
        return;
    }
    if c.c() {
        return jax_backbreaker_hit_c(c);
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFAB_3290);
}

pub fn jax_backbreaker_hit_b(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    let a = c.a[13] + 0x2B0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x80000);
    c.a[1] = c.movk(4);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAB_3320) {
        return;
    }
    c.a[11] = c.movi(0x12);
    c.a[6] = c.movi(0xFFAB_3720);
    super::pstk_call(c, 0xFFAB_3370, 0xFFAB_4A30);
}

pub fn jax_backbreaker_hit_c(c: &mut Ctx) {
    c.b[2] = c.mov(c.b[2]);
    if c.z() {
        c.a[11] = c.movi(0x50005);
        if super::call_ptr(c, 0xFFB5_3F20, 0xFFAB_3460) {
            return;
        }
    }
    c.a[0] = c.movi(0x10002);
    if c.call(super::sound::char_sound_half, 0xFFAB_34C0)
        || super::call_ptr(c, 0xFF96_B150, 0xFFAB_34F0)
        || super::call_ptr(c, 0xFF9B_86B0, 0xFFAB_3520)
    {
        return;
    }
    c.a[1] = c.clr();
    c.a[0] = c.movi(0xFFFF_FF4D);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAB_3580) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x290, 0);
    if !c.z() {
        c.a[0] = c.movi(0xFFFF_FFE6);
        c.a[1] = c.movi(0xFFFF_FFDB);
        if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAB_3620) {
            return;
        }
    }
    c.a[9] = c.movi(0x3F);
    c.a[14] = c.movk(2);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFAB_3680) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAB_3690, 0xFF9B_B540);
}

pub fn jax_backbreaker_hit_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Jax's slam: the next frame, 6 frames, sound 0, a frame, 4 frames, the
/// wave process (jax_backbreaker_hit), bounce back (40000h), the rest.
pub fn jax_bf_hplplk_hit(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    if super::call_ptr(c, 0xFF9B_A4A0, 0xFFAB_2E80) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(process_sleep, 0xFFAB_2ED0);
}

pub fn jax_bf_hplplk_hit_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAB_2F00) || super::call_ptr(c, 0xFF9B_A590, 0xFFAB_2F30) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFAB_2F80);
}

pub fn jax_bf_hplplk_hit_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_3140);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAB_2FD0) {
        return;
    }
    c.a[1] = c.clr();
    let a = c.a[0] + 0x290;
    c.st_(a, 0, c.a[1]);
    c.a[0] = c.movi(0x40000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAB_3060) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAB_3070, 0xFF9B_B540);
}

pub fn jax_bf_hplplk_hit_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_2B40, 0xFFAB_3110) {
        return;
    }
    super::pstk_ret(c, 0xFFAB_3130);
}

fn mmtm12(c: &mut Ctx, regs: &[usize]) {
    for &r in regs {
        c.a[12] = c.a[12].wrapping_sub(0x20);
        let (a, v) = (c.a[12], c.a[r]);
        c.wl(a, v);
    }
}

fn mmfm12(c: &mut Ctx, regs: &[usize]) {
    for &r in regs.iter().rev() {
        let a = c.a[12];
        c.a[r] = c.rl(a);
        c.a[12] = a.wrapping_add(0x20);
    }
}

/// Liu Kang's bicycle kick (grounded; in the air: the air fireball):
/// action 13h, the kick in 3 steps each checking a hit (box A1/A2 at the
/// attached object), the kick process, then the landing.
pub fn liukang_ff_hplk(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1510, 0xFFAA_85F0) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFFAA_82F0);
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x13);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_8650) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_8680) {
        return;
    }
    c.a[9] = c.movi(0x40024);
    super::pstk_call(c, 0xFFAA_86B0, 0xFF9B_B100);
}

fn bike_hit_check(c: &mut Ctx, ret: u32) -> Option<bool> {
    c.push(c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x190, 1);
    if c.call(projectile_hit_box, ret) {
        return None;
    }
    c.a[8] = c.pop();
    Some(c.c())
}

fn bike_hit(c: &mut Ctx) {
    c.push(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFFAA_9170, 0xFFAA_9110) {
        return;
    }
    c.a[8] = c.pop();
    if super::call_ptr(c, 0xFF9B_5FB0, 0xFFAA_9160) {
        return;
    }
    liukang_bike_end(c);
}

fn bike_step(c: &mut Ctx, a1: u32, a2: u32, ret: u32) {
    c.a[1] = c.movi(a1);
    c.a[2] = c.movi(a2);
    c.push(ret);
    liukang_bike_step(c);
}

pub fn liukang_bike_ride(c: &mut Ctx) {
    c.a[1] = c.movi(0x0009_0039);
    c.a[2] = c.movi(0x0020_0029);
    c.a[0] = c.movi(0x11);
    match bike_hit_check(c, 0xFFAA_87F0) {
        None => return,
        Some(true) => return bike_hit(c),
        Some(false) => {}
    }
    bike_step(c, 0x000E_0080, 0x0013_0071, 0xFFAA_88B0);
}

pub fn liukang_bike_ride_b(c: &mut Ctx) {
    bike_step(c, 0x0010_00A4, 0x0013_005F, 0xFFAA_8930);
}

pub fn liukang_bike_ride_c(c: &mut Ctx) {
    bike_step(c, 0x0010_00D0, 0x0013_0071, 0xFFAA_89B0);
}

pub fn liukang_bike_ride_d(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAA_8DB0);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_8A00) {
        return;
    }
    liukang_bike_end(c);
}

/// In the air: alternate animation 1 to the landing; else action 604h,
/// and the recovery (low: alternate animation 0 after 18h frames).
pub fn liukang_bike_end(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1510, 0xFFAA_8A30) {
        return;
    }
    if c.c() {
        c.a[9] = c.movk(1);
        if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_8CC0) {
            return;
        }
        c.a[14] = c.movk(3);
        if super::call_ptr(c, 0xFF9B_A0C0, 0xFFAA_8D00) {
            return;
        }
        c.a[0] = c.movk(2);
        return super::pstk_call(c, 0xFFAA_8D10, 0xFF9B_B540);
    }
    if super::call_ptr(c, 0xFFAB_5F20, 0xFFAA_8A60) || super::call_ptr(c, 0xFF9B_1910, 0xFFAA_8A90) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(0x18);
        c.call(process_sleep, 0xFFAA_8BE0);
        return;
    }
    c.a[0] = c.movi(0x10);
    c.call(process_sleep, 0xFFAA_8AF0);
}

pub fn liukang_bike_end_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFAA_8B50) {
        return;
    }
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B540);
}

pub fn liukang_bike_end_c(c: &mut Ctx) {
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_8C10) {
        return;
    }
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_A0C0, 0xFFAA_8C50) {
        return;
    }
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Called: a frame of the kick, 4 frames, the hit check; no hit: back
/// to the caller (kept in A11).
pub fn liukang_bike_step(c: &mut Ctx) {
    c.a[11] = c.pop();
    mmtm12(c, &[1, 2]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAA_8FB0) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFAA_9000);
}

pub fn liukang_bike_step_b(c: &mut Ctx) {
    mmfm12(c, &[1, 2]);
    c.a[0] = c.movi(0x11);
    match bike_hit_check(c, 0xFFAA_9090) {
        None => (),
        Some(true) => bike_hit(c),
        Some(false) => super::jump_ptr(c, c.a[11]),
    }
}

/// A puff (z 51h) nudged 30h,40h.
pub fn missile_puff_2(c: &mut Ctx) {
    c.a[6] = c.movi(0x51);
    if super::call_ptr(c, 0xFFB4_EC70, 0xFFB4_E9F0) {
        return;
    }
    c.a[0] = c.movi(0x30);
    c.a[1] = c.movi(0x40);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFB4_EA60) {
        return;
    }
    super::jump_ptr(c, 0xFFB4_EB30);
}

/// Sektor's missile: action 9, the launch (A7 the missile process).
pub fn sektor_ff_lp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(9);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_F640) {
        return;
    }
    c.a[7] = c.movi(0xFFAB_0EE0);
    sektor_missile_fire(c);
}

/// The launch animation, the missile object placed (7,2Dh) and its
/// process A7 spawned, action 604h, 20h frames, the recovery.
pub fn sektor_missile_fire(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    super::pstk_call(c, 0xFFAA_F680, 0xFFAB_1790);
}

pub fn sektor_missile_fire_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_5D70, 0xFFAA_F710) {
        return;
    }
    c.a[0] = c.clr();
    let a = c.a[10] + 0xC0;
    c.st_(a, 1, c.a[0]);
    c.a[5] = c.mov(c.a[10]);
    c.a[0] = c.movi(7);
    c.a[1] = c.movi(0x2D);
    if super::call_ptr(c, 0xFF9B_CB30, 0xFFAA_F7C0) {
        return;
    }
    let a12 = c.a[12];
    c.a[7] = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_F800) || super::call_ptr(c, 0xFFAB_5F20, 0xFFAA_F830) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.call(process_sleep, 0xFFAA_F880);
}

pub fn sektor_missile_fire_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_18B0);
}

/// Rate 2 if the opponent's process flag 2 is set, else 4: the launch.
pub fn sektor_ff_lp_anim(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFAB_5E70, 0xFFAB_17C0) {
        return;
    }
    if c.c() {
        return super::anim::alt_anim0_rate(c);
    }
    super::anim::alt_anim0_rate4(c);
}

/// Sub-Zero's ice shower over the opponent (A11 0: on them).
pub fn subzero_df_hp(c: &mut Ctx) {
    c.a[11] = c.clr();
    subzero_drop_throw(c);
}

/// Action 6, sound 0, the throw-up animation; the shower process
/// (subzero_df_hp_drop, A11 off the opponent) and the recovery.
pub fn subzero_drop_throw(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(6);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAB_20D0) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAB_2100) {
        return;
    }
    c.a[9] = c.movi(0x30000);
    super::pstk_call(c, 0xFFAB_2130, 0xFF9B_B1A0);
}

pub fn subzero_drop_throw_b(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAB_21B0, 0xFF9B_B540);
}

pub fn subzero_drop_throw_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_23D0);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAB_2270) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_2280, 0xFF9B_B540);
}

pub fn subzero_drop_throw_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5FB0, 0xFFAB_2320) {
        return;
    }
    c.a[9] = c.clr();
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_2340, 0xFF9B_B630);
}

pub fn subzero_drop_throw_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_60A0);
}

/// The shower: placed over the opponent (+A11) 1B0h above the screen
/// top, 8 frames, then it falls (B0000h) checking a hit (12h) till C0h
/// above the floor; a hit: sound, slower (40000h).
pub fn subzero_df_hp_drop(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_9FC0, 0xFFAB_2400) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.ld(c.a[0] + 0x90, 0);
    c.a[0] = c.add(c.a[0], c.a[11]);
    let a = c.a[8] + 0x90;
    c.st_(a, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAB_24A0) {
        return;
    }
    c.a[0] = c.ld(0x0105_F470, 0);
    c.a[0] = c.sub(c.a[0], 0x1B0);
    let a = c.a[8] + 0xB0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFAB_2560);
}

pub fn subzero_df_hp_drop_b(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAB_2590) {
        return;
    }
    let a = c.a[8] + 0xB0;
    c.a[0] = c.ld(a, 0);
    c.a[0] = c.add(c.a[0], 0x100);
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0xB0000);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[0]);
    c.a[10] = c.ld(0x0105_F460, 0);
    c.a[10] = c.sub(c.a[10], 0xC0);
    drop_sleep(c);
}

fn drop_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAB_26E0);
}

pub fn subzero_df_hp_drop_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    if super::call_ptr(c, 0xFFAB_5AF0, 0xFFAB_2720) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(0x20003);
        if c.call(super::sound::char_sound_half, 0xFFAB_2830) {
            return;
        }
        c.a[0] = c.movi(0x40000);
        let a = c.a[8] + 0x60;
        c.st_(a, 1, c.a[0]);
    } else {
        c.a[0] = c.ld(c.a[8] + 0xB0, 0);
        c.cmp(c.a[0], c.a[10]);
        if c.cc(crate::ctx::Cc::Lt) {
            return drop_sleep(c);
        }
        if super::call_ptr(c, 0xFF96_B150, 0xFFAB_27A0) {
            return;
        }
        let a = c.a[8] + 0xB0;
        c.st_(a, 0, c.a[10]);
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_2890, 0xFF9B_B540);
}

pub fn subzero_df_hp_drop_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Kano's knife throw: action 1, sound 1, frame 24h, 3
/// frames, the knife object and process, HP stamped, action 604h 18h.
pub fn kano_db_hplk(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(1);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAB_3EB0) {
        return;
    }
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAB_3EE0) {
        return;
    }
    c.a[9] = c.movi(0x24);
    if super::call_ptr(c, 0xFF9B_B240, 0xFFAB_3F30) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFAB_3F80);
}

pub fn kano_db_hplk_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_5D70, 0xFFAB_3FA0) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_3FB0, 0xFF9B_C550);
}

pub fn kano_db_hplk_c(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_41A0);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAB_4070) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAB_4080, 0xFF9B_B540);
}

pub fn kano_db_hplk_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2DB0);
    if super::call_ptr(c, 0xFF9B_84A0, 0xFFAB_4150) {
        return;
    }
    c.a[1] = c.movi(0x18);
    super::jump_ptr(c, 0xFFAB_5490);
}

/// The knife: attack 15h; point blank it hits at once, else it flies
/// (80000h); a hit: nudged, sound, action 500h, the hit frames.
pub fn kano_db_hplk_proj(c: &mut Ctx) {
    c.a[1] = c.movi(0x0003_0060);
    c.a[2] = c.movi(0x0022_0044);
    c.a[0] = c.movi(0x15);
    if c.call(projectile_hit_box, 0xFFAB_4240) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(0x38);
        c.a[1] = c.movi(0x20);
        return knife_hit(c);
    }
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFAB_42F0) {
        return;
    }
    c.a[0] = c.movi(0x80000);
    c.a[1] = c.movk(1);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAB_4350) {
        return;
    }
    c.a[11] = c.movi(0x15);
    super::pstk_call(c, 0xFFAB_4370, 0xFFAB_4A20);
}

pub fn kano_db_hplk_proj_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF96_B150, 0xFFAB_4410) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.clr();
    knife_hit(c);
}

fn knife_hit(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAB_4470) {
        return;
    }
    c.a[0] = c.movi(0x20003);
    if c.call(super::sound::char_sound_half, 0xFFAB_44D0) || super::call_ptr(c, 0xFFAB_56C0, 0xFFAB_44F0) {
        return;
    }
    c.a[9] = c.movi(0x3F);
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFAB_4550) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAB_4560, 0xFF9B_B540);
}

pub fn kano_db_hplk_proj_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Shang's two fireballs (action 11h).
pub fn shang_bbf_hp(c: &mut Ctx) {
    c.a[11] = c.movk(2);
    c.a[1] = c.movi(0x11);
    shang_fire_n(c);
}

/// Liu Kang's flying kick (grounded; in the air: the air fireball):
/// action 14h, alternate animation 40000h, then the kick as the bicycle.
pub fn liukang_ff_lplk(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1510, 0xFFAA_8480) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFFAA_82F0);
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x14);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_84E0) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_8510) {
        return;
    }
    c.a[9] = c.movi(0x40000);
    super::pstk_call(c, 0xFFAA_8540, 0xFF9B_B1A0);
}

pub fn liukang_ff_lplk_b(c: &mut Ctx) {
    liukang_bike_ride(c);
}

/// Sektor's homing missile: action 8, sound 0Ch, sektor_missile_proc.
pub fn sektor_fdb_hp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(8);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_F570) {
        return;
    }
    c.a[0] = c.movi(0xC);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_F5B0) {
        return;
    }
    c.a[7] = c.movi(0xFFAA_F8B0);
    sektor_missile_fire(c);
}

pub fn missile_cb_none(_c: &mut Ctx) {}

/// A scream wave object (script FF88D080) at Sindel (A8), z 51h, its
/// animation, then the projectile's end.
pub fn sindel_fff_hp_proj(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[0] = c.movi(0xFF88_D080);
    c.a[9] = c.ld(c.a[0] + 0x20, 1);
    if super::call_ptr(c, 0xFF9B_3440, 0xFFAC_9310) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(0x51);
    c.st_(a8 + 0xD0, 0, c.a[0]);
    c.push(a8);
    c.a[0] = c.mov(a8);
    c.a[8] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_CD40, 0xFFAC_93D0) {
        return;
    }
    c.a[8] = c.pop();
    if super::call_ptr(c, 0xFF9B_6660, 0xFFAC_9420) {
        return;
    }
    c.a[0] = c.movk(5);
    super::pstk_call(c, 0xFFAC_9430, 0xFF9B_B540);
}

pub fn sindel_fff_hp_proj_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// The screen shakes (shake_y +-6 every 3 frames) while Sindel's process
/// (A10) is in the scream loop (FFAC8CB0).
pub fn sindel_fff_hp_fx(c: &mut Ctx) {
    c.a[11] = c.movk(6);
    sindel_shake(c);
}

fn sindel_shake(c: &mut Ctx) {
    c.a[6] = c.ld(0x0105_D8A0, 0);
    c.a[6] = c.sub(c.a[6], c.a[11]);
    c.st_(0x0105_D8A0, 0, c.a[6]);
    c.a[11] = c.neg(c.a[11]);
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFB4_DA30);
}

pub fn sindel_fff_hp_fx_b(c: &mut Ctx) {
    c.a[7] = c.ld(c.a[10] + 0xE0, 1);
    c.cmp(c.a[7], 0xFFAC_8CB0);
    if c.z() {
        return sindel_shake(c);
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// Called each frame of Kabal's spin (return kept in A11): no boss, the
/// opponent's process not flagged 2, a hit (13h): the spin catches the
/// opponent (id 207h, sound 5) till their reaction ends, then flies off
/// (100000h) till off screen.
pub fn kabal_spin_hit(c: &mut Ctx) {
    c.a[11] = c.pop();
    if super::call_ptr(c, 0xFFB2_91E0, 0xFFAA_53D0) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, c.a[11]);
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 1);
    c.a[4] = c.ld(c.a[0] + 0x210, 0);
    c.btst(c.a[4], 2);
    if !c.z() {
        return super::jump_ptr(c, 0xFFAB_51E0);
    }
    c.a[0] = c.movi(0x13);
    if super::call_ptr(c, 0xFFAF_F400, 0xFFAA_5490) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, c.a[11]);
    }
    c.a[0] = c.movi(0x207);
    let a = c.a[13] + 0x20;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_5520) || super::call_ptr(c, 0xFF96_B150, 0xFFAA_5550) {
        return;
    }
    c.a[6] = c.ld(c.a[8] + 0xB0, 0);
    c.push(c.a[6]);
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_CCD0, 0xFFAA_55E0) {
        return;
    }
    c.a[1] = c.clr();
    c.a[0] = c.movi(0);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAA_5640) {
        return;
    }
    c.a[6] = c.pop();
    let a = c.a[8] + 0xB0;
    c.st_(a, 0, c.a[6]);
    spin_sleep(c, 0xFFAA_56D0);
}

fn spin_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, ret);
}

pub fn kabal_spin_hit_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAA_5700) || super::call_ptr(c, 0xFFB2_94C0, 0xFFAA_5730) {
        return;
    }
    if c.c() {
        return spin_sleep(c, 0xFFAA_56D0);
    }
    c.a[0] = c.movi(0x0010_0000);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_57A0) {
        return;
    }
    spin_sleep(c, 0xFFAA_57F0);
}

pub fn kabal_spin_hit_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAA_5820) || super::call_ptr(c, 0xFFAB_5860, 0xFFAA_5840) {
        return;
    }
    if c.c() {
        return spin_sleep(c, 0xFFAA_57F0);
    }
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// A spark (id 10Bh) at A10,A11 (x, y), z 51h, its animation.
pub fn proj_hit_spark(c: &mut Ctx) {
    c.a[0] = c.movi(0x10B);
    let a = c.a[13] + 0x20;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.movi(0xFFB4_DF90);
    if super::call_ptr(c, 0xFF9B_3440, 0xFFB4_DE10) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(0x51);
    c.st_(a8 + 0xC0, 1, c.a[0]);
    c.st_(a8 + 0x90, 0, c.a[10]);
    c.st_(a8 + 0xB0, 0, c.a[11]);
    if super::call_ptr(c, 0xFF9B_6660, 0xFFB4_DEE0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFB4_DEF0, 0xFF9B_B540);
}

pub fn proj_hit_spark_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// The trail object (2D0h) deleted.
pub fn proj_trail_delete(c: &mut Ctx) {
    c.push(c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_6FF0, 0xFFAB_0C50) {
        return;
    }
    c.a[8] = c.pop();
}

/// Sindel's air fireball: action 1Bh (flipped), sound 2; the opponent
/// in action 507h: the other animation; the fireball (sindel_fireball_
/// proj) moving down at 80000h (A0000h for 507h); action 604h, 20h
/// frames, the recovery.
pub fn sindel_ff_lp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x1B);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_58E0) {
        return;
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_5910) {
        return;
    }
    c.a[11] = c.clr();
    c.a[9] = c.movi(0x3_0024);
    if super::call_ptr(c, 0xFF9A_FA50, 0xFFAA_5980) {
        return;
    }
    c.cmp(c.a[1], 0x507);
    if c.z() {
        c.a[11] = c.movk(1);
        c.a[9] = c.movi(0x1_0024);
    }
    super::pstk_call(c, 0xFFAA_59F0, 0xFF9B_B100);
}

pub fn sindel_ff_lp_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFAA_5AB0) || super::call_ptr(c, 0xFFAB_45F0, 0xFFAA_5AD0) {
        return;
    }
    c.a[7] = c.movi(0xFFAA_5CB0);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_5B20) {
        return;
    }
    c.a[1] = c.movi(0x8_0000);
    c.a[11] = c.mov(c.a[11]);
    if !c.z() {
        c.a[1] = c.movi(0xA_0000);
    }
    let a = c.a[0] + 0x60;
    c.st_(a, 1, c.a[1]);
    c.a[0] = c.movi(0x604);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x20);
    c.call(super::process::process_sleep, 0xFFAA_5C50);
}

pub fn sindel_ff_lp_c(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B6A0);
}

/// A missile pointed along its motion: flipped to its x direction; the
/// frame of animation 3Fh by the slope (0 steep .. 3 flat; +4 going
/// down) skipped to; A9/A10 the new frame when it changed.
pub fn missile_face(c: &mut Ctx) {
    c.a[1] = c.movi(0x10);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    if !c.cc(crate::ctx::Cc::Mi) {
        c.a[1] = c.clr();
    }
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.a[4] = c.and(c.a[4], 0x10);
    c.cmp(c.a[4], c.a[1]);
    if !c.z() && super::call_ptr(c, 0xFF9B_C6F0, 0xFFAB_1400) {
        return;
    }
    c.a[5] = c.clr();
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[1] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.abs(c.a[0]);
    c.a[1] = c.abs(c.a[1]);
    // 3.5 times a register
    let x7 = |c: &mut Ctx, v: u32| -> u32 {
        let mut r = c.mov(v);
        let mut f = c.mov(r);
        let t = c.mov(r);
        r = c.add(r, t);
        r = c.add(r, t);
        f = c.sll(f, 2);
        r = c.add(r, f);
        c.srl(r, 1)
    };
    c.a[2] = x7(c, c.a[0]);
    c.a[4] = c.a[0] << 2;
    c.a[14] = c.a[0];
    c.cmp(c.a[1], c.a[2]);
    if c.c() {
        c.a[5] = c.inc(c.a[5], 1);
        c.cmp(c.a[1], c.a[0]);
        if c.c() {
            c.a[5] = c.inc(c.a[5], 1);
            c.a[3] = x7(c, c.a[1]);
            c.a[4] = c.a[1] << 2;
            c.a[14] = c.a[1];
            c.cmp(c.a[0], c.a[3]);
            if !c.cc(crate::ctx::Cc::Ls) {
                c.a[5] = c.inc(c.a[5], 1);
            }
        }
    }
    c.a[1] = c.ld(c.a[8] + 0x60, 1);
    if !c.z() && !c.cc(crate::ctx::Cc::Mi) {
        c.a[5] = c.inc(c.a[5], 4);
    }
    c.push(c.a[9]);
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAB_16B0) {
        return;
    }
    c.a[3] = c.mov(c.a[5]);
    c.a[5] = c.inc(c.a[5], 1);
    c.a[14] = c.mov(c.a[5]);
    if super::call_ptr(c, 0xFF9B_A0C0, 0xFFAB_1710) {
        return;
    }
    c.a[7] = c.mov(c.a[9]);
    c.a[9] = c.pop();
    c.cmp(c.a[10], c.a[7]);
    if c.z() {
        return;
    }
    c.a[9] = c.mov(c.a[7]);
    c.a[10] = c.mov(c.a[7]);
}

/// The target marker (2D0h, frame 2F0h) on the opponent: a step every
/// 5 frames (2B0h), aligned to them, -10h x, 20h y.
pub fn missile_marker(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[9] = c.ld(c.a[13] + 0x2F0, 1);
    c.a[0] = c.ld(c.a[13] + 0x2B0, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] == 0 {
        if super::call_ptr(c, 0xFF9B_C0F0, 0xFFAB_06F0) {
            return;
        }
        c.a[0] = c.movk(5);
    }
    let a = c.a[13] + 0x2B0;
    c.st_(a, 0, c.a[0]);
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_5290, 0xFFAB_0770) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFF0);
    c.a[1] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAB_07E0) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
}

/// Becomes the missile's loop (its return dropped): each frame steer
/// toward the opponent's middle (40h below their y): the velocity less
/// 1/16th plus a unit pull of 40000h, scaled to speed 5; marker, facing,
/// trail; within 0Ah, a finisher on, or 290h run out: FFAB0A40.
pub fn homing_steer(c: &mut Ctx) {
    c.a[7] = c.pop();
    homing_go(c);
}

/// A1,A3 divided by the approximate length of (A1,A3) >> 16.
fn unit(c: &mut Ctx, ret: u32) -> bool {
    c.a[7] = c.mov(c.a[1]);
    c.a[14] = c.mov(c.a[3]);
    if c.call(super::misc::approx_dist, ret) {
        return true;
    }
    c.a[14] = c.sra(c.a[14], 0x10);
    c.a[1] = c.divs_odd(c.a[14], c.a[1]);
    c.a[3] = c.divs_odd(c.a[14], c.a[3]);
    false
}

fn homing_go(c: &mut Ctx) {
    c.a[7] = c.ld(c.a[13] + 0x140, 1);
    c.a[2] = c.ld(c.a[8] + 0x90, 0);
    c.a[4] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(c.a[7] + 0x90, 0);
    c.a[3] = c.ld(c.a[7] + 0xB0, 0);
    c.a[3] = c.add(c.a[3], 0x40);
    c.a[1] = c.sub(c.a[1], c.a[2]);
    c.a[3] = c.sub(c.a[3], c.a[4]);
    c.a[7] = c.mov(c.a[1]);
    c.a[14] = c.mov(c.a[3]);
    if c.call(super::misc::approx_dist, 0xFFAB_01A0) {
        return;
    }
    c.cmp(c.a[14], 0xA);
    if c.c() {
        return super::jump_ptr(c, 0xFFAB_0A40);
    }
    c.a[14] = c.movi(0x4_0000);
    c.a[1] = c.mpys(c.a[14], c.a[1]) as u32;
    c.a[3] = c.mpys(c.a[14], c.a[3]) as u32;
    if unit(c, 0xFFAB_0280) {
        return;
    }
    c.a[5] = c.ld(c.a[8] + 0x40, 1);
    c.a[7] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.mov(c.a[5]);
    c.a[2] = c.mov(c.a[7]);
    c.a[0] = c.sra(c.a[0], 4);
    c.a[2] = c.sra(c.a[2], 4);
    c.a[5] = c.sub(c.a[5], c.a[0]);
    c.a[7] = c.sub(c.a[7], c.a[2]);
    c.a[5] = c.add(c.a[5], c.a[1]);
    c.a[7] = c.add(c.a[7], c.a[3]);
    c.a[1] = c.mov(c.a[5]);
    c.a[3] = c.mov(c.a[7]);
    if unit(c, 0xFFAB_03E0) {
        return;
    }
    c.a[14] = c.movk(5);
    c.a[1] = c.mpys(c.a[14], c.a[1]) as u32;
    c.a[3] = c.mpys(c.a[14], c.a[3]) as u32;
    let a8 = c.a[8];
    c.st_(a8 + 0x40, 1, c.a[1]);
    c.st_(a8 + 0x60, 1, c.a[3]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAB_04D0);
}

pub fn homing_steer_b(c: &mut Ctx) {
    if c.call(missile_marker, 0xFFAB_04F0)
        || c.call(missile_face, 0xFFAB_0510)
        || c.call(missile_trail, 0xFFAB_0530)
        || super::call_ptr(c, 0xFF9B_BCB0, 0xFFAB_0560)
    {
        return;
    }
    c.a[0] = c.ld(0x0106_2130, 0);
    if !c.z() {
        return super::jump_ptr(c, 0xFFAB_0A40);
    }
    let a = c.a[13] + 0x290;
    c.a[0] = c.ld(a, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        return super::jump_ptr(c, 0xFFAB_0A40);
    }
    c.st_(a, 0, c.a[0]);
    homing_go(c);
}

/// Sheeva's fireball: action 17h (flipped), sound 4, the throw; sound 3,
/// the fireball process, a step, 2Ah frames of action 604h.
pub fn sheeva_df_hp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x17);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_7970) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_79A0) {
        return;
    }
    c.a[9] = c.movi(0x24);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAA_79F0) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAA_7A00, 0xFF9B_B540);
}

pub fn sheeva_df_hp_b(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_7AA0) {
        return;
    }
    c.a[7] = c.movi(0xFFAA_7B70);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_7AF0) || super::call_ptr(c, 0xFF9B_A590, 0xFFAA_7B20) {
        return;
    }
    c.a[1] = c.movi(0x2A);
    super::jump_ptr(c, 0xFFAB_5490);
}

/// The fireball: no shadow, its palette, action 17h, 30h,30h off,
/// A0000h forward, flying (callback: a trail every 4 frames).
pub fn sheeva_df_hp_proj(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_0550, 0xFFAA_7BA0) {
        return;
    }
    c.a[9] = c.movi(0xFFB4_E7B0);
    c.a[5] = c.ld(c.a[9], 1);
    c.a[0] = c.ld(c.a[5] + 0x70, 1);
    if super::call_ptr(c, 0xFF9B_7690, 0xFFAA_7C30) {
        return;
    }
    c.a[0] = c.movi(0x17);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x30);
    c.a[1] = c.movi(0x30);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAA_7CE0) {
        return;
    }
    c.a[0] = c.movk(4);
    let a = c.a[13] + 0x250;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0xA_0000);
    c.a[1] = c.movi(0xFFF);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_7D80) {
        return;
    }
    c.a[11] = c.movi(0x11);
    c.a[6] = c.movi(0xFFAA_7E60);
    super::pstk_call(c, 0xFFAA_7DD0, 0xFFAB_4A30);
}

pub fn sheeva_df_hp_proj_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Every 4th frame (250h) a trail process (10Dh).
pub fn proj_cb_sheeva_df_hp(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] == 0 {
        c.a[1] = c.movi(0x10D);
        c.a[7] = c.movi(0xFFAA_7F50);
        if super::call_ptr(c, 0xFF96_9DD0, 0xFFAA_7F10) {
            return;
        }
        c.a[0] = c.movk(4);
    }
    let a = c.a[13] + 0x250;
    c.st_(a, 0, c.a[0]);
}

/// A trail image of the fireball's frame A9: in front 2 frames, then
/// behind while it plays; deleted.
pub fn sheeva_df_hp_trail(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[5] = c.ld(c.a[9], 1);
    if super::call_ptr(c, 0xFF9B_30E0, 0xFFAA_7FA0) {
        return;
    }
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_5290, 0xFFAA_7FF0) {
        return;
    }
    c.a[0] = c.movk(1);
    let a = c.a[8] + 0xD0;
    c.st_(a, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_6660, 0xFFAA_8050) || super::call_ptr(c, 0xFF9B_C0F0, 0xFFAA_8080) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFAA_80D0);
}

pub fn sheeva_df_hp_trail_b(c: &mut Ctx) {
    c.a[0] = c.clr();
    let a = c.a[8] + 0xD0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAA_8110, 0xFF9B_BDE0);
}

pub fn sheeva_df_hp_trail_c(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_6FF0, 0xFFAA_81C0) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_60D0);
}

/// Kung Lao's hat: segment 4 of animation 24h, up 20000h and 80000h
/// forward, flying (callback: trails, sinking). Unblocked hit: action
/// 500h, z 50h, sound 2, stopped and held on the opponent while their
/// process is at FFAEE220, then sent on (B0000h). Then (blocked: at
/// once) sound 3, it turns back up (50000h) and flies till off screen.
pub fn kunglao_hat_fly(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFAA_C910) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    if super::call_ptr(c, 0xFF9B_A590, 0xFFAA_C950) {
        return;
    }
    c.a[9] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFFE_0000);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[0]);
    c.a[1] = c.movk(4);
    c.a[0] = c.movi(0x8_0000);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_CA10) {
        return;
    }
    c.a[0] = c.movk(1);
    let a = c.a[13] + 0x250;
    c.st_(a, 0, c.a[0]);
    c.a[11] = c.movi(0x11);
    c.a[6] = c.movi(0xFFAA_D170);
    super::pstk_call(c, 0xFFAA_CA90, 0xFFAB_4A30);
}

pub fn kunglao_hat_fly_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_56C0, 0xFFAA_CB20) {
        return;
    }
    c.a[0] = c.movi(0x50);
    let a = c.a[8] + 0xC0;
    c.st_(a, 1, c.a[0]);
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        return hat_back(c);
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_CBB0) || super::call_ptr(c, 0xFF96_B150, 0xFFAA_CBE0) {
        return;
    }
    hat_hold(c);
}

fn hat_hold(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.push(c.a[1]);
    if super::call_ptr(c, 0xFF9B_86B0, 0xFFAA_CC40) || super::call_ptr(c, 0xFF9B_C6F0, 0xFFAA_CC70) {
        return;
    }
    c.a[1] = c.pop();
    let a = c.a[8] + 0xB0;
    c.st_(a, 0, c.a[1]);
    c.a[0] = c.movi(0xFFFF_FF98);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAA_CD10) || super::call_ptr(c, 0xFF9B_BCB0, 0xFFAA_CD40) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAA_CD90);
}

pub fn kunglao_hat_fly_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[0], 0xFFAE_E220);
    if c.z() {
        return hat_hold(c);
    }
    c.a[1] = c.movk(5);
    c.a[0] = c.movi(0xB_0000);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_CE80) {
        return;
    }
    hat_back(c);
}

fn hat_back(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_CEB0) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(5);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFAA_CF10) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAA_CF50) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[1]);
    if super::call_ptr(c, 0xFF9B_C6F0, 0xFFAA_CFD0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF60);
    c.a[1] = c.movi(0xFFFF_FFF8);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAA_D040) {
        return;
    }
    let a = c.a[8] + 0x40;
    c.a[0] = c.ld(a, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(a, 1, c.a[0]);
    kunglao_hat_back(c);
}

pub fn kunglao_hat_back(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAA_D0D0) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAA_D120);
}

pub fn kunglao_hat_back_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_5860, 0xFFAA_D140) {
        return;
    }
    if c.c() {
        return kunglao_hat_back(c);
    }
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Every other frame (250h) a trail (115h); the hat sinks 3000h more.
pub fn proj_cb_kunglao_hat(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        c.a[1] = c.movi(0x115);
        c.a[7] = c.movi(0xFFAA_D2D0);
        if super::call_ptr(c, 0xFF96_9DD0, 0xFFAA_D230) {
            return;
        }
        c.a[0] = c.movk(2);
    }
    let a = c.a[13] + 0x250;
    c.st_(a, 0, c.a[0]);
    let a = c.a[8] + 0x60;
    c.a[0] = c.ld(a, 1);
    c.a[0] = c.add(c.a[0], 0x3000);
    c.st_(a, 1, c.a[0]);
}

/// A hat trail: character 9 on the hat, an image of animation 1 aligned
/// to it, played, deleted.
pub fn kunglao_hat_trail(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[0] = c.movk(9);
    let a = c.a[8] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_D340) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if super::call_ptr(c, 0xFF9B_30E0, 0xFFAA_D380) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_5290, 0xFFAA_D3D0) || super::call_ptr(c, 0xFF9B_6660, 0xFFAA_D400) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_D410, 0xFF9B_BDE0);
}

pub fn kunglao_hat_trail_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_6FF0, 0xFFAA_D4C0) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_60D0);
}

/// Sektor's homing missile: id by side, sound 4, 80h frames of life
/// (290h), 60000h forward, attack 12h, z 51h, the target marker on the
/// opponent; then phases from the table FFAAFF90 (40h a row: routine,
/// frames at +30h) run each frame with marker, facing, trail; a phase
/// of 0 frames ends it (FFAB0A40).
pub fn sektor_missile_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x0705_0805);
    if c.call(proc_id_side, 0xFFAA_F900) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_F930) {
        return;
    }
    c.a[0] = c.movi(0x80);
    let a = c.a[13] + 0x290;
    c.st_(a, 0, c.a[0]);
    c.a[1] = c.movk(3);
    c.a[0] = c.movi(0x6_0000);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_F9E0) {
        return;
    }
    c.a[10] = c.clr();
    c.a[9] = c.clr();
    c.a[11] = c.movi(0x12);
    c.a[0] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFFAB_5C30, 0xFFAA_FA50) {
        return;
    }
    c.a[0] = c.clr();
    let a13 = c.a[13];
    c.st_(a13 + 0x270, 0, c.a[0]);
    c.st_(a13 + 0x250, 0, c.a[0]);
    c.a[0] = c.movi(0xFFAA_FF90);
    c.a[0] = c.ld(c.a[0] + 0x30, 0);
    c.st_(a13 + 0x230, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_9860, 0xFFAA_FB40) {
        return;
    }
    c.mmtm_sp(&[8, 9]);
    c.a[9] = c.movk(5);
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_FB90) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if super::call_ptr(c, 0xFF9B_30E0, 0xFFAA_FBD0) || super::call_ptr(c, 0xFF9B_6660, 0xFFAA_FC00) {
        return;
    }
    c.a[0] = c.movk(5);
    let a13 = c.a[13];
    c.st_(a13 + 0x2B0, 0, c.a[0]);
    c.st_(a13 + 0x2D0, 1, c.a[8]);
    c.st_(a13 + 0x2F0, 1, c.a[9]);
    if super::call_ptr(c, 0xFF9B_9860, 0xFFAA_FCA0) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
    missile_sleep(c);
}

fn missile_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAA_FD10);
}

pub fn sektor_missile_proc_b(c: &mut Ctx) {
    if c.call(missile_marker, 0xFFAA_FD30)
        || c.call(missile_face, 0xFFAA_FD50)
        || c.call(missile_trail, 0xFFAA_FD70)
        || super::call_ptr(c, 0xFF9B_BCB0, 0xFFAA_FDA0)
    {
        return;
    }
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x230, 0);
    c.a[0] = c.dec(c.a[0], 1);
    c.st_(a13 + 0x230, 0, c.a[0]);
    if c.z() {
        c.a[0] = c.ld(a13 + 0x250, 0);
        c.a[0] = c.inc(c.a[0], 1);
        c.st_(a13 + 0x250, 0, c.a[0]);
        c.a[0] = c.sll(c.a[0], 6);
        c.a[0] = c.add(c.a[0], 0xFFAA_FF90);
        c.a[0] = c.ld(c.a[0] + 0x30, 0);
        if c.z() {
            return super::jump_ptr(c, 0xFFAB_0A40);
        }
        c.st_(a13 + 0x230, 0, c.a[0]);
        return missile_sleep(c);
    }
    c.a[0] = c.ld(a13 + 0x250, 0);
    c.a[0] = c.sll(c.a[0], 6);
    c.a[0] = c.add(c.a[0], 0xFFAA_FF90);
    c.a[1] = c.ld(c.a[0], 1);
    let f = c.a[1];
    if super::call_ptr(c, f, 0xFFAA_FE80) {
        return;
    }
    missile_sleep(c);
}

/// A phase routine: y velocity less the row's word at +20h.
pub fn missile_rise(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[8] + 0x60, 1);
    c.a[1] = c.ld(c.a[0] + 0x20, 0);
    c.a[1] = c.zext(c.a[1], 0);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[2]);
}

/// Flying: a trail (A3 3), x speed up 1/16th to at most E0000h.
pub fn proj_cb_sektor_missile(c: &mut Ctx) {
    c.a[3] = c.movk(3);
    if c.call(missile_trail, 0xFFAB_11F0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 4);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0xE_0000);
    if !c.cc(crate::ctx::Cc::Ls) {
        c.a[0] = c.movi(0xE_0000);
    }
    super::call_ptr(c, 0xFFAB_5390, 0xFFAB_12F0);
}

/// Cyrax's bomb (process): flies forward 6 (yvel 8000h, attack 11h);
/// on a hit it sticks to the opponent (copied position, nudged -20h,42h)
/// while the opponent's process is at FFADBAA0, then explodes (sound
/// 15h) and ends.
pub fn cyrax_bomb_fly(c: &mut Ctx) {
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_EFA0) {
        return;
    }
    c.a[0] = c.movi(0x8000);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[0]);
    c.a[0] = c.movi(0x6_0000);
    c.a[1] = c.movk(2);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_F050) {
        return;
    }
    c.a[11] = c.movi(0x11);
    super::pstk_call(c, 0xFFAA_F070, 0xFFAB_4A20);
}

pub fn cyrax_bomb_fly_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF96_B150, 0xFFAA_F110) {
        return;
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_9F50, 0xFFAA_F150) {
        return;
    }
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAA_F190) {
        return;
    }
    c.a[10] = c.ld(c.a[13] + 0x140, 1);
    bomb_stick(c);
}

/// FFAAF1B0: on the opponent for a frame.
fn bomb_stick(c: &mut Ctx) {
    c.push(c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_CD40, 0xFFAA_F210) {
        return;
    }
    c.a[8] = c.pop();
    if super::call_ptr(c, 0xFF9B_C6F0, 0xFFAA_F260) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFE0);
    c.a[1] = c.movi(0x42);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAA_F2D0) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAA_F320);
}

pub fn cyrax_bomb_fly_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAA_F350) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[5] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[5], 0xFFAD_BAA0);
    if c.z() {
        return bomb_stick(c);
    }
    c.a[0] = c.movi(0x15);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_F410) {
        return;
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_9F50, 0xFFAA_F450) || super::call_ptr(c, 0xFF9B_9FC0, 0xFFAA_F480) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAA_F490, 0xFF9B_B540);
}

pub fn cyrax_bomb_fly_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Shang's eruption (process): a column piece on the floor (-10h)
/// played out, then the burst process (203h) and a rising piece (yvel
/// -8, attack 12h once, not on bosses) until its bottom is above the
/// screen.
pub fn shang_eruption_proj(c: &mut Ctx) {
    c.push(c.a[11]);
    c.a[9] = c.movi(0x1A);
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_A580) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if super::call_ptr(c, 0xFFAB_45F0, 0xFFAA_A5B0) {
        return;
    }
    c.a[11] = c.pop();
    let a = c.a[10] + 0x90;
    c.st_(a, 0, c.a[11]);
    c.a[1] = c.ld(super::sym::FLOOR_Y, 0);
    c.a[1] = c.sub(c.a[1], 0x10);
    let a = c.a[10] + 0xB0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF80_71B0, 0xFFAA_A690) {
        return;
    }
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_A6B0, 0xFF9B_B540);
}

pub fn shang_eruption_proj_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x203);
    c.a[7] = c.movi(0xFFAA_AC10);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFAA_A7A0) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_A7E0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if super::call_ptr(c, 0xFFAB_45F0, 0xFFAA_A810) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_CD40, 0xFFAA_A850)
        || super::call_ptr(c, 0xFF80_71B0, 0xFFAA_A880)
        || super::call_ptr(c, 0xFF9B_9FC0, 0xFFAA_A8B0)
        || super::call_ptr(c, 0xFF9B_9FC0, 0xFFAA_A8E0)
    {
        return;
    }
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xF);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0xFFF8_0000);
    let a = c.a[8] + 0x60;
    c.st_(a, 1, c.a[0]);
    c.a[0] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_BB00, 0xFFAA_A9C0) {
        return;
    }
    c.a[0] = c.clr();
    let a = c.a[13] + 0x230;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFAA_AA40);
}

pub fn shang_eruption_proj_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    if c.z() {
        if super::call_ptr(c, 0xFFB2_91E0, 0xFFAA_AAA0) {
            return;
        }
        if !c.c() {
            c.a[0] = c.movi(0x12);
            if super::call_ptr(c, 0xFFAF_F400, 0xFFAA_AB00) {
                return;
            }
            if c.c() {
                c.a[0] = c.movk(1);
                let a = c.a[13] + 0x230;
                c.st_(a, 0, c.a[0]);
            }
        }
    }
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAA_AB70) || super::call_ptr(c, 0xFF9B_D380, 0xFFAA_ABA0) {
        return;
    }
    c.a[0] = c.ld(0x0105_D890, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(crate::ctx::Cc::Gt) {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFAA_AA40);
        return;
    }
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Ermac's fireball (move 27h): throw anim (faster against a
/// jump-kicked opponent), then the fireball process and action 23h.
pub fn ermac_db_lp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x27);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFA9_CB90) {
        return;
    }
    c.a[9] = c.movi(0x11);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFA9_CBE0) {
        return;
    }
    c.a[0] = c.movi(0x4_0003);
    if super::call_ptr(c, 0xFFA9_CF10, 0xFFA9_CC30) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(0x2_0003);
    }
    super::pstk_call(c, 0xFFA9_CC70, 0xFF9B_B840);
}

pub fn ermac_db_lp_b(c: &mut Ctx) {
    c.a[0] = c.movk(9);
    if super::call_ptr(c, 0xFFB5_A5F0, 0xFFA9_CD20) {
        return;
    }
    c.a[0] = c.movi(0x19);
    c.a[9] = c.movi(0x17);
    if super::call_ptr(c, 0xFFA0_0190, 0xFFA9_CD90) || super::call_ptr(c, 0xFFAB_45F0, 0xFFA9_CDB0) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF80_71B0, 0xFFA9_CDF0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFD8);
    c.a[1] = c.movi(0xFFFF_FFF0);
    c.a[5] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_CB30, 0xFFA9_CE70) {
        return;
    }
    c.a[7] = c.movi(0xFFA9_CFB0);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFA9_CEC0) {
        return;
    }
    c.a[1] = c.movi(0x23);
    super::jump_ptr(c, 0xFFAB_5490);
}

/// Speed A (D against a jump-kicked opponent), attack 19h; at the end
/// sound Dh and the splash 60h ahead (spawn_misc 5, A10 x, A11 y+40h).
pub fn ermac_fireball_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0xA_0000);
    if super::call_ptr(c, 0xFFA9_CF10, 0xFFA9_D000) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(0xD_0000);
    }
    c.a[1] = c.movk(3);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFA9_D070) {
        return;
    }
    c.a[11] = c.movi(0x19);
    super::pstk_call(c, 0xFFA9_D090, 0xFFAB_4A20);
}

pub fn ermac_fireball_proc_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xD);
    if super::call_ptr(c, 0xFFB5_A5F0, 0xFFA9_D150) {
        return;
    }
    c.a[7] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.movi(0x60);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFA9_D1D0) {
        return;
    }
    c.a[10] = c.ld(c.a[8] + 0x90, 0);
    let a = c.a[8] + 0x90;
    c.st_(a, 0, c.a[7]);
    c.a[11] = c.ld(c.a[8] + 0xB0, 0);
    c.a[11] = c.add(c.a[11], 0x40);
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFA9_D290) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Sonya's ring (move 2): anim 24h played, then the ring process and
/// action 23h.
pub fn sonya_df_lp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(2);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAB_3840) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAB_3870) {
        return;
    }
    c.a[9] = c.movi(0x24);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAB_38C0) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_38D0, 0xFF9B_B540);
}

pub fn sonya_df_lp_b(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_39E0);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAB_3990) {
        return;
    }
    c.a[1] = c.movi(0x23);
    super::jump_ptr(c, 0xFFAB_5490);
}

/// The ring: at once on a point-blank hit (13h), else flies 8 (attack
/// 12h); then the splash, sound, slow down and play out.
pub fn sonya_df_lp_proj(c: &mut Ctx) {
    c.a[0] = c.movi(0x13);
    if super::call_ptr(c, 0xFFAB_5AF0, 0xFFAB_3A20) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(0xFFFF_FFF0);
        c.a[1] = c.clr();
        return sonya_ring_end(c);
    }
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAB_3AC0) {
        return;
    }
    c.a[0] = c.movi(0x8_0000);
    c.a[2] = c.movk(3);
    c.a[1] = c.movk(3);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAB_3B30) {
        return;
    }
    c.a[11] = c.movi(0x12);
    super::pstk_call(c, 0xFFAB_3B50, 0xFFAB_4A20);
}

pub fn sonya_df_lp_proj_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF96_B150, 0xFFAB_3BF0) {
        return;
    }
    c.a[0] = c.movi(0xD);
    c.a[1] = c.clr();
    sonya_ring_end(c);
}

/// FFAB3C20
fn sonya_ring_end(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAB_3C50) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAB_3C90) {
        return;
    }
    c.a[0] = c.movi(0x1_0002);
    if super::call_ptr(c, 0xFFB5_A4B0, 0xFFAB_3CF0) || super::call_ptr(c, 0xFFAB_56C0, 0xFFAB_3D10) {
        return;
    }
    c.a[0] = c.movi(0x2_0000);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAB_3D70) {
        return;
    }
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFAB_3DC0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAB_3DD0, 0xFF9B_B540);
}

pub fn sonya_df_lp_proj_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Sektor's straight missile: speed 7 against an opponent with proc
/// flag 2, else 4; attack 12h through proj_cb_sektor_missile.
pub fn sektor_ff_lp_proj(c: &mut Ctx) {
    c.a[0] = c.movi(0x0704_0804);
    if super::call_ptr(c, 0xFFAB_5BD0, 0xFFAB_0F30) {
        return;
    }
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAB_0F60) {
        return;
    }
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAB_0FB0) {
        return;
    }
    c.a[14] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_A0C0, 0xFFAB_0FF0) {
        return;
    }
    c.a[0] = c.movi(0x7_0000);
    if super::call_ptr(c, 0xFFAB_5E70, 0xFFAB_1040) {
        return;
    }
    if !c.c() {
        c.a[0] = c.movi(0x4_0000);
    }
    c.a[1] = c.movk(3);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAB_10C0) {
        return;
    }
    c.a[0] = c.clr();
    let a = c.a[13] + 0x270;
    c.st_(a, 0, c.a[0]);
    c.a[11] = c.movi(0x12);
    c.a[6] = c.movi(0xFFAB_11C0);
    super::pstk_call(c, 0xFFAB_1140, 0xFFAB_4A30);
}

pub fn sektor_ff_lp_proj_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_0E10);
}

/// Nightwolf's arrow (move 5): bow anim (faster against proc flag 2),
/// then the arrow process and action 604h.
pub fn nightwolf_db_lp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(5);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAB_1970) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAB_19A0) {
        return;
    }
    c.a[9] = c.movi(0x3_0024);
    if super::call_ptr(c, 0xFFAB_5E70, 0xFFAB_19F0) {
        return;
    }
    if c.c() {
        c.a[9] = c.movi(0x1_0024);
    }
    super::pstk_call(c, 0xFFAB_1A30, 0xFF9B_B100);
}

pub fn nightwolf_db_lp_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x190, 1);
    c.mmtm_sp(&[0, 10]);
    if super::call_ptr(c, 0xFFAB_5D70, 0xFFAB_1B00) {
        return;
    }
    c.a[7] = c.movi(0xFFAB_1C70);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAB_1B50) {
        return;
    }
    c.mmfm_sp(&[0, 10]);
    let a = c.a[13] + 0x190;
    c.st_(a, 1, c.a[0]);
    if super::call_ptr(c, 0xFFAB_5F20, 0xFFAB_1BB0) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_1BC0, 0xFF9B_B540);
}

pub fn nightwolf_db_lp_c(c: &mut Ctx) {
    c.a[1] = c.movk(1);
    super::jump_ptr(c, 0xFFAB_5490);
}

/// The arrow: speed A, attack 12h; at the end sound, stop, play out.
pub fn nightwolf_db_lp_proj(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFAB_1CD0) || super::call_ptr(c, 0xFF9B_A590, 0xFFAB_1D00) {
        return;
    }
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAB_1D30) {
        return;
    }
    c.a[0] = c.movi(0xA_0000);
    c.a[1] = c.movk(4);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAB_1D90) {
        return;
    }
    c.a[11] = c.movi(0x12);
    super::pstk_call(c, 0xFFAB_1DB0, 0xFFAB_4A20);
}

pub fn nightwolf_db_lp_proj_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x3_0004);
    if super::call_ptr(c, 0xFFB5_A4B0, 0xFFAB_1E80) || super::call_ptr(c, 0xFF96_B150, 0xFFAB_1EB0) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFAB_1F10) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAB_1F20, 0xFF9B_B540);
}

pub fn nightwolf_db_lp_proj_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Cyrax's bomb throw (move Ah): the bomb (z 51h, -18h,30h) and its
/// process (cyrax_bomb_fly), action 604h after Bh, recover after 1Ah.
pub fn cyrax_bb_lk(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0xA);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_EB50) {
        return;
    }
    super::pstk_call(c, 0xFFAA_EB50, 0xFFAB_17D0);
}

pub fn cyrax_bb_lk_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2BA0);
    if super::call_ptr(c, 0xFF9B_84A0, 0xFFAA_EC20) {
        return;
    }
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_EC50) {
        return;
    }
    c.push(c.a[9]);
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_EC90) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if super::call_ptr(c, 0xFFAB_45F0, 0xFFAA_ECC0) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF80_71B0, 0xFFAA_ED00) {
        return;
    }
    c.a[9] = c.pop();
    c.a[0] = c.movi(0x51);
    let a = c.a[10] + 0xC0;
    c.st_(a, 1, c.a[0]);
    c.a[5] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFFF_FFE8);
    c.a[1] = c.movi(0x30);
    if super::call_ptr(c, 0xFF9B_CB30, 0xFFAA_EDE0) {
        return;
    }
    c.a[7] = c.movi(0xFFAA_EF70);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_EE30) {
        return;
    }
    c.a[0] = c.movi(0xB);
    c.call(process_sleep, 0xFFAA_EE80);
}

pub fn cyrax_bb_lk_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_5F20, 0xFFAA_EEB0) {
        return;
    }
    c.a[0] = c.movi(0x1A);
    c.call(process_sleep, 0xFFAA_EF00);
}

pub fn cyrax_bb_lk_d(c: &mut Ctx) {
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_EF30) {
        return;
    }
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B6A0);
}

/// Classic Sub-Zero's freeze (move 1Ah): throw anim, the ball nudged
/// 30h,38h, then the shared ice throw (FFAA6500).
pub fn csubzero_df_lp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x1A);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFA9_DBF0) {
        return;
    }
    c.a[0] = c.movi(0xB);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFA9_DC30) {
        return;
    }
    c.a[9] = c.movi(0x4_0011);
    super::pstk_call(c, 0xFFA9_DC60, 0xFF9B_B1A0);
}

pub fn csubzero_df_lp_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    c.a[1] = c.movi(0x38);
    c.a[5] = c.ld(c.a[13] + 0x190, 1);
    if super::call_ptr(c, 0xFF9B_CB30, 0xFFA9_DD60) {
        return;
    }
    super::jump_ptr(c, 0xFFAA_6500);
}

/// Kabal's fireball: in the air (action 16h) fired down-forward while
/// he drifts back (6, then 4); on the ground (move Eh) straight.
pub fn kabal_bb_hp(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_1510, 0xFFAA_ADA0) {
        return;
    }
    if !c.c() {
        return kabal_bb_hp_ground(c);
    }
    c.a[10] = c.clr();
    if super::call_ptr(c, 0xFFAA_81E0, 0xFFAA_ADE0) {
        return;
    }
    c.a[1] = c.movi(0x16);
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[1]);
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_AE50) {
        return;
    }
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_AE80) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAA_AE90, 0xFF9B_B540);
}

pub fn kabal_bb_hp_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_5D70, 0xFFAA_AF20) {
        return;
    }
    c.a[5] = c.mov(c.a[10]);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x10);
    if super::call_ptr(c, 0xFF9B_CB30, 0xFFAA_AF90) {
        return;
    }
    c.a[7] = c.movi(0xFFAA_B4C0);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_AFE0) {
        return;
    }
    c.a[0] = c.movi(0x6_0000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAA_B040) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(process_sleep, 0xFFAA_B090);
}

pub fn kabal_bb_hp_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x4_0000);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAA_B0F0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_B100, 0xFF9B_B540);
}

pub fn kabal_bb_hp_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_8500);
}

/// FFAAB1A0
fn kabal_bb_hp_ground(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0xE);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFAA_B1F0) {
        return;
    }
    c.a[9] = c.movi(0x3_0024);
    super::pstk_call(c, 0xFFAA_B220, 0xFF9B_B100);
}

pub fn kabal_bb_hp_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_5D70, 0xFFAA_B2B0) {
        return;
    }
    c.a[5] = c.mov(c.a[10]);
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x3F);
    if super::call_ptr(c, 0xFF9B_CB30, 0xFFAA_B330) {
        return;
    }
    c.a[7] = c.movi(0xFFAA_B4C0);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFAA_B380) {
        return;
    }
    c.a[0] = c.movk(1);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_B3B0) || super::call_ptr(c, 0xFFAB_5F20, 0xFFAA_B3D0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_B3E0, 0xFF9B_B540);
}

pub fn kabal_bb_hp_f(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5FB0, 0xFFAA_B480) {
        return;
    }
    c.a[0] = c.movk(5);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// The fireball: speed A, attack 11h, a splash where it ends.
pub fn kabal_bb_hp_proj(c: &mut Ctx) {
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFAA_B510) {
        return;
    }
    c.a[0] = c.movi(0xA_0000);
    c.a[1] = c.movk(3);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_B570) {
        return;
    }
    c.a[11] = c.movi(0x11);
    super::pstk_call(c, 0xFFAA_B590, 0xFFAB_4A20);
}

pub fn kabal_bb_hp_proj_b(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[8] + 0x90, 0);
    c.a[11] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAA_B680) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Sindel's fireball (speed A11; the air one is 8): a point-blank box
/// check (15h) makes it burst on the opponent (shake, -80h, E0h above
/// the floor), else it flies (attack 15h).
pub fn sindel_fireball_proj(c: &mut Ctx) {
    c.a[0] = c.movi(8);
    c.a[1] = c.movi(0x20);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAA_5D20) || super::call_ptr(c, 0xFF9B_6660, 0xFFAA_5D50) {
        return;
    }
    c.a[0] = c.movi(0x3_0001);
    c.cmp(c.a[11], 0x8_0000);
    if !c.z() {
        c.a[0] = c.movi(0x1_0001);
    }
    super::pstk_call(c, 0xFFAA_5DF0, 0xFF9B_B840);
}

pub fn sindel_fireball_proj_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x6_004B);
    c.a[2] = c.movi(0x13_0028);
    c.a[0] = c.movi(0x15);
    if super::call_ptr(c, 0xFFAB_5F70, 0xFFAA_5F00) {
        return;
    }
    if !c.c() {
        c.a[0] = c.movk(4);
        if super::call_ptr(c, 0xFF9B_BB00, 0xFFAA_5F50) {
            return;
        }
        c.a[0] = c.mov(c.a[11]);
        if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_5F80) {
            return;
        }
        c.a[11] = c.movi(0x15);
        return super::pstk_call(c, 0xFFAA_5FA0, 0xFFAB_4A20);
    }
    c.a[0] = c.movk(3);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_6040) {
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_CCD0, 0xFFAA_60A0) || super::call_ptr(c, 0xFF9B_C6F0, 0xFFAA_60D0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF80);
    c.a[1] = c.movi(0);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAA_6140) {
        return;
    }
    c.a[0] = c.ld(super::sym::FLOOR_Y, 0);
    c.a[0] = c.sub(c.a[0], 0xE0);
    let a = c.a[8] + 0xB0;
    c.st_(a, 0, c.a[0]);
    c.a[11] = c.movi(0x4_0008);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFFAA_6210) || super::call_ptr(c, 0xFF96_B150, 0xFFAA_6240) {
        return;
    }
    c.a[9] = c.movi(0x3F);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFAA_6290) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x60);
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAA_62C0, 0xFF9B_B540);
}

pub fn sindel_fireball_proj_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Classic Sub-Zero's ground freeze: the ice patch (z 4Eh) for 50h
/// frames; a non-boss opponent touching it (18h, round not over) is
/// held in place (its proc's x limits) while action 628h; then it melts.
pub fn csubzero_db_lk_proc(c: &mut Ctx) {
    c.a[0] = c.clr();
    let a = c.a[13] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.movi(0x4E);
    let a = c.a[8] + 0xC0;
    c.st_(a, 1, c.a[0]);
    c.a[9] = c.movk(0x10);
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_A060, 0xFFA9_D640) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFA9_D650, 0xFF9B_B540);
}

pub fn csubzero_db_lk_proc_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x50);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFA9_D730);
}

pub fn csubzero_db_lk_proc_c(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    if super::call_ptr(c, 0xFFB2_91E0, 0xFFA9_D780) {
        return;
    }
    if !c.c() {
        c.a[0] = c.ld(0x0106_22A0, 0);
        if !c.z() {
            return csz_melt(c);
        }
        c.a[0] = c.movi(0x18);
        if super::call_ptr(c, 0xFFAB_5AF0, 0xFFA9_D810) {
            return;
        }
        if c.c() {
            c.push(c.a[8]);
            c.a[8] = c.ld(super::sym::P1_OBJ, 1);
            c.a[0] = c.ld(c.a[13] + 0x20, 0);
            c.cmp(c.a[0], 0x707);
            if !c.z() {
                c.a[8] = c.ld(super::sym::P2_OBJ, 1);
            }
            c.a[8] = c.pop();
            if super::call_ptr(c, 0xFF9B_D500, 0xFFA9_D950) || super::call_ptr(c, 0xFF9B_D670, 0xFFA9_D980) {
                return;
            }
            c.a[0] = c.ld(c.a[13] + 0x170, 1);
            let a0 = c.a[0];
            c.st_(a0 + 0x80, 1, c.a[2]);
            c.st_(a0 + 0x60, 1, c.a[3]);
            c.a[0] = c.movi(3);
            c.call(process_sleep, 0xFFA9_DA30);
            return;
        }
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        c.a[0] = c.movi(1);
        c.call(process_sleep, 0xFFA9_D730);
        return;
    }
    csz_melt(c)
}

pub fn csubzero_db_lk_proc_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_FA50, 0xFFA9_DA60) {
        return;
    }
    c.cmp(c.a[1], 0x628);
    if c.z() {
        c.a[0] = c.movi(3);
        c.call(process_sleep, 0xFFA9_DA30);
        return;
    }
    csz_melt(c)
}

/// FFA9DA90
fn csz_melt(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_56C0, 0xFFA9_DAB0) {
        return;
    }
    c.a[9] = c.movk(0x10);
    c.a[14] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_A060, 0xFFA9_DB00) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFA9_DB10, 0xFF9B_B540);
}

pub fn csubzero_db_lk_proc_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Kabal's spin (process, id 206h): from the screen edge (scroll + C7h,
/// -C0h) on the floor, forward 8; checks the catch (kabal_spin_hit,
/// which comes back by jumping to the return address) each frame, 10h
/// frames, then until off screen.
pub fn kabal_bbb_rn_proj(c: &mut Ctx) {
    c.a[0] = c.movi(0x206);
    let a = c.a[13] + 0x20;
    c.st_(a, 0, c.a[0]);
    c.a[1] = c.ld(super::sym::FLOOR_Y, 0);
    let a = c.a[8] + 0xB0;
    c.st_(a, 0, c.a[1]);
    if super::call_ptr(c, 0xFF9B_C6F0, 0xFFAA_4FF0) {
        return;
    }
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[0] = c.add(c.a[0], 0xC7);
    let a = c.a[8] + 0x90;
    c.st_(a, 0, c.a[0]);
    c.a[1] = c.clr();
    c.a[0] = c.movi(0xFFFF_FF40);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFAA_50C0) || super::call_ptr(c, 0xFF9B_6660, 0xFFAA_50F0) {
        return;
    }
    c.a[9] = c.movk(2);
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_5120) {
        return;
    }
    c.a[1] = c.movk(2);
    c.a[0] = c.movi(0x8_0000);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFAA_5190) {
        return;
    }
    c.a[0] = c.movk(5);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_51C0) {
        return;
    }
    c.a[10] = c.movi(0x10);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_5230);
}

pub fn kabal_bbb_rn_proj_b(c: &mut Ctx) {
    c.push(0xFFAA_5250);
    kabal_spin_hit(c);
}

pub fn kabal_bbb_rn_proj_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAA_5280) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    c.a[0] = c.movi(1);
    if c.a[10] != 0 {
        c.call(process_sleep, 0xFFAA_5230);
    } else {
        c.call(process_sleep, 0xFFAA_52E0);
    }
}

pub fn kabal_bbb_rn_proj_d(c: &mut Ctx) {
    c.push(0xFFAA_5300);
    kabal_spin_hit(c);
}

pub fn kabal_bbb_rn_proj_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_5860, 0xFFAA_5320) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFAB_51E0);
    }
    if super::call_ptr(c, 0xFF9B_BCB0, 0xFFAA_5370) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_52E0);
}
