//! The hidden shooter game (the EJB realm).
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
    f!(0xFFAC_CDA0, hidden_realm),
    f!(0xFFAC_CF20, hidden_realm_b),
    f!(0xFFAC_CFF0, hidden_realm_c),
    f!(0xFFAC_E590, realm_shots_update),
    f!(0xFFAD_2500, realm_enemy_proc),
    f!(0xFFAD_27F0, realm_enemy_proc_b),
    f!(0xFFAD_29F0, realm_enemy_proc_c),
    f!(0xFFAD_2BC0, realm_enemy_proc_d),
    f!(0xFFAD_0F70, realm_path),
    f!(0xFFAD_1220, realm_path_b),
    f!(0xFFAC_FA80, realm_ship_killed),
    f!(0xFFAD_37B0, realm_steer),
    f!(0xFFAD_4130, realm_explosion_anim),
    f!(0xFFAD_4280, realm_explosion_anim_b),
    f!(0xFFAD_4360, realm_explosion_anim_c),
    f!(0xFFAD_4400, realm_explosion_anim_d),
    f!(0xFFAD_44A0, realm_explosion_anim_e),
    f!(0xFFAD_4540, realm_explosion_anim_f),
    f!(0xFFAD_08D0, realm_overlap),
    f!(0xFFAD_1660, realm_formation),
    f!(0xFFAD_4E70, realm_stars),
    f!(0xFFAD_5050, realm_stars_b),
    f!(0xFFAD_0BC0, realm_formation_sway),
    f!(0xFFAD_0C10, realm_formation_sway_b),
    f!(0xFFAD_0E80, realm_formation_sway_c),
    f!(0xFFAD_51D0, realm_star_create),
    f!(0xFFAC_DE10, realm_ship_anim),
    f!(0xFFAC_EF60, realm_bomb_drop),
    f!(0xFFAD_4690, realm_burst_anim),
    f!(0xFFAD_47B0, realm_burst_anim_b),
    f!(0xFFAD_4850, realm_burst_anim_c),
    f!(0xFFAD_48F0, realm_burst_anim_d),
    f!(0xFFAC_F1C0, realm_bomb_fall),
    f!(0xFFAC_F2D0, realm_bomb_fall_b),
    f!(0xFFAC_E480, realm_ship_clamp),
    f!(0xFFAC_F950, realm_ships_hit),
    f!(0xFFAD_3F60, realm_fix_mul),
    f!(0xFFAD_0440, realm_shots1_hit),
    f!(0xFFAD_0690, realm_shots2_hit),
    f!(0xFFAC_DC10, realm_lose_proc),
    f!(0xFFAC_DC90, realm_lose_proc_b),
    f!(0xFFAC_DCE0, realm_lose_proc_c),
    f!(0xFFAC_DD70, realm_lose_proc_d),
    f!(0xFFAC_E350, realm_ships_move),
    f!(0xFFAD_05C0, realm_shot_hits),
    f!(0xFFAC_F5D0, realm_shot_place),
    f!(0xFFAC_F350, realm_shoot1),
    f!(0xFFAC_F490, realm_shoot2),
    f!(0xFFAC_F6F0, realm_stick1),
    f!(0xFFAC_F7A0, realm_stick2),
    f!(0xFFAD_0100, realm_ship_explode),
    f!(0xFFAD_0810, realm_shot_burst),
    f!(0xFFAD_4050, realm_explosion),
    f!(0xFFAD_45B0, realm_burst),
    f!(0xFFAC_E110, realm_ship2_create),
    f!(0xFFAC_E230, realm_ship1_create),
    f!(0xFFAC_F850, realm_fire1),
    f!(0xFFAC_F8D0, realm_fire2),
    f!(0xFFAC_DAB0, realm_win_proc),
    f!(0xFFAC_DB30, realm_win_proc_b),
    f!(0xFFAC_EEE0, realm_obj_off_top),
    f!(0xFFAD_01D0, realm_ship_killed_sound),
    f!(0xFFAD_0220, realm_ship_killed_sound_b),
    f!(0xFFAD_0B10, realm_enemies_create),
    f!(0xFFAC_E080, realm_ships_create),
    f!(0xFFAD_02A0, realm_ship1_respawn),
    f!(0xFFAD_02F0, realm_ship1_respawn_b),
    f!(0xFFAD_0340, realm_ship2_respawn),
    f!(0xFFAD_0390, realm_ship2_respawn_b),
    f!(0xFFAD_03E0, realm_shots_hit),
    f!(0xFFAC_DA20, realm_win),
    f!(0xFFAC_DB90, realm_lose),
    f!(0xFFAC_DDC0, realm_set_over),
];

/// state 12h: "Beware the realm of Rellim Ohcanep", then the Penacho/Miller
pub fn hidden_realm(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    c.st_(0x0106_0960, 0, c.a[0]);
    if c.call(super::hud::hud_hide_all, 0xFFAC_CE20) {
        return;
    }
    if super::call_ptr(c, 0xFF9C_2120, 0xFFAC_CE50) {  // display_restart_effc
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFAC_CE80) {
        return;
    }
    c.a[0] = c.movi(0xFFAD_5490);
    super::pstk_call(c, 0xFFAC_CEB0, 0xFF98_E940);  // gradient_backdrop
}

pub fn hidden_realm_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFAD_56A0);
    c.a[9] = c.movi(0x0050_00C8);
    super::pstk_call(c, 0xFFAC_CF80, 0xFFB6_2FE0);  // text_style_c
}

pub fn hidden_realm_c(c: &mut Ctx) {
    c.a[3] = c.movi(0x45);
    if c.call(super::boot::sound_send, 0xFFAC_D040) {
        return;
    }
    if c.call(super::obj::frame_task_on, 0xFFAC_D070) {
        return;
    }
    if super::call_ptr(c, 0xFF9B_2190, 0xFFAC_D0A0) {  // display_start_fffc
        return;
    }
    c.a[10] = c.movi(0x140);
    super::pstk_call(c, 0xFFAC_D0C0, 0xFF96_C630);  // fade_in_screen
}

/// each shot slot: drop the shot once it leaves the top
pub fn realm_shots_update(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_8EC0, 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_e620(c);
    }
    if super::call_ptr(c, 0xFFAC_EEE0, 0xFFAC_E5F0) {  // realm_obj_off_top
        return;
    }
    c.st_(0x010B_8EC0, 1, c.a[0]);
    realm_shots_update_e620(c);
}

fn realm_shots_update_e620(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_8EE0, 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_e6b0(c);
    }
    if super::call_ptr(c, 0xFFAC_EEE0, 0xFFAC_E680) {  // realm_obj_off_top
        return;
    }
    c.st_(0x010B_8EE0, 1, c.a[0]);
    realm_shots_update_e6b0(c);
}

fn realm_shots_update_e6b0(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_8F80, 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_e740(c);
    }
    if super::call_ptr(c, 0xFFAC_EEE0, 0xFFAC_E710) {  // realm_obj_off_top
        return;
    }
    c.st_(0x010B_8F80, 1, c.a[0]);
    realm_shots_update_e740(c);
}

fn realm_shots_update_e740(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_8FA0, 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_e7d0(c);
    }
    if super::call_ptr(c, 0xFFAC_EEE0, 0xFFAC_E7A0) {  // realm_obj_off_top
        return;
    }
    c.st_(0x010B_8FA0, 1, c.a[0]);
    realm_shots_update_e7d0(c);
}

