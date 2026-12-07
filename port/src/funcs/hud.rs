//! HUD pieces (FF9A3250-).

use crate::ctx::Ctx;
use crate::Func;

use super::process::process_sleep;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9A_3250, hud_pos_init),
    f!(0xFF81_5270, hud_bars_blink_proc),
    f!(0xFF81_5470, hud_bars_blink_off),
    f!(0xFF81_5560, hud_bars_blink_on),
    f!(0xFF99_F820, winner_hud_wait),
    f!(0xFF99_F8B0, winner_hud_slept),
    f!(0xFFB4_7730, combo_digit),
    f!(0xFFB4_7860, combo_slide),
    f!(0xFFB4_78D0, combo_slide_frame),
    f!(0xFFB4_79E0, combo_slide_stop),
    f!(0xFFB4_7AA0, combo_slide_out),
    f!(0xFFB4_7B80, combo_slide_done),
    f!(0xFF95_3A80, river_layers_proc),
    f!(0xFF95_3D90, river_layers_slept),
    f!(0xFF99_F9C0, hud_setup),
    f!(0xFF9A_3000, hud_name_width),
    f!(0xFF9A_2560, hud_idle_side),
    f!(0xFF9A_2B80, hud_idle_image),
    f!(0xFF9A_2C30, hud_idle_regs),
    f!(0xFF9A_2AE0, hud_idle_store),
    f!(0xFFB9_86F0, credits_short_start),
    f!(0xFFB4_6C70, combo_display),
    f!(0xFFB4_6E60, combo_display_slept),
    f!(0xFFB4_6F20, combo_damage_display),
    f!(0xFF9A_0FA0, match_wins_digit_at),
    f!(0xFF9A_22C0, wins_icons_show),
    f!(0xFF9A_3090, bars_reset),
    f!(0xFF9B_2E10, hud_hide),
    f!(0xFF9A_0D10, match_wins_digits),
    f!(0xFF9A_0990, match_wins_show),
    f!(0xFF9B_2DF0, hud_show),
    f!(0xFF9B_2E20, hud_on_set),
    f!(0xFF9A_33C0, hud_redraw),
    f!(0xFF9C_0E80, hud_hide_world),
    f!(0xFF9C_0E30, hud_hide_all),
    f!(0xFF9B_6460, screen_reset_hud),
    f!(0xFF9B_6480, screen_reset_hud_2),
    f!(0xFF9A_5E10, wait_health_fill),
    f!(0xFF9A_5E60, wait_health_fill_slept),
    f!(0xFF9A_5EE0, hud_pstk_ret),
    f!(0xFF9C_0B50, attract_vars),
    f!(0xFF9C_0C90, attract_vars_2),
];

/// Two HUD positions from two widths: 105EBB0 = A6h - [105EBD0] + D4h,
/// 105E430 = 30h - [105E450] + 14Ah.
pub fn hud_pos_init(c: &mut Ctx) {
    for (w, a, k, dst) in [
        (0x0105_EBD0, 0xA6, 0xD4, 0x0105_EBB0),
        (0x0105_E450, 0x30, 0x14A, 0x0105_E430),
    ] {
        c.a[1] = c.ld(w, 0);
        c.a[0] = c.movi(a);
        c.a[0] = c.sub(c.a[0], c.a[1]);
        c.a[0] = c.add(c.a[0], k);
        c.st_(dst, 0, c.a[0]);
    }
}

const P1_STATE: u32 = 0x0106_09A0;
const P2_STATE: u32 = 0x0106_1550;
/// The two health bars' blink objects.
const BAR1: u32 = 0x0105_EE70;
const BAR2: u32 = 0x0105_EF30;

/// Blink the health bars of players not in (state other than 1): their
/// +60h cleared for 10 frames, back for 10.
pub fn hud_bars_blink_proc(c: &mut Ctx) {
    c.a[8] = c.movi(BAR1);
    c.a[9] = c.movi(BAR2);
    hud_bars_blink_on(c);
}

