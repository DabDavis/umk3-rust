//! The fighters pushing each other apart (fighter_push_proc, FF96EBE0):
//! a process that, every frame, works out how much the two fighters'
//! boxes overlap and slows, stops or separates them.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF96_EBE0, fighter_push_proc),
    f!(0xFF96_EC30, fighter_push_frame),
    f!(0xFF96_F8B0, push_overlap),
    f!(0xFF96_F760, fighters_overlap),
    f!(0xFF96_F700, obj_x_add_a5),
    f!(0xFF80_5810, fighter_clamp_x),
];

const PUSH_OFF_TIMER: u32 = 0x0106_2140;
const P1_OBJ: u32 = 0x0106_09D0;
const P2_OBJ: u32 = 0x0106_1580;
const P1_XVEL_WANT: u32 = 0x0106_0A40;
const P2_XVEL_WANT: u32 = 0x0106_15F0;
const XVEL: u32 = 0x40;
const XPOS_INT: u32 = 0x90;
const YPOS_INT: u32 = 0xB0;
const FLAGS: u32 = 0x160;

/// Sleep a frame, then fighter_push_frame.
pub fn fighter_push_proc(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFF96_EC30);
}

#[derive(Clone, Copy)]
enum L {
    E80,
    F000,
    F030,
    F1B0,
    F1E0,
    F210,
    F290,
    F4A0,
    F4F0,
    F580,
    F5E0,
}

