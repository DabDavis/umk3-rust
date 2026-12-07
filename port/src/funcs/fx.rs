//! Effects and small human-control branches.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFB1_2490, blood_drop_fall),
    f!(0xFFB1_2590, blood_drop_slept),
    f!(0xFF82_2ED0, human_angled_jump_chk),
    f!(0xFFB1_0E10, blood_hit),
    f!(0xFFB1_1040, blood_high_kick),
    f!(0xFFB1_12B0, blood_spray_drop),
    f!(0xFFB1_1560, blood_spray_done),
    f!(0xFFB1_1580, blood_high_punch),
    f!(0xFFB1_19F0, blood_high_punch_done),
    f!(0xFFB1_1E30, blood_drops),
    f!(0xFFB1_1E90, blood_drop_spawn),
    f!(0xFFB1_1F10, blood_drop_spawn_flip),
    f!(0xFFB1_20F0, blood_drop_proc),
    f!(0xFFB1_2160, blood_drop_proc_flip),
    f!(0xFFB1_22F0, blood_drop_init),
    f!(0xFFB1_26B0, blood_drop_create),
    f!(0xFFB1_26F0, blood_drop_create2),
    f!(0xFFB1_2DD0, blood_drop_landed),
    f!(0xFFB1_2EF0, blood_drop_splashed),
    f!(0xFFB1_2F70, blood_obj_done),
    f!(0xFFB1_2FE0, copy_pos_nudge),
    f!(0xFFB0_E430, blood_6A_drop),
    f!(0xFFB0_E700, blood_6A_dropped),
    f!(0xFFB0_E720, blood_6A_spurt),
    f!(0xFFB1_3070, blood_fall_call),
    f!(0xFFB1_30E0, blood_fell),
    f!(0xFFB1_31E0, blood_fell_played),
    f!(0xFFB1_2F20, blood_wait_12),
    f!(0xFFAA_2F00, jade_boomerang_trail),
    f!(0xFFB0_FCB0, blood_spray_drip),
    f!(0xFFB0_FD40, blood_spray_drip_go),
    f!(0xFFB0_F8D0, blood_41),
    f!(0xFFB0_FA30, blood_41_next),
    f!(0xFFB4_6480, jade_df_lk_fx),
    f!(0xFFB4_65C0, jade_df_lk_fx_next),
    f!(0xFFAA_3000, jade_boomerang_ghost),
    f!(0xFFAA_31E0, jade_boomerang_ghost_done),
    f!(0xFFB1_07C0, blood_fatality_drop),
    f!(0xFFB1_0830, blood_obj_anim),
    f!(0xFFB1_0910, blood_obj_anim_done),
    f!(0xFFB1_0520, blood_fatality),
    f!(0xFFB0_E290, blood_6A),
    f!(0xFFB0_E3F0, blood_6A_next),
];

use super::create::obj_create;
use super::obj::{anim_skip_segment, obj_delete, obj_nudge};
use super::objfx::{align_nudge, anim_play_b, getpc_push, obj_align_to, obj_flip_x_parts, obj_set_palette, set_xvel_forward};
use super::objlist::obj_insert_a8;
use super::process::{process_create, process_die, process_sleep};
use super::random::random;

const BLOOD_SPRAY_DROP: u32 = 0xFFB1_12B0;
const BLOOD_DROP_PROC: u32 = 0xFFB1_20F0;
const BLOOD_DROP_PROC_FLIP: u32 = 0xFFB1_2160;
/// Drop images.
const BLOOD_DROP_IMG: u32 = 0xFFD6_99A0;
const BLOOD_DROP_IMG2: u32 = 0xFFD6_CBE0;
/// Long by char: the drop's palette (FFDB4240: the image's own red).
const BLOOD_DROP_PALETTES: u32 = 0xFFB1_29A0;
const RED: u32 = 0xFFDB_4240;
/// Long by char: blood_high_punch's nudge (y:x).
const HIGH_PUNCH_NUDGE: u32 = 0xFFB1_1A10;
/// Word pairs (hi: script, lo: frames) by drop kind (A13+2D0h).
const DROP_SCRIPTS: u32 = 0xFFB1_35F0;
const RANDOM_SEED: u32 = 0x0105_B950;

/// The drop process's arguments (blood_drop_spawn's A0-A5).
const P_XRAND: u32 = 0x230;
const P_XBASE: u32 = 0x250;
const P_YRAND: u32 = 0x270;
const P_YBASE: u32 = 0x290;
const P_NUDGE: u32 = 0x2B0;
const P_KIND: u32 = 0x2D0;

