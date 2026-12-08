//! Object and fighter helpers: positions, velocities, flags, distances,
//! the per-character animation tables.
//!
//! Conventions (the game's): A8 = the current object, A13 = the current
//! process. Field 0 is a sign-extended word, field 1 a long.

use super::sym::*;
use crate::ctx::{Ctx, ST_C};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF96_B150, obj_stop),
    f!(0xFF82_2B40, fighter_stop),
    f!(0xFF82_2BA0, set_xvel_want),
    f!(0xFF9B_4700, set_xvel_back),
    f!(0xFF9B_47A0, set_xvel_toward),
    f!(0xFF9B_2560, obj_set_xy),
    f!(0xFF82_5EC0, x_distance),
    f!(0xFFB3_A180, x_distance),
    f!(0xFFB2_0B90, x_distance),
    f!(0xFF82_5F30, y_distance),
    f!(0xFF9A_FA50, opp_action),
    f!(0xFF9B_D1D0, set_on_ground),
    f!(0xFF9B_3E60, char_long),
    f!(0xFF9B_9860, z_set_51),
    f!(0xFF9B_9890, z_set_4e),
    f!(0xFF9B_CBA0, obj_nudge),
    f!(0xFF9B_8EA0, opp_nudge),
    f!(0xFF9B_8E50, opp_nudge_x),
    f!(0xFF9B_8DB0, opp_stop),
    f!(0xFF9B_4120, opp_is_right),
    f!(0xFF9B_1510, fighter_grounded),
    f!(0xFF9B_1400, opp_grounded),
    f!(0xFF9B_1550, opp_is_human),
    f!(0xFF9B_15F0, proc_flag0),
    f!(0xFF9B_1650, facing_opponent),
    f!(0xFFB2_91E0, opp_is_boss),
    f!(0xFF9B_2330, eq_either),
    f!(0xFF9B_4840, height_above_floor),
    f!(0xFF9B_48B0, height_above_ground),
    f!(0xFF9B_83A0, frames_since_press),
    f!(0xFF9B_84A0, stamp_frame),
    f!(0xFF9B_9FC0, anim_skip_segment),
    f!(0xFFB0_2AD0, char_anim),
    f!(0xFFB0_2A90, char_anim_alt),
    f!(0xFF9B_9F90, char_anim_skip),
    f!(0xFF9B_9F50, char_anim_alt_skip),
    f!(0xFF82_6890, set_handler_p),
    f!(0xFF82_68D0, set_handler_q),
    f!(0xFF82_6900, set_side_handler),
    f!(0xFFA2_7460, push_off_500),
    f!(0xFF9B_26A0, frame_task_on),
    f!(0xFF9A_FF10, flags_set_half_damage),
    f!(0xFF9A_FF80, flags_set_quarter_damage),
    f!(0xFF9A_FFF0, flags_set_free_x),
    f!(0xFF9B_0060, flags_clr_free_x),
    f!(0xFF9B_00D0, flags_clr_200),
    f!(0xFF9B_0130, flags_set_200),
    f!(0xFF9B_0190, flags_set_4),
    f!(0xFF9B_01F0, flags_set_shadow),
    f!(0xFF9B_0250, flags_clr_shadow),
    f!(0xFF9B_04F0, flags_set_1),
    f!(0xFF9B_05D0, flags_clr_20),
    f!(0xFF9B_0710, flags_clr_unhittable),
    f!(0xFF9B_0770, flags_set_unhittable),
    f!(0xFF9B_07D0, flags_set_cam_ground),
    f!(0xFF9B_C6F0, obj_flip_x),
    f!(0xFF9B_3FB0, face_opponent),
    f!(0xFF96_8570, obj_palette_release),
    f!(0xFF9B_6FF0, obj_delete),
    f!(0xFF9B_7050, obj_delete_list1),
    f!(0xFF9B_5FB0, delete_attached_obj),
    f!(0xFFB2_9490, opp_grounded_jmp),
    f!(0xFF9B_C430, opp_anim_step),
    f!(0xFF9B_B1A0, char_anim_alt_play),
    f!(0xFF9B_2680, frame_task_off),
    f!(0xFF9B_26B0, frame_task_set),
    f!(0xFF9B_3F20, char_jump),
    f!(0xFF9B_86B0, move_to_opponent),
    f!(0xFF9B_2D00, process_must_exist),
    f!(0xFF9B_4E90, at_ground),
    f!(0xFF9E_FF10, opp_hit_count),
    f!(0xFF9B_1770, opp_facing_me),
    f!(0xFF9B_1D20, screen_freeze_clear),
    f!(0xFF9B_1E20, screen_freeze_clear_2),
    f!(0xFF9B_1EB0, screen_freeze_clear_3),
    f!(0xFF9B_48E0, fighter_fall),
    f!(0xFF9B_4A00, fighter_fall_slept),
    f!(0xFF9B_4D40, fighter_fall_obj_slept),
    f!(0xFF9B_87F0, obj_shake),
    f!(0xFF9B_8990, obj_shake_out),
    f!(0xFF9B_8A90, obj_shake_back),
    f!(0xFF9B_0550, flags_no_shadow),
    f!(0xFF9B_0AD0, wait_opp_airborne),
    f!(0xFF9B_0B20, wait_opp_airborne_slept),
    f!(0xFFB7_1790, obj_copy_body),
    f!(0xFF9B_28B0, procs_109_hold),
    f!(0xFF9B_2780, procs_109_resume),
    f!(0xFF9B_2A20, obj20_bit15_clear),
    f!(0xFF9B_29A0, obj20_bit15_set),
    f!(0xFF9B_3700, obj_to_screen_a5),
    f!(0xFF9B_3830, obj_a5_to_screen),
    f!(0xFF9B_3980, obj_a5_screen_xy),
    f!(0xFF9B_0E60, world_bounds_wide),
    f!(0xFF9B_9560, stage_desc),
    f!(0xFFAC_B760, jump_hit_stamp),
    f!(0xFF9B_8660, opp_to_me),
    f!(0xFF9B_CCD0, obj_copy_pos_a1),
    f!(0xFFB0_4270, obj_palette_of_img),
    f!(0xFF9B_0CC0, edge_dist_min),
    f!(0xFFAA_A140, copy_opp_to_a0),
    f!(0xFF9A_E690, ascr_palette_flag6),
    f!(0xFF9B_02B0, flags_set_8),
    f!(0xFFA9_CF10, opp_jump_kicked),
    f!(0xFF9B_8780, opp_shake),
    f!(0xFF9B_9400, opp_char_long),
    f!(0xFF9B_85B0, opp_to_me_flip),
    f!(0xFF9B_0670, attached_no_shadow),
    f!(0xFF9B_0630, attached_flags_clr_20),
    f!(0xFF9B_CA70, obj_to_floor),
    f!(0xFF9B_0F00, dir_from_far_wall),
    f!(0xFF9B_2AA0, damage_opponent),
    f!(0xFF9B_8F60, opp_nudge_xy),
];

