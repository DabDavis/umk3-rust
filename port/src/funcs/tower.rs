//! The tower screen (FFA86430-): the climbing tower's items are chains of
//! objects (a head, then objects linked through +0 that each point at a
//! partner through +20h), placed and scaled every frame as it scrolls.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFA8_6430, tower_item_place),
    f!(0xFFA8_6040, tower_project),
    f!(0xFFA8_6F90, tower_proj_x_add2),
    f!(0xFFA8_70A0, tower_proj_x_sub),
    f!(0xFFA8_7120, tower_proj_x_sub2),
    f!(0xFFA8_71B0, tower_slot_create),
    f!(0xFFA8_3A10, tower_column),
    f!(0xFFA8_4910, tower_centre),
    f!(0xFFA8_4A80, tower_centre_tick),
    f!(0xFFA8_4C30, tower_table_get),
];

const PARTNER: u32 = 0x20;
const XPOS_INT: u32 = 0x90;
const YPOS_INT: u32 = 0xB0;
const SCALE: u32 = 0x180;
const TOWER_Y: u32 = 0x0106_2ED0;

/// A8 = the chain's head, A1 = its index, A2 = centre x, A9 = scale, A10 =
/// width, A11 = row height. The first object goes at the tower's y less A1
/// rows; the rest stack A11 below each other, each partner offset by
/// 6C00h/scale, 1600h/scale. A chain off screen in x is cut (head's link
/// cleared).
pub fn tower_item_place(c: &mut Ctx) {
    c.mmtm_sp(&[1, 3]);
    c.a[7] = c.mov(c.a[8]);
    let h = c.a[8];
    c.a[8] = c.ld(h, 1);
    if !c.z() {
        place(c);
    }
    c.mmfm_sp(&[1, 3]);
}

fn place(c: &mut Ctx) {
    c.a[14] = c.ld(TOWER_Y, 1);
    c.a[14] = c.sra(c.a[14], 0x10);
    c.a[1] = c.mpys(c.a[11], c.a[1]) as u32;
    c.a[14] = c.sub(c.a[14], c.a[1]);
    let o = c.a[8];
    c.st_(o + YPOS_INT, 0, c.a[14]);
    c.a[14] = c.mov(c.a[2]);
    c.a[1] = c.mov(c.a[10]);
    c.a[1] = c.srl(c.a[1], 1);
    c.a[14] = c.sub(c.a[14], c.a[1]);
    c.st_(o + XPOS_INT, 0, c.a[14]);
    c.cmp(c.a[14], 0x180);
    let off = if c.cc(Cc::Gt) {
        true
    } else {
        c.a[14] = c.add(c.a[14], c.a[10]);
        c.cmp(c.a[14], 0x18);
        c.cc(Cc::Lt)
    };
    if off {
        c.a[0] = c.clr();
        let h = c.a[7];
        c.st_(h, 1, c.a[0]);
        return;
    }
    c.a[0] = c.ld(o + PARTNER, 1);
    loop {
        let (o, p) = (c.a[8], c.a[0]);
        c.st_(o + SCALE, 1, c.a[9]);
        c.st_(p + SCALE, 1, c.a[9]);
        c.a[3] = c.mov(c.a[9]);
        c.a[3] = c.zext(c.a[3], 0);
        c.a[1] = c.movi(0x6C);
        c.a[1] = c.sll(c.a[1], 8);
        c.a[1] = c.divs_odd(c.a[3], c.a[1]);
        c.a[14] = c.ld(o + XPOS_INT, 0);
        c.a[14] = c.add(c.a[14], c.a[1]);
        c.st_(p + XPOS_INT, 0, c.a[14]);
        c.a[1] = c.movk(0x16);
        c.a[1] = c.sll(c.a[1], 8);
        c.a[1] = c.divs_odd(c.a[3], c.a[1]);
        c.a[14] = c.ld(o + YPOS_INT, 0);
        c.a[14] = c.add(c.a[14], c.a[1]);
        c.st_(p + YPOS_INT, 0, c.a[14]);
        c.a[7] = c.mov(c.a[8]);
        c.a[8] = c.ld(o, 1);
        let n = c.a[8];
        c.a[0] = c.ld(n + PARTNER, 1);
        if c.z() {
            return;
        }
        c.mvm(o + XPOS_INT, n + XPOS_INT, 0);
        c.a[14] = c.ld(o + YPOS_INT, 0);
        c.a[14] = c.add(c.a[14], c.a[11]);
        c.st_(n + YPOS_INT, 0, c.a[14]);
    }
}