/// The blood process for a hit (A8 = the one hit): `sprays`
/// blood_spray_drop processes and `drops` blood drops, then it dies.
fn blood_burst(c: &mut Ctx, sprays: u32, drops: u32, base: u32) {
    c.a[11] = c.mov(c.a[8]);
    c.a[6] = c.movk(sprays);
    loop {
        c.a[1] = c.movi(0x201);
        c.a[7] = c.movi(BLOOD_SPRAY_DROP);
        if c.call(process_create, base + 0xA0) {
            return;
        }
        c.a[6] = c.a[6].wrapping_sub(1);
        if c.a[6] == 0 {
            break;
        }
    }
    c.a[0] = c.movi(0x2_0000);
    c.a[1] = c.movi(0x3_0000);
    c.a[2] = c.movi(0x4_0000);
    c.a[3] = c.movi(0x3_0000);
    c.a[4] = c.movi(0x1_0001);
    c.a[5] = c.movi(0x6_0001);
    let mut ret = base + 0x1F0;
    for _ in 0..drops {
        if c.call(blood_drop_spawn, ret) {
            return;
        }
        ret += 0x20;
    }
    process_die(c);
}

pub fn blood_hit(c: &mut Ctx) {
    blood_burst(c, 2, 2, 0xFFB1_0E10);
}

pub fn blood_high_kick(c: &mut Ctx) {
    blood_burst(c, 4, 4, 0xFFB1_1040);
}

/// A process: one drop thrown up and forward from A11, animated, deleted.
pub fn blood_spray_drop(c: &mut Ctx) {
    if c.call(blood_drop_create2, 0xFFB1_12D0) {
        return;
    }
    c.a[0] = c.movi(0xFFF0_0000);
    if c.call(align_nudge, 0xFFB1_1320) || c.call(obj_insert_a8, 0xFFB1_1350) {
        return;
    }
    c.a[0] = c.movi(0x1_2000);
    if c.call(random, 0xFFB1_13B0) {
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x2_0000);
    if c.call(random, 0xFFB1_1440) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x3_0000);
    c.a[0] = c.neg(c.a[0]);
    if c.call(set_xvel_forward, 0xFFB1_14B0) {
        return;
    }
    c.a[9] = c.movi(0xFFB1_33B0);
    c.a[0] = c.movk(6);
    getpc_push(c, 0xFFB1_14F0);
    anim_play_b(c);
}

pub fn blood_spray_done(c: &mut Ctx) {
    blood_obj_done(c);
}

/// A process: (when random_seed is positive, one drop too) a splash
/// image at A11, nudged by its char, moving forward.
pub fn blood_high_punch(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[0] = c.ld(RANDOM_SEED, 1);
    if !c.flag(crate::ctx::ST_N) {
        c.a[0] = c.movi(0);
        c.a[1] = c.movi(0x3_0000);
        c.a[2] = c.movi(0x2_0000);
        c.a[3] = c.movi(0x2_0000);
        c.a[4] = c.movi(0x10_FFF0);
        c.a[5] = c.movi(0x4_0002);
        if c.call(blood_drop_spawn, 0xFFB1_1700) {
            return;
        }
    }
    if c.call(blood_drop_create, 0xFFB1_1720) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[11]);
    if c.call(obj_align_to, 0xFFB1_1770) || c.call(obj_flip_x_parts, 0xFFB1_17A0) {
        return;
    }
    let a11 = c.a[11];
    c.a[0] = c.ld(a11 + 0x1F0, 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], HIGH_PUNCH_NUDGE);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.zext(c.a[0], 0);
    c.a[1] = c.srl(c.a[1], 0x10);
    if c.call(obj_nudge, 0xFFB1_1870) {
        return;
    }
    c.a[0] = c.movi(0x8000);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x1_0000);
    if c.call(set_xvel_forward, 0xFFB1_1910) || c.call(obj_insert_a8, 0xFFB1_1940) {
        return;
    }
    c.a[9] = c.movi(0xFFB1_1D30);
    c.a[0] = c.movk(3);
    getpc_push(c, 0xFFB1_1980);
    anim_play_b(c);
}

pub fn blood_high_punch_done(c: &mut Ctx) {
    blood_obj_done(c);
}

