//! Shao Kahn, Motaro and the boss AI and reactions.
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
    f!(0xFFB1_78D0, kahn_taunt),
    f!(0xFFB1_7A10, kahn_taunt_b),
    f!(0xFFB1_7A90, kahn_taunt_c),
    f!(0xFFB1_7BA0, kahn_taunt_d),
    f!(0xFFB1_7C90, kahn_taunt_e),
    f!(0xFFB1_93D0, boss_attack_vs_air),
    f!(0xFFB1_9420, boss_attack_vs_air_b),
    f!(0xFFB1_6F70, kahn_leap),
    f!(0xFFB1_7110, kahn_leap_b),
    f!(0xFFB1_7190, kahn_leap_c),
    f!(0xFFB1_7340, kahn_leap_d),
    f!(0xFFB1_7500, kahn_leap_e),
    f!(0xFFB1_76C0, kahn_leap_f),
    f!(0xFFB1_7750, kahn_leap_g),
    f!(0xFFB1_77F0, kahn_leap_h),
    f!(0xFFB1_5400, kahn_think),
    f!(0xFFB1_5610, kahn_think_b),
    f!(0xFFB1_5720, kahn_think_c),
    f!(0xFFB1_6860, kahn_charge),
    f!(0xFFB1_6AB0, kahn_charge_b),
    f!(0xFFB1_6C70, kahn_charge_c),
    f!(0xFFB1_6E00, kahn_charge_d),
    f!(0xFFB1_6E90, kahn_charge_e),
    f!(0xFFB1_6F50, kahn_charge_f),
    f!(0xFFB1_4620, motaro_far_novice),
    f!(0xFFAE_7EB0, react_motaro_attack_1),
    f!(0xFFAE_8180, react_motaro_attack_1_b),
    f!(0xFFAE_8230, react_motaro_attack_1_c),
    f!(0xFFAE_8280, react_motaro_attack_1_d),
    f!(0xFFAE_8370, react_motaro_attack_1_e),
    f!(0xFFAE_8390, react_motaro_attack_1_f),
    f!(0xFFAE_84C0, react_motaro_attack_1_g),
    f!(0xFFB1_8EE0, boss_attack_1),
    f!(0xFFB1_9020, boss_attack_1_b),
    f!(0xFFB1_90F0, boss_attack_1_c),
    f!(0xFFB1_91A0, boss_attack_1_d),
    f!(0xFFB1_9230, boss_attack_1_e),
    f!(0xFFB1_93C0, boss_attack_1_f),
    f!(0xFFB1_4F40, boss_teleport),
    f!(0xFFB1_9DD0, boss_grab_hit),
    f!(0xFFB1_9EA0, boss_grab_hit_b),
    f!(0xFFAE_7A80, react_kahn_leap),
    f!(0xFFAE_7D50, react_kahn_leap_b),
    f!(0xFFAE_7E40, react_kahn_leap_c),
    f!(0xFFAE_7E90, react_kahn_leap_d),
    f!(0xFFAA_45D0, kahn_projectile),
    f!(0xFFAA_46A0, kahn_projectile_b),
    f!(0xFFAA_48C0, kahn_projectile_c),
    f!(0xFFAA_4950, kahn_projectile_d),
    f!(0xFFB1_86D0, boss_leap_at),
    f!(0xFFB1_88B0, boss_leap_at_b),
    f!(0xFFB1_8960, boss_leap_at_c),
    f!(0xFFB1_8A10, boss_leap_at_d),
    f!(0xFFB1_8B10, boss_leap_at_e),
    f!(0xFFB1_8B30, boss_leap_at_f),
    f!(0xFFB1_8BD0, boss_leap_at_g),
    f!(0xFFB1_F650, motaro_react_kombo_10),
    f!(0xFFAE_7720, react_kahn_attack_2),
    f!(0xFFAE_79F0, react_kahn_attack_2_b),
    f!(0xFFB1_5FC0, boss_wait),
    f!(0xFFB1_6010, boss_wait_b),
    f!(0xFFB1_61D0, boss_wait_c),
    f!(0xFFB1_6200, boss_wait_d),
    f!(0xFFB1_62D0, boss_wait_e),
    f!(0xFFAA_4120, motaro_projectile),
    f!(0xFFAA_4210, motaro_projectile_b),
    f!(0xFFAA_4260, motaro_projectile_c),
    f!(0xFFAA_43C0, motaro_projectile_d),
    f!(0xFFB1_4090, motaro_think),
    f!(0xFFB1_41A0, motaro_think_b),
    f!(0xFFB1_B760, kahn_vs_0xx),
    f!(0xFFB1_B930, kahn_vs_0xx_b),
    f!(0xFFB1_B9A0, kahn_vs_0xx_c),
    f!(0xFFB1_BA10, kahn_vs_0xx_d),
    f!(0xFFB1_EA90, motaro_react_tele_upper),
    f!(0xFFB1_ECC0, motaro_react_tele_upper_b),
    f!(0xFFB1_EDB0, motaro_react_tele_upper_c),
    f!(0xFFB1_F0E0, motaro_react_kombo),
    f!(0xFFB1_F2A0, motaro_react_kombo_b),
    f!(0xFFB1_F2F0, motaro_react_kombo_c),
    f!(0xFFB1_F370, motaro_react_kombo_d),
    f!(0xFFB1_8BF0, boss_hop_back),
    f!(0xFFB1_8D10, boss_hop_back_b),
    f!(0xFFB1_8E20, boss_hop_back_c),
    f!(0xFFB1_EDD0, boss_react_dash),
    f!(0xFFB1_EFF0, boss_react_dash_b),
    f!(0xFFB1_F040, boss_react_dash_c),
    f!(0xFFB1_F0C0, boss_react_dash_d),
    f!(0xFFB2_0530, kahn_react_kombo),
    f!(0xFFB2_0580, kahn_react_kombo_b),
    f!(0xFFB2_0710, kahn_react_kombo_c),
    f!(0xFFB2_0760, kahn_react_kombo_d),
    f!(0xFFB2_07E0, kahn_react_kombo_e),
    f!(0xFFB1_E640, motaro_react_jump_kick),
    f!(0xFFB1_E830, motaro_react_jump_kick_b),
    f!(0xFFB1_E920, motaro_react_jump_kick_c),
    f!(0xFFAA_4980, kahn_proj_fly),
    f!(0xFFAA_4A60, kahn_proj_fly_b),
    f!(0xFFB1_BC40, kahn_vs_boss_hit),
    f!(0xFFB1_BDE0, kahn_vs_boss_hit_b),
    f!(0xFFB1_BE70, kahn_vs_boss_hit_c),
    f!(0xFFAE_D2F0, react_kahn_charge),
    f!(0xFFAE_D530, react_kahn_charge_b),
    f!(0xFFB1_FC90, kahn_react_tele_upper),
    f!(0xFFB1_FEC0, kahn_react_tele_upper_b),
    f!(0xFFB2_02D0, kahn_react_shadow_kick),
    f!(0xFFB1_DA30, motaro_vs_sheeva_du_end),
    f!(0xFFB1_DBE0, motaro_vs_sheeva_du_end_b),
    f!(0xFFB1_E440, boss_chance_35),
    f!(0xFFB1_E490, boss_chance_35_b),
    f!(0xFFB1_E530, boss_chance_35_c),
    f!(0xFFB1_E5C0, boss_chance_35_d),
    f!(0xFFB1_62F0, kahn_attack_2),
    f!(0xFFB1_6430, kahn_attack_2_b),
    f!(0xFFB1_64A0, kahn_attack_2_c),
    f!(0xFFB1_64C0, kahn_attack_1),
    f!(0xFFB1_6600, kahn_attack_1_b),
    f!(0xFFB1_6670, kahn_attack_1_c),
    f!(0xFFB1_6690, kahn_attack_0),
    f!(0xFFB1_67D0, kahn_attack_0_b),
    f!(0xFFB1_6840, kahn_attack_0_c),
    f!(0xFFB2_00C0, kahn_react_hit),
    f!(0xFFB2_01B0, kahn_react_hit_b),
    f!(0xFFB2_02B0, kahn_react_hit_c),
    f!(0xFFB1_F450, boss_react_hit),
    f!(0xFFB1_F630, boss_react_hit_b),
    f!(0xFFB1_D650, motaro_vs_60c),
    f!(0xFFB1_D7E0, motaro_vs_60c_b),
    f!(0xFFAA_43F0, motaro_proj_fly),
    f!(0xFFAA_4500, motaro_proj_fly_b),
    f!(0xFFB1_FB20, kahn_collapse),
    f!(0xFFB1_FBC0, kahn_collapse_b),
    f!(0xFFB1_FC70, kahn_collapse_c),
    f!(0xFFB1_DF40, motaro_vs_jump_attack),
    f!(0xFFB2_0860, boss_opp_mid_ground),
    f!(0xFFB2_0920, boss_opp_mid_ground_b),
    f!(0xFFB2_0940, boss_opp_mid_ground_c),
    f!(0xFFB1_E940, boss_react_air),
    f!(0xFFB1_EA60, boss_react_air_b),
    f!(0xFFB1_FEF0, kahn_react_kombo_10),
    f!(0xFFB1_FFE0, kahn_react_kombo_10_b),
    f!(0xFFB1_D920, motaro_vs_jump_in),
    f!(0xFF99_20F0, kahn_flash),
    f!(0xFF99_21D0, kahn_flash_b),
    f!(0xFFB1_E2C0, motaro_vs_normal),
    f!(0xFFB1_BA30, kahn_vs_normal),
    f!(0xFFB1_FA60, motaro_collapse),
    f!(0xFFB1_FB00, motaro_collapse_b),
    f!(0xFFB1_DC90, motaro_vs_61e_622_627),
    f!(0xFFB1_DE30, motaro_vs_61e_622_627_b),
    f!(0xFFB2_0960, boss_opp_cornered),
    f!(0xFFB1_BF20, kahn_chance_4b),
    f!(0xFFB1_C010, kahn_chance_4b_b),
    f!(0xFFB1_C040, kahn_chance_vs),
    f!(0xFFB1_C0C0, kahn_chance_vs_b),
    f!(0xFF99_1990, kahn_crumble_bg),
    f!(0xFFB1_BAF0, kahn_vs_stryker_bfhp),
    f!(0xFFB1_E170, motaro_vs_special),
    f!(0xFFB2_07F0, kahn_air_check),
    f!(0xFFB1_4540, motaro_far_master),
    f!(0xFFB1_BE90, kahn_cond_opp_620),
    f!(0xFFB1_4450, motaro_far_warrior),
    f!(0xFFB1_B650, kahn_vs_2xx),
    f!(0xFFB1_B6D0, kahn_vs_liukang_fflp),
    f!(0xFFB2_0040, kahn_react_knock),
    f!(0xFFB2_0060, kahn_react_knock_b),
    f!(0xFFB1_C130, kahn_chance_vs2),
    f!(0xFFB1_E120, motaro_vs_sheeva_du),
];

