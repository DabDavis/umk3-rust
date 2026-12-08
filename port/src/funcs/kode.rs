//! VS-screen kombat kodes, kode battles and the game-over kode entry.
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
    f!(0xFF98_B970, game_over_kode),
    f!(0xFF9A_9C20, kode_battle_motaro_go),
    f!(0xFF98_D730, kode_digits_row),
    f!(0xFF98_E380, kode_digit_press),
    f!(0xFF98_E600, kode_digit_press_b),
    f!(0xFF98_DD30, kode_entry_timer),
    f!(0xFF98_E070, kode_entry_timer_b),
    f!(0xFF9A_9660, dark_scroll),
    f!(0xFF98_E160, kode_digits_input),
    f!(0xFF9A_6020, kode_no_throws_set),
    f!(0xFF98_D600, kode_digits_match),
    f!(0xFF9A_9000, dark_kombat_proc),
    f!(0xFF9A_9050, dark_kombat_proc_b),
    f!(0xFF9A_91B0, dark_kombat_proc_c),
    f!(0xFF9A_9200, dark_kombat_proc_d),
    f!(0xFF9A_4A20, kode_psycho),
    f!(0xFF9A_5140, kode_battle_motaro),
    f!(0xFF9A_9330, dark_kombat_light),
    f!(0xFF9A_93B0, dark_kombat_light_b),
    f!(0xFF9A_99E0, kode_realm_proc),
    f!(0xFF9A_9A30, kode_realm_proc_b),
    f!(0xFF9A_9AA0, kode_realm_proc_c),
    f!(0xFF9A_6270, vs_kode_message_flash),
    f!(0xFF9A_6380, vs_kode_message_flash_b),
    f!(0xFF9A_6420, vs_kode_message_flash_c),
    f!(0xFF9A_5860, kode_sans_power),
    f!(0xFF9A_5D20, kode_health_p2_53),
    f!(0xFF9A_3EB0, kode_explosive_no_throws),
    f!(0xFF9A_4DA0, psycho_delay),
    f!(0xFFA0_3450, explosive_tagout),
    f!(0xFFA0_3550, explosive_tagout_b),
    f!(0xFF9A_3FF0, kode_explosive),
    f!(0xFF9A_4090, kode_explosive_b),
    f!(0xFF9A_4C90, psycho_proc),
    f!(0xFF9A_4D10, psycho_proc_b),
    f!(0xFF9A_4D90, psycho_proc_c),
    f!(0xFF9A_94E0, dark_on),
    f!(0xFF98_E0D0, kode_timer_image),
    f!(0xFF9A_46A0, kode_stage_busorez),
    f!(0xFF9A_5330, kode_realm),
    f!(0xFF9A_5520, kode_randper),
    f!(0xFF9A_55F0, kode_dark),
    f!(0xFF9A_56C0, kode_p1_quarter),
    f!(0xFF9A_5790, kode_p2_quarter),
    f!(0xFF9A_5A10, kode_p1_half),
    f!(0xFF9A_5AD0, kode_p2_half),
    f!(0xFF9A_4750, kode_silent),
    f!(0xFF9A_4ED0, kode_fast_uppercut_set),
    f!(0xFF9A_4F60, kode_unlimited_run_set),
    f!(0xFF9A_5F10, kode_no_blocking_set),
    f!(0xFF9A_5F90, kode_throws_encouraged),
    f!(0xFF9A_DEF0, kode_flag_set),
    f!(0xFF9A_4100, kode_stage_noob),
    f!(0xFF9A_4160, kode_stage_subway),
    f!(0xFF9A_41C0, kode_stage_street),
    f!(0xFF9A_4220, kode_stage_rooftop),
    f!(0xFF9A_4280, kode_stage_kahns_tower),
    f!(0xFF9A_42E0, kode_stage_bridge),
    f!(0xFF9A_4340, kode_stage_soul_chamber),
    f!(0xFF9A_43A0, kode_stage_bell_tower),
    f!(0xFF9A_4400, kode_stage_temple),
    f!(0xFF9A_4460, kode_stage_graveyard),
    f!(0xFF9A_44C0, kode_stage_pit3),
    f!(0xFF9A_4520, kode_stage_river),
    f!(0xFF9A_4580, kode_stage_scorpions_lair),
    f!(0xFF9A_45E0, kode_stage_kahns_kave),
    f!(0xFF9A_4640, kode_stage_jades_desert),
    f!(0xFF9A_4FF0, kode_battle_smoke),
    f!(0xFF9A_5060, kode_battle_noob),
    f!(0xFF9A_50D0, kode_battle_kahn),
    f!(0xFF9A_5400, kode_no_powerbars),
    f!(0xFF9A_5B90, kode_health_p1_1),
    f!(0xFF9A_5BE0, kode_health_p2_1),
    f!(0xFF9A_5C30, kode_health_p1_29),
    f!(0xFF9A_5C80, kode_health_p2_29),
    f!(0xFF9A_5CD0, kode_health_p1_53),
    f!(0xFF9A_47F0, kode_msg_knowledge),
    f!(0xFF9A_4840, kode_msg_eb),
    f!(0xFF9A_4890, kode_msg_mxv),
    f!(0xFF9A_48E0, kode_msg_ef),
    f!(0xFF9A_4930, kode_msg_rain),
    f!(0xFF9A_4980, kode_msg_tour),
    f!(0xFF9A_49D0, kode_revision),
    f!(0xFF9A_5480, kode_msg_no_fear),
    f!(0xFF9A_54D0, kode_msg_flippers),
    f!(0xFF9A_9BC0, kode_battle_smoke_go),
    f!(0xFF9A_9BE0, kode_battle_noob_go),
    f!(0xFF9A_9C00, kode_battle_kahn_go),
];

