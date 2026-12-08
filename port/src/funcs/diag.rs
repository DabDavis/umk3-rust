//! Power-up and menu diagnostics (switch, sound, DIP screens; not the pixel tests).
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
    f!(0xFFBC_0450, hardware_info_screen),
    f!(0xFFBC_0540, hardware_info_screen_b),
    f!(0xFFBC_05E0, hardware_info_screen_c),
    f!(0xFFBC_09C0, hardware_info_screen_d),
    f!(0xFFBC_0BD0, hardware_info_screen_e),
    f!(0xFFBA_A8A0, diag_screen_a),
    f!(0xFFBA_AB30, diag_screen_a_b),
    f!(0xFFBA_1270, diag_dip_coinage),
    f!(0xFFBA_BD00, diag_pic_test),
    f!(0xFFBA_BA30, diag_item_procs),
    f!(0xFFB7_3200, diag_procs_start),
    f!(0xFFB7_D910, diag_menu_pick),
    f!(0xFFB7_DA30, diag_menu_pick_b),
    f!(0xFFB7_2F90, diag_screen_init),
    f!(0xFFBA_1090, diag_palette_load),
    f!(0xFFB7_3A00, diag_random_word),
    f!(0xFFB7_3AA0, diag_random_word_b),
    f!(0xFFB7_3BE0, diag_random_word_c),
    f!(0xFFBC_1A20, diag_str_append),
    f!(0xFFBC_1B00, diag_str_copy),
    f!(0xFFB7_3F30, diag_pal_cycle),
    f!(0xFFB7_6140, diag_restart_proc),
    f!(0xFFB7_C760, hw_info_exit),
    f!(0xFFB7_C130, diag_menu_main),
    f!(0xFFB7_5E40, diag_screen_a_run),
    f!(0xFFB7_6080, diag_video_off),
    f!(0xFFB9_DB70, diag_fill_rect),
    f!(0xFFB7_3600, diag_colour_cycle_b),
    f!(0xFFB7_37E0, diag_colour_cycle_a),
    f!(0xFFB7_3540, diag_colour_cycle_c),
];

/// test menu "HARDWARE INFORMATION" (FFBC1C30: "Midway Manufacturing", "WOLF UNIT", "DATE OF
pub fn hardware_info_screen(c: &mut Ctx) {
    if c.call(super::boot::vram_clear, 0xFFBC_0480) {
        return;
    }
    c.a[2] = c.movi(0xFFBC_1C30);
    c.a[3] = c.movi(0x202);
    super::pstk_call(c, 0xFFBC_04D0, 0xFFB7_CEC0);  // menu_title
}

pub fn hardware_info_screen_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFBC_1CE0);
    super::pstk_call(c, 0xFFBC_0570, 0xFFB7_1510);  // text_block_next
}

pub fn hardware_info_screen_c(c: &mut Ctx) {
    c.a[4] = c.movi(0xFFBC_1F70);
    if c.call(super::text::hw_info_str_cat, 0xFFBC_0640) {
        return;
    }
    c.a[0] = c.ld(0x010B_AD60, 0);
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[8] = c.movi(0xFFBC_23D0);
    c.a[8] = c.add(c.a[8], c.a[0]);
    c.a[4] = c.ld(c.a[8], 1);
    if super::call_ptr(c, 0xFFBC_1A20, 0xFFBC_0710) {  // diag_str_append
        return;
    }
    c.a[0] = c.ld(0x010B_AD80, 0);
    c.a[1] = c.movi(0x1F);
    if c.call(super::text::num_str_capped, 0xFFBC_0790) {
        return;
    }
    if c.call(super::text::hw_info_line_end, 0xFFBC_07C0) {
        return;
    }
    c.a[4] = c.movi(0xFFBC_2550);
    if super::call_ptr(c, 0xFFBC_1A20, 0xFFBC_0820) {  // diag_str_append
        return;
    }
    c.a[0] = c.ld(0x010B_ADA0, 0);
    c.a[1] = c.movi(0x63);
    if c.call(super::text::num_str_capped, 0xFFBC_08A0) {
        return;
    }
    if c.call(super::text::hw_info_line_end, 0xFFBC_08D0) {
        return;
    }
    c.a[0] = c.movi(0xFFBC_2580);
    if super::call_ptr(c, 0xFFBC_10F0, 0xFFBC_0920) {  // hw_info_copy
        return;
    }
    c.a[8] = c.movi(0x010B_ADC0);
    super::pstk_call(c, 0xFFBC_0950, 0xFFB7_1510);  // text_block_next
}