/// A10 pairs of drops, one flipped, one not.
pub fn blood_drops(c: &mut Ctx) {
    loop {
        if c.call(blood_drop_spawn_flip, 0xFFB1_1E50) || c.call(blood_drop_spawn, 0xFFB1_1E70) {
            return;
        }
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] == 0 {
            return;
        }
    }
}

/// A blood drop process with A0-A5 as its arguments (A0-A5 kept).
pub fn blood_drop_spawn(c: &mut Ctx) {
    drop_spawn(c, BLOOD_DROP_PROC);
}

pub fn blood_drop_spawn_flip(c: &mut Ctx) {
    drop_spawn(c, BLOOD_DROP_PROC_FLIP);
}

fn drop_spawn(c: &mut Ctx, proc_: u32) {
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.mmtm_sp(&[0, 1]);
    c.a[7] = c.movi(proc_);
    c.a[1] = c.movi(0x201);
    if c.call(process_create, 0xFFB1_1FD0) {
        return;
    }
    c.a[6] = c.mov(c.a[0]);
    c.mmfm_sp(&[0, 1]);
    let a6 = c.a[6];
    for (i, off) in [P_XRAND, P_XBASE, P_YRAND, P_YBASE, P_NUDGE, P_KIND].into_iter().enumerate() {
        let v = c.a[i];
        c.st_(a6 + off, 1, v);
    }
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
}

/// The drop process: thrown back (or forward, flipped), falls to the
/// floor, splashes, waits (if A11) and is deleted.
pub fn blood_drop_proc(c: &mut Ctx) {
    if c.call(blood_drop_init, 0xFFB1_2110) {
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    if c.call(set_xvel_forward, 0xFFB1_2150) {
        return;
    }
    drop_fly(c);
}

pub fn blood_drop_proc_flip(c: &mut Ctx) {
    if c.call(blood_drop_init, 0xFFB1_2180) || c.call(set_xvel_forward, 0xFFB1_21B0) || c.call(obj_flip_x_parts, 0xFFB1_21E0) {
        return;
    }
    drop_fly(c);
}

fn drop_fly(c: &mut Ctx) {
    if c.call(obj_insert_a8, 0xFFB1_2210) {
        return;
    }
    let a13 = c.a[13];
    c.a[9] = c.ld(a13 + P_KIND, 1);
    c.a[0] = c.mov(c.a[9]);
    c.a[0] = c.srl(c.a[0], 0x10);
    c.a[9] = c.zext(c.a[9], 0);
    c.a[9] = c.sll(c.a[9], 5);
    c.a[9] = c.add(c.a[9], DROP_SCRIPTS);
    c.a[9] = c.ld(c.a[9], 1);
    c.a[10] = c.movi(0x4000);
    getpc_push(c, 0xFFB1_2D60);
    blood_drop_fall(c);
}

/// The drop (A8) at A11 nudged, y speed -(random(yrand) + ybase); A0 =
/// random(xrand) + xbase for the caller's x speed.
pub fn blood_drop_init(c: &mut Ctx) {
    if c.call(blood_drop_create, 0xFFB1_2310) {
        return;
    }
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + P_NUDGE, 1);
    if c.call(align_nudge, 0xFFB1_2350) {
        return;
    }
    c.a[0] = c.ld(a13 + P_YRAND, 1);
    if c.call(random, 0xFFB1_23A0) {
        return;
    }
    c.a[1] = c.ld(a13 + P_YBASE, 1);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.neg(c.a[0]);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.ld(a13 + P_XRAND, 1);
    if c.call(random, 0xFFB1_2450) {
        return;
    }
    c.a[1] = c.ld(a13 + P_XBASE, 1);
    c.a[0] = c.add(c.a[0], c.a[1]);
}

pub fn blood_drop_create(c: &mut Ctx) {
    c.a[5] = c.movi(BLOOD_DROP_IMG);
    drop_create(c);
}

pub fn blood_drop_create2(c: &mut Ctx) {
    c.a[5] = c.movi(BLOOD_DROP_IMG2);
    drop_create(c);
}