// object fields
const XVEL: u32 = 0x40;
const YVEL: u32 = 0x60;
const XPOS: u32 = 0x80;
const XPOS_INT: u32 = 0x90;
const YPOS_INT: u32 = 0xB0;
const Z: u32 = 0xC0;
const GRAVITY: u32 = 0x20;
const OFLAGS: u32 = 0xF0;
const FLAGS: u32 = 0x160;
const SIDE: u32 = 0x1C0;
const CHAR: u32 = 0x1F0;
// process fields
const OPP_OBJ: u32 = 0x140;
const OPP_PROC: u32 = 0x170;
const ACTION: u32 = 0x1F0;
const GROUND_Y: u32 = 0x200;
const PFLAGS: u32 = 0x210;

fn setc(c: &mut Ctx, on: bool) {
    c.put(ST_C, on);
}

/// A8: xvel = yvel = 0.
pub fn obj_stop(c: &mut Ctx) {
    let a8 = c.a[8];
    c.clr();
    c.st_(a8 + XVEL, 1, 0);
    c.st_(a8 + YVEL, 1, 0);
}

/// obj_stop, gravity 0, and this side's walking speed 0.
pub fn fighter_stop(c: &mut Ctx) {
    obj_stop(c);
    c.a[0] = c.clr();
    let a8 = c.a[8];
    c.st_(a8 + GRAVITY, 1, 0);
    set_xvel_want(c);
}

/// A0 = 16.16 walking speed for the side whose object is A8 (no-op for
/// any other object).
pub fn set_xvel_want(c: &mut Ctx) {
    for (want, obj) in [(P1_XVEL_WANT, P1_OBJ), (P2_XVEL_WANT, P2_OBJ)] {
        c.a[1] = c.movi(want);
        c.a[2] = c.ld(obj, 1);
        c.cmp(c.a[8], c.a[2]);
        if c.flag(crate::ctx::ST_Z) {
            let (a, v) = (c.a[1], c.a[0]);
            c.st_(a, 1, v);
            return;
        }
    }
}

/// set_xvel_want(A0) away from the opponent (A0 negated when he is left).
pub fn set_xvel_back(c: &mut Ctx) {
    opp_is_right(c);
    if c.flag(ST_C) {
        c.a[0] = c.neg(c.a[0]);
    }
    set_xvel_want(c);
}

pub fn set_xvel_toward(c: &mut Ctx) {
    opp_is_right(c);
    if !c.flag(ST_C) {
        c.a[0] = c.neg(c.a[0]);
    }
    set_xvel_want(c);
}

/// A4 = y << 16 | x (words): set the integer positions (A14 clobbered).
pub fn obj_set_xy(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[14] = c.mov(c.a[4]);
    c.a[4] = c.sra(c.a[4], 16);
    c.st_(a8 + YPOS_INT, 0, c.a[4]);
    c.a[14] = c.sll(c.a[14], 16);
    c.a[14] = c.sra(c.a[14], 16);
    c.st_(a8 + XPOS_INT, 0, c.a[14]);
}

fn distance_tail(c: &mut Ctx) {
    c.a[3] = c.sub(c.a[3], c.a[4]);
    c.a[3] = c.abs(c.a[3]);
}

/// A3 = |opponent x - A8 x| (integer parts); A4 = A8's.
pub fn x_distance(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[4] = c.ld(a8 + XPOS_INT, 0);
    c.a[3] = c.ld(a13 + OPP_OBJ, 1);
    c.a[3] = c.ld(c.a[3] + XPOS_INT, 0);
    distance_tail(c);
}

/// A3 = |opponent y - A8 y|; A10 = the opponent's object.
pub fn y_distance(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[4] = c.ld(a8 + YPOS_INT, 0);
    c.a[10] = c.ld(a13 + OPP_OBJ, 1);
    c.a[3] = c.ld(c.a[10] + YPOS_INT, 0);
    distance_tail(c);
}

/// A1 = the opponent's action (A0 = his process).
pub fn opp_action(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + OPP_PROC, 1);
    c.a[1] = c.ld(c.a[0] + ACTION, 0);
}

/// A8's y = the process's ground_y.
pub fn set_on_ground(c: &mut Ctx) {
    let v = c.rfs(c.a[13] + GROUND_Y, c.field(0).0);
    c.st_(c.a[8] + YPOS_INT, 0, v);
}

/// A0 = table of longs by character id: A0 = the entry for A8's character.
pub fn char_long(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.ld(c.a[8] + CHAR, 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 1);
}

fn z_set(c: &mut Ctx, z: u32) {
    c.a[0] = c.movi(z);
    c.st_(c.a[8] + Z, 1, z);
}
pub fn z_set_51(c: &mut Ctx) {
    z_set(c, 0x51)
}
pub fn z_set_4e(c: &mut Ctx) {
    z_set(c, 0x4E)
}

