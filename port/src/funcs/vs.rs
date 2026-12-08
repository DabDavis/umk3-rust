//! The VS screen: fighter portraits, battle number, the VS kode icons.

#![allow(unused_imports)]
use crate::ctx::{Cc, Ctx};
use crate::Func;

use super::create::{obj_create, obj_create_at, obj_create_flag1, proc_obj_create};
use super::image::obj_set_image_keep;
use super::objfx::{anim_play_b, obj_center_x, obj_flip_x_parts, obj_set_palette};
use super::objlist::obj_insert_a8;
use super::process::{process_die, process_sleep};

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFA9_34C0, vs_kode_icons),
    f!(0xFFA9_3A30, vs_kode_icons_slept),
    f!(0xFFA9_3C30, vs_kode_step),
    f!(0xFFA9_3FC0, kode_step_dir),
    f!(0xFFA9_3F50, kode_icon_insert),
    f!(0xFFA9_3F90, obj_insert_stub),
    f!(0xFFA9_30A0, vs_fighter_obj),
    f!(0xFFA9_2F80, vs_fighters_create),
    f!(0xFFA9_2C40, vs_fighters_show),
    f!(0xFFA9_2F10, vs_fighters_show_slept),
    f!(0xFFA8_A7B0, vs_battle_number),
    f!(0xFFA8_B170, vs_digit),
    f!(0xFFA8_9F10, vs_screen_banner),
    f!(0xFFA8_9F60, vs_screen_banner_slept),
    f!(0xFFA8_A0D0, vs_screen_banner_second),
    f!(0xFFA8_A240, vs_screen_banner_done),
    f!(0xFFA8_A270, vs_portrait_anim),
    f!(0xFFA8_A2F0, vs_portrait_anim_2),
    f!(0xFFA8_A3D0, vs_portrait_anim_done),
    f!(0xFFA8_A400, vs_portrait_frame),
    f!(0xFFA8_9470, vs_screen),
    f!(0xFFA8_9790, vs_screen_b),
    f!(0xFFA8_9B50, vs_screen_c),
    f!(0xFFA8_9C00, vs_screen_d),
    f!(0xFFA8_9C70, vs_screen_e),
    f!(0xFFA8_9CF0, vs_screen_f),
    f!(0xFFA8_9D90, vs_screen_g),
    f!(0xFFA8_9E30, vs_screen_h),
    f!(0xFFA8_9EE0, vs_screen_i),
];

/// Process: the VS kode panel (FFD5D610 at y E9h) and its six digit
/// icons (FFD5D850, 18h apart, kept at 230h-2D0h of the process); unless
/// game state 1, then every frame p1's buttons step digits 0-2 and p2's
/// 3-5 (up held = back).
pub fn vs_kode_icons(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD5_D610);
    if c.call(obj_create_flag1, 0xFFA9_3520) {
        return;
    }
    c.a[0] = c.movi(1);
    let a8 = c.a[8];
    c.st_(a8 + 0xD0, 0, c.a[0]);
    c.a[4] = c.movi(0xE9);
    c.st_(a8 + 0xB0, 0, c.a[4]);
    if c.call(obj_center_x, 0xFFA9_35D0) || c.call(kode_icon_insert, 0xFFA9_35F0) {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    c.a[3] = c.mov(c.a[13]);
    c.a[3] = c.add(c.a[3], 0x230);
    c.a[7] = c.movk(6);
    c.a[6] = c.movk(2);
    loop {
        c.a[5] = c.movi(0xFFD5_D850);
        if c.call(obj_create, 0xFFA9_36B0) {
            return;
        }
        let (a8, a9) = (c.a[8], c.a[9]);
        c.a[0] = c.ld(a9 + 0x90, 0);
        c.a[0] = c.add(c.a[0], c.a[6]);
        c.st_(a8 + 0x90, 0, c.a[0]);
        c.a[0] = c.ld(a9 + 0xB0, 0);
        c.a[0] = c.add(c.a[0], 2);
        c.st_(a8 + 0xB0, 0, c.a[0]);
        let a3 = c.a[3];
        c.st_(a3, 1, a8);
        c.a[3] = a3.wrapping_add(c.fsize(1));
        c.a[6] = c.add(c.a[6], 0x18);
        c.a[0] = c.clr();
        c.st_(a8 + 0x20, 0, c.a[0]);
        if c.call(obj_insert_stub, 0xFFA9_37D0) {
            return;
        }
        c.a[0] = c.movk(2);
        let a8 = c.a[8];
        c.st_(a8 + 0xD0, 0, c.a[0]);
        c.a[7] = c.a[7].wrapping_sub(1);
        if c.a[7] == 0 {
            break;
        }
    }
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return process_die(c);
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2170, 0, c.a[0]);
    c.a[1] = c.movi(0x0106_2590);
    clear5(c);
    vs_kode_loop(c);
}