fn realm_shots_update_e7d0(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_8F00, 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_e860(c);
    }
    if super::call_ptr(c, 0xFFAC_EEE0, 0xFFAC_E830) {  // realm_obj_off_top
        return;
    }
    c.st_(0x010B_8F00, 1, c.a[0]);
    realm_shots_update_e860(c);
}

fn realm_shots_update_e860(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_8F20, 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_e8f0(c);
    }
    if super::call_ptr(c, 0xFFAC_EEE0, 0xFFAC_E8C0) {  // realm_obj_off_top
        return;
    }
    c.st_(0x010B_8F20, 1, c.a[0]);
    realm_shots_update_e8f0(c);
}

fn realm_shots_update_e8f0(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_8FC0, 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_e980(c);
    }
    if super::call_ptr(c, 0xFFAC_EEE0, 0xFFAC_E950) {  // realm_obj_off_top
        return;
    }
    c.st_(0x010B_8FC0, 1, c.a[0]);
    realm_shots_update_e980(c);
}

fn realm_shots_update_e980(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_8FE0, 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_ea10(c);
    }
    if super::call_ptr(c, 0xFFAC_EEE0, 0xFFAC_E9E0) {  // realm_obj_off_top
        return;
    }
    c.st_(0x010B_8FE0, 1, c.a[0]);
    realm_shots_update_ea10(c);
}

fn realm_shots_update_ea10(c: &mut Ctx) {
    c.a[2] = c.movi(0x010B_8EC0);
    c.a[0] = c.ld(c.a[2], 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_eb50(c);
    }
    c.a[2] = c.movi(0x010B_8EE0);
    c.a[0] = c.ld(c.a[2], 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_eb50(c);
    }
    c.a[2] = c.movi(0x010B_8F00);
    c.a[0] = c.ld(c.a[2], 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_eb50(c);
    }
    c.a[2] = c.movi(0x010B_8F20);
    c.a[0] = c.ld(c.a[2], 1);
    if c.cc(Cc::Ne) {
        return realm_shots_update_ec70(c);
    }
    realm_shots_update_eb50(c);
}

fn realm_shots_update_eb50(c: &mut Ctx) {
    c.a[14] = c.ld(0x010B_8EA0, 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_ec70(c);
    }
    if super::call_ptr(c, 0xFFAC_F850, 0xFFAC_EBB0) {  // realm_fire1
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return realm_shots_update_ec40(c);
    }
    c.a[14] = c.ld(0x010B_8F40, 0);
    if c.cc(Cc::Ne) {
        return realm_shots_update_ec40(c);
    }
    if super::call_ptr(c, 0xFFAC_F350, 0xFFAC_EC30) {  // realm_shoot1
        return;
    }
    c.a[0] = c.movk(0x1);
    realm_shots_update_ec40(c);
}

fn realm_shots_update_ec40(c: &mut Ctx) {
    c.st_(0x010B_8F40, 0, c.a[0]);
    realm_shots_update_ec70(c);
}

fn realm_shots_update_ec70(c: &mut Ctx) {
    c.a[14] = c.ld(0x010B_8F60, 1);
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[2] = c.movi(0x010B_8F80);
    c.a[0] = c.ld(c.a[2], 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_edf0(c);
    }
    c.a[2] = c.movi(0x010B_8FA0);
    c.a[0] = c.ld(c.a[2], 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_edf0(c);
    }
    c.a[2] = c.movi(0x010B_8FC0);
    c.a[0] = c.ld(c.a[2], 1);
    if c.cc(Cc::Eq) {
        return realm_shots_update_edf0(c);
    }
    c.a[2] = c.movi(0x010B_8FE0);
    c.a[0] = c.ld(c.a[2], 1);
    if c.cc(Cc::Ne) {
        return;
    }
    realm_shots_update_edf0(c);
}

fn realm_shots_update_edf0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_F8D0, 0xFFAC_EE10) {  // realm_fire2
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return realm_shots_update_eea0(c);
    }
    c.a[14] = c.ld(0x010B_9000, 0);
    if c.cc(Cc::Ne) {
        return realm_shots_update_eea0(c);
    }
    if super::call_ptr(c, 0xFFAC_F490, 0xFFAC_EE90) {  // realm_shoot2
        return;
    }
    c.a[0] = c.movk(0x1);
    realm_shots_update_eea0(c);
}

fn realm_shots_update_eea0(c: &mut Ctx) {
    c.st_(0x010B_9000, 0, c.a[0]);
}

/// in the formation; leaves it to dive at the ships (path tables, realm_path)
pub fn realm_enemy_proc(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[14] = c.ld(0x010B_9010, 0);
    c.a[0] = c.add(c.a[0], c.a[14]);
    c.a[1] = c.ld(c.a[8] + 0x200, 0);
    c.a[14] = c.ld(0x010B_9020, 0);
    c.a[1] = c.add(c.a[1], c.a[14]);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
    c.a[1] = c.sll(c.a[1], 0x10);
    c.a[4] = c.mov(c.a[1]);
    c.a[4] = c.movx(c.a[0], c.a[4]);
    if c.call(super::obj::obj_set_xy, 0xFFAD_2660) {
        return;
    }
    c.a[14] = c.ld(0x010B_9030, 0);
    c.st_(c.a[8] + 0x50, 0, c.a[14]);
    c.a[14] = c.ld(0x010B_9040, 0);
    c.st_(c.a[8] + 0x70, 0, c.a[14]);
    if super::call_ptr(c, 0xFFAD_03E0, 0xFFAD_2720) {  // realm_shots_hit
        return;
    }
    if c.cc(Cc::Lo) {
        return realm_enemy_proc_2c70(c);
    }
    if super::call_ptr(c, 0xFFAC_F950, 0xFFAD_2750) {  // realm_ships_hit
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return realm_enemy_proc_27a0(c);
    }
    if super::call_ptr(c, 0xFFAC_FA80, 0xFFAD_2790) {  // realm_ship_killed
        return;
    }
    realm_enemy_proc_2c70(c);
}

fn realm_enemy_proc_27a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_27F0) {
        return;
    }
    realm_enemy_proc_b(c);
}

pub fn realm_enemy_proc_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_9050, 0);
    if super::call_ptr(c, 0xFF96_A770, 0xFFAD_2850) {  // random_permille
        return;
    }
    if c.cc(Cc::Hs) {
        return realm_enemy_proc(c);
    }
    c.a[10] = c.movi(0xFFAD_2DB0);
    c.a[0] = c.movi(0x2000);
    if super::call_ptr(c, 0xFF96_A6C0, 0xFFAD_28E0) {  // random_signed
        return;
    }
    c.a[0] = c.add(c.a[0], 0x0001_2000);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFF96_A6C0, 0xFFAD_2980) {  // random_signed
        return;
    }
    super::pstk_call(c, 0xFFAD_2980, 0xFFAD_0F70);  // realm_path
}

pub fn realm_enemy_proc_c(c: &mut Ctx) {
    if c.cc(Cc::Lo) {
        return realm_enemy_proc_2ce0(c);
    }
    c.a[0] = c.movi(0xFFFF_FFFB);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    realm_enemy_proc_2a40(c);
}