/// One frame. A6/A7 = the y spans of P1/P2 (push_overlap), A4/A5 = the x
/// and y distance (fighters_overlap); the fighters' new x speeds end up
/// in A6 (P1) and A7 (P2).
pub fn fighter_push_frame(c: &mut Ctx) {
    c.b[4] = c.ld(PUSH_OFF_TIMER, 0);
    if !c.z() {
        c.b[4] = c.dec(c.b[4], 1);
        c.st_(PUSH_OFF_TIMER, 0, c.b[4]);
    }
    c.a[8] = c.ld(P1_OBJ, 1);
    c.a[9] = c.ld(P2_OBJ, 1);
    c.a[0] = c.mov(c.a[8]);
    push_overlap(c);
    c.a[4] = c.mov(c.a[6]);
    c.a[5] = c.mov(c.a[7]);
    c.a[0] = c.mov(c.a[9]);
    push_overlap(c);
    c.a[5] = c.sub(c.a[5], 0x30);
    c.a[7] = c.sub(c.a[7], 0x30);
    let mut l = L::F210;
    c.cmp(c.a[5], c.a[6]);
    if !c.cc(Cc::Lt) {
        c.cmp(c.a[7], c.a[4]);
        if !c.cc(Cc::Lt) {
            fighters_overlap(c);
            c.b[4] = c.mov(c.b[4]);
            l = L::E80;
            if c.z() {
                c.cmp(c.a[5], 0x3D);
                if c.c() {
                    l = L::F5E0;
                }
            }
        }
    }
    loop {
        l = match l {
            L::E80 => 'b: {
                c.a[6] = c.ld(P1_XVEL_WANT, 1);
                if c.z() {
                    break 'b L::F030;
                }
                c.cmp(c.a[5], 0x40);
                if !c.c() {
                    break 'b L::F030;
                }
                c.b[4] = c.mov(c.b[4]);
                if !c.z() {
                    break 'b L::F030;
                }
                c.a[6] = c.mov(c.a[6]);
                if !c.cc(Cc::Mi) {
                    c.cmp(c.a[3], c.a[1]);
                    if c.cc(Cc::Le) {
                        break 'b L::F030;
                    }
                    c.a[0] = c.ld(P2_XVEL_WANT, 1);
                    if c.cc(Cc::Mi) {
                        break 'b L::F1E0;
                    }
                } else {
                    c.cmp(c.a[3], c.a[1]);
                    if c.cc(Cc::Ge) {
                        break 'b L::F030;
                    }
                    c.a[0] = c.ld(P2_XVEL_WANT, 1);
                    if c.cc(Cc::P) {
                        break 'b L::F1E0;
                    }
                }
                L::F000
            }
            L::F000 => {
                c.a[6] = c.sra(c.a[6], 1);
                c.a[7] = c.mov(c.a[6]);
                L::F290
            }
            L::F030 => 'b: {
                c.a[7] = c.ld(P2_XVEL_WANT, 1);
                if c.z() {
                    break 'b L::F290;
                }
                c.cmp(c.a[5], 0x40);
                if !c.c() {
                    break 'b L::F290;
                }
                c.b[4] = c.mov(c.b[4]);
                if !c.z() {
                    break 'b L::F290;
                }
                c.a[7] = c.mov(c.a[7]);
                if !c.cc(Cc::Mi) {
                    c.cmp(c.a[1], c.a[3]);
                    if c.cc(Cc::Le) {
                        break 'b L::F290;
                    }
                    c.a[0] = c.ld(P1_XVEL_WANT, 1);
                    if c.cc(Cc::Mi) {
                        break 'b L::F1E0;
                    }
                } else {
                    c.cmp(c.a[1], c.a[3]);
                    if c.cc(Cc::Ge) {
                        break 'b L::F290;
                    }
                    c.a[0] = c.ld(P1_XVEL_WANT, 1);
                    if c.cc(Cc::P) {
                        break 'b L::F1E0;
                    }
                }
                L::F1B0
            }
            L::F1B0 => {
                c.a[7] = c.sra(c.a[7], 1);
                c.a[6] = c.mov(c.a[7]);
                L::F290
            }
            L::F1E0 => {
                c.a[6] = c.clr();
                c.a[7] = c.clr();
                L::F580
            }
            L::F210 => {
                fighters_overlap(c);
                c.a[6] = c.ld(P1_XVEL_WANT, 1);
                c.a[7] = c.ld(P2_XVEL_WANT, 1);
                L::F290
            }
            L::F290 => 'b: {
                c.cmp(c.a[5], 0x130);
                if c.cc(Cc::Ls) {
                    break 'b L::F580;
                }
                c.a[14] = c.ld(c.a[8] + FLAGS, 0);
                if c.btst(c.a[14], 10) {
                    break 'b L::F580;
                }
                c.a[14] = c.ld(c.a[9] + FLAGS, 0);
                if c.btst(c.a[14], 10) {
                    break 'b L::F580;
                }
                c.a[5] = c.sub(c.a[5], 0x130);
                c.cmp(c.a[3], c.a[1]);
                if !c.cc(Cc::Gt) {
                    c.a[7] = c.mov(c.a[7]);
                    if !c.cc(Cc::P) {
                        c.a[7] = c.clr();
                    }
                    c.a[6] = c.mov(c.a[6]);
                    if !c.cc(Cc::Mi) {
                        c.a[6] = c.clr();
                    }
                    break 'b L::F4A0;
                }
                c.a[7] = c.mov(c.a[7]);
                if !c.cc(Cc::Mi) {
                    c.a[7] = c.clr();
                }
                c.a[6] = c.mov(c.a[6]);
                if !c.cc(Cc::P) {
                    c.a[6] = c.clr();
                }
                c.cmp(c.a[5], 3);
                if c.cc(Cc::Ls) {
                    break 'b L::F580;
                }
                c.a[5] = c.srl(c.a[5], 1);
                L::F4F0
            }
            L::F4A0 => 'b: {
                c.cmp(c.a[5], 3);
                if c.cc(Cc::Ls) {
                    break 'b L::F580;
                }
                c.a[5] = c.srl(c.a[5], 1);
                c.a[5] = c.neg(c.a[5]);
                L::F4F0
            }
            L::F4F0 => {
                c.a[4] = c.mov(c.a[8]);
                c.a[8] = c.mov(c.a[9]);
                c.a[5] = c.neg(c.a[5]);
                obj_x_add_a5(c);
                c.a[8] = c.mov(c.a[4]);
                c.a[5] = c.neg(c.a[5]);
                obj_x_add_a5(c);
                L::F580
            }
            L::F580 => {
                c.st_(c.a[9] + XVEL, 1, c.a[7]);
                c.st_(c.a[8] + XVEL, 1, c.a[6]);
                return fighter_push_proc(c);
            }
            L::F5E0 => 'b: {
                c.b[4] = c.mov(c.b[4]);
                if !c.z() {
                    return fighter_push_proc(c);
                }
                c.a[7] = c.movi(0x30000);
                c.a[6] = c.mov(c.a[7]);
                c.a[6] = c.neg(c.a[6]);
                c.a[4] = c.ld(c.a[9] + XPOS_INT, 0);
                c.a[3] = c.ld(c.a[8] + XPOS_INT, 0);
                c.cmp(c.a[4], c.a[3]);
                if c.cc(Cc::Ge) {
                    break 'b L::F290;
                }
                c.a[7] = c.xor(c.a[7], c.a[6]);
                c.a[6] = c.xor(c.a[6], c.a[7]);
                c.a[7] = c.xor(c.a[7], c.a[6]);
                L::F290
            }
        };
    }
}

