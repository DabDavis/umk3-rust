//! The animation script's commands (FF9BA890-FF9BB0F0): anim_step jumps
//! to one through its table for a long 1-0Fh; most do their work and
//! step on.

use super::anim::{anim_set_frame, anim_step};
use super::create::proc_obj_create;
use super::obj::{obj_flip_x, obj_nudge};
use super::objfx::obj_set_palette;
use super::objlist::obj_insert;
use super::sound::{char_sound, sound_call};
use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9B_AF50, anim_cmd_goto),
    f!(0xFF9B_AF80, anim_cmd_flip_x),
    f!(0xFF9B_AFC0, anim_cmd_nudge_x),
    f!(0xFF9B_B030, anim_cmd_nudge),
    f!(0xFF9B_B0A0, anim_cmd_last_frame),
    f!(0xFF9B_AF10, anim_cmd_call),
    f!(0xFF9B_AF30, anim_cmd_called),
    f!(0xFF9B_AEB0, anim_cmd_sound),
    f!(0xFF9B_AE20, anim_cmd_if_char),
    f!(0xFF9B_ADE0, anim_cmd_flip_y),
    f!(0xFF9B_AC90, anim_cmd_at_opp),
    f!(0xFF9B_A9C0, anim_cmd_spawn_obj),
    f!(0xFF9B_AB80, anim_cmd_attached),
    f!(0xFF9B_ABB0, attached_anim_step),
    f!(0xFF9B_A940, anim_cmd_palette),
    f!(0xFF9B_A8E0, anim_cmd_attached_end),
    f!(0xFF9B_A890, anim_cmd_char_sound),
    f!(0xFF9B_C7B0, obj_flip_y),
    f!(0xFF9B_CD40, obj_copy_pos),
    f!(0xFFB0_4290, palette_temp),
    f!(0xFFAE_B7B0, attached_follow),
    f!(0xFF95_A530, stage_anim_obj_proc),
    f!(0xFF95_A5C0, stage_anim_obj_played),
    f!(0xFFB3_A240, char_case_inline),
];

const OBJ_XPOS: u32 = 0x80;
const OBJ_XPOS_HI: u32 = 0x90;
const OBJ_YPOS: u32 = 0xA0;
const OBJ_YPOS_HI: u32 = 0xB0;
const OBJ_OFLAGS: u32 = 0xF0;
const OBJ_FLAGS: u32 = 0x160;
const OBJ_BLIT_PARTS: u32 = 0x1A0;
const OBJ_FRAME: u32 = 0x1D0;
const OBJ_CHAR: u32 = 0x1F0;
const PROC_OPP_OBJ: u32 = 0x140;
const PROC_ATTACHED: u32 = 0x190;

/// MOVE *A9+,A0,f.
fn arg(c: &mut Ctx, f: u32) -> u32 {
    let v = c.ld(c.a[9], f);
    c.a[9] = c.a[9].wrapping_add(c.fsize(f));
    v
}

pub fn anim_cmd_goto(c: &mut Ctx) {
    c.a[9] = c.ld(c.a[9], 1);
    anim_step(c);
}

pub fn anim_cmd_flip_x(c: &mut Ctx) {
    if c.call(obj_flip_x, 0xFF9B_AFA0) {
        return;
    }
    anim_step(c);
}

pub fn anim_cmd_nudge_x(c: &mut Ctx) {
    c.a[0] = arg(c, 0);
    c.a[1] = c.clr();
    if c.call(obj_nudge, 0xFF9B_B010) {
        return;
    }
    anim_step(c);
}

pub fn anim_cmd_nudge(c: &mut Ctx) {
    c.a[0] = arg(c, 0);
    c.a[1] = arg(c, 0);
    if c.call(obj_nudge, 0xFF9B_B080) {
        return;
    }
    anim_step(c);
}

/// Show the frame and stop here (C).
pub fn anim_cmd_last_frame(c: &mut Ctx) {
    c.a[0] = arg(c, 1);
    if c.call(anim_set_frame, 0xFF9B_B0D0) {
        return;
    }
    c.a[9] = c.mov(c.a[9]);
    c.setc(true);
}

/// Call a script routine (ROM), then step on.
pub fn anim_cmd_call(c: &mut Ctx) {
    c.a[0] = arg(c, 1);
    c.push(0xFF9B_AF30);
    c.jump = Some(c.a[0]);
}

pub fn anim_cmd_called(c: &mut Ctx) {
    anim_step(c);
}

pub fn anim_cmd_sound(c: &mut Ctx) {
    c.a[0] = arg(c, 1);
    if c.call(sound_call, 0xFF9B_AEF0) {
        return;
    }
    anim_step(c);
}

