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
    f!(0xFFA8_7110, tower_proj_x_none),
    f!(0xFFA8_71B0, tower_slot_create),
    f!(0xFFA8_3A10, tower_column),
    f!(0xFFA8_4910, tower_centre),
    f!(0xFFA8_4A80, tower_centre_tick),
    f!(0xFFA8_4C30, tower_table_get),
    f!(0xFFA8_4860, tower_flash_step),
    f!(0xFFA8_4900, tower_flash_slept),
    f!(0xFFA8_5B70, tower_climb_piece),
    f!(0xFFA8_56B0, tower_player_portrait),
    f!(0xFFA8_5580, tower_frame_box),
    f!(0xFFA8_47D0, tower_picked_flash),
    f!(0xFFA8_4800, tower_picked_flash_next),
    f!(0xFFA8_44F0, tower_picked_anim),
    f!(0xFFA8_46F0, tower_picked_anim_2),
    f!(0xFFA8_47A0, tower_picked_anim_done),
    f!(0xFFA8_3070, tower_title),
    f!(0xFFA8_57D0, tower_climb_objs),
    f!(0xFFA8_39E0, tower_pstk_ret),
    f!(0xFFA8_4D80, tower_zoom),
    f!(0xFFA8_4DD0, tower_zoom_start),
    f!(0xFFA8_4F30, tower_zoom_step),
    f!(0xFFA8_50C0, tower_zoom_held),
    f!(0xFFA8_5110, tower_zoom_done),
    f!(0xFFA8_5170, tower_climb_anim),
    f!(0xFFA8_5390, tower_climb_anim_step),
    f!(0xFFA8_7610, tower_skill_set),
    f!(0xFFA8_7750, tower_list_set),
    f!(0xFFA8_3C10, tower_pick_wait),
    f!(0xFFA8_3E20, tower_pick_wait_slept),
    f!(0xFFA8_4010, tower_pick_wait_moved),
    f!(0xFFA8_40C0, tower_pick_wait_tick),
    f!(0xFFA8_4110, tower_picked),
    f!(0xFFA8_42E0, tower_picked_slept),
    f!(0xFFA8_4490, tower_picked_done),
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
/// The projection table's "no change" entry (a lone RETS).
pub fn tower_proj_x_none(_c: &mut Ctx) {}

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

/// Palette A0 on A8 (A10 popped: the loop's continuation), 2 frames.
pub fn tower_flash_step(c: &mut Ctx) {
    c.mmfm_sp(&[10]);
    if c.call(super::objfx::obj_set_palette, 0xFFA8_48B0) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFA8_4900);
}

pub fn tower_flash_slept(c: &mut Ctx) {
    let to = c.a[10];
    super::jump_ptr(c, to);
}

/// A tower piece (A5 image...) at A10's position + (A6, A7), z 1F4h,
/// rising at 3 px/frame, linked after A10.
pub fn tower_climb_piece(c: &mut Ctx) {
    if c.call(super::create::obj_create_flag1, 0xFFA8_5BA0) {
        return;
    }
    c.a[0] = c.clr();
    let (a8, a10) = (c.a[8], c.a[10]);
    c.st_(a8, 1, c.a[0]);
    c.a[0] = c.movi(0x1F4);
    c.st_(a8 + 0xD0, 0, c.a[0]);
    c.a[0] = c.ld(a10 + 0x90, 0);
    c.a[1] = c.ld(a10 + 0xB0, 0);
    c.a[0] = c.add(c.a[0], c.a[6]);
    c.a[1] = c.add(c.a[1], c.a[7]);
    c.st_(a8 + 0x90, 0, c.a[0]);
    c.st_(a8 + 0xB0, 0, c.a[1]);
    c.mvm(a10, a8, 1);
    c.st_(a10, 1, a8);
    c.a[0] = c.movi(0xFFFD_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
}

/// A5 = the human player's portrait (FFA6A7A0 by character).
pub fn tower_player_portrait(c: &mut Ctx) {
    c.a[5] = c.ld(0x0106_0A30, 0);
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[5] = c.ld(0x0106_15E0, 0);
    }
    c.a[5] = c.sll(c.a[5], 5);
    c.a[5] = c.add(c.a[5], 0xFFA6_A7A0);
    c.a[5] = c.ld(c.a[5], 1);
}