fn realm_enemy_proc_2a40(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[14] = c.ld(0x010B_9010, 0);
    c.a[0] = c.add(c.a[0], c.a[14]);
    c.a[1] = c.ld(c.a[8] + 0x200, 0);
    c.a[14] = c.ld(0x010B_9020, 0);
    c.a[1] = c.add(c.a[1], c.a[14]);
    c.a[2] = c.movi(0x2);
    if super::call_ptr(c, 0xFFAD_37B0, 0xFFAD_2B40) {  // realm_steer
        return;
    }
    c.cmp(c.a[4], 0x2);
    if c.cc(Cc::Lt) {
        return realm_enemy_proc(c);
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_2BC0) {
        return;
    }
    realm_enemy_proc_d(c);
}

pub fn realm_enemy_proc_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAD_03E0, 0xFFAD_2BE0) {  // realm_shots_hit
        return;
    }
    if c.cc(Cc::Lo) {
        return realm_enemy_proc_2c70(c);
    }
    if super::call_ptr(c, 0xFFAC_F950, 0xFFAD_2C10) {  // realm_ships_hit
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return realm_enemy_proc_2c60(c);
    }
    if super::call_ptr(c, 0xFFAC_FA80, 0xFFAD_2C50) {  // realm_ship_killed
        return;
    }
    realm_enemy_proc_2c70(c);
}

fn realm_enemy_proc_2c60(c: &mut Ctx) {
    realm_enemy_proc_2a40(c);
}

fn realm_enemy_proc_2c70(c: &mut Ctx) {
    if c.call(super::sound::sound_pick_3b, 0xFFAD_2CA0) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_remove, 0xFFAD_2CE0) {
        return;
    }
    realm_enemy_proc_2ce0(c);
}

fn realm_enemy_proc_2ce0(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_9070, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(0x010B_9070, 0, c.a[0]);
    if c.cc(Cc::P) {
        return realm_enemy_proc_2d80(c);
    }
    if super::call_ptr(c, 0xFFAC_DA20, 0xFFAD_2D80) {  // realm_win
        return;
    }
    realm_enemy_proc_2d80(c);
}

fn realm_enemy_proc_2d80(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// A10 = path: velocity steps until EAC0EACh
pub fn realm_path(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 1, c.a[0]);
    c.st_(c.a[13] + 0x250, 1, c.a[1]);
    realm_path_0fb0(c);
}

fn realm_path_0fb0(c: &mut Ctx) {
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.cmp(c.a[0], 0x0EAC_0EAC);
    if c.cc(Cc::Eq) {
        return realm_path_14e0(c);
    }
    c.a[1] = c.ld(c.a[13] + 0x230, 1);
    if super::call_ptr(c, 0xFFAD_3F60, 0xFFAD_1040) {  // realm_fix_mul
        return;
    }
    c.st_(c.a[8] + 0x40, 1, c.a[1]);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.a[1] = c.ld(c.a[13] + 0x250, 1);
    if super::call_ptr(c, 0xFFAD_3F60, 0xFFAD_10B0) {  // realm_fix_mul
        return;
    }
    c.st_(c.a[8] + 0x60, 1, c.a[1]);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[11] = c.ld(a, 0);
    let a = c.a[10];
    c.a[10] = c.a[10].wrapping_add(c.fsize(0));
    c.a[9] = c.ld(a, 0);
    realm_path_10f0(c);
}

fn realm_path_10f0(c: &mut Ctx) {
    c.a[14] = c.ld(c.a[8] + 0x90, 0);
    c.cmp(c.a[14], 0xFFFF_FFD8);
    if c.cc(Cc::Ge) {
        return realm_path_1160(c);
    }
    c.a[14] = c.movi(0xFFFF_FFD8);
    realm_path_1160(c);
}

fn realm_path_1160(c: &mut Ctx) {
    c.cmp(c.a[14], 0x1B8);
    if c.cc(Cc::Le) {
        return realm_path_11b0(c);
    }
    c.a[14] = c.movi(0x1B8);
    realm_path_11b0(c);
}

fn realm_path_11b0(c: &mut Ctx) {
    c.st_(c.a[8] + 0x90, 0, c.a[14]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_1220) {
        return;
    }
    realm_path_b(c);
}

pub fn realm_path_b(c: &mut Ctx) {
    c.mmtm_sp(&[9, 10, 11]);
    if super::call_ptr(c, 0xFFAD_03E0, 0xFFAD_1260) {  // realm_shots_hit
        return;
    }
    if c.cc(Cc::Lo) {
        return realm_path_1440(c);
    }
    if super::call_ptr(c, 0xFFAC_F950, 0xFFAD_1290) {  // realm_ships_hit
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return realm_path_12e0(c);
    }
    if super::call_ptr(c, 0xFFAC_FA80, 0xFFAD_12D0) {  // realm_ship_killed
        return;
    }
    realm_path_1440(c);
}

fn realm_path_12e0(c: &mut Ctx) {
    c.mmfm_sp(&[9, 10, 11]);
    c.a[0] = c.mov(c.a[9]);
    c.a[14] = c.ld(0x010B_9060, 0);
    c.a[0] = c.add(c.a[0], c.a[14]);
    if super::call_ptr(c, 0xFF96_A770, 0xFFAD_1380) {  // random_permille
        return;
    }
    c.mmtm_sp(&[9, 10, 11]);
    if c.cc(Cc::Hs) {
        return realm_path_13f0(c);
    }
    if super::call_ptr(c, 0xFFAC_EF60, 0xFFAD_13D0) {  // realm_bomb_drop
        return;
    }
    if super::call_ptr(c, 0xFFAC_EF60, 0xFFAD_13F0) {  // realm_bomb_drop
        return;
    }
    realm_path_13f0(c);
}

fn realm_path_13f0(c: &mut Ctx) {
    c.mmfm_sp(&[9, 10, 11]);
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return realm_path_10f0(c);
    }
    realm_path_0fb0(c);
}

fn realm_path_1440(c: &mut Ctx) {
    c.mmfm_sp(&[9, 10, 11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_remove, 0xFFAD_14A0) {
        return;
    }
    c.setc(true);
    super::pstk_ret(c, 0xFFAD_14D0);
}

fn realm_path_14e0(c: &mut Ctx) {
    c.setc(false);
    super::pstk_ret(c, 0xFFAD_1510);
}

/// A0 = realm_ships_hit bits: explosion, lives -1, respawn 64h frames later,
pub fn realm_ship_killed(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[0]);
    c.btst(c.a[11], 0x0);
    if c.cc(Cc::Eq) {
        return realm_ship_killed_fd50(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movi(0x81);
    if c.call(super::sound::sound_call, 0xFFAC_FB10) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFAD_01D0);
    if c.call(super::process::process_create, 0xFFAC_FB90) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.a[0] = c.ld(0x010B_8EA0, 1);
    if c.cc(Cc::Eq) {
        return realm_ship_killed_fd50(c);
    }
    if super::call_ptr(c, 0xFFAD_0100, 0xFFAC_FC10) {  // realm_ship_explode
        return;
    }
    c.st_(0x010B_8EA0, 1, c.a[0]);
    c.a[0] = c.ld(0x010B_8E90, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(0x010B_8E90, 0, c.a[0]);
    if c.cc(Cc::P) {
        return realm_ship_killed_fcd0(c);
    }
    realm_ship_killed_fd50(c);
}

fn realm_ship_killed_fcd0(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAD_02A0);
    c.a[1] = c.movi(0x1A);
    if c.call(super::process::process_create, 0xFFAC_FD50) {
        return;
    }
    realm_ship_killed_fd50(c);
}

fn realm_ship_killed_fd50(c: &mut Ctx) {
    c.btst(c.a[11], 0x1);
    if c.cc(Cc::Eq) {
        return realm_ship_killed_0010(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.movi(0x81);
    if c.call(super::sound::sound_call, 0xFFAC_FDD0) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFAD_01D0);
    if c.call(super::process::process_create, 0xFFAC_FE50) {
        return;
    }
    c.mmfm_sp(&[0]);
    c.a[0] = c.ld(0x010B_8F60, 1);
    if c.cc(Cc::Eq) {
        return realm_ship_killed_0010(c);
    }
    if super::call_ptr(c, 0xFFAD_0100, 0xFFAC_FED0) {  // realm_ship_explode
        return;
    }
    c.st_(0x010B_8F60, 1, c.a[0]);
    c.a[0] = c.ld(0x010B_8F50, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(0x010B_8F50, 0, c.a[0]);
    if c.cc(Cc::P) {
        return realm_ship_killed_ff90(c);
    }
    realm_ship_killed_0010(c);
}

fn realm_ship_killed_ff90(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAD_0340);
    c.a[1] = c.movi(0x1A);
    if c.call(super::process::process_create, 0xFFAD_0010) {
        return;
    }
    realm_ship_killed_0010(c);
}

fn realm_ship_killed_0010(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_8E90, 0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFAC_DB90);  // realm_lose
    }
    if c.cc(Cc::Mi) {
        return super::jump_ptr(c, 0xFFAC_DB90);  // realm_lose
    }
    c.a[0] = c.ld(0x010B_8F50, 0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFFAC_DB90);  // realm_lose
    }
    if c.cc(Cc::Mi) {
        return super::jump_ptr(c, 0xFFAC_DB90);  // realm_lose
    }
}

