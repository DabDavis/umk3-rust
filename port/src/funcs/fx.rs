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
    f!(0xFFB0_FA70, blood_spray),
    f!(0xFFB0_FBD0, blood_spray_slept),
    f!(0xFFB1_0110, blood_spray_spurt),
    f!(0xFFB1_0260, blood_spurt_up),
    f!(0xFFB4_8060, reaction_fx_proc),
    f!(0xFFB4_8260, reaction_fx_slept),
    f!(0xFFB4_FBC0, piece_fall),
    f!(0xFFB4_FC10, piece_fall_slept),
    f!(0xFFB5_1040, obj_move_set),
    f!(0xFFB5_12A0, obj_move_set_fell),
    f!(0xFFB4_FA20, piece_fall_land),
    f!(0xFFB4_FB20, piece_fall_landed),
    f!(0xFFB5_0AC0, piece_land_hop),
    f!(0xFFB5_0BD0, piece_land_hop_done),
    f!(0xFFB5_0510, piece_land_stop),
    f!(0xFFB5_05E0, piece_land_stop_hopped),
    f!(0xFFB5_06C0, piece_land_gone),
    f!(0xFFB5_0120, piece_land_bounce),
    f!(0xFFB5_01F0, piece_land_bounce_hopped),
    f!(0xFFB5_0250, piece_land_bit),
    f!(0xFFB5_0320, piece_land_bit_hopped),
    f!(0xFFB5_0330, piece_land_bits),
    f!(0xFFB5_0730, piece_land_bounce2),
    f!(0xFFB5_0800, piece_land_bounce2_hopped),
    f!(0xFFB5_08D0, piece_land_settle),
    f!(0xFFB5_09E0, piece_land_settled),
    f!(0xFFB5_0A50, random_pick5_keep),
    f!(0xFFB4_FF90, piece_land_drop),
    f!(0xFFB5_00B0, piece_land_dropped),
    f!(0xFFB4_F610, pieces_spawn),
    f!(0xFFB4_F410, pieces_spray),
    f!(0xFFB4_00C0, uppercut_level_fx),
    f!(0xFFB4_0350, uppercut_piece),
    f!(0xFFB4_0540, uppercut_piece_fall),
    f!(0xFFB4_05C0, uppercut_piece_fall_slept),
    f!(0xFFB4_07B0, uppercut_piece_fell),
    f!(0xFFB3_D100, debris_spray),
    f!(0xFFB3_D1A0, debris_piece),
    f!(0xFFB3_D5B0, debris_piece_fell),
    f!(0xFFB3_D660, debris_piece_done),
    f!(0xFFB0_FFB0, blood_41_spurt),
    f!(0xFFB0_FC10, blood_41_drop),
    f!(0xFFB4_BCD0, morph_smoke_puff),
    f!(0xFFB4_C030, morph_smoke_puff_done),
    f!(0xFFB4_EF70, level_change_burst),
    f!(0xFFB4_F130, level_change_burst_done),
    f!(0xFFB4_FD10, level_change_jolt),
    f!(0xFFB4_FE60, level_change_jolt_slept),
    f!(0xFFB5_2500, shadow_trail_timer),
    f!(0xFFB5_2550, shadow_trail_timer_done),
    f!(0xFFB4_D890, robot_sparks_check),
    f!(0xFFB4_CEC0, robot_sparks),
    f!(0xFFB4_CFF0, robot_sparks_loop),
    f!(0xFFB4_D120, robot_sparks_slept),
    f!(0xFFB4_D7D0, robot_sparks_end),
    f!(0xFFB4_D160, robot_spark_proc),
    f!(0xFFB4_D1D0, robot_spark_slept),
    f!(0xFFB4_D360, robot_spark_again),
    f!(0xFFB4_D560, robot_spark_played),
    f!(0xFFB4_D630, robot_spark_waited),
    f!(0xFFB4_CCC0, bomb_blast_spark),
    f!(0xFFB4_CB30, cyrax_bomb_blast),
    f!(0xFFB4_CA60, cyrax_bomb_blast_2),
    f!(0xFFB4_CC20, cyrax_bomb_blast_play),
    f!(0xFFB4_CC90, cyrax_bomb_blast_done),
    f!(0xFFB4_4C10, misc_image_62),
    f!(0xFFB4_4E40, misc_image_62_done),
    f!(0xFFB5_23C0, trail_class_a),
    f!(0xFFB4_8500, toasty_popup_wait),
    f!(0xFFB4_85D0, toasty_popup_check),
    f!(0xFFB5_3820, subzero_fx_proc),
    f!(0xFFB5_3CB0, subzero_fx_proc_b),
    f!(0xFFB5_2460, trail_class_b),
    f!(0xFFB5_2DA0, misc_pieces_both),
    f!(0xFFB5_2F10, misc_pieces_left),
    f!(0xFFB5_3020, misc_pieces_vel),
    f!(0xFFB5_30F0, misc_pieces_right),
    f!(0xFFB5_3360, misc_pieces_fall_b),
    f!(0xFFB5_3440, misc_pieces_fall_c),
    f!(0xFFB5_2320, trail_class_c),
    f!(0xFFB0_EA00, blood_4f),
    f!(0xFFB0_EAE0, blood_4f_b),
    f!(0xFFB0_EDA0, blood_4f_drop),
    f!(0xFFB5_19B0, shadow_trail_proc),
    f!(0xFFB5_20F0, shadow_trail_proc_b),
    f!(0xFFB5_2270, shadow_trail_proc_c),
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

/// Process: 3 frames of a dripping drop and a spurting drop each.
pub fn blood_spray(c: &mut Ctx) {
    c.a[11] = c.movk(3);
    blood_spray_pair(c);
}

fn blood_spray_pair(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB0_FCB0);
    if c.call(process_create, 0xFFB0_FB00) {
        return;
    }
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB1_0110);
    if c.call(process_create, 0xFFB0_FB80) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB0_FBD0);
}

pub fn blood_spray_slept(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return blood_spray_pair(c);
    }
    process_die(c);
}

/// Process: a drop (A8's place +10h,+60h) thrown forward 2-8 px/frame
/// and up 3-7, then falls (blood_fall_call).
pub fn blood_spray_spurt(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    if c.call(super::fx::blood_drop_create2, 0xFFB1_0140) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x60);
    if c.call(super::fx::copy_pos_nudge, 0xFFB1_01A0) {
        return;
    }
    c.a[0] = c.movi(0x60000);
    if c.call(random, 0xFFB1_0200) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x20000);
    if c.call(set_xvel_forward, 0xFFB1_0260) {
        return;
    }
    blood_spurt_up(c);
}

