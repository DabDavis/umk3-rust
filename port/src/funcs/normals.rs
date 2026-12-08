//! The fighters' normal attacks as the move dispatch (FFABF830) runs
//! them: set the attack up, do_attack (a process-stack call), then a
//! recovery wait and the next action.

use super::attack::do_attack;
use super::human::{anim_play_action0, anim_play_action_combo};
use super::misc::move_begin;
use super::process::process_sleep;
use super::pstk_call;
use super::sound::{attack_sound, sound_group_pick};
use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFAC_3FE0, move_lk),
    f!(0xFFAC_4230, move_hk),
    f!(0xFFAC_4180, move_kick_done),
    f!(0xFFAC_41E0, move_kick_end),
    f!(0xFFAC_32E0, move_sweep),
    f!(0xFFAC_3450, move_sweep_done),
    f!(0xFFAC_34C0, move_sweep_slept),
    f!(0xFFAC_2EA0, move_roundhouse),
    f!(0xFFAC_30B0, move_roundhouse_done),
    f!(0xFFAC_3110, move_roundhouse_end),
    f!(0xFFAC_3510, move_crouch_lp),
    f!(0xFFAC_36A0, move_crouch_lp_done),
    f!(0xFFAC_36D0, move_crouch_hk),
    f!(0xFFAC_3850, move_crouch_lk),
    f!(0xFFAC_39A0, move_uppercut),
    f!(0xFFAC_3A80, move_uppercut_2),
    f!(0xFFAC_3B00, move_uppercut_3),
    f!(0xFFAC_3BF0, move_uppercut_done),
    f!(0xFFAC_3D20, move_uppercut_wait),
    f!(0xFFAC_3DB0, move_uppercut_tick),
    f!(0xFFAC_3F80, move_uppercut_end),
    f!(0xFFAF_0850, block_sweep),
    f!(0xFFAF_0920, block_rock),
    f!(0xFFAF_09B0, block_react_end),
    f!(0xFFAF_0B20, hit_anim_low_pick),
    f!(0xFFAF_0CD0, hit_anim_low_test),
    f!(0xFF9B_8FC0, opp_height),
    f!(0xFFAC_A170, block_begin),
    f!(0xFF82_05A0, crouch_block_begin),
    f!(0xFFAE_FEB0, block_kombo_a),
    f!(0xFFAE_FD70, block_kombo_b),
    f!(0xFFAE_FB20, block_kick),
    f!(0xFFAE_FB90, block_jump_attack),
    f!(0xFFAE_FBC0, block_react_04),
    f!(0xFFAE_FBD0, block_react_pushed),
    f!(0xFFAF_02F0, block_low_punch),
];

const DO_ATTACK: u32 = 0xFFAF_EFE0;
const DO_ATTACK_BEHIND: u32 = 0xFFAF_EEC0;

fn set_attack(c: &mut Ctx, r: usize) {
    c.st_(c.a[13].wrapping_add(0x350), 0, c.a[r]);
}

/// Low kick: attack 1, animation 12h, action 104h.
pub fn move_lk(c: &mut Ctx) {
    if c.call(move_begin, 0xFFAC_4000)
        || c.call(super::misc::swing_sound_big, 0xFFAC_4030)
    {
        return;
    }
    c.a[0] = c.clr();
    if c.call(sound_group_pick, 0xFFAC_4070) {
        return;
    }
    c.a[9] = c.movi(0x12);
    c.a[0] = c.movk(1);
    set_attack(c, 0);
    c.a[0] = c.movk(1);
    c.a[11] = c.movk(1);
    c.a[1] = c.movi(0x104);
    kick(c);
}

/// High kick: attack 0, animation 11h, action 103h.
pub fn move_hk(c: &mut Ctx) {
    if c.call(move_begin, 0xFFAC_4250) {
        return;
    }
    c.a[0] = c.clr();
    set_attack(c, 0);
    if c.call(super::misc::swing_sound_big, 0xFFAC_42B0) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(sound_group_pick, 0xFFAC_42F0) {
        return;
    }
    c.a[0] = c.movk(1);
    c.a[11] = c.clr();
    c.a[1] = c.movi(0x103);
    c.a[9] = c.movi(0x11);
    kick(c);
}

fn kick(c: &mut Ctx) {
    c.a[10] = c.movk(6);
    pstk_call(c, 0xFFAC_4110, DO_ATTACK);
}

/// Back from do_attack: C = it hit, then wait 0Ch.
pub fn move_kick_done(c: &mut Ctx) {
    if c.c() {
        c.a[0] = c.movi(0xC);
        c.call(process_sleep, 0xFFAC_41E0);
        return;
    }
    move_kick_end(c);
}

pub fn move_kick_end(c: &mut Ctx) {
    c.a[1] = c.movi(0x60B);
    c.a[0] = c.movk(3);
    anim_play_action_combo(c);
}

