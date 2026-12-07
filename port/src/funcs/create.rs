//! Object creation (FF9B2E60-FF9B3C10): an object from a free block, its
//! image (blit parts), palette, flags and position.

use super::anim::anim_set_frame;
use super::obj::{flags_set_1, obj_set_xy};
use super::objlist::obj_alloc;
use super::palette::{palette_get, palette_get_bg};
use super::process::process_create;
use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9B_2E60, obj_create_image_pal),
    f!(0xFF9B_2F50, obj_create_image_nopal),
    f!(0xFF9B_2FA0, obj_create_at),
    f!(0xFF9B_3030, obj_create_xy),
    f!(0xFF9B_30A0, obj_create_flag1),
    f!(0xFF9B_30E0, obj_create),
    f!(0xFF9B_3120, obj_create_nopal),
    f!(0xFF9B_31A0, stage_obj_alloc),
    f!(0xFF9B_3440, proc_obj_create),
    f!(0xFF9B_3A90, obj_create_parts),
    f!(0xFF9B_3C10, obj_alloc_image),
    f!(0xFF9B_2370, box_obj_create),
];

const FATAL_MK_LOCK: u32 = 0xFFB6_12D0;
/// Palette pointers above this are palettes; below, A6 names it.
const ROM_CODE: u32 = 0xFF80_0000;
const PROC_OBJ_IDLE: u32 = 0xFF9B_36A0;

const OBJ_Z: u32 = 0xC0;
const OBJ_OFLAGS: u32 = 0xF0;
const OBJ_SIZE: u32 = 0x100;
const OBJ_IMAGE: u32 = 0x120;
const OBJ_PALETTE: u32 = 0x140;
const OBJ_FLAGS: u32 = 0x160;
const OBJ_BLIT_PARTS: u32 = 0x1A0;

/// obj_alloc, or the "out of objects" lockup (B0 = code).
fn alloc(c: &mut Ctx, ret: u32, code: u32) -> bool {
    c.call(obj_alloc, ret);
    if c.z() {
        c.b[0] = c.movi(code);
        c.push(ret.wrapping_add(0x60));
        c.jump = Some(FATAL_MK_LOCK);
        return false;
    }
    c.a[8] = c.mov(c.a[0]);
    true
}

/// A5 = image header; A7 nonzero: take a palette (the image's, at A5+70h,
/// or A6's when that is not a ROM pointer). A8 = the object, z 0, oflags
/// from the header plus 8000h.
pub fn obj_alloc_image(c: &mut Ctx) {
    if !alloc(c, 0xFF9B_3C40, 6) {
        return;
    }
    c.a[7] = c.mov(c.a[7]);
    if !c.z() {
        c.a[0] = c.ld(c.a[5].wrapping_add(0x70), 1);
        c.cmp(c.a[0], ROM_CODE);
        if !c.cc(Cc::Hi) {
            c.a[0] = c.mov(c.a[6]);
        }
        c.call(palette_get, 0xFF9B_3D70);
        if c.z() {
            c.a[0] = c.mov(c.a[0]);
        }
        let a8 = c.a[8];
        c.st_(a8.wrapping_add(OBJ_PALETTE), 0, c.a[0]);
    }
    image_header(c);
}

/// z 0, oflags from the image header.
fn image_header(c: &mut Ctx) {
    let (a5, a8) = (c.a[5], c.a[8]);
    c.a[0] = c.clr();
    c.st_(a8.wrapping_add(OBJ_Z), 1, c.a[0]);
    c.a[4] = c.ld(a5.wrapping_add(0x60), 0);
    c.a[4] = c.or(c.a[4], 0x8000);
    c.st_(a8.wrapping_add(OBJ_OFLAGS), 0, c.a[4]);
}

/// The image: blit parts A5, size and image from the header.
fn set_parts(c: &mut Ctx) {
    let (a5, a8) = (c.a[5], c.a[8]);
    c.st_(a8.wrapping_add(OBJ_BLIT_PARTS), 1, a5);
    c.mvm(a5.wrapping_add(0x40), a8.wrapping_add(OBJ_SIZE), 1);
    c.mvm(a5, a8.wrapping_add(OBJ_IMAGE), 1);
}

/// oflags: low 4 bits cleared, 8002h set.
fn oflags_8002(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[14] = c.ld(a8.wrapping_add(OBJ_OFLAGS), 0);
    c.a[14] = c.and(c.a[14], 0xFFF0);
    c.a[14] = c.or(c.a[14], 0x8002);
    c.st_(a8.wrapping_add(OBJ_OFLAGS), 0, c.a[14]);
}

fn create_image(c: &mut Ctx, pal: bool, ret: u32) {
    let a7 = c.a[7];
    c.push(a7);
    c.a[7] = if pal { c.movk(1) } else { c.clr() };
    if c.call(obj_alloc_image, ret) {
        return;
    }
    c.mmfm_sp(&[7]);
    set_parts(c);
}