/// The spurting drop's upward speed (3-7 px/tick), flipped with its
/// owner, then it falls.
pub fn blood_spurt_up(c: &mut Ctx) {
    c.a[0] = c.movi(0x40000);
    if c.call(random, 0xFFB1_02C0) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x30000);
    c.a[0] = c.neg(c.a[0]);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    if c.call(obj_flip_x_parts, 0xFFB1_0350) || c.call(obj_insert_a8, 0xFFB1_0380) {
        return;
    }
    c.a[0] = c.movk(8);
    c.a[9] = c.movi(0xFFB1_34D0);
    c.a[10] = c.movi(0x6000);
    super::fx::blood_fall_call(c);
}

/// Process: none with Kahn or Motaro around; else (id 116h, any other
/// killed) after 13h ticks a 4% chance of the Toasty popup, 2% of
/// sound 6Bh, otherwise one of five random sounds.
pub fn reaction_fx_proc(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[1] = c.ld(0x0106_15E0, 0);
    for (k, ret) in [(0x19, 0xFFB4_8110), (0x18, 0xFFB4_8180)] {
        c.a[2] = c.movi(k);
        if c.call(super::obj::eq_either, ret) {
            return;
        }
        if c.z() {
            return super::jump_ptr(c, 0xFFB5_4100);
        }
    }
    c.a[0] = c.movi(0x116);
    if c.call(super::process::process_kill_id, 0xFFB4_81F0) {
        return;
    }
    let a13 = c.a[13];
    c.st_(a13 + 0x20, 0, c.a[0]);
    c.a[0] = c.movi(0x13);
    c.call(process_sleep, 0xFFB4_8260);
}

pub fn reaction_fx_slept(c: &mut Ctx) {
    c.a[11] = c.movi(0x1B);
    c.a[0] = c.movi(0x28);
    if c.call(super::random::random_permille, 0xFFB4_82D0) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFFB4_85D0);
    }
    c.a[0] = c.movi(0x14);
    if c.call(super::random::random_permille, 0xFFB4_8330) {
        return;
    }
    if c.c() {
        c.a[0] = c.movi(0x6B);
        if c.call(super::sound::sound_call, 0xFFB4_8480) {
            return;
        }
    } else {
        c.a[0] = c.movk(6);
        if c.call(random, 0xFFB4_8380) {
            return;
        }
        c.a[0] = c.dec(c.a[0], 1);
        c.a[0] = c.sll(c.a[0], 4);
        c.a[0] = c.add(c.a[0], 0xFFB4_84A0);
        c.a[0] = c.ld(c.a[0], 0);
        if c.call(super::sound::sound_call, 0xFFB4_8410) {
            return;
        }
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// Process-stack call: fall (yvel + A11 per tick, animating) until
/// moving down and at the ground.
pub fn piece_fall(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFB4_FC10);
}

pub fn piece_fall_slept(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFB4_FC40) {
        return;
    }
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x60, 1);
    c.a[0] = c.add(c.a[0], c.a[11]);
    c.st_(a8 + 0x60, 1, c.a[0]);
    if c.cc(Cc::Mi) {
        return piece_fall(c);
    }
    if c.call(super::obj::at_ground, 0xFFB4_FCD0) {
        return;
    }
    if !c.c() {
        return piece_fall(c);
    }
    super::pstk_ret(c, 0xFFB4_FD00);
}

/// Process-stack call: x/y velocity A0/A1 (Dh = keep), animation rate
/// A3, gravity A2, animation A9 (if not negative); kept above the
/// ground; then piece_fall.
pub fn obj_move_set(c: &mut Ctx) {
    let a8 = c.a[8];
    c.cmp(c.a[0], 0xD);
    if !c.z() {
        c.st_(a8 + 0x40, 1, c.a[0]);
    }
    c.cmp(c.a[1], 0xD);
    if !c.z() {
        c.st_(a8 + 0x60, 1, c.a[1]);
    }
    c.a[0] = c.mov(c.a[3]);
    if c.call(super::anim::anim_set_rate, 0xFFB5_1120) {
        return;
    }
    c.a[11] = c.mov(c.a[2]);
    c.a[9] = c.mov(c.a[9]);
    if !c.cc(Cc::Mi) && c.call(super::obj::char_anim, 0xFFB5_1180) {
        return;
    }
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[0] = c.ld(a8 + 0xB0, 0);
    c.a[2] = c.ld(a8 + 0x130, 0);
    c.a[1] = c.ld(a13 + 0x200, 0);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.cmp(c.a[0], c.a[1]);
    if !c.cc(Cc::Lt) {
        c.st_(a8 + 0xB0, 0, c.a[1]);
    }
    super::pstk_call(c, 0xFFB5_1230, 0xFFB4_FBC0);
}

pub fn obj_move_set_fell(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFB5_12C0);
}

/// Process: a piece falls to the floor (rate A10), then lands by its
/// kind (230h: piece_land_drop/bounce/stop/bounce2 ...).
pub fn piece_fall_land(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_F460, 0);
    let a13 = c.a[13];
    c.st_(a13 + 0x200, 0, c.a[0]);
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::anim::anim_set_rate, 0xFFB4_FAB0) {
        return;
    }
    super::pstk_call(c, 0xFFB4_FAB0, 0xFFB4_FBC0);
}

pub fn piece_fall_landed(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x230, 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFB4_FEB0);
    c.a[0] = c.ld(c.a[0], 1);
    super::jump_ptr(c, c.a[0]);
}

/// Process-stack call: a hop (random x speed up to A0, up A1) with
/// gravity 4000h, then yvel 0.
pub fn piece_land_hop(c: &mut Ctx) {
    if c.call(super::random::random_range, 0xFFB5_0AF0) {
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0xD);
    c.a[2] = c.movi(0x4000);
    c.a[3] = c.movk(2);
    super::pstk_call(c, 0xFFB5_0B60, 0xFFB5_1040);
}

pub fn piece_land_hop_done(c: &mut Ctx) {
    c.a[0] = c.clr();
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    super::pstk_ret(c, 0xFFB5_0C20);
}

/// Landing: one hop, stop, the vanish animation (FFB51810), gone.
pub fn piece_land_stop(c: &mut Ctx) {
    c.a[0] = c.movi(0x20000);
    c.a[1] = c.movi(0x20000);
    super::pstk_call(c, 0xFFB5_0570, 0xFFB5_0AC0);
}

pub fn piece_land_stop_hopped(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFB5_0610) {
        return;
    }
    c.a[9] = c.movi(0xFFB5_1810);
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFB5_0650, 0xFF9B_BDE0);
}

pub fn piece_land_gone(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_delete, 0xFFB5_0700) {
        return;
    }
    process_die(c);
}

/// Landing: a hop (with a sound), two bits break off (each its own
/// piece_land_bit process), another hop, then settle.
pub fn piece_land_bounce(c: &mut Ctx) {
    c.a[0] = c.movi(0x40000);
    c.a[1] = c.movi(0x40000);
    super::pstk_call(c, 0xFFB5_0180, 0xFFB5_0A50);
}

pub fn piece_land_bounce_hopped(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    if c.call(piece_land_bits, 0xFFB5_0220) || c.call(piece_land_bits, 0xFFB5_0240) {
        return;
    }
    c.a[8] = c.mov(c.a[10]);
    piece_land_bit(c);
}