/// MOVE A0,*A1+,1 five times.
fn clear5(c: &mut Ctx) {
    for _ in 0..5 {
        let a1 = c.a[1];
        c.st_(a1, 1, c.a[0]);
        c.a[1] = a1.wrapping_add(c.fsize(1));
    }
}

fn vs_kode_loop(c: &mut Ctx) {
    c.a[1] = c.movi(0x0106_2470);
    c.a[0] = c.clr();
    clear5(c);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFA9_3A30);
}

pub fn vs_kode_icons_slept(c: &mut Ctx) {
    c.a[4] = c.clr();
    if c.call(kode_step_dir, 0xFFA9_3A60) {
        return;
    }
    c.a[0] = c.clr();
    for (off, ret) in [(0x230, 0xFFA9_3AB0), (0x250, 0xFFA9_3AF0), (0x270, 0xFFA9_3B30)] {
        let a13 = c.a[13];
        c.a[8] = c.ld(a13 + off, 1);
        if c.call(vs_kode_step, ret) {
            return;
        }
    }
    c.a[4] = c.movk(8);
    if c.call(kode_step_dir, 0xFFA9_3B60) {
        return;
    }
    for (off, ret) in [(0x290, 0xFFA9_3BA0), (0x2B0, 0xFFA9_3BE0), (0x2D0, 0xFFA9_3C20)] {
        let a13 = c.a[13];
        c.a[8] = c.ld(a13 + off, 1);
        if c.call(vs_kode_step, ret) {
            return;
        }
    }
    vs_kode_loop(c);
}

/// Kode digit A0 (object A8): if its button (vs_kode_buttons) was
/// pressed, step it by A3 (wrapping 0-9), store it (vs_kode_digits and
/// 1062590), and show its digit image and palette. A0 + 1 out.
pub fn vs_kode_step(c: &mut Ctx) {
    let a0 = c.a[0];
    c.push(a0);
    c.a[2] = c.mov(c.a[0]);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFA9_41D0);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[1] = c.ld(c.a[0], 0);
    if !c.z() {
        c.a[2] = c.sll(c.a[2], 4);
        c.a[2] = c.add(c.a[2], 0x0106_2E10);
        let a8 = c.a[8];
        c.a[0] = c.ld(a8 + 0x20, 0);
        c.a[0] = c.add(c.a[0], c.a[3]);
        if c.cc(Cc::Pl) {
            c.cmp(c.a[0], 0xA);
            if !c.c() {
                c.a[0] = c.clr();
            }
        } else {
            c.a[0] = c.movk(9);
        }
        c.st_(a8 + 0x20, 0, c.a[0]);
        c.a[6] = c.mov(c.a[0]);
        c.a[1] = c.mov(c.a[0]);
        let a2 = c.a[2];
        c.st_(a2, 0, c.a[0]);
        c.a[1] = c.sll(c.a[1], 4);
        c.a[1] = c.add(c.a[1], 0x0106_2590);
        let a1 = c.a[1];
        c.st_(a1, 0, c.a[6]);
        c.a[0] = c.sll(c.a[0], 5);
        c.a[0] = c.add(c.a[0], 0xFFA9_4050);
        c.a[1] = c.ld(c.a[0], 1);
        let a1 = c.a[1];
        c.a[0] = c.ld(a1 + 0x70, 1);
        if c.call(obj_set_palette, 0xFFA9_3EE0) || c.call(obj_set_image_keep, 0xFFA9_3F10) {
            return;
        }
    }
    c.a[0] = c.pop();
    c.a[0] = c.inc(c.a[0], 1);
}

/// A3 = 1, or -1 when bit A4 of the inputs (187FF80) is held.
pub fn kode_step_dir(c: &mut Ctx) {
    c.a[3] = c.movk(1);
    c.a[2] = c.ld(0x0187_FF80, 1);
    c.a[2] = c.not(c.a[2]);
    let k = c.a[4] & 0x1F;
    if c.btst(c.a[2], k) {
        c.a[3] = c.neg(c.a[3]);
    }
}