/// (Kahn's think, jump_random_inline at FFB177F0) char_sound_random 3, anim 18h twice with
pub fn kahn_taunt(c: &mut Ctx) {
    c.a[0] = c.movi(0x0008_0003);
    if c.call(super::sound::char_sound_random, 0xFFB1_7930) {
        return;
    }
    c.a[9] = c.movi(0x18);
    if c.call(super::obj::char_anim, 0xFFB1_7980) {
        return;
    }
    c.a[10] = c.movk(0x2);
    kahn_taunt_7990(c);
}

fn kahn_taunt_7990(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_79A0, 0xFF9B_B540);  // anim_play
}

pub fn kahn_taunt_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB1_7A50) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0xA);
    if c.call(super::process::process_sleep, 0xFFB1_7A90) {
        return;
    }
    kahn_taunt_c(c);
}

pub fn kahn_taunt_c(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kahn_taunt_7990(c);
    }
    c.a[9] = c.movi(0x18);
    if c.call(super::obj::char_anim_skip, 0xFFB1_7AF0) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFB1_7B20) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_7B30, 0xFF9B_B540);  // anim_play
}

pub fn kahn_taunt_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x10);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB1_7C10) {  // random_range
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    super::pstk_call(c, 0xFFB1_7C20, 0xFFB2_4DA0);  // cpu_stance_wait
}

pub fn kahn_taunt_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// opponent grounded: boss_attack_2; else anim 30004h (sound 2)
pub fn boss_attack_vs_air(c: &mut Ctx) {
    if c.call(super::obj::opp_grounded, 0xFFB1_9400) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_9EB0);  // boss_attack_2
    }
    boss_attack_vs_air_b(c);
}

pub fn boss_attack_vs_air_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if super::call_ptr(c, 0xFFB2_0C80, 0xFFB1_9450) {  // char_sound_jmp3
        return;
    }
    if c.call(super::input::draw_behind, 0xFFB1_9480) {
        return;
    }
    if super::call_ptr(c, 0xFFA2_7E50, 0xFFB1_94B0) {  // opp_set_idle
        return;
    }
    if c.call(super::obj::opp_stop, 0xFFB1_94E0) {
        return;
    }
    c.a[9] = c.movi(0x0003_0004);
    super::pstk_call(c, 0xFFB1_9510, 0xFF9B_B100);  // char_anim_play
}

/// unhittable hop at the opponent (yvel -4, xvel A.0, anim 14h), attack 5 (seen)
pub fn kahn_leap(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFFB1_6FA0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFB1_6FE0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::char_sound, 0xFFB1_7020) {
        return;
    }
    if c.call(super::obj::flags_set_unhittable, 0xFFB1_7050) {
        return;
    }
    c.a[9] = c.movk(0x14);
    if c.call(super::obj::char_anim, 0xFFB1_7090) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFB1_70C0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFB1_7110) {
        return;
    }
    kahn_leap_b(c);
}

pub fn kahn_leap_b(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFB1_7140) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFB1_7190) {
        return;
    }
    kahn_leap_c(c);
}

pub fn kahn_leap_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFFB1_71D0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::combo::spawn_misc_proc, 0xFFB1_7210) {
        return;
    }
    c.a[1] = c.movi(0xFFFC_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    c.a[0] = c.movi(0x000A_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFB1_72C0) {
        return;
    }
    c.a[11] = c.movi(0x10);
    c.a[10] = c.movk(0x4);
    kahn_leap_72f0(c);
}

fn kahn_leap_72f0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB1_7340) {
        return;
    }
    kahn_leap_d(c);
}

pub fn kahn_leap_d(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB1_7370) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kahn_leap_7510(c);
    }
    c.a[10] = c.movk(0x1);
    c.a[0] = c.movk(0x5);
    if c.call(super::hit::attack_check, 0xFFB1_73D0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return kahn_leap_7510(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFB1_7410) {
        return;
    }
    c.a[9] = c.movk(0x14);
    if c.call(super::obj::char_anim, 0xFFB1_7450) {
        return;
    }
    if c.call(super::misc::anim_last_frame, 0xFFB1_7480) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFB1_74B0) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(super::process::process_sleep, 0xFFB1_7500) {
        return;
    }
    kahn_leap_e(c);
}

pub fn kahn_leap_e(c: &mut Ctx) {
    kahn_leap_g(c);
}

fn kahn_leap_7510(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return kahn_leap_72f0(c);
    }
    if c.call(super::obj::flags_clr_unhittable, 0xFFB1_7560) {
        return;
    }
    if c.call(super::obj::facing_opponent, 0xFFB1_7590) {
        return;
    }
    if c.cc(Cc::Hs) {
        return kahn_leap_76d0(c);
    }
    c.a[11] = c.movk(0x8);
    kahn_leap_75b0(c);
}

fn kahn_leap_75b0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.abs(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 0x2);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[2] = c.mov(c.a[0]);
    c.a[2] = c.sra(c.a[2], 0x3);
    c.a[0] = c.sub(c.a[0], c.a[2]);
    if c.call(super::obj::set_xvel_toward, 0xFFB1_7670) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB1_76C0) {
        return;
    }
    kahn_leap_f(c);
}

pub fn kahn_leap_f(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return kahn_leap_75b0(c);
    }
    kahn_leap_76d0(c);
}

fn kahn_leap_76d0(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFB1_7700) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFB1_7750) {
        return;
    }
    kahn_leap_g(c);
}

pub fn kahn_leap_g(c: &mut Ctx) {
    c.a[9] = c.movk(0x14);
    if c.call(super::obj::char_anim_skip, 0xFFB1_7790) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFB1_77C0) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_8630);  // boss_grab_victim
}

pub fn kahn_leap_h(c: &mut Ctx) {
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_7820);
    return super::cpu::jump_random_inline(c);
}

/// distance bands 60h / 90h / E0h, random lists of kahn_* moves
pub fn kahn_think(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_BF20, 0xFFB1_5420) {  // kahn_chance_4B
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_77F0);
    }
    if c.call(super::obj::x_distance, 0xFFB1_5460) {
        return;
    }
    c.cmp(c.a[3], 0x60);
    if c.cc(Cc::Lo) {
        return kahn_think_5830(c);
    }
    c.cmp(c.a[3], 0x90);
    if c.cc(Cc::Lo) {
        return kahn_think_5c00(c);
    }
    c.cmp(c.a[3], 0xE0);
    if c.cc(Cc::Lo) {
        return kahn_think_5990(c);
    }
    c.a[0] = c.movi(0xC8);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_5540) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_6200);
    }
    c.a[10] = c.movi(0x100);
    c.a[11] = c.movi(0xE0);
    super::pstk_call(c, 0xFFB1_55A0, 0xFFB2_2890);  // cpu_walk_to
}

