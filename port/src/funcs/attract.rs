//! Attract mode: demos, bios, cast, endings, streaks, winner screens.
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
    f!(0xFFB6_9570, streaks_column),
    f!(0xFFB6_9790, streaks_column_b),
    f!(0xFFB6_98C0, streaks_column_c),
    f!(0xFFB6_99A0, streaks_column_d),
    f!(0xFFB6_9A80, streaks_column_e),
    f!(0xFFB6_9C10, streaks_column_f),
    f!(0xFF9B_E200, demo_play),
    f!(0xFF9B_EAD0, demo_play_b),
    f!(0xFF97_5970, ending_pages),
    f!(0xFF97_5A40, ending_pages_b),
    f!(0xFFB6_AD40, streak_entry_read),
    f!(0xFF99_4EA0, cast_jump_in),
    f!(0xFF99_5150, cast_jump_in_b),
    f!(0xFF99_5200, cast_jump_in_c),
    f!(0xFF9C_0440, attract_vs_fight),
    f!(0xFF9C_05E0, attract_vs_fight_b),
    f!(0xFF9C_06B0, attract_vs_fight_c),
    f!(0xFF9C_0780, attract_vs_fight_d),
    f!(0xFF9C_0850, attract_vs_fight_e),
    f!(0xFF9C_08A0, attract_vs_fight_f),
    f!(0xFF9C_1860, attract_bio),
    f!(0xFF9C_1920, attract_bio_b),
    f!(0xFF9C_1990, attract_bio_c),
    f!(0xFF9C_1AD0, attract_bio_d),
    f!(0xFF9C_1B70, attract_bio_e),
    f!(0xFF9C_1C10, attract_bio_f),
    f!(0xFF9C_1CC0, attract_bio_g),
    f!(0xFF99_25A0, winner_line),
    f!(0xFF99_26A0, winner_line_b),
    f!(0xFF99_27C0, winner_line_c),
    f!(0xFF99_21E0, winner_backdrop_text),
    f!(0xFF99_22D0, winner_backdrop_text_b),
    f!(0xFF99_2320, winner_backdrop_text_c),
    f!(0xFF99_23C0, winner_backdrop_text_d),
    f!(0xFF99_2410, winner_backdrop_text_e),
    f!(0xFF99_24B0, winner_backdrop_text_f),
    f!(0xFF99_2500, winner_backdrop_text_g),
    f!(0xFF97_55F0, ending),
    f!(0xFF97_56E0, ending_b),
    f!(0xFF97_5900, ending_c),
    f!(0xFF97_5950, ending_d),
    f!(0xFFB6_9220, streaks_title),
    f!(0xFFB6_8EC0, streaks_screen),
    f!(0xFFB6_9020, streaks_screen_b),
    f!(0xFFB6_90C0, streaks_screen_c),
    f!(0xFFB6_91F0, streaks_screen_d),
    f!(0xFF9B_EED0, attract_knowledge),
    f!(0xFF9B_EFC0, attract_knowledge_b),
    f!(0xFF9B_F050, attract_knowledge_c),
    f!(0xFF9B_F140, attract_knowledge_d),
    f!(0xFF81_6AC0, attract_fight_proc),
    f!(0xFF81_6DA0, attract_fight_proc_b),
    f!(0xFF9B_DF80, attract_demo_fights),
    f!(0xFF9B_E130, attract_demo_fights_b),
    f!(0xFF97_4B60, treasure_box_create),
    f!(0xFF9C_1CF0, bio_backdrop),
    f!(0xFF9C_1E60, bio_backdrop_b),
    f!(0xFFB6_9D70, streaks_row_text),
    f!(0xFFB6_9EB0, streaks_row_text_b),
    f!(0xFF97_4D20, treasure_cursor_at),
    f!(0xFF97_4E40, treasure_box_center),
    f!(0xFF9C_1F40, bio_text),
    f!(0xFF9C_2040, bio_text_b),
    f!(0xFF97_5100, treasure_blink_start),
    f!(0xFF97_51F0, treasure_blink_proc),
    f!(0xFF97_5240, treasure_blink_proc_b),
    f!(0xFF97_5280, treasure_blink_proc_c),
    f!(0xFF9A_D1C0, credits_sides_drop),
    f!(0xFFB3_B1B0, demo_dizzy),
    f!(0xFFB3_B280, demo_dizzy_b),
    f!(0xFF99_5430, cast_walk_off_later),
    f!(0xFF99_5480, cast_walk_off_later_b),
    f!(0xFF97_52D0, treasure_blink_set),
    f!(0xFF97_5360, treasure_blink_set_b),
    f!(0xFF9B_97E0, z_set_51_a5),
    f!(0xFFB6_A510, streaks_backdrop),
    f!(0xFF99_2530, winner_line_n),
    f!(0xFF80_BE50, tournament_round_draw),
];

/// A0 = first rank, A7 = record: "%d" rank, initials "%c" and "%d WINS IN A ROW" per row
pub fn streaks_column(c: &mut Ctx) {
    c.a[5] = c.sll(c.a[5], 0x10);
    c.st_(c.a[13] + 0x100, 1, c.a[5]);
    streaks_column_95a0(c);
}

