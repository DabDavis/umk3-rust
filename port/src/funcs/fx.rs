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
];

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