/// after game over: kombat_kode_entry unless all three hiddens are unlocked (its checks repeat game_over's, so it always enters the kode screen)
pub fn game_over_kode(c: &mut Ctx) {
    if c.call(super::moves::mileena_check, 0xFF98_B9A0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF98_BA40);  // kombat_kode_entry
    }
    if c.call(super::moves::ermac_check, 0xFF98_B9E0) {
        return;
    }
    if c.cc(Cc::Hs) {
        return super::jump_ptr(c, 0xFF98_BA40);  // kombat_kode_entry
    }
    if c.call(super::moves::classic_subzero_check, 0xFF98_BA20) {
        return;
    }
    if c.cc(Cc::Lo) {
        return super::jump_ptr(c, 0xFF98_D4A0);
    }
    super::jump_ptr(c, 0xFF98_BA40);  // kombat_kode_entry
}

pub fn kode_battle_motaro_go(c: &mut Ctx) {
    c.a[0] = c.movk(0x18);
    super::jump_ptr(c, 0xFF9A_9C30);  // kode_battle
}

/// one row of 10 digit objects (digit_images), chained through obj +20h; one row per locked hidden
pub fn kode_digits_row(c: &mut Ctx) {
    c.mmtm_sp(&[7, 9, 10, 11]);
    c.a[0] = c.movi(0xB0B);
    c.a[3] = c.movi(0x0015_00E8);
    if c.call(super::create::box_obj_create, 0xFF98_D7D0) {
        return;
    }
    c.st_(c.a[8] + 0xB0, 0, c.a[7]);
    if c.call(super::objfx::obj_center_x, 0xFF98_D820) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFF98_D850) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.ld(c.a[10] + 0x90, 0);
    c.a[11] = c.add(c.a[11], 0x2);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[0] = c.movk(0xA);
    kode_digits_row_d8c0(c);
}

fn kode_digits_row_d8c0(c: &mut Ctx) {
    loop {
        c.st_(c.a[13] + 0x1E0, 0, c.a[0]);
        c.a[0] = c.movi(0xFFA9_4050);
        c.a[5] = c.ld(c.a[0], 1);
        if c.call(super::create::obj_create, 0xFF98_D950) {
            return;
        }
        if c.call(super::objlist::obj_insert_a8, 0xFF98_D980) {
            return;
        }
        c.a[0] = c.ld(c.a[10] + 0xB0, 0);
        c.a[0] = c.add(c.a[0], 0x2);
        c.st_(c.a[8] + 0xB0, 0, c.a[0]);
        c.st_(c.a[8] + 0x90, 0, c.a[11]);
        c.st_(c.a[9] + 0x20, 1, c.a[8]);
        c.a[9] = c.mov(c.a[8]);
        c.a[0] = c.clr();
        c.st_(c.a[8] + 0x20, 0, c.a[0]);
        c.a[1] = c.ld(c.a[8] + 0x120, 0);
        c.a[11] = c.add(c.a[11], c.a[1]);
        c.a[11] = c.add(c.a[11], 0x2);
        c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            continue;
        }
        c.mmfm_sp(&[8]);
        c.mmfm_sp(&[7, 9, 10, 11]);
        return;
    }
}