pub fn hud_bars_blink_on(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[8].wrapping_add(0x60), 1);
    c.a[11] = c.ld(c.a[9].wrapping_add(0x60), 1);
    c.a[5] = c.clr();
    for (st, r) in [(P1_STATE, 8), (P2_STATE, 9)] {
        c.a[0] = c.ld(st, 0);
        c.cmp(c.a[0], 1);
        if !c.z() {
            let a = c.a[r].wrapping_add(0x60);
            c.st_(a, 1, c.a[5]);
        }
    }
    c.a[0] = c.movi(0xA);
    c.call(process_sleep, 0xFF81_5470);
}

pub fn hud_bars_blink_off(c: &mut Ctx) {
    for (r, v) in [(8, 10), (9, 11)] {
        let a = c.a[r].wrapping_add(0x60);
        c.a[0] = c.ld(a, 1);
        if c.z() {
            c.st_(a, 1, c.a[v]);
        }
    }
    c.a[0] = c.movi(0xA);
    c.call(process_sleep, 0xFF81_5560);
}

/// CALLed from a process: wait up to 100h frames while any of the
/// objects 10B90B0-10B91F0 (40h each) has a low byte 63h; then return.
pub fn winner_hud_wait(c: &mut Ctx) {
    c.a[11] = c.pop();
    c.a[10] = c.movi(0x100);
    winner_hud_sleep(c);
}

fn winner_hud_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF99_F8B0);
}

pub fn winner_hud_slept(c: &mut Ctx) {
    c.a[10] = c.dec(c.a[10], 1);
    if !c.z() {
        c.a[5] = c.movi(0x010B_90B0);
        loop {
            c.a[0] = c.ld(c.a[5], 0);
            c.a[0] = c.sll(c.a[0], 8);
            c.cmp(c.a[0], 0x6300);
            if c.z() {
                return winner_hud_sleep(c);
            }
            c.a[5] = c.add(c.a[5], 0x40);
            c.cmp(c.a[5], 0x010B_91F0);
            if c.z() {
                break;
            }
        }
    }
    super::jump_ptr(c, c.a[11]);
}

/// A combo count digit object (obj_create_at) showing digit A3 (image
/// from FFB64F70; above 9: none).
pub fn combo_digit(c: &mut Ctx) {
    c.mmtm_sp(&[1, 3, 4, 5, 7]);
    if c.call(super::create::obj_create_at, 0xFFB4_7780) {
        return;
    }
    c.cmp(c.a[3], 9);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[3] = c.sll(c.a[3], 5);
        c.a[3] = c.add(c.a[3], 0xFFB6_4F70);
        c.a[1] = c.ld(c.a[3], 1);
        if c.call(super::image::obj_set_image_keep, 0xFFB4_7830) {
            return;
        }
    }
    c.mmfm_sp(&[1, 3, 4, 5, 7]);
}

/// The combo text's three objects (A8-A10) slow down over 15h frames,
/// stop for 48h, slide out (at -[A8+20h]) for 10, then are deleted.
pub fn combo_slide(c: &mut Ctx) {
    c.a[11] = c.movi(0x15);
    combo_slide_sleep(c);
}

fn combo_slide_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB4_78D0);
}

fn set_xvels(c: &mut Ctx, v: u32) {
    for r in [8, 9, 10] {
        let a = c.a[r].wrapping_add(0x40);
        c.st_(a, 1, v);
    }
}

pub fn combo_slide_frame(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8].wrapping_add(0x40), 1);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 3);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    set_xvels(c, c.a[0]);
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return combo_slide_sleep(c);
    }
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFB4_79E0);
}

pub fn combo_slide_stop(c: &mut Ctx) {
    c.a[0] = c.clr();
    set_xvels(c, c.a[0]);
    c.a[0] = c.movi(0x48);
    c.call(process_sleep, 0xFFB4_7AA0);
}