/// Goto if A8's char is the argument, else skip the target.
pub fn anim_cmd_if_char(c: &mut Ctx) {
    c.a[0] = arg(c, 1);
    let a8 = c.a[8];
    c.a[1] = c.ld(a8 + OBJ_CHAR, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.z() {
        return anim_cmd_goto(c);
    }
    c.a[9] = c.add(c.a[9], 0x20);
    anim_step(c);
}

pub fn anim_cmd_flip_y(c: &mut Ctx) {
    if c.call(obj_flip_y, 0xFF9B_AE00) {
        return;
    }
    anim_step(c);
}

/// A8 placed at the opponent's position plus (x facing-relative, y).
pub fn anim_cmd_at_opp(c: &mut Ctx) {
    c.a[0] = arg(c, 0);
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[1] = c.ld(a8 + OBJ_OFLAGS, 0);
    if c.btst(c.a[1], 4) {
        c.a[0] = c.neg(c.a[0]);
    }
    c.a[1] = c.ld(a13 + PROC_OPP_OBJ, 1);
    let a1 = c.a[1];
    c.a[3] = c.ld(a1 + OBJ_XPOS_HI, 0);
    c.a[3] = c.add(c.a[3], c.a[0]);
    c.st_(a8 + OBJ_XPOS_HI, 0, c.a[3]);
    c.a[0] = arg(c, 0);
    c.a[3] = c.ld(a1 + OBJ_YPOS_HI, 0);
    c.a[3] = c.add(c.a[3], c.a[0]);
    c.st_(a8 + OBJ_YPOS_HI, 0, c.a[3]);
    anim_step(c);
}

/// An attached object (proc_obj_create from the parts list at A9, z 51h,
/// A8's char and position) shown; A13's attached_obj.
pub fn anim_cmd_spawn_obj(c: &mut Ctx) {
    let a8 = c.a[8];
    c.push(a8);
    if c.call(proc_obj_create, 0xFF9B_AA00) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    let a10 = c.a[10];
    c.st_(a10 + 0x20, 1, c.a[0]);
    c.mmfm_sp(&[8]);
    c.a[0] = arg(c, 1);
    let (a8, a13) = (c.a[8], c.a[13]);
    c.mvm(a8 + OBJ_CHAR, a10 + OBJ_CHAR, 0);
    c.st_(a13 + PROC_ATTACHED, 1, a10);
    c.a[0] = c.movi(0x51);
    c.st_(a10 + 0xC0, 1, 0x51);
    c.a[0] = c.mov(a10);
    if c.call(obj_copy_pos, 0xFF9B_AB30) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(obj_insert, 0xFF9B_AB70) {
        return;
    }
    anim_step(c);
}

pub fn anim_cmd_attached(c: &mut Ctx) {
    if c.call(attached_anim_step, 0xFF9B_ABA0) {
        return;
    }
    anim_step(c);
}

/// The attached object follows A8 and steps its own script (A9).
pub fn attached_anim_step(c: &mut Ctx) {
    let a8 = c.a[8];
    c.push(a8);
    let a13 = c.a[13];
    c.a[10] = c.ld(a13 + PROC_ATTACHED, 1);
    c.a[0] = c.mov(c.a[10]);
    if c.call(obj_copy_pos, 0xFF9B_AC20) {
        return;
    }
    c.a[8] = c.mov(c.a[10]);
    if c.call(anim_step, 0xFF9B_AC60) {
        return;
    }
    c.mmfm_sp(&[8]);
}

/// A temporary palette: the palette of the frame the script points at.
pub fn anim_cmd_palette(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 1);
    c.a[0] = c.ld(c.a[0], 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x70, 1);
    if c.call(palette_temp, 0xFF9B_A9B0) {
        return;
    }
    anim_step(c);
}

/// The attached object steps once more; this script stops (A0 1, C clear).
pub fn anim_cmd_attached_end(c: &mut Ctx) {
    if c.call(attached_anim_step, 0xFF9B_A900) {
        return;
    }
    c.a[0] = c.movk(1);
    c.a[0] = c.mov(c.a[0]);
    c.setc(false);
}

pub fn anim_cmd_char_sound(c: &mut Ctx) {
    c.a[0] = arg(c, 0);
    if c.call(char_sound, 0xFF9B_A8D0) {
        return;
    }
    anim_step(c);
}

/// Flip A8 in y and redraw its frame.
pub fn obj_flip_y(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[4] = c.ld(a8 + OBJ_OFLAGS, 0);
    c.a[4] = c.xor(c.a[4], 0x20);
    c.st_(a8 + OBJ_OFLAGS, 0, c.a[4]);
    c.a[0] = c.ld(a8 + OBJ_FRAME, 1);
    anim_set_frame(c);
}