pub fn kahn_think_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F4);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_5660) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return kahn_think_5990(c);
    }
    c.a[10] = c.movi(0x100);
    c.a[11] = c.movi(0x90);
    super::pstk_call(c, 0xFFB1_56B0, 0xFFB2_2890);  // cpu_walk_to
}

pub fn kahn_think_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F4);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_5770) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return kahn_think_5c00(c);
    }
    c.a[10] = c.movi(0x100);
    c.a[11] = c.movi(0x60);
    super::pstk_call(c, 0xFFB1_57C0, 0xFFB2_2890);  // cpu_walk_to
}

fn kahn_think_5830(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_0960, 0xFFB1_5850) {  // boss_opp_cornered
        return;
    }
    if c.cc(Cc::Hs) {
        return kahn_think_58d0(c);
    }
    c.a[0] = c.movi(0x2BC);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_58B0) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_8300);  // cpu_back_off
    }
    kahn_think_58d0(c);
}

fn kahn_think_58d0(c: &mut Ctx) {
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_5900);
    return super::cpu::jump_random_inline(c);
}

fn kahn_think_5990(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5180, 0xFFB1_59C0) {  // opp_wins
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Ne) {
        return kahn_think_5aa0(c);
    }
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_5A10);
    return super::cpu::jump_random_inline(c);
}

fn kahn_think_5aa0(c: &mut Ctx) {
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_5AD0);
    return super::cpu::jump_random_inline(c);
}

fn kahn_think_5c00(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_5180, 0xFFB1_5C30) {  // opp_wins
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Ne) {
        return kahn_think_5d10(c);
    }
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_5C80);
    return super::cpu::jump_random_inline(c);
}

fn kahn_think_5d10(c: &mut Ctx) {
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_5D40);
    return super::cpu::jump_random_inline(c);
}

/// walks in at 8.0 (anim 19h), attack 3 each frame until it hits (seen, Kahn fight)
pub fn kahn_charge(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFFB1_6890) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFB1_68D0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::char_sound, 0xFFB1_6910) {
        return;
    }
    c.a[9] = c.movk(0x19);
    if c.call(super::obj::char_anim, 0xFFB1_6950) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if c.call(super::anim::anim_set_rate, 0xFFB1_6990) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::combo::spawn_misc_proc, 0xFFB1_69D0) {
        return;
    }
    c.a[0] = c.movi(0x0008_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFB1_6A30) {
        return;
    }
    c.a[11] = c.movi(0x14);
    c.a[10] = c.movk(0x6);
    kahn_charge_6a60(c);
}

fn kahn_charge_6a60(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB1_6AB0) {
        return;
    }
    kahn_charge_b(c);
}

pub fn kahn_charge_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB1_6AE0) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kahn_charge_6c80(c);
    }
    c.a[10] = c.movk(0x1);
    c.a[0] = c.movk(0x3);
    if c.call(super::hit::attack_check, 0xFFB1_6B40) {
        return;
    }
    if c.cc(Cc::Hs) {
        return kahn_charge_6c80(c);
    }
    if c.call(super::obj::fighter_stop, 0xFFB1_6B80) {
        return;
    }
    c.a[9] = c.movk(0x19);
    if c.call(super::obj::char_anim, 0xFFB1_6BC0) {
        return;
    }
    if c.call(super::misc::anim_last_frame, 0xFFB1_6BF0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFB1_6C20) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFB1_6C70) {
        return;
    }
    kahn_charge_c(c);
}

pub fn kahn_charge_c(c: &mut Ctx) {
    kahn_charge_e(c);
}

fn kahn_charge_6c80(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return kahn_charge_6a60(c);
    }
    if c.call(super::obj::facing_opponent, 0xFFB1_6CD0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return kahn_charge_6e10(c);
    }
    c.a[11] = c.movk(0x8);
    kahn_charge_6cf0(c);
}

fn kahn_charge_6cf0(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.abs(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 0x2);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[2] = c.mov(c.a[0]);
    c.a[2] = c.sra(c.a[2], 0x3);
    c.a[0] = c.sub(c.a[0], c.a[2]);
    if c.call(super::obj::set_xvel_toward, 0xFFB1_6DB0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB1_6E00) {
        return;
    }
    kahn_charge_d(c);
}

pub fn kahn_charge_d(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return kahn_charge_6cf0(c);
    }
    kahn_charge_6e10(c);
}

fn kahn_charge_6e10(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFB1_6E40) {
        return;
    }
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFFB1_6E90) {
        return;
    }
    kahn_charge_e(c);
}

pub fn kahn_charge_e(c: &mut Ctx) {
    c.a[9] = c.movk(0x19);
    if c.call(super::obj::char_anim_skip, 0xFFB1_6ED0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_6EE0, 0xFF9B_B540);  // anim_play
}

pub fn kahn_charge_f(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// x_distance >= A0h: 10% motaro_projectile, else boss_teleport or boss_leap_at
pub fn motaro_far_novice(c: &mut Ctx) {
    c.a[0] = c.movi(0x64);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_4670) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_4CF0);
    }
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_46B0);
    return super::cpu::jump_random_inline(c);
}

/// reaction_table 63h = hit reaction 61h: Motaro attack 1 (boss_attack_1, 30h damage): blood x2, big shake (dx ~40h)
pub fn react_motaro_attack_1(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_7EF0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFAE_7F30) {
        return;
    }
    c.a[6] = c.movk(0x1);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_7F80) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_7FC0) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_7FF0) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFAE_8050) {
        return;
    }
    c.a[0] = c.movi(0x0008_0000);
    c.a[1] = c.movi(0xFFF8_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_8110, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_motaro_attack_1_b(c: &mut Ctx) {
    if c.call(super::react::shake_6_6, 0xFFAE_81A0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    c.a[10] = c.movk(0x1);
    super::pstk_call(c, 0xFFAE_81C0, 0xFFAF_21A0);  // anim_play_repeat
}

pub fn react_motaro_attack_1_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFAE_8280) {
        return;
    }
    react_motaro_attack_1_d(c);
}

pub fn react_motaro_attack_1_d(c: &mut Ctx) {
    if c.call(super::react::react_stop_if_over, 0xFFAE_82A0) {
        return;
    }
    if c.call(super::human::round_end_jump, 0xFFAE_82D0) {
        return;
    }
    c.a[9] = c.movi(0x0004_0021);
    super::pstk_call(c, 0xFFAE_8300, 0xFF9B_B100);  // char_anim_play
}

pub fn react_motaro_attack_1_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_2300);
}

pub fn react_motaro_attack_1_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x620);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movi(0x25);
    if c.call(super::obj::char_anim, 0xFFAE_8420) {
        return;
    }
    c.a[0] = c.movi(0x0005_0010);
    super::pstk_call(c, 0xFFAE_8450, 0xFF9B_B840);  // anim_play_n
}

pub fn react_motaro_attack_1_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_2300);
}

/// anim 11h, sound 1, attack id 1
pub fn boss_attack_1(c: &mut Ctx) {
    c.a[9] = c.movi(0x11);
    if c.call(super::obj::char_anim, 0xFFB1_8F30) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if super::call_ptr(c, 0xFFB2_0C80, 0xFFB1_8F60) {  // char_sound_jmp3
        return;
    }
    if c.call(super::obj::facing_opponent, 0xFFB1_8F90) {
        return;
    }
    if c.cc(Cc::Hs) {
        return boss_attack_1_9040(c);
    }
    c.a[0] = c.movk(0x1);
    super::pstk_call(c, 0xFFB1_8FB0, 0xFF9B_B540);  // anim_play
}

pub fn boss_attack_1_b(c: &mut Ctx) {
    c.a[9] = c.sub(c.a[9], 0x80);
    boss_attack_1_9040(c);
}

fn boss_attack_1_9040(c: &mut Ctx) {
    if c.call(super::obj::anim_skip_segment, 0xFFB1_9070) {
        return;
    }
    c.a[0] = c.movk(0x2);
    super::pstk_call(c, 0xFFB1_9080, 0xFF9B_B540);  // anim_play
}

pub fn boss_attack_1_c(c: &mut Ctx) {
    c.a[10] = c.movk(0x4);
    boss_attack_1_9100(c);
}