/// A drop object (A8, z 51h) in the bleeder's (A8's, kept in A3) blood
/// colour, facing as A11.
fn drop_create(c: &mut Ctx) {
    c.a[3] = c.mov(c.a[8]);
    if c.call(obj_create, 0xFFB1_2760) {
        return;
    }
    let a3 = c.a[3];
    c.a[0] = c.ld(a3 + 0x1F0, 0);
    c.cmp(c.a[0], 0x19);
    if !c.c() {
        c.a[0] = c.clr();
    }
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], BLOOD_DROP_PALETTES);
    c.a[0] = c.ld(c.a[0], 1);
    c.cmp(c.a[0], RED);
    if !c.z() && c.call(obj_set_palette, 0xFFB1_2880) {
        return;
    }
    c.a[0] = c.movi(0x51);
    let (a8, a11) = (c.a[8], c.a[11]);
    c.st_(a8 + 0xC0, 1, c.a[0]);
    c.a[4] = c.ld(a11 + 0xF0, 0);
    c.a[5] = c.ld(a8 + 0xF0, 0);
    c.a[4] = c.and(c.a[4], 0x10);
    c.a[5] = c.and(c.a[5], 0xFFFF_FFEF);
    c.a[5] = c.or(c.a[5], c.a[4]);
    c.st_(a8 + 0xF0, 0, c.a[5]);
}

/// Back from blood_drop_fall: the splash, played every 6 frames.
pub fn blood_drop_landed(c: &mut Ctx) {
    c.a[0] = c.movi(0x4E);
    let a8 = c.a[8];
    c.st_(a8 + 0xC0, 1, c.a[0]);
    c.a[9] = c.movi(0xFFB1_34D0);
    if c.call(anim_skip_segment, 0xFFB1_2E70) {
        return;
    }
    c.a[0] = c.movk(6);
    getpc_push(c, 0xFFB1_2E80);
    anim_play_b(c);
}

/// Splash done: with A11, 12 frames more on screen; then deleted.
pub fn blood_drop_splashed(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[11]);
    if c.z() {
        return process_die(c);
    }
    c.a[0] = c.movi(0xC);
    c.call(process_sleep, 0xFFB1_2F70);
}

/// Delete A8; the process dies.
pub fn blood_obj_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_delete, 0xFFB1_2FB0) {
        return;
    }
    process_die(c);
}

/// A8 at A11's position, nudged by A0/A1.
pub fn copy_pos_nudge(c: &mut Ctx) {
    let (a8, a11) = (c.a[8], c.a[11]);
    c.mvm(a11 + 0x90, a8 + 0x90, 0);
    c.mvm(a11 + 0xB0, a8 + 0xB0, 0);
    obj_nudge(c);
}

/// A process-stack call: A8 (a blood drop) falls, A10 added to its y
/// speed each frame, until it is moving down and past floor_y - 1Dh;
/// then it stops.
pub fn blood_drop_fall(c: &mut Ctx) {
    if c.call(super::anim::anim_set_rate, 0xFFB1_24C0) {
        return;
    }
    frame(c);
}

fn frame(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x60, 1);
    c.a[0] = c.add(c.a[0], c.a[10]);
    c.st_(a8 + 0x60, 1, c.a[0]);
    if c.call(super::anim::anim_tick, 0xFFB1_2540) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFB1_2590);
}

pub fn blood_drop_slept(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x60, 1);
    if c.cc(Cc::Mi) {
        return frame(c);
    }
    c.a[0] = c.ld(a8 + 0xB0, 0);
    c.a[1] = c.ld(0x0105_F460, 0);
    c.a[1] = c.sub(c.a[1], 0x1D);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Lt) {
        return frame(c);
    }
    if c.call(super::obj::obj_stop, 0xFFB1_2680) {
        return;
    }
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFFB1_26B0;
    c.jump = Some(r);
}

/// Stick up-right (9) or up-left (5) held: drop the return address and
/// go to the angled jump (FF8220C0 forward, FF822A10 back; ROM).
pub fn human_angled_jump_chk(c: &mut Ctx) {
    super::input::stick_held(c);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.and(c.a[0], 9);
    c.cmp(c.a[0], 9);
    if c.z() {
        c.a[0] = c.pop();
        c.jump = Some(0xFF82_20C0);
        return;
    }
    c.a[1] = c.and(c.a[1], 5);
    c.cmp(c.a[1], 5);
    if c.z() {
        c.a[0] = c.pop();
        c.jump = Some(0xFF82_2A10);
    }
}