/// Sweep: attack 4, animation 14h, action 10Dh, hitting behind too.
pub fn move_sweep(c: &mut Ctx) {
    if c.call(move_begin, 0xFFAC_3300) {
        return;
    }
    c.a[0] = c.movk(4);
    set_attack(c, 0);
    c.a[0] = c.ld(c.a[13].wrapping_add(0x140), 1);
    c.a[0] = c.ld(c.a[0].wrapping_add(0x1F0), 0);
    c.a[0] = c.movk(3);
    c.a[1] = c.movi(0x10D);
    c.a[9] = c.movi(0x14);
    c.a[10] = c.movk(1);
    c.a[11] = c.movk(4);
    pstk_call(c, 0xFFAC_33E0, DO_ATTACK_BEHIND);
}

pub fn move_sweep_done(c: &mut Ctx) {
    c.a[0] = c.movk(5);
    if c.c() {
        c.a[0] = c.movi(6);
        c.call(process_sleep, 0xFFAC_34C0);
        return;
    }
    sweep_end(c);
}

pub fn move_sweep_slept(c: &mut Ctx) {
    c.a[0] = c.movk(6);
    sweep_end(c);
}

fn sweep_end(c: &mut Ctx) {
    c.a[1] = c.movi(0x600);
    anim_play_action_combo(c);
}

/// Roundhouse: attack 0Dh, animation 15h, action 105h; the character's
/// word from FFAC3150.
pub fn move_roundhouse(c: &mut Ctx) {
    if c.call(move_begin, 0xFFAC_2EC0) {
        return;
    }
    c.a[0] = c.movi(2);
    if c.call(super::sound::sound_call, 0xFFAC_2F10) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(sound_group_pick, 0xFFAC_2F50) {
        return;
    }
    c.a[0] = c.movi(0xFFAC_3150);
    if c.call(super::input::char_word, 0xFFAC_2FB0) {
        return;
    }
    c.a[1] = c.movi(0x105);
    c.a[9] = c.movi(0x15);
    c.a[10] = c.movk(3);
    c.a[11] = c.movi(0xD);
    set_attack(c, 11);
    pstk_call(c, 0xFFAC_3040, DO_ATTACK);
}

pub fn move_roundhouse_done(c: &mut Ctx) {
    if c.c() {
        c.a[0] = c.movi(0xA);
        c.call(process_sleep, 0xFFAC_3110);
        return;
    }
    move_roundhouse_end(c);
}

pub fn move_roundhouse_end(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    anim_play_action0(c);
}

/// The crouching attacks: sound, then do_attack (A0 = recovery, A1 =
/// action, A9 = animation, A10, A11 = attack).
fn crouch(c: &mut Ctx, at: u32, a0: u32, a1: u32, a9: u32, a10: u32, a11: u32) -> bool {
    c.a[0] = c.clr();
    if c.call(sound_group_pick, at + 0x40)
        || c.call(attack_sound, at + 0x70)
        || c.call(move_begin, at + 0x90)
    {
        return false;
    }
    c.a[0] = c.movk(a0);
    c.a[1] = c.movi(a1);
    c.a[9] = c.movk(a9);
    c.a[10] = c.movk(a10);
    c.a[11] = c.movi(a11);
    set_attack(c, 11);
    true
}

pub fn move_crouch_lp(c: &mut Ctx) {
    if crouch(c, 0xFFAC_3510, 3, 0x108, 8, 1, 5) {
        pstk_call(c, 0xFFAC_3630, DO_ATTACK);
    }
}

pub fn move_crouch_lp_done(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    anim_play_action0(c);
}

pub fn move_crouch_hk(c: &mut Ctx) {
    if crouch(c, 0xFFAC_36D0, 3, 0x106, 9, 5, 6) {
        do_attack(c);
    }
}

pub fn move_crouch_lk(c: &mut Ctx) {
    if crouch(c, 0xFFAC_3850, 2, 0x107, 0xA, 2, 7) {
        do_attack(c);
    }
}

const KODE_FAST_UPPERCUT: u32 = 0x0106_2BE0;
const ROUND_END: u32 = 0x0106_22A0;

/// Uppercut: two wind-up frames (animation 0Bh), then the hit (attack 8,
/// action 10Eh). Recovery 0Ah ticks, or with do_attack's C 12h (20h
/// when B2 = 0, 4 with the fast-uppercut kode); then held while the
/// opponent is over 50h up (not with the kode).
pub fn move_uppercut(c: &mut Ctx) {
    if c.call(move_begin, 0xFFAC_39C0) || c.call(super::misc::swing_sound_big, 0xFFAC_39F0) {
        return;
    }
    c.a[9] = c.movk(0xB);
    if c.call(super::anim::char_anim_step, 0xFFAC_3A30) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAC_3A80);
}