/// x speed toward A0, at most A2
pub fn realm_steer(c: &mut Ctx) {
    c.a[14] = c.ld(c.a[8] + 0x90, 0);
    c.a[14] = c.sub(c.a[14], c.a[0]);
    c.a[14] = c.neg(c.a[14]);
    c.cmp(c.a[2], c.a[14]);
    if c.cc(Cc::Ge) {
        return realm_steer_3820(c);
    }
    c.a[14] = c.mov(c.a[2]);
    realm_steer_3820(c);
}

fn realm_steer_3820(c: &mut Ctx) {
    c.a[2] = c.neg(c.a[2]);
    c.cmp(c.a[2], c.a[14]);
    if c.cc(Cc::Le) {
        return realm_steer_3860(c);
    }
    c.a[14] = c.mov(c.a[2]);
    realm_steer_3860(c);
}

fn realm_steer_3860(c: &mut Ctx) {
    c.a[2] = c.neg(c.a[2]);
    c.a[3] = c.ld(c.a[8] + 0x90, 0);
    c.a[3] = c.add(c.a[3], c.a[14]);
    c.st_(c.a[8] + 0x90, 0, c.a[3]);
    c.a[4] = c.mov(c.a[3]);
    c.a[4] = c.sub(c.a[4], c.a[0]);
    c.a[4] = c.abs(c.a[4]);
    c.a[14] = c.ld(c.a[8] + 0xB0, 0);
    c.a[14] = c.sub(c.a[14], c.a[1]);
    c.a[14] = c.neg(c.a[14]);
    c.cmp(c.a[2], c.a[14]);
    if c.cc(Cc::Ge) {
        return realm_steer_3960(c);
    }
    c.a[14] = c.mov(c.a[2]);
    realm_steer_3960(c);
}

fn realm_steer_3960(c: &mut Ctx) {
    c.a[2] = c.neg(c.a[2]);
    c.cmp(c.a[2], c.a[14]);
    if c.cc(Cc::Le) {
        return realm_steer_39a0(c);
    }
    c.a[14] = c.mov(c.a[2]);
    realm_steer_39a0(c);
}

fn realm_steer_39a0(c: &mut Ctx) {
    c.a[2] = c.neg(c.a[2]);
    c.a[3] = c.ld(c.a[8] + 0xB0, 0);
    c.a[3] = c.add(c.a[3], c.a[14]);
    c.st_(c.a[8] + 0xB0, 0, c.a[3]);
    c.a[3] = c.sub(c.a[3], c.a[1]);
    c.a[3] = c.abs(c.a[3]);
    c.a[4] = c.add(c.a[4], c.a[3]);
}

/// realm_explosion's process: object FFD690A0 at A9, images FFD69130 / 1C0 / 250 ... 2 frames each
pub fn realm_explosion_anim(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD6_90A0);
    if c.call(super::create::obj_create_flag1, 0xFFAD_4190) {
        return;
    }
    c.a[4] = c.mov(c.a[9]);
    c.a[4] = c.add(c.a[4], 0x0005_0002);
    if c.call(super::obj::obj_set_xy, 0xFFAD_4200) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFAD_4230) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_4280) {
        return;
    }
    realm_explosion_anim_b(c);
}

pub fn realm_explosion_anim_b(c: &mut Ctx) {
    c.a[4] = c.mov(c.a[9]);
    if c.call(super::obj::obj_set_xy, 0xFFAD_42C0) {
        return;
    }
    c.a[1] = c.movi(0xFFD6_9130);
    if super::call_ptr(c, 0xFFAD_4960, 0xFFAD_4310) {  // obj_set_image_keep2
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_4360) {
        return;
    }
    realm_explosion_anim_c(c);
}

pub fn realm_explosion_anim_c(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFD6_91C0);
    if super::call_ptr(c, 0xFFAD_4960, 0xFFAD_43B0) {  // obj_set_image_keep2
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_4400) {
        return;
    }
    realm_explosion_anim_d(c);
}

pub fn realm_explosion_anim_d(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFD6_9250);
    if super::call_ptr(c, 0xFFAD_4960, 0xFFAD_4450) {  // obj_set_image_keep2
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_44A0) {
        return;
    }
    realm_explosion_anim_e(c);
}

pub fn realm_explosion_anim_e(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFD6_92E0);
    if super::call_ptr(c, 0xFFAD_4960, 0xFFAD_44F0) {  // obj_set_image_keep2
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_4540) {
        return;
    }
    realm_explosion_anim_f(c);
}

pub fn realm_explosion_anim_f(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_remove, 0xFFAD_4580) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// A8, A9 objects: C set if their boxes overlap
pub fn realm_overlap(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.a[2] = c.ld(c.a[8] + 0x120, 0);
    c.a[3] = c.ld(c.a[8] + 0x130, 0);
    c.a[2] = c.add(c.a[2], c.a[0]);
    c.a[3] = c.add(c.a[3], c.a[1]);
    c.a[2] = c.sub(c.a[2], 0x1);
    c.a[3] = c.sub(c.a[3], 0x1);
    c.a[4] = c.ld(c.a[9] + 0x90, 0);
    c.a[5] = c.ld(c.a[9] + 0xB0, 0);
    c.a[6] = c.ld(c.a[9] + 0x120, 0);
    c.a[7] = c.ld(c.a[9] + 0x130, 0);
    c.a[6] = c.add(c.a[6], c.a[4]);
    c.a[7] = c.add(c.a[7], c.a[5]);
    c.a[6] = c.sub(c.a[6], 0x1);
    c.a[7] = c.sub(c.a[7], 0x1);
    c.cmp(c.a[6], c.a[0]);
    if c.cc(Cc::Lt) {
        return realm_overlap_0af0(c);
    }
    c.cmp(c.a[7], c.a[1]);
    if c.cc(Cc::Lt) {
        return realm_overlap_0af0(c);
    }
    c.cmp(c.a[2], c.a[4]);
    if c.cc(Cc::Lt) {
        return realm_overlap_0af0(c);
    }
    c.cmp(c.a[3], c.a[5]);
    if c.cc(Cc::Lt) {
        return realm_overlap_0af0(c);
    }
    c.setc(true);
}

