//! Fighter input helpers: the stick, the run meter, press history,
//! crouching and standing, draw order against the opponent.

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF82_3040, stick_held_masked),
    f!(0xFF82_30A0, stick_held),
    f!(0xFF82_6C60, stick_up_held),
    f!(0xFF82_6C90, stick_left_held),
    f!(0xFF82_6CC0, stick_toward_held),
    f!(0xFF82_6D50, stick_back_held),
    f!(0xFF82_6DB0, stick_right_held),
    f!(0xFF82_6E50, down_held),
    f!(0xFF82_03C0, crouch_time_inc),
    f!(0xFF82_0420, stand_up),
    f!(0xFF82_1E00, run_meter_empty),
    f!(0xFF82_1EC0, run_meter_use),
    f!(0xFF82_1FA0, run_meter_ptrs),
    f!(0xFF82_6140, press_last),
    f!(0xFF9D_88A0, press_hist_of_a8),
    f!(0xFF9D_8960, stick_hist_of_a8),
    f!(0xFF9D_8820, hist_prev),
    f!(0xFF82_6A80, draw_in_front),
    f!(0xFF82_6B30, draw_behind),
    f!(0xFF82_6BE0, a2_flags_set_8),
    f!(0xFF82_19C0, run_button_ok),
    f!(0xFF9B_0D20, edge_distances),
    f!(0xFF9B_0D50, opp_wall_dists),
    f!(0xFF9B_3F50, char_word),
    f!(0xFFB0_3210, fighter_stance),
];

const KODE_UNLIMITED_RUN: u32 = 0x0106_2BF0;
const P1_OBJ: u32 = 0x0106_09D0;
const IN0: u32 = 0x0187_FF80;

/// A0 = the stick bits (up 1, down 2, left 4, right 8) of process A13's
/// side (+100h: its input word pointer, active low).
pub fn stick_held(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x100, 1);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[0] = c.not(c.a[0]);
    c.a[0] = c.and(c.a[0], 0xF);
}

/// stick_held, masked by the process word +290h.
pub fn stick_held_masked(c: &mut Ctx) {
    stick_held(c);
    c.a[1] = c.ld(c.a[13] + 0x290, 0);
    c.a[0] = c.and(c.a[0], c.a[1]);
}

fn held(c: &mut Ctx, bits: u32) {
    c.a[7] = bits;
    stick_held(c);
    c.a[0] = c.and(c.a[0], c.a[7]);
    let h = c.a[0] != 0;
    c.setc(h);
}

pub fn stick_up_held(c: &mut Ctx) {
    held(c, 1);
}
pub fn stick_left_held(c: &mut Ctx) {
    held(c, 4);
}
pub fn stick_right_held(c: &mut Ctx) {
    held(c, 8);
}
/// Toward the opponent.
pub fn stick_toward_held(c: &mut Ctx) {
    c.a[7] = 8;
    super::obj::opp_is_right(c);
    let bits = if c.c() { 8 } else { 4 };
    held(c, bits);
}
/// Away from the opponent.
pub fn stick_back_held(c: &mut Ctx) {
    c.a[7] = 4;
    super::obj::opp_is_right(c);
    let bits = if c.c() { 4 } else { 8 };
    held(c, bits);
}
pub fn down_held(c: &mut Ctx) {
    stick_held(c);
    let d = c.btst(c.a[0], 1);
    c.setc(d);
}

pub fn crouch_time_inc(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x220, 0);
    c.a[0] = c.inc(c.a[0], 1);
    c.st_(a13 + 0x220, 0, c.a[0]);
}

/// Action 301h; play animation 4 backward (crouch to stand), 2 frames each.
pub fn stand_up(c: &mut Ctx) {
    c.a[1] = c.movi(0x301);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[9] = c.movk(4);
    c.a[0] = c.movk(2);
    super::play::char_anim_pstk(c);
}

/// A5 = A8's run meter, A6 = its rest timer.
pub fn run_meter_ptrs(c: &mut Ctx) {
    c.a[5] = c.movi(0x0106_0A70);
    c.a[6] = c.movi(0x0106_0AC0);
    c.a[0] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[0]);
    if c.a[0] != c.a[8] {
        c.a[5] = c.movi(0x0106_1620);
        c.a[6] = c.movi(0x0106_1670);
    }
}

/// Empty A8's run meter (rest 28h frames before it refills).
pub fn run_meter_empty(c: &mut Ctx) {
    c.a[1] = c.ld(KODE_UNLIMITED_RUN, 0);
    if c.a[1] != 0 {
        return;
    }
    run_meter_ptrs(c);
    c.a[0] = c.movi(0x28);
    c.st_(c.a[6], 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(c.a[5], 0, 0);
}

/// One frame of running: rest 28h, meter down 1.
pub fn run_meter_use(c: &mut Ctx) {
    c.a[1] = c.ld(KODE_UNLIMITED_RUN, 0);
    if c.a[1] != 0 {
        return;
    }
    run_meter_ptrs(c);
    c.a[0] = c.movi(0x28);
    c.st_(c.a[6], 0, c.a[0]);
    c.a[0] = c.ld(c.a[5], 0);
    if c.a[0] == 0 {
        return;
    }
    c.a[0] = c.dec(c.a[0], 1);
    c.st_(c.a[5], 0, c.a[0]);
}

fn hist_of_a8(c: &mut Ctx, p1: u32, p2: u32) {
    c.a[7] = c.movi(p1);
    c.a[0] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[0]);
    if c.a[0] != c.a[8] {
        c.a[7] = c.movi(p2);
    }
    c.a[6] = c.mov(c.a[7]);
    c.a[7] = c.ld(c.a[7], 1);
}

