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
    f!(0xFFAB_D220, throw_victim_land),
    f!(0xFF9B_8B20, opp_set_entry),
    f!(0xFFAB_EA60, opp_set_entry_a11),
    f!(0xFFAB_6F50, kitana_throw),
    f!(0xFFAB_6FF0, kitana_throw_1),
    f!(0xFFAB_7040, kitana_throw_2),
    f!(0xFFAB_70E0, kitana_throw_3),
    f!(0xFFAB_71B0, kitana_throw_4),
    f!(0xFFAB_7230, kitana_throw_5),
    f!(0xFFAB_9530, ninja_throw),
    f!(0xFFAB_9550, ninja_throw_anim),
    f!(0xFFAB_95D0, ninja_throw_1),
    f!(0xFFAB_9620, ninja_throw_2),
    f!(0xFFAB_96C0, ninja_throw_3),
    f!(0xFFAB_9760, ninja_throw_4),
    f!(0xFFAB_97E0, ninja_throw_5),
    f!(0xFFAB_6990, jade_throw),
    f!(0xFFAB_6A30, jade_throw_1),
    f!(0xFFAB_6A80, jade_throw_2),
    f!(0xFFAB_6B20, jade_throw_3),
    f!(0xFFAB_6BC0, jade_throw_4),
    f!(0xFFAB_6C40, jade_throw_5),
    f!(0xFFAB_AF30, nightwolf_throw),
    f!(0xFFAB_AFD0, nightwolf_throw_1),
    f!(0xFFAB_B020, nightwolf_throw_2),
    f!(0xFFAB_B050, nightwolf_throw_play),
    f!(0xFFAB_B0C0, nightwolf_throw_3),
    f!(0xFFAB_B160, nightwolf_throw_4),
    f!(0xFFAB_B1E0, nightwolf_throw_5),
    f!(0xFFAB_D050, throw_victim_fly),
    f!(0xFFAB_D070, throw_victim_fly_land),
    f!(0xFFAB_D1F0, throw_victim_flown),
    f!(0xFFAB_C760, throw_victim_fly_8),
    f!(0xFFAB_C840, throw_victim_flown_8),
    f!(0xFFAB_C670, throw_victim_fly_9),
    f!(0xFFAB_C750, throw_victim_flown_9),
    f!(0xFFAB_6160, throw),
    f!(0xFFAB_A9B0, sheeva_throw),
    f!(0xFFAB_AA50, sheeva_throw_b),
    f!(0xFFAB_AAA0, sheeva_throw_c),
    f!(0xFFAB_AB70, sheeva_throw_d),
    f!(0xFFAB_ABF0, sheeva_throw_e),
    f!(0xFFAB_AC70, sheeva_throw_f),
    f!(0xFFAB_ACF0, sheeva_throw_g),
    f!(0xFFAB_ADC0, sheeva_throw_h),
    f!(0xFFAB_CD00, sheeva_throw_victim),
    f!(0xFFAB_CE70, sheeva_throw_victim_b),
    f!(0xFFAB_CF80, sheeva_throw_victim_c),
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
    if c.call(push_off_40, 0xFF9B_8B70) {
        return;
    }
    hold_rest(c);
}

/// The opponent's process goes on at A7 (opp_stop on, as throw_hold_victim
/// without the push-off).
pub fn opp_set_entry(c: &mut Ctx) {
    c.pushf(1, c.a[7]);
    hold_rest(c);
}

fn hold_rest(c: &mut Ctx) {
    if c.call(super::obj::opp_stop, 0xFF9B_8BA0)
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

/// The thrown fighter lands: on the ground, animation 1Eh skipped to
/// its landing frame, a thud and a 6,6 shake.
pub fn throw_victim_land(c: &mut Ctx) {
    c.pushf(1, c.a[10]);
    if c.call(super::obj::set_on_ground, 0xFFAB_D260) {
        return;
    }
    c.a[9] = c.movi(0x1E);
    if c.call(super::obj::char_anim_skip, 0xFFAB_D2B0) || c.call(super::anim::anim_step, 0xFFAB_D2E0) {
        return;
    }
    c.a[0] = c.movk(2);
    if c.call(super::sound::sound_group_pick, 0xFFAB_D320) || c.call(super::react::shake_6_6, 0xFFAB_D350) {
        return;
    }
    c.mmfm_sp(&[10]);
}

/// opp_set_entry, and A11 into the opponent's process (+A0h).
pub fn opp_set_entry_a11(c: &mut Ctx) {
    if c.call(opp_set_entry, 0xFFAB_EA90) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.st_(c.a[0] + 0xA0, 1, c.a[11]);
}

/// MOVI n,A0; CALLA process_sleep returning to `ret`.
fn nap(c: &mut Ctx, n: u32, ret: u32) {
    c.a[0] = c.movi(n);
    c.call(super::process::process_sleep, ret);
}

const THROW_ANIM: u32 = 0xFFAB_EAE0;
const ANIM_PLAY_C: u32 = 0xFF9B_C550;
const ANIM_PLAY: u32 = 0xFF9B_B540;
const THROW_VICTIM_FLY: u32 = 0xFFAB_D050;

/// Kitana's throw: grab, throw animation at rate 3, 2 frames, sound,
/// the rest at 3; the victim flies (throw_victim_fly), two 8-frame steps.
pub fn kitana_throw(c: &mut Ctx) {
    if c.call(throw_begin, 0xFFAB_6F70) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_6F80, THROW_ANIM);
}