/// A frame box (colour D0Dh, 3Fh x 34h) 2 up-left of A9.
pub fn tower_frame_box(c: &mut Ctx) {
    c.a[0] = c.movi(0xD0D);
    c.a[3] = c.movi(0x003F_0034);
    if c.call(super::create::box_obj_create, 0xFFA8_5600) {
        return;
    }
    for off in [0x90, 0xB0] {
        c.a[0] = c.ld(c.a[9] + off, 0);
        c.a[0] = c.sub(c.a[0], 2);
        c.st_(c.a[8] + off, 0, c.a[0]);
    }
}

/// Flash the chain of objects from A8 (linked through +1D0h) with
/// palette A9, one per 2 frames.
pub fn tower_picked_flash(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[9]);
    c.call(tower_flash_step, 0xFFA8_4800);
}

pub fn tower_picked_flash_next(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[8] + 0x1D0, 1);
    if !c.z() {
        return tower_picked_flash(c);
    }
    super::pstk_ret(c, 0xFFA8_4850);
}

/// The picked tower A11: link its pieces backwards (+1D0h), flash them
/// in palette FFA89070 then FFDB0720.
pub fn tower_picked_anim(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 6);
    c.a[0] = c.add(c.a[0], 0xFFA8_2F70);
    c.a[10] = c.ld(c.a[0] + 0x20, 1);
    c.a[10] = c.ld(c.a[10], 1);
    c.a[0] = c.mov(c.a[10]);
    loop {
        c.a[1] = c.ld(c.a[0] + 0x20, 1);
        if c.z() {
            break;
        }
        c.a[2] = c.ld(c.a[0], 1);
        c.st_(c.a[2] + 0x1D0, 1, c.a[0]);
        c.a[3] = c.mov(c.a[0]);
        c.a[0] = c.mov(c.a[2]);
    }
    c.a[11] = c.mov(c.a[3]);
    c.a[11] = c.ld(c.a[11] + 0x1D0, 1);
    c.a[8] = c.mov(c.a[11]);
    c.a[9] = c.movi(0xFFA8_9070);
    super::pstk_call(c, 0xFFA8_4680, 0xFFA8_47D0);
}

pub fn tower_picked_anim_2(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFDB_0720);
    c.a[8] = c.mov(c.a[11]);
    super::pstk_call(c, 0xFFA8_4730, 0xFFA8_47D0);
}

pub fn tower_picked_anim_done(c: &mut Ctx) {
    super::process::process_die(c);
}

/// The tower screen's title (sound 91h, text style C).
pub fn tower_title(c: &mut Ctx) {
    c.a[0] = c.movi(0x91);
    if c.call(super::sound::sound_call, 0xFFA8_30C0) {
        return;
    }
    c.a[8] = c.movi(0xFFA8_7570);
    c.a[9] = c.movi(0x0008_00C8);
    super::pstk_call(c, 0xFFA8_3120, 0xFFB6_2FE0);
}

/// The climber on top of tower list A11: a body (FFCE4B00) rising 3
/// px/frame on the last piece, with two parts beside it.
pub fn tower_climb_objs(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.neg(c.a[0]);
    c.a[0] = c.add(c.a[0], 0x0105_DBF0);
    c.a[10] = c.mov(c.a[0]);
    loop {
        c.a[10] = c.ld(c.a[10], 1);
        c.a[2] = c.ld(c.a[10], 1);
        c.a[2] = c.ld(c.a[2] + 0x20, 1);
        if c.z() {
            break;
        }
    }
    c.a[5] = c.movi(0xFFCE_4B00);
    if c.call(super::create::obj_create_flag1, 0xFFA8_58F0) {
        return;
    }
    let (a8, a10) = (c.a[8], c.a[10]);
    c.a[0] = c.movi(0xFFFD_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.mvm(a10 + 0x90, a8 + 0x90, 0);
    c.a[0] = c.ld(a10 + 0xB0, 0);
    c.a[1] = c.ld(a10 + 0x130, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(a8 + 0xB0, 0, c.a[0]);
    c.mvm(a10, a8, 1);
    c.st_(a10, 1, a8);
    c.a[10] = c.mov(a8);
    for (img, x, ret) in [(0xFFCE_4CB0, 0xFFFF_FF8B, 0xFFA8_5AD0), (0xFFCE_4D40, 0x6C, 0xFFA8_5B60)] {
        c.a[5] = c.movi(img);
        c.a[6] = c.movi(x);
        c.a[7] = c.movi(0x10);
        if c.call(tower_climb_piece, ret) {
            return;
        }
    }
}

/// MMFM A12,A7; EXGPC A7.
pub fn tower_pstk_ret(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA8_3A00);
}

/// Zoom the tower view out from 4x (16 frames' wait, a whoosh), then
/// back to the caller.
pub fn tower_zoom(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.call(super::process::process_sleep, 0xFFA8_4DD0);
}

pub fn tower_zoom_start(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFA8_4D00);
    if c.call(tower_table_get, 0xFFA8_4E20) {
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    c.st_(0x0106_2EF0, 1, c.a[0]);
    c.a[0] = c.movi(0x19);
    if c.call(super::sound::sound_call, 0xFFA8_4EB0) {
        return;
    }
    c.a[9] = c.movi(0x0400_0400);
    tower_zoom_wait(c);
}

fn tower_zoom_wait(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA8_4F30);
}