fn streaks_column_95a0(c: &mut Ctx) {
    c.st_(c.a[13] + 0x120, 0, c.a[14]);
    c.st_(c.a[13] + 0x1E0, 0, c.a[0]);
    c.a[10] = c.mov(c.a[9]);
    c.mmtm_sp(&[0, 1, 2, 3, 4, 7, 9, 10]);
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.st_(0x0106_2240, 0, c.a[0]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[10]);
    c.a[8] = c.movi(0xFFB6_A090);
    if c.call(super::text::text_block_load, 0xFFB6_96D0) {
        return;
    }
    c.mmfm_sp(&[14]);
    c.a[9] = c.movy(c.a[14], c.a[9]);
    c.a[5] = c.ld(c.a[13] + 0x100, 1);
    super::pstk_call(c, 0xFFB6_9720, 0xFFB6_C200);  // text_print
}

pub fn streaks_column_b(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 7, 9, 10]);
    if super::call_ptr(c, 0xFFB6_AD40, 0xFFB6_97D0) {  // streak_entry_read
        return;
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[7]);
    c.a[10] = c.add(c.a[10], 0x3D);
    c.a[0] = c.add(c.a[0], 0x41);
    c.st_(0x0106_2240, 0, c.a[0]);
    super::pstk_call(c, 0xFFB6_9850, 0xFFB6_9D70);  // streaks_row_text
}

pub fn streaks_column_c(c: &mut Ctx) {
    c.a[1] = c.add(c.a[1], 0x41);
    c.st_(0x0106_2240, 0, c.a[1]);
    c.a[10] = c.add(c.a[10], 0xD);
    super::pstk_call(c, 0xFFB6_9930, 0xFFB6_9D70);  // streaks_row_text
}

pub fn streaks_column_d(c: &mut Ctx) {
    c.a[2] = c.add(c.a[2], 0x41);
    c.st_(0x0106_2240, 0, c.a[2]);
    c.a[10] = c.add(c.a[10], 0xD);
    super::pstk_call(c, 0xFFB6_9A10, 0xFFB6_9D70);  // streaks_row_text
}

pub fn streaks_column_e(c: &mut Ctx) {
    c.st_(0x0106_2240, 0, c.a[3]);
    c.a[10] = c.add(c.a[10], 0xE0);
    c.mmtm_sp(&[0, 1, 2, 3, 4, 9, 10]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[10]);
    c.a[8] = c.movi(0xFFB6_A290);
    if c.call(super::text::text_block_load, 0xFFB6_9B60) {
        return;
    }
    c.a[5] = c.ld(c.a[13] + 0x100, 1);
    c.mmfm_sp(&[9]);
    super::pstk_call(c, 0xFFB6_9BA0, 0xFFB6_C200);  // text_print
}

pub fn streaks_column_f(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 9, 10]);
    c.mmfm_sp(&[7]);
    c.a[9] = c.add(c.a[9], 0x000E_0000);
    c.a[7] = c.add(c.a[7], 0x90);
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.add(c.a[0], 0x1);
    c.a[14] = c.ld(c.a[13] + 0x120, 0);
    c.a[14] = c.a[14].wrapping_sub(1);
    if c.a[14] != 0 {
        return streaks_column_95a0(c);
    }
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if c.call(super::cmos::cmos_page_0_ret, 0xFFB6_9D40) {
        return;
    }
    c.mmfm_sp(&[0]);
}

/// A11 = demo: +10h p1_char, +20h p2_char, then a scripted fight
pub fn demo_play(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    demo_play_e220(c);
}

fn demo_play_e220(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF9B_E250) {
        return;
    }
    c.a[0] = c.ld(c.a[11] + 0x10, 0);
    c.st_(0x0106_0A30, 0, c.a[0]);
    c.a[0] = c.ld(c.a[11] + 0x20, 0);
    c.st_(0x0106_15E0, 0, c.a[0]);
    if c.call(super::hud::hud_setup, 0xFF9B_E320) {
        return;
    }
    c.a[0] = c.movi(0xFFDD_6F30);
    if c.call(super::palette::palette_get, 0xFF9B_E380) {
        return;
    }
    c.a[0] = c.movi(0xFF9A_2E20);
    c.st_(0x0105_D850, 1, c.a[0]);
    if c.call(super::hud::wins_icons_show, 0xFF9B_E410) {
        return;
    }
    if c.call(super::hud::hud_idle_side, 0xFF9B_E440) {
        return;
    }
    if c.call(super::hud::match_wins_show, 0xFF9B_E470) {
        return;
    }
    if c.call(super::hud::hud_show, 0xFF9B_E4A0) {
        return;
    }
    c.a[1] = c.movi(0xA6);
    c.st_(0x0106_0A60, 0, c.a[1]);
    c.st_(0x0106_1610, 0, c.a[1]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.cc(Cc::Mi) {
        return demo_play_eaf0(c);
    }
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFF95_01F0);
    c.a[0] = c.ld(c.a[0], 1);
    if c.call(super::bg::stage_bg_setup, 0xFF9B_E5B0) {
        return;
    }
    if c.call(super::bg::bg_stream, 0xFF9B_E5D0) {
        return;
    }
    c.a[1] = c.movi(0x7);
    c.a[7] = c.movi(0xFF94_7A10);
    if c.call(super::process::process_create, 0xFF9B_E650) {
        return;
    }
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    c.st_(0x0106_0A30, 0, c.a[0]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    c.st_(0x0106_15E0, 0, c.a[0]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[11]);
    if c.call(super::fighter::fighters_create, 0xFF9B_E710) {
        return;
    }
    c.mmfm_sp(&[11]);
    c.a[2] = c.ld(0x0105_DAE0, 0);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[7] = c.ld(a, 0);
    c.a[7] = c.add(c.a[7], c.a[2]);
    c.a[0] = c.ld(0x0106_09D0, 1);
    c.st_(c.a[0] + 0x90, 0, c.a[7]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[7] = c.ld(a, 0);
    c.a[7] = c.add(c.a[7], c.a[2]);
    c.a[0] = c.ld(0x0106_1580, 1);
    c.st_(c.a[0] + 0x90, 0, c.a[7]);
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[7] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return demo_play_e8b0(c);
    }
    c.a[0] = c.ld(0x0106_0A10, 1);
    c.st_(c.a[0] + 0xE0, 1, c.a[7]);
    demo_play_e8b0(c);
}