/// A8 into the object list at its y + 25h.
pub fn kode_icon_insert(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0xB0, 0);
    c.a[0] = c.add(c.a[0], 0x25);
    obj_insert_stub(c);
}

pub fn obj_insert_stub(c: &mut Ctx) {
    obj_insert_a8(c);
}

/// One portrait part (A10 list entry): proc_obj_create, p2's palette
/// when both picked the same fighter (A14 set), flipped and moved in
/// from the side when A2; at x A0 -/+ B0h, y A1, sliding 6 px/frame.
pub fn vs_fighter_obj(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2]);
    let (a0, a1, a2) = (c.a[0], c.a[1], c.a[2]);
    c.push(a1);
    c.push(a0);
    c.push(a2);
    let a10 = c.a[10];
    c.a[9] = c.ld(a10, 1);
    c.a[10] = a10.wrapping_add(c.fsize(1));
    if c.call(proc_obj_create, 0xFFA9_3130) {
        return;
    }
    c.a[14] = c.mov(c.a[14]);
    if !c.z() {
        c.a[0] = c.ld(0x0106_0A30, 0);
        c.a[1] = c.ld(0x0106_15E0, 0);
        c.cmp(c.a[1], c.a[0]);
        if c.z() {
            let a9 = c.a[9];
            c.a[0] = c.ld(a9 + 0x20, 1);
            if !c.z() && c.call(obj_set_palette, 0xFFA9_3230) {
                return;
            }
        }
    }
    c.a[3] = c.pop();
    c.a[7] = c.movi(0xB0);
    c.a[6] = c.movi(0x60000);
    c.a[3] = c.mov(c.a[3]);
    if !c.z() {
        c.a[7] = c.neg(c.a[7]);
        c.a[6] = c.neg(c.a[6]);
        c.mmtm_sp(&[6, 7]);
        if c.call(super::obj::obj_flip_x, 0xFFA9_3330) {
            return;
        }
        c.mmfm_sp(&[6, 7]);
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x40, 1, c.a[6]);
    c.a[3] = c.pop();
    c.a[3] = c.sub(c.a[3], c.a[7]);
    c.st_(a8 + 0x90, 0, c.a[3]);
    c.a[3] = c.pop();
    c.st_(a8 + 0xB0, 0, c.a[3]);
    if c.call(super::obj::flags_set_1, 0xFFA9_3430) {
        return;
    }
    c.a[0] = c.clr();
    let a8 = c.a[8];
    c.st_(a8 + 0xD0, 0, c.a[0]);
    if c.call(obj_insert_a8, 0xFFA9_3490) {
        return;
    }
    c.mmfm_sp(&[0, 1, 2]);
}

/// Fighter A10's portrait parts (table FFA8B450) at its own place.
pub fn vs_fighters_create(c: &mut Ctx) {
    portrait_table(c, 0, 0x10);
    c.a[2] = c.clr();
    portrait_parts(c, 0, 0xFFA9_3080);
}

fn portrait_table(c: &mut Ctx, x: u32, y: u32) {
    c.a[10] = c.sll(c.a[10], 5);
    c.a[10] = c.add(c.a[10], 0xFFA8_B450);
    c.a[10] = c.ld(c.a[10], 1);
    let a10 = c.a[10];
    c.a[0] = c.ld(a10 + x, 0);
    c.a[1] = c.ld(a10 + y, 0);
    c.a[10] = c.add(c.a[10], 0x40);
}

fn portrait_parts(c: &mut Ctx, a14: u32, ret: u32) {
    loop {
        let a10 = c.a[10];
        c.a[7] = c.ld(a10, 1);
        if c.z() {
            return;
        }
        if a14 == 0 {
            c.a[14] = c.clr();
        } else {
            c.a[14] = c.movk(a14);
        }
        if c.call(vs_fighter_obj, ret) {
            return;
        }
    }
}