fn boss_attack_1_9100(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::hit::attack_check, 0xFFB1_9140) {
        return;
    }
    if c.cc(Cc::Lo) {
        return boss_attack_1_9370(c);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB1_91A0) {
        return;
    }
    boss_attack_1_d(c);
}

pub fn boss_attack_1_d(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return boss_attack_1_9100(c);
    }
    boss_attack_1_91b0(c);
}

fn boss_attack_1_91b0(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_91C0, 0xFF9B_B540);  // anim_play
}

pub fn boss_attack_1_e(c: &mut Ctx) {
    if c.call(super::obj::facing_opponent, 0xFFB1_9260) {
        return;
    }
    if c.cc(Cc::Lo) {
        return boss_attack_1_9310(c);
    }
    c.a[9] = c.movi(0x0003_0011);
    super::pstk_call(c, 0xFFB1_92A0, 0xFF9B_B100);  // char_anim_play
}

fn boss_attack_1_9310(c: &mut Ctx) {
    c.a[9] = c.clr();
    if c.call(super::fighter::char_anim_at, 0xFFB1_9350) {
        return;
    }
    super::jump_ptr(c, 0xFFB2_0B00);
}

fn boss_attack_1_9370(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFFB1_93C0) {
        return;
    }
    boss_attack_1_f(c);
}

pub fn boss_attack_1_f(c: &mut Ctx) {
    boss_attack_1_91b0(c);
}

/// sound 27h, unhittable, anim 5: vanishes, reappears at the opponent (facing it
pub fn boss_teleport(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFFB1_4F70) {
        return;
    }
    c.a[0] = c.movi(0x27);
    if c.call(super::sound::sound_call, 0xFFB1_4FC0) {
        return;
    }
    if c.call(super::obj::flags_set_unhittable, 0xFFB1_4FF0) {
        return;
    }
    c.a[9] = c.movk(0x5);
    if c.call(super::obj::char_anim, 0xFFB1_5030) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_5040, 0xFF9B_B540);  // anim_play
}

pub fn boss_grab_hit(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    if c.call(super::obj::opp_nudge, 0xFFB1_9E20) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFB1_9E50) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFB1_9EA0) {
        return;
    }
    boss_grab_hit_b(c);
}

pub fn boss_grab_hit_b(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

/// reaction_table 67h = hit reaction 65h: Kahn attack 5 (kahn_leap): blood x2, knocked back 6.0 up -6
pub fn react_kahn_leap(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    c.a[5] = c.clr();
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_7AD0) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_7B10) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFAE_7B50) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_7B90) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFAE_7BC0) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFAE_7C20) {
        return;
    }
    c.a[0] = c.movi(0x0006_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFAE_7CE0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn react_kahn_leap_b(c: &mut Ctx) {
    if c.call(super::react::shake_6_6, 0xFFAE_7D70) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAE_7DC0) {
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFAE_7DD0, 0xFF9B_B540);  // anim_play
}

pub fn react_kahn_leap_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFAE_7E90) {
        return;
    }
    react_kahn_leap_d(c);
}

pub fn react_kahn_leap_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_14B0);
}

/// move_table_3 1Dh (kahn_think via FFB16200): anim 17h, a side proc flies at A.0
pub fn kahn_projectile(c: &mut Ctx) {
    c.a[10] = c.clr();
    if c.call(super::misc::move_begin_flip, 0xFFAA_4600) {
        return;
    }
    c.a[9] = c.movi(0x0003_0024);
    super::pstk_call(c, 0xFFAA_4630, 0xFF9B_B100);  // char_anim_play
}

pub fn kahn_projectile_b(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[9]);
    c.a[0] = c.movk(0x1);
    if c.call(super::sound::char_sound, 0xFFAA_46F0) {
        return;
    }
    c.a[9] = c.movi(0x17);
    if c.call(super::obj::char_anim, 0xFFAA_4740) {
        return;
    }
    if c.call(super::spear::attached_obj_create, 0xFFAA_4760) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objlist::obj_insert, 0xFFAA_47A0) {
        return;
    }
    c.a[5] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xFFFF_FFEC);
    c.a[1] = c.movi(0xFFFF_FFFA);
    if c.call(super::spear::obj_nudge_a5, 0xFFAA_4820) {
        return;
    }
    c.a[7] = c.movi(0xFFAA_4980);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_4870) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(super::process::process_sleep, 0xFFAA_48C0) {
        return;
    }
    kahn_projectile_c(c);
}

pub fn kahn_projectile_c(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[11]);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAA_48E0, 0xFF9B_B540);  // anim_play
}

pub fn kahn_projectile_d(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_4970);
}

/// sound 2, anim 1Ah: within E0h a low hop (yvel -3), farther yvel -7, x 10 toward
pub fn boss_leap_at(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    if super::call_ptr(c, 0xFFB2_0C80, 0xFFB1_8700) {  // char_sound_jmp3
        return;
    }
    if c.call(super::obj::x_distance, 0xFFB1_8720) {
        return;
    }
    c.cmp(c.a[0], 0xE0);
    c.a[9] = c.movi(0x1A);
    if c.cc(Cc::Lo) {
        return boss_leap_at_87e0(c);
    }
    c.a[0] = c.movi(0xFFF6_0000);
    c.a[1] = c.movi(0xFFF9_0000);
    boss_leap_at_c(c);
}

fn boss_leap_at_87e0(c: &mut Ctx) {
    if c.call(super::obj::char_anim, 0xFFB1_8810) {
        return;
    }
    c.a[0] = c.movi(0x0002_0003);
    super::pstk_call(c, 0xFFB1_8840, 0xFF9B_B840);  // anim_play_n
}

pub fn boss_leap_at_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movi(0x0007_0000);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.neg(c.a[1]);
    c.a[0] = c.movi(0xFFF6_0000);
    boss_leap_at_c(c);
}

pub fn boss_leap_at_c(c: &mut Ctx) {
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFB1_89A0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn boss_leap_at_d(c: &mut Ctx) {
    if c.call(super::react::shake_6_6, 0xFFB1_8A40) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    if c.call(super::obj::char_anim_skip, 0xFFB1_8A90) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_8AA0, 0xFF9B_B540);  // anim_play
}

pub fn boss_leap_at_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

pub fn boss_leap_at_f(c: &mut Ctx) {
    if c.call(super::human::round_end_jump, 0xFFB1_8B60) {
        return;
    }
    super::pstk_call(c, 0xFFB1_8B60, 0xFFB1_8BF0);  // boss_hop_back
}

pub fn boss_leap_at_g(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// corner_pushback 2, shake 6/6, knocked back 4.0, anim 20h
pub fn motaro_react_kombo_10(c: &mut Ctx) {
    c.a[1] = c.movk(0x2);
    if c.call(super::misc::corner_pushback, 0xFFB1_F690) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFB1_F6F0) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFB1_F720) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFB1_F780) {
        return;
    }
    c.a[9] = c.movi(0x0003_0020);
    super::pstk_call(c, 0xFFB1_F7B0, 0xFF9B_B100);  // char_anim_play
}

/// reaction_table 65h = hit reaction 63h: Kahn attack 2 (kahn_attack_2): boss override 1, in the air react_motaro_attack_1
pub fn react_kahn_attack_2(c: &mut Ctx) {
    c.a[6] = c.movk(0x1);
    c.a[5] = c.movi(0xFFAE_7EB0);
    c.a[7] = c.clr();
    if c.call(super::react::hit_react_begin, 0xFFAE_7790) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::opp_char_sound, 0xFFAE_77D0) {
        return;
    }
    c.a[0] = c.movk(0x9);
    if c.call(super::sound::sound_group_pick, 0xFFAE_7810) {
        return;
    }
    c.a[11] = c.movi(0x000A_000A);
    if c.call(super::attack::shake_screen, 0xFFAE_7870) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if c.call(super::react::blood_effect, 0xFFAE_78B0) {
        return;
    }
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFAE_78F0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_7950) {
        return;
    }
    c.a[9] = c.movi(0x0004_0020);
    super::pstk_call(c, 0xFFAE_7980, 0xFF9B_B100);  // char_anim_play
}

pub fn react_kahn_attack_2_b(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFAE_7A20) {
        return;
    }
    c.a[0] = c.movi(0x620);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    super::jump_ptr(c, 0xFFAE_8390);
}

/// stance for A10 = C0h ticks (or 30h-5Fh), turn to face, back to think
pub fn boss_wait(c: &mut Ctx) {
    c.a[10] = c.movi(0xC0);
    if super::call_ptr(c, 0xFFB1_C1D0, 0xFFB1_6000) {  // cpu_far_ahead
        return;
    }
    if c.cc(Cc::Lo) {
        return boss_wait_6090(c);
    }
    boss_wait_b(c);
}

