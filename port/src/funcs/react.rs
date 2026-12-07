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

const REACT_LOW_PUNCH_BLOCK: u32 = 0xFFAE_AF80;

pub static FUNCS: &[Func] = &[
    f!(0xFFAF_1DD0, react_stop_if_over),
    f!(0xFFAF_1480, react_recover_22),
    f!(0xFFAF_14B0, react_recover),
    f!(0xFFAF_16D0, react_recover_frame),
    f!(0xFFAF_18B0, react_recover_done),
    f!(0xFFAF_2300, react_to_neutral),
    f!(0xFFB0_DF70, blood_effect),
    f!(0xFFB5_8140, pick_random_inline2),
    f!(0xFFAF_2330, sound_group_6),
    f!(0xFFAE_9A50, react_low_punch),
    f!(0xFFAE_9A70, react_low_punch_counted),
    f!(0xFFAE_9B00, react_low_punch_begun),
    f!(0xFFAE_9B60, react_low_punch_sounded),
    f!(0xFFAE_9B90, react_low_punch_counted2),
    f!(0xFFAE_9C30, react_low_punch_anim),
    f!(0xFFAE_9CE0, react_low_punch_done),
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

pub fn react_to_neutral(c: &mut Ctx) {
    super::human::fighter_neutral(c);
}

/// A0 = blood effect (below Dh; none with no_blood): its process
/// (class 201h, table FFB0E0F0); A0 = it, Z: none.
pub fn blood_effect(c: &mut Ctx) {
    c.push(c.a[2]);
    c.a[2] = c.ld(0x0106_21D0, 0);
    if c.z() {
        c.a[2] = c.movi(0xD);
        c.cmp(c.a[0], c.a[2]);
        if c.c() {
            c.a[0] = c.sll(c.a[0], 5);
            c.a[0] = c.add(c.a[0], 0xFFB0_E0F0);
            c.a[7] = c.ld(c.a[0], 1);
            c.a[1] = c.movi(0x201);
            if c.call(super::process::process_create, 0xFFB0_E0B0) {
                return;
            }
        }
    }
    c.a[2] = c.pop();
    c.a[0] = c.mov(c.a[0]);
}

/// One of two sounds (the inline table after the call).
pub fn pick_random_inline2(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.push(0xFFB5_8170);
    super::sound::pick_random_inline(c);
}


pub fn sound_group_6(c: &mut Ctx) {
    c.a[0] = c.movk(6);
    super::sound::sound_group_pick(c);
}

/// Hit by a low punch. block_count_inc, hit_react_begin, hit_sound_low,
/// hit_count_dec, fighter_low and char_anim_play are ROM; the rest is
/// glue: action 509h, animation 1Dh (7 when low), then neutral.
pub fn react_low_punch(c: &mut Ctx) {
    c.push(0xFFAE_9A70);
    c.jump = Some(0xFFAE_BD20);
}

pub fn react_low_punch_counted(c: &mut Ctx) {
    c.a[6] = c.movk(1);
    c.a[5] = c.movi(0xFFAE_9D00);
    c.a[7] = c.movi(REACT_LOW_PUNCH_BLOCK);
    c.push(0xFFAE_9B00);
    c.jump = Some(0xFFAE_B880);
}

pub fn react_low_punch_begun(c: &mut Ctx) {
    if c.call(sound_group_6, 0xFFAE_9B30) {
        return;
    }
    c.push(0xFFAE_9B60);
    c.jump = Some(0xFFB5_82D0);
}

pub fn react_low_punch_sounded(c: &mut Ctx) {
    c.push(0xFFAE_9B90);
    c.jump = Some(0xFF9A_F3D0);
}

pub fn react_low_punch_counted2(c: &mut Ctx) {
    c.a[0] = c.movi(0x509);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movi(0x3_001D);
    c.push(0xFFAE_9C30);
    c.jump = Some(0xFF9B_1910);
}

pub fn react_low_punch_anim(c: &mut Ctx) {
    if c.c() {
        c.a[9] = c.movi(0x3_0007);
    }
    c.a[7] = c.add(0xFFAE_9C80, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    c.jump = Some(0xFF9B_B100);
}

pub fn react_low_punch_done(c: &mut Ctx) {
    react_to_neutral(c);
}
