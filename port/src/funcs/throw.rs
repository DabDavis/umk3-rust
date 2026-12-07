//! Throws: grabbing the opponent and holding it while the thrower's
//! animation runs; animation segment helpers the throws use.

use super::misc::pop_a8_a13;
use super::obj::char_anim;
use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFAB_EB90, throw_begin),
    f!(0xFFAB_F3D0, throw_grab_start),
    f!(0xFF9B_8B40, throw_hold_victim),
    f!(0xFF9B_5590, push_off_40),
    f!(0xFF9A_DF70, kode_flag_test),
    f!(0xFF9B_92C0, opp_char_anim),
    f!(0xFFAB_F610, throw_sound_3),
    f!(0xFFAB_F630, throw_sound_4),
    f!(0xFF9B_9FF0, char_anim_segment),
    f!(0xFF9B_A060, char_anim_alt_segment),
    f!(0xFF9F_7FD0, close_anim_segment),
    f!(0xFF9B_C550, anim_play_c),
    f!(0xFF9B_C5E0, anim_play_c_slept),
    f!(0xFF9B_5570, push_off_3),
    f!(0xFFAB_5C30, attack_desc_save),
];

const PUSH_OFF_TIMER: u32 = 0x0106_2140;
const KODE_FLAGS: u32 = 0x0106_2D10;
/// Throw animation per character (word).
const THROW_CHAR_TABLE: u32 = 0xFFAB_EFF0;

/// Start a throw: sound, move_begin, darken, the opponent's attached
/// object gone, push-off 30h; the opponent plays its thrown animation
/// (A11, from THROW_CHAR_TABLE) and faces us with its combo ended; the
/// thrower plays 23h; action 504h and grab (throw_grab_start). Kode
/// flag 2 also spawns misc process 32h.
pub fn throw_begin(c: &mut Ctx) {
    if c.call(throw_sound_3, 0xFFAB_EBB0)
        || c.call(super::misc::move_begin, 0xFFAB_EBE0)
        || c.call(super::fighter::dark_flash_38, 0xFFAB_EC10)
    {
        return;
    }
    c.a[0] = c.ld(c.a[13].wrapping_add(0x140), 1);
    if c.call(super::obj::delete_attached_obj, 0xFFAB_EC60) {
        return;
    }
    c.a[0] = c.movi(0x30);
    c.st_(PUSH_OFF_TIMER, 0, c.a[0]);
    c.a[0] = c.movi(THROW_CHAR_TABLE);
    if c.call(super::input::char_word, 0xFFAB_ED10) {
        return;
    }
    c.a[9] = c.mov(c.a[0]);
    if c.call(opp_char_anim, 0xFFAB_ED50) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[10] = c.ld(c.a[13].wrapping_add(0x140), 1);
    c.a[9] = c.movi(0x23);
    if c.call(char_anim, 0xFFAB_EDD0) {
        return;
    }
    for (f, ret) in [(0xFF9B_3FB0, 0xFFAB_EE00), (0xFF9A_ECE0, 0xFFAB_EE60), (0xFF9B_05D0, 0xFFAB_EEC0)] {
        c.a[0] = c.movi(f);
        if c.call(super::misc::call_as_opponent, ret) {
            return;
        }
    }
    c.a[0] = c.movi(0x504);
    if c.call(throw_grab_start, 0xFFAB_EF30) {
        return;
    }
    c.a[0] = c.movi(2);
    if c.call(kode_flag_test, 0xFFAB_EF80) {
        return;
    }
    if !c.z() {
        c.a[0] = c.movi(0x32);
        c.call(super::combo::spawn_misc_proc, 0xFFAB_EFE0);
    }
}

/// Action A0; the opponent held (grab_wait_release) and its +60h = A0.
pub fn throw_grab_start(c: &mut Ctx) {
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[0]);
    c.push(c.a[0]);
    c.a[7] = c.movi(0xFFAB_F4D0);
    if c.call(throw_hold_victim, 0xFFAB_F460) {
        return;
    }
    c.a[1] = c.ld(c.a[13].wrapping_add(0x170), 1);
    c.a[0] = c.pop();
    c.st_(c.a[1].wrapping_add(0x60), 1, c.a[0]);
}