pub fn hardware_info_screen_d(c: &mut Ctx) {
    c.a[4] = c.movi(0xFFBC_2660);
    if c.call(super::text::hw_info_str_cat, 0xFFBC_0A20) {
        return;
    }
    c.a[0] = c.ld(0x010B_AD40, 1);
    c.a[1] = c.movi(0x000F_4240);
    if c.call(super::text::num_str_capped, 0xFFBC_0AB0) {
        return;
    }
    if c.call(super::text::hw_info_line_end, 0xFFBC_0AE0) {
        return;
    }
    c.a[0] = c.movi(0xFFBC_26F0);
    if super::call_ptr(c, 0xFFBC_10F0, 0xFFBC_0B30) {  // hw_info_copy
        return;
    }
    c.a[8] = c.movi(0x010B_ADC0);
    super::pstk_call(c, 0xFFBC_0B60, 0xFFB7_1510);  // text_block_next
}

pub fn hardware_info_screen_e(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFBC_27D0);
    super::pstk_call(c, 0xFFBC_0C00, 0xFFB7_1510);  // text_block_next
}

/// 10BAAB0 .. 10BAB10 = 0, diag_item_list FFBACDC0, FFBAB940 FFBACC80, diag_text_list FFBADBF0, diag_line ...
pub fn diag_screen_a(c: &mut Ctx) {
    c.a[13] = c.clr();
    c.st_(0x010B_AAB0, 1, c.a[13]);
    c.st_(0x010B_AAD0, 1, c.a[13]);
    c.st_(0x010B_AAF0, 1, c.a[13]);
    c.st_(0x010B_AB10, 1, c.a[13]);
    c.a[10] = c.clr();
    c.a[9] = c.movi(0xFFBA_CDC0);
    if super::call_ptr(c, 0xFFBA_B680, 0xFFBA_A9D0) {  // diag_item_list
        return;
    }
    c.a[9] = c.movi(0xFFBA_CC80);
    if super::call_ptr(c, 0xFFBA_B940, 0xFFBA_AA20) {  // diag_text_procs
        return;
    }
    c.a[9] = c.movi(0xFFBA_DBF0);
    if super::call_ptr(c, 0xFFBA_BC50, 0xFFBA_AA70) {  // diag_text_list
        return;
    }
    c.a[0] = c.movi(0x00B9_0000);
    c.a[1] = c.movi(0x00B9_0190);
    c.a[2] = c.movi(0x202);
    c.b[6] = c.movi(0xFFB9_DC50);
    let r = c.b[6];
    c.b[6] = 0xFFBA_AB30;
    c.jump = Some(r);
}