pub fn combo_slide_out(c: &mut Ctx) {
    c.a[3] = c.ld(c.a[8].wrapping_add(0x20), 1);
    c.a[3] = c.neg(c.a[3]);
    set_xvels(c, c.a[3]);
    c.a[0] = c.movi(0xA);
    c.call(process_sleep, 0xFFB4_7B80);
}

pub fn combo_slide_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFB4_7BC0) {
        return;
    }
    c.a[0] = c.mov(c.a[9]);
    if c.call(super::obj::obj_delete, 0xFFB4_7C00) {
        return;
    }
    c.cmp(c.a[10], c.a[9]);
    if !c.z() {
        c.a[0] = c.mov(c.a[10]);
        if c.call(super::obj::obj_delete, 0xFFB4_7C70) {
            return;
        }
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// The river stage's animated layers: every 8 frames the next of a
/// cycle of image sets (FF953EC0, 80h each, until FF9542C0) on the
/// objects of lists 105DBB0 (z 2 / 1) and 105DB90 (z 0 / 1).
pub fn river_layers_proc(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF95_3EC0);
    river_layers_frame(c);
}

fn river_layers_frame(c: &mut Ctx) {
    c.a[8] = c.movi(0x0105_DBB0);
    c.a[9] = c.movi(0x0105_DB90);
    loop {
        c.a[8] = c.ld(c.a[8], 1);
        if c.z() {
            break;
        }
        c.a[1] = c.ld(c.a[11].wrapping_add(0x20), 1);
        c.a[2] = c.ld(c.a[8].wrapping_add(0xC0), 1);
        c.cmp(c.a[2], 2);
        if !c.z() {
            c.a[1] = c.ld(c.a[11], 1);
            c.cmp(c.a[2], 1);
            if !c.z() {
                continue;
            }
        }
        if c.call(super::misc::obj_image_keep_pos, 0xFF95_3C00) {
            return;
        }
    }
    loop {
        c.a[9] = c.ld(c.a[9], 1);
        if c.z() {
            break;
        }
        c.a[1] = c.ld(c.a[11].wrapping_add(0x60), 1);
        c.a[2] = c.ld(c.a[9].wrapping_add(0xC0), 1);
        if !c.z() {
            c.a[1] = c.ld(c.a[11].wrapping_add(0x40), 1);
            c.cmp(c.a[2], 1);
            if !c.z() {
                continue;
            }
        }
        c.push(c.a[8]);
        c.a[8] = c.mov(c.a[9]);
        if c.call(super::misc::obj_image_keep_pos, 0xFF95_3D10) {
            return;
        }
        c.a[8] = c.pop();
    }
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFF95_3D90);
}

pub fn river_layers_slept(c: &mut Ctx) {
    c.a[11] = c.add(c.a[11], 0x80);
    c.cmp(c.a[11], 0xFF95_42C0);
    if c.z() {
        return river_layers_proc(c);
    }
    river_layers_frame(c);
}

/// MMTM A0,A1-A6: one blit entry (six longs) down from A0.
fn blit6(c: &mut Ctx) {
    for r in 1..=6 {
        c.a[0] = c.a[0].wrapping_sub(0x20);
        let (a, v) = (c.a[0], c.a[r]);
        c.wl(a, v);
    }
}

/// A3 = image A7's +0 (long), A5 = +40h, A6 = (+60h | 8002h) << 16.
fn img3(c: &mut Ctx, a7: u32) {
    c.a[7] = c.movi(a7);
    c.a[3] = c.ld(a7, 1);
    c.a[5] = c.ld(a7.wrapping_add(0x40), 1);
    img_ctl(c);
}

fn img_ctl(c: &mut Ctx) {
    let a7 = c.a[7];
    c.a[6] = c.ld(a7.wrapping_add(0x60), 0);
    c.a[6] = c.or(c.a[6], 0x8002);
    c.a[6] = c.sll(c.a[6], 0x10);
}