/// Process-stack call: the VS sound, p1's portrait, p2's (flipped, its
/// second place), 1Bh frames with 1062170 cleared.
pub fn vs_fighters_show(c: &mut Ctx) {
    c.a[3] = c.movi(0x451);
    if super::call_ptr(c, 0xFFB5_A110, 0xFFA9_2C90) {
        return;
    }
    c.a[0] = c.movk(1);
    c.st_(0x0106_2170, 0, c.a[0]);
    c.a[10] = c.ld(0x0106_0A30, 0);
    if c.call(vs_fighters_create, 0xFFA9_2D20) {
        return;
    }
    c.a[10] = c.ld(0x0106_15E0, 0);
    portrait_table(c, 0x20, 0x30);
    c.a[2] = c.movk(1);
    portrait_parts(c, 1, 0xFFA9_2E60);
    if c.jump.is_some() {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2170, 0, c.a[0]);
    c.a[0] = c.movi(0x1D);
    c.a[0] = c.sub(c.a[0], 2);
    c.call(process_sleep, 0xFFA9_2F10);
}

pub fn vs_fighters_show_slept(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    c.st_(0x0106_2170, 0, c.a[0]);
    super::pstk_ret(c, 0xFFA9_2F70);
}

/// Process: "BATTLE" and the match count (up to 999) in digits centred
/// at x C7h.
pub fn vs_battle_number(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFD5_D730);
    if c.call(obj_create_flag1, 0xFFA8_A810) {
        return;
    }
    c.a[0] = c.movk(0xA);
    let a8 = c.a[8];
    c.st_(a8 + 0xB0, 0, c.a[0]);
    if c.call(obj_center_x, 0xFFA8_A870) || c.call(obj_insert_a8, 0xFFA8_A8A0) {
        return;
    }
    c.a[0] = c.ld(0x0106_22E0, 0);
    c.cmp(c.a[0], 0x3E7);
    if !c.c() {
        c.a[0] = c.movi(0x3E7);
    }
    c.a[7] = c.mov(c.a[0]);
    c.a[2] = c.movi(0x64);
    c.a[7] = c.divs_odd(c.a[2], c.a[7]);
    c.b[0] = c.mov(c.a[7]);
    c.a[2] = c.movi(0x64);
    c.a[7] = c.mpys(c.a[2], c.a[7]) as u32;
    c.a[3] = c.mov(c.a[0]);
    c.a[3] = c.sub(c.a[3], c.a[7]);
    c.a[7] = c.mov(c.a[3]);
    c.a[2] = c.movk(0xA);
    c.a[3] = c.divs_odd(c.a[2], c.a[3]);
    c.b[1] = c.mov(c.a[3]);
    c.a[3] = c.mpys(c.a[2], c.a[3]) as u32;
    c.a[7] = c.sub(c.a[7], c.a[3]);
    c.b[2] = c.mov(c.a[7]);
    c.a[7] = c.mov(c.b[0]);
    if !c.z() {
        if c.call(vs_digit, 0xFFA8_AA70) {
            return;
        }
        c.a[10] = c.mov(c.a[8]);
        c.a[7] = c.mov(c.b[1]);
        if c.call(vs_digit, 0xFFA8_AAB0) {
            return;
        }
        c.a[9] = c.mov(c.a[8]);
        c.a[7] = c.mov(c.b[2]);
        if c.call(vs_digit, 0xFFA8_AAF0) {
            return;
        }
        let (a8, a9, a10) = (c.a[8], c.a[9], c.a[10]);
        c.a[0] = c.ld(a8 + 0x120, 0);
        c.a[1] = c.ld(a9 + 0x120, 0);
        c.a[2] = c.ld(a10 + 0x120, 0);
        c.a[0] = c.add(c.a[0], c.a[1]);
        c.a[0] = c.add(c.a[0], c.a[2]);
        c.a[3] = c.movi(0xC7);
        c.a[0] = c.sra(c.a[0], 1);
        c.a[3] = c.sub(c.a[3], c.a[0]);
        c.st_(a10 + 0x90, 0, c.a[3]);
        c.a[3] = c.add(c.a[3], c.a[2]);
        c.st_(a9 + 0x90, 0, c.a[3]);
        c.a[3] = c.add(c.a[3], c.a[1]);
        c.st_(a8 + 0x90, 0, c.a[3]);
    } else {
        c.a[7] = c.mov(c.b[1]);
        if !c.z() {
            c.a[7] = c.mov(c.b[1]);
            if c.call(vs_digit, 0xFFA8_AC90) {
                return;
            }
            c.a[9] = c.mov(c.a[8]);
            c.a[7] = c.mov(c.b[2]);
            if c.call(vs_digit, 0xFFA8_ACD0) {
                return;
            }
            let (a8, a9) = (c.a[8], c.a[9]);
            c.a[0] = c.ld(a8 + 0x120, 0);
            c.a[1] = c.ld(a9 + 0x120, 0);
            c.a[0] = c.add(c.a[0], c.a[1]);
            c.a[3] = c.movi(0xC7);
            c.a[0] = c.sra(c.a[0], 1);
            c.a[3] = c.sub(c.a[3], c.a[0]);
            c.st_(a9 + 0x90, 0, c.a[3]);
            c.a[3] = c.add(c.a[3], c.a[1]);
            c.st_(a8 + 0x90, 0, c.a[3]);
        } else {
            c.a[7] = c.mov(c.b[2]);
            if c.call(vs_digit, 0xFFA8_ADF0) {
                return;
            }
            let a8 = c.a[8];
            c.a[0] = c.ld(a8 + 0x120, 0);
            c.a[3] = c.movi(0xC7);
            c.a[0] = c.sra(c.a[0], 1);
            c.a[3] = c.sub(c.a[3], c.a[0]);
            c.st_(a8 + 0x90, 0, c.a[3]);
        }
    }
    process_die(c);
}