fn demo_play_e8b0(c: &mut Ctx) {
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(1));
    c.a[7] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return demo_play_e920(c);
    }
    c.a[0] = c.ld(0x0106_15C0, 1);
    c.st_(c.a[0] + 0xE0, 1, c.a[7]);
    demo_play_e920(c);
}

fn demo_play_e920(c: &mut Ctx) {
    c.a[1] = c.movi(0x9);
    c.a[7] = c.movi(0xFF96_EBE0);
    if c.call(super::process::process_create, 0xFF9B_E9A0) {
        return;
    }
    c.a[1] = c.movi(0x6);
    c.a[7] = c.movi(0xFF94_8800);
    if c.call(super::process::process_create, 0xFF9B_EA20) {
        return;
    }
    if c.call(super::fighter::both_shadows_on, 0xFF9B_EA50) {
        return;
    }
    if c.call(super::hud::hud_idle_side, 0xFF9B_EA80) {
        return;
    }
    let a = c.a[11];
    c.a[11] = c.a[11].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    if c.cc(Cc::Eq) {
        return demo_play_eaf0(c);
    }
    if c.call(super::process::process_sleep, 0xFF9B_EAD0) {
        return;
    }
    demo_play_b(c);
}

pub fn demo_play_b(c: &mut Ctx) {
    demo_play_e220(c);
}

fn demo_play_eaf0(c: &mut Ctx) {
    c.jump = Some(c.a[10]);
}

/// (ending) process 100h FF996270, then per page: text (ending_text), pictures, waits
pub fn ending_pages(c: &mut Ctx) {
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF99_6270);
    if c.call(super::process::process_create, 0xFF97_59F0) {
        return;
    }
    c.a[0] = c.ld(0x0106_08C0, 1);
    c.st_(c.a[13] + 0x310, 1, c.a[0]);
    ending_pages_b(c);
}

pub fn ending_pages_b(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[11]);
    c.a[9] = c.movi(0x00FF_0100);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[11]);
    super::pstk_call(c, 0xFF97_5A90, 0xFFB6_2FE0);  // text_style_c
}

/// A7 = record: A0-A2 initials, A3 wins, A4 the long; Z when all zero (empty)
pub fn streak_entry_read(c: &mut Ctx) {
    c.mmtm_sp(&[7, 14]);
    c.a[0] = c.ldb(c.a[7]);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[1] = c.ldb(c.a[7]);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[2] = c.ldb(c.a[7]);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[3] = c.ldb(c.a[7]);
    c.a[3] = c.sll(c.a[3], 0x18);
    c.a[3] = c.srl(c.a[3], 0x18);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[14] = c.ldb(c.a[7]);
    c.a[14] = c.sll(c.a[14], 0x18);
    c.a[14] = c.srl(c.a[14], 0x10);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[3] = c.or(c.a[3], c.a[14]);
    c.a[4] = c.ldb(c.a[7]);
    c.a[4] = c.sll(c.a[4], 0x18);
    c.a[4] = c.srl(c.a[4], 0x18);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[14] = c.ldb(c.a[7]);
    c.a[14] = c.sll(c.a[14], 0x18);
    c.a[14] = c.srl(c.a[14], 0x10);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[4] = c.or(c.a[4], c.a[14]);
    c.a[14] = c.ldb(c.a[7]);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[14] = c.sll(c.a[14], 0x18);
    c.a[14] = c.srl(c.a[14], 0x8);
    c.a[4] = c.or(c.a[4], c.a[14]);
    c.a[14] = c.ldb(c.a[7]);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[14] = c.sll(c.a[14], 0x18);
    c.a[4] = c.or(c.a[4], c.a[14]);
    c.a[14] = c.clr();
    c.a[14] = c.or(c.a[14], c.a[0]);
    c.a[14] = c.or(c.a[14], c.a[1]);
    c.a[14] = c.or(c.a[14], c.a[2]);
    c.a[14] = c.or(c.a[14], c.a[3]);
    c.a[14] = c.or(c.a[14], c.a[4]);
    c.a[14] = c.mov(c.a[14]);
    c.mmfm_sp(&[7, 14]);
}