pub fn tower_zoom_step(c: &mut Ctx) {
    c.st_(0x0106_2EB0, 1, c.a[9]);
    c.a[9] = c.sub(c.a[9], 0x0010_0010);
    c.cmp(c.a[9], 0x0100_0100);
    if !c.z() {
        return tower_zoom_wait(c);
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2F30, 1, c.a[0]);
    c.st_(0x0106_2EF0, 1, c.a[0]);
    c.st_(0x0106_2EB0, 1, c.a[9]);
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFA8_50C0);
}

pub fn tower_zoom_held(c: &mut Ctx) {
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFA8_5110);
}

pub fn tower_zoom_done(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_D850, 1, c.a[0]);
    tower_pstk_ret(c);
}

/// The climber goes up the picked tower (3 px/frame) until it is near
/// the top (y A7h) or the player has pressed 16 frames of buttons.
pub fn tower_climb_anim(c: &mut Ctx) {
    if c.call(tower_climb_objs, 0xFFA8_5190) || c.call(tower_player_portrait, 0xFFA8_51B0) {
        return;
    }
    c.a[6] = c.movi(0x20);
    c.a[7] = c.movi(0xFFFF_FFB6);
    if c.call(tower_climb_piece, 0xFFA8_5210) {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    if c.call(tower_frame_box, 0xFFA8_5240) {
        return;
    }
    let (a8, a10) = (c.a[8], c.a[10]);
    c.mvm(a10, a8, 1);
    c.st_(a10, 1, a8);
    c.a[0] = c.movi(0xFFFD_0000);
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0106_2170, 0, c.a[0]);
    c.a[11] = c.movi(0x10);
    tower_climb_wait(c);
}

fn tower_climb_wait(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA8_5390);
}

pub fn tower_climb_anim_step(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[1] = c.movi(0x0007_0070);
    c.a[3] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[3], 1);
    if !c.z() {
        c.a[1] = c.movi(0x0070_7000);
    }
    c.a[0] = c.and(c.a[0], c.a[1]);
    let mut done = false;
    if !c.z() {
        c.a[11] = c.dec(c.a[11], 1);
        done = c.z();
    }
    if !done {
        c.a[0] = c.ld(c.a[10] + 0xB0, 0);
        c.cmp(c.a[0], 0xA7);
        if c.cc(Cc::Gt) {
            return tower_climb_wait(c);
        }
    }
    c.a[0] = c.movk(1);
    c.st_(0x0106_2170, 0, c.a[0]);
    tower_pstk_ret(c);
}

/// The CPU skill for the tower picked (0-3).
pub fn tower_skill_set(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FB0, 0);
    c.cmp(c.a[0], 3);
    if c.cc(Cc::Ls) {
    } else {
        c.a[0] = c.movk(3);
    }
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFFA8_7710);
    c.a[0] = c.ld(c.a[0], 0);
    c.call(super::cpu::cpu_skill_set, 0xFFA8_7700);
}

/// The tower's fighter list: the base (FFA879A0h unless set) plus the
/// cpu level's offset.
pub fn tower_list_set(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2F90, 1);
    if c.z() {
        c.a[0] = c.movi(0xFFA8_79A0);
    }
    c.a[1] = c.mov(c.a[11]);
    if c.call(super::cpu::cpu_level_get, 0xFFA8_7800) {
        return;
    }
    c.a[1] = c.sll(c.a[1], 4);
    c.a[1] = c.add(c.a[1], 0xFFA8_78A0);
    c.a[1] = c.ld(c.a[1], 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(0x0106_22B0, 1, c.a[0]);
}