/// A0 = digit: its press word (kode_digit_buttons) -> obj +1D0h = the digit, image, palette
pub fn kode_digit_press(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[2] = c.mov(c.a[0]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFF98_E800);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[1] = c.ld(c.a[0], 0);
    if c.cc(Cc::Eq) {
        return kode_digit_press_e5b0(c);
    }
    c.a[2] = c.sll(c.a[2], 0x4);
    c.a[0] = c.ld(c.a[8] + 0x1D0, 0);
    c.a[0] = c.add(c.a[0], c.a[3]);
    if c.cc(Cc::Pl) {
        return kode_digit_press_e480(c);
    }
    c.a[0] = c.movk(0x9);
    kode_digit_press_e4c0(c);
}

fn kode_digit_press_e480(c: &mut Ctx) {
    c.cmp(c.a[0], 0xA);
    if c.cc(Cc::Lo) {
        return kode_digit_press_e4c0(c);
    }
    c.a[0] = c.clr();
    kode_digit_press_e4c0(c);
}

fn kode_digit_press_e4c0(c: &mut Ctx) {
    c.st_(c.a[8] + 0x1D0, 0, c.a[0]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFA9_4050);
    c.a[1] = c.ld(c.a[0], 1);
    c.a[0] = c.ld(c.a[1] + 0x70, 1);
    if c.call(super::objfx::obj_set_palette, 0xFF98_E580) {
        return;
    }
    if c.call(super::image::obj_set_image_keep, 0xFF98_E5B0) {
        return;
    }
    kode_digit_press_e5b0(c);
}

fn kode_digit_press_e5b0(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.a[0] = c.add(c.a[0], 0x1);
    c.a[8] = c.ld(c.a[8] + 0x20, 1);
}

pub fn kode_digit_press_b(_c: &mut Ctx) {
}

/// process 23h: the entry lasts while it lives (frames 7070-7641 in coin_start)
pub fn kode_entry_timer(c: &mut Ctx) {
    c.a[0] = c.movi(0xF0F);
    c.a[3] = c.movi(0x0014_0016);
    if c.call(super::create::box_obj_create, 0xFF98_DDB0) {
        return;
    }
    c.a[0] = c.movi(0xB7);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objfx::obj_center_x, 0xFF98_DE20) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFF98_DE50) {
        return;
    }
    c.a[10] = c.movk(0x9);
    c.a[0] = c.movi(0xFFB6_43D0);
    c.a[5] = c.ld(c.a[0], 1);
    if c.call(super::create::obj_create, 0xFF98_DED0) {
        return;
    }
    c.a[0] = c.movi(0xB9);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    if c.call(super::objfx::obj_center_x, 0xFF98_DF40) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFF98_DF70) {
        return;
    }
    kode_entry_timer_df70(c);
}

fn kode_entry_timer_df70(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF98_E0D0, 0xFF98_DF90) {  // kode_timer_image
        return;
    }
    c.a[0] = c.movi(0x40);
    c.a[2] = c.ld(0x0187_FF80, 1);
    c.a[2] = c.not(c.a[2]);
    c.a[2] = c.and(c.a[2], 0x0044_0000);
    if c.cc(Cc::Eq) {
        return kode_entry_timer_e040(c);
    }
    c.a[0] = c.movk(0x4);
    kode_entry_timer_e040(c);
}

fn kode_entry_timer_e040(c: &mut Ctx) {
    if c.call(super::process::process_sleep, 0xFF98_E070) {
        return;
    }
    kode_entry_timer_b(c);
}

pub fn kode_entry_timer_b(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return kode_entry_timer_df70(c);
    }
    if super::call_ptr(c, 0xFF98_E0D0, 0xFF98_E0A0) {  // kode_timer_image
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// frame_hook in the dark: moves the saved layers (+80h += +40h, +A0h += +60h), then world_scroll
pub fn dark_scroll(c: &mut Ctx) {
    c.a[11] = c.ld(0x0106_2FD0, 1);
    c.a[11] = c.sub(c.a[11], 0x40);
    dark_scroll_96b0(c);
}

fn dark_scroll_96b0(c: &mut Ctx) {
    loop {
        c.a[11] = c.add(c.a[11], 0x40);
        c.a[0] = c.ld(c.a[11], 1);
        if c.cc(Cc::Eq) {
            return super::jump_ptr(c, 0xFF9A_2E20);  // world_scroll
        }
        if c.cc(Cc::Pl) {
            return dark_scroll_97b0(c);
        }
        c.a[0] = c.ld(c.a[11] + 0x20, 1);
        c.cmp(c.a[0], 0xFF96_2AA0);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[11] = c.add(c.a[11], 0x20);
        continue;
    }
}

fn dark_scroll_97b0(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(c.a[0], 1);
        if c.cc(Cc::Eq) {
            return dark_scroll_96b0(c);
        }
        c.a[1] = c.ld(c.a[0] + 0x80, 1);
        c.a[2] = c.ld(c.a[0] + 0x40, 1);
        c.a[1] = c.add(c.a[1], c.a[2]);
        c.st_(c.a[0] + 0x80, 1, c.a[1]);
        c.a[1] = c.ld(c.a[0] + 0xA0, 1);
        c.a[2] = c.ld(c.a[0] + 0x60, 1);
        c.a[1] = c.add(c.a[1], c.a[2]);
        c.st_(c.a[0] + 0xA0, 1, c.a[1]);
        continue;
    }
}