/// The fight HUD's fixed blits, built down from hud_blits (105F2F0):
/// bar frames, the two name plates by character, health bars, ...
pub fn hud_setup(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2120, 0, c.a[0]);
    c.a[0] = c.movi(0x0105_F2F0);
    c.a[1] = c.movi(0x0100_0100);
    c.a[7] = c.movi(0xFFD3_AA60);
    c.a[2] = c.movi(0x101);
    c.a[5] = c.ld(0xFFD3_AAA0, 1);
    img_ctl(c);
    c.a[3] = c.clr();
    for y in [0x2A_0018, 0x2A_0026, 0x2A_016B, 0x2A_015D] {
        c.a[4] = c.movi(y);
        blit6(c);
    }
    c.a[2] = c.movi(0x101);
    for r in 3..=6 {
        c.a[r] = c.clr();
    }
    blit6(c);
    blit6(c);
    for (ch, tab) in [(0x0106_0A30, 0xFF9A_13A0), (0x0106_15E0, 0xFF9A_1A60)] {
        c.a[7] = c.ld(ch, 0);
        c.a[7] = c.sll(c.a[7], 6);
        c.a[7] = c.add(c.a[7], tab);
        let a7 = c.a[7];
        c.a[4] = c.ld(a7.wrapping_add(0x20), 1);
        c.a[7] = c.ld(a7, 1);
        if ch == 0x0106_0A30 {
            c.a[2] = c.movi(0x101);
        }
        let a7 = c.a[7];
        c.a[3] = c.ld(a7, 1);
        c.a[5] = c.ld(a7.wrapping_add(0x40), 1);
        img_ctl(c);
        blit6(c);
    }
    c.a[3] = c.movi(0x0106_0A60);
    c.call(hud_name_width, 0xFF9A_0050);
    c.a[2] = c.movi(0x0B0B_0000);
    c.a[4] = c.movi(0x1A_0015);
    c.a[5] = c.movi(0x0200_0000);
    c.a[6] = c.movi(0xA00C);
    c.a[6] = c.sll(c.a[6], 0x10);
    blit6(c);
    c.a[3] = c.movi(0x0106_1610);
    c.call(hud_name_width, 0xFF9A_0190);
    c.a[4] = c.movi(0x1A_00D4);
    blit6(c);
    c.a[2] = c.movi(0x101);
    c.a[7] = c.movi(0xFFD3_B0B0);
    c.a[3] = c.ld(0xFFD3_B0B0, 1);
    c.a[4] = c.movi(0x7_00BB);
    c.a[5] = c.ld(0xFFD3_B0F0, 1);
    img_ctl(c);
    blit6(c);
    c.a[4] = c.movi(0x7_00C8);
    blit6(c);
    img3(c, 0xFFD3_B580);
    for x in [0xA_0015, 0xA_0164] {
        c.a[4] = c.movi(x);
        blit6(c);
        for _ in 0..2 {
            c.a[4] = c.add(c.a[4], 0xA);
            blit6(c);
        }
    }
    c.a[2] = c.movi(0x707);
    c.a[2] = c.sll(c.a[2], 0x10);
    c.a[3] = c.movi(0x4_0030);
    c.a[4] = c.movi(0x23_0015);
    c.a[5] = c.movi(0x0200_0000);
    c.a[6] = c.movi(0xA00C);
    c.a[6] = c.sll(c.a[6], 0x10);
    blit6(c);
    c.a[4] = c.movi(0x23_0149);
    blit6(c);
    c.a[7] = c.movi(0xFFD3_B5F0);
    c.a[2] = c.movi(0x101);
    c.a[3] = c.ld(0xFFD3_B5F0, 1);
    c.a[4] = c.movi(0x19_0014);
    c.a[5] = c.ld(0xFFD3_B630, 1);
    img_ctl(c);
    blit6(c);
    c.a[7] = c.movi(0xFFD3_B6D0);
    img_ctl(c);
    c.a[5] = c.ld(0xFFD3_B710, 1);
    c.a[4] = c.movi(0x19_00D3);
    blit6(c);
    c.st_(0x0105_F2F0, 1, c.a[0]);
}