pub fn diag_screen_a_b(c: &mut Ctx) {
    c.st_(0x0187_FFB0, 0, c.a[0]);
    c.a[10] = c.ld(0x0187_FF80, 1);
    c.a[10] = c.not(c.a[10]);
    c.a[0] = c.ld(0x0187_FFA0, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[0] = c.and(c.a[0], 0x0024_0000);
    c.cmp(c.a[0], 0x0024_0000);
    if c.cc(Cc::Ne) {
        return diag_screen_a_ac60(c);
    }
}

fn diag_screen_a_ac60(c: &mut Ctx) {
    c.a[11] = c.ld(0x010B_AAB0, 1);
    c.cmp(c.a[10], c.a[11]);
    if c.cc(Cc::Eq) {
        return diag_screen_a_ad90(c);
    }
    c.st_(0x010B_AAB0, 1, c.a[10]);
    c.a[10] = c.ld(0x0187_FFB0, 0);
    c.a[10] = c.not(c.a[10]);
    c.a[10] = c.and(c.a[10], 0xFFFF);
    c.st_(0x010B_AAD0, 1, c.a[10]);
    diag_screen_a_ae80(c);
}

fn diag_screen_a_ad90(c: &mut Ctx) {
    c.a[10] = c.ld(0x0187_FFB0, 0);
    c.a[10] = c.not(c.a[10]);
    c.a[10] = c.and(c.a[10], 0xFFFF);
    c.a[11] = c.ld(0x010B_AAD0, 1);
    c.cmp(c.a[10], c.a[11]);
    if c.cc(Cc::Eq) {
        return diag_screen_a_b(c);
    }
    c.st_(0x010B_AAD0, 1, c.a[10]);
    diag_screen_a_ae80(c);
}

fn diag_screen_a_ae80(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFBA_CDC0);
    if super::call_ptr(c, 0xFFBA_B680, 0xFFBA_AED0) {  // diag_item_list
        return;
    }
    c.a[9] = c.movi(0xFFBA_CC80);
    if super::call_ptr(c, 0xFFBA_BA30, 0xFFBA_AF20) {  // diag_item_procs
        return;
    }
    c.a[1] = c.ld(0x010B_AAF0, 1);
    c.a[1] = c.not(c.a[1]);
    c.a[2] = c.ld(0x010B_AAB0, 1);
    c.a[2] = c.not(c.a[2]);
    c.a[1] = c.or(c.a[1], c.a[2]);
    c.cmp(c.a[2], c.a[1]);
    if c.cc(Cc::Ne) {
        return diag_screen_a_b080(c);
    }
    c.a[1] = c.ld(0x010B_AB10, 1);
    c.a[1] = c.not(c.a[1]);
    c.a[2] = c.ld(0x010B_AAD0, 1);
    c.a[2] = c.not(c.a[2]);
    c.a[1] = c.or(c.a[1], c.a[2]);
    c.cmp(c.a[2], c.a[1]);
    if c.cc(Cc::Eq) {
        return diag_screen_a_b0b0(c);
    }
    diag_screen_a_b080(c);
}

fn diag_screen_a_b080(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_E9C0, 0xFFBA_B0B0) {  // menu_sound_move
        return;
    }
    diag_screen_a_b0b0(c);
}

fn diag_screen_a_b0b0(c: &mut Ctx) {
    let src = 0x010B_AAB0;
    let dst = 0x010B_AAF0;
    c.mvm(src, dst, 1);
    let src = 0x010B_AAD0;
    let dst = 0x010B_AB10;
    c.mvm(src, dst, 1);
    diag_screen_a_b(c);
}

/// DIP 100h clear: coinage text from FFDEBD30[(DIP & 3000h) >> 7] ...
pub fn diag_dip_coinage(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 6]);
    if c.call(super::cmos::dsw_read_bits, 0xFFBA_12B0) {
        return;
    }
    c.a[0] = c.and(c.a[0], 0x100);
    if c.cc(Cc::Ne) {
        return diag_dip_coinage_1810(c);
    }
    if c.call(super::cmos::dsw_read_bits, 0xFFBA_1310) {
        return;
    }
    c.a[2] = c.mov(c.a[0]);
    c.a[0] = c.and(c.a[0], 0x3000);
    c.a[0] = c.srl(c.a[0], 0x7);
    c.a[0] = c.add(c.a[0], 0xFFDE_BD30);
    c.a[1] = c.ld(c.a[0], 1);
    c.a[2] = c.and(c.a[2], 0xE00);
    c.cmp(c.a[2], 0xE00);
    if c.cc(Cc::Eq) {
        return diag_dip_coinage_17a0(c);
    }
    c.a[2] = c.srl(c.a[2], 0x5);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.a[1] = c.ld(c.a[1], 0);
    c.a[0] = c.movi(0x1);
    if c.call(super::cmos::adj_get, 0xFFBA_1480) {
        return;
    }
    c.cmp(c.a[1], c.a[0]);
    if c.cc(Cc::Eq) {
        return diag_dip_coinage_1500(c);
    }
    if super::call_ptr(c, 0xFFB9_83A0, 0xFFBA_14D0) {  // coin_cmos_checksum_spoil
        return;
    }
    if c.call(super::misc::credits_get_checked, 0xFFBA_1500) {
        return;
    }
    diag_dip_coinage_1500(c);
}