/// Move A8 by A0 (forward: negated when mirrored), A1 (down).
pub fn obj_nudge(c: &mut Ctx) {
    let a8 = c.a[8];
    let save = c.a[4];
    let fl = c.ld(a8 + OFLAGS, 0);
    if c.btst(fl, 4) {
        c.a[0] = c.neg(c.a[0]);
    }
    c.a[2] = c.ld(a8 + XPOS_INT, 0);
    c.a[2] = c.add(c.a[2], c.a[0]);
    c.st_(a8 + XPOS_INT, 0, c.a[2]);
    c.a[2] = c.ld(a8 + YPOS_INT, 0);
    c.a[2] = c.add(c.a[2], c.a[1]);
    c.st_(a8 + YPOS_INT, 0, c.a[2]);
    c.a[4] = save;
}

/// obj_nudge on the opponent's object.
pub fn opp_nudge(c: &mut Ctx) {
    let save = c.a[8];
    c.a[8] = c.ld(c.a[13] + OPP_OBJ, 1);
    obj_nudge(c);
    c.a[8] = save;
}

pub fn opp_nudge_x(c: &mut Ctx) {
    let save = c.a[8];
    c.a[8] = c.ld(c.a[13] + OPP_OBJ, 1);
    c.a[1] = c.clr();
    obj_nudge(c);
    c.a[8] = save;
}

/// fighter_stop on the opponent (A10 = his object).
pub fn opp_stop(c: &mut Ctx) {
    let save = c.a[8];
    c.a[10] = c.ld(c.a[13] + OPP_OBJ, 1);
    c.a[8] = c.mov(c.a[10]);
    fighter_stop(c);
    c.a[8] = save;
}

/// C set when the opponent is to the right of A8 (16.16 x).
pub fn opp_is_right(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[13] + OPP_OBJ, 1);
    c.a[4] = c.ld(c.a[4] + XPOS, 1);
    c.a[3] = c.ld(c.a[8] + XPOS, 1);
    c.cmp(c.a[4], c.a[3]);
    let gt = c.cc(crate::ctx::Cc::Gt);
    setc(c, gt);
}

/// A0 = object, A1 = its ground y: C clear when it stands (no yvel, on the
/// ground).
fn grounded_tail(c: &mut Ctx) {
    c.a[3] = c.ld(c.a[0] + YVEL, 1);
    if c.a[3] != 0 {
        return setc(c, true);
    }
    c.a[2] = c.ld(c.a[0] + YPOS_INT, 0);
    c.cmp(c.a[1], c.a[2]);
    let ne = c.a[1] != c.a[2];
    setc(c, ne);
}

pub fn fighter_grounded(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    c.a[1] = c.ld(c.a[13] + GROUND_Y, 0);
    grounded_tail(c);
}

pub fn opp_grounded(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + OPP_OBJ, 1);
    c.a[1] = c.ld(a13 + OPP_PROC, 1);
    c.a[1] = c.ld(c.a[1] + GROUND_Y, 0);
    grounded_tail(c);
}

/// C set when the opponent's process flag bit 0 (human player) is set.
pub fn opp_is_human(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + OPP_PROC, 1);
    c.a[4] = c.ld(c.a[0] + PFLAGS, 0);
    let on = c.btst(c.a[4], 0);
    setc(c, on);
}

/// C = this process's flag bit 0.
pub fn proc_flag0(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[13] + PFLAGS, 0);
    let on = c.btst(c.a[4], 0);
    setc(c, on);
}

/// C set when A8 faces its opponent.
pub fn facing_opponent(c: &mut Ctx) {
    c.a[6] = c.clr();
    opp_is_right(c);
    if !c.flag(ST_C) {
        c.a[6] = c.movi(0x10);
    }
    c.a[4] = c.ld(c.a[8] + OFLAGS, 0);
    c.a[4] = c.and(c.a[4], 0x10);
    c.cmp(c.a[6], c.a[4]);
    let eq = c.a[6] == c.a[4];
    setc(c, eq);
}

/// C set when the opponent is Motaro or Shao Kahn.
pub fn opp_is_boss(c: &mut Ctx) {
    c.a[14] = c.ld(c.a[13] + OPP_OBJ, 1);
    c.a[14] = c.ld(c.a[14] + CHAR, 0);
    c.cmp(c.a[14], 0x18);
    let mut boss = c.a[14] == 0x18;
    if !boss {
        c.cmp(c.a[14], 0x19);
        boss = c.a[14] == 0x19;
    }
    setc(c, boss);
}

/// Z set when A2 equals A0 or A1.
pub fn eq_either(c: &mut Ctx) {
    c.cmp(c.a[2], c.a[0]);
    if c.a[2] != c.a[0] {
        c.cmp(c.a[2], c.a[1]);
    }
}

/// A0 = floor_y - A8 y (A2 = A8 y).
pub fn height_above_floor(c: &mut Ctx) {
    c.a[0] = c.ld(FLOOR_Y, 0);
    height_tail(c);
}
pub fn height_above_ground(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + GROUND_Y, 0);
    height_tail(c);
}
fn height_tail(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[8] + YPOS_INT, 0);
    c.a[0] = c.sub(c.a[0], c.a[2]);
}

/// A0 = a P1 press-frame word (P2's 10h on): A1 = frames since this side
/// pressed (780h if never).
pub fn frames_since_press(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + SIDE, 0);
    c.cmp(c.a[1], 1);
    if c.a[1] != 1 {
        c.a[0] = c.add(c.a[0], 0x10);
    }
    c.a[0] = c.ld(c.a[0], 0);
    if c.a[0] == 0 {
        c.a[1] = c.movi(0x780);
        return;
    }
    c.a[1] = c.ld(FRAME_COUNT, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
}