/// A3 = the word at A3, at least 3, | 80000h.
pub fn hud_name_width(c: &mut Ctx) {
    c.a[3] = c.ld(c.a[3], 0);
    c.cmp(c.a[3], 3);
    if c.c() {
        c.a[3] = c.movk(3);
    }
    c.a[3] = c.or(c.a[3], 0x8_0000);
}

/// The HUD of a side with no player: the "insert coin"/"press start"
/// image (by credits) in place of its bars; then the bars blink process
/// (id 0Ah), if any, restarts.
pub fn hud_idle_side(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.a[5] = c.clr();
    for (state, clr, x, x_idle, store, ret) in [
        (0x0106_09A0, [0x0105_E990, 0x0105_E8D0, 0x0105_E810], 0xA_0015, 0xA_0014, 0x0105_EE70, 0xFF9A_2700),
        (0x0106_1550, [0x0105_E750, 0x0105_E690, 0x0105_E5D0], 0xA_012A, 0xA_011D, 0x0105_EF30, 0xFF9A_2920),
    ] {
        c.a[0] = c.movi(0xFFD3_B120);
        c.a[4] = c.movi(x);
        c.a[1] = c.ld(state, 0);
        c.cmp(c.a[1], 1);
        if !c.z() {
            for a in clr {
                c.st_(a, 1, c.a[5]);
            }
            c.call(hud_idle_image, ret);
            c.a[4] = c.movi(x_idle);
        }
        c.call(hud_idle_regs, ret + 0x50);
        c.a[0] = c.movi(store);
        c.a[5] = c.clr();
        c.call(hud_idle_store, ret + 0xB0);
    }
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0xA);
    if c.call(super::process::process_find, 0xFF9A_2A40) {
        return;
    }
    if !c.z() {
        c.a[7] = c.movi(0xFF81_5270);
        c.call(super::process::process_set_entry, 0xFF9A_2AB0);
    }
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
}

/// A0 = image FFD3A940, or FFD3A9D0 unless credits_short_start (C).
pub fn hud_idle_image(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFD3_A940);
    if c.call(credits_short_start, 0xFF9A_2BE0) {
        return;
    }
    if !c.c() {
        c.a[0] = c.movi(0xFFD3_A9D0);
    }
}

pub fn hud_idle_regs(c: &mut Ctx) {
    let a0 = c.a[0];
    c.a[1] = c.ld(a0, 1);
    c.a[2] = c.ld(a0.wrapping_add(0x40), 1);
    c.a[3] = c.ld(a0.wrapping_add(0x60), 0);
    c.a[3] = c.or(c.a[3], 0x8002);
    c.a[3] = c.sll(c.a[3], 0x10);
}

pub fn hud_idle_store(c: &mut Ctx) {
    let a0 = c.a[0];
    c.st_(a0.wrapping_add(0x60), 1, c.a[5]);
    c.st_(a0, 1, c.a[3]);
    c.st_(a0.wrapping_add(0x20), 1, c.a[2]);
    c.st_(a0.wrapping_add(0x40), 1, c.a[4]);
    c.st_(a0.wrapping_add(0x60), 1, c.a[1]);
}