/// Push-off 40h; the opponent stopped, handler P, action 0, flag 4, its
/// palette, attached object gone; its process goes on at A7.
pub fn throw_hold_victim(c: &mut Ctx) {
    c.push(c.a[7]);
    if c.call(push_off_40, 0xFF9B_8B70)
        || c.call(super::obj::opp_stop, 0xFF9B_8BA0)
        || c.call(super::hit::opp_handler_p, 0xFF9B_8BD0)
    {
        return;
    }
    c.mmtm_sp(&[8, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13.wrapping_add(0x140), 1);
    let o = c.ld(a13.wrapping_add(0x170), 1);
    c.a[13] = o;
    c.a[0] = c.clr();
    c.st_(o.wrapping_add(0x1F0), 0, c.a[0]);
    c.a[4] = c.ld(o.wrapping_add(0x210), 0);
    c.a[4] = c.or(c.a[4], 4);
    c.st_(o.wrapping_add(0x210), 0, c.a[4]);
    if c.call(super::combo::fighter_palette, 0xFF9B_8D00)
        || c.call(super::obj::delete_attached_obj, 0xFF9B_8D20)
    {
        return;
    }
    c.mmfm_sp(&[8, 13]);
    c.a[7] = c.pop();
    super::hit::opp_process_set_entry(c);
}

pub fn push_off_40(c: &mut Ctx) {
    c.a[7] = c.movi(0x40);
    c.st_(PUSH_OFF_TIMER, 0, c.a[7]);
}

/// Z clear if kode flag A0 is on (A14 = flags & A0).
pub fn kode_flag_test(c: &mut Ctx) {
    c.a[14] = c.ld(KODE_FLAGS, 1);
    c.a[14] = c.and(c.a[14], c.a[0]);
}

/// A9 = animation A9 of the opponent's character.
pub fn opp_char_anim(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13.wrapping_add(0x140), 1);
    c.a[13] = c.ld(a13.wrapping_add(0x170), 1);
    if c.call(char_anim, 0xFF9B_9350) {
        return;
    }
    pop_a8_a13(c);
}

pub fn throw_sound_3(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::sound::sound_group_pick(c);
}

pub fn throw_sound_4(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::sound::sound_group_pick(c);
}

/// A9 = animation A9, A14 segments in.
pub fn char_anim_segment(c: &mut Ctx) {
    c.push(c.a[14]);
    if c.call(char_anim, 0xFF9B_A030) {
        return;
    }
    c.a[14] = c.pop();
    super::misc::anim_skip_segments(c);
}

/// char_anim_segment from the alternate table.
pub fn char_anim_alt_segment(c: &mut Ctx) {
    c.push(c.a[14]);
    if c.call(super::obj::char_anim_alt, 0xFF9B_A0A0) {
        return;
    }
    c.a[14] = c.pop();
    super::misc::anim_skip_segments(c);
}

/// A9 = animation << 8 | segment, animation bit 7 = the alternate table.
pub fn close_anim_segment(c: &mut Ctx) {
    c.a[9] = c.zext(c.a[9], 0);
    c.a[14] = c.mov(c.a[9]);
    c.a[14] = c.sll(c.a[14], 0x18);
    c.a[14] = c.srl(c.a[14], 0x18);
    c.a[9] = c.srl(c.a[9], 8);
    if !c.btst(c.a[9], 7) {
        return char_anim_segment(c);
    }
    c.a[9] = c.and(c.a[9], 0xFFFF_FF7F);
    char_anim_alt_segment(c);
}

/// anim_play for both A8 and its attached object (anim_step_both).
pub fn anim_play_c(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[0]);
    c.wl(a, v);
    anim_play_c_slept(c);
}

pub fn anim_play_c_slept(c: &mut Ctx) {
    if c.call(super::misc::anim_step_both, 0xFF9B_C580) {
        return;
    }
    if c.z() {
        let a12 = c.a[12];
        c.a[0] = c.rl(a12);
        c.a[12] = a12.wrapping_add(0x20);
        return super::pstk_ret(c, 0xFF9B_B620);
    }
    c.a[0] = c.ld(c.a[12], 1);
    c.call(super::process::process_sleep, 0xFF9B_C5E0);
}

pub fn push_off_3(c: &mut Ctx) {
    c.a[7] = c.movk(3);
    c.st_(PUSH_OFF_TIMER, 0, c.a[7]);
}

/// A13+100h = attack_desc (A0 kept).
pub fn attack_desc_save(c: &mut Ctx) {
    c.push(c.a[0]);
    if c.call(super::hit::attack_desc, 0xFFAB_5C70) {
        return;
    }
    c.st_(c.a[13].wrapping_add(0x100), 1, c.a[0]);
    c.a[0] = c.pop();
}