/// cast_of_characters: a fighter dropped in from below at x scroll + A11 (yvel -9.0, anim 16h)
pub fn cast_jump_in(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x190, 1, c.a[0]);
    if c.call(super::fighter::stand_on_floor, 0xFF99_4F00) {
        return;
    }
    let src = c.a[8] + 0xB0;
    let dst = c.a[13] + 0x200;
    c.mvm(src, dst, 0);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.add(c.a[0], 0x90);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.ld(0x0105_DAE0, 0);
    c.a[0] = c.add(c.a[0], c.a[11]);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[9] = c.movk(0x16);
    if c.call(super::obj::char_anim, 0xFF99_5030) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    if c.call(super::anim::anim_step, 0xFF99_5080) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[8] + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(0xFFF7_0000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    cast_jump_in_5100(c);
}

fn cast_jump_in_5100(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF99_5150) {
        return;
    }
    cast_jump_in_b(c);
}

pub fn cast_jump_in_b(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Hi) {
        return cast_jump_in_5100(c);
    }
    cast_jump_in_51b0(c);
}

fn cast_jump_in_51b0(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF99_5200) {
        return;
    }
    cast_jump_in_c(c);
}

pub fn cast_jump_in_c(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFF99_5230) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0xC000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.ld(c.a[13] + 0x200, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Lt) {
        return cast_jump_in_51b0(c);
    }
    if c.call(super::obj::set_on_ground, 0xFF99_5330) {
        return;
    }
    if c.call(super::obj::obj_stop, 0xFF99_5360) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF99_5430);
    if c.call(super::process::process_create, 0xFF99_53E0) {
        return;
    }
    c.st_(c.a[0] + 0x60, 1, c.a[13]);
    super::jump_ptr(c, 0xFFB5_E590);  // victory_pose_ending
}

/// attract: a random pair of 13h (FF9C08F0: p1_char, p2_char), vs_screen, then a demo fight
pub fn attract_vs_fight(c: &mut Ctx) {
    if c.call(super::hud::hud_hide_all, 0xFF9C_0460) {
        return;
    }
    c.a[0] = c.movk(0x13);
    if super::call_ptr(c, 0xFF96_A630, 0xFF9C_04A0) {  // random
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFF9C_08F0);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.st_(0x0106_0A30, 0, c.a[1]);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[1] = c.ld(a, 0);
    c.st_(0x0106_15E0, 0, c.a[1]);
    super::pstk_call(c, 0xFF9C_0570, 0xFFA8_9470);  // vs_screen
}

pub fn attract_vs_fight_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x11);
    c.a[7] = c.movi(0xFF81_6AC0);
    if c.call(super::process::process_create, 0xFF9C_0660) {
        return;
    }
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFF9C_06B0) {
        return;
    }
    attract_vs_fight_c(c);
}

pub fn attract_vs_fight_c(c: &mut Ctx) {
    c.a[1] = c.movi(0x9);
    c.a[7] = c.movi(0xFF96_EBE0);
    if c.call(super::process::process_create, 0xFF9C_0730) {
        return;
    }
    c.a[0] = c.movi(0x300);
    if c.call(super::process::process_sleep, 0xFF9C_0780) {
        return;
    }
    attract_vs_fight_d(c);
}

pub fn attract_vs_fight_d(c: &mut Ctx) {
    if c.call(super::round::stage_sound_send, 0xFF9C_07B0) {
        return;
    }
    if c.call(super::misc::process_kill_transient, 0xFF9C_07E0) {
        return;
    }
    super::pstk_call(c, 0xFF9C_07E0, 0xFF9B_1D20);  // screen_freeze_clear
}

pub fn attract_vs_fight_e(c: &mut Ctx) {
    c.a[0] = c.movi(0x30);
    if c.call(super::process::process_sleep, 0xFF9C_08A0) {
        return;
    }
    attract_vs_fight_f(c);
}

pub fn attract_vs_fight_f(c: &mut Ctx) {
    if c.call(super::hud::hud_hide, 0xFF9C_08D0) {
        return;
    }
    super::jump_ptr(c, 0xFF9C_1350);  // attract_screen_clear
}

/// attract: a character's story page (bio_texts FF9C2300 by proc +230h: "- KANO -\nKANO IS
pub fn attract_bio(c: &mut Ctx) {
    c.a[1] = c.movi(0xFF9C_2300);
    c.st_(c.a[13] + 0x250, 1, c.a[1]);
    super::pstk_call(c, 0xFF9C_18B0, 0xFF9C_1CF0);  // bio_backdrop
}

pub fn attract_bio_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9C_1920, 0xFF9B_1D20);  // screen_freeze_clear
}

pub fn attract_bio_c(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[13] + 0x230, 0);
    c.a[8] = c.sll(c.a[8], 0x5);
    c.a[1] = c.ld(c.a[13] + 0x250, 1);
    c.a[8] = c.add(c.a[8], c.a[1]);
    c.a[8] = c.ld(c.a[8], 1);
    if super::call_ptr(c, 0xFF9C_1F40, 0xFF9C_1A20) {  // bio_text
        return;
    }
    if super::call_ptr(c, 0xFF9B_1FC0, 0xFF9C_1A50) {  // display_restart
        return;
    }
    if c.call(super::obj::frame_task_on, 0xFF9C_1A80) {
        return;
    }
    c.a[0] = c.movi(0x10);
    if c.call(super::process::process_sleep, 0xFF9C_1AD0) {
        return;
    }
    attract_bio_d(c);
}