/// every frame per row: digits 1-5 from P1's HP LP BL LK HK presses, 6-10 from P2's
pub fn kode_digits_input(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[8]);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF98_E600);
    }
    c.a[8] = c.ld(c.a[8] + 0x20, 1);
    c.a[4] = c.clr();
    if c.call(super::vs::kode_step_dir, 0xFF98_E1E0) {
        return;
    }
    c.a[0] = c.clr();
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E210) {  // kode_digit_press
        return;
    }
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E230) {  // kode_digit_press
        return;
    }
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E250) {  // kode_digit_press
        return;
    }
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E270) {  // kode_digit_press
        return;
    }
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E290) {  // kode_digit_press
        return;
    }
    c.a[4] = c.movk(0x8);
    if c.call(super::vs::kode_step_dir, 0xFF98_E2D0) {
        return;
    }
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E2F0) {  // kode_digit_press
        return;
    }
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E310) {  // kode_digit_press
        return;
    }
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E330) {  // kode_digit_press
        return;
    }
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E350) {  // kode_digit_press
        return;
    }
    if super::call_ptr(c, 0xFF98_E380, 0xFF98_E370) {  // kode_digit_press
        return;
    }
}

/// 100100
pub fn kode_no_throws_set(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2AE0, 0, c.a[0]);
    c.a[8] = c.movi(0xFF9A_8350);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// A8 = row, A7 = its kombat_kodes row: C set when digit i == word i - i
pub fn kode_digits_match(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[8]);
    if c.cc(Cc::Eq) {
        return kode_digits_match_d710(c);
    }
    c.a[8] = c.ld(c.a[8] + 0x20, 1);
    c.a[5] = c.clr();
    kode_digits_match_d650(c);
}

fn kode_digits_match_d650(c: &mut Ctx) {
    loop {
        c.a[1] = c.ld(c.a[8] + 0x1D0, 0);
        let a = c.a[7];
        c.a[7] = c.a[7].wrapping_add(c.fsize(0));
        c.a[0] = c.ld(a, 0);
        c.a[0] = c.sub(c.a[0], c.a[5]);
        c.a[5] = c.add(c.a[5], 0x1);
        c.cmp(c.a[1], c.a[0]);
        if c.cc(Cc::Ne) {
            return kode_digits_match_d710(c);
        }
        c.a[8] = c.ld(c.a[8] + 0x20, 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.setc(true);
        return;
    }
}

fn kode_digits_match_d710(c: &mut Ctx) {
    c.setc(false);
}

/// from the fight's start (1062150 set): dark_on; a dark_flash lights it for 18h frames
pub fn dark_kombat_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9A_9050) {
        return;
    }
    dark_kombat_proc_b(c);
}

pub fn dark_kombat_proc_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFF9A_9080) {
        return;
    }
    c.a[0] = c.ld(0x0106_2150, 0);
    if c.cc(Cc::Eq) {
        return dark_kombat_proc(c);
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2FC0, 0, c.a[0]);
    c.a[10] = c.ld(0x0105_D830, 1);
    c.st_(0x0106_2FD0, 1, c.a[10]);
    c.a[0] = c.movi(0x8);
    if c.call(super::process::process_sleep, 0xFF9A_91B0) {
        return;
    }
    dark_kombat_proc_c(c);
}

pub fn dark_kombat_proc_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_94E0, 0xFF9A_91D0) {  // dark_on
        return;
    }
    dark_kombat_proc_91d0(c);
}

fn dark_kombat_proc_91d0(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    if super::call_ptr(c, 0xFF9A_9330, 0xFF9A_9200) {  // dark_kombat_light
        return;
    }
    dark_kombat_proc_d(c);
}