/// The tower screen's projection, once a frame: two scroll positions
/// advance by their speeds; then with the depth at 1062EB0 (A9) the
/// scales A11 = 6000h / depth, A10 = C000h / depth, A3 = 19E00h / depth
/// and the centre x (A2), every item of the list at 1062F70 (50h each:
/// object, x step routine, kind) is placed and stepped.
pub fn tower_project(c: &mut Ctx) {
    for (v, p) in [(0x0106_2EF0, 0x0106_2ED0), (0x0106_2F30, 0x0106_2F10)] {
        c.a[0] = c.ld(v, 1);
        c.a[1] = c.ld(p, 1);
        c.a[1] = c.add(c.a[1], c.a[0]);
        c.st_(p, 1, c.a[1]);
    }
    c.a[9] = c.ld(0x0106_2EB0, 1);
    c.a[10] = c.movi(0xC0);
    c.a[10] = c.sll(c.a[10], 8);
    c.a[11] = c.movi(0x60);
    c.a[11] = c.sll(c.a[11], 8);
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.zext(c.a[3], 0);
    c.a[1] = c.mov(c.a[11]);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
    c.a[11] = c.mov(c.a[1]);
    c.a[1] = c.mov(c.a[10]);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
    c.a[10] = c.mov(c.a[1]);
    c.a[1] = c.mov(c.a[9]);
    c.a[1] = c.zext(c.a[1], 0);
    c.a[3] = c.movi(0x19E);
    c.a[3] = c.sll(c.a[3], 8);
    c.a[3] = c.divs_odd(c.a[1], c.a[3]);
    c.a[2] = c.ld(0x0106_2F10, 1);
    c.a[2] = c.sra(c.a[2], 16);
    c.a[6] = c.ld(0x0106_2F70, 1);
    loop {
        c.a[8] = c.ld(c.a[6], 1);
        if c.z() {
            return;
        }
        c.a[1] = c.ld(c.a[6].wrapping_add(0x40), 0);
        if c.call(tower_item_place, 0xFFA8_63C0) {
            return;
        }
        c.a[0] = c.ld(c.a[6].wrapping_add(0x20), 1);
        if super::call_ptr(c, c.a[0], 0xFFA8_63F0) {
            return;
        }
        c.a[6] = c.add(c.a[6], 0x50);
    }
}

/// A1 = 12000h / depth (A9).
fn proj_step(c: &mut Ctx) {
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.zext(c.a[3], 0);
    c.a[1] = c.movi(0x120);
    c.a[1] = c.sll(c.a[1], 8);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
}

/// A2 += 2 steps.
pub fn tower_proj_x_add2(c: &mut Ctx) {
    proj_step(c);
    c.a[2] = c.add(c.a[2], c.a[1]);
    c.a[2] = c.add(c.a[2], c.a[1]);
}

/// A2 -= a step.
pub fn tower_proj_x_sub(c: &mut Ctx) {
    proj_step(c);
    c.a[2] = c.sub(c.a[2], c.a[1]);
}

/// A2 -= 2 steps.
pub fn tower_proj_x_sub2(c: &mut Ctx) {
    proj_step(c);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.a[2] = c.sub(c.a[2], c.a[1]);
}

