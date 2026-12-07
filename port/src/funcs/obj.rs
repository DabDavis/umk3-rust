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