/// The same word: = frame_count.
pub fn stamp_frame(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + SIDE, 0);
    c.cmp(c.a[1], 1);
    if c.a[1] != 1 {
        c.a[0] = c.add(c.a[0], 0x10);
    }
    c.a[1] = c.ld(FRAME_COUNT, 0);
    let a0 = c.a[0];
    c.st_(a0, 0, c.a[1]);
}

/// Skip the A9 animation script past its next 0 long.
pub fn anim_skip_segment(c: &mut Ctx) {
    let step = c.field(1).0;
    loop {
        c.a[0] = c.ld(c.a[9], 1);
        c.a[9] = c.a[9].wrapping_add(step);
        if c.a[0] == 0 {
            break;
        }
    }
}

fn char_anim_from(c: &mut Ctx, table: u32) {
    c.a[14] = c.movi(table);
    c.a[0] = c.ld(c.a[8] + CHAR, 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], c.a[14]);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[9] = c.sll(c.a[9], 5);
    c.a[9] = c.add(c.a[9], c.a[0]);
    c.a[9] = c.ld(c.a[9], 1);
}

/// A9 = animation number: A9 = that animation of A8's character.
pub fn char_anim(c: &mut Ctx) {
    char_anim_from(c, CHAR_ANIMS)
}
pub fn char_anim_alt(c: &mut Ctx) {
    char_anim_from(c, CHAR_ANIMS_ALT)
}
pub fn char_anim_skip(c: &mut Ctx) {
    char_anim(c);
    anim_skip_segment(c);
}
pub fn char_anim_alt_skip(c: &mut Ctx) {
    char_anim_alt(c);
    anim_skip_segment(c);
}

/// B0 = handler: store it in A8's side's player block (+50h).
pub fn set_side_handler(c: &mut Ctx) {
    let save = c.a[0];
    c.a[0] = c.ld(P1_OBJ, 1);
    c.b[1] = c.movi(P1_HANDLER);
    c.cmp(c.a[8], c.a[0]);
    if c.a[8] != c.a[0] {
        c.b[1] = c.movi(P2_HANDLER);
    }
    let (a, v) = (c.b[1], c.b[0]);
    c.st_(a, 1, v);
    c.a[0] = save;
}
pub fn set_handler_p(c: &mut Ctx) {
    c.b[0] = c.movi(0xFF82_3280);
    set_side_handler(c);
}
pub fn set_handler_q(c: &mut Ctx) {
    c.b[0] = c.movi(0xFF82_3640);
    set_side_handler(c);
}

pub fn push_off_500(c: &mut Ctx) {
    c.a[0] = c.movi(0x500);
    c.st_(PUSH_OFF_TIMER, 0, 0x500);
}

pub fn frame_task_on(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    c.st_(FRAME_TASK_ENABLE, 0, 1);
}

fn flags_or(c: &mut Ctx, m: u32) {
    let a8 = c.a[8];
    let v = c.ld(a8 + FLAGS, 0);
    c.a[14] = c.or(v, m);
    c.st_(a8 + FLAGS, 0, c.a[14]);
}
fn flags_and(c: &mut Ctx, m: u32) {
    let a8 = c.a[8];
    let v = c.ld(a8 + FLAGS, 0);
    c.a[14] = c.and(v, m);
    c.st_(a8 + FLAGS, 0, c.a[14]);
}
pub fn flags_set_half_damage(c: &mut Ctx) {
    flags_or(c, 0x800)
}
pub fn flags_set_quarter_damage(c: &mut Ctx) {
    flags_or(c, 0x1000)
}
pub fn flags_set_free_x(c: &mut Ctx) {
    flags_or(c, 0x400)
}
pub fn flags_clr_free_x(c: &mut Ctx) {
    flags_and(c, !0x400)
}
pub fn flags_clr_200(c: &mut Ctx) {
    flags_and(c, !0x200)
}
pub fn flags_set_200(c: &mut Ctx) {
    flags_or(c, 0x200)
}
pub fn flags_set_4(c: &mut Ctx) {
    flags_or(c, 0x4)
}
pub fn flags_set_shadow(c: &mut Ctx) {
    flags_or(c, 0x10)
}
pub fn flags_clr_shadow(c: &mut Ctx) {
    flags_and(c, !0x10)
}
pub fn flags_set_1(c: &mut Ctx) {
    flags_or(c, 0x1)
}
pub fn flags_clr_20(c: &mut Ctx) {
    flags_and(c, !0x20)
}
pub fn flags_clr_unhittable(c: &mut Ctx) {
    flags_and(c, !0x100)
}
pub fn flags_set_unhittable(c: &mut Ctx) {
    flags_or(c, 0x100)
}
pub fn flags_set_cam_ground(c: &mut Ctx) {
    flags_or(c, 0x80)
}

/// Mirror A8 (oflags bit 4) and redraw its frame.
pub fn obj_flip_x(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[4] = c.ld(a8 + OFLAGS, 0);
    c.a[4] = c.xor(c.a[4], 0x10);
    c.st_(a8 + OFLAGS, 0, c.a[4]);
    c.a[0] = c.ld(a8 + 0x1D0, 1);
    super::anim::anim_set_frame(c);
}

/// Turn A8 toward its opponent.
pub fn face_opponent(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + OFLAGS, 0);
    c.a[0] = c.and(c.a[0], 0x10);
    c.a[1] = c.movi(0x10);
    opp_is_right(c);
    if c.flag(ST_C) {
        c.a[1] = c.clr();
    }
    c.cmp(c.a[0], c.a[1]);
    if c.a[0] != c.a[1] {
        obj_flip_x(c);
    }
}

/// A0 = object: let go of its palette.
pub fn obj_palette_release(c: &mut Ctx) {
    let s0 = c.a[0];
    c.a[0] = c.ld(s0 + 0x140, 0);
    super::palette::palette_release(c);
    c.a[0] = s0;
}

