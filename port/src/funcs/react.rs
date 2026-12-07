//! Recovering from a hit reaction (FFAF1480-FFAF1A30): the recovery
//! animation (21h, or 22h), ending early into a crouch or a jump when the
//! stick says so (human), else back to the fight (ROM, FFAF2300).

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFAF_1DD0, react_stop_if_over),
    f!(0xFFAF_1480, react_recover_22),
    f!(0xFFAF_14B0, react_recover),
    f!(0xFFAF_16D0, react_recover_frame),
    f!(0xFFAF_18B0, react_recover_done),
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
