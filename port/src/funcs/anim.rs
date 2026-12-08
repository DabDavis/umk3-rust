//! Animation scripts (FF9BA1A0-FF9BBDD0): an object's frame (a list of
//! image parts) and the A9 scripts of frame pointers and commands.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9B_A1A0, anim_set_frame),
    f!(0xFF9B_A590, anim_step),
    f!(0xFF9B_A4A0, char_anim_step),
    f!(0xFF9B_BB00, anim_set_rate),
    f!(0xFF9B_BCB0, anim_tick),
    f!(0xFFB3_A1E0, anim_step_stub),
    f!(0xFFAB_18B0, alt_anim0_play4),
    f!(0xFFAB_17D0, alt_anim0_rate4),
    f!(0xFFAB_17E0, alt_anim0_rate),
    f!(0xFFA0_0190, char_anim_as),
];

/// Commands 0-0Fh of anim_step: code pointers (ROM).
const ANIM_COMMANDS: u32 = 0xFF9B_A690;
const ANIM_STEP_B: u32 = 0xFF9B_C0F0;

// object fields
const OFLAGS: u32 = 0xF0;
const FLAGS: u32 = 0x160;
const BLIT_PARTS: u32 = 0x1A0;
const FRAME: u32 = 0x1D0;
// process fields
const ANIM_RATE: u32 = 0x1D0;
const ANIM_COUNT: u32 = 0x1E0;

/// A8, A0 = frame (0-terminated list of image headers): set it and fill
/// the blit parts, one entry per image: header +40h, header +0 (size y:x),
/// flags (+60h, with oflags' mirror bits 4-5), then the x and y offsets
/// (+20h, +30h), mirrored by oflags bits 4 (x) and 5 (y).
pub fn anim_set_frame(c: &mut Ctx) {
    let a8 = c.a[8];
    c.st_(a8 + FRAME, 1, c.a[0]);
    c.a[4] = c.ld(a8 + OFLAGS, 0);
    c.a[1] = c.ld(a8 + BLIT_PARTS, 1);
    let (f0, f1) = (c.fsize(0), c.fsize(1));
    loop {
        c.a[5] = c.ld(c.a[0], 1);
        c.a[0] = c.a[0].wrapping_add(f1);
        if c.a[5] == 0 {
            break;
        }
        let h = c.a[5];
        c.mvm(h + 0x40, c.a[1], 1);
        c.a[1] = c.a[1].wrapping_add(f1);
        c.a[6] = c.ld(h, 1);
        let a1 = c.a[1];
        c.st_(a1, 1, c.a[6]);
        c.a[1] = c.a[1].wrapping_add(f1);
        c.a[2] = c.ld(h + 0x60, 0);
        c.a[2] = c.and(c.a[2], 0xFFCF);
        c.a[3] = c.mov(c.a[4]);
        c.a[3] = c.and(c.a[3], 0x30);
        c.a[2] = c.or(c.a[2], c.a[3]);
        let a1 = c.a[1];
        c.st_(a1, 0, c.a[2]);
        c.a[1] = c.a[1].wrapping_add(f0);
        c.a[2] = c.ld(h + 0x20, 0);
        c.a[3] = c.ld(h + 0x30, 0);
        if c.btst(c.a[4], 4) {
            c.a[2] = c.neg(c.a[2]);
            c.a[7] = c.mov(c.a[6]);
            c.a[7] = c.zext(c.a[7], 0);
            c.a[2] = c.addxy(c.a[2], c.a[7]);
        }
        if c.btst(c.a[4], 5) {
            c.a[3] = c.neg(c.a[3]);
            c.a[6] = c.sra(c.a[6], 16);
            c.a[3] = c.add(c.a[3], c.a[6]);
        }
        let a1 = c.a[1];
        c.st_(a1, 0, c.a[2]);
        c.a[1] = c.a[1].wrapping_add(f0);
        let a1 = c.a[1];
        c.st_(a1, 0, c.a[3]);
        c.a[1] = c.a[1].wrapping_add(f0);
    }
    c.a[0] = c.clr();
    let a1 = c.a[1];
    c.st_(a1, 1, 0);
    c.setc(false);
}