pub fn boss_wait_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    c.a[1] = c.movi(0x30);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB1_6080) {  // random_range
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    boss_wait_6090(c);
}

fn boss_wait_6090(c: &mut Ctx) {
    if c.call(super::input::fighter_stance, 0xFFB1_60C0) {
        return;
    }
    boss_wait_60c0(c);
}

fn boss_wait_60c0(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB1_60F0) {
        return;
    }
    if c.call(super::human::round_end_jump, 0xFFB1_6120) {
        return;
    }
    if c.call(super::obj::facing_opponent, 0xFFB1_6150) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_7B00);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB1_61D0) {
        return;
    }
    boss_wait_c(c);
}

pub fn boss_wait_c(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return boss_wait_60c0(c);
    }
    super::jump_ptr(c, 0xFFB2_0B00);
}

pub fn boss_wait_d(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFB1_6240) {
        return;
    }
    c.a[0] = c.movi(0x1D);
    super::pstk_call(c, 0xFFB1_6260, 0xFFA9_C540);  // move_dispatch_3
}

pub fn boss_wait_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// move_table_3 1Fh (motaro_think via FFB14CF0): anim 6, side proc at A.0
pub fn motaro_projectile(c: &mut Ctx) {
    c.a[10] = c.clr();
    if c.call(super::misc::move_begin_flip, 0xFFAA_4150) {
        return;
    }
    c.a[9] = c.movk(0x6);
    if c.call(super::obj::char_anim, 0xFFAA_4190) {
        return;
    }
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFFAA_41A0, 0xFF9B_B540);  // anim_play
}

pub fn motaro_projectile_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFAA_4260) {
        return;
    }
    motaro_projectile_c(c);
}

pub fn motaro_projectile_c(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[9]);
    if c.call(super::obj::anim_skip_segment, 0xFFAA_42A0) {
        return;
    }
    c.a[0] = c.movk(0x5);
    if c.call(super::misc::char_sound_stub, 0xFFAA_42D0) {
        return;
    }
    c.a[7] = c.movi(0xFFAA_43F0);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_4320) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFFAA_4350, 0xFF9B_B540);  // anim_play
}

pub fn motaro_projectile_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}

/// --at: every decision in the Motaro fights (also Kahn's unused 0Ah-0Fh)
pub fn motaro_think(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_0960, 0xFFB1_40B0) {  // boss_opp_cornered
        return;
    }
    if c.cc(Cc::Hs) {
        return motaro_think_b(c);
    }
    c.a[0] = c.movi(0x12C);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_4110) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_5E30);  // boss_taunt
    }
    c.a[0] = c.movi(0x320);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_4180) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_8300);  // cpu_back_off
    }
    motaro_think_b(c);
}

pub fn motaro_think_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_0860, 0xFFB1_41C0) {  // boss_opp_mid_ground
        return;
    }
    if c.cc(Cc::Hs) {
        return motaro_think_4240(c);
    }
    c.a[0] = c.movi(0x12C);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_4220) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_7CB0);  // boss_mid_attack
    }
    motaro_think_4240(c);
}

fn motaro_think_4240(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB1_4260) {
        return;
    }
    c.cmp(c.a[3], 0xA0);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_4700);  // motaro_close
    }
    c.a[0] = c.movi(0xC8);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_42E0) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return motaro_think_4350(c);
    }
    c.a[0] = c.movi(0xFFB1_43D0);
    if super::call_ptr(c, 0xFFB2_0A60, 0xFFB1_4340) {  // cpu_level_long
        return;
    }
    c.jump = Some(c.a[0]);
}

fn motaro_think_4350(c: &mut Ctx) {
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_4380);
    return super::cpu::jump_random_inline(c);
}

/// 0-2Ah except 14h (FFB1B6D0)
pub fn kahn_vs_0xx(c: &mut Ctx) {
    c.a[0] = c.movi(0x320);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_B7B0) {  // random_permille
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if super::call_ptr(c, 0xFFB1_C130, 0xFFB1_B7F0) {  // kahn_chance_vs2
        return;
    }
    if c.cc(Cc::Hs) {
        return kahn_vs_0xx_b890(c);
    }
    if c.call(super::obj::x_distance, 0xFFB1_B830) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_6860);  // kahn_charge
    }
    super::jump_ptr(c, 0xFFB1_6200);
}

fn kahn_vs_0xx_b890(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB1_B8C0) {
        return;
    }
    super::pstk_call(c, 0xFFB1_B8C0, 0xFFAC_A170);  // block_begin
}

pub fn kahn_vs_0xx_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB1_B930, 0xFFB3_30C0);  // cpu_wait_projectile
}

pub fn kahn_vs_0xx_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB1_B9A0, 0xFFB3_3300);  // cpu_projectile_track
}

pub fn kahn_vs_0xx_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// grounded: grunt, shake 6/6, knocked back 6.0, anim 20h, stance 10h..1Fh frames (seen: tools/inputs/moves/motaro_tele_upper, P2 poked to the boss)
pub fn motaro_react_tele_upper(c: &mut Ctx) {
    if c.call(super::obj::fighter_grounded, 0xFFB1_EAC0) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_E940);  // boss_react_air
    }
    if c.call(super::react::pick_random_inline2, 0xFFB1_EB00) {
        return;
    }
    c.a[0] = c.movi(0x0003_0002);
    if c.call(super::sound::char_sound_random, 0xFFB1_EB60) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFB1_EBC0) {
        return;
    }
    c.a[0] = c.movi(0x0006_0000);
    if c.call(super::obj::set_xvel_back, 0xFFB1_EC20) {
        return;
    }
    c.a[9] = c.movi(0x0004_0020);
    super::pstk_call(c, 0xFFB1_EC50, 0xFF9B_B100);  // char_anim_play
}

pub fn motaro_react_tele_upper_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x10);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB1_ED30) {  // random_range
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    super::pstk_call(c, 0xFFB1_ED40, 0xFFB2_4DA0);  // cpu_stance_wait
}

pub fn motaro_react_tele_upper_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// grounded: knocked back 1.0, anim 1Ch; in the air boss_react_air
pub fn motaro_react_kombo(c: &mut Ctx) {
    if c.call(super::obj::fighter_grounded, 0xFFB1_F110) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_E940);  // boss_react_air
    }
    if c.call(super::react::pick_random_inline2, 0xFFB1_F150) {
        return;
    }
    c.a[0] = c.movi(0x0001_0000);
    if c.call(super::obj::set_xvel_back, 0xFFB1_F1B0) {
        return;
    }
    c.a[9] = c.movi(0x1C);
    if c.call(super::obj::char_anim, 0xFFB1_F200) {
        return;
    }
    c.a[0] = c.movi(0x0003_0002);
    super::pstk_call(c, 0xFFB1_F230, 0xFF9B_B840);  // anim_play_n
}

pub fn motaro_react_kombo_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFB1_F2F0) {
        return;
    }
    motaro_react_kombo_c(c);
}

pub fn motaro_react_kombo_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_F300, 0xFF9B_B540);  // anim_play
}

pub fn motaro_react_kombo_d(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x390, 0);
    c.cmp(c.a[0], 0x3);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_0B00);
    }
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_F400);
    return super::cpu::jump_random_inline(c);
}

/// anim 1Ah, then jumps away (x 1, yvel -6, FFB18D10)
pub fn boss_hop_back(c: &mut Ctx) {
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFFB2_0C80, 0xFFB1_8C20) {  // char_sound_jmp3
        return;
    }
    c.a[9] = c.movi(0x1A);
    if c.call(super::obj::char_anim, 0xFFB1_8C70) {
        return;
    }
    c.a[0] = c.movi(0x0002_0003);
    super::pstk_call(c, 0xFFB1_8CA0, 0xFF9B_B840);  // anim_play_n
}

pub fn boss_hop_back_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0001_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(0x4);
    super::pstk_call(c, 0xFFB1_8DB0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn boss_hop_back_c(c: &mut Ctx) {
    if c.call(super::react::shake_6_6, 0xFFB1_8E50) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    if c.call(super::obj::char_anim_skip, 0xFFB1_8EA0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::jump_ptr(c, 0xFF9B_B540);  // anim_play
}

/// both bosses: grounded: grunt, knocked back 4.0, anim 1Ch; in the air boss_react_air (seen: tools/inputs/moves/motaro_dash, kahn_dash, P2 poked to the boss)
pub fn boss_react_dash(c: &mut Ctx) {
    if c.call(super::obj::fighter_grounded, 0xFFB1_EE00) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_E940);  // boss_react_air
    }
    if c.call(super::react::pick_random_inline2, 0xFFB1_EE40) {
        return;
    }
    c.a[0] = c.movi(0x0003_0002);
    if c.call(super::sound::char_sound_random, 0xFFB1_EEA0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFB1_EF00) {
        return;
    }
    c.a[9] = c.movi(0x1C);
    if c.call(super::obj::char_anim, 0xFFB1_EF50) {
        return;
    }
    c.a[0] = c.movi(0x0003_0002);
    super::pstk_call(c, 0xFFB1_EF80, 0xFF9B_B840);  // anim_play_n
}