/// A0 = object on obj_list0: free it and its palette.
pub fn obj_delete(c: &mut Ctx) {
    obj_palette_release(c);
    super::objlist::obj_remove(c);
}

pub fn obj_delete_list1(c: &mut Ctx) {
    obj_palette_release(c);
    super::objlist::obj_remove_list1(c);
}

/// Delete the process's attached object (and the process driving it,
/// when its flags bit 1 says it has one, at +20h).
pub fn delete_attached_obj(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x190, 1);
    if c.a[0] == 0 {
        return;
    }
    c.a[1] = c.ld(c.a[0] + FLAGS, 0);
    if c.btst(c.a[1], 1) {
        c.a[1] = c.mov(c.a[0]);
        c.a[0] = c.ld(c.a[1] + 0x20, 1);
        super::process::process_kill(c);
        c.a[0] = c.mov(c.a[1]);
    }
    obj_delete(c);
    c.a[0] = c.clr();
    c.st_(a13 + 0x190, 1, 0);
}

pub fn opp_grounded_jmp(c: &mut Ctx) {
    opp_grounded(c);
}

/// Step the opponent's animation (A0: a new character animation unless
/// negative), noting it in its process (+A0h).
pub fn opp_anim_step(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.a[9] = c.mov(c.a[0]);
    if !c.flag(crate::ctx::ST_N) {
        if c.call(char_anim, 0xFF9B_C4C0) {
            return;
        }
    }
    if c.call(super::anim::anim_step, 0xFF9B_C4E0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.st_(c.a[0] + 0xA0, 1, c.a[9]);
    c.mmfm_sp(&[8, 9]);
}

/// Play alternate animation A9 (low word) at the rate in A9's high word.
pub fn char_anim_alt_play(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[9]);
    c.a[0] = c.srl(c.a[0], 0x10);
    c.pushf(1, c.a[0]);
    c.a[9] = c.zext(c.a[9], 0);
    if c.call(char_anim_alt, 0xFF9B_B210) {
        return;
    }
    c.mmfm_sp(&[0]);
    super::play::anim_play(c);
}

pub fn frame_task_off(c: &mut Ctx) {
    c.a[0] = c.clr();
    frame_task_set(c);
}

pub fn frame_task_set(c: &mut Ctx) {
    c.st_(FRAME_TASK_ENABLE, 0, c.a[0]);
}

/// Jump to the char's entry of table A0.
pub fn char_jump(c: &mut Ctx) {
    if c.call(char_long, 0xFF9B_3F40) {
        return;
    }
    let to = c.a[0];
    super::jump_ptr(c, to);
}

/// A8 to the opponent's position.
pub fn move_to_opponent(c: &mut Ctx) {
    c.mmtm_sp(&[0, 8]);
    c.a[0] = c.ld(c.a[13] + 0x140, 1);
    c.a[8] = c.xor(c.a[8], c.a[0]);
    c.a[0] = c.xor(c.a[0], c.a[8]);
    c.a[8] = c.xor(c.a[8], c.a[0]);
    if c.call(super::animcmd::obj_copy_pos, 0xFF9B_8750) {
        return;
    }
    c.mmfm_sp(&[0, 8]);
}

/// A0 = process A0 (any id bits); a fatal lock if there is none.
pub fn process_must_exist(c: &mut Ctx) {
    let v = c.a[1];
    c.push(v);
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_find, 0xFF9B_2D60) {
        return;
    }
    if c.z() {
        c.b[0] = c.movi(4);
        if super::call_ptr(c, 0xFFB6_12D0, 0xFF9B_2DC0) {
            return;
        }
    }
    c.mmfm_sp(&[1]);
}

/// C = the object (A8) is at/below its process's ground y (ypos+10h plus
/// the field at 130h >= ground_y).
pub fn at_ground(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[2] = c.ld(a8 + 0xB0, 0);
    c.a[0] = c.ld(a8 + 0x130, 0);
    c.a[2] = c.add(c.a[2], c.a[0]);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x200, 0);
    c.cmp(c.a[2], c.a[0]);
    let lt = c.cc(crate::ctx::Cc::Lt);
    c.setc(!lt);
}

/// A0 = the opponent's hit count (390h of its process).
pub fn opp_hit_count(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x170, 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x390, 0);
}

/// facing_opponent as the opponent.
pub fn opp_facing_me(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13 + 0x140, 1);
    c.a[13] = c.ld(a13 + 0x170, 1);
    if c.call(facing_opponent, 0xFF9B_1800) {
        return;
    }
    c.mmfm_sp(&[8, 13]);
}

/// Process-stack call: freeze (1062170), scrolling stopped, 2 ticks;
/// 1062160 cleared, 2 ticks; frame task off, blitter synced, objects
/// reset.
pub fn screen_freeze_clear(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    c.st_(0x0106_2170, 1, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0105_D870, 1, c.a[0]);
    if c.call(super::camera::camera_speeds_clear, 0xFF9B_1DD0) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFF9B_1E20);
}

pub fn screen_freeze_clear_2(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2160, 0, c.a[0]);
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFF9B_1EB0);
}

pub fn screen_freeze_clear_3(c: &mut Ctx) {
    if c.call(frame_task_off, 0xFF9B_1EE0) || super::call_ptr(c, 0xFF9B_1C20, 0xFF9B_1F10) {
        return;
    }
    if c.call(super::objlist::objects_reset, 0xFF9B_1F40) {
        return;
    }
    super::pstk_ret(c, 0xFF9B_1F60);
}