pub fn piece_land_bit(c: &mut Ctx) {
    c.a[0] = c.movi(0x40000);
    c.a[1] = c.movi(0x40000);
    super::pstk_call(c, 0xFFB5_02B0, 0xFFB5_0A50);
}

pub fn piece_land_bit_hopped(c: &mut Ctx) {
    piece_land_settle(c);
}

/// A bit (FFD6FFD0) at A10's place, animation FFB51490, with its own
/// process (113h, piece_land_bit) on the same ground.
pub fn piece_land_bits(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD6_FFD0);
    if c.call(obj_create, 0xFFB5_0390) {
        return;
    }
    let (a8, a10) = (c.a[8], c.a[10]);
    c.mvm(a10 + 0x90, a8 + 0x90, 0);
    c.mvm(a10 + 0xB0, a8 + 0xB0, 0);
    if c.call(obj_insert_a8, 0xFFB5_0420) {
        return;
    }
    c.a[9] = c.movi(0xFFB5_1490);
    c.a[1] = c.movi(0x113);
    c.a[7] = c.movi(0xFFB5_0250);
    if c.call(process_create, 0xFFB5_04D0) {
        return;
    }
    let (a13, a0) = (c.a[13], c.a[0]);
    c.mvm(a13 + 0x200, a0 + 0x200, 0);
}

/// Landing: two hops (with sounds), then settle.
pub fn piece_land_bounce2(c: &mut Ctx) {
    c.a[0] = c.movi(0x40000);
    c.a[1] = c.movi(0x40000);
    super::pstk_call(c, 0xFFB5_0790, 0xFFB5_0A50);
}

pub fn piece_land_bounce2_hopped(c: &mut Ctx) {
    c.a[0] = c.movi(0x30000);
    c.a[1] = c.movi(0x30000);
    super::pstk_call(c, 0xFFB5_0860, 0xFFB5_0A50);
}

/// Stop, a sound, the vanish animation, gone.
pub fn piece_land_settle(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFB5_0900) || super::call_ptr(c, 0xFFB5_81B0, 0xFFB5_0930) {
        return;
    }
    c.a[9] = c.movi(0xFFB5_1810);
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFB5_0970, 0xFF9B_BDE0);
}

pub fn piece_land_settled(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_delete, 0xFFB5_0A20) {
        return;
    }
    process_die(c);
}

/// A sound (pick_random_inline5, A0/A1 kept), then piece_land_hop.
pub fn random_pick5_keep(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    if super::call_ptr(c, 0xFFB5_81B0, 0xFFB5_0AA0) {
        return;
    }
    c.mmfm_sp(&[0, 1]);
    piece_land_hop(c);
}

/// Landing: stop, drop 1.5 px/tick while shaking (obj_shake 4,3,4),
/// gone.
pub fn piece_land_drop(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFB4_FFC0) {
        return;
    }
    c.a[0] = c.movi(0x18000);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movk(4);
    c.a[1] = c.movk(3);
    c.a[2] = c.movk(4);
    super::pstk_call(c, 0xFFB5_0040, 0xFF9B_87F0);
}

pub fn piece_land_dropped(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_delete, 0xFFB5_00F0) {
        return;
    }
    process_die(c);
}

/// A piece (image A5, palette A6, A11 its kind entry) at A2,A3 with a
/// random x speed (mirrored when B0) and up speed, its own
/// piece_fall_land process (landing kind, rate A7).
pub fn pieces_spawn(c: &mut Ctx) {
    if c.call(obj_create, 0xFFB4_F640) {
        return;
    }
    let a11 = c.a[11];
    c.a[0] = c.ld(a11 + 0x40, 0);
    c.a[1] = c.ld(a11 + 0x50, 0);
    c.a[0] = c.and(c.a[0], 0xFFFF_FFFE);
    c.a[0] = c.sll(c.a[0], 8);
    c.a[1] = c.sll(c.a[1], 8);
    if c.call(random, 0xFFB4_F700) {
        return;
    }
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.b[0] = c.mov(c.b[0]);
    if !c.z() {
        c.a[0] = c.neg(c.a[0]);
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x40, 1, c.a[0]);
    let a11 = c.a[11];
    c.a[0] = c.ld(a11 + 0x60, 0);
    c.a[1] = c.ld(a11 + 0x70, 0);
    c.a[0] = c.sll(c.a[0], 8);
    c.a[1] = c.sll(c.a[1], 8);
    if c.call(random, 0xFFB4_F7F0) {
        return;
    }
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.neg(c.a[0]);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.st_(a8 + 0x90, 0, c.a[2]);
    c.st_(a8 + 0xB0, 0, c.a[3]);
    let a7 = c.a[7];
    c.push(a7);
    c.a[1] = c.movi(0x114);
    c.a[7] = c.movi(0xFFB4_FA20);
    if c.call(process_create, 0xFFB4_F900) {
        return;
    }
    c.a[7] = c.pop();
    let (a0, a11) = (c.a[0], c.a[11]);
    c.a[1] = c.ld(a11 + 0x90, 0);
    c.st_(a0 + 0x230, 0, c.a[1]);
    c.st_(a0 + 0xA0, 1, c.a[6]);
    c.a[1] = c.ld(a11 + 0x80, 0);
    c.st_(a0 + 0x80, 0, c.a[1]);
    c.st_(a0 + 0x60, 1, c.a[7]);
    c.call(obj_insert_a8, 0xFFB4_FA10);
}

/// Process-stack call: for each group of table A11 (count, x/y offset
/// from A9, rate; 0 ends) that many pieces of its kind, two (mirrored)
/// when the kind's bit 0 is set.
pub fn pieces_spray(c: &mut Ctx) {
    loop {
        let a11 = c.a[11];
        c.a[10] = c.ld(a11, 0);
        c.a[11] = a11.wrapping_add(c.fsize(0));
        if c.z() {
            return super::pstk_ret(c, 0xFFB4_F600);
        }
        let a11 = c.a[11];
        c.a[0] = c.ld(a11, 0);
        c.a[11] = a11.wrapping_add(c.fsize(0));
        let a9 = c.a[9];
        c.a[2] = c.ld(a9 + 0x90, 0);
        c.a[2] = c.add(c.a[2], c.a[0]);
        let a11 = c.a[11];
        c.a[0] = c.ld(a11, 0);
        c.a[11] = a11.wrapping_add(c.fsize(0));
        c.a[3] = c.ld(a9 + 0xB0, 0);
        c.a[3] = c.add(c.a[3], c.a[0]);
        let a11 = c.a[11];
        c.a[7] = c.ld(a11, 0);
        c.a[11] = a11.wrapping_add(c.fsize(0));
        c.a[7] = c.zext(c.a[7], 0);
        loop {
            let a11 = c.a[11];
            c.a[5] = c.ld(a11, 1);
            c.a[6] = c.ld(a11 + 0x20, 1);
            c.b[0] = c.clr();
            if c.call(pieces_spawn, 0xFFB4_F530) {
                return;
            }
            let a11 = c.a[11];
            c.a[0] = c.ld(a11 + 0x40, 0);
            if c.btst(c.a[0], 0) {
                c.b[0] = c.movk(1);
                if c.call(pieces_spawn, 0xFFB4_F5A0) {
                    return;
                }
            }
            c.a[10] = c.a[10].wrapping_sub(1);
            if c.a[10] == 0 {
                break;
            }
        }
        c.a[11] = c.add(c.a[11], 0xA0);
    }
}