/// One step of the A9 script: a frame pointer is shown (C clear); 0 ends
/// the script (Z set); 1-0Fh are commands (ROM handlers, most of which
/// continue with the next step).
pub fn anim_step(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[9], 1);
    c.a[9] = c.a[9].wrapping_add(c.fsize(1));
    if c.a[0] == 0 {
        return;
    }
    c.cmp(c.a[0], 0xF);
    if c.cc(Cc::Ls) {
        c.a[0] = c.sll(c.a[0], 5);
        c.a[0] = c.add(c.a[0], ANIM_COMMANDS);
        c.a[0] = c.ld(c.a[0], 1);
        c.jump = Some(c.a[0]);
        return;
    }
    anim_set_frame(c);
    c.a[9] = c.mov(c.a[9]);
    c.setc(false);
}

/// A9 = animation number: anim_step on A8's character's animation.
pub fn char_anim_step(c: &mut Ctx) {
    super::obj::char_anim(c);
    anim_step(c);
}

/// A0 = ticks per frame (FFFh: hold): set the rate, next tick now.
pub fn anim_set_rate(c: &mut Ctx) {
    let a13 = c.a[13];
    c.cmp(c.a[0], 0xFFF);
    if c.a[0] == 0xFFF {
        c.st_(a13 + ANIM_RATE, 0, 0xFFF);
        c.st_(a13 + ANIM_COUNT, 0, 0xFFF);
        return;
    }
    c.st_(a13 + ANIM_RATE, 0, c.a[0]);
    c.a[0] = c.movk(1);
    c.st_(a13 + ANIM_COUNT, 0, 1);
}

/// Count down the process's anim ticks; at 0 reload them and step the A9
/// script (anim_step if A8.flags bit 1, else anim_step_b).
pub fn anim_tick(c: &mut Ctx) {
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[0] = c.ld(a13 + ANIM_COUNT, 0);
    c.a[0] = c.dec(c.a[0], 1);
    c.st_(a13 + ANIM_COUNT, 0, c.a[0]);
    if c.a[0] != 0 {
        return;
    }
    c.mvm(a13 + ANIM_RATE, a13 + ANIM_COUNT, 0);
    c.a[1] = c.ld(c.a[9], 1);
    if c.a[1] == 0 {
        return;
    }
    c.a[1] = c.ld(a8 + FLAGS, 0);
    if c.btst(c.a[1], 1) {
        c.call(anim_step, 0xFF9B_BDD0);
    } else {
        c.jump = Some(ANIM_STEP_B);
    }
}

pub fn anim_step_stub(c: &mut Ctx) {
    anim_step(c);
}

/// Alt animation 0, played at rate 4 (process-stack call).
pub fn alt_anim0_play4(c: &mut Ctx) {
    c.a[9] = c.clr();
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAB_18E0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::jump_ptr(c, 0xFF9B_B6A0);
}

pub fn alt_anim0_rate4(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    alt_anim0_rate(c);
}

/// Sound 0Bh, alternate animation 0, played at rate A0.
pub fn alt_anim0_rate(c: &mut Ctx) {
    c.push(c.a[0]);
    c.a[0] = c.movi(0xB);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAB_1830) {
        return;
    }
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAB_1860) {
        return;
    }
    c.a[0] = c.pop();
    super::jump_ptr(c, 0xFF9B_B540);
}

/// char_anim as character A0.
pub fn char_anim_as(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[1] = c.ld(a8 + 0x1F0, 0);
    c.st_(a8 + 0x1F0, 0, c.a[0]);
    if super::call_ptr(c, 0xFFB0_2AD0, 0xFFA0_0200) {
        return;
    }
    c.st_(a8 + 0x1F0, 0, c.a[1]);
}