fn realm_overlap_0af0(c: &mut Ctx) {
    c.setc(false);
}

pub fn realm_formation(c: &mut Ctx) {
    c.a[10] = c.movi(0xFFAD_19E0);
    realm_formation_1690(c);
}

fn realm_formation_1690(c: &mut Ctx) {
    loop {
        c.a[0] = c.movk(0x3);
        let a = c.a[10];
        c.a[10] = c.a[10].wrapping_add(c.fsize(0));
        c.a[0] = c.ld(a, 0);
        let a = c.a[10];
        c.a[10] = c.a[10].wrapping_add(c.fsize(0));
        c.a[1] = c.ld(a, 0);
        if c.cc(Cc::Mi) {
            return;
        }
        let a = c.a[10];
        c.a[10] = c.a[10].wrapping_add(c.fsize(1));
        c.a[5] = c.ld(a, 1);
        c.mmtm_sp(&[0, 1, 10]);
        if c.call(super::create::obj_create_flag1, 0xFFAD_1730) {
            return;
        }
        c.mmfm_sp(&[0, 1, 10]);
        c.mmtm_sp(&[0, 1, 10]);
        c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
        c.st_(c.a[8] + 0x200, 0, c.a[1]);
        c.a[14] = c.ld(0x010B_9010, 0);
        c.a[0] = c.add(c.a[0], c.a[14]);
        c.a[14] = c.ld(0x010B_9020, 0);
        c.a[1] = c.add(c.a[1], c.a[14]);
        c.a[1] = c.sll(c.a[1], 0x10);
        c.a[4] = c.mov(c.a[1]);
        c.a[4] = c.movx(c.a[0], c.a[4]);
        if c.call(super::obj::obj_set_xy, 0xFFAD_1890) {
            return;
        }
        if c.call(super::objlist::obj_insert_a8, 0xFFAD_18C0) {
            return;
        }
        c.a[1] = c.movi(0x1A);
        c.a[7] = c.movi(0xFFAD_2500);
        if c.call(super::process::process_create, 0xFFAD_1940) {
            return;
        }
        c.mmfm_sp(&[0, 1, 10]);
        continue;
    }
}

/// the starfield (64h stars, FFAD51D0 each)
pub fn realm_stars(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAD_51D0, 0xFFAD_4E90) {  // realm_star_create
        return;
    }
    c.st_(0x010B_9080, 1, c.a[8]);
    c.a[0] = c.clr();
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    c.a[4] = c.movi(0x64);
    realm_stars_4f10(c);
}

fn realm_stars_4f10(c: &mut Ctx) {
    loop {
        c.mmtm_sp(&[4]);
        if super::call_ptr(c, 0xFFAD_51D0, 0xFFAD_4F50) {  // realm_star_create
            return;
        }
        c.mmfm_sp(&[4]);
        c.a[0] = c.ld(0x010B_9080, 1);
        c.st_(c.a[8] + 0x20, 1, c.a[0]);
        c.st_(0x010B_9080, 1, c.a[8]);
        c.a[4] = c.a[4].wrapping_sub(1);
        if c.a[4] != 0 {
            continue;
        }
        return realm_stars_5000(c);
    }
}

fn realm_stars_5000(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAD_5050) {
        return;
    }
    realm_stars_b(c);
}

pub fn realm_stars_b(c: &mut Ctx) {
    c.a[8] = c.ld(0x010B_9080, 1);
    realm_stars_5080(c);
}

fn realm_stars_5080(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.cmp(c.a[0], 0x104);
    if c.cc(Cc::Lt) {
        return realm_stars_5190(c);
    }
    c.a[0] = c.sub(c.a[0], 0x10E);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.movi(0x190);
    if super::call_ptr(c, 0xFF96_A630, 0xFFAD_5160) {  // random
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    realm_stars_5190(c);
}

fn realm_stars_5190(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[8] + 0x20, 1);
    if c.cc(Cc::Ne) {
        return realm_stars_5080(c);
    }
    realm_stars_5000(c);
}

/// realm_enemies_create's process: realm_formation_x +1 every 2 frames to 9Bh, then back; 10B9050 / 10B9060 step ...
pub fn realm_formation_sway(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_0C10) {
        return;
    }
    realm_formation_sway_b(c);
}

pub fn realm_formation_sway_b(c: &mut Ctx) {
    c.a[14] = c.ld(0x010B_9010, 0);
    c.a[14] = c.add(c.a[14], 0x1);
    c.st_(0x010B_9010, 0, c.a[14]);
    c.cmp(c.a[14], 0x9B);
    if c.cc(Cc::Lt) {
        return realm_formation_sway(c);
    }
    c.a[0] = c.ld(0x010B_9050, 0);
    c.a[0] = c.add(c.a[0], 0x2);
    c.st_(0x010B_9050, 0, c.a[0]);
    c.a[0] = c.ld(0x010B_9060, 0);
    c.a[0] = c.add(c.a[0], 0x5);
    c.st_(0x010B_9060, 0, c.a[0]);
    c.cmp(c.a[0], 0x19);
    if c.cc(Cc::Lo) {
        return realm_formation_sway_0e30(c);
    }
    c.a[0] = c.add(c.a[0], 0x19);
    c.st_(0x010B_9060, 0, c.a[0]);
    c.st_(0x010B_9050, 0, c.a[0]);
    realm_formation_sway_0e30(c);
}

fn realm_formation_sway_0e30(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_0E80) {
        return;
    }
    realm_formation_sway_c(c);
}

pub fn realm_formation_sway_c(c: &mut Ctx) {
    c.a[14] = c.ld(0x010B_9010, 0);
    c.a[14] = c.sub(c.a[14], 0x1);
    c.st_(0x010B_9010, 0, c.a[14]);
    if c.cc(Cc::P) {
        return realm_formation_sway_0e30(c);
    }
    realm_formation_sway(c);
}

/// one realm_stars star: box object B0Bh at random x 0..18Fh, y 0..FDh, yvel 2..4
pub fn realm_star_create(c: &mut Ctx) {
    c.a[3] = c.movi(0x0001_0001);
    c.a[0] = c.movi(0xB0B);
    if c.call(super::create::box_obj_create, 0xFFAD_5250) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF9C);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.a[0] = c.movi(0x190);
    if super::call_ptr(c, 0xFF96_A630, 0xFFAD_52E0) {  // random
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0xFE);
    if super::call_ptr(c, 0xFF96_A630, 0xFFAD_5370) {  // random
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objlist::obj_insert_a8, 0xFFAD_53D0) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFF96_A630, 0xFFAD_5430) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x0002_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
}

/// every third frame: flips each ship between its two images
pub fn realm_ship_anim(c: &mut Ctx) {
    c.a[8] = c.ld(0x010B_8EA0, 1);
    if c.cc(Cc::Eq) {
        return realm_ship_anim_df40(c);
    }
    c.a[1] = c.movi(0xFFD6_9520);
    c.a[14] = c.ld(c.a[8] + 0x1A0, 1);
    c.cmp(c.a[14], c.a[1]);
    if c.cc(Cc::Ne) {
        return realm_ship_anim_def0(c);
    }
    c.a[1] = c.movi(0xFFD6_95B0);
    realm_ship_anim_def0(c);
}