/// A0 = object: A6 = the top, A7 = the bottom of its parts.
pub fn push_overlap(c: &mut Ctx) {
    c.mmtm_sp(&[2, 3, 4, 5]);
    c.a[6] = c.movi(0x0FFF_FFFF);
    c.a[7] = c.movi(0xFFF0_0001);
    c.a[4] = c.ld(c.a[0] + 0x1A0, 1);
    c.a[3] = c.ld(c.a[0] + YPOS_INT, 0);
    loop {
        c.a[5] = c.ld(c.a[4] + 0x30, 0);
        c.a[2] = c.ld(c.a[4] + 0x60, 0);
        c.a[2] = c.neg(c.a[2]);
        c.a[2] = c.add(c.a[2], c.a[3]);
        c.cmp(c.a[2], c.a[6]);
        if !c.cc(Cc::Gt) {
            c.a[6] = c.mov(c.a[2]);
        }
        c.a[2] = c.add(c.a[2], c.a[5]);
        c.cmp(c.a[2], c.a[7]);
        if !c.cc(Cc::Lt) {
            c.a[7] = c.mov(c.a[2]);
        }
        c.a[4] = c.add(c.a[4], 0x70);
        c.a[5] = c.ld(c.a[4], 1);
        if c.a[5] == 0 {
            break;
        }
    }
    c.mmfm_sp(&[2, 3, 4, 5]);
}

/// A8/A9 = P1/P2, A1/A0 = P1's x/y, A3/A2 = P2's, A4 = |dy|, A5 = |dx|.
pub fn fighters_overlap(c: &mut Ctx) {
    c.a[8] = c.ld(P1_OBJ, 1);
    c.a[1] = c.ld(c.a[8] + XPOS_INT, 0);
    c.a[0] = c.ld(c.a[8] + YPOS_INT, 0);
    c.a[9] = c.ld(P2_OBJ, 1);
    c.a[3] = c.ld(c.a[9] + XPOS_INT, 0);
    c.a[2] = c.ld(c.a[9] + YPOS_INT, 0);
    c.a[4] = c.mov(c.a[0]);
    c.a[4] = c.sub(c.a[4], c.a[2]);
    c.a[4] = c.abs(c.a[4]);
    c.a[5] = c.mov(c.a[1]);
    c.a[5] = c.sub(c.a[5], c.a[3]);
    c.a[5] = c.abs(c.a[5]);
}

pub fn obj_x_add_a5(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[2] = c.ld(a8 + XPOS_INT, 0);
    c.a[2] = c.add(c.a[2], c.a[5]);
    c.st_(a8 + XPOS_INT, 0, c.a[2]);
}

/// A2 = fighter, A0/A1 = the x limits, A4 = the x speed when it hits
/// one (unless flags bit 10): keep it inside, then add its gravity.
pub fn fighter_clamp_x(c: &mut Ctx) {
    let a2 = c.a[2];
    c.a[3] = c.ld(a2 + XPOS_INT, 0);
    c.cmp(c.a[3], c.a[0]);
    let mut store = false;
    if !c.cc(Cc::Gt) && {
        c.a[5] = c.ld(a2 + FLAGS, 0);
        !c.btst(c.a[5], 10)
    } {
        c.a[3] = c.mov(c.a[0]);
        c.a[5] = c.ld(a2 + XVEL, 1);
        if !c.cc(Cc::P) {
            c.st_(a2 + XVEL, 1, c.a[4]);
        }
        store = true;
    } else {
        c.cmp(c.a[3], c.a[1]);
        if !c.cc(Cc::Lt) && {
            c.a[5] = c.ld(a2 + FLAGS, 0);
            !c.btst(c.a[5], 10)
        } {
            c.a[3] = c.mov(c.a[1]);
            c.a[5] = c.ld(a2 + XVEL, 1);
            if !c.cc(Cc::Mi) {
                c.st_(a2 + XVEL, 1, c.a[4]);
            }
            store = true;
        }
    }
    if store {
        c.st_(a2 + XPOS_INT, 0, c.a[3]);
    }
    c.a[5] = c.ld(a2 + 0x20, 1);
    if c.z() {
        return;
    }
    c.a[3] = c.ld(a2 + 0x60, 1);
    c.a[3] = c.add(c.a[3], c.a[5]);
    c.st_(a2 + 0x60, 1, c.a[3]);
}