/// Process-stack call: A8 falls (yvel + A10 per tick) until moving down
/// at the ground. A fighter (flags bit 1): yvel A1 (if any), rate A0,
/// per-tick routine A6 (290h), then stopped on the ground, hit count 0.
/// Else A1/A0/A6 of 16h are kept, A9 16h = no animation; then stopped.
pub fn fighter_fall(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[4] = c.ld(a8 + 0x160, 0);
    if c.btst(c.a[4], 1) {
        c.st_(a13 + 0x290, 1, c.a[6]);
        c.a[1] = c.mov(c.a[1]);
        if !c.z() {
            c.st_(a8 + 0x60, 1, c.a[1]);
        }
        if c.call(super::anim::anim_set_rate, 0xFF9B_49B0) {
            return;
        }
        return fall_sleep(c);
    }
    c.cmp(c.a[1], 0x16);
    if !c.z() {
        c.st_(a8 + 0x60, 1, c.a[1]);
    }
    c.cmp(c.a[0], 0x16);
    if !c.z() && c.call(super::anim::anim_set_rate, 0xFF9B_4CA0) {
        return;
    }
    c.cmp(c.a[6], 0x16);
    if !c.z() {
        let a13 = c.a[13];
        c.st_(a13 + 0x290, 1, c.a[6]);
    }
    fall_obj_sleep(c);
}

fn fall_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFF9B_4A00);
}

fn fall_obj_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFF9B_4D40);
}

/// yvel += A10; N: still rising.
fn fall_gravity(c: &mut Ctx) -> bool {
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x60, 1);
    c.a[0] = c.add(c.a[0], c.a[10]);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.cc(crate::ctx::Cc::Mi)
}

pub fn fighter_fall_slept(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[6] = c.ld(a13 + 0x290, 1);
    if !c.z() {
        let a10 = c.a[10];
        c.push(a10);
        if super::call_ptr(c, c.a[6], 0xFF9B_4A50) {
            return;
        }
        c.a[10] = c.pop();
    }
    if c.call(super::anim::anim_tick, 0xFF9B_4AA0) {
        return;
    }
    if fall_gravity(c) {
        return fall_sleep(c);
    }
    if c.call(at_ground, 0xFF9B_4B20) {
        return;
    }
    if !c.flag(ST_C) {
        return fall_sleep(c);
    }
    if c.call(fighter_stop, 0xFF9B_4B60) || c.call(set_on_ground, 0xFF9B_4B90) {
        return;
    }
    c.a[0] = c.clr();
    let a13 = c.a[13];
    c.stb(a13 + 0x390, c.a[0]);
    super::pstk_ret(c, 0xFF9B_4BE0);
}

pub fn fighter_fall_obj_slept(c: &mut Ctx) {
    c.cmp(c.a[9], 0x16);
    if !c.z() && c.call(super::anim::anim_tick, 0xFF9B_4DA0) {
        return;
    }
    if fall_gravity(c) {
        return fall_obj_sleep(c);
    }
    if c.call(at_ground, 0xFF9B_4E20) {
        return;
    }
    if !c.flag(ST_C) {
        return fall_obj_sleep(c);
    }
    if c.call(obj_stop, 0xFF9B_4E60) {
        return;
    }
    super::pstk_ret(c, 0xFF9B_4E80);
}

/// Process-stack call: A8 (kept at 230h) shaken A2 times by A0 (x low
/// word, y high word): out for A1 ticks, back for A1 ticks.
pub fn obj_shake(c: &mut Ctx) {
    for r in [9, 10, 11, 1] {
        c.a[12] = c.a[12].wrapping_sub(0x20);
        let (a12, v) = (c.a[12], c.a[r]);
        c.wl(a12, v);
    }
    let a13 = c.a[13];
    c.st_(a13 + 0x230, 1, c.a[8]);
    c.a[11] = c.mov(c.a[2]);
    c.a[9] = c.mov(c.a[0]);
    c.a[10] = c.mov(c.a[0]);
    c.a[9] = c.zext(c.a[9], 0);
    c.a[10] = c.srl(c.a[10], 0x10);
    shake_step(c, false, 0xFF9B_8990);
}

fn shake_step(c: &mut Ctx, back: bool, ret: u32) {
    let a13 = c.a[13];
    c.a[3] = c.ld(a13 + 0x230, 1);
    let a3 = c.a[3];
    c.a[0] = c.ld(a3 + 0x90, 0);
    c.a[0] = if back { c.sub(c.a[0], c.a[9]) } else { c.add(c.a[0], c.a[9]) };
    c.st_(a3 + 0x90, 0, c.a[0]);
    c.a[0] = c.ld(a3 + 0xB0, 0);
    c.a[0] = if back { c.sub(c.a[0], c.a[10]) } else { c.add(c.a[0], c.a[10]) };
    c.st_(a3 + 0xB0, 0, c.a[0]);
    let a12 = c.a[12];
    c.a[0] = c.ld(a12, 1);
    c.call(super::process::process_sleep, ret);
}

pub fn obj_shake_out(c: &mut Ctx) {
    shake_step(c, true, 0xFF9B_8A90);
}

pub fn obj_shake_back(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return shake_step(c, false, 0xFF9B_8990);
    }
    for r in [1, 11, 10, 9] {
        let a12 = c.a[12];
        c.a[r] = c.rl(a12);
        c.a[12] = a12.wrapping_add(0x20);
    }
    super::pstk_ret(c, 0xFF9B_8B10);
}

/// Shadow off and flags bit 5 set.
pub fn flags_no_shadow(c: &mut Ctx) {
    if c.call(flags_clr_shadow, 0xFF9B_0570) {
        return;
    }
    let a8 = c.a[8];
    c.a[14] = c.ld(a8 + 0x160, 0);
    c.a[14] = c.or(c.a[14], 0x20);
    c.st_(a8 + 0x160, 0, c.a[14]);
}

/// Process-stack call: wait while the opponent is on the ground (action
/// 610h ends it too).
pub fn wait_opp_airborne(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFF9B_0B20);
}