/// Digit A7 (image table FFA8B310) at y 20h, in the list.
pub fn vs_digit(c: &mut Ctx) {
    c.mmtm_sp(&[0, 4, 7, 9]);
    c.a[5] = c.movi(0xFFD5_D6A0);
    if c.call(obj_create_flag1, 0xFFA8_B1F0) {
        return;
    }
    c.a[7] = c.sll(c.a[7], 5);
    c.a[7] = c.add(c.a[7], 0xFFA8_B310);
    let a7 = c.a[7];
    c.a[1] = c.ld(a7, 1);
    if c.call(obj_set_image_keep, 0xFFA8_B270) {
        return;
    }
    c.a[0] = c.movi(0x20);
    let a8 = c.a[8];
    c.st_(a8 + 0xB0, 0, c.a[0]);
    if c.call(obj_insert_a8, 0xFFA8_B2E0) {
        return;
    }
    c.mmfm_sp(&[0, 4, 7, 9]);
}

/// Process: after 18h frames, the two VS banner halves animate in
/// (anim_play_b, scripts FFA94290 and FFA94450).
pub fn vs_screen_banner(c: &mut Ctx) {
    c.a[0] = c.movi(0x18);
    c.call(process_sleep, 0xFFA8_9F60);
}

pub fn vs_screen_banner_slept(c: &mut Ctx) {
    banner_half(c, 0xFFD5_EA30, 0x0050_00AB, 0xFFA8_9FF0, 0xFFA9_4290, 0xFFA8_A060);
}

pub fn vs_screen_banner_second(c: &mut Ctx) {
    banner_half(c, 0xFFD5_EAC0, 0x0050_00D3, 0xFFA8_A160, 0xFFA9_4450, 0xFFA8_A1D0);
}

fn banner_half(c: &mut Ctx, img: u32, xy: u32, ret: u32, script: u32, getpc: u32) {
    c.a[5] = c.movi(img);
    c.a[4] = c.movi(xy);
    if c.call(obj_create_at, ret) || c.call(obj_insert_a8, ret + 0x30) {
        return;
    }
    c.a[9] = c.movi(script);
    c.a[0] = c.movk(2);
    super::pstk_call(c, getpc, 0xFF9B_BDE0);
}

pub fn vs_screen_banner_done(c: &mut Ctx) {
    process_die(c);
}

/// Process: p1's portrait frame (x 13Dh, flipped), then its animation.
pub fn vs_portrait_anim(c: &mut Ctx) {
    c.a[4] = c.movi(0x13D);
    if c.call(vs_portrait_frame, 0xFFA8_A2B0) || c.call(obj_flip_x_parts, 0xFFA8_A2E0) {
        return;
    }
    portrait_anim_tail(c);
}

/// Process: p2's portrait frame (x 0) and its animation.
pub fn vs_portrait_anim_2(c: &mut Ctx) {
    c.a[4] = c.clr();
    if c.call(vs_portrait_frame, 0xFFA8_A320) {
        return;
    }
    portrait_anim_tail(c);
}

fn portrait_anim_tail(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA8_A4F0);
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFA8_A360, 0xFF9B_BDE0);
}

pub fn vs_portrait_anim_done(c: &mut Ctx) {
    process_die(c);
}