/// Process: an uppercut through the floor: two sounds, the screen
/// shakes, ten, eight and four pieces (kinds FFB512D0, FFB51490,
/// FFB51650; landing 5) burst from A8.
pub fn uppercut_level_fx(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[0] = c.movi(0);
    if c.call(super::sound::sound_call, 0xFFB4_0120) {
        return;
    }
    c.a[0] = c.movi(1);
    if c.call(super::sound::sound_call, 0xFFB4_0170) {
        return;
    }
    c.a[11] = c.movi(0x000A_0010);
    if c.call(super::attack::shake_screen, 0xFFB4_01D0) {
        return;
    }
    for (n, kind, ret) in [(0xA, 0xFFB5_12D0, 0xFFB4_0240), (8, 0xFFB5_1490, 0xFFB4_02B0), (4, 0xFFB5_1650, 0xFFB4_0320)] {
        c.a[0] = c.movk(n);
        c.a[6] = c.movk(5);
        c.a[11] = c.movi(kind);
        if c.call(uppercut_piece, ret) {
            return;
        }
    }
    process_die(c);
}

/// A0 pieces of kind A11 at A10, each with its uppercut_piece_fall
/// process (landing A6).
pub fn uppercut_piece(c: &mut Ctx) {
    loop {
        let a13 = c.a[13];
        c.st_(a13 + 0x250, 0, c.a[0]);
        let a11 = c.a[11];
        c.a[5] = c.ld(a11, 1);
        if c.call(obj_create, 0xFFB4_03B0) {
            return;
        }
        let (a8, a10) = (c.a[8], c.a[10]);
        c.mvm(a10 + 0x90, a8 + 0x90, 0);
        c.mvm(a10 + 0xB0, a8 + 0xB0, 0);
        if c.call(obj_insert_a8, 0xFFB4_0440) {
            return;
        }
        c.a[1] = c.movi(0x201);
        c.a[7] = c.movi(0xFFB4_0540);
        if c.call(process_create, 0xFFB4_04C0) {
            return;
        }
        let a0 = c.a[0];
        c.st_(a0 + 0x230, 0, c.a[6]);
        c.st_(a0 + 0xA0, 1, c.a[11]);
        let a13 = c.a[13];
        c.a[0] = c.ld(a13 + 0x250, 0);
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] == 0 {
            return;
        }
    }
}

/// Process: after 0-8 ticks, a piece flies (x up to 2 px/tick either
/// way) and falls to a ground near the floor, then lands by kind.
pub fn uppercut_piece_fall(c: &mut Ctx) {
    c.a[0] = c.movi(8);
    if c.call(random, 0xFFB4_0590) {
        return;
    }
    c.call(process_sleep, 0xFFB4_05C0);
}

pub fn uppercut_piece_fall_slept(c: &mut Ctx) {
    c.a[5] = c.ld(0x0105_F460, 0);
    c.a[0] = c.movk(5);
    c.a[1] = c.mov(c.a[0]);
    if c.call(super::random::random_range, 0xFFB4_0640) {
        return;
    }
    c.a[5] = c.sub(c.a[5], c.a[0]);
    c.a[5] = c.sub(c.a[5], 0x10);
    let a13 = c.a[13];
    c.st_(a13 + 0x200, 0, c.a[5]);
    c.a[0] = c.movi(0x20000);
    if c.call(super::random::random_signed, 0xFFB4_06F0) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x40, 1, c.a[0]);
    c.a[11] = c.movi(0x4000);
    c.a[10] = c.movk(4);
    super::pstk_call(c, 0xFFB4_0740, 0xFFB4_FBC0);
}

pub fn uppercut_piece_fell(c: &mut Ctx) {
    piece_fall_landed(c);
}

/// Process: 20 more debris_piece processes, and itself one.
pub fn debris_spray(c: &mut Ctx) {
    c.a[6] = c.movk(0x14);
    loop {
        c.a[1] = c.movi(0x201);
        c.a[7] = c.movi(0xFFB3_D1A0);
        if c.call(process_create, 0xFFB3_D190) {
            return;
        }
        c.a[6] = c.a[6].wrapping_sub(1);
        if c.a[6] == 0 {
            break;
        }
    }
    // Falls into debris_piece, which is also where the new processes
    // start: leave it as a jump so it ends like the original.
    c.jump = Some(0xFFB3_D1A0);
}

/// Process: a debris piece (image *A9) at A10, 30h-40h above the floor,
/// thrown (x up to 10 px/tick either way, up 4-6) to fall to the floor
/// (+0-8), then its animation, gone.
pub fn debris_piece(c: &mut Ctx) {
    let a9 = c.a[9];
    c.a[5] = c.ld(a9, 1);
    if c.call(obj_create, 0xFFB3_D1E0) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[10]);
    if c.call(obj_align_to, 0xFFB3_D230) {
        return;
    }
    c.a[1] = c.movi(0x40);
    c.a[0] = c.movi(0x30);
    if c.call(super::random::random_range, 0xFFB3_D2A0) {
        return;
    }
    c.a[1] = c.ld(0x0105_F460, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    let a8 = c.a[8];
    c.st_(a8 + 0xB0, 0, c.a[1]);
    if c.call(obj_insert_a8, 0xFFB3_D330) {
        return;
    }
    c.a[0] = c.movk(8);
    if c.call(random, 0xFFB3_D370) {
        return;
    }
    c.a[1] = c.ld(0x0105_F460, 0);
    c.a[1] = c.add(c.a[1], c.a[0]);
    let a13 = c.a[13];
    c.st_(a13 + 0x200, 0, c.a[1]);
    c.a[0] = c.movi(0xA0000);
    if c.call(super::random::random_signed, 0xFFB3_D430) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x40, 1, c.a[0]);
    c.a[1] = c.movi(0x40000);
    c.a[0] = c.movi(0x60000);
    if c.call(super::random::random_range, 0xFFB3_D4E0) {
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movk(5);
    c.a[6] = c.clr();
    c.a[10] = c.movi(0x6000);
    super::pstk_call(c, 0xFFB3_D540, 0xFF9B_48E0);
}

pub fn debris_piece_fell(c: &mut Ctx) {
    if c.call(anim_skip_segment, 0xFFB3_D5E0) {
        return;
    }
    c.a[0] = c.movk(5);
    super::pstk_call(c, 0xFFB3_D5F0, 0xFF9B_BDE0);
}