/// A6 = A8's button-press history (a ring of 14h longs after a write
/// pointer), A7 = its write pointer.
pub fn press_hist_of_a8(c: &mut Ctx) {
    hist_of_a8(c, 0x0106_0AD0, 0x0106_1680);
}
pub fn stick_hist_of_a8(c: &mut Ctx) {
    hist_of_a8(c, 0x0106_0D70, 0x0106_1920);
}

/// A7 back one entry (wrapping), A0 = it.
pub fn hist_prev(c: &mut Ctx) {
    c.a[7] = c.sub(c.a[7], 0x20);
    c.cmp(c.a[7], c.a[6]);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[7] = c.add(c.a[7], 0x280);
    }
    c.a[0] = c.ld(c.a[7], 1);
}

/// A0 = A8's latest press.
pub fn press_last(c: &mut Ctx) {
    press_hist_of_a8(c);
    hist_prev(c);
}

fn draw_order(c: &mut Ctx, opp: u32, me: u32) {
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[0] = c.movi(opp);
    c.st_(c.a[1] + 0xC0, 1, c.a[0]);
    c.a[0] = c.movi(me);
    c.st_(c.a[8] + 0xC0, 1, c.a[0]);
}
pub fn draw_in_front(c: &mut Ctx) {
    draw_order(c, 0x4F, 0x50);
}
pub fn draw_behind(c: &mut Ctx) {
    draw_order(c, 0x50, 0x4F);
}

pub fn a2_flags_set_8(c: &mut Ctx) {
    let a2 = c.a[2];
    c.a[4] = c.ld(a2 + 0x160, 0);
    c.a[4] = c.or(c.a[4], 8);
    c.st_(a2 + 0x160, 0, c.a[4]);
}

/// C set when A13's side holds RUN and A8 has run meter left; holding it
/// with none rests the meter 28h frames.
pub fn run_button_ok(c: &mut Ctx) {
    c.a[3] = c.ld(IN0, 1);
    c.a[3] = c.not(c.a[3]);
    c.a[10] = c.movi(0x40000);
    c.a[7] = c.ld(c.a[13] + 0x20, 0);
    c.cmp(c.a[7], 1);
    if !c.z() {
        c.a[10] = c.movi(0x400000);
    }
    c.a[3] = c.and(c.a[3], c.a[10]);
    if c.z() {
        return c.setc(false);
    }
    c.a[1] = c.movi(0x0106_0A70);
    c.a[0] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[0]);
    if !c.z() {
        c.a[1] = c.movi(0x0106_1620);
    }
    c.a[0] = c.ld(c.a[1], 0);
    if !c.z() {
        return c.setc(true);
    }
    c.a[6] = c.movi(0x0106_0AC0);
    c.a[0] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[0]);
    if !c.z() {
        c.a[6] = c.movi(0x0106_1670);
    }
    c.a[0] = c.movi(0x28);
    c.st_(c.a[6], 0, c.a[0]);
    c.setc(false);
}

/// A3 = A8's x: A5 = its distance to the world's left edge, A6 to the
/// right one (+18Fh).
pub fn edge_distances(c: &mut Ctx) {
    c.a[3] = c.ld(c.a[8] + 0x90, 0);
    wall_dists(c);
}

/// The same for the opponent.
pub fn opp_wall_dists(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[3] = c.ld(c.a[0] + 0x90, 0);
    wall_dists(c);
}

fn wall_dists(c: &mut Ctx) {
    c.a[5] = c.ld(0x0105_F480, 0);
    c.a[5] = c.sub(c.a[5], c.a[3]);
    c.a[5] = c.abs(c.a[5]);
    c.a[6] = c.ld(0x0105_F490, 0);
    c.a[6] = c.add(c.a[6], 0x18F);
    c.a[6] = c.sub(c.a[6], c.a[3]);
    c.a[6] = c.abs(c.a[6]);
}

/// A0 = table of words per character: A0 = A8's.
pub fn char_word(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.a[0] = c.ld(c.a[1], 0);
}

/// Action 303h, the stance animation at A8's character's rate; when the
/// old script position A9 lies inside the new stance loop, keep it there
/// (no restart).
pub fn fighter_stance(c: &mut Ctx) {
    c.a[0] = c.movi(0x303);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[5] = c.mov(c.a[9]);
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim, 0xFFB0_32A0) {
        return;
    }
    c.a[7] = c.mov(c.a[9]);
    c.a[0] = c.movi(0xFFB0_3470);
    char_word(c);
    if c.call(super::anim::anim_set_rate, 0xFFB0_3340) {
        return;
    }
    loop {
        c.a[0] = c.ld(c.a[7], 1);
        c.cmp(c.a[0], 8);
        if !c.z() {
            break;
        }
        c.a[7] = c.ld(c.a[7] + 0x40, 1);
    }
    c.a[7] = c.add(c.a[7], 0xC0);
    loop {
        c.a[0] = c.ld(c.a[7], 1);
        c.a[7] = c.a[7].wrapping_add(0x20);
        c.cmp(c.a[0], 1);
        if c.z() {
            break;
        }
    }
    c.cmp(c.a[5], c.a[7]);
    if c.cc(crate::ctx::Cc::Hi) {
        return;
    }
    c.cmp(c.a[5], c.a[9]);
    if c.c() {
        return;
    }
    c.a[9] = c.mov(c.a[5]);
}