pub fn dark_kombat_proc_d(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_2FC0, 0);
    if c.cc(Cc::Eq) {
        return dark_kombat_proc_91d0(c);
    }
    if super::call_ptr(c, 0xFF9A_95C0, 0xFF9A_9260) {  // light_on
        return;
    }
    dark_kombat_proc_9260(c);
}

fn dark_kombat_proc_9260(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(0x0106_2FC0, 0);
        if c.cc(Cc::Eq) {
            return dark_kombat_proc_c(c);
        }
        c.a[1] = c.clr();
        c.st_(0x0106_2FC0, 0, c.a[1]);
        if super::call_ptr(c, 0xFF9A_9330, 0xFF9A_9300) {  // dark_kombat_light
            return;
        }
        if super::call_ptr(c, 0xFF9A_94E0, 0xFF9A_9320) {  // dark_on
            return;
        }
        continue;
    }
}

/// 985125 "Psycho kombat": fast uppercut, unlimited run, no blocking,
pub fn kode_psycho(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2BE0, 0, c.a[0]);
    c.st_(0x0106_2BF0, 0, c.a[0]);
    c.st_(0x0106_2B00, 0, c.a[0]);
    c.a[1] = c.movi(0x22);
    c.a[7] = c.movi(0xFF9A_4C90);
    if c.call(super::process::process_create, 0xFF9A_4B40) {
        return;
    }
    c.a[1] = c.movi(0x21);
    c.a[7] = c.movi(0xFF9A_8A40);
    if c.call(super::process::process_create, 0xFF9A_4BC0) {
        return;
    }
    c.a[1] = c.movi(0x1D);
    c.a[7] = c.movi(0xFF9A_9000);
    if c.call(super::process::process_create, 0xFF9A_4C40) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_7830);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 969141 "Winner of this round battles Motaro"
pub fn kode_battle_motaro(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_7E30);
    c.a[14] = c.movi(0xFF9A_9C20);
    super::jump_ptr(c, 0xFF9A_51A0);  // kode_battle_setup
}

/// dark_kombat_proc: each frame while both live (kode battle ...) light_on at the end
pub fn dark_kombat_light(c: &mut Ctx) {
    c.mmfm_sp(&[9]);
    c.a[8] = c.mov(c.a[0]);
    dark_kombat_light_9360(c);
}

fn dark_kombat_light_9360(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF9A_93B0) {
        return;
    }
    dark_kombat_light_b(c);
}

pub fn dark_kombat_light_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A60, 0);
    if c.cc(Cc::Eq) {
        return dark_kombat_light_9490(c);
    }
    c.a[0] = c.ld(0x0106_1610, 0);
    if c.cc(Cc::Eq) {
        return dark_kombat_light_9490(c);
    }
    c.a[0] = c.ld(0x0106_2230, 0);
    if c.cc(Cc::Ne) {
        return dark_kombat_light_9490(c);
    }
    c.a[8] = c.a[8].wrapping_sub(1);
    if c.a[8] != 0 {
        return dark_kombat_light_9360(c);
    }
    c.jump = Some(c.a[9]);
}

fn dark_kombat_light_9490(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_95C0, 0xFF9A_94B0) {  // light_on
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// 80h frames, then hidden_realm
pub fn kode_realm_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    if c.call(super::process::process_sleep, 0xFF9A_9A30) {
        return;
    }
    kode_realm_proc_b(c);
}

pub fn kode_realm_proc_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9A_9A30, 0xFFAC_CDA0);  // hidden_realm
}

pub fn kode_realm_proc_c(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF9A_9AD0) {
        return;
    }
    c.a[1] = c.movi(0x11);
    c.a[7] = c.movi(0xFF81_37E0);
    if c.call(super::process::process_create, 0xFF9A_9B50) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2100, 0, c.a[0]);
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// vs_kode_message's process: pal_cycle_proc (id 1Fh, table FF9A89F0) for 50h frames, then objects and processes 1Fh killed
pub fn vs_kode_message_flash(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF9A_89F0);
    c.a[1] = c.movi(0x1F);
    c.a[7] = c.movi(0xFF9B_77F0);
    if c.call(super::process::process_create, 0xFF9A_6320) {
        return;
    }
    c.a[11] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x50);
    if c.call(super::process::process_sleep, 0xFF9A_6380) {
        return;
    }
    vs_kode_message_flash_b(c);
}

pub fn vs_kode_message_flash_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F);
    if c.call(super::misc::obj_kill_id, 0xFF9A_63D0) {
        return;
    }
    c.a[0] = c.movi(0x1F);
    if c.call(super::process::process_kill_id, 0xFF9A_6420) {
        return;
    }
    vs_kode_message_flash_c(c);
}