pub fn attract_bio_d(c: &mut Ctx) {
    c.a[3] = c.movi(0x25);
    if c.call(super::boot::sound_send, 0xFF9C_1B20) {
        return;
    }
    c.a[0] = c.movi(0x280);
    if c.call(super::process::process_sleep, 0xFF9C_1B70) {
        return;
    }
    attract_bio_e(c);
}

pub fn attract_bio_e(c: &mut Ctx) {
    c.a[3] = c.movi(0x27);
    if c.call(super::boot::sound_send, 0xFF9C_1BC0) {
        return;
    }
    c.a[0] = c.movi(0x80);
    if c.call(super::process::process_sleep, 0xFF9C_1C10) {
        return;
    }
    attract_bio_f(c);
}

pub fn attract_bio_f(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFF9C_1C40) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFF9C_1C70) {
        return;
    }
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_sleep, 0xFF9C_1CC0) {
        return;
    }
    attract_bio_g(c);
}

pub fn attract_bio_g(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF9C_1CE0);
}

/// text block FF992A60, text_print A0 ...
pub fn winner_line(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[8] = c.movi(0xFF99_2A60);
    if c.call(super::text::text_block_load, 0xFF99_2610) {
        return;
    }
    c.mmfm_sp(&[8]);
    super::pstk_call(c, 0xFF99_2630, 0xFFB6_C200);  // text_print
}

pub fn winner_line_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2170, 0, c.a[0]);
    c.a[1] = c.movi(0xFFF8_0000);
    if super::call_ptr(c, 0xFF99_29E0, 0xFF99_2730) {  // objs_list1_yvel
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2170, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    if c.call(super::process::process_sleep, 0xFF99_27C0) {
        return;
    }
    winner_line_c(c);
}

pub fn winner_line_c(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2170, 0, c.a[0]);
    c.a[1] = c.clr();
    if super::call_ptr(c, 0xFF99_29E0, 0xFF99_2830) {  // objs_list1_yvel
        return;
    }
    c.a[0] = c.ld(0x0105_DC30, 1);
    winner_line_2860(c);
}

fn winner_line_2860(c: &mut Ctx) {
    loop {
        c.a[5] = c.mov(c.a[0]);
        c.a[0] = c.ld(c.a[0], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[1] = c.ld(0x0105_DC10, 1);
        c.a[2] = c.ld(0x0105_DC30, 1);
        c.a[0] = c.clr();
        c.st_(0x0105_DC10, 1, c.a[0]);
        c.st_(0x0105_DC30, 1, c.a[0]);
        c.st_(c.a[5], 1, c.a[1]);
        c.st_(0x0105_DC10, 1, c.a[2]);
        return super::pstk_ret(c, 0xFF99_29D0);
    }
}

/// winner_text, then texts FF992A60 / FF992B30[A0] in colour 13h, Eh ... A0h frames apart
pub fn winner_backdrop_text(c: &mut Ctx) {
    if c.call(super::round::winner_text, 0xFF99_2210) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.movi(0x19);
    c.st_(c.a[13] + 0x230, 0, c.a[1]);
    super::pstk_call(c, 0xFF99_2260, 0xFF99_25A0);  // winner_line
}

pub fn winner_backdrop_text_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xA0);
    if c.call(super::process::process_sleep, 0xFF99_2320) {
        return;
    }
    winner_backdrop_text_c(c);
}

pub fn winner_backdrop_text_c(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x13);
    super::pstk_call(c, 0xFF99_2350, 0xFF99_2530);  // winner_line_n
}

pub fn winner_backdrop_text_d(c: &mut Ctx) {
    c.a[0] = c.movi(0xA0);
    if c.call(super::process::process_sleep, 0xFF99_2410) {
        return;
    }
    winner_backdrop_text_e(c);
}

pub fn winner_backdrop_text_e(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.a[1] = c.movi(0xE);
    super::pstk_call(c, 0xFF99_2440, 0xFF99_2530);  // winner_line_n
}

pub fn winner_backdrop_text_f(c: &mut Ctx) {
    c.a[0] = c.movi(0xF0);
    if c.call(super::process::process_sleep, 0xFF99_2500) {
        return;
    }
    winner_backdrop_text_g(c);
}

pub fn winner_backdrop_text_g(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF99_2520);
}

/// treasure 0 (seen): the character's ending pages (picture + text)
pub fn ending(c: &mut Ctx) {
    if c.call(super::round::round_winner_char_mode, 0xFF97_5620) {
        return;
    }
    c.a[3] = c.movi(0x21);
    if c.call(super::boot::sound_send, 0xFF97_5670) {
        return;
    }
    super::pstk_call(c, 0xFF97_5670, 0xFF9C_1CF0);  // bio_backdrop
}

pub fn ending_b(c: &mut Ctx) {
    c.a[3] = c.ld(0x0105_DC10, 1);
    c.a[0] = c.clr();
    c.a[1] = c.mov(c.a[3]);
    ending_5730(c);
}