pub fn boss_react_dash_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFB1_F040) {
        return;
    }
    boss_react_dash_c(c);
}

pub fn boss_react_dash_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_F050, 0xFF9B_B540);  // anim_play
}

pub fn boss_react_dash_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// grounded: knocked back 3.0, anim 1Ch (in the air: kahn_react_knock_up)
pub fn kahn_react_kombo(c: &mut Ctx) {
    if c.call(super::react::pick_random_inline2, 0xFFB2_0560) {
        return;
    }
    if super::call_ptr(c, 0xFFB2_07F0, 0xFFB2_0580) {  // kahn_air_check
        return;
    }
    kahn_react_kombo_b(c);
}

pub fn kahn_react_kombo_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::sound_group_pick, 0xFFB2_05C0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    if c.call(super::obj::set_xvel_back, 0xFFB2_0620) {
        return;
    }
    c.a[9] = c.movi(0x1C);
    if c.call(super::obj::char_anim, 0xFFB2_0670) {
        return;
    }
    c.a[0] = c.movi(0x0003_0002);
    super::pstk_call(c, 0xFFB2_06A0, 0xFF9B_B840);  // anim_play_n
}

pub fn kahn_react_kombo_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFB2_0760) {
        return;
    }
    kahn_react_kombo_d(c);
}

pub fn kahn_react_kombo_d(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB2_0770, 0xFF9B_B540);  // anim_play
}

pub fn kahn_react_kombo_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// grunt, shake 6/6, knocked back 5.0, anim 20h, stance 10h..1Fh frames (seen: tools/inputs/moves/motaro_jump_kick, P2 poked to the boss)
pub fn motaro_react_jump_kick(c: &mut Ctx) {
    if c.call(super::react::pick_random_inline2, 0xFFB1_E670) {
        return;
    }
    c.a[0] = c.movi(0x0003_0002);
    if c.call(super::sound::char_sound_random, 0xFFB1_E6D0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFB1_E730) {
        return;
    }
    c.a[0] = c.movi(0x0005_0000);
    if c.call(super::obj::set_xvel_back, 0xFFB1_E790) {
        return;
    }
    c.a[9] = c.movi(0x0004_0020);
    super::pstk_call(c, 0xFFB1_E7C0, 0xFF9B_B100);  // char_anim_play
}

pub fn motaro_react_jump_kick_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x10);
    if super::call_ptr(c, 0xFF9A_F680, 0xFFB1_E8A0) {  // random_range
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    super::pstk_call(c, 0xFFB1_E8B0, 0xFFB2_4DA0);  // cpu_stance_wait
}

pub fn motaro_react_jump_kick_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// kahn_projectile's process: forward 10.0, projectile_fly 4; on a hit misc proc 5 (+60h, +40h), projectile_end
pub fn kahn_proj_fly(c: &mut Ctx) {
    c.a[1] = c.movk(0x3);
    c.a[0] = c.movi(0x000A_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_49E0) {
        return;
    }
    c.a[11] = c.movk(0x4);
    super::pstk_call(c, 0xFFAA_49F0, 0xFFAB_4A20);  // projectile_fly
}

pub fn kahn_proj_fly_b(c: &mut Ctx) {
    c.a[7] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.movi(0x60);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_4AE0) {
        return;
    }
    c.a[10] = c.ld(c.a[8] + 0x90, 0);
    c.st_(c.a[8] + 0x90, 0, c.a[7]);
    c.a[11] = c.ld(c.a[8] + 0xB0, 0);
    c.a[11] = c.add(c.a[11], 0x40);
    c.a[0] = c.movk(0x5);
    if c.call(super::combo::spawn_misc_proc, 0xFFAA_4BA0) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
}

/// 620h: hit by a boss blow (react_motaro_attack_1 / react_kahn_attack_2)
pub fn kahn_vs_boss_hit(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F4);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_BC90) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    c.a[0] = c.movi(0x190);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_BD00) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_5E30);  // boss_taunt
    }
    c.a[10] = c.movi(0xC0);
    c.a[11] = c.movi(0xFFB1_BE90);
    super::pstk_call(c, 0xFFB1_BD70, 0xFFB2_5120);  // cpu_wait_until_2
}

pub fn kahn_vs_boss_hit_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    super::pstk_call(c, 0xFFB1_BE00, 0xFFB2_4DA0);  // cpu_stance_wait
}

pub fn kahn_vs_boss_hit_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// reaction_table 66h = hit reaction 64h: Kahn attacks 3 (kahn_charge) and 4: sound group 2, shake 60006h, override 6, pushed back 5.0, anim 30020h; ran
pub fn react_kahn_charge(c: &mut Ctx) {
    if c.call(super::react::pick_random_inline2, 0xFFAE_D320) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFAE_D360) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFAE_D3C0) {
        return;
    }
    c.a[6] = c.movk(0x6);
    c.a[7] = c.clr();
    c.a[5] = c.movi(0xFFAE_C030);
    if c.call(super::react::hit_react_begin, 0xFFAE_D430) {
        return;
    }
    c.a[0] = c.movi(0x0005_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_D490) {
        return;
    }
    c.a[9] = c.movi(0x0003_0020);
    super::pstk_call(c, 0xFFAE_D4C0, 0xFF9B_B100);  // char_anim_play
}

pub fn react_kahn_charge_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_2300);
}

/// blood_effect 1, shake 6/6, knocked up (x 2.0, yvel -0Ch), then FFAF1220 (seen: tools/inputs/moves/kahn_tele_upper, P2 poked to the boss)
pub fn kahn_react_tele_upper(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if c.call(super::react::blood_effect, 0xFFB1_FCD0) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFB1_FD30) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFB1_FD60) {
        return;
    }
    c.a[0] = c.movk(0x2);
    if c.call(super::sound::sound_group_pick, 0xFFB1_FDA0) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    c.a[1] = c.movi(0xFFF4_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFB1_FE50, 0xFF9B_41E0);  // fighter_jump0
}

pub fn kahn_react_tele_upper_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1220);
}

/// override 3 (react_jade_df_lk): shake 6/6, then kahn_react_knock_up (seen: moves/jade_kahn)
pub fn kahn_react_shadow_kick(c: &mut Ctx) {
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFB2_0330) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFB2_0360) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::sound_group_pick, 0xFFB2_03A0) {
        return;
    }
    super::jump_ptr(c, 0xFFB2_03A0);  // kahn_react_knock_up
}

/// 62Fh: the end of Sheeva D U
pub fn motaro_vs_sheeva_du_end(c: &mut Ctx) {
    c.a[0] = c.movi(0x2EE);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_DA80) {  // random_permille
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if c.call(super::obj::x_distance, 0xFFB1_DAD0) {
        return;
    }
    c.cmp(c.a[3], 0x90);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if c.call(super::obj::x_distance, 0xFFB1_DB40) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB1_8EE0);  // boss_attack_1
    }
    c.a[10] = c.movk(0x8);
    motaro_vs_sheeva_du_end_db90(c);
}

fn motaro_vs_sheeva_du_end_db90(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFB1_DBE0) {
        return;
    }
    motaro_vs_sheeva_du_end_b(c);
}

pub fn motaro_vs_sheeva_du_end_b(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB1_DC10) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return motaro_vs_sheeva_du_end_db90(c);
    }
    c.a[0] = c.ld(0x0105_B950, 1);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_93D0);  // boss_attack_vs_air
    }
    super::jump_ptr(c, 0xFFB1_9EB0);  // boss_attack_2
}

/// random_permille 15Eh (kahn_taunt, motaro_vs_jump_in)
pub fn boss_chance_35(c: &mut Ctx) {
    c.a[0] = c.movi(0x15E);
    super::jump_ptr(c, 0xFF96_A770);  // random_permille
}

pub fn boss_chance_35_b(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFFB1_E4C0) {
        return;
    }
    super::pstk_call(c, 0xFFB1_E4C0, 0xFFAC_A170);  // block_begin
}

pub fn boss_chance_35_c(c: &mut Ctx) {
    c.a[10] = c.movi(0x40);
    super::pstk_call(c, 0xFFB1_E550, 0xFFB2_74D0);  // cpu_block_hold
}