pub fn debris_piece_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_delete, 0xFFB3_D6A0) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// Process: a spurting drop from A8 +10h,+30h (as blood_spray_spurt).
pub fn blood_41_spurt(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    if c.call(blood_drop_create2, 0xFFB0_FFE0) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x30);
    if c.call(copy_pos_nudge, 0xFFB1_0040) {
        return;
    }
    c.a[0] = c.movi(0x60000);
    if c.call(random, 0xFFB1_00A0) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x20000);
    if c.call(set_xvel_forward, 0xFFB1_0100) {
        return;
    }
    blood_spurt_up(c);
}

/// Process: a dripping drop from A8 +10h,+18h.
pub fn blood_41_drop(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    if c.call(blood_drop_create2, 0xFFB0_FC40) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x18);
    if c.call(copy_pos_nudge, 0xFFB0_FCA0) {
        return;
    }
    blood_spray_drip_go(c);
}

/// Process (id 10Dh): a smoke puff (FFB4C380) over A8 (lower for char
/// 13h), the screen shakes, it plays out.
pub fn morph_smoke_puff(c: &mut Ctx) {
    c.a[0] = c.movi(0x10D);
    let a13 = c.a[13];
    c.st_(a13 + 0x20, 0, c.a[0]);
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.movi(0xFFB4_C380);
    if c.call(super::create::proc_obj_create, 0xFFB4_BD80) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x20, 1, c.a[0]);
    if super::call_ptr(c, 0xFF9B_9860, 0xFFB4_BDD0) {
        return;
    }
    c.a[11] = c.mov(c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_CD40, 0xFFB4_BE30) {
        return;
    }
    c.a[8] = c.mov(c.a[11]);
    c.a[0] = c.movi(0);
    c.a[1] = c.movi(0x90);
    let a10 = c.a[10];
    c.a[14] = c.ld(a10 + 0x1F0, 0);
    c.cmp(c.a[14], 0x13);
    if c.z() {
        c.a[1] = c.movi(0x86);
    }
    if c.call(obj_nudge, 0xFFB4_BF20) || c.call(obj_insert_a8, 0xFFB4_BF50) {
        return;
    }
    c.a[11] = c.movi(0x8_0008);
    if c.call(super::attack::shake_screen, 0xFFB4_BFB0) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFB4_BFC0, 0xFF9B_B540);
}

pub fn morph_smoke_puff_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Process: the floor bursts: two sounds, the jolt process (103h), the
/// pieces of FFB4F160.
pub fn level_change_burst(c: &mut Ctx) {
    c.a[0] = c.movi(0);
    if c.call(super::sound::sound_call, 0xFFB4_EFC0) {
        return;
    }
    c.a[0] = c.movi(1);
    if c.call(super::sound::sound_call, 0xFFB4_F010) {
        return;
    }
    c.a[0] = c.movi(0x103);
    c.a[7] = c.movi(0xFFB4_FD10);
    if super::call_ptr(c, 0xFF9B_6C10, 0xFFB4_F090) {
        return;
    }
    c.a[11] = c.movi(0xFFB4_F160);
    super::pstk_call(c, 0xFFB4_F0C0, 0xFFB4_F410);
}

pub fn level_change_burst_done(c: &mut Ctx) {
    process_die(c);
}

/// Process: the screen jolts up and down 6 px, 10 times, 3 ticks each.
pub fn level_change_jolt(c: &mut Ctx) {
    c.a[10] = c.movk(0xA);
    c.a[11] = c.movk(6);
    jolt_step(c);
}

fn jolt_step(c: &mut Ctx) {
    for a in [0x0105_D8A0, 0x0106_2880] {
        c.a[6] = c.ld(a, 0);
        c.a[6] = c.sub(c.a[6], c.a[11]);
        c.st_(a, 0, c.a[6]);
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFB4_FE60);
}

pub fn level_change_jolt_slept(c: &mut Ctx) {
    c.a[11] = c.neg(c.a[11]);
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return jolt_step(c);
    }
    process_die(c);
}

/// Process: dies after 80h ticks.
pub fn shadow_trail_timer(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    c.call(process_sleep, 0xFFB5_2550);
}

pub fn shadow_trail_timer_done(c: &mut Ctx) {
    process_die(c);
}

/// C = the robot (A13 230h) still runs FFB5DC70.
pub fn robot_sparks_check(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x230, 1);
    let a0 = c.a[0];
    c.a[7] = c.ld(a0 + 0xE0, 1);
    c.cmp(c.a[7], 0xFFB5_DC70);
    let eq = c.z();
    c.setc(eq);
}

/// Process (10Ch): six spark processes, then random robot sounds every
/// 10-18 ticks while the robot lasts; then sparks and their objects go.
pub fn robot_sparks(c: &mut Ctx) {
    c.a[0] = c.movi(0x10C);
    let a13 = c.a[13];
    c.st_(a13 + 0x20, 0, c.a[0]);
    c.a[10] = c.mov(c.a[8]);
    c.a[11] = c.movk(6);
    loop {
        c.a[1] = c.movi(0x10C);
        c.a[7] = c.movi(0xFFB4_D160);
        if c.call(process_create, 0xFFB4_CFA0) {
            return;
        }
        let (a0, a13) = (c.a[0], c.a[13]);
        c.mvm(a13 + 0x230, a0 + 0x230, 1);
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] == 0 {
            break;
        }
    }
    c.a[8] = c.mov(c.a[10]);
    robot_sparks_loop(c);
}