/// A tower slot: a frame object (FFCE4A70) and the fighter picture A0
/// (bit 7: the second set, 20h on) from FFA6A7A0 linked to it as its
/// partner; both rising (y speed -3).
pub fn tower_slot_create(c: &mut Ctx) {
    c.push(c.a[7]);
    c.push(c.a[0]);
    c.a[5] = c.movi(0xFFCE_4A70);
    if c.call(super::create::obj_create_flag1, 0xFFA8_7230) {
        return;
    }
    let a8 = c.a[8];
    c.a[0] = c.movi(0xFFFD_0000);
    c.st_(a8.wrapping_add(0x60), 1, c.a[0]);
    c.a[0] = c.clr();
    c.st_(a8.wrapping_add(0xD0), 0, c.a[0]);
    c.st_(a8, 1, c.a[0]);
    c.a[0] = c.pop();
    if c.btst(c.a[0], 7) {
        c.a[0] = c.and(c.a[0], 0xFFFF_FF7F);
        c.a[0] = c.add(c.a[0], 0x20);
    }
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFA6_A7A0);
    c.a[5] = c.ld(c.a[0], 1);
    c.push(a8);
    if c.call(super::create::obj_create_flag1, 0xFFA8_73F0) {
        return;
    }
    let a8 = c.a[8];
    c.a[0] = c.movi(0xFFFD_0000);
    c.st_(a8.wrapping_add(0x60), 1, c.a[0]);
    c.a[0] = c.movk(1);
    c.st_(a8.wrapping_add(0xD0), 0, c.a[0]);
    c.a[7] = c.clr();
    c.st_(a8.wrapping_add(0x1F0), 0, c.a[7]);
    c.a[1] = c.mov(a8);
    c.a[8] = c.pop();
    c.st_(c.a[8].wrapping_add(0x20), 1, c.a[1]);
    c.a[7] = c.clr();
    c.st_(c.a[1].wrapping_add(0x20), 1, c.a[7]);
    c.st_(c.a[1], 1, c.a[7]);
    c.a[7] = c.pop();
}

/// A10 tower slots from the list at (1062F90) + A14 (words, going
/// down), each linked after the last; the column is closed into a ring
/// on its first object.
pub fn tower_column(c: &mut Ctx) {
    c.a[11] = c.ld(0x0106_08C0, 1);
    c.a[3] = c.ld(c.a[11], 1);
    c.mmtm_sp(&[1, 3, 11]);
    c.a[7] = c.ld(0x0106_2F90, 1);
    c.a[7] = c.add(c.a[7], c.a[14]);
    loop {
        c.a[9] = c.mov(c.a[8]);
        let a7 = c.a[7];
        c.a[0] = c.ld(a7, 0);
        c.a[7] = c.sub(a7, 0x10);
        if c.call(tower_slot_create, 0xFFA8_3B10) {
            return;
        }
        c.st_(c.a[11], 1, c.a[8]);
        c.st_(c.a[3], 1, c.a[1]);
        c.a[11] = c.mov(c.a[8]);
        c.a[3] = c.mov(c.a[1]);
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] == 0 {
            break;
        }
    }
    c.mmfm_sp(&[1, 3, 11]);
    c.st_(c.a[8], 1, c.a[3]);
    c.st_(c.a[1], 1, c.a[11]);
    c.a[0] = c.clr();
    c.st_(c.a[11].wrapping_add(0x1F0), 0, c.a[0]);
}

/// Scroll the tower list of player A11 (speed 20000h, the other way for
/// 2) until its first object's x is within 3 of B0h; then stop and go
/// on at FFA839E0 with 1062F70 from the table FFA84C80.
pub fn tower_centre(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.neg(c.a[0]);
    c.a[0] = c.add(c.a[0], 0x0105_DBF0);
    c.a[10] = c.mov(c.a[0]);
    c.a[10] = c.ld(c.a[10], 1);
    c.a[7] = c.movi(0x2_0000);
    c.cmp(c.a[11], 2);
    if !c.c() {
        c.a[7] = c.neg(c.a[7]);
    }
    c.st_(0x0106_2F30, 1, c.a[7]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA8_4A80);
}

pub fn tower_centre_tick(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[10].wrapping_add(0x90), 0);
    c.a[0] = c.sub(c.a[0], 0xB0);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 3);
    if c.cc(Cc::Hi) {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFA8_4A80);
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2F30, 1, c.a[0]);
    c.a[0] = c.movi(0xC7);
    c.st_(0x0106_2F20, 0, c.a[0]);
    c.a[0] = c.movi(0xFFA8_4C80);
    if c.call(tower_table_get, 0xFFA8_4BE0) {
        return;
    }
    c.st_(0x0106_2F70, 1, c.a[0]);
    super::jump_ptr(c, 0xFFA8_39E0);
}

/// A0 = long A11 of the table A0.
pub fn tower_table_get(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[11]);
    c.a[1] = c.sll(c.a[1], 5);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.a[0] = c.ld(c.a[1], 1);
}