pub fn boss_chance_35_d(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB1_E5E0) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_93D0);  // boss_attack_vs_air
    }
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// do_attack anim 1Ah, attack id 2
pub fn kahn_attack_2(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFFB1_6320) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFB1_6360) {
        return;
    }
    c.a[9] = c.movi(0x1A);
    c.a[11] = c.movk(0x2);
    c.a[0] = c.movk(0x1);
    c.a[10] = c.movk(0x2);
    c.a[1] = c.clr();
    super::pstk_call(c, 0xFFB1_63C0, 0xFFAF_EFE0);  // do_attack
}

pub fn kahn_attack_2_b(c: &mut Ctx) {
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB1_A090);
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::process::process_sleep, 0xFFB1_64A0) {
        return;
    }
    kahn_attack_2_c(c);
}

pub fn kahn_attack_2_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB1_A090);
}

/// do_attack anim 11h, attack id 1
pub fn kahn_attack_1(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFFB1_64F0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFB1_6530) {
        return;
    }
    c.a[9] = c.movi(0x11);
    c.a[11] = c.movk(0x1);
    c.a[0] = c.movk(0x2);
    c.a[10] = c.movk(0x2);
    c.a[1] = c.clr();
    super::pstk_call(c, 0xFFB1_6590, 0xFFAF_EFE0);  // do_attack
}

pub fn kahn_attack_1_b(c: &mut Ctx) {
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB1_A090);
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::process::process_sleep, 0xFFB1_6670) {
        return;
    }
    kahn_attack_1_c(c);
}

pub fn kahn_attack_1_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB1_A090);
}

/// do_attack anim 0Eh, attack id 0
pub fn kahn_attack_0(c: &mut Ctx) {
    if c.call(super::misc::move_begin, 0xFFB1_66C0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFB1_6700) {
        return;
    }
    c.a[9] = c.movi(0xE);
    c.a[11] = c.clr();
    c.a[0] = c.movk(0x3);
    c.a[10] = c.movk(0x1);
    c.a[1] = c.clr();
    super::pstk_call(c, 0xFFB1_6760, 0xFFAF_EFE0);  // do_attack
}

pub fn kahn_attack_0_b(c: &mut Ctx) {
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB1_A090);
    }
    c.a[0] = c.movi(0xE);
    if c.call(super::process::process_sleep, 0xFFB1_6840) {
        return;
    }
    kahn_attack_0_c(c);
}

pub fn kahn_attack_0_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB1_A090);
}

/// hit_sound_hard, shake, grounded: knocked back 4.0, anim 1Ch (in the air: kahn_react_knock_up) (seen: tools/inputs/moves/kahn_close_hp, P2 poked to the boss)
pub fn kahn_react_hit(c: &mut Ctx) {
    if c.call(super::sound::hit_sound_hard, 0xFFB2_00F0) {
        return;
    }
    c.a[11] = c.movi(0x0004_0004);
    if c.call(super::attack::shake_screen, 0xFFB2_0150) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::sound_group_pick, 0xFFB2_0190) {
        return;
    }
    if super::call_ptr(c, 0xFFB2_07F0, 0xFFB2_01B0) {  // kahn_air_check
        return;
    }
    kahn_react_hit_b(c);
}

pub fn kahn_react_hit_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFB2_0210) {
        return;
    }
    c.a[9] = c.movi(0x0004_001C);
    super::pstk_call(c, 0xFFB2_0240, 0xFF9B_B100);  // char_anim_play
}

pub fn kahn_react_hit_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// override 0 (both), 1 (Motaro): grounded: grunt (char_sound_random 3, 2), knocked back at (seen: tools/inputs/moves/motaro_close_hp, P2 poked to the boss)
pub fn boss_react_hit(c: &mut Ctx) {
    if c.call(super::obj::fighter_grounded, 0xFFB1_F480) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_E940);  // boss_react_air
    }
    if c.call(super::sound::hit_sound_hard, 0xFFB1_F4D0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0002);
    if c.call(super::sound::char_sound_random, 0xFFB1_F530) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_back, 0xFFB1_F590) {
        return;
    }
    c.a[9] = c.movi(0x0003_001C);
    super::pstk_call(c, 0xFFB1_F5C0, 0xFF9B_B100);  // char_anim_play
}

pub fn boss_react_hit_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0B00);
}

/// 60Ch: landing from a jump attack (jump_kick / jump_punch) (cpu_react's lists run into each other: 0xxh entry 2Bh+ = 1xxh, 1xxh 21h+ = 2xxh, 2xxh 20h+ = 6xxh; Motaro: 1xxh = 2xxh, 2xxh 1Ah+ / 3xxh = 6xxh; session 78)
pub fn motaro_vs_60c(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F4);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_D6A0) {  // random_permille
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if c.call(super::obj::x_distance, 0xFFB1_D6E0) {
        return;
    }
    c.cmp(c.a[3], 0x90);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    c.a[10] = c.movi(0x40);
    c.a[11] = c.movi(0xFFB2_9490);
    super::pstk_call(c, 0xFFB1_D770, 0xFFB2_5120);  // cpu_wait_until_2
}

pub fn motaro_vs_60c_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB1_9420);
}

/// motaro_projectile's process: forward 10.0, projectile_fly_with 3 (proj_cb_motaro), proj_dir_flip, projectile_end
pub fn motaro_proj_fly(c: &mut Ctx) {
    c.a[1] = c.movk(0x3);
    c.a[0] = c.movi(0x000A_0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_4450) {
        return;
    }
    c.a[11] = c.movk(0x3);
    c.a[6] = c.movi(0xFFAA_4560);
    super::pstk_call(c, 0xFFAA_4490, 0xFFAB_4A30);  // projectile_fly_with
}

pub fn motaro_proj_fly_b(c: &mut Ctx) {
    c.a[11] = c.movi(0x0);
    if c.call(super::proj::proj_dir_flip, 0xFFAA_4540) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_51E0);  // projectile_end
}

/// fighter_collapse for Kahn (kahn_table 12h): anim 3001Eh, shake_6_6, then FFB20AD0 (seen: moves/kahn_collapse)
pub fn kahn_collapse(c: &mut Ctx) {
    c.a[9] = c.movi(0x0003_001E);
    super::pstk_call(c, 0xFFB1_FB50, 0xFF9B_B100);  // char_anim_play
}

pub fn kahn_collapse_b(c: &mut Ctx) {
    if c.call(super::react::shake_6_6, 0xFFB1_FBF0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    super::pstk_call(c, 0xFFB1_FC00, 0xFF9B_B540);  // anim_play
}

pub fn kahn_collapse_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0AD0);
}

/// 200h / 201h: jump kick / jump punch
pub fn motaro_vs_jump_attack(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_C1D0, 0xFFB1_DF60) {  // cpu_far_ahead
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB3_90F0);  // cpu_react_resume
    }
    if c.call(super::cpu::opp_approaching, 0xFFB1_DFB0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return motaro_vs_jump_attack_e0a0(c);
    }
    if c.call(super::obj::x_distance, 0xFFB1_DFE0) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0B30);
    }
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_E050);
    return super::cpu::jump_random_inline(c);
}

fn motaro_vs_jump_attack_e0a0(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB1_E0C0) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
}

/// C: x_distance 80h..D0h and the opponent grounded
pub fn boss_opp_mid_ground(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB2_0880) {
        return;
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(Cc::Hi) {
        return boss_opp_mid_ground_c(c);
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(Cc::Lo) {
        return boss_opp_mid_ground_c(c);
    }
    if c.call(super::obj::opp_grounded, 0xFFB2_0910) {
        return;
    }
    if c.cc(Cc::Lo) {
        return boss_opp_mid_ground_c(c);
    }
    boss_opp_mid_ground_b(c);
}

pub fn boss_opp_mid_ground_b(c: &mut Ctx) {
    c.setc(true);
}

pub fn boss_opp_mid_ground_c(c: &mut Ctx) {
    c.setc(false);
}

/// (in the air) knocked up: x 4.0, yvel -4.0, gravity 6000h, then FFAF1370
pub fn boss_react_air(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movi(0xFFFC_0000);
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(0x5);
    c.a[9] = c.movi(0x1E);
    super::pstk_call(c, 0xFFB1_E9F0, 0xFF9B_41E0);  // fighter_jump0
}

pub fn boss_react_air_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAF_1370);
}