fn diag_dip_coinage_1500(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::cmos::adj_set, 0xFFBA_1550) {
        return;
    }
    c.a[0] = c.movi(0x12);
    c.a[1] = c.clr();
    if c.call(super::cmos::adj_set, 0xFFBA_15B0) {
        return;
    }
    diag_dip_coinage_15b0(c);
}

fn diag_dip_coinage_15b0(c: &mut Ctx) {
    c.a[0] = c.movi(0x15);
    c.a[1] = c.movk(0x1);
    if c.call(super::cmos::adj_set, 0xFFBA_1610) {
        return;
    }
    if c.call(super::cmos::nop_a0, 0xFFBA_1640) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFBA_1670) {
        return;
    }
    if c.call(super::cmos::nop_a0, 0xFFBA_16A0) {
        return;
    }
    if c.call(super::game::adj1_apply, 0xFFBA_16D0) {
        return;
    }
    if super::call_ptr(c, 0xFFBB_C6F0, 0xFFBA_1700) {  // coin_adj_set
        return;
    }
    if c.call(super::cmos::nop_a0, 0xFFBA_1730) {
        return;
    }
    if c.call(super::cmos::adj_fix_checksum, 0xFFBA_1760) {
        return;
    }
    if c.call(super::cmos::nop_a0, 0xFFBA_1790) {
        return;
    }
    diag_dip_coinage_1810(c);
}

fn diag_dip_coinage_17a0(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    c.a[1] = c.movk(0x1);
    if c.call(super::cmos::adj_set, 0xFFBA_1800) {
        return;
    }
    diag_dip_coinage_15b0(c);
}

fn diag_dip_coinage_1810(c: &mut Ctx) {
    c.mmfm_sp(&[0, 1, 2, 6]);
}

/// SECURITY_PIC 1Fh, Fh, then wait up to 186A0h polls of 187FFC0 bit Ch ...
pub fn diag_pic_test(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F);
    c.st_(0x0160_0000, 0, c.a[0]);
    c.a[0] = c.movi(0xF);
    c.st_(0x0160_0000, 0, c.a[0]);
    c.a[0] = c.movi(0x0001_86A0);
    diag_pic_test_bdd0(c);
}

fn diag_pic_test_bdd0(c: &mut Ctx) {
    loop {
        c.st_(0x0187_FFB0, 0, c.a[1]);
        c.a[1] = c.ld(0x0187_FFC0, 0);
        c.btst(c.a[1], 0xC);
        if c.cc(Cc::Eq) {
            return diag_pic_test_be80(c);
        }
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] != 0 {
            continue;
        }
        c.a[0] = c.movk(0x1);
        return diag_pic_test_c070(c);
    }
}

fn diag_pic_test_be80(c: &mut Ctx) {
    c.a[0] = c.ld(0x0160_0000, 0);
    c.a[1] = c.movi(0x10);
    c.st_(0x0160_0000, 0, c.a[1]);
    c.a[1] = c.movi(0x0001_86A0);
    diag_pic_test_bf30(c);
}