/// Portrait frame object (FFD5D7C0) at A4, in the list.
pub fn vs_portrait_frame(c: &mut Ctx) {
    let a4 = c.a[4];
    c.push(a4);
    c.a[5] = c.movi(0xFFD5_D7C0);
    if c.call(obj_create_flag1, 0xFFA8_A470) {
        return;
    }
    c.a[4] = c.pop();
    if c.call(super::obj::obj_set_xy, 0xFFA8_A4C0) {
        return;
    }
    obj_insert_a8(c);
}

/// The VS screen (a process-stack call): one human player goes to the
/// tower instead; CMOS stat 28h raised to the match count; the
/// portraits, battle number, banner and kode icon processes, the
/// background, fade in, the fighters, the VS sound; B0h frames; then
/// the kode icons killed, the screen cleared.
pub fn vs_screen(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        if super::call_ptr(c, 0xFF81_22A0, 0xFFA8_9500) {
            return;
        }
        c.cmp(c.a[0], 1);
        if c.z() {
            return super::jump_ptr(c, 0xFFA8_1D90);
        }
        c.a[0] = c.movi(9);
        if super::call_ptr(c, 0xFF9A_F290, 0xFFA8_95A0) {
            return;
        }
    }
    c.a[2] = c.ld(0x0106_22E0, 0);
    c.a[0] = c.movi(0x28);
    if super::call_ptr(c, 0xFFB9_0260, 0xFFA8_9620) {
        return;
    }
    c.a[1] = c.sub(c.a[1], c.a[2]);
    if c.cc(Cc::Mi) {
        c.a[1] = c.neg(c.a[1]);
        c.a[0] = c.movi(0x28);
        if super::call_ptr(c, 0xFFB9_0640, 0xFFA8_96A0) {
            return;
        }
    }
    if super::call_ptr(c, 0xFF9B_6510, 0xFFA8_96D0) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0105_D7E0, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_2680, 0xFFA8_9740) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.call(process_sleep, 0xFFA8_9790);
}

pub fn vs_screen_b(c: &mut Ctx) {
    let procs: [(u32, u32, u32); 5] = [
        (0x100, 0xFFA8_A2F0, 0xFFA8_9810),
        (0x100, 0xFFA8_A270, 0xFFA8_9890),
        (0x100, 0xFFA8_A7B0, 0xFFA8_9910),
        (0x100, 0xFFA8_9F10, 0xFFA8_9990),
        (0x1E, 0xFFA9_34C0, 0xFFA8_9A10),
    ];
    for (id, entry, ret) in procs {
        c.a[1] = c.movi(id);
        c.a[7] = c.movi(entry);
        if super::call_ptr(c, 0xFF96_9DD0, ret) {
            return;
        }
    }
    c.a[0] = c.movi(0xFF95_87A0);
    if super::call_ptr(c, 0xFF94_80F0, 0xFFA8_9A70) || super::call_ptr(c, 0xFF94_7A90, 0xFFA8_9AA0) {
        return;
    }
    c.a[0] = c.movi(0xFF96_27E0);
    c.st_(0x0105_D830, 1, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFA8_9B50);
}

pub fn vs_screen_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_26A0, 0xFFA8_9B80) {
        return;
    }
    c.a[10] = c.clr();
    super::pstk_call(c, 0xFFA8_9B90, 0xFF96_C630);
}

pub fn vs_screen_d(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA8_9C00, 0xFFA9_2C40);
}

pub fn vs_screen_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB5_9430, 0xFFA8_9CA0) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFA8_9CF0);
}

pub fn vs_screen_f(c: &mut Ctx) {
    c.a[3] = c.movi(0x35);
    if super::call_ptr(c, 0xFFB5_A110, 0xFFA8_9D40) {
        return;
    }
    c.a[0] = c.movi(0xB0);
    c.call(process_sleep, 0xFFA8_9D90);
}

pub fn vs_screen_g(c: &mut Ctx) {
    c.a[0] = c.movi(0x1E);
    if super::call_ptr(c, 0xFF9B_6BC0, 0xFFA8_9DE0) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFA8_9E30);
}

pub fn vs_screen_h(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_6460, 0xFFA8_9E60) || super::call_ptr(c, 0xFF96_AEB0, 0xFFA8_9E90) {
        return;
    }
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFA8_9EE0);
}

pub fn vs_screen_i(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA8_9F00);
}