pub fn robot_sparks_loop(c: &mut Ctx) {
    c.a[0] = c.movi(3);
    c.a[1] = c.movi(0xF);
    if c.call(super::random::random_range, 0xFFB4_D060) || c.call(super::sound::char_sound, 0xFFB4_D090) {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.a[1] = c.movk(0x12);
    if c.call(super::random::random_range, 0xFFB4_D0F0) {
        return;
    }
    c.call(process_sleep, 0xFFB4_D120);
}

pub fn robot_sparks_slept(c: &mut Ctx) {
    if c.call(robot_sparks_check, 0xFFB4_D140) {
        return;
    }
    if !c.c() {
        return robot_sparks_end(c);
    }
    robot_sparks_loop(c);
}

pub fn robot_sparks_end(c: &mut Ctx) {
    c.a[0] = c.movi(0x10C);
    if c.call(super::process::process_kill_id, 0xFFB4_D820) {
        return;
    }
    c.a[0] = c.movi(0x300);
    if c.call(super::misc::obj_kill_id, 0xFFB4_D870) {
        return;
    }
    super::misc::die_jmp(c);
}

/// Process: after 1-30 ticks, a spark object (id 300h, the robot's
/// char) placed by A11 (table FFB4D710) at the robot, playing, hidden
/// below (y F00h) for 17-46 ticks, again while the robot lasts.
pub fn robot_spark_proc(c: &mut Ctx) {
    c.a[0] = c.movk(0x1E);
    if c.call(super::random::random, 0xFFB4_D1A0) {
        return;
    }
    c.call(process_sleep, 0xFFB4_D1D0);
}

pub fn robot_spark_slept(c: &mut Ctx) {
    if c.call(robot_sparks_check, 0xFFB4_D1F0) {
        return;
    }
    if !c.c() {
        return robot_sparks_end(c);
    }
    let a8 = c.a[8];
    c.a[7] = c.ld(a8 + 0x1F0, 0);
    c.a[9] = c.movk(2);
    if c.call(super::obj::char_anim_alt, 0xFFB4_D260) {
        return;
    }
    let a9 = c.a[9];
    c.a[5] = c.ld(a9, 1);
    if c.call(obj_create, 0xFFB4_D2A0) {
        return;
    }
    c.a[0] = c.movi(0x300);
    let a8 = c.a[8];
    c.st_(a8 + 0x1C0, 0, c.a[0]);
    c.st_(a8 + 0x1F0, 0, c.a[7]);
    if c.call(super::obj::z_set_51, 0xFFB4_D330) || c.call(obj_insert_a8, 0xFFB4_D360) {
        return;
    }
    robot_spark_again(c);
}

pub fn robot_spark_again(c: &mut Ctx) {
    c.a[7] = c.mov(c.a[11]);
    c.a[7] = c.dec(c.a[7], 1);
    c.a[7] = c.sll(c.a[7], 5);
    c.a[7] = c.add(c.a[7], 0xFFB4_D710);
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[10]);
    if c.call(obj_align_to, 0xFFB4_D410) {
        return;
    }
    let a7 = c.a[7];
    c.a[0] = c.ld(a7, 0);
    c.a[7] = a7.wrapping_add(c.fsize(0));
    let a7 = c.a[7];
    c.a[1] = c.ld(a7, 0);
    if c.call(obj_nudge, 0xFFB4_D460) {
        return;
    }
    c.a[9] = c.movk(2);
    if c.call(super::obj::char_anim_alt, 0xFFB4_D4A0) {
        return;
    }
    c.a[0] = c.movk(4);
    if c.call(super::random::random, 0xFFB4_D4E0) {
        return;
    }
    c.a[0] = c.add(c.a[0], 2);
    super::pstk_call(c, 0xFFB4_D4F0, 0xFF9B_BDE0);
}

pub fn robot_spark_played(c: &mut Ctx) {
    c.a[0] = c.movi(0xF00);
    let a8 = c.a[8];
    c.st_(a8 + 0xB0, 0, c.a[0]);
    c.a[0] = c.movk(0x1E);
    if c.call(super::random::random, 0xFFB4_D5E0) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x10);
    c.call(process_sleep, 0xFFB4_D630);
}

pub fn robot_spark_waited(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x230, 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0xE0, 1);
    c.cmp(c.a[0], 0xFFB5_DC70);
    if c.z() {
        return robot_spark_again(c);
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_delete, 0xFFB4_D6F0) {
        return;
    }
    super::misc::die_jmp(c);
}

/// CALLed: the blast spark object (10Bh, FFB4DF90) 30h below A10.
pub fn bomb_blast_spark(c: &mut Ctx) {
    c.a[0] = c.movi(0x10B);
    let a13 = c.a[13];
    c.st_(a13 + 0x20, 0, c.a[0]);
    c.a[9] = c.movi(0xFFB4_DF90);
    if c.call(super::create::proc_obj_create, 0xFFB4_CD60) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x20, 1, c.a[0]);
    if c.call(super::obj::z_set_4e, 0xFFB4_CDB0) {
        return;
    }
    c.a[11] = c.mov(c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::animcmd::obj_copy_pos, 0xFFB4_CE10) {
        return;
    }
    c.a[8] = c.mov(c.a[11]);
    c.a[0] = c.movi(0);
    c.a[1] = c.movi(0x30);
    if c.call(obj_nudge, 0xFFB4_CE90) {
        return;
    }
    obj_insert_a8(c);
}

/// Process: Cyrax's bomb goes off (shake, sound Dh, the spark), plays
/// out (4) and ends as a projectile.
pub fn cyrax_bomb_blast(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[11] = c.movi(0x8_0008);
    if c.call(super::attack::shake_screen, 0xFFB4_CBA0) {
        return;
    }
    c.a[0] = c.movi(0xD);
    if c.call(super::sound::char_sound, 0xFFB4_CBF0) || c.call(bomb_blast_spark, 0xFFB4_CC10) {
        return;
    }
    c.a[0] = c.movk(4);
    cyrax_bomb_blast_play(c);
}

pub fn cyrax_bomb_blast_2(c: &mut Ctx) {
    c.a[0] = c.movi(0xE);
    if c.call(super::sound::char_sound, 0xFFB4_CAB0) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    if c.call(bomb_blast_spark, 0xFFB4_CAE0) || c.call(anim_skip_segment, 0xFFB4_CB10) {
        return;
    }
    c.a[0] = c.movk(2);
    cyrax_bomb_blast_play(c);
}

pub fn cyrax_bomb_blast_play(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB4_CC20, 0xFF9B_B540);
}

pub fn cyrax_bomb_blast_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// Process: sound 62h and image FFD70A90 centred at z 3E8h, played out.
pub fn misc_image_62(c: &mut Ctx) {
    c.a[0] = c.movi(0x62);
    if c.call(super::sound::sound_call, 0xFFB4_4C60) {
        return;
    }
    c.a[5] = c.movi(0xFFD7_0A90);
    c.a[4] = c.movi(0x50_0000);
    if c.call(super::create::obj_create_at, 0xFFB4_4CF0) || c.call(super::objfx::obj_center_x, 0xFFB4_4D20) {
        return;
    }
    c.a[0] = c.movi(0x3E8);
    let a8 = c.a[8];
    c.st_(a8 + 0xD0, 0, c.a[0]);
    if c.call(obj_insert_a8, 0xFFB4_4D90) {
        return;
    }
    c.a[9] = c.movi(0xFFB4_4E70);
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFB4_4DD0, 0xFF9B_BDE0);
}

pub fn misc_image_62_done(c: &mut Ctx) {
    process_die(c);
}

/// A1 = the shadow trail's class: 104h on side 1, else 11Dh.
pub fn trail_class_a(c: &mut Ctx) {
    c.a[1] = c.movi(0x104);
    let a11 = c.a[11];
    c.a[0] = c.ld(a11 + 0x1C0, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[1] = c.movi(0x11D);
    }
}

/// The Toasty popup after 13h frames, unless the game state is 1 or a
/// fighter is already out of health.
pub fn toasty_popup_wait(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return super::jump_ptr(c, 0xFF96_9950);
    }
    c.a[0] = c.movi(0x13);
    c.call(super::process::process_sleep, 0xFFB4_85D0);
}

pub fn toasty_popup_check(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return super::jump_ptr(c, 0xFF96_9950);
    }
    for hp in [0x0106_0A60, 0x0106_1610] {
        c.a[0] = c.ld(hp, 0);
        if c.z() {
            return super::jump_ptr(c, 0xFFB5_4100);
        }
    }
    super::jump_ptr(c, 0xFFB4_86F0);
}