pub fn vs_kode_message_flash_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// 044440 "Unikoriv referri: sans power": both health 1, wins 1
pub fn kode_sans_power(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_0A90, 0, c.a[0]);
    c.st_(0x0106_1640, 0, c.a[0]);
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9A_5B90);
    if c.call(super::process::process_create, 0xFF9A_5950) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9A_5BE0);
    if c.call(super::process::process_create, 0xFF9A_59D0) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_7600);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// kode_p2_half's process: kode_health_set side 60h (P2) to 53h
pub fn kode_health_p2_53(c: &mut Ctx) {
    c.a[11] = c.movi(0x60);
    c.a[10] = c.movi(0x53);
    super::jump_ptr(c, 0xFF9A_5D60);  // kode_health_set
}

/// 022220, 2 on 2 only
pub fn kode_explosive_no_throws(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF9A_5EE0);
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2AE0, 0, c.a[0]);
    c.a[0] = c.movi(0x4);
    if super::call_ptr(c, 0xFF9A_DEF0, 0xFF9A_3FB0) {  // kode_flag_set
        return;
    }
    c.a[8] = c.movi(0xFF9A_88C0);
    super::jump_ptr(c, 0xFF9A_4090);
}

/// A0 = random 20h..3Fh frames; round over -> hud_show, process_die
pub fn psycho_delay(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_22A0, 0);
    if c.cc(Cc::Ne) {
        return psycho_delay_4e50(c);
    }
    c.a[0] = c.movi(0x20);
    c.a[1] = c.movi(0x20);
    super::jump_ptr(c, 0xFF9A_F680);  // random_range
}

fn psycho_delay_4e50(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    if c.call(super::hud::hud_show, 0xFF9A_4EA0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// opp entry: no shadow, misc proc 33h (misc_explode), unhittable
pub fn explosive_tagout(c: &mut Ctx) {
    if c.call(super::obj::flags_no_shadow, 0xFFA0_3480) {
        return;
    }
    c.a[0] = c.movi(0x33);
    if c.call(super::combo::spawn_misc_proc, 0xFFA0_34D0) {
        return;
    }
    if c.call(super::obj::flags_set_unhittable, 0xFFA0_3500) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFFA0_3550) {
        return;
    }
    explosive_tagout_b(c);
}

pub fn explosive_tagout_b(c: &mut Ctx) {
    if c.call(super::obj::set_on_ground, 0xFFA0_3580) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// 227227, 2 on 2 only (flag 4): the fighter tagged out explodes (explosive_tagout)
pub fn kode_explosive(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Ne) {
        return super::jump_ptr(c, 0xFF9A_5EE0);
    }
    c.a[8] = c.movi(0xFF9A_8830);
    kode_explosive_b(c);
}

pub fn kode_explosive_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x4);
    if super::call_ptr(c, 0xFF9A_DEF0, 0xFF9A_40E0) {  // kode_flag_set
        return;
    }
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// powerbars off and on at random times (20h..3Fh frames)
pub fn psycho_proc(c: &mut Ctx) {
    if c.call(super::hud::hud_hide, 0xFF9A_4CC0) {
        return;
    }
    if super::call_ptr(c, 0xFF9A_4DA0, 0xFF9A_4CE0) {  // psycho_delay
        return;
    }
    if c.call(super::process::process_sleep, 0xFF9A_4D10) {
        return;
    }
    psycho_proc_b(c);
}

pub fn psycho_proc_b(c: &mut Ctx) {
    if c.call(super::hud::hud_show, 0xFF9A_4D40) {
        return;
    }
    if super::call_ptr(c, 0xFF9A_4DA0, 0xFF9A_4D60) {  // psycho_delay
        return;
    }
    if c.call(super::process::process_sleep, 0xFF9A_4D90) {
        return;
    }
    psycho_proc_c(c);
}

pub fn psycho_proc_c(c: &mut Ctx) {
    psycho_proc(c);
}

/// frame_hook = dark_scroll, world_layers = 0 (saved in 1062FD0): only the HUD is drawn
pub fn dark_on(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9A_9660);
    c.st_(0x0105_D850, 1, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0106_2FC0, 0, c.a[0]);
    c.st_(0x0105_D830, 1, c.a[0]);
}

