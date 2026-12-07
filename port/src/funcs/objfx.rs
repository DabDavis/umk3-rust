//! Object helpers used by effects: the non-fighter animation stepper
//! (anim_step_b) and its process-stack player (anim_play_b), aligning
//! one object to another, facing-relative x speed, palettes, x flip.

use super::anim::anim_set_rate;
use super::image::{obj_redraw_parts, obj_set_image};
use super::obj::{obj_nudge, obj_palette_release};
use super::palette::palette_get;
use super::process::process_sleep;
use crate::ctx::{Cc, Ctx, ST_N};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9B_C0F0, anim_step_b),
    f!(0xFF9B_BDE0, anim_play_b),
    f!(0xFF9B_BE60, anim_play_b_slept),
    f!(0xFF9B_BEE0, anim_play_b_done),
    f!(0xFF9B_5290, obj_align_to),
    f!(0xFFB1_0930, align_nudge),
    f!(0xFFAB_5390, set_xvel_forward),
    f!(0xFF9B_7690, obj_set_palette),
    f!(0xFF9B_C870, obj_flip_x_parts),
    f!(0xFFAA_7770, proj_cb_stryker_db_hp),
    f!(0xFF9B_2610, obj_center_at_x),
    f!(0xFF9B_25F0, obj_center_x),
];

const FATAL_MK_LOCK: u32 = 0xFFB6_12D0;

const OBJ_XVEL: u32 = 0x40;
const OBJ_XPOS_HI: u32 = 0x90;
const OBJ_YPOS_HI: u32 = 0xB0;
const OBJ_OFLAGS: u32 = 0xF0;
const OBJ_PALETTE: u32 = 0x140;
const OBJ_BLIT_PARTS: u32 = 0x1A0;

pub(crate) fn push12(c: &mut Ctx, v: u32) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let a = c.a[12];
    c.wl(a, v);
}
pub(crate) fn pop12(c: &mut Ctx) -> u32 {
    let a = c.a[12];
    c.a[12] = a.wrapping_add(0x20);
    c.rl(a)
}

/// GETPC A7 at `at`, ADDI 60h, A7 pushed on the process stack: the
/// caller's resume point (`at` + 70h) for a process-stack call.
pub(crate) fn getpc_push(c: &mut Ctx, at: u32) {
    c.a[7] = c.add(at.wrapping_add(0x10), 0x60);
    let a7 = c.a[7];
    push12(c, a7);
}

/// Step A8's A9 script (for objects that are not fighters). Script longs:
/// an image (negative) is shown; 0 ends (Z); 2xxxxh sets oflags' flip
/// bits (4-5) from its low word; 1 jumps to the next long. After an
/// image: C set if the script ends with it, A9 past a jump that follows.
pub fn anim_step_b(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[4] = c.ld(a8.wrapping_add(OBJ_OFLAGS), 0);
    // true: at loc_FF9BC110 (read the next long); false: at loc_FF9BC130
    let mut read = true;
    loop {
        if read {
            c.a[1] = c.ld(c.a[9], 1);
            c.a[9] = c.a[9].wrapping_add(0x20);
            if c.flag(ST_N) {
                break;
            }
        }
        if c.z() {
            return;
        }
        c.a[0] = c.movi(0x2_0000);
        c.cmpxy(c.a[1], c.a[0]);
        if !c.z() {
            return after_image(c, false);
        }
        c.a[4] = c.and(c.a[4], 0xFFFF_FFCF);
        c.a[1] = c.sll(c.a[1], 0x10);
        c.a[1] = c.srl(c.a[1], 0x10);
        c.a[4] = c.or(c.a[4], c.a[1]);
        c.a[1] = c.ld(c.a[9], 1);
        if c.cc(Cc::P) {
            c.cmp(c.a[1], 1);
            if !c.z() {
                read = false;
                continue;
            }
            c.a[9] = c.ld(c.a[9].wrapping_add(0x20), 1);
            read = true;
            continue;
        }
        c.a[9] = c.add(c.a[9], 0x20);
        break;
    }
    after_image(c, true)
}

fn after_image(c: &mut Ctx, show: bool) {
    if show {
        if c.call(obj_set_image, 0xFF9B_C2D0) {
            return;
        }
        c.a[1] = c.ld(c.a[9], 1);
        if c.flag(ST_N) {
            c.setc(false);
            return;
        }
    }
    c.cmp(c.a[1], 0);
    if c.z() {
        c.setc(true);
        return;
    }
    c.cmp(c.a[1], 1);
    if c.z() {
        c.a[9] = c.ld(c.a[9].wrapping_add(0x20), 1);
    }
    c.setc(false);
}

/// A process-stack call: step A8's A9 script with anim_step_b every A0
/// frames; when it ends, one more sleep of A0 frames, then back.
pub fn anim_play_b(c: &mut Ctx) {
    let a0 = c.a[0];
    push12(c, a0);
    anim_play_b_slept(c);
}

pub fn anim_play_b_slept(c: &mut Ctx) {
    if c.call(anim_step_b, 0xFF9B_BE10) {
        return;
    }
    if c.z() {
        c.a[0] = pop12(c);
        c.a[9] = c.add(c.a[9], 0x20);
        c.call(process_sleep, 0xFF9B_BEE0);
        return;
    }
    let a12 = c.a[12];
    c.a[0] = c.ld(a12, 1);
    c.call(process_sleep, 0xFF9B_BE60);
}