pub fn kitana_throw_1(c: &mut Ctx) {
    nap(c, 2, 0xFFAB_7040);
}

pub fn kitana_throw_2(c: &mut Ctx) {
    if c.call(throw_sound_4, 0xFFAB_7060) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_7070, ANIM_PLAY_C);
}

pub fn kitana_throw_3(c: &mut Ctx) {
    c.a[7] = c.movi(THROW_VICTIM_FLY);
    if c.call(opp_set_entry_a11, 0xFFAB_7130) || c.call(super::anim::anim_step, 0xFFAB_7160) {
        return;
    }
    nap(c, 8, 0xFFAB_71B0);
}

pub fn kitana_throw_4(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFAB_71E0) {
        return;
    }
    nap(c, 8, 0xFFAB_7230);
}

pub fn kitana_throw_5(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_7250);
}

/// The ninjas' throw: as Kitana's, the victim on throw_victim_fly_9,
/// then the recovery at rate 3.
pub fn ninja_throw(c: &mut Ctx) {
    if c.call(throw_begin, 0xFFAB_9550) {
        return;
    }
    ninja_throw_anim(c);
}

pub fn ninja_throw_anim(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_9560, THROW_ANIM);
}

pub fn ninja_throw_1(c: &mut Ctx) {
    nap(c, 3, 0xFFAB_9620);
}

pub fn ninja_throw_2(c: &mut Ctx) {
    if c.call(throw_sound_4, 0xFFAB_9640) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_9650, ANIM_PLAY_C);
}

pub fn ninja_throw_3(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_C670);
    if c.call(opp_set_entry_a11, 0xFFAB_9710) {
        return;
    }
    nap(c, 8, 0xFFAB_9760);
}

pub fn ninja_throw_4(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_9770, ANIM_PLAY);
}

pub fn ninja_throw_5(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_9800);
}

/// Jade's throw (rate 2 after the grab, 10 frames for the flight).
pub fn jade_throw(c: &mut Ctx) {
    if c.call(throw_begin, 0xFFAB_69B0) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_69C0, THROW_ANIM);
}

pub fn jade_throw_1(c: &mut Ctx) {
    nap(c, 3, 0xFFAB_6A80);
}

pub fn jade_throw_2(c: &mut Ctx) {
    if c.call(throw_sound_4, 0xFFAB_6AA0) {
        return;
    }
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAB_6AB0, ANIM_PLAY_C);
}

pub fn jade_throw_3(c: &mut Ctx) {
    c.a[7] = c.movi(THROW_VICTIM_FLY);
    if c.call(opp_set_entry_a11, 0xFFAB_6B70) {
        return;
    }
    nap(c, 0xA, 0xFFAB_6BC0);
}

pub fn jade_throw_4(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFAB_6BD0, ANIM_PLAY);
}

pub fn jade_throw_5(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_6C60);
}

/// Nightwolf's throw (recovery at rate 8).
pub fn nightwolf_throw(c: &mut Ctx) {
    if c.call(throw_begin, 0xFFAB_AF50) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_AF60, THROW_ANIM);
}

pub fn nightwolf_throw_1(c: &mut Ctx) {
    nap(c, 3, 0xFFAB_B020);
}

pub fn nightwolf_throw_2(c: &mut Ctx) {
    if c.call(throw_sound_4, 0xFFAB_B040) {
        return;
    }
    c.a[0] = c.movk(3);
    nightwolf_throw_play(c);
}

pub fn nightwolf_throw_play(c: &mut Ctx) {
    super::pstk_call(c, 0xFFAB_B050, ANIM_PLAY_C);
}

pub fn nightwolf_throw_3(c: &mut Ctx) {
    c.a[7] = c.movi(THROW_VICTIM_FLY);
    if c.call(opp_set_entry_a11, 0xFFAB_B110) {
        return;
    }
    nap(c, 0xA, 0xFFAB_B160);
}

pub fn nightwolf_throw_4(c: &mut Ctx) {
    c.a[0] = c.movk(8);
    super::pstk_call(c, 0xFFAB_B170, ANIM_PLAY);
}