fn diag_pic_test_bf30(c: &mut Ctx) {
    loop {
        c.st_(0x0187_FFB0, 0, c.a[2]);
        c.a[2] = c.ld(0x0187_FFC0, 0);
        c.btst(c.a[2], 0xC);
        if c.cc(Cc::Ne) {
            return diag_pic_test_bfe0(c);
        }
        c.a[1] = c.a[1].wrapping_sub(1);
        if c.a[1] != 0 {
            continue;
        }
        c.a[0] = c.movk(0x1);
        return diag_pic_test_c070(c);
    }
}

fn diag_pic_test_bfe0(c: &mut Ctx) {
    c.a[0] = c.and(c.a[0], 0xF);
    c.cmp(c.a[0], 0xF);
    if c.cc(Cc::Eq) {
        return diag_pic_test_c060(c);
    }
    c.a[0] = c.movk(0x1);
    diag_pic_test_c070(c);
}

fn diag_pic_test_c060(c: &mut Ctx) {
    c.a[0] = c.clr();
    diag_pic_test_c070(c);
}

fn diag_pic_test_c070(c: &mut Ctx) {
    let r = c.b[5];
    c.b[5] = 0xFFBA_C080;
    c.jump = Some(r);
}

/// each A9 entry (A1, A0, A11, A6, A7, A8 ...) to a 0 ...
pub fn diag_item_procs(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[12]);
    c.a[12] = c.clr();
    diag_item_procs_ba50(c);
}

fn diag_item_procs_ba50(c: &mut Ctx) {
    let a = c.a[9];
    c.a[9] = c.a[9].wrapping_add(c.fsize(1));
    c.a[1] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return diag_item_procs_bc20(c);
    }
    let a = c.a[9];
    c.a[9] = c.a[9].wrapping_add(c.fsize(0));
    c.a[0] = c.ld(a, 0);
    let a = c.a[9];
    c.a[9] = c.a[9].wrapping_add(c.fsize(1));
    c.a[11] = c.ld(a, 1);
    let a = c.a[9];
    c.a[9] = c.a[9].wrapping_add(c.fsize(1));
    c.a[6] = c.ld(a, 1);
    let a = c.a[9];
    c.a[9] = c.a[9].wrapping_add(c.fsize(0));
    c.a[7] = c.ld(a, 0);
    let a = c.a[9];
    c.a[9] = c.a[9].wrapping_add(c.fsize(0));
    c.a[8] = c.ld(a, 0);
    if c.cc(Cc::Eq) {
        return diag_item_procs_bb10(c);
    }
    c.a[10] = c.ld(0x010B_AAD0, 1);
    diag_item_procs_bb40(c);
}

fn diag_item_procs_bb10(c: &mut Ctx) {
    c.a[10] = c.ld(0x010B_AAB0, 1);
    diag_item_procs_bb40(c);
}

fn diag_item_procs_bb40(c: &mut Ctx) {
    c.a[6] = c.and(c.a[6], c.a[10]);
    c.a[7] = c.not(c.a[7]);
    c.a[7] = c.add(c.a[7], 0x1);
    c.a[6] = c.srl(c.a[6], c.a[7].wrapping_neg() & 31);
    c.mmtm_sp(&[9, 10]);
    c.a[9] = c.mov(c.a[1]);
    c.a[10] = c.mov(c.a[6]);
    if super::call_ptr(c, 0xFFBA_B170, 0xFFBA_BBE0) {  // diag_bit_box
        return;
    }
    c.mmfm_sp(&[9, 10]);
    c.a[12] = c.add(c.a[12], 0x1);
    diag_item_procs_ba50(c);
}

fn diag_item_procs_bc20(c: &mut Ctx) {
    c.mmfm_sp(&[12]);
}