pub fn move_uppercut_2(c: &mut Ctx) {
    if c.call(super::anim::anim_step, 0xFFAC_3AB0) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAC_3B00);
}

pub fn move_uppercut_3(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.a[1] = c.movi(0x10E);
    c.a[10] = c.movk(1);
    c.a[11] = c.movi(8);
    set_attack(c, 11);
    pstk_call(c, 0xFFAC_3B80, 0xFFAF_EE60);
}

pub fn move_uppercut_done(c: &mut Ctx) {
    c.a[0] = c.movi(0x603);
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[0]);
    c.a[0] = c.movk(0xA);
    if c.c() {
        c.a[0] = c.movk(0x12);
        c.b[2] = c.mov(c.b[2]);
        if c.z() {
            c.a[0] = c.movi(0x20);
            c.a[1] = c.ld(KODE_FAST_UPPERCUT, 0);
            if !c.z() {
                c.a[0] = c.movk(4);
            }
        }
    }
    c.call(process_sleep, 0xFFAC_3D20);
}

pub fn move_uppercut_wait(c: &mut Ctx) {
    c.a[0] = c.ld(ROUND_END, 0);
    if !c.z() {
        return uppercut_end(c);
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAC_3DB0);
}

pub fn move_uppercut_tick(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFFAC_3DE0) {
        return;
    }
    c.cmp(c.a[1], 0x610);
    if !c.z() {
        c.cmp(c.a[1], 0x203);
        if !c.z() {
            c.a[1] = c.ld(KODE_FAST_UPPERCUT, 0);
            if c.z() {
                if c.call(opp_height, 0xFFAC_3EB0) {
                    return;
                }
                c.cmp(c.a[0], 0x50);
                if c.cc(crate::ctx::Cc::Hi) {
                    c.a[0] = c.movi(1);
                    c.call(process_sleep, 0xFFAC_3DB0);
                    return;
                }
            }
        }
    }
    uppercut_end(c);
}

fn uppercut_end(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    c.a[1] = c.movi(0x603);
    pstk_call(c, 0xFFAC_3F10, 0xFF9B_B520);
}

pub fn move_uppercut_end(c: &mut Ctx) {
    if c.call(super::combo::combo_end, 0xFFAC_3FB0) {
        return;
    }
    super::pstk_ret(c, 0xFFAC_3FD0);
}

/// A13 height above the ground of the opponent (A0).
pub fn opp_height(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13.wrapping_add(0x140), 1);
    c.a[13] = c.ld(a13.wrapping_add(0x170), 1);
    if c.call(super::obj::height_above_ground, 0xFF9B_9040) {
        return;
    }
    super::misc::pop_a8_a13(c);
}

/// Blocking a sweep: rock in the low block animation.
pub fn block_sweep(c: &mut Ctx) {
    if c.call(super::sound::sound_pick_1f0f, 0xFFAF_0880) {
        return;
    }
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.movi(0xFFAE_B1F0);
    if c.call(super::react::block_react_begin, 0xFFAF_08F0) {
        return;
    }
    c.a[11] = c.movk(2);
    c.a[10] = c.movk(2);
    block_rock(c);
}

/// Rock in the block animation hit_anim_low_pick chose (anim_rock).
pub fn block_rock(c: &mut Ctx) {
    if c.call(hit_anim_low_pick, 0xFFAF_0940) {
        return;
    }
    pstk_call(c, 0xFFAF_0940, 0xFFAF_0D30);
}

/// Block over: counts cleared, combo ended, back to the CPU's block or
/// the crouch/stand block.
pub fn block_react_end(c: &mut Ctx) {
    c.a[0] = c.clr();
    let a13 = c.a[13];
    c.stb(a13.wrapping_add(0x390), c.a[0]);
    c.stb(a13.wrapping_add(0x388), c.a[0]);
    if c.call(super::combo::combo_end, 0xFFAF_0A30) || c.call(super::obj::proc_flag0, 0xFFAF_0A60) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFFB2_7590);
    }
    if c.call(super::cpu::fighter_low, 0xFFAF_0AC0) {
        return;
    }
    let to = if c.c() { 0xFF82_08B0 } else { 0xFF82_3980 };
    super::jump_ptr(c, to);
}

/// A9 = block animation 0Ch, or A5 (6) when low (or character 0Bh on
/// one of three frames).
pub fn hit_anim_low_pick(c: &mut Ctx) {
    c.a[9] = c.movi(0xC);
    c.a[5] = c.movi(6);
    let a8 = c.a[8];
    c.a[0] = c.ld(a8.wrapping_add(0x1F0), 0);
    c.cmp(c.a[0], 0xB);
    if c.z() {
        c.a[0] = c.ld(a8.wrapping_add(0x1D0), 1);
        for f in [0xFF8D_B750, 0xFF8D_B790, 0xFF8D_B7D0] {
            c.cmp(c.a[0], f);
            if c.z() {
                c.a[9] = c.mov(c.a[5]);
                return;
            }
        }
    }
    c.call(hit_anim_low_test, 0xFFAF_0BD0);
}