fn ending_5730(c: &mut Ctx) {
    loop {
        c.st_(c.a[1] + 0x40, 1, c.a[0]);
        c.a[1] = c.ld(c.a[1], 1);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[0] = c.movi(0x0105_DC10);
        c.a[1] = c.movi(0x0105_DBB0);
        if c.call(super::objlist::obj_list_append, 0xFF97_5810) {
            return;
        }
        if c.call(super::round::round_winner_char_mode, 0xFF97_5840) {
            return;
        }
        c.a[0] = c.sll(c.a[0], 0x5);
        c.a[0] = c.add(c.a[0], 0xFF97_5F10);
        c.a[11] = c.ld(c.a[0], 1);
        return super::pstk_call(c, 0xFF97_5890, 0xFF97_5970);  // ending_pages
    }
}

pub fn ending_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xC0);
    if c.call(super::process::process_sleep, 0xFF97_5950) {
        return;
    }
    ending_d(c);
}

pub fn ending_d(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF97_29A0);  // treasure_done
}

/// text_block_print FFB69F00
pub fn streaks_title(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB6_9F00);
    super::pstk_call(c, 0xFFB6_9250, 0xFFB7_1690);  // text_block_print
}

/// attract: "ULTIMATE WINNING STREAKS" (FFB69F00) over stage FF9587A0 (streaks_backdrop),
pub fn streaks_screen(c: &mut Ctx) {
    if c.call(super::hud::screen_reset_hud, 0xFFB6_8EF0) {
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB6_8F20) {
        return;
    }
    if super::call_ptr(c, 0xFF9B_1F70, 0xFFB6_8F50) {  // display_reset_hud
        return;
    }
    if super::call_ptr(c, 0xFF9B_2150, 0xFFB6_8F80) {  // display_start_effc
        return;
    }
    if c.call(super::obj::frame_task_on, 0xFFB6_8FB0) {
        return;
    }
    if super::call_ptr(c, 0xFFB6_A510, 0xFFB6_8FD0) {  // streaks_backdrop
        return;
    }
    c.a[0] = c.movi(0x4);
    if c.call(super::process::process_sleep, 0xFFB6_9020) {
        return;
    }
    streaks_screen_b(c);
}

pub fn streaks_screen_b(c: &mut Ctx) {
    if c.call(super::objlist::objects_reset, 0xFFB6_9050) {
        return;
    }
    super::pstk_call(c, 0xFFB6_9050, 0xFFB6_9220);  // streaks_title
}

pub fn streaks_screen_c(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF96_EBC0);
    if c.call(super::palette::palette_fade_b, 0xFFB6_9120) {
        return;
    }
    if super::call_ptr(c, 0xFF9B_2190, 0xFFB6_9150) {  // display_start_fffc
        return;
    }
    c.a[3] = c.movi(0x33);
    if c.call(super::boot::sound_send, 0xFFB6_91A0) {
        return;
    }
    c.a[0] = c.movi(0x280);
    if c.call(super::process::process_sleep, 0xFFB6_91F0) {
        return;
    }
    streaks_screen_d(c);
}

pub fn streaks_screen_d(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB6_9210);
}

/// attract: "THERE IS NO KNOWLEDGE THAT IS NOT POWER" (FF9BF1B0), fade in 80h
pub fn attract_knowledge(c: &mut Ctx) {
    if c.call(super::hud::hud_hide_all, 0xFF9B_EEF0) {
        return;
    }
    c.a[8] = c.movi(0xFF9B_F1B0);
    c.a[9] = c.movi(0x0070_00C8);
    super::pstk_call(c, 0xFF9B_EF50, 0xFFB6_2FE0);  // text_style_c
}

pub fn attract_knowledge_b(c: &mut Ctx) {
    c.a[10] = c.movi(0x80);
    super::pstk_call(c, 0xFF9B_EFE0, 0xFF96_C630);  // fade_in_screen
}

pub fn attract_knowledge_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9C_2120, 0xFF9B_F080) {  // display_restart_effc
        return;
    }
    if super::call_ptr(c, 0xFF9B_2150, 0xFF9B_F0B0) {  // display_start_effc
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2160, 0, c.a[0]);
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFF9B_F140) {
        return;
    }
    attract_knowledge_d(c);
}

pub fn attract_knowledge_d(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2160, 0, c.a[0]);
    super::pstk_ret(c, 0xFF9B_F1A0);
}

/// attract_vs_fight's process: game_vars_reset (keeps sound_muted), hud_setup, random stage 0Bh-0Eh, cpu_skill 5, round_setup
pub fn attract_fight_proc(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_2100, 0);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    if c.call(super::round::game_vars_reset, 0xFF81_6B20) {
        return;
    }
    c.mmfm_sp(&[1]);
    c.st_(0x0106_2100, 0, c.a[1]);
    if super::call_ptr(c, 0xFF80_6050, 0xFF81_6BA0) {  // video_reset
        return;
    }
    if c.call(super::sound::sound_slots_clear, 0xFF81_6BD0) {
        return;
    }
    if c.call(super::hud::hud_setup, 0xFF81_6C00) {
        return;
    }
    c.a[0] = c.movi(0xFFDD_6F30);
    if c.call(super::palette::palette_get, 0xFF81_6C60) {
        return;
    }
    c.a[0] = c.movk(0x4);
    if super::call_ptr(c, 0xFF96_A630, 0xFF81_6CA0) {  // random
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[0] = c.add(c.a[0], 0xB);
    c.st_(0x0106_2260, 0, c.a[0]);
    c.a[0] = c.movk(0x5);
    if c.call(super::cpu::cpu_skill_set, 0xFF81_6D30) {
        return;
    }
    super::pstk_call(c, 0xFF81_6D30, 0xFF80_D0A0);  // round_setup
}

