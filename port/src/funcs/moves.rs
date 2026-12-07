//! Special-move input matching: the button and stick histories (rings of
//! 14h longs, code:frame) and the sequence test against a move's input
//! list.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF81_C5B0, input_hist_push),
    f!(0xFF9D_7060, held_buttons_of_a8),
    f!(0xFF9D_6FA0, move_buttons_ok),
    f!(0xFF9C_D0B0, match_input_seq),
    f!(0xFFAB_F7E0, move_dispatch_1),
    f!(0xFF9D_7490, move_1_0),
    f!(0xFF9D_74A0, move_dispatch_1_jmp),
    f!(0xFF9D_72D0, do_move_lk),
    f!(0xFF9D_72B0, do_move_sweep),
    f!(0xFF9D_7230, do_move_uppercut),
];

const FRAME_COUNT: u32 = 0x0105_D800;
const P1_OBJ: u32 = 0x0106_09D0;
const IN0: u32 = 0x0187_FF80;

/// A1 = history (write pointer, then the ring at +20h..+2A0h), A0 = code:
/// store code:frame_count, advance.
pub fn input_hist_push(c: &mut Ctx) {
    c.a[7] = c.mov(c.a[0]);
    c.a[4] = c.ld(FRAME_COUNT, 0);
    c.a[7] = c.sll(c.a[7], 16);
    c.a[7] = c.or(c.a[7], c.a[4]);
    let a1 = c.a[1];
    c.a[0] = c.ld(a1, 1);
    c.a[4] = c.mov(a1);
    c.a[4] = c.add(c.a[4], 0x2A0);
    let a0 = c.a[0];
    c.st_(a0, 1, c.a[7]);
    c.a[0] = a0.wrapping_add(0x20);
    c.cmp(c.a[0], c.a[4]);
    if !c.c() {
        c.a[0] = c.mov(a1);
        c.a[0] = c.add(c.a[0], 0x20);
    }
    c.st_(a1, 1, c.a[0]);
}

/// A2 = the buttons A8's side holds (IN0, active high here).
pub fn held_buttons_of_a8(c: &mut Ctx) {
    c.a[2] = c.ld(IN0, 1);
    c.a[2] = c.not(c.a[2]);
    c.a[3] = c.movi(0x70070);
    c.a[4] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[4]);
    if !c.z() {
        c.a[3] = c.movi(0x707000);
    }
    c.a[2] = c.and(c.a[2], c.a[3]);
}

/// A0/A1 = buttons allowed for P1/P2: Z when A8 holds no other one.
pub fn move_buttons_ok(c: &mut Ctx) {
    held_buttons_of_a8(c);
    c.a[4] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[4], c.a[8]);
    if !c.z() {
        c.a[0] = c.mov(c.a[1]);
    }
    c.a[0] = c.not(c.a[0]);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[2] = c.mov(c.a[2]);
}

/// A11 = the move's input list: time limit (0: no input needed), then
/// codes newest first (below 6: buttons, else stick; the stick codes are
/// for facing right, the list's mirror at +60h words is used when the
/// opponent is on the left), 0-ended. C set when the history ends with
/// them within the limit (and A0/A1 allow the held buttons).
pub fn match_input_seq(c: &mut Ctx) {
    c.push(c.a[8]);
    move_buttons_ok(c);
    if !c.z() {
        return fail(c);
    }
    let f0 = c.fsize(0);
    c.a[9] = c.ld(c.a[11], 0);
    c.a[11] = c.a[11].wrapping_add(f0);
    if c.z() {
        return ok(c);
    }
    c.push(c.a[13]);
    c.a[13] = c.ld(c.a[13] + 0x290, 1);
    super::obj::opp_is_right(c);
    c.a[13] = c.pop();
    c.push(c.st);
    c.a[7] = c.ld(c.a[11], 0);
    c.cmp(c.a[7], 6);
    if c.cc(Cc::Ge) {
        super::input::stick_hist_of_a8(c);
    } else {
        super::input::press_hist_of_a8(c);
    }
    c.st = c.pop();
    if !c.c() {
        c.a[11] = c.add(c.a[11], 0x60);
    }
    c.a[10] = c.ld(FRAME_COUNT, 0);
    loop {
        c.a[8] = c.ld(c.a[11], 0);
        c.a[11] = c.a[11].wrapping_add(f0);
        if c.z() {
            break;
        }
        super::input::hist_prev(c);
        c.a[8] = c.sll(c.a[8], 16);
        c.cmpxy(c.a[0], c.a[8]);
        if !c.z() {
            return fail(c);
        }
    }
    c.a[0] = c.zext(c.a[0], 0);
    c.a[10] = c.sub(c.a[10], c.a[0]);
    c.cmp(c.a[10], c.a[9]);
    if c.cc(Cc::Hi) {
        return fail(c);
    }
    ok(c);
}

fn fail(c: &mut Ctx) {
    c.a[8] = c.pop();
    c.setc(false);
}
fn ok(c: &mut Ctx) {
    c.a[8] = c.pop();
    c.setc(true);
}

/// Jump to move_table_1 entry A0.
pub fn move_dispatch_1(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFAB_F840);
    c.a[0] = c.ld(c.a[0], 1);
    let to = c.a[0];
    super::jump_ptr(c, to);
}

pub fn move_1_0(c: &mut Ctx) {
    c.a[0] = c.clr();
    move_dispatch_1(c);
}

pub fn move_dispatch_1_jmp(c: &mut Ctx) {
    move_dispatch_1(c);
}

pub fn do_move_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x11);
    move_dispatch_1(c);
}

pub fn do_move_sweep(c: &mut Ctx) {
    c.a[0] = c.movk(0x12);
    move_dispatch_1(c);
}

pub fn do_move_uppercut(c: &mut Ctx) {
    c.a[0] = c.movk(0x16);
    move_dispatch_1(c);
}