fn realm_ship_anim_def0(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    if c.call(super::image::obj_set_image, 0xFFAC_DF40) {
        return;
    }
    realm_ship_anim_df40(c);
}

fn realm_ship_anim_df40(c: &mut Ctx) {
    c.a[8] = c.ld(0x010B_8F60, 1);
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[1] = c.movi(0xFFD6_9640);
    c.a[14] = c.ld(c.a[8] + 0x1A0, 1);
    c.cmp(c.a[14], c.a[1]);
    if c.cc(Cc::Ne) {
        return realm_ship_anim_e020(c);
    }
    c.a[1] = c.movi(0xFFD6_96D0);
    realm_ship_anim_e020(c);
}

fn realm_ship_anim_e020(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    if c.call(super::image::obj_set_image, 0xFFAC_E070) {
        return;
    }
}

/// an enemy's bomb (trc FFACF1C0 falls until y 104h or a ship hit)
pub fn realm_bomb_drop(c: &mut Ctx) {
    c.mmtm_sp(&[8]);
    c.a[9] = c.mov(c.a[8]);
    c.a[0] = c.movi(0xD0D);
    c.a[3] = c.movi(0x0006_0002);
    if c.call(super::create::box_obj_create, 0xFFAC_F010) {
        return;
    }
    c.a[14] = c.ld(c.a[9] + 0xB0, 0);
    c.a[14] = c.sll(c.a[14], 0x10);
    c.a[4] = c.ld(c.a[9] + 0x90, 0);
    c.a[4] = c.add(c.a[4], 0x4);
    c.a[4] = c.movy(c.a[14], c.a[4]);
    if c.call(super::obj::obj_set_xy, 0xFFAC_F0B0) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFAC_F0E0) {
        return;
    }
    c.a[0] = c.movk(0x2);
    c.st_(c.a[8] + 0x70, 1, c.a[0]);
    c.a[1] = c.movi(0x1A);
    c.a[7] = c.movi(0xFFAC_F1C0);
    if c.call(super::process::process_create, 0xFFAC_F190) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// realm_burst's process: object FFD69370 at A9, images FFD69400 / 490, 2 frames each, removed
pub fn realm_burst_anim(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD6_9370);
    if c.call(super::create::obj_create_flag1, 0xFFAD_46F0) {
        return;
    }
    c.a[4] = c.mov(c.a[9]);
    if c.call(super::obj::obj_set_xy, 0xFFAD_4730) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFAD_4760) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_47B0) {
        return;
    }
    realm_burst_anim_b(c);
}

pub fn realm_burst_anim_b(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFD6_9400);
    if super::call_ptr(c, 0xFFAD_4960, 0xFFAD_4800) {  // obj_set_image_keep2
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_4850) {
        return;
    }
    realm_burst_anim_c(c);
}

pub fn realm_burst_anim_c(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFD6_9490);
    if super::call_ptr(c, 0xFFAD_4960, 0xFFAD_48A0) {  // obj_set_image_keep2
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAD_48F0) {
        return;
    }
    realm_burst_anim_d(c);
}

pub fn realm_burst_anim_d(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_remove, 0xFFAD_4930) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// realm_bomb_drop's process: each frame until y 104h: realm_ships_hit -> realm_ship_killed; then removed
pub fn realm_bomb_fall(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.cmp(c.a[0], 0x104);
    if c.cc(Cc::Gt) {
        return realm_bomb_fall_f2e0(c);
    }
    if super::call_ptr(c, 0xFFAC_F950, 0xFFAC_F230) {  // realm_ships_hit
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Eq) {
        return realm_bomb_fall_f280(c);
    }
    if super::call_ptr(c, 0xFFAC_FA80, 0xFFAC_F270) {  // realm_ship_killed
        return;
    }
    realm_bomb_fall_f2e0(c);
}

fn realm_bomb_fall_f280(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFFAC_F2D0) {
        return;
    }
    realm_bomb_fall_b(c);
}

pub fn realm_bomb_fall_b(c: &mut Ctx) {
    realm_bomb_fall(c);
}

fn realm_bomb_fall_f2e0(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_remove, 0xFFAC_F320) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

pub fn realm_ship_clamp(c: &mut Ctx) {
    c.a[14] = c.ld(c.a[8] + 0x90, 0);
    c.cmp(c.a[14], 0x5);
    if c.cc(Cc::Gt) {
        return realm_ship_clamp_e500(c);
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Pl) {
        return realm_ship_clamp_e500(c);
    }
    c.a[0] = c.clr();
    realm_ship_clamp_e500(c);
}

fn realm_ship_clamp_e500(c: &mut Ctx) {
    c.cmp(c.a[14], 0x182);
    if c.cc(Cc::Lt) {
        return realm_ship_clamp_e560(c);
    }
    c.a[0] = c.mov(c.a[0]);
    if c.cc(Cc::Mi) {
        return realm_ship_clamp_e560(c);
    }
    c.a[0] = c.clr();
    realm_ship_clamp_e560(c);
}

fn realm_ship_clamp_e560(c: &mut Ctx) {
    c.st_(c.a[8] + 0x50, 0, c.a[0]);
}

/// A8 = object: bit 0 it touches ship 1, bit 1 ship 2
pub fn realm_ships_hit(c: &mut Ctx) {
    c.a[11] = c.clr();
    c.a[9] = c.ld(0x010B_8EA0, 1);
    if c.cc(Cc::Eq) {
        return realm_ships_hit_f9e0(c);
    }
    if super::call_ptr(c, 0xFFAD_08D0, 0xFFAC_F9C0) {  // realm_overlap
        return;
    }
    if c.cc(Cc::Hs) {
        return realm_ships_hit_f9e0(c);
    }
    c.a[11] = c.add(c.a[11], 0x1);
    realm_ships_hit_f9e0(c);
}

fn realm_ships_hit_f9e0(c: &mut Ctx) {
    c.a[9] = c.ld(0x010B_8F60, 1);
    if c.cc(Cc::Eq) {
        return realm_ships_hit_fa60(c);
    }
    if super::call_ptr(c, 0xFFAD_08D0, 0xFFAC_FA40) {  // realm_overlap
        return;
    }
    if c.cc(Cc::Hs) {
        return realm_ships_hit_fa60(c);
    }
    c.a[11] = c.add(c.a[11], 0x2);
    realm_ships_hit_fa60(c);
}

fn realm_ships_hit_fa60(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
}

/// (realm_path) signed (A0 >> 4) * (A1 >> 4), packed back as x/y halves
pub fn realm_fix_mul(c: &mut Ctx) {
    c.mmtm_sp(&[0, 2]);
    c.a[0] = c.sra(c.a[0], 0x4);
    c.a[1] = c.sra(c.a[1], 0x4);
    let p = c.mpys(c.a[1], c.a[0]);
    c.a[0] = (p >> 32) as u32;
    c.a[1] = p as u32;
    c.a[0] = c.sll(c.a[0], 0x10);
    c.a[2] = c.mov(c.a[1]);
    c.a[2] = c.srl(c.a[2], 0x10);
    c.a[0] = c.movx(c.a[2], c.a[0]);
    c.a[0] = c.sll(c.a[0], 0x8);
    c.a[1] = c.srl(c.a[1], 0x8);
    c.a[1] = c.movy(c.a[0], c.a[1]);
    c.mmfm_sp(&[0, 2]);
}