/// A drop from A8: up or down at random, forward 10000h-30000h, falling
/// (animation FFB133B0 at rate 6).
#[allow(non_snake_case)]
pub fn blood_6A_drop(c: &mut Ctx) {
    use super::random::{random, random_signed};
    c.a[11] = c.mov(c.a[8]);
    if c.call(blood_drop_create2, 0xFFB0_E460) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x20);
    if c.call(copy_pos_nudge, 0xFFB0_E4B0) {
        return;
    }
    c.a[0] = c.movi(0x0001_0000);
    if c.call(random_signed, 0xFFB0_E510) {
        return;
    }
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x0002_0000);
    if c.call(random, 0xFFB0_E590) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x0001_0000);
    if c.call(set_xvel_forward, 0xFFB0_E5F0) || c.call(obj_flip_x_parts, 0xFFB0_E620) || c.call(obj_insert_a8, 0xFFB0_E650) {
        return;
    }
    c.a[9] = c.movi(0xFFB1_33B0);
    c.a[0] = c.movk(6);
    super::pstk_call(c, 0xFFB0_E690, 0xFF9B_BDE0);
}

#[allow(non_snake_case)]
pub fn blood_6A_dropped(c: &mut Ctx) {
    blood_obj_done(c);
}

/// A spurt from A8: forward 20000h-80000h, up 30000h-70000h, then the
/// fall (blood_drop_fall), splash animation and 12 frames.
#[allow(non_snake_case)]
pub fn blood_6A_spurt(c: &mut Ctx) {
    use super::random::random;
    c.a[11] = c.mov(c.a[8]);
    if c.call(blood_drop_create2, 0xFFB0_E750) {
        return;
    }
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x50);
    if c.call(copy_pos_nudge, 0xFFB0_E7A0) {
        return;
    }
    c.a[0] = c.movi(0x0006_0000);
    if c.call(random, 0xFFB0_E800) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x0002_0000);
    if c.call(set_xvel_forward, 0xFFB0_E860) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    if c.call(random, 0xFFB0_E8C0) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x0003_0000);
    c.a[0] = c.neg(c.a[0]);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    if c.call(obj_flip_x_parts, 0xFFB0_E950) || c.call(obj_insert_a8, 0xFFB0_E980) {
        return;
    }
    c.a[0] = c.movk(8);
    c.a[9] = c.movi(0xFFB1_34D0);
    c.a[10] = c.movi(0x6000);
    blood_fall_call(c);
}

pub fn blood_fall_call(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB1_3070, 0xFFB1_2490);
}

pub fn blood_fell(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFB1_34D0);
    if c.call(anim_skip_segment, 0xFFB1_3140) || c.call(super::sound::sound_pick_3c, 0xFFB1_3160) {
        return;
    }
    c.a[0] = c.movk(6);
    super::pstk_call(c, 0xFFB1_3170, 0xFF9B_BDE0);
}

pub fn blood_fell_played(c: &mut Ctx) {
    blood_wait_12(c);
}

pub fn blood_wait_12(c: &mut Ctx) {
    c.a[0] = c.movi(0xC);
    c.call(process_sleep, 0xFFB1_2F70);
}

/// Every other call, a ghost image process (11Eh) behind the boomerang.
pub fn jade_boomerang_trail(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        c.a[1] = c.movi(0x11E);
        c.a[7] = c.movi(0xFFAA_3000);
        if c.call(process_create, 0xFFAA_2FC0) {
            return;
        }
        c.a[0] = c.movk(2);
    }
    c.st_(c.a[13] + 0x250, 0, c.a[0]);
}

/// A drip from A8 (nudged 10h, 38h), as blood_6A_drop.
pub fn blood_spray_drip(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    if c.call(blood_drop_create2, 0xFFB0_FCE0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x38);
    if c.call(copy_pos_nudge, 0xFFB0_FD40) {
        return;
    }
    blood_spray_drip_go(c);
}

pub fn blood_spray_drip_go(c: &mut Ctx) {
    use super::random::{random, random_signed};
    c.a[0] = c.movi(0x0001_0000);
    if c.call(random_signed, 0xFFB0_FDA0) {
        return;
    }
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x0002_0000);
    if c.call(random, 0xFFB0_FE20) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x0001_0000);
    if c.call(set_xvel_forward, 0xFFB0_FE80) || c.call(obj_flip_x_parts, 0xFFB0_FEB0) || c.call(obj_insert_a8, 0xFFB0_FEE0) {
        return;
    }
    c.a[9] = c.movi(0xFFB1_33B0);
    c.a[0] = c.movk(6);
    super::pstk_call(c, 0xFFB0_FF20, 0xFF9B_BDE0);
}

/// 12 frames of blood: a drop and a spurt process each frame.
pub fn blood_41(c: &mut Ctx) {
    c.a[11] = c.movk(0xC);
    blood_41_frame(c);
}

