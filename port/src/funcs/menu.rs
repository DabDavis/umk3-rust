//! The mode select screen; the fighter picker's slot lookup.

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFA6_14D0, mode_select),
    f!(0xFFA6_3610, mode_slide),
    f!(0xFFA6_3A90, mode_credits_watch),
    f!(0xFFA6_3B20, mode_credits_tick),
    f!(0xFFA6_3B70, mode_credits_redraw),
    f!(0xFFA6_3C40, mode_credits_again),
    f!(0xFFA6_9D60, picker_slot_of),
];

/// Game state 14h, then the screen (mode_select_setup, process stack).
pub fn mode_select(c: &mut Ctx) {
    if c.call(super::obj::frame_task_on, 0xFFA6_1500) {
        return;
    }
    c.a[0] = c.movi(0x14);
    c.st_(0x0106_0960, 0, c.a[0]);
    super::pstk_call(c, 0xFFA6_1550, 0xFFA6_42F0);
}

/// Move every object of background list A11 (105DBD0 - 20h A11) A1 in x.
pub fn mode_slide(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[2] = c.movi(0x0105_DBD0);
    c.a[2] = c.sub(c.a[2], c.a[0]);
    c.push(c.a[8]);
    c.a[8] = c.ld(c.a[2], 1);
    loop {
        let a = c.a[8].wrapping_add(0x90);
        c.a[0] = c.ld(a, 0);
        c.a[0] = c.add(c.a[0], c.a[1]);
        c.st_(a, 0, c.a[0]);
        c.a[8] = c.ld(c.a[8], 1);
        if c.z() {
            break;
        }
    }
    c.a[8] = c.pop();
}

const CREDITS_GET: u32 = 0xFFB9_7B20;

/// Every 3 ticks: when the credits change, redraw the credits line.
pub fn mode_credits_watch(c: &mut Ctx) {
    if super::call_ptr(c, CREDITS_GET, 0xFFA6_3AC0) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFA6_3B20);
}

pub fn mode_credits_tick(c: &mut Ctx) {
    if super::call_ptr(c, CREDITS_GET, 0xFFA6_3B50) {
        return;
    }
    c.cmp(c.a[10], c.a[0]);
    if c.z() {
        c.a[0] = c.movi(3);
        c.call(super::process::process_sleep, 0xFFA6_3B20);
        return;
    }
    mode_credits_redraw(c);
}

pub fn mode_credits_redraw(c: &mut Ctx) {
    c.a[2] = c.movi(0x0105_DC10);
    if c.call(super::objlist::obj_list_free, 0xFFA6_3BD0) {
        return;
    }
    super::pstk_call(c, 0xFFA6_3BD0, 0xFFB9_3450);
}

pub fn mode_credits_again(c: &mut Ctx) {
    mode_credits_watch(c);
}

/// A0 = the picker slot (60h-bit entries from FFA69E80) whose character
/// (+40h) is A0.
pub fn picker_slot_of(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3]);
    c.a[3] = c.clr();
    c.a[3] = c.not(c.a[3]);
    c.a[1] = c.movi(0xFFA6_9E80);
    loop {
        c.a[3] = c.inc(c.a[3], 1);
        let a1 = c.a[1];
        c.a[2] = c.ld(a1.wrapping_add(0x40), 0);
        c.a[1] = c.add(a1, 0x60);
        c.cmp(c.a[2], c.a[0]);
        if c.z() {
            break;
        }
    }
    c.a[0] = c.mov(c.a[3]);
    c.mmfm_sp(&[1, 2, 3]);
}