/// realm_shot_hits over the four player-1 shots (realm_shots1, 10B8EE0..10B8F20); C = one hit
pub fn realm_shots1_hit(c: &mut Ctx) {
    c.a[10] = c.movi(0x010B_8EC0);
    if super::call_ptr(c, 0xFFAD_05C0, 0xFFAD_0490) {  // realm_shot_hits
        return;
    }
    if c.cc(Cc::Lo) {
        return;
    }
    c.a[10] = c.movi(0x010B_8EE0);
    if super::call_ptr(c, 0xFFAD_05C0, 0xFFAD_04F0) {  // realm_shot_hits
        return;
    }
    if c.cc(Cc::Lo) {
        return;
    }
    c.a[10] = c.movi(0x010B_8F00);
    if super::call_ptr(c, 0xFFAD_05C0, 0xFFAD_0550) {  // realm_shot_hits
        return;
    }
    if c.cc(Cc::Lo) {
        return;
    }
    c.a[10] = c.movi(0x010B_8F20);
    if super::call_ptr(c, 0xFFAD_05C0, 0xFFAD_05B0) {  // realm_shot_hits
        return;
    }
}

/// the same for player 2 (realm_shots2, 10B8FA0..10B8FE0)
pub fn realm_shots2_hit(c: &mut Ctx) {
    c.a[10] = c.movi(0x010B_8F80);
    if super::call_ptr(c, 0xFFAD_05C0, 0xFFAD_06E0) {  // realm_shot_hits
        return;
    }
    if c.cc(Cc::Lo) {
        return;
    }
    c.a[10] = c.movi(0x010B_8FA0);
    if super::call_ptr(c, 0xFFAD_05C0, 0xFFAD_0740) {  // realm_shot_hits
        return;
    }
    if c.cc(Cc::Lo) {
        return;
    }
    c.a[10] = c.movi(0x010B_8FC0);
    if super::call_ptr(c, 0xFFAD_05C0, 0xFFAD_07A0) {  // realm_shot_hits
        return;
    }
    if c.cc(Cc::Lo) {
        return;
    }
    c.a[10] = c.movi(0x010B_8FE0);
    if super::call_ptr(c, 0xFFAD_05C0, 0xFFAD_0800) {  // realm_shot_hits
        return;
    }
}

/// realm_lose's process: sound_send_clear, sound 82h, sound_muted = 1, C0h frames, realm_set_over
pub fn realm_lose_proc(c: &mut Ctx) {
    if c.call(super::sound::sound_send_clear, 0xFFAC_DC40) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAC_DC90) {
        return;
    }
    realm_lose_proc_b(c);
}

pub fn realm_lose_proc_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x82);
    if c.call(super::sound::sound_call, 0xFFAC_DCE0) {
        return;
    }
    realm_lose_proc_c(c);
}

pub fn realm_lose_proc_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2100, 0, c.a[0]);
    c.a[0] = c.movi(0xC0);
    if c.call(super::process::process_sleep, 0xFFAC_DD70) {
        return;
    }
    realm_lose_proc_d(c);
}

pub fn realm_lose_proc_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_DDC0, 0xFFAC_DD90) {  // realm_set_over
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// sticks -> x speeds (2 per step), held inside x 5..182h
pub fn realm_ships_move(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_F6F0, 0xFFAC_E370) {  // realm_stick1
        return;
    }
    c.a[0] = c.sll(c.a[0], 0x1);
    c.a[8] = c.ld(0x010B_8EA0, 1);
    if c.cc(Cc::Eq) {
        return realm_ships_move_e3e0(c);
    }
    if super::call_ptr(c, 0xFFAC_E480, 0xFFAC_E3E0) {  // realm_ship_clamp
        return;
    }
    realm_ships_move_e3e0(c);
}

fn realm_ships_move_e3e0(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_F7A0, 0xFFAC_E400) {  // realm_stick2
        return;
    }
    c.a[0] = c.sll(c.a[0], 0x1);
    c.a[8] = c.ld(0x010B_8F60, 1);
    if c.cc(Cc::Eq) {
        return;
    }
    if super::call_ptr(c, 0xFFAC_E480, 0xFFAC_E470) {  // realm_ship_clamp
        return;
    }
}

/// A10 = shot slot
pub fn realm_shot_hits(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[10], 1);
    if c.cc(Cc::Eq) {
        return realm_shot_hits_0670(c);
    }
    if super::call_ptr(c, 0xFFAD_08D0, 0xFFAD_0600) {  // realm_overlap
        return;
    }
    if c.cc(Cc::Hs) {
        return realm_shot_hits_0670(c);
    }
    if super::call_ptr(c, 0xFFAD_0810, 0xFFAD_0630) {  // realm_shot_burst
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[10], 1, c.a[0]);
    c.setc(true);
}

fn realm_shot_hits_0670(c: &mut Ctx) {
    c.setc(false);
}

pub fn realm_shot_place(c: &mut Ctx) {
    c.a[14] = c.ld(c.a[0] + 0xB0, 0);
    c.a[14] = c.sll(c.a[14], 0x10);
    c.a[4] = c.ld(c.a[0] + 0x90, 0);
    c.a[4] = c.add(c.a[4], 0x4);
    c.a[4] = c.movy(c.a[14], c.a[4]);
    if c.call(super::obj::obj_set_xy, 0xFFAC_F670) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFAC_F6A0) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FFFB);
    c.st_(c.a[8] + 0x70, 1, c.a[0]);
}

/// sound 80h, a shot above P1's ship, y speed -5
pub fn realm_shoot1(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    if c.call(super::sound::sound_call, 0xFFAC_F3A0) {
        return;
    }
    c.a[0] = c.movi(0xC0C);
    c.a[3] = c.movi(0x0006_0002);
    if c.call(super::create::box_obj_create, 0xFFAC_F420) {
        return;
    }
    c.a[0] = c.ld(0x010B_8EA0, 1);
    if super::call_ptr(c, 0xFFAC_F5D0, 0xFFAC_F470) {  // realm_shot_place
        return;
    }
    c.st_(c.a[2], 1, c.a[8]);
}

pub fn realm_shoot2(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    if c.call(super::sound::sound_call, 0xFFAC_F4E0) {
        return;
    }
    c.a[0] = c.movi(0xC0C);
    c.a[3] = c.movi(0x0006_0002);
    if c.call(super::create::box_obj_create, 0xFFAC_F560) {
        return;
    }
    c.a[0] = c.ld(0x010B_8F60, 1);
    if super::call_ptr(c, 0xFFAC_F5D0, 0xFFAC_F5B0) {  // realm_shot_place
        return;
    }
    c.st_(c.a[2], 1, c.a[8]);
}

/// A0 = -1 left / +1 right (IN0 bits 2/3)
pub fn realm_stick1(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[14] = c.ld(0x0187_FF80, 0);
    c.btst(c.a[14], 0x2);
    if c.cc(Cc::Ne) {
        return realm_stick1_f760(c);
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    realm_stick1_f760(c);
}

fn realm_stick1_f760(c: &mut Ctx) {
    c.btst(c.a[14], 0x3);
    if c.cc(Cc::Ne) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x1);
}

/// IN0 bits 10/11
pub fn realm_stick2(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[14] = c.ld(0x0187_FF80, 0);
    c.btst(c.a[14], 0xA);
    if c.cc(Cc::Ne) {
        return realm_stick2_f810(c);
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    realm_stick2_f810(c);
}

fn realm_stick2_f810(c: &mut Ctx) {
    c.btst(c.a[14], 0xB);
    if c.cc(Cc::Ne) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x1);
}