/// C: free play is off and there are credits, but fewer than a start
/// costs (adjustments 12h and 0Bh).
pub fn credits_short_start(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.movi(0x12);
    if super::call_ptr(c, 0xFFB9_0B90, 0xFFB9_8760) {
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.z() {
        if super::call_ptr(c, 0xFFB9_7B20, 0xFFB9_87A0) {
            return;
        }
        c.cmp(c.a[0], 1);
        if !c.c() {
            c.a[1] = c.mov(c.a[0]);
            c.a[0] = c.movi(0xB);
            if super::call_ptr(c, 0xFFB9_0B90, 0xFFB9_8830) {
                return;
            }
            c.cmp(c.a[1], c.a[0]);
        }
    }
    c.mmfm_sp(&[0, 1]);
}

/// Combo hits A11 on side A8+1C0h: replace any combo display (id 117h)
/// with a damage display process; after 10 frames the hit count.
pub fn combo_display(c: &mut Ctx) {
    use super::process::{process_create, process_kill_id};
    let (a8, a13) = (c.a[8], c.a[13]);
    c.mvm(a8 + 0x1C0, a13 + 0x230, 0);
    c.a[0] = c.movi(0x117);
    if c.call(process_kill_id, 0xFFB4_6CF0) {
        return;
    }
    c.a[0] = c.movi(0x117);
    if c.call(super::misc::obj_kill_id, 0xFFB4_6D40) {
        return;
    }
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    c.a[1] = c.movi(0x117);
    c.a[7] = c.movi(0xFFB4_6F20);
    if c.call(process_create, 0xFFB4_6DE0) {
        return;
    }
    let (a0, a13) = (c.a[0], c.a[13]);
    c.mvm(a13 + 0x230, a0 + 0x230, 0);
    c.a[0] = c.movi(0xA);
    c.call(process_sleep, 0xFFB4_6E60);
}

pub fn combo_display_slept(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[10]);
    c.a[4] = c.movi(0x0058_0000);
    c.a[5] = c.movi(0xFFD3_AC10);
    c.a[6] = c.movk(1);
    if c.call(super::fighter::combo_number, 0xFFB4_6F00) {
        return;
    }
    combo_slide(c);
}

/// The damage figure (A11) beside the count, moved 30h further on unless
/// on side 2.
pub fn combo_damage_display(c: &mut Ctx) {
    c.a[4] = c.movi(0x0048_0000);
    c.a[5] = c.movi(0xFFD3_ACA0);
    c.a[6] = c.movk(7);
    if c.call(super::fighter::combo_number, 0xFFB4_6FB0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.cmp(c.a[0], 2);
    if !c.z() {
        c.a[0] = c.movi(0x30);
        c.a[1] = c.ld(c.a[8] + 0x90, 0);
        c.a[2] = c.ld(c.a[9] + 0x90, 0);
        c.a[1] = c.add(c.a[1], c.a[0]);
        c.a[2] = c.add(c.a[2], c.a[0]);
        c.st_(c.a[8] + 0x90, 0, c.a[1]);
        c.st_(c.a[9] + 0x90, 0, c.a[2]);
        c.cmp(c.a[10], c.a[9]);
        if !c.z() {
            c.a[2] = c.ld(c.a[10] + 0x90, 0);
            c.a[2] = c.add(c.a[2], c.a[0]);
            c.st_(c.a[10] + 0x90, 0, c.a[2]);
        }
    }
    combo_slide(c);
}

/// Digit object A0 showing digit A2 at x A5 (the 1 nudged 2 right).
pub fn match_wins_digit_at(c: &mut Ctx) {
    c.a[7] = c.clr();
    c.cmp(c.a[2], 1);
    if c.z() {
        c.a[7] = c.movk(2);
    }
    c.a[2] = c.sll(c.a[2], 5);
    c.a[2] = c.add(c.a[2], 0xFF9A_2180);
    c.a[2] = c.ld(c.a[2], 1);
    let (a0, a2) = (c.a[0], c.a[2]);
    c.mvm(a2 + 0x40, a0 + 0x20, 1);
    c.mvm(a2, a0 + 0x60, 1);
    c.a[4] = c.ld(a2 + 0x60, 0);
    c.a[4] = c.or(c.a[4], 0x8002);
    c.a[4] = c.sll(c.a[4], 0x10);
    c.st_(a0, 1, c.a[4]);
    c.a[5] = c.add(c.a[5], c.a[7]);
    c.st_(a0 + 0x40, 1, c.a[5]);
    c.a[5] = c.sub(c.a[5], c.a[7]);
}

/// The win medals: one image for a win, both slots for two, per player.
pub fn wins_icons_show(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.a[5] = c.movi(0xFFD3_AA60);
    c.a[5] = c.ld(c.a[5], 1);
    for (wins, s0, s1) in [(0x0106_0A90, 0x0105_F290, 0x0105_F1D0), (0x0106_1640, 0x0105_F110, 0x0105_F050)] {
        c.a[0] = c.clr();
        c.a[1] = c.clr();
        c.a[2] = c.ld(wins, 0);
        if !c.z() {
            c.a[0] = c.mov(c.a[5]);
            c.a[2] = c.dec(c.a[2], 1);
            if !c.z() {
                c.a[1] = c.mov(c.a[5]);
            }
        }
        c.st_(s0, 1, c.a[0]);
        c.st_(s1, 1, c.a[1]);
    }
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
}

/// Full health (A6h) and run meters (30h), shown and kept; then the bar
/// positions.
pub fn bars_reset(c: &mut Ctx) {
    c.a[0] = c.movi(0xA6);
    for a in [0x0106_0A60, 0x0106_1610, 0x0105_EC90, 0x0105_EBD0] {
        c.st_(a, 0, c.a[0]);
    }
    c.a[0] = c.movi(0x30);
    for a in [0x0106_0A70, 0x0105_E510, 0x0106_1620, 0x0105_E450] {
        c.st_(a, 0, c.a[0]);
    }
    hud_pos_init(c);
}

pub fn hud_hide(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2120, 0, c.a[0]);
}