/// the timer object's image = digit A10 (FFB643D0), obj_set_image_keep
pub fn kode_timer_image(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[10]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFFB6_43D0);
    c.a[1] = c.ld(c.a[0], 1);
    super::jump_ptr(c, 0xFF80_7AD0);  // obj_set_image_keep
}

/// VS kode: kode_stage_set stage 10h ("KOMBAT ZONE: SCISLAC BUSOREZ")
pub fn kode_stage_busorez(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_73A0);
    c.a[11] = c.movi(0x10);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// 642468 "You are entering the land of Rellim": kode_realm_proc
pub fn kode_realm(c: &mut Ctx) {
    c.a[1] = c.movi(0x5);
    c.a[7] = c.movi(0xFF9A_99E0);
    if c.call(super::process::process_create, 0xFF9A_53B0) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_7F50);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 460460 and 444444 "Randper kombat": randper_proc
pub fn kode_randper(c: &mut Ctx) {
    c.a[1] = c.movi(0x21);
    c.a[7] = c.movi(0xFF9A_8A40);
    if c.call(super::process::process_create, 0xFF9A_55A0) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_82D0);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 688422 "Dark kombat": dark_kombat_proc
pub fn kode_dark(c: &mut Ctx) {
    c.a[1] = c.movi(0x1D);
    c.a[7] = c.movi(0xFF9A_9000);
    if c.call(super::process::process_create, 0xFF9A_5670) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_87D0);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 707000: 29h
pub fn kode_p1_quarter(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9A_5C30);
    if c.call(super::process::process_create, 0xFF9A_5740) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_8650);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 000707
pub fn kode_p2_quarter(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9A_5C80);
    if c.call(super::process::process_create, 0xFF9A_5810) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_8710);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 033000: P1's health 53h (kode_health_set)
pub fn kode_p1_half(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9A_5CD0);
    if c.call(super::process::process_create, 0xFF9A_5A90) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_8510);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 000033
pub fn kode_p2_half(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9A_5D20);
    if c.call(super::process::process_create, 0xFF9A_5B50) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_85B0);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 300300 "Silent kombat" (flag 1)
pub fn kode_silent(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if super::call_ptr(c, 0xFF9A_DEF0, 0xFF9A_47A0) {  // kode_flag_set
        return;
    }
    c.a[8] = c.movi(0xFF9A_7590);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 788322
pub fn kode_fast_uppercut_set(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2BE0, 0, c.a[0]);
    c.a[8] = c.movi(0xFF9A_7910);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 466466
pub fn kode_unlimited_run_set(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2BF0, 0, c.a[0]);
    c.a[8] = c.movi(0xFF9A_78A0);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 020020
pub fn kode_no_blocking_set(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2B00, 0, c.a[0]);
    c.a[8] = c.movi(0xFF9A_8480);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 010010 (flag 2)
pub fn kode_throws_encouraged(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if super::call_ptr(c, 0xFF9A_DEF0, 0xFF9A_5FE0) {  // kode_flag_set
        return;
    }
    c.a[8] = c.movi(0xFF9A_83E0);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// kode_flags |= A0
pub fn kode_flag_set(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_2D10, 1);
    c.a[1] = c.or(c.a[1], c.a[0]);
    c.st_(0x0106_2D10, 1, c.a[1]);
}

/// VS kode: kode_stage_set stage 18h
pub fn kode_stage_noob(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_7490);
    c.a[11] = c.movi(0x18);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage 0h
pub fn kode_stage_subway(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_68A0);
    c.a[11] = c.movi(0x0);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage 1h
pub fn kode_stage_street(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6940);
    c.a[11] = c.movi(0x1);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage 3h
pub fn kode_stage_rooftop(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_69E0);
    c.a[11] = c.movi(0x3);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage 4h
pub fn kode_stage_kahns_tower(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6A90);
    c.a[11] = c.movi(0x4);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage 5h
pub fn kode_stage_bridge(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6B60);
    c.a[11] = c.movi(0x5);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage 6h
pub fn kode_stage_soul_chamber(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6C20);
    c.a[11] = c.movi(0x6);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage 7h
pub fn kode_stage_bell_tower(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6CF0);
    c.a[11] = c.movi(0x7);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage 8h
pub fn kode_stage_temple(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6DB0);
    c.a[11] = c.movi(0x8);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage 9h
pub fn kode_stage_graveyard(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6E90);
    c.a[11] = c.movi(0x9);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage Ah
pub fn kode_stage_pit3(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6F70);
    c.a[11] = c.movi(0xA);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage Bh
pub fn kode_stage_river(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_7030);
    c.a[11] = c.movi(0xB);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage Ch
pub fn kode_stage_scorpions_lair(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_7100);
    c.a[11] = c.movi(0xC);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage Dh
pub fn kode_stage_kahns_kave(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_71F0);
    c.a[11] = c.movi(0xD);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// VS kode: kode_stage_set stage Eh
pub fn kode_stage_jades_desert(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_72C0);
    c.a[11] = c.movi(0xE);
    super::jump_ptr(c, 0xFF9A_4700);  // kode_stage_set
}