/// class 12h processes killed and three created (diag_screen_init)
pub fn diag_procs_start(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 7]);
    c.a[0] = c.movi(0x12);
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_kill_class, 0xFFB7_3290) {
        return;
    }
    c.a[1] = c.movi(0x12);
    c.a[7] = c.movi(0xFFB7_3F30);
    if c.call(super::process::process_create, 0xFFB7_3310) {
        return;
    }
    c.a[1] = c.movi(0x12);
    c.a[7] = c.movi(0xFFB7_3A00);
    if c.call(super::process::process_create, 0xFFB7_3390) {
        return;
    }
    c.a[1] = c.movi(0x12);
    c.a[7] = c.movi(0xFFB7_3540);
    if c.call(super::process::process_create, 0xFFB7_3410) {
        return;
    }
    c.a[1] = c.movi(0x12);
    c.a[7] = c.movi(0xFFB7_37E0);
    if c.call(super::process::process_create, 0xFFB7_3490) {
        return;
    }
    c.a[1] = c.movi(0x12);
    c.a[7] = c.movi(0xFFB7_3600);
    if c.call(super::process::process_create, 0xFFB7_3510) {
        return;
    }
    c.mmfm_sp(&[0, 1, 7]);
}

/// test-menu choice: process AC1h (FFB7DBD0) runs the cursor; wait until process AC2h appears, take
pub fn diag_menu_pick(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFB7_DBD0);
    diag_menu_pick_d980(c);
}

fn diag_menu_pick_d980(c: &mut Ctx) {
    c.a[1] = c.movi(0xAC1);
    if c.call(super::process::process_create, 0xFFB7_D9D0) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    diag_menu_pick_d9e0(c);
}

fn diag_menu_pick_d9e0(c: &mut Ctx) {
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB7_DA30) {
        return;
    }
    diag_menu_pick_b(c);
}

pub fn diag_menu_pick_b(c: &mut Ctx) {
    c.a[0] = c.movi(0xAC2);
    c.a[1] = c.movi(0xFFFF);
    if c.call(super::process::process_find, 0xFFB7_DAB0) {
        return;
    }
    if c.cc(Cc::Eq) {
        return diag_menu_pick_d9e0(c);
    }
    c.a[8] = c.ld(c.a[10] + 0x100, 0);
    c.a[9] = c.ld(c.a[10] + 0x110, 1);
    c.a[10] = c.ld(c.a[10] + 0x290, 0);
    c.a[0] = c.movi(0xAC2);
    c.a[1] = c.movi(0xFFFF);
    if c.call(super::process::process_kill_class, 0xFFB7_DBA0) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_DBC0);
}

/// test-menu screens (volume_adjust ...): video_reset, frame task on, palette FFB91990, hud_hide,
pub fn diag_screen_init(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    if super::call_ptr(c, 0xFF80_6050, 0xFFB7_2FD0) {  // video_reset
        return;
    }
    c.a[0] = c.movk(0x1);
    c.st_(0x0105_D810, 0, c.a[0]);
    c.st_(0x0105_D820, 0, c.a[0]);
    if c.call(super::palette::palette_init, 0xFFB7_3070) {
        return;
    }
    c.a[0] = c.movi(0xFFB9_1990);
    if c.call(super::palette::palette_get, 0xFFB7_30D0) {
        return;
    }
    if super::call_ptr(c, 0xFFB7_3200, 0xFFB7_30F0) {  // diag_procs_start
        return;
    }
    if c.call(super::hud::hud_hide, 0xFFB7_3120) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2260, 0, c.a[0]);
    c.st_(0x0106_2160, 0, c.a[0]);
    c.a[0] = c.movk(0x1);
    c.st_(0x0105_D810, 0, c.a[0]);
    c.mmfm_sp(&[0]);
}