pub fn anim_play_b_done(c: &mut Ctx) {
    let r = pop12(c);
    c.a[7] = 0xFF9B_BF10;
    c.jump = Some(r);
}

/// A0 takes A1's position and facing, less A0's first blit part's
/// offset (mirrored by the flip bits).
pub fn obj_align_to(c: &mut Ctx) {
    let (a0, a1) = (c.a[0], c.a[1]);
    c.mvm(a1.wrapping_add(OBJ_XPOS_HI), a0.wrapping_add(OBJ_XPOS_HI), 0);
    c.mvm(a1.wrapping_add(OBJ_YPOS_HI), a0.wrapping_add(OBJ_YPOS_HI), 0);
    c.a[5] = c.ld(a1.wrapping_add(OBJ_OFLAGS), 0);
    c.a[5] = c.and(c.a[5], 0x10);
    c.a[4] = c.ld(a0.wrapping_add(OBJ_OFLAGS), 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFEF);
    c.a[4] = c.or(c.a[4], c.a[5]);
    c.st_(a0.wrapping_add(OBJ_OFLAGS), 0, c.a[4]);
    c.a[1] = c.ld(a0.wrapping_add(OBJ_BLIT_PARTS), 1);
    let a1 = c.a[1];
    c.a[2] = c.ld(a1.wrapping_add(0x20), 0);
    c.a[3] = c.ld(a1.wrapping_add(0x30), 0);
    c.a[6] = c.ld(a1, 1);
    if c.btst(c.a[4], 4) {
        c.a[2] = c.neg(c.a[2]);
        c.a[6] = c.zext(c.a[6], 0);
        c.a[2] = c.addxy(c.a[6], c.a[2]);
    }
    if c.btst(c.a[4], 5) {
        c.a[3] = c.neg(c.a[3]);
    }
    c.a[1] = c.ld(a0.wrapping_add(OBJ_XPOS_HI), 0);
    c.a[1] = c.sub(c.a[1], c.a[2]);
    c.st_(a0.wrapping_add(OBJ_XPOS_HI), 0, c.a[1]);
    c.a[1] = c.ld(a0.wrapping_add(OBJ_YPOS_HI), 0);
    c.a[1] = c.sub(c.a[1], c.a[3]);
    c.st_(a0.wrapping_add(OBJ_YPOS_HI), 0, c.a[1]);
}

/// A8 aligned to A11, then nudged by A0 (y in the high word).
pub fn align_nudge(c: &mut Ctx) {
    c.a[7] = c.mov(c.a[0]);
    c.a[1] = c.mov(c.a[11]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_align_to, 0xFFB1_0990) {
        return;
    }
    c.a[0] = c.mov(c.a[7]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.sext(c.a[0], 0);
    c.a[1] = c.sra(c.a[1], 0x10);
    obj_nudge(c);
}

/// x speed A0 toward where A8 faces; animation rate A1.
pub fn set_xvel_forward(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[4] = c.ld(a8.wrapping_add(OBJ_OFLAGS), 0);
    if c.btst(c.a[4], 4) {
        c.a[0] = c.neg(c.a[0]);
    }
    c.st_(a8.wrapping_add(OBJ_XVEL), 1, c.a[0]);
    c.a[0] = c.mov(c.a[1]);
    anim_set_rate(c);
}

/// A8's palette released and A0 taken instead (A0 kept).
pub fn obj_set_palette(c: &mut Ctx) {
    let a0 = c.a[0];
    c.push(a0);
    c.push(a0);
    c.a[0] = c.mov(c.a[8]);
    if c.call(obj_palette_release, 0xFF9B_76F0) {
        return;
    }
    c.mmfm_sp(&[0]);
    if c.call(palette_get, 0xFF9B_7740) {
        return;
    }
    if c.z() {
        c.b[0] = c.movi(7);
        c.push(0xFF9B_77A0);
        c.jump = Some(FATAL_MK_LOCK);
        return;
    }
    let a8 = c.a[8];
    c.st_(a8.wrapping_add(OBJ_PALETTE), 0, c.a[0]);
    c.mmfm_sp(&[0]);
}

/// Flip A8 in x and redraw its parts.
pub fn obj_flip_x_parts(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[4] = c.ld(a8.wrapping_add(OBJ_OFLAGS), 0);
    c.a[4] = c.xor(c.a[4], 0x10);
    c.st_(a8.wrapping_add(OBJ_OFLAGS), 0, c.a[4]);
    c.a[1] = c.ld(a8.wrapping_add(OBJ_BLIT_PARTS), 1);
    c.call(obj_redraw_parts, 0xFF9B_C930);
}

/// Stryker's grenade: gravity 6000h.
pub fn proj_cb_stryker_db_hp(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], 0x6000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
}

/// A8 centred on x A0 (half its width +120h left).
pub fn obj_center_at_x(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x120, 0);
    c.a[1] = c.srl(c.a[1], 1);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0x90, 0, c.a[0]);
}

/// A8 centred on the screen (x C7h).
pub fn obj_center_x(c: &mut Ctx) {
    c.a[0] = c.movi(0xC7);
    obj_center_at_x(c);
}