/// A frost effect (id 11Bh) at the middle of the fighter's box: Sub-Zero
/// (character 4) animation 1 as its image, z 52h, played; then gone.
pub fn subzero_fx_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0x11B);
    let a = c.a[13] + 0x20;
    c.st_(a, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_D210, 0xFFB5_3890)
        || super::call_ptr(c, 0xFF9B_D380, 0xFFB5_38C0)
        || super::call_ptr(c, 0xFF9B_D500, 0xFFB5_38F0)
        || super::call_ptr(c, 0xFF9B_D670, 0xFFB5_3920)
    {
        return;
    }
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.a[1] = c.abs(c.a[1]);
    c.a[1] = c.srl(c.a[1], 1);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[3] = c.sub(c.a[3], c.a[2]);
    c.a[3] = c.abs(c.a[3]);
    c.a[3] = c.srl(c.a[3], 1);
    c.a[2] = c.add(c.a[2], c.a[3]);
    c.mmtm_sp(&[0, 2]);
    c.a[11] = c.mov(c.a[8]);
    c.a[6] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[0] = c.movi(4);
    let a = c.a[8] + 0x1F0;
    c.st_(a, 0, c.a[0]);
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFB5_3A70) {
        return;
    }
    let a = c.a[8] + 0x1F0;
    c.st_(a, 0, c.a[6]);
    if super::call_ptr(c, 0xFF9B_3440, 0xFFB5_3AC0) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x20, 1, c.a[0]);
    c.a[0] = c.movi(4);
    c.st_(a8 + 0x1F0, 0, c.a[0]);
    c.mmfm_sp(&[0, 2]);
    c.st_(a8 + 0xB0, 0, c.a[0]);
    c.st_(a8 + 0x90, 0, c.a[2]);
    c.a[0] = c.movi(0x52);
    c.st_(a8 + 0xD0, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_6660, 0xFFB5_3BF0) {
        return;
    }
    c.a[9] = c.movk(1);
    if super::call_ptr(c, 0xFFB0_2A90, 0xFFB5_3C30) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFB5_3C40, 0xFF9B_B540);
}

pub fn subzero_fx_proc_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAB_51E0);
}

/// A1 = 106h for side 1 of the fighter A11, else 107h.
pub fn trail_class_b(c: &mut Ctx) {
    c.a[1] = c.movi(0x106);
    c.a[0] = c.ld(c.a[11] + 0x1C0, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[1] = c.movi(0x107);
    }
}

/// 8 pieces flying right and 8 left (process 201h each), then gone.
pub fn misc_pieces_both(c: &mut Ctx) {
    for (f, r) in [(0xFFB5_30F0, 0xFFB5_2E30), (0xFFB5_2F10, 0xFFB5_2ED0)] {
        c.a[5] = c.movk(8);
        loop {
            c.a[1] = c.movi(0x201);
            c.a[7] = c.movi(f);
            if super::call_ptr(c, 0xFF96_9DD0, r) {
                return;
            }
            c.a[5] = c.a[5].wrapping_sub(1);
            if c.a[5] == 0 {
                break;
            }
        }
    }
    super::jump_ptr(c, 0xFF96_9950);
}

/// A piece flying left.
pub fn misc_pieces_left(c: &mut Ctx) {
    if c.call(misc_pieces_vel, 0xFFB5_2F30) {
        return;
    }
    let a = c.a[8] + 0x40;
    c.a[0] = c.ld(a, 1);
    c.a[0] = c.neg(c.a[0]);
    c.st_(a, 1, c.a[0]);
    pieces_go(c, 0xFFB5_2FD0);
}

/// A piece flying right.
pub fn misc_pieces_right(c: &mut Ctx) {
    if c.call(misc_pieces_vel, 0xFFB5_3110) {
        return;
    }
    pieces_go(c, 0xFFB5_3160);
}

/// Gravity 6000h + random(3000h), then fall.
fn pieces_go(c: &mut Ctx, r: u32) {
    c.a[0] = c.movi(0x3000);
    if super::call_ptr(c, 0xFF96_A630, r) {
        return;
    }
    c.a[0] = c.add(c.a[0], 0x6000);
    c.a[10] = c.mov(c.a[0]);
    c.a[0] = c.movk(8);
    c.a[4] = c.movi(0x10);
    c.a[7] = c.ld(c.a[8] + 0x40, 1);
    if !c.cc(crate::ctx::Cc::P) {
        c.a[4] = c.clr();
    }
    c.a[5] = c.ld(c.a[8] + 0xF0, 0);
    c.a[5] = c.and(c.a[5], 0x10);
    c.cmp(c.a[5], c.a[0]);
    if c.z() {
        c.mmtm_sp(&[0, 1, 6, 9, 10]);
        if super::call_ptr(c, 0xFF9B_C870, 0xFFB5_32C0) {
            return;
        }
        c.mmfm_sp(&[0, 1, 6, 9, 10]);
    }
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFB5_32F0, 0xFF9B_48E0);
}

pub fn misc_pieces_fall_b(c: &mut Ctx) {
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(4);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFB5_33C0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFB5_33D0, 0xFF9B_BDE0);
}

pub fn misc_pieces_fall_c(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_6FF0, 0xFFB5_3480) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);
}

/// A piece object (segment 3 of animation 24h; its character from the
/// fighter A8) 80h,40h off the fighter; x velocity random(60000h) +
/// 20000h forward, ground the floor, A1 = -(random(80000h) + 50000h).
pub fn misc_pieces_vel(c: &mut Ctx) {
    c.a[0] = c.movi(0x6_0000);
    c.a[1] = c.movi(0x2_0000);
    c.a[2] = c.movi(0x8_0000);
    c.a[3] = c.movi(0x5_0000);
    c.mmtm_sp(&[0, 1, 2, 3]);
    c.a[10] = c.mov(c.a[8]);
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_9FF0, 0xFFB5_3540) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if super::call_ptr(c, 0xFF9B_30E0, 0xFFB5_3580) {
        return;
    }
    let v = c.ld(c.a[10] + 0x1F0, 0);
    let a = c.a[8] + 0x1F0;
    c.st_(a, 0, v);
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF9B_5290, 0xFFB5_3620) {
        return;
    }
    c.a[0] = c.movi(0x80);
    c.a[1] = c.movi(0x40);
    if super::call_ptr(c, 0xFF9B_CBA0, 0xFFB5_3690) || super::call_ptr(c, 0xFF9B_6660, 0xFFB5_36C0) {
        return;
    }
    c.mmfm_sp(&[0, 1, 2, 3]);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB5_3710) {
        return;
    }
    c.a[0] = c.add(c.a[0], c.a[1]);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFB5_3750) {
        return;
    }
    c.a[0] = c.ld(super::sym::FLOOR_Y, 0);
    let a = c.a[13] + 0x200;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.mov(c.a[2]);
    if super::call_ptr(c, 0xFF96_A630, 0xFFB5_37E0) {
        return;
    }
    c.a[0] = c.add(c.a[0], c.a[3]);
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.mov(c.a[0]);
}