/// DMA off (1A00010), palette RAM 1880000 from FFB91990 (test menu, diag_ram_clear)
pub fn diag_palette_load(c: &mut Ctx) {
    c.a[14] = c.clr();
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.st_(0x01A0_0010, 0, c.a[14]);
    c.a[0] = c.movi(0x0188_0000);
    c.a[1] = c.movi(0xFFB9_1990);
    let a = c.a[1];
    c.a[1] = c.a[1].wrapping_add(c.fsize(0));
    c.a[2] = c.ld(a, 0);
    diag_palette_load_1170(c);
}

fn diag_palette_load_1170(c: &mut Ctx) {
    loop {
        let src = c.a[1];
        let dst = c.a[0];
        c.mvm(src, dst, 0);
        c.a[1] = c.a[1].wrapping_add(c.fsize(0));
        c.a[0] = c.a[0].wrapping_add(c.fsize(0));
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] != 0 {
            continue;
        }
        c.a[14] = c.clr();
        c.st_(0x01A0_0010, 0, c.a[14]);
        c.st_(0x01A0_0010, 0, c.a[14]);
        c.st_(0x01A0_0080, 0, c.a[14]);
        c.st_(0x01A0_0080, 0, c.a[14]);
        let r = c.b[5];
        c.b[5] = 0xFFBA_1270;
        c.jump = Some(r);
        return;
    }
}

/// diag_procs_start: 10BA570h = 7FFFh, then every 6 frames a random word of FFB73BF0 (random_seed & 1Fh)
pub fn diag_random_word(c: &mut Ctx) {
    c.a[0] = c.movi(0x7FFF);
    c.st_(0x010B_A570, 0, c.a[0]);
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_sleep, 0xFFB7_3AA0) {
        return;
    }
    diag_random_word_b(c);
}

pub fn diag_random_word_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_B950, 0);
    c.a[0] = c.and(c.a[0], 0x1F);
    c.a[1] = c.movi(0xFFB7_3BF0);
    c.a[0] = c.sll(c.a[0], 0x4);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.a[1] = c.ld(c.a[1], 0);
    c.st_(0x010B_A570, 0, c.a[1]);
    c.a[0] = c.movi(0x6);
    if c.call(super::process::process_sleep, 0xFFB7_3BE0) {
        return;
    }
    diag_random_word_c(c);
}

pub fn diag_random_word_c(c: &mut Ctx) {
    diag_random_word(c);
}

/// append the string at A4 to the one at 10BAFC0
pub fn diag_str_append(c: &mut Ctx) {
    c.a[1] = c.movi(0x010B_AFB8);
    diag_str_append_1a50(c);
}

fn diag_str_append_1a50(c: &mut Ctx) {
    loop {
        c.a[1] = c.add(c.a[1], 0x8);
        c.a[0] = c.ldb(c.a[1]);
        if c.cc(Cc::Ne) {
            continue;
        }
        c.a[1] = c.sub(c.a[1], 0x8);
        c.a[4] = c.sub(c.a[4], 0x8);
        return diag_str_append_1aa0(c);
    }
}

fn diag_str_append_1aa0(c: &mut Ctx) {
    loop {
        c.a[1] = c.add(c.a[1], 0x8);
        c.a[4] = c.add(c.a[4], 0x8);
        let src = c.a[4];
        let dst = c.a[1];
        let v = c.rfs(src, 8);
        c.wf(dst, 8, v);
        c.a[0] = c.ldb(c.a[4]);
        if c.cc(Cc::Ne) {
            continue;
        }
        return;
    }
}

/// copy the string at 10BB240 to 10BAFC0 (bytes, to its 0)
pub fn diag_str_copy(c: &mut Ctx) {
    c.a[2] = c.movi(0x010B_AFB8);
    c.a[3] = c.movi(0x010B_B238);
    diag_str_copy_1b60(c);
}

fn diag_str_copy_1b60(c: &mut Ctx) {
    loop {
        c.a[2] = c.add(c.a[2], 0x8);
        c.a[3] = c.add(c.a[3], 0x8);
        let src = c.a[3];
        let dst = c.a[2];
        let v = c.rfs(src, 8);
        c.wf(dst, 8, v);
        c.a[0] = c.ldb(c.a[3]);
        if c.cc(Cc::Ne) {
            continue;
        }
        return;
    }
}