/// shake 6/6, grounded: FFAEE340 at 5.0 (in the air: kahn_react_knock_up)
pub fn kahn_react_kombo_10(c: &mut Ctx) {
    c.a[11] = c.movi(0x0006_0006);
    if c.call(super::attack::shake_screen, 0xFFB1_FF50) {
        return;
    }
    if c.call(super::react::pick_random_inline2, 0xFFB1_FF80) {
        return;
    }
    c.a[0] = c.movk(0x6);
    if c.call(super::sound::sound_group_pick, 0xFFB1_FFC0) {
        return;
    }
    if super::call_ptr(c, 0xFFB2_07F0, 0xFFB1_FFE0) {  // kahn_air_check
        return;
    }
    kahn_react_kombo_10_b(c);
}

pub fn kahn_react_kombo_10_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0005_0000);
    super::jump_ptr(c, 0xFFAE_E340);
}

/// 308h
pub fn motaro_vs_jump_in(c: &mut Ctx) {
    if c.call(super::cpu::opp_approaching, 0xFFB1_D950) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if super::call_ptr(c, 0xFFB1_E440, 0xFFB1_D990) {  // boss_chance_35
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if c.call(super::obj::x_distance, 0xFFB1_D9D0) {
        return;
    }
    c.cmp(c.a[3], 0x80);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    super::jump_ptr(c, 0xFFB1_9EB0);  // boss_attack_2
}

/// 105D7E0 = A0, palette A1 on both fighters, 4 frames
pub fn kahn_flash(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.st_(0x0105_D7E0, 0, c.a[0]);
    c.st_(c.a[8] + 0x150, 0, c.a[1]);
    c.st_(c.a[9] + 0x150, 0, c.a[1]);
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFF99_21D0) {
        return;
    }
    kahn_flash_b(c);
}

pub fn kahn_flash_b(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

/// every 1xxh
pub fn motaro_vs_normal(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_E370, 0xFFB1_E2E0) {  // cpu_far_chance
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if c.call(super::obj::x_distance, 0xFFB1_E320) {
        return;
    }
    c.cmp(c.a[3], 0x8A);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0B30);
    }
    super::jump_ptr(c, 0xFFB1_E490);
}

/// 1xxh except 11Ch (FFB1BAF0)
pub fn kahn_vs_normal(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_C040, 0xFFB1_BA50) {  // kahn_chance_vs
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if c.call(super::obj::x_distance, 0xFFB1_BA90) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0B30);
    }
    super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
}

/// fighter_collapse for Motaro (motaro_table 12h): anim 3001Eh, then FFB20AD0
pub fn motaro_collapse(c: &mut Ctx) {
    c.a[9] = c.movi(0x0003_001E);
    super::pstk_call(c, 0xFFB1_FA90, 0xFF9B_B100);  // char_anim_play
}

pub fn motaro_collapse_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFB2_0AD0);
}

/// 61Eh (mileena_bbd_hkhp / stryker_ff_hkbl), 622h (tele_upper_hit_chk), 627h (mileena_ff_air)
pub fn motaro_vs_61e_622_627(c: &mut Ctx) {
    c.a[0] = c.movi(0x2BC);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_DCE0) {  // random_permille
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if c.call(super::obj::x_distance, 0xFFB1_DD30) {
        return;
    }
    c.cmp(c.a[3], 0x90);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB1_4CF0);
    }
    c.a[11] = c.movi(0xFFB1_DEC0);
    c.a[10] = c.movi(0x40);
    super::pstk_call(c, 0xFFB1_DDC0, 0xFFB2_4FE0);  // cpu_wait_until
}

pub fn motaro_vs_61e_622_627_b(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB1_DE60) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB1_8EE0);  // boss_attack_1
    }
    super::jump_ptr(c, 0xFFB1_9EB0);  // boss_attack_2
}

/// C: opp_back_to_edge and opp_hit_react
pub fn boss_opp_cornered(c: &mut Ctx) {
    if c.call(super::cpu::opp_back_to_edge, 0xFFB2_0990) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0940);
    }
    if c.call(super::misc::opp_hit_react, 0xFFB2_09D0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0940);
    }
    super::jump_ptr(c, 0xFFB2_0920);
}

/// random_permille 4Bh
pub fn kahn_chance_4b(c: &mut Ctx) {
    kahn_chance_4b_bfe0(c);
}

fn kahn_chance_4b_bfe0(c: &mut Ctx) {
    c.a[0] = c.movi(0x4B);
    super::jump_ptr(c, 0xFFB1_C0C0);
}

pub fn kahn_chance_4b_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x4B);
    super::jump_ptr(c, 0xFFB1_C0C0);
}

/// not cpu_far_ahead: random_permille by cpu_level (FFB1C0F0: 258h..307h)
pub fn kahn_chance_vs(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_C1D0, 0xFFB1_C060) {  // cpu_far_ahead
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_C010);
    }
    c.a[0] = c.movi(0xFFB1_C0F0);
    if super::call_ptr(c, 0xFFB2_09F0, 0xFFB1_C0C0) {  // cpu_level_word
        return;
    }
    kahn_chance_vs_b(c);
}

pub fn kahn_chance_vs_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_A770);  // random_permille
}

/// screen_reset_hud, stage_bg_setup A0, bg_stream
pub fn kahn_crumble_bg(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if c.call(super::hud::screen_reset_hud, 0xFF99_19D0) {
        return;
    }
    c.mmfm_sp(&[0]);
    if c.call(super::bg::stage_bg_setup, 0xFF99_1A20) {
        return;
    }
    super::jump_ptr(c, 0xFF94_7A90);  // bg_stream
}

/// 11Ch: Stryker B F +HP (stryker_bf_hp)
pub fn kahn_vs_stryker_bfhp(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_C040, 0xFFB1_BB10) {  // kahn_chance_vs
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFFB2_0B60);
    }
    if c.call(super::obj::x_distance, 0xFFB1_BB50) {
        return;
    }
    c.cmp(c.a[3], 0xD0);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB1_6200);
    }
    super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
}

/// 202h-219h except 203h, 20Fh: the 2xxh specials
pub fn motaro_vs_special(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_E370, 0xFFB1_E190) {  // cpu_far_chance
        return;
    }
    if c.call(super::obj::x_distance, 0xFFB1_E1B0) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0B30);
    }
    super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
}

/// in the air: kahn_react_knock_up instead of returning (pops the return)
pub fn kahn_air_check(c: &mut Ctx) {
    c.mmfm_sp(&[7]);
    if c.call(super::obj::fighter_grounded, 0xFFB2_0840) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB2_03A0);  // kahn_react_knock_up
    }
    c.jump = Some(c.a[7]);
}

/// 50%
pub fn motaro_far_master(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F4);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_4590) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_4CF0);
    }
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_45D0);
    return super::cpu::jump_random_inline(c);
}

/// cpu_wait_until_2 condition: opponent action 620h -> FFB20920 else FFB20940
pub fn kahn_cond_opp_620(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFFB1_BEC0) {
        return;
    }
    c.cmp(c.a[1], 0x620);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFB2_0920);
    }
    super::jump_ptr(c, 0xFFB2_0940);
}

/// 33%
pub fn motaro_far_warrior(c: &mut Ctx) {
    c.a[0] = c.movi(0x14D);
    if super::call_ptr(c, 0xFF96_A770, 0xFFB1_44A0) {  // random_permille
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_4CF0);
    }
    // CALLA jump_random_inline: an inline table follows; the call does not come back here.
    c.push(0xFFB1_44F0);
    return super::cpu::jump_random_inline(c);
}

/// every 2xxh
pub fn kahn_vs_2xx(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB1_B670) {
        return;
    }
    c.cmp(c.a[3], 0x90);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFFB2_0B30);
    }
    super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
}

/// 14h: Liu Kang F F +LP+LK (liukang_ff_lplk)
pub fn kahn_vs_liukang_fflp(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFFB1_B700) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFFB1_6860);  // kahn_charge
    }
    super::jump_ptr(c, 0xFFB1_6F70);  // kahn_leap
}

/// grounded: FFAEE340 at 4.0 (in the air: kahn_react_knock_up)
pub fn kahn_react_knock(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB2_07F0, 0xFFB2_0060) {  // kahn_air_check
        return;
    }
    kahn_react_knock_b(c);
}

pub fn kahn_react_knock_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x0004_0000);
    super::jump_ptr(c, 0xFFAE_E340);
}

/// random_permille by cpu_level (FFB1C190: 258h..352h)
pub fn kahn_chance_vs2(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB1_C190);
    if super::call_ptr(c, 0xFFB2_09F0, 0xFFB1_C180) {  // cpu_level_word
        return;
    }
    super::jump_ptr(c, 0xFFB1_C0C0);
}

/// 20Fh: Sheeva D U
pub fn motaro_vs_sheeva_du(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_E370, 0xFFB1_E140) {  // cpu_far_chance
        return;
    }
    super::jump_ptr(c, 0xFFB2_8680);  // cpu_block_now
}