fn blood_41_frame(c: &mut Ctx) {
    for (to, ret) in [(0xFFB0_FC10, 0xFFB0_F960), (0xFFB0_FFB0, 0xFFB0_F9E0)] {
        c.a[1] = c.movi(0x201);
        c.a[7] = c.movi(to);
        if c.call(process_create, ret) {
            return;
        }
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB0_FA30);
}

pub fn blood_41_next(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return blood_41_frame(c);
    }
    process_die(c);
}

/// Jade's flash kick: 6 waves of 8 puffs (id 18h), 4 frames apart.
pub fn jade_df_lk_fx(c: &mut Ctx) {
    c.a[0] = c.movi(0x18);
    c.st_(c.a[13] + 0x20, 0, c.a[0]);
    c.a[10] = c.movk(6);
    jade_df_lk_wave(c);
}

fn jade_df_lk_wave(c: &mut Ctx) {
    c.a[5] = c.movk(8);
    loop {
        c.a[1] = c.movi(0x19);
        c.a[7] = c.movi(0xFFB4_6600);
        if c.call(process_create, 0xFFB4_6560) {
            return;
        }
        c.a[5] = c.a[5].wrapping_sub(1);
        if c.a[5] == 0 {
            break;
        }
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFB4_65C0);
}

pub fn jade_df_lk_fx_next(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return jade_df_lk_wave(c);
    }
    process_die(c);
}

/// A fading copy of the boomerang A8 (character 10h, alternate
/// animation 4 at rate 3), deleted when played.
pub fn jade_boomerang_ghost(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[0] = c.movk(0x10);
    c.st_(c.a[8] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movk(4);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_3070) || c.call(anim_skip_segment, 0xFFAA_30A0) {
        return;
    }
    let a = c.a[9];
    c.a[5] = c.ld(a, 1);
    c.a[9] = a.wrapping_add(c.fsize(1));
    if c.call(obj_create, 0xFFAA_30E0) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_align_to, 0xFFAA_3130) || c.call(obj_insert_a8, 0xFFAA_3160) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_3170, 0xFF9B_BDE0);
}

pub fn jade_boomerang_ghost_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_delete, 0xFFAA_3220) {
        return;
    }
    process_die(c);
}

/// A blood drop nudged 18h, animated at rate 3 (FFB131F0h).
pub fn blood_fatality_drop(c: &mut Ctx) {
    if c.call(blood_drop_create, 0xFFB1_07E0) {
        return;
    }
    c.a[0] = c.movi(0x0018_0000);
    if c.call(super::objfx::align_nudge, 0xFFB1_0830) {
        return;
    }
    blood_obj_anim(c);
}

pub fn blood_obj_anim(c: &mut Ctx) {
    if c.call(obj_insert_a8, 0xFFB1_0860) {
        return;
    }
    c.a[9] = c.movi(0xFFB1_31F0);
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFB1_08A0, 0xFF9B_BDE0);
}

pub fn blood_obj_anim_done(c: &mut Ctx) {
    blood_obj_done(c);
}

/// Fatality blood: drops, a dripping process, and an animated drop.
pub fn blood_fatality(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    c.a[0] = c.movi(0x0002_0000);
    c.a[1] = c.movi(0x0001_0000);
    c.a[2] = c.movi(0x0005_0000);
    c.a[3] = c.movi(0x0003_0000);
    c.a[4] = c.movi(0x0001_0001);
    c.a[5] = c.movi(0x0004_0000);
    c.a[10] = c.movk(3);
    if c.call(blood_drops, 0xFFB1_0690) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB1_07C0);
    if c.call(process_create, 0xFFB1_0710) || c.call(blood_drop_create, 0xFFB1_0730) {
        return;
    }
    c.a[0] = c.movi(0x0018_0005);
    if c.call(align_nudge, 0xFFB1_0780) || c.call(obj_flip_x_parts, 0xFFB1_07B0) {
        return;
    }
    blood_obj_anim(c);
}

/// Seven frames of blood drops and spurts.
#[allow(non_snake_case)]
pub fn blood_6A(c: &mut Ctx) {
    c.a[11] = c.movk(7);
    blood_6A_frame(c);
}

#[allow(non_snake_case)]
fn blood_6A_frame(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB0_E430);
    if c.call(process_create, 0xFFB0_E320) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB0_E720);
    if c.call(process_create, 0xFFB0_E3A0) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB0_E3F0);
}

#[allow(non_snake_case)]
pub fn blood_6A_next(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return blood_6A_frame(c);
    }
    process_die(c);
}