pub fn hit_anim_low_test(c: &mut Ctx) {
    if c.call(super::cpu::fighter_low, 0xFFAF_0D00) {
        return;
    }
    if c.c() {
        c.a[9] = c.mov(c.a[5]);
    }
}

/// Stop and play the block animation (0Ch) to its hold (action 700h).
pub fn block_begin(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFFAC_A1A0) {
        return;
    }
    c.a[9] = c.movk(0xC);
    if c.call(super::obj::char_anim, 0xFFAC_A1E0) {
        return;
    }
    c.a[0] = c.movk(3);
    c.a[1] = c.movi(0x700);
    super::play::anim_play_action(c);
}

/// Stop, face the opponent, crouch block animation (6) to its hold
/// (action 701h).
pub fn crouch_block_begin(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFF82_05C0) || c.call(super::obj::face_opponent, 0xFF82_05F0) {
        return;
    }
    c.a[9] = c.movk(6);
    if c.call(super::obj::char_anim, 0xFF82_0630) {
        return;
    }
    c.a[0] = c.movk(3);
    c.a[1] = c.movi(0x701);
    super::play::anim_play_action(c);
}

/// A kombo hit blocked: shaken, pushed back 50000h, rocked (4, 3).
pub fn block_kombo_a(c: &mut Ctx) {
    c.a[11] = c.movi(0x0004_0004);
    if c.call(super::attack::shake_screen, 0xFFAE_FF10) {
        return;
    }
    c.a[7] = c.movi(0xFFAE_B280);
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    if c.call(super::react::block_react_begin, 0xFFAE_FF80) || c.call(super::sound::pick_random_inline2b, 0xFFAE_FFB0) {
        return;
    }
    c.a[0] = c.movi(0x0005_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAF_0010) {
        return;
    }
    c.a[10] = c.movk(4);
    c.a[11] = c.movk(3);
    block_rock(c);
}

/// A kick blocked: a sound, the knock reaction routine, pushed back.
pub fn block_kick(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFAE_FB50) {
        return;
    }
    c.a[7] = c.movi(0xFFAE_B280);
    block_react_pushed(c);
}

pub fn block_jump_attack(c: &mut Ctx) {
    if c.call(super::sound::pick_random_inline2b, 0xFFAE_FBC0) {
        return;
    }
    block_react_04(c);
}

pub fn block_react_04(c: &mut Ctx) {
    c.a[7] = c.clr();
    block_react_pushed(c);
}

/// Block reaction A7: shaken 4,4, pushed back 20000h, rocked (3, 2).
pub fn block_react_pushed(c: &mut Ctx) {
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    if c.call(super::react::block_react_begin, 0xFFAE_FC10) {
        return;
    }
    c.a[11] = c.movi(0x0004_0004);
    if c.call(super::attack::shake_screen, 0xFFAE_FC70) {
        return;
    }
    c.a[0] = c.movi(0x0002_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_FCD0) {
        return;
    }
    c.a[11] = c.movk(2);
    c.a[10] = c.movk(3);
    block_rock(c);
}

/// A kombo hit blocked (no shake): pushed back 40000h, rocked (3, 2).
pub fn block_kombo_b(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAE_B280);
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    if c.call(super::react::block_react_begin, 0xFFAE_FDE0) || c.call(super::sound::pick_random_inline2b, 0xFFAE_FE10) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    if c.call(super::obj::set_xvel_back, 0xFFAE_FE70) {
        return;
    }
    c.a[11] = c.movk(2);
    c.a[10] = c.movk(3);
    block_rock(c);
}

/// A low punch blocked: sound, the reaction (block_pushback_3), pushed
/// back (50000h crouching, else 30000h), rock 3 frames.
pub fn block_low_punch(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB5_7F60, 0xFFAF_0320) {
        return;
    }
    c.a[5] = c.clr();
    c.a[6] = c.clr();
    c.a[7] = c.movi(0xFFAF_05D0);
    if super::call_ptr(c, 0xFFAE_B960, 0xFFAF_0390) {
        return;
    }
    c.a[14] = c.movi(0x50000);
    if super::call_ptr(c, 0xFF9B_1910, 0xFFAF_03F0) {
        return;
    }
    if !c.c() {
        c.a[14] = c.movi(0x30000);
    }
    c.a[0] = c.mov(c.a[14]);
    if super::call_ptr(c, 0xFF9B_4700, 0xFFAF_0470) {
        return;
    }
    c.a[11] = c.movk(2);
    c.a[10] = c.movk(3);
    super::jump_ptr(c, 0xFFAF_0920);
}