pub fn obj_create_image_pal(c: &mut Ctx) {
    create_image(c, true, 0xFF9B_2EA0);
}

pub fn obj_create_image_nopal(c: &mut Ctx) {
    create_image(c, false, 0xFF9B_2F90);
}

/// A5 = image: a new object with its palette.
pub fn obj_create(c: &mut Ctx) {
    if c.call(obj_create_image_pal, 0xFF9B_3100) {
        return;
    }
    oflags_8002(c);
}

pub fn obj_create_nopal(c: &mut Ctx) {
    if c.call(obj_create_image_nopal, 0xFF9B_3140) {
        return;
    }
    oflags_8002(c);
}

/// obj_create, at A4 (xy), flags bit 0 set.
pub fn obj_create_at(c: &mut Ctx) {
    if !create_xy(c, 0xFF9B_2FD0) || c.call(obj_set_xy, 0xFF9B_3010) {
        return;
    }
    flags_set_1(c);
}

/// obj_create at A4.
pub fn obj_create_xy(c: &mut Ctx) {
    if create_xy(c, 0xFF9B_3060) {
        obj_set_xy(c);
    }
}

fn create_xy(c: &mut Ctx, ret: u32) -> bool {
    let a4 = c.a[4];
    c.push(a4);
    if c.call(obj_create, ret) {
        return false;
    }
    c.mmfm_sp(&[4]);
    true
}

pub fn obj_create_flag1(c: &mut Ctx) {
    if c.call(obj_create, 0xFF9B_30C0) {
        return;
    }
    flags_set_1(c);
}

/// A background object: as obj_create, the palette from palette_get_bg.
pub fn stage_obj_alloc(c: &mut Ctx) {
    if !alloc(c, 0xFF9B_31D0, 5) {
        return;
    }
    c.a[0] = c.ld(c.a[5].wrapping_add(0x70), 1);
    c.cmp(c.a[0], ROM_CODE);
    if !c.cc(Cc::Hi) {
        c.a[0] = c.mov(c.a[6]);
    }
    c.call(palette_get_bg, 0xFF9B_32E0);
    let a8 = c.a[8];
    c.st_(a8.wrapping_add(OBJ_PALETTE), 0, c.a[0]);
    image_header(c);
    set_parts(c);
    oflags_8002(c);
}

/// A process (proc_obj_idle, id 109h) holding an object made of parts:
/// A9 = the parts list, the process's block +100h their blit parts.
pub fn proc_obj_create(c: &mut Ctx) {
    c.a[7] = c.movi(PROC_OBJ_IDLE);
    c.a[1] = c.movi(0x109);
    if c.call(process_create, 0xFF9B_34C0) {
        return;
    }
    c.a[6] = c.movi(0x1000);
    let a0 = c.a[0];
    c.st_(a0.wrapping_add(0x30), 0, c.a[6]);
    c.push(a0);
    c.a[6] = c.mov(a0);
    c.a[6] = c.add(c.a[6], 0x100);
    c.a[5] = c.ld(c.a[9], 1);
    c.a[7] = c.movk(1);
    if c.call(obj_create_parts, 0xFF9B_3580) {
        return;
    }
    c.mmfm_sp(&[0]);
}

/// A5 = a frame (its first long the image header), A6 = blit parts:
/// an object (flags bit 1, oflags 8002h) showing that frame.
pub fn obj_create_parts(c: &mut Ctx) {
    let a5 = c.a[5];
    c.push(a5);
    c.a[5] = c.ld(a5, 1);
    if c.call(obj_alloc_image, 0xFF9B_3AD0) {
        return;
    }
    let (a5, a8) = (c.a[5], c.a[8]);
    c.a[4] = c.ld(a5.wrapping_add(0x60), 0);
    c.a[4] = c.or(c.a[4], 0x8002);
    c.st_(a8.wrapping_add(OBJ_OFLAGS), 0, c.a[4]);
    c.a[4] = c.ld(a8.wrapping_add(OBJ_FLAGS), 0);
    c.a[4] = c.or(c.a[4], 2);
    c.st_(a8.wrapping_add(OBJ_FLAGS), 0, c.a[4]);
    c.st_(a8.wrapping_add(OBJ_BLIT_PARTS), 1, c.a[6]);
    c.mmfm_sp(&[0]);
    anim_set_frame(c);
}

/// A box object (image FF9B24D0) of colour A0, size A3.
pub fn box_obj_create(c: &mut Ctx) {
    c.mmtm_sp(&[0, 3]);
    c.a[5] = c.movi(0xFF9B_24D0);
    if c.call(obj_create_image_pal, 0xFF9B_23F0) {
        return;
    }
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.a[4] = c.and(c.a[4], 0xFFFF_FFFD);
    c.st_(c.a[8] + 0xF0, 0, c.a[4]);
    c.mmfm_sp(&[0, 3]);
    c.st_(c.a[8] + 0x150, 0, c.a[0]);
    c.st_(c.a[8] + 0x120, 1, c.a[3]);
}