/// A0 at A8's position, facing as A8. Objects with parts (flags bit 1)
/// are flipped with obj_flip_x; others have their flip bit toggled and
/// their position moved by their image's offset.
pub fn obj_copy_pos(c: &mut Ctx) {
    let (a0, a8) = (c.a[0], c.a[8]);
    c.mvm(a8 + OBJ_XPOS, a0 + OBJ_XPOS, 1);
    c.mvm(a8 + OBJ_YPOS, a0 + OBJ_YPOS, 1);
    c.a[1] = c.ld(a8 + OBJ_OFLAGS, 0);
    c.a[2] = c.ld(a0 + OBJ_OFLAGS, 0);
    c.a[3] = c.ld(a0 + OBJ_FLAGS, 0);
    if c.btst(c.a[3], 1) {
        c.a[1] = c.and(c.a[1], 0x10);
        c.a[2] = c.and(c.a[2], 0x10);
        c.cmp(c.a[2], c.a[1]);
        if c.z() {
            return;
        }
        c.mmtm_sp(&[0, 8]);
        c.a[8] = c.mov(a0);
        if c.call(obj_flip_x, 0xFF9B_CEF0) {
            return;
        }
        c.mmfm_sp(&[0, 8]);
        return;
    }
    c.a[1] = c.and(c.a[1], 0x10);
    c.a[2] = c.and(c.a[2], 0x10);
    c.cmp(c.a[2], c.a[1]);
    if !c.z() {
        c.a[2] = c.ld(a0 + OBJ_OFLAGS, 0);
        c.a[2] = c.xor(c.a[2], 0x10);
        c.st_(a0 + OBJ_OFLAGS, 0, c.a[2]);
    }
    c.a[1] = c.ld(a0 + OBJ_BLIT_PARTS, 1);
    let a1 = c.a[1];
    c.a[3] = c.ld(a1 + 0x20, 0);
    c.a[4] = c.ld(a1 + 0x30, 0);
    c.a[5] = c.ld(a0 + OBJ_XPOS_HI, 0);
    c.a[6] = c.ld(a0 + OBJ_YPOS_HI, 0);
    c.a[2] = c.ld(a0 + OBJ_OFLAGS, 0);
    if c.btst(c.a[2], 4) {
        c.a[3] = c.neg(c.a[3]);
        c.a[1] = c.ld(a1, 0);
        c.a[5] = c.sub(c.a[5], c.a[1]);
    }
    if c.btst(c.a[2], 5) {
        c.a[4] = c.neg(c.a[4]);
    }
    c.a[5] = c.sub(c.a[5], c.a[3]);
    c.a[6] = c.sub(c.a[6], c.a[4]);
    let (a5, a6) = (c.a[5], c.a[6]);
    c.st_(a0 + OBJ_XPOS_HI, 0, a5);
    c.st_(a0 + OBJ_YPOS_HI, 0, a6);
}

/// obj_set_palette, marked temporary (A13+210h bit 5).
pub fn palette_temp(c: &mut Ctx) {
    if c.call(obj_set_palette, 0xFFB0_42C0) {
        return;
    }
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x210, 0);
    c.a[0] = c.or(c.a[0], 0x20);
    c.st_(a13 + 0x210, 0, c.a[0]);
}

/// The attached object (if any) moves with A8.
pub fn attached_follow(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[0] = c.ld(a13 + PROC_ATTACHED, 1);
    if c.z() {
        return;
    }
    let a0 = c.a[0];
    c.mvm(a8 + 0x40, a0 + 0x40, 1);
    c.mvm(a8 + 0x60, a0 + 0x60, 1);
    obj_copy_pos(c);
}

/// A process: a stage object playing its script (A9, every A10 frames)
/// forever.
pub fn stage_anim_obj_proc(c: &mut Ctx) {
    c.a[11] = c.mov(c.a[9]);
    c.a[0] = c.mov(c.a[10]);
    super::objfx::getpc_push(c, 0xFF95_A550);
    super::objfx::anim_play_b(c);
}

pub fn stage_anim_obj_played(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[11]);
    stage_anim_obj_proc(c);
}

/// CALLed with an inline table after the call: Motaro (18h) and Kahn
/// (19h) go to their own table's entry for the word there; others jump
/// past the table (+10h).
pub fn char_case_inline(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    let a8 = c.a[8];
    c.a[1] = c.ld(a8 + OBJ_CHAR, 0);
    c.cmp(c.a[1], 0x18);
    if c.z() {
        c.a[1] = c.movi(0xFFB1_3E30);
    } else {
        c.cmp(c.a[1], 0x19);
        if !c.z() {
            c.a[0] = c.add(c.a[0], 0x10);
            c.jump = Some(c.a[0]);
            return;
        }
        c.a[1] = c.movi(0xFFB1_3BD0);
    }
    c.a[0] = c.ld(c.a[0], 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 1);
    c.jump = Some(c.a[0]);
}