/// The tower choice (1C0h frames): the side's buttons (bits at 230h of
/// 187FF80) end it; up/down (stick at 250h, 10-frame repeat) move the
/// choice A11 between 0 and 3 (tower_pick_image).
pub fn tower_pick_wait(c: &mut Ctx) {
    c.a[11] = c.clr();
    c.a[10] = c.clr();
    c.a[2] = c.movi(0x0007_0070);
    c.a[3] = c.movi(0x0187_FF80);
    c.a[7] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[7], 1);
    if !c.z() {
        c.a[2] = c.movi(0x0070_7000);
        c.a[3] = c.movi(0x0187_FF88);
    }
    let a13 = c.a[13];
    c.st_(a13 + 0x230, 1, c.a[2]);
    c.st_(a13 + 0x250, 1, c.a[3]);
    c.a[0] = c.movi(0x1C0);
    tower_pick_wait_sleep(c);
}

fn tower_pick_wait_sleep(c: &mut Ctx) {
    let a13 = c.a[13];
    c.st_(a13 + 0x270, 0, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA8_3E20);
}

pub fn tower_pick_wait_slept(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[10]);
    if !c.z() {
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            return tower_pick_wait_tick(c);
        }
    }
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    let a13 = c.a[13];
    c.a[1] = c.ld(a13 + 0x230, 1);
    c.a[0] = c.and(c.a[0], c.a[1]);
    if !c.z() {
        return tower_pstk_ret(c);
    }
    c.a[0] = c.ld(a13 + 0x250, 1);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[0] = c.not(c.a[0]);
    c.a[0] = c.and(c.a[0], 0xF);
    if c.z() {
        return tower_pick_wait_tick(c);
    }
    c.a[10] = c.movk(0xA);
    if c.btst(c.a[0], 2) {
        c.cmp(c.a[11], 0);
        if c.z() {
            return tower_pick_wait_tick(c);
        }
        c.a[11] = c.dec(c.a[11], 1);
        c.a[1] = c.movi(0xFFB8);
        if super::call_ptr(c, 0xFFA8_5DF0, 0xFFA8_4010) {
            return;
        }
        return tower_pick_wait_tick(c);
    }
    if !c.btst(c.a[0], 3) {
        return tower_pick_wait_tick(c);
    }
    c.cmp(c.a[11], 3);
    if c.z() {
        return tower_pick_wait_tick(c);
    }
    c.a[11] = c.inc(c.a[11], 1);
    c.a[1] = c.movi(0x48);
    if super::call_ptr(c, 0xFFA8_5DF0, 0xFFA8_40C0) {
        return;
    }
    tower_pick_wait_tick(c);
}

pub fn tower_pick_wait_moved(c: &mut Ctx) {
    tower_pick_wait_tick(c);
}

pub fn tower_pick_wait_tick(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x270, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return tower_pick_wait_sleep(c);
    }
    tower_pstk_ret(c);
}

/// The tower is chosen: sound 447h, tower_picked_anim, process id 8
/// killed, 40h frames of the A8 animation (FFA74CC0), both objects
/// deleted, the tower's sound (A11), 8 ticks, back (tower_pstk_ret).
pub fn tower_picked(c: &mut Ctx) {
    c.a[3] = c.movi(0x447);
    if super::call_ptr(c, 0xFFB5_A110, 0xFFA8_4160) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA8_44F0);
    if c.call(super::process::process_create, 0xFFA8_41E0) {
        return;
    }
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a12, a9) = (c.a[12], c.a[9]);
    c.wl(a12, a9);
    c.a[0] = c.movi(8);
    if c.call(super::process::process_kill_id, 0xFFA8_4240) {
        return;
    }
    c.a[9] = c.movi(0xFFA7_4CC0);
    c.a[10] = c.movi(0x40);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA8_42E0);
}

pub fn tower_picked_slept(c: &mut Ctx) {
    if c.call(super::objfx::anim_step_b, 0xFFA8_4310) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        c.a[0] = c.movi(1);
        c.call(super::process::process_sleep, 0xFFA8_42E0);
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete_list1, 0xFFA8_4360) {
        return;
    }
    let a12 = c.a[12];
    c.a[0] = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    if c.call(super::obj::obj_delete_list1, 0xFFA8_43B0) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFFA8_44B0);
    c.a[0] = c.ld(c.a[0], 0);
    if c.call(super::sound::sound_call, 0xFFA8_4440) {
        return;
    }
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFA8_4490);
}

pub fn tower_picked_done(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA8_39E0);
}