/// The match wins A3 as digit objects (A0 the last of three, x A5):
/// all three cleared, then hundreds (if any), tens and units.
pub fn match_wins_digits(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[0]);
    c.a[7] = c.clr();
    for i in 0..3 {
        if i > 0 {
            c.a[1] = c.sub(c.a[1], 0xC0);
        }
        c.st_(c.a[1] + 0x60, 1, c.a[7]);
    }
    c.a[1] = c.mov(c.a[3]);
    c.a[7] = c.movi(0x64);
    c.a[1] = c.divs_odd(c.a[7], c.a[1]);
    if !c.z() {
        c.a[2] = c.mov(c.a[1]);
        c.a[7] = c.movi(0x64);
        c.a[1] = c.mpys(c.a[7], c.a[1]) as u32;
        c.a[3] = c.sub(c.a[3], c.a[1]);
        c.call(match_wins_digit_at, 0xFF9A_0E90);
        c.a[5] = c.add(c.a[5], 0xA);
    }
    c.a[0] = c.sub(c.a[0], 0xC0);
    c.a[1] = c.mov(c.a[3]);
    c.a[7] = c.movk(0xA);
    c.a[1] = c.divs_odd(c.a[7], c.a[1]);
    c.a[2] = c.mov(c.a[1]);
    c.a[1] = c.sll(c.a[1], 1);
    c.a[3] = c.sub(c.a[3], c.a[1]);
    c.a[1] = c.sll(c.a[1], 2);
    c.a[3] = c.sub(c.a[3], c.a[1]);
    c.call(match_wins_digit_at, 0xFF9A_0F60);
    c.a[5] = c.add(c.a[5], 0xA);
    c.a[0] = c.sub(c.a[0], 0xC0);
    c.a[2] = c.mov(c.a[3]);
    match_wins_digit_at(c);
}

/// Each human player's match wins under the bars, with its label.
pub fn match_wins_show(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        c.a[3] = c.ld(0x0106_22F0, 0);
        c.a[0] = c.movi(0x0105_E930);
        c.a[5] = c.movi(0x000A_0042);
        c.call(match_wins_digits, 0xFF9A_0AA0);
        c.a[5] = c.movi(0x000A_0015);
        c.a[0] = c.movi(0x0105_EE70);
        c.st_(c.a[0] + 0x40, 1, c.a[5]);
    }
    c.a[0] = c.ld(0x0106_1550, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        return;
    }
    c.a[3] = c.ld(0x0106_2300, 0);
    c.a[5] = c.movi(0x000A_0156);
    c.a[0] = c.movi(0x0105_E6F0);
    c.call(match_wins_digits, 0xFF9A_0C30);
    c.a[5] = c.movi(0x000A_012A);
    c.cmp(c.a[3], 0x64);
    if !c.c() {
        c.a[5] = c.sub(c.a[5], 0xA);
    }
    c.a[0] = c.movi(0x0105_EF30);
    c.st_(c.a[0] + 0x40, 1, c.a[5]);
}