pub fn attract_fight_proc_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// sound off, cpu_skill 9, demo_play(attract_demo_table), sound back
pub fn attract_demo_fights(c: &mut Ctx) {
    // The original's bug: after a game, round_end still says who won its last
    // round, and the losing side falls over in its own finishers.
    if c.mem.mend() {
        c.mem.uncounted(true);
        c.st_(0x0106_22A0, 0, 0);
        c.mem.uncounted(false);
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2150, 0, c.a[0]);
    c.a[3] = c.movi(0x40);
    if c.call(super::boot::sound_send, 0xFF9B_E010) {
        return;
    }
    c.a[0] = c.ld(0x0106_2100, 0);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    c.st_(c.a[12], 1, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2100, 0, c.a[0]);
    c.a[0] = c.movk(0x9);
    c.st_(0x0106_2270, 0, c.a[0]);
    c.a[11] = c.movi(0xFFB3_A5F0);
    if super::call_ptr(c, 0xFF9B_E200, 0xFF9B_E130) {  // demo_play
        return;
    }
    attract_demo_fights_b(c);
}

pub fn attract_demo_fights_b(c: &mut Ctx) {
    c.a[0] = c.rl(c.a[12]);
    c.a[12] = c.a[12].wrapping_add(0x20);
    c.st_(0x0106_2100, 0, c.a[0]);
    c.a[3] = c.movi(0x24);
    if c.call(super::boot::sound_send, 0xFF9B_E1D0) {
        return;
    }
    super::pstk_ret(c, 0xFF9B_E1F0);
}

/// A11 = treasure index: icon from table FFA94050
pub fn treasure_box_create(c: &mut Ctx) {
    loop {
        c.a[0] = c.mov(c.a[11]);
        c.a[0] = c.sll(c.a[0], 0x5);
        c.a[0] = c.add(c.a[0], 0xFFA9_4050);
        c.a[5] = c.ld(c.a[0], 1);
        if c.call(super::create::obj_create_flag1, 0xFF97_4BF0) {
            return;
        }
        c.a[0] = c.movi(0x5B);
        c.st_(c.a[8] + 0xB0, 0, c.a[0]);
        c.st_(c.a[8] + 0x90, 0, c.a[7]);
        c.a[7] = c.add(c.a[7], 0x18);
        c.a[0] = c.movk(0xA);
        c.st_(c.a[8] + 0xD0, 0, c.a[0]);
        if c.call(super::objlist::obj_insert_a8, 0xFF97_4CD0) {
            return;
        }
        c.st_(c.a[9], 1, c.a[8]);
        c.a[9] = c.a[9].wrapping_add(c.fsize(1));
        c.a[11] = c.add(c.a[11], 0x1);
        c.cmp(c.a[11], c.a[10]);
        if c.cc(Cc::Lo) {
            continue;
        }
        return;
    }
}

/// stage_bg_load 17h, the fighter's picture (FFA92F80), then sound 28h + char (also ending)
pub fn bio_backdrop(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[0]);
    if c.call(super::obj::frame_task_on, 0xFF9C_1D40) {
        return;
    }
    if c.call(super::hud::screen_reset_hud, 0xFF9C_1D70) {
        return;
    }
    c.a[11] = c.movi(0x17);
    if c.call(super::bg::stage_bg_load, 0xFF9C_1DC0) {
        return;
    }
    c.a[10] = c.ld(c.a[13] + 0x230, 0);
    if c.call(super::vs::vs_fighters_create, 0xFF9C_1E10) {
        return;
    }
    c.a[0] = c.movi(0x1A);
    if c.call(super::process::process_sleep, 0xFF9C_1E60) {
        return;
    }
    bio_backdrop_b(c);
}

pub fn bio_backdrop_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x0106_2170, 0, c.a[0]);
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.add(c.a[0], 0x28);
    if c.call(super::sound::sound_call, 0xFF9C_1F10) {
        return;
    }
    super::pstk_ret(c, 0xFF9C_1F30);
}

/// one row's text (text block FFB6A190: initials, "%d WINS IN A ROW", "%,ld")
pub fn streaks_row_text(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4, 9, 10]);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[10]);
    c.a[8] = c.movi(0xFFB6_A190);
    if c.call(super::text::text_block_load, 0xFFB6_9E00) {
        return;
    }
    c.a[5] = c.ld(c.a[13] + 0x100, 1);
    c.mmfm_sp(&[9]);
    super::pstk_call(c, 0xFFB6_9E40, 0xFFB6_C200);  // text_print
}

pub fn streaks_row_text_b(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 3, 4, 9, 10]);
    super::pstk_ret(c, 0xFFB6_9EF0);
}

/// the cursor object aligned to treasure box A0 (treasure_box_center), x - 0Ah, y 7Ah
pub fn treasure_cursor_at(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF97_4E40, 0xFF97_4D40) {  // treasure_box_center
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFF97_4D90) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.sub(c.a[0], 0xA);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
    c.a[1] = c.movi(0x7A);
    c.st_(c.a[8] + 0xB0, 0, c.a[1]);
}