/// 205205
pub fn kode_battle_smoke(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_7A80);
    c.a[14] = c.movi(0xFF9A_9BC0);
    super::jump_ptr(c, 0xFF9A_51A0);  // kode_battle_setup
}

/// 769342
pub fn kode_battle_noob(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_7BA0);
    c.a[14] = c.movi(0xFF9A_9BE0);
    super::jump_ptr(c, 0xFF9A_51A0);  // kode_battle_setup
}

/// 033564
pub fn kode_battle_kahn(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_7CF0);
    c.a[14] = c.movi(0xFF9A_9C00);
    super::jump_ptr(c, 0xFF9A_51A0);  // kode_battle_setup
}

/// 987123
pub fn kode_no_powerbars(c: &mut Ctx) {
    if c.call(super::hud::hud_hide, 0xFF9A_5430) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_7A10);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// kode_sans_power's process: kode_health_set side 80h (P1) to 1
pub fn kode_health_p1_1(c: &mut Ctx) {
    c.a[11] = c.movi(0x80);
    c.a[10] = c.movi(0x1);
    super::jump_ptr(c, 0xFF9A_5D60);  // kode_health_set
}

/// kode_sans_power's process: kode_health_set side 60h (P2) to 1
pub fn kode_health_p2_1(c: &mut Ctx) {
    c.a[11] = c.movi(0x60);
    c.a[10] = c.movi(0x1);
    super::jump_ptr(c, 0xFF9A_5D60);  // kode_health_set
}

/// kode_p1_quarter's process: kode_health_set side 80h (P1) to 29h
pub fn kode_health_p1_29(c: &mut Ctx) {
    c.a[11] = c.movi(0x80);
    c.a[10] = c.movi(0x29);
    super::jump_ptr(c, 0xFF9A_5D60);  // kode_health_set
}

/// kode_p2_quarter's process: kode_health_set side 60h (P2) to 29h
pub fn kode_health_p2_29(c: &mut Ctx) {
    c.a[11] = c.movi(0x60);
    c.a[10] = c.movi(0x29);
    super::jump_ptr(c, 0xFF9A_5D60);  // kode_health_set
}

/// kode_p1_half's process: kode_health_set side 80h (P1) to 53h
pub fn kode_health_p1_53(c: &mut Ctx) {
    c.a[11] = c.movi(0x80);
    c.a[10] = c.movi(0x53);
    super::jump_ptr(c, 0xFF9A_5D60);  // kode_health_set
}

/// 123926 "There is no knowledge that is not power"
pub fn kode_msg_knowledge(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_76F0);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 004400 "Whatcha gun do ? - E.B."
pub fn kode_msg_eb(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6450);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 448844 "Don't jump at me - MXV"
pub fn kode_msg_mxv(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6510);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 122221 "Skunky !! - E.F."
pub fn kode_msg_ef(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_65D0);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 717313 "Rain can be found in the graveyard"
pub fn kode_msg_rain(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6660);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 550550 "See the Mortal Kombat live tour !!"
pub fn kode_msg_tour(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_6780);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 999999 "Revision 1.2"
pub fn kode_revision(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_42D0);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 282282 "No fear = EB button, skydive, max countdown"
pub fn kode_msg_no_fear(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_8070);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// 987666 "Hold flippers during casino run"
pub fn kode_msg_flippers(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_81D0);
    super::jump_ptr(c, 0xFF9A_6090);  // vs_kode_message
}

/// A0 = 16h, kode_battle
pub fn kode_battle_smoke_go(c: &mut Ctx) {
    c.a[0] = c.movk(0x16);
    super::jump_ptr(c, 0xFF9A_9C30);  // kode_battle
}

pub fn kode_battle_noob_go(c: &mut Ctx) {
    c.a[0] = c.movk(0x17);
    super::jump_ptr(c, 0xFF9A_9C30);  // kode_battle
}

/// 19h
pub fn kode_battle_kahn_go(c: &mut Ctx) {
    c.a[0] = c.movk(0x19);
    super::jump_ptr(c, 0xFF9A_9C30);  // kode_battle
}