pub fn hud_show(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    hud_on_set(c);
}

pub fn hud_on_set(c: &mut Ctx) {
    c.st_(0x0106_2120, 0, c.a[0]);
}

/// The whole HUD again: bars, names, win icons, match wins, idle side.
pub fn hud_redraw(c: &mut Ctx) {
    if c.call(hud_setup, 0xFF9A_33F0) {
        return;
    }
    if c.call(hud_show, 0xFF9A_3420) {
        return;
    }
    if c.call(wins_icons_show, 0xFF9A_3450) {
        return;
    }
    if c.call(match_wins_show, 0xFF9A_3480) {
        return;
    }
    c.call(hud_idle_side, 0xFF9A_34B0);
}

/// No world layers (the empty list FF9627E0), HUD on.
pub fn hud_hide_world(c: &mut Ctx) {
    if c.call(screen_reset_hud, 0xFF9C_0EB0) {
        return;
    }
    c.a[0] = c.movi(0xFF96_27E0);
    c.st_(0x0105_D830, 1, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0105_D7E0, 0, c.a[0]);
    c.st_(0x0105_D810, 0, c.a[0]);
    c.a[0] = c.movk(1);
    c.st_(0x0106_2120, 0, c.a[0]);
}

pub fn hud_hide_all(c: &mut Ctx) {
    if c.call(hud_hide_world, 0xFF9C_0E50) {
        return;
    }
    hud_hide(c);
}

/// screen_reset (ROM: video), the HUD set up, palette FFDD6F30.
pub fn screen_reset_hud(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_6510, 0xFF9B_6480) {
        return;
    }
    screen_reset_hud_2(c);
}

pub fn screen_reset_hud_2(c: &mut Ctx) {
    if c.call(hud_setup, 0xFF9B_64B0) {
        return;
    }
    c.a[0] = c.movi(0xFFDD_6F30);
    super::palette::palette_get(c);
}

/// Process-stack call: every 5 frames until process 11Ah (the health bar
/// fill) exists.
pub fn wait_health_fill(c: &mut Ctx) {
    c.a[0] = c.movi(5);
    c.call(process_sleep, 0xFF9A_5E60);
}

pub fn wait_health_fill_slept(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0x11A);
    if c.call(super::process::process_find, 0xFF9A_5ED0) {
        return;
    }
    if c.z() {
        return wait_health_fill(c);
    }
    hud_pstk_ret(c);
}

pub fn hud_pstk_ret(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF9A_5F00);
}

/// Attract mode: play mode 0, (DIP switch 8) muted, a random demo
/// action 0-6, the idle side text.
pub fn attract_vars(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2FF0, 0, c.a[0]);
    c.a[0] = c.movk(4);
    let (a, v) = (c.a[13] + 0x390, c.a[0]);
    c.stb(a, v);
    c.a[0] = c.clr();
    c.st_(0x0106_2430, 0, c.a[0]);
    if c.call(super::cmos::dsw_read_bits, 0xFF9C_0C30) {
        return;
    }
    c.a[0] = c.and(c.a[0], 8);
    if !c.z() && super::call_ptr(c, 0xFF9C_0D80, 0xFF9C_0C90) {
        return;
    }
    attract_vars_2(c);
}

pub fn attract_vars_2(c: &mut Ctx) {
    c.a[0] = c.movk(7);
    if c.call(super::random::random, 0xFF9C_0CD0) {
        return;
    }
    c.a[0] = c.dec(c.a[0], 1);
    let (a, v) = (c.a[13] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    if c.call(hud_idle_side, 0xFF9C_0D30) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x010B_A8D0, 0, c.a[0]);
}