/// A1 = 106h for a fighter (A11) of class 1, else 107h.
pub fn trail_class_c(c: &mut Ctx) {
    c.a[1] = c.movi(0x106);
    c.a[0] = c.ld(c.a[11] + 0x1C0, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[1] = c.movi(0x107);
    }
}

/// Blood 4Fh: 4 more copies of this process 8 frames apart, then (as
/// each copy) a spray of drops and two drop pieces.
pub fn blood_4f(c: &mut Ctx) {
    c.a[11] = c.movk(4);
    blood_4f_spawn(c);
}

/// FFB0EA10
fn blood_4f_spawn(c: &mut Ctx) {
    c.a[1] = c.movi(0x201);
    c.a[7] = c.movi(0xFFB0_EAF0);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFB0_EA90) {
        return;
    }
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFB0_EAE0);
}

pub fn blood_4f_b(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return blood_4f_spawn(c);
    }
    // FFB0EAF0 is also where the copies start
    c.jump = Some(0xFFB0_EAF0);
}

pub fn blood_4f_drop(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB1_26B0, 0xFFB0_EDC0) {
        return;
    }
    c.a[0] = c.movi(0x88_0000);
    if super::call_ptr(c, 0xFFB1_0930, 0xFFB0_EE10) {
        return;
    }
    super::jump_ptr(c, 0xFFB1_0830);
}

/// Shadow trail of the fighter A8 (Noob/Smoke style): kills an older
/// one, then every 3 frames a copy of the fighter's current frame (its
/// own timer process, palette FFB52580 or FFB52990 for action 19h,
/// growing z) while the fighter moves, at most 8; then deletes the
/// copies 2 frames apart, oldest first, and ends.
pub fn shadow_trail_proc(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[8]);
    if c.call(trail_class_a, 0xFFB5_19E0) {
        return;
    }
    c.a[0] = c.mov(c.a[1]);
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if super::call_ptr(c, 0xFF9B_6BC0, 0xFFB5_1A40) || c.call(trail_class_a, 0xFFB5_1A60) {
        return;
    }
    let a = c.a[13] + 0x20;
    c.st_(a, 0, c.a[1]);
    if c.call(trail_class_b, 0xFFB5_1AA0) {
        return;
    }
    c.a[0] = c.mov(c.a[1]);
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if super::call_ptr(c, 0xFF9B_6B70, 0xFFB5_1B00) {
        return;
    }
    c.a[0] = c.clr();
    let a13 = c.a[13];
    c.st_(a13 + 0x230, 1, c.a[0]);
    c.a[8] = c.ld(super::sym::OBJ_FREE, 1);
    c.st_(a13 + 0x250, 1, c.a[8]);
    c.a[7] = c.clr();
    c.a[0] = c.movk(8);
    trail_step(c);
}

/// FFB51BA0: one copy (A0 copies left).
fn trail_step(c: &mut Ctx) {
    let a = c.a[13] + 0x1D0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.ld(c.a[11] + 0x1F0, 0);
    c.a[8] = c.mov(c.a[11]);
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFB5_1C30) {
        return;
    }
    loop {
        c.a[5] = c.ld(c.a[9], 1);
        c.cmp(c.a[5], 8);
        if !c.z() {
            break;
        }
        c.a[9] = c.add(c.a[9], 0x60);
    }
    c.push(c.a[7]);
    if c.call(trail_class_c, 0xFFB5_1CE0) {
        return;
    }
    c.a[7] = c.movi(0xFFB5_2500);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFB5_1D40) {
        return;
    }
    c.a[6] = c.mov(c.a[0]);
    c.a[6] = c.add(c.a[6], 0x100);
    c.a[7] = c.movk(1);
    if super::call_ptr(c, 0xFF9B_3A90, 0xFFB5_1DB0) || c.call(trail_class_b, 0xFFB5_1DD0) {
        return;
    }
    let a = c.a[8] + 0x1C0;
    c.st_(a, 0, c.a[1]);
    c.a[0] = c.ld(c.a[11] + 0x1D0, 1);
    if super::call_ptr(c, 0xFF9B_A1A0, 0xFFB5_1E40) {
        return;
    }
    c.push(c.a[8]);
    c.a[0] = c.mov(c.a[8]);
    c.a[8] = c.mov(c.a[11]);
    if super::call_ptr(c, 0xFF9B_CD40, 0xFFB5_1EA0) {
        return;
    }
    c.a[8] = c.pop();
    c.a[7] = c.pop();
    c.mov(c.a[7]);
    if !c.z() {
        let a = c.a[7] + 0x20;
        c.st_(a, 1, c.a[8]);
    }
    c.a[0] = c.movi(0xFFB5_2580);
    c.a[1] = c.ld(c.a[11] + 0x1F0, 0);
    c.cmp(c.a[1], 0x19);
    if c.z() {
        c.a[0] = c.movi(0xFFB5_2990);
    }
    if super::call_ptr(c, 0xFF9B_7690, 0xFFB5_2000) {
        return;
    }
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x230, 1);
    c.a[0] = c.inc(c.a[0], 1);
    c.st_(a13 + 0x230, 1, c.a[0]);
    let a = c.a[8] + 0xC0;
    c.st_(a, 1, c.a[0]);
    if super::call_ptr(c, 0xFF9B_6660, 0xFFB5_20A0) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFB5_20F0);
}

pub fn shadow_trail_proc_b(c: &mut Ctx) {
    c.a[7] = c.mov(c.a[8]);
    c.a[0] = c.ld(c.a[11] + 0x40, 1);
    if !c.z() {
        c.a[0] = c.ld(c.a[13] + 0x1D0, 0);
        c.a[0] = c.dec(c.a[0], 1);
        if !c.z() {
            return trail_step(c);
        }
        c.a[0] = c.clr();
        let a = c.a[8] + 0x20;
        c.st_(a, 1, c.a[0]);
    }
    c.a[8] = c.ld(c.a[13] + 0x250, 1);
    trail_delete(c);
}

/// FFB521C0: delete the copy A8, the next 2 frames later.
fn trail_delete(c: &mut Ctx) {
    c.a[10] = c.ld(c.a[8] + 0x20, 1);
    c.a[0] = c.mov(c.a[8]);
    if super::call_ptr(c, 0xFF9B_6FF0, 0xFFB5_2220) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFB5_2270);
}

pub fn shadow_trail_proc_c(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[10]);
    if !c.z() {
        return trail_delete(c);
    }
    if c.call(trail_class_c, 0xFFB5_22B0) {
        return;
    }
    c.a[0] = c.mov(c.a[1]);
    if super::call_ptr(c, 0xFF9B_6BC0, 0xFFB5_22F0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);
}