/// every frame: pal_queue_add 10BA550 (colour Bh, 4)
pub fn diag_pal_cycle(c: &mut Ctx) {
    c.a[0] = c.movi(0x010B_A550);
    c.a[1] = c.movi(0xB);
    c.a[2] = c.movi(0x4);
    if c.call(super::palette::pal_queue_add, 0xFFB7_3FD0) {
        return;
    }
    c.a[0] = c.movi(0x1);
    c.a[7] = c.movi(0xFFB7_3F30);
    super::jump_ptr(c, 0xFF96_9800);  // process_sleep_a7
}

/// MOVI A7 at FFBA2030 (CALLA  process_create MOVI   8h,A0)
pub fn diag_restart_proc(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x010B_A430, 0, c.a[0]);
    c.a[0] = c.movi(0x4);
    c.a[0] = c.neg(c.a[0]);
    c.st_(0x010B_A420, 0, c.a[0]);
    super::jump_ptr(c, 0xFFB7_1B40);
}

/// 10BA420 = 1, back to the caller (hardware_info_screen)
pub fn hw_info_exit(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    c.st_(0x010B_A420, 0, c.a[0]);
    super::pstk_ret(c, 0xFFB7_C7C0);
}

/// diag_menu_pick FFB8EEE0, A9 = 1
pub fn diag_menu_main(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB8_EEE0);
    c.a[9] = c.movi(0x1);
    super::jump_ptr(c, 0xFFB7_D910);  // diag_menu_pick
}

/// FFB76080, diag_screen_a, diag_screen_init, vram_clear, back
pub fn diag_screen_a_run(c: &mut Ctx) {
    c.mmtm_sp(&[12, 13]);
    if super::call_ptr(c, 0xFFB7_6080, 0xFFB7_5E80) {  // diag_video_off
        return;
    }
    if super::call_ptr(c, 0xFFBA_A8A0, 0xFFB7_5EB0) {  // diag_screen_a
        return;
    }
    c.mmfm_sp(&[12, 13]);
    if super::call_ptr(c, 0xFFB7_2F90, 0xFFB7_5F00) {  // diag_screen_init
        return;
    }
    if c.call(super::boot::vram_clear, 0xFFB7_5F30) {
        return;
    }
    super::pstk_ret(c, 0xFFB7_5F50);
}

/// frame_task_off, vram_clear
pub fn diag_video_off(c: &mut Ctx) {
    if c.call(super::obj::frame_task_off, 0xFFB7_60B0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_AEB0);  // vram_clear
}

/// B6 link (no RAM): A0 x + 38h (XY low half), then diag_fill_rect_at
pub fn diag_fill_rect(c: &mut Ctx) {
    c.a[0] = c.add(c.a[0], 0x38);
    super::jump_ptr(c, 0xFFB9_DB90);  // diag_fill_rect_at
}

/// inline_args3 FFB73670, 10BA560, 2, colour list
pub fn diag_colour_cycle_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_3E40, 0xFFB7_3620) {  // inline_args3
        return;
    }
    super::jump_ptr(c, 0xFFB7_37E0);  // diag_colour_cycle_a
}

/// inline_args3 FFB73850, 10BA550, 1, colour list (diag_procs_start)
pub fn diag_colour_cycle_a(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_3E40, 0xFFB7_3800) {  // inline_args3
        return;
    }
    super::jump_ptr(c, 0xFFB7_3A00);  // diag_random_word
}

/// inline_args3 FFB735B0, 10BA580, 8, colour list
pub fn diag_colour_cycle_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB7_3E40, 0xFFB7_3560) {  // inline_args3
        return;
    }
    super::jump_ptr(c, 0xFFB7_3600);  // diag_colour_cycle_b
}