/// A0 = the box object (proc +100h + A0 * 20h), A1 = its center x
pub fn treasure_box_center(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[1] = c.mov(c.a[13]);
    c.a[1] = c.add(c.a[1], 0x100);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[1] = c.ld(c.a[0] + 0x90, 0);
    c.a[2] = c.ld(c.a[0] + 0x120, 0);
    c.a[2] = c.sra(c.a[2], 0x1);
    c.a[1] = c.add(c.a[1], c.a[2]);
}

/// text_block_load FF9C2050 and text_print (attract_bio)
pub fn bio_text(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[8]);
    c.a[8] = c.movi(0xFF9C_2050);
    if c.call(super::text::text_block_load, 0xFF9C_1FB0) {
        return;
    }
    c.mmfm_sp(&[8]);
    super::pstk_call(c, 0xFF9C_1FD0, 0xFFB6_C200);  // text_print
}

pub fn bio_text_b(_c: &mut Ctx) {
}

/// process 29h trc_FF9751F0 at treasure box A11's center
pub fn treasure_blink_start(c: &mut Ctx) {
    c.a[1] = c.movi(0x29);
    c.a[7] = c.movi(0xFF97_51F0);
    if c.call(super::process::process_create, 0xFF97_5180) {
        return;
    }
    c.a[7] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFF97_4E40, 0xFF97_51C0) {  // treasure_box_center
        return;
    }
    c.st_(c.a[7] + 0xC0, 1, c.a[0]);
}

/// the cursor object's y switched 5000h (off screen) / 5Bh every 6 frames while A10 != 0
pub fn treasure_blink_proc(c: &mut Ctx) {
    c.a[10] = c.movk(0x1);
    treasure_blink_proc_5200(c);
}

fn treasure_blink_proc_5200(c: &mut Ctx) {
    c.a[0] = c.movi(0x5000);
    if super::call_ptr(c, 0xFF97_52D0, 0xFF97_5240) {  // treasure_blink_set
        return;
    }
    treasure_blink_proc_b(c);
}

pub fn treasure_blink_proc_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x5B);
    if super::call_ptr(c, 0xFF97_52D0, 0xFF97_5280) {  // treasure_blink_set
        return;
    }
    treasure_blink_proc_c(c);
}

pub fn treasure_blink_proc_c(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if c.cc(Cc::Ne) {
        return treasure_blink_proc_5200(c);
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// credits_screen: sides in state 2 (waiting) dropped to 0 with their match wins (play_mode 1: other path)
pub fn credits_sides_drop(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.cmp(c.a[0], 0x1);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF9A_D380);
    }
    c.a[1] = c.movi(0x0106_09A0);
    c.a[2] = c.movi(0x0106_22F0);
    if super::call_ptr(c, 0xFF9A_D300, 0xFF9A_D2A0) {  // side_drop
        return;
    }
    c.a[1] = c.movi(0x0106_1550);
    c.a[2] = c.movi(0x0106_2300);
    super::jump_ptr(c, 0xFF9A_D300);  // side_drop
}

/// char_anim 25h (the dizzy stance), then idle: the fatality demos' victims, the cast pages
pub fn demo_dizzy(c: &mut Ctx) {
    c.a[9] = c.movi(0x25);
    if c.call(super::obj::char_anim, 0xFFB3_B200) {
        return;
    }
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFFB3_B210, 0xFF9B_B540);  // anim_play
}

pub fn demo_dizzy_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// cast_jump_in's process: after C0h frames the cast fighter A11 gets entry cast_walk_off
pub fn cast_walk_off_later(c: &mut Ctx) {
    c.a[0] = c.movi(0xC0);
    if c.call(super::process::process_sleep, 0xFF99_5480) {
        return;
    }
    cast_walk_off_later_b(c);
}

pub fn cast_walk_off_later_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[7] = c.movi(0xFF99_5520);
    if c.call(super::process::process_set_entry, 0xFF99_54F0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// (loop step) cursor y = A0, sleep 6, JUMP A11
pub fn treasure_blink_set(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.st_(c.a[8] + 0xB0, 0, c.a[0]);
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFF97_5360) {
        return;
    }
    treasure_blink_set_b(c);
}

pub fn treasure_blink_set_b(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

/// A5.z = 51h
pub fn z_set_51_a5(c: &mut Ctx) {
    c.a[0] = c.movi(0x51);
    z_set_51_a5_9830(c);
}

fn z_set_51_a5_9830(c: &mut Ctx) {
    c.st_(c.a[5] + 0xC0, 1, c.a[0]);
}

/// stage_bg_setup(FF9587A0), bg_stream
pub fn streaks_backdrop(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF95_87A0);
    if c.call(super::bg::stage_bg_setup, 0xFFB6_A570) {
        return;
    }
    if c.call(super::bg::bg_stream, 0xFFB6_A5A0) {
        return;
    }
}

/// A13 +230h = A1, text FF992B30[A0] via winner_line
pub fn winner_line_n(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[1]);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFF99_2B30);
    c.a[0] = c.ld(c.a[0], 1);
    super::jump_ptr(c, 0xFF99_25A0);  // winner_line
}

/// tournament_round_result case 2 / 3 (a double KO): JR FF8137E0, game over (0Bh) for the whole tournament (tools/inputs/tournament_ko.txt at 5750, session 81)
pub fn tournament_round_draw(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF81_37E0);  // game_over
}