pub fn wait_opp_airborne_slept(c: &mut Ctx) {
    if c.call(opp_action, 0xFF9B_0B50) {
        return;
    }
    c.cmp(c.a[1], 0x610);
    if !c.z() {
        if super::call_ptr(c, 0xFF9B_1400, 0xFF9B_0BB0) {
            return;
        }
        if c.c() {
            return wait_opp_airborne(c);
        }
    }
    super::pstk_ret(c, 0xFF9B_0BE0);
}

/// Object A8's fields from 40h on (1Dh field-0 words) copied to A0;
/// A0's +20h long cleared.
pub fn obj_copy_body(c: &mut Ctx) {
    c.mmtm_sp(&[0, 8]);
    c.a[14] = c.movi(0x210);
    c.a[0] = c.add(c.a[0], 0x40);
    c.a[8] = c.add(c.a[8], 0x40);
    c.a[14] = c.srl(c.a[14], 4);
    c.a[14] = c.sub(c.a[14], 4);
    loop {
        let (a8, a0) = (c.a[8], c.a[0]);
        c.mvm(a8, a0, 0);
        let f = c.fsize(0);
        c.a[8] = a8.wrapping_add(f);
        c.a[0] = a0.wrapping_add(f);
        c.a[14] = c.a[14].wrapping_sub(1);
        if c.a[14] == 0 {
            break;
        }
    }
    c.mmfm_sp(&[0, 8]);
    c.a[14] = c.clr();
    let a0 = c.a[0];
    c.st_(a0 + 0x20, 1, c.a[14]);
}

/// Every process with id 109h held (id bit 15 set).
pub fn procs_109_hold(c: &mut Ctx) {
    c.a[0] = c.ld(PROC_ACTIVE, 1);
    loop {
        let a0 = c.a[0];
        c.a[1] = c.ld(a0 + 0x20, 0);
        c.cmp(c.a[1], 0x109);
        if c.z() && c.call(obj20_bit15_set, 0xFF9B_2960) {
            return;
        }
        let a0 = c.a[0];
        c.a[0] = c.ld(a0, 1);
        if c.z() {
            return;
        }
    }
}

/// Every held process 109h released.
pub fn procs_109_resume(c: &mut Ctx) {
    c.a[0] = c.ld(PROC_ACTIVE, 1);
    loop {
        let a0 = c.a[0];
        c.a[1] = c.ld(a0 + 0x20, 0);
        c.a[1] = c.zext(c.a[1], 0);
        c.a[1] = c.and(c.a[1], 0xFFFF_7FFF);
        c.cmp(c.a[1], 0x109);
        if c.z() && c.call(obj20_bit15_clear, 0xFF9B_2870) {
            return;
        }
        let a0 = c.a[0];
        c.a[0] = c.ld(a0, 1);
        if c.z() {
            return;
        }
    }
}

/// Bit 15 of A0's +20h word cleared / set.
pub fn obj20_bit15_clear(c: &mut Ctx) {
    let a0 = c.a[0];
    c.a[1] = c.ld(a0 + 0x20, 0);
    c.a[1] = c.and(c.a[1], 0xFFFF_7FFF);
    c.st_(a0 + 0x20, 0, c.a[1]);
}

pub fn obj20_bit15_set(c: &mut Ctx) {
    let a0 = c.a[0];
    c.a[1] = c.ld(a0 + 0x20, 0);
    c.a[1] = c.or(c.a[1], 0x8000);
    c.st_(a0 + 0x20, 0, c.a[1]);
}

/// A5's place from the screen to the world (+ scroll x, shake y).
pub fn obj_to_screen_a5(c: &mut Ctx) {
    a5_shift(c, false);
}

/// A5's place from the world to the screen.
pub fn obj_a5_to_screen(c: &mut Ctx) {
    a5_shift(c, true);
}

fn a5_shift(c: &mut Ctx, sub: bool) {
    c.mmtm_sp(&[0, 1, 2, 3]);
    let a5 = c.a[5];
    c.a[0] = c.ld(a5 + 0x90, 0);
    c.a[1] = c.ld(a5 + 0xB0, 0);
    c.a[2] = c.ld(0x0105_DAE0, 0);
    c.a[3] = c.ld(0x0105_D8A0, 0);
    if sub {
        c.a[0] = c.sub(c.a[0], c.a[2]);
        c.a[1] = c.sub(c.a[1], c.a[3]);
    } else {
        c.a[0] = c.add(c.a[0], c.a[2]);
        c.a[1] = c.add(c.a[1], c.a[3]);
    }
    c.st_(a5 + 0x90, 0, c.a[0]);
    c.st_(a5 + 0xB0, 0, c.a[1]);
    c.mmfm_sp(&[0, 1, 2, 3]);
}

/// A0, A1 = A5's screen place.
pub fn obj_a5_screen_xy(c: &mut Ctx) {
    c.mmtm_sp(&[2, 3]);
    let a5 = c.a[5];
    c.a[0] = c.ld(a5 + 0x90, 0);
    c.a[1] = c.ld(a5 + 0xB0, 0);
    c.a[2] = c.ld(0x0105_DAE0, 0);
    c.a[3] = c.ld(0x0105_D8A0, 0);
    c.a[0] = c.sub(c.a[0], c.a[2]);
    c.a[1] = c.sub(c.a[1], c.a[3]);
    c.mmfm_sp(&[2, 3]);
}

/// World bounds -500h..500h.
pub fn world_bounds_wide(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_FB00);
    c.st_(0x0105_F480, 0, c.a[0]);
    c.a[0] = c.neg(c.a[0]);
    c.st_(0x0105_F490, 0, c.a[0]);
}

/// A1 = the stage's background descriptor (stage_bg_table).
pub fn stage_desc(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_2260, 0);
    c.a[1] = c.sll(c.a[1], 5);
    c.a[1] = c.add(c.a[1], 0xFF95_01F0);
    let a1 = c.a[1];
    c.a[1] = c.ld(a1, 1);
}

pub fn jump_hit_stamp(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2CB0);
    stamp_frame(c);
}