pub fn nightwolf_throw_5(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAB_B200);
}

/// The thrown fighter: lands (damaged unless A10 is 0), bounces up
/// (30000h, -60000h, gravity 8000h, rate 4), then the shake and recovery.
pub fn throw_victim_fly(c: &mut Ctx) {
    c.a[10] = c.movi(0x20);
    throw_victim_fly_land(c);
}

pub fn throw_victim_fly_land(c: &mut Ctx) {
    if c.call(super::throw::throw_victim_land, 0xFFAB_D090) {
        return;
    }
    c.a[10] = c.mov(c.a[10]);
    if !c.z() && c.call(super::hit::damage_obj, 0xFFAB_D0E0) {
        return;
    }
    c.a[0] = c.movi(0x0003_0000);
    c.a[1] = c.movi(0xFFFA_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(4);
    super::pstk_call(c, 0xFFAB_D180, 0xFF9B_41E0);
}

pub fn throw_victim_flown(c: &mut Ctx) {
    super::react::react_shake_repeat(c);
}

/// Thrown flat (80000h, rate 6), damaged by the thrower's word FFAB6800h
/// table, then the shake and recovery.
pub fn throw_victim_fly_8(c: &mut Ctx) {
    c.a[0] = c.movi(0x0008_0000);
    c.a[1] = c.clr();
    c.a[2] = c.movi(0x6000);
    c.a[3] = c.movk(6);
    super::pstk_call(c, 0xFFAB_C7D0, 0xFF9B_41E0);
}

pub fn throw_victim_flown_8(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFAB_6800);
    if c.call(super::attack::opp_char_word, 0xFFAB_C8A0) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    if c.call(super::hit::damage_obj, 0xFFAB_C8E0) {
        return;
    }
    super::react::react_shake_repeat(c);
}

pub fn throw_victim_fly_9(c: &mut Ctx) {
    c.a[0] = c.movi(0x0009_0000);
    c.a[1] = c.clr();
    c.a[2] = c.movi(0x5000);
    c.a[3] = c.movk(6);
    super::pstk_call(c, 0xFFAB_C6E0, 0xFF9B_41E0);
}

pub fn throw_victim_flown_9(c: &mut Ctx) {
    throw_victim_flown_8(c);
}

pub fn throw(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFAB_64C0);
    super::obj::char_jump(c);
}

/// Sheeva's throw: grab, steps both bodies (3, 4, 4, A frames), plays,
/// hands the victim to sheeva_throw_victim, recovers.
pub fn sheeva_throw(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_EB90, 0xFFAB_A9D0) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_A9E0, 0xFFAB_EAE0);
}

pub fn sheeva_throw_b(c: &mut Ctx) {
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFAB_AAA0);
}

pub fn sheeva_throw_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_F630, 0xFFAB_AAC0)
        || super::call_ptr(c, 0xFF82_6B30, 0xFFAB_AAF0)
        || super::call_ptr(c, 0xFF9B_C5F0, 0xFFAB_AB20)
    {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFFAB_AB70);
}

pub fn sheeva_throw_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_C5F0, 0xFFAB_ABA0) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFFAB_ABF0);
}

pub fn sheeva_throw_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_C5F0, 0xFFAB_AC20) {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFAB_AC70);
}

pub fn sheeva_throw_f(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAB_AC80, 0xFF9B_C550);
}

pub fn sheeva_throw_g(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAB_CD00);
    if super::call_ptr(c, 0xFFAB_EA60, 0xFFAB_AD40) || super::call_ptr(c, 0xFF9B_A590, 0xFFAB_AD70) {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFAB_ADC0);
}

pub fn sheeva_throw_h(c: &mut Ctx) {
    c.a[0] = c.movk(6);
    super::jump_ptr(c, 0xFF9B_B540);
}

/// Thrown by Sheeva: lands, 23h damage (half), then flies (4, -A,
/// gravity 8000h) and the shared victim landing.
pub fn sheeva_throw_victim(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAB_D220, 0xFFAB_CD20) || super::call_ptr(c, 0xFFAE_EC70, 0xFFAB_CD50) {
        return;
    }
    c.a[10] = c.movi(0x23);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x370, 0);
    c.a[0] = c.add(c.a[0], c.a[10]);
    c.st_(a13 + 0x370, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_2B50, 0xFFAB_CDF0) || super::call_ptr(c, 0xFF9A_FF10, 0xFFAB_CE20) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFAB_CE70);
}

pub fn sheeva_throw_victim_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x4_0000);
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(4);
    super::pstk_call(c, 0xFFAB_CF10, 0xFF9B_41E0);
}

pub fn sheeva_throw_victim_c(c: &mut Ctx) {
    c.a[10] = c.clr();
    super::jump_ptr(c, 0xFFAB_D070);
}