/// realm_explosion at A0's x/y, obj_remove, A0 = 0
pub fn realm_ship_explode(c: &mut Ctx) {
    c.a[14] = c.ld(c.a[0] + 0xB0, 0);
    c.a[14] = c.sll(c.a[14], 0x10);
    c.a[4] = c.ld(c.a[0] + 0x90, 0);
    c.a[4] = c.movy(c.a[14], c.a[4]);
    if super::call_ptr(c, 0xFFAD_4050, 0xFFAD_0180) {  // realm_explosion
        return;
    }
    if c.call(super::objlist::obj_remove, 0xFFAD_01B0) {
        return;
    }
    c.a[0] = c.clr();
}

/// realm_burst at the shot's x/y, then obj_remove
pub fn realm_shot_burst(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[9]);
    c.a[14] = c.ld(c.a[8] + 0xB0, 0);
    c.a[14] = c.sll(c.a[14], 0x10);
    c.a[4] = c.ld(c.a[8] + 0x90, 0);
    c.a[4] = c.movy(c.a[14], c.a[4]);
    if super::call_ptr(c, 0xFFAD_45B0, 0xFFAD_08A0) {  // realm_burst
        return;
    }
    super::jump_ptr(c, 0xFF80_7440);  // obj_remove
}

/// at A4 (ship hit)
pub fn realm_explosion(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 7, 9]);
    c.a[1] = c.movi(0x1A);
    c.a[7] = c.movi(0xFFAD_4130);
    c.a[9] = c.mov(c.a[4]);
    if c.call(super::process::process_create, 0xFFAD_4100) {
        return;
    }
    c.mmfm_sp(&[0, 1, 7, 9]);
}

/// at A4 (enemy shot)
pub fn realm_burst(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 7, 9]);
    c.a[1] = c.movi(0x1A);
    c.a[7] = c.movi(0xFFAD_4690);
    c.a[9] = c.mov(c.a[4]);
    if c.call(super::process::process_create, 0xFFAD_4660) {
        return;
    }
    c.mmfm_sp(&[0, 1, 7, 9]);
}

pub fn realm_ship2_create(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD6_9640);
    if c.call(super::create::obj_create_flag1, 0xFFAC_E170) {
        return;
    }
    c.a[4] = c.movi(0x00E0_0140);
    if c.call(super::obj::obj_set_xy, 0xFFAC_E1D0) {
        return;
    }
    c.st_(0x010B_8F60, 1, c.a[8]);
    super::jump_ptr(c, 0xFF9B_6660);  // obj_insert_a8
}

pub fn realm_ship1_create(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD6_9520);
    if c.call(super::create::obj_create_flag1, 0xFFAC_E290) {
        return;
    }
    c.a[4] = c.movi(0x00E0_0050);
    if c.call(super::obj::obj_set_xy, 0xFFAC_E2F0) {
        return;
    }
    c.st_(0x010B_8EA0, 1, c.a[8]);
    super::jump_ptr(c, 0xFF9B_6660);  // obj_insert_a8
}

/// A0 = 1 while HP (bit 4) is held
pub fn realm_fire1(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[14] = c.ld(0x0187_FF80, 0);
    c.btst(c.a[14], 0x4);
    if c.cc(Cc::Ne) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x1);
}

/// bit 12
pub fn realm_fire2(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[14] = c.ld(0x0187_FF80, 0);
    c.btst(c.a[14], 0xC);
    if c.cc(Cc::Ne) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x1);
}

/// MOVI A7 at FFACDA40 (CALLA  process_create RETS)
pub fn realm_win_proc(c: &mut Ctx) {
    if c.call(super::sound::sound_send_clear, 0xFFAC_DAE0) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFAC_DB30) {
        return;
    }
    realm_win_proc_b(c);
}

pub fn realm_win_proc_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x6D);
    if c.call(super::sound::sound_call, 0xFFAC_DB80) {
        return;
    }
    super::jump_ptr(c, 0xFFAC_DCE0);
}

/// an object with ypos <= 0 is removed (A0 = 0)
pub fn realm_obj_off_top(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[0] + 0xB0, 0);
    if c.cc(Cc::P) {
        return;
    }
    if c.call(super::objlist::obj_remove, 0xFFAC_EF40) {
        return;
    }
    c.a[0] = c.clr();
}

/// realm_ship_killed's process: sound 1Bh after 30h frames
pub fn realm_ship_killed_sound(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFFAD_0220) {
        return;
    }
    realm_ship_killed_sound_b(c);
}

pub fn realm_ship_killed_sound_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1B);
    if c.call(super::sound::sound_call, 0xFFAD_0270) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// realm_formation (table FFAD19E0), then the formation sway process
pub fn realm_enemies_create(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAD_1660, 0xFFAD_0B30) {  // realm_formation
        return;
    }
    c.a[1] = c.movi(0x1A);
    c.a[7] = c.movi(0xFFAD_0BC0);
    if c.call(super::process::process_create, 0xFFAD_0BB0) {
        return;
    }
}

/// 3 lives each, both ships
pub fn realm_ships_create(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    c.st_(0x010B_8E90, 0, c.a[0]);
    c.st_(0x010B_8F50, 0, c.a[0]);
    if super::call_ptr(c, 0xFFAC_E230, 0xFFAC_E110) {  // realm_ship1_create
        return;
    }
    super::jump_ptr(c, 0xFFAC_E110);  // realm_ship2_create
}

/// realm_ship_killed's process: realm_ship1_create after 64h frames
pub fn realm_ship1_respawn(c: &mut Ctx) {
    c.a[0] = c.movi(0x64);
    if c.call(super::process::process_sleep, 0xFFAD_02F0) {
        return;
    }
    realm_ship1_respawn_b(c);
}

pub fn realm_ship1_respawn_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_E230, 0xFFAD_0310) {  // realm_ship1_create
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// realm_ship_killed's process: realm_ship2_create after 64h frames
pub fn realm_ship2_respawn(c: &mut Ctx) {
    c.a[0] = c.movi(0x64);
    if c.call(super::process::process_sleep, 0xFFAD_0390) {
        return;
    }
    realm_ship2_respawn_b(c);
}

pub fn realm_ship2_respawn_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_E110, 0xFFAD_03B0) {  // realm_ship2_create
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// A8 = enemy: C set if any shot hits it (shot and enemy removed, burst)
pub fn realm_shots_hit(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAD_0440, 0xFFAD_0400) {  // realm_shots1_hit
        return;
    }
    if c.cc(Cc::Lo) {
        return;
    }
    if super::call_ptr(c, 0xFFAD_0690, 0xFFAD_0430) {  // realm_shots2_hit
        return;
    }
}

/// last enemy killed: sound 6Dh, sound off, realm_over after 0C0h frames (at <= 0: every later kill calls it again; moves/realm_win; then a reset to the boot screen)
pub fn realm_win(c: &mut Ctx) {
    c.a[1] = c.movi(0x1A);
    c.a[7] = c.movi(0xFFAC_DAB0);
    if c.call(super::process::process_create, 0xFFAC_DAA0) {
        return;
    }
}

/// a ship out of lives (or the time up): sound 82h, the same
pub fn realm_lose(c: &mut Ctx) {
    c.a[3] = c.movi(0x1A);
    c.a[7] = c.movi(0xFFAC_DC10);
    super::jump_ptr(c, 0xFF96_9DD0);  // process_create
}

pub fn realm_set_over(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x010B_90A0, 0, c.a[0]);
}