/// The opponent placed at A8.
pub fn opp_to_me(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x140, 1);
    super::jump_ptr(c, 0xFF9B_CD40);
}

/// obj_copy_pos with A1 as the target (A8 kept).
pub fn obj_copy_pos_a1(c: &mut Ctx) {
    let a8 = c.a[8];
    c.push(a8);
    c.a[8] = c.mov(c.a[1]);
    if super::call_ptr(c, 0xFF9B_CD40, 0xFF9B_CD10) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// The palette of image A0 made temporary.
pub fn obj_palette_of_img(c: &mut Ctx) {
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x70, 1);
    super::jump_ptr(c, 0xFFB0_4290);
}

/// A5 = the nearer edge distance.
pub fn edge_dist_min(c: &mut Ctx) {
    if c.call(super::input::edge_distances, 0xFF9B_0CE0) {
        return;
    }
    c.cmp(c.a[5], c.a[6]);
    if !c.c() {
        c.a[5] = c.mov(c.a[6]);
    }
}

/// A0's opponent object and process = A13's.
pub fn copy_opp_to_a0(c: &mut Ctx) {
    let (a0, a13) = (c.a[0], c.a[13]);
    c.mvm(a13 + 0x140, a0 + 0x140, 1);
    c.mvm(a13 + 0x170, a0 + 0x170, 1);
}

/// Animation command: palette FFBD9920's (FF9AE790 with flags bit 6)
/// made temporary.
pub fn ascr_palette_flag6(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFBD_9920);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x70, 1);
    let a8 = c.a[8];
    c.a[14] = c.ld(a8 + 0x160, 0);
    if c.btst(c.a[14], 6) {
        c.a[0] = c.movi(0xFF9A_E790);
    }
    c.call(super::animcmd::palette_temp, 0xFF9A_E780);
}

pub fn flags_set_8(c: &mut Ctx) {
    flags_or(c, 8)
}

/// C = the opponent's action is 507h.
pub fn opp_jump_kicked(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[1] = c.ld(a13 + 0x170, 1);
    let a1 = c.a[1];
    c.a[1] = c.ld(a1 + 0x1F0, 0);
    c.cmp(c.a[1], 0x507);
    let eq = c.z();
    c.setc(eq);
}

/// Process-stack call: the opponent shaken (as obj_shake).
pub fn opp_shake(c: &mut Ctx) {
    for r in [9, 10, 11, 1] {
        c.a[12] = c.a[12].wrapping_sub(0x20);
        let (a12, v) = (c.a[12], c.a[r]);
        c.wl(a12, v);
    }
    let a13 = c.a[13];
    c.mvm(a13 + 0x140, a13 + 0x230, 1);
    c.a[11] = c.mov(c.a[2]);
    c.a[9] = c.mov(c.a[0]);
    c.a[10] = c.mov(c.a[0]);
    c.a[9] = c.zext(c.a[9], 0);
    c.a[10] = c.srl(c.a[10], 0x10);
    shake_step(c, false, 0xFF9B_8990);
}

/// char_long for the opponent.
pub fn opp_char_long(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13 + 0x140, 1);
    c.a[13] = c.ld(a13 + 0x170, 1);
    if c.call(char_long, 0xFF9B_9490) {
        return;
    }
    c.mmfm_sp(&[8, 13]);
}

/// opp_to_me, then the opponent flipped.
pub fn opp_to_me_flip(c: &mut Ctx) {
    c.push(c.a[8]);
    if super::call_ptr(c, 0xFF9B_8660, 0xFF9B_85E0) {
        return;
    }
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    if super::call_ptr(c, 0xFF9B_C6F0, 0xFF9B_8630) {
        return;
    }
    c.a[8] = c.pop();
}

fn attached_call(c: &mut Ctx) {
    c.push(c.a[8]);
    c.a[8] = c.ld(c.a[13] + 0x190, 1);
    if super::call_ptr(c, c.a[14], 0xFF9B_06E0) {
        return;
    }
    c.a[8] = c.pop();
}

/// flags_no_shadow on the attached object.
pub fn attached_no_shadow(c: &mut Ctx) {
    c.a[14] = c.movi(0xFF9B_0550);
    attached_call(c);
}

/// flags_clr_20 on the attached object.
pub fn attached_flags_clr_20(c: &mut Ctx) {
    c.a[14] = c.movi(0xFF9B_05D0);
    attached_call(c);
}

/// The object's bottom put on the floor.
pub fn obj_to_floor(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_D380, 0xFF9B_CA90) {
        return;
    }
    c.a[0] = c.ld(super::sym::FLOOR_Y, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    let a = c.a[8] + 0xB0;
    c.a[1] = c.ld(a, 0);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.st_(a, 0, c.a[1]);
}

/// A0 kept if edge_distances gives A6 > A5, else negated.
pub fn dir_from_far_wall(c: &mut Ctx) {
    c.push(c.a[0]);
    if super::call_ptr(c, 0xFF9B_0D20, 0xFF9B_0F30) {
        return;
    }
    c.a[0] = c.pop();
    c.cmp(c.a[6], c.a[5]);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[0] = c.neg(c.a[0]);
    }
}

/// damage_obj A0 to the opponent (B0 0).
pub fn damage_opponent(c: &mut Ctx) {
    c.mmtm_sp(&[8, 10]);
    c.a[10] = c.mov(c.a[0]);
    c.a[8] = c.ld(c.a[13] + 0x140, 1);
    c.b[0] = c.clr();
    if super::call_ptr(c, 0xFF9B_2B50, 0xFF9B_2B20) {
        return;
    }
    c.mmfm_sp(&[8, 10]);
}

/// opp_nudge by A0 = y:x (x low word).
pub fn opp_nudge_xy(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.zext(c.a[0], 0);
    c.a[1] = c.srl(c.a[1], 0x10);
    super::jump_ptr(c, 0xFF9B_8EA0);
}
