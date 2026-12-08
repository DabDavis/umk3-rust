//! Object allocation and the display lists (FF806E80-FF8077F0).
//!
//! Objects are 210h-bit blocks on obj_free; the display lists
//! (obj_list0..2) are kept sorted by z (+C0h), then ypos (+A0h).

use super::sym::*;
use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF80_6E80, obj_alloc),
    f!(0xFF80_70B0, obj_insert_list1),
    f!(0xFF80_7170, obj_insert_list),
    f!(0xFF80_71B0, obj_insert),
    f!(0xFF9B_6660, obj_insert_a8),
    f!(0xFF80_7350, obj_remove_list2),
    f!(0xFF80_73B0, obj_remove_list1),
    f!(0xFF80_7410, obj_remove_list_a4),
    f!(0xFF80_7440, obj_remove),
    f!(0xFF80_7650, obj_list0_free_flags),
    f!(0xFF80_5A70, obj_lists_sort),
    f!(0xFF80_5BB0, obj_list_sort),
    f!(0xFF9B_7110, obj_side_change),
    f!(0xFF9B_6EB0, obj_list_free),
    f!(0xFF9A_E190, list_append),
    f!(0xFF9B_6620, obj_insert_a8_list1),
    f!(0xFF9B_60F0, objects_reset),
    f!(0xFF9B_6DD0, obj_list_append),
    f!(0xFF80_5DF0, obj_screen_pos),
];

const OBJ_SIZE: u32 = 0x210;
const SCALE: u32 = 0x180;

/// A0 = a cleared object from obj_free (scale 1000100h), or 0 (Z set).
pub fn obj_alloc(c: &mut Ctx) {
    let (s1, s2) = (c.a[1], c.a[2]);
    c.a[0] = c.ld(OBJ_FREE, 1);
    if c.a[0] != 0 {
        let o = c.a[0];
        c.a[2] = c.ld(o, 1);
        c.st_(OBJ_FREE, 1, c.a[2]);
        c.a[2] = c.clr();
        c.a[1] = c.movi(0x1F);
        c.a[0] = c.add(c.a[0], 0x20);
        c.a[1] = c.srl(c.a[1], 1);
        if c.c() {
            let a = c.a[0];
            c.st_(a, 0, 0);
            c.a[0] = c.a[0].wrapping_add(c.fsize(0));
        }
        loop {
            let a = c.a[0];
            c.st_(a, 1, 0);
            c.a[0] = c.a[0].wrapping_add(c.fsize(1));
            c.a[1] = c.a[1].wrapping_sub(1);
            if c.a[1] == 0 {
                break;
            }
        }
        c.a[0] = c.sub(c.a[0], OBJ_SIZE);
        c.a[2] = c.movi(0x0100_0100);
        let a = c.a[0];
        c.st_(a + SCALE, 1, 0x0100_0100);
    }
    c.a[1] = s1;
    c.a[2] = s2;
}

/// A0 = object, A4 = list head: insert it sorted.
fn insert(c: &mut Ctx) {
    let o = c.a[0];
    c.a[1] = c.ld(o + 0xC0, 1);
    c.a[5] = c.ld(o + 0xA0, 1);
    loop {
        c.a[2] = c.mov(c.a[4]);
        c.a[4] = c.ld(c.a[2], 1);
        if c.a[4] == 0 {
            break;
        }
        c.a[3] = c.ld(c.a[4] + 0xC0, 1);
        c.cmp(c.a[1], c.a[3]);
        if c.cc(crate::ctx::Cc::Gt) {
            continue;
        }
        if c.cc(crate::ctx::Cc::Lt) {
            break;
        }
        c.a[3] = c.ld(c.a[4] + 0xA0, 1);
        c.cmp(c.a[5], c.a[3]);
        if !c.cc(crate::ctx::Cc::Gt) {
            break;
        }
    }
    let (a4, a2) = (c.a[4], c.a[2]);
    c.st_(o, 1, a4);
    c.st_(a2, 1, o);
}

fn insert_into(c: &mut Ctx, list: Option<u32>) {
    let save = c.a;
    match list {
        Some(l) => c.a[4] = c.movi(l),
        None => c.a[4] = c.mov(c.b[4]),
    }
    insert(c);
    c.a[1..6].copy_from_slice(&save[1..6]);
}

pub fn obj_insert(c: &mut Ctx) {
    insert_into(c, Some(OBJ_LIST0))
}
pub fn obj_insert_list1(c: &mut Ctx) {
    insert_into(c, Some(OBJ_LIST1))
}
/// B4 = list.
pub fn obj_insert_list(c: &mut Ctx) {
    insert_into(c, None)
}
pub fn obj_insert_a8(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    obj_insert(c);
}

/// A0 = object, A4 = list (or `list`): unlink it and free it; A0 A2-A4
/// A8 kept.
fn remove(c: &mut Ctx, list: Option<u32>) {
    let save = c.a;
    if let Some(l) = list {
        c.a[4] = c.movi(l);
    }
    loop {
        c.a[2] = c.mov(c.a[4]);
        c.a[4] = c.ld(c.a[2], 1);
        if c.a[4] == 0 {
            panic!("obj_remove: {:08X} not on the list (SYSTEM LOCK UP - 10)", c.a[0]);
        }
        c.cmp(c.a[0], c.a[4]);
        if c.a[0] == c.a[4] {
            break;
        }
    }
    let (o, prev) = (c.a[0], c.a[2]);
    c.mvm(o, prev, 1);
    c.a[2] = c.ld(OBJ_FREE, 1);
    c.st_(o, 1, c.a[2]);
    c.st_(OBJ_FREE, 1, o);
    for r in [0, 2, 3, 4, 8] {
        c.a[r] = save[r];
    }
}

pub fn obj_remove(c: &mut Ctx) {
    remove(c, Some(OBJ_LIST0))
}
pub fn obj_remove_list1(c: &mut Ctx) {
    remove(c, Some(OBJ_LIST1))
}
pub fn obj_remove_list2(c: &mut Ctx) {
    remove(c, Some(OBJ_LIST2))
}
pub fn obj_remove_list_a4(c: &mut Ctx) {
    remove(c, None)
}

/// Free every object on obj_list0 whose +1C0h & A1 == A0 & A1.
pub fn obj_list0_free_flags(c: &mut Ctx) {
    let save = c.a;
    c.a[2] = c.movi(OBJ_LIST0);
    c.a[0] = c.and(c.a[0], c.a[1]);
    loop {
        c.a[3] = c.mov(c.a[2]);
        c.a[2] = c.ld(c.a[2], 1);
        if c.a[2] == 0 {
            break;
        }
        c.a[4] = c.ld(c.a[2] + 0x1C0, 0);
        c.a[4] = c.and(c.a[4], c.a[1]);
        c.cmp(c.a[4], c.a[0]);
        if c.a[4] != c.a[0] {
            continue;
        }
        let (o, prev) = (c.a[2], c.a[3]);
        c.mvm(o, prev, 1);
        c.a[5] = c.ld(OBJ_FREE, 1);
        c.st_(o, 1, c.a[5]);
        c.st_(OBJ_FREE, 1, o);
        c.a[2] = c.mov(c.a[3]);
    }
    for r in [0, 2, 3, 4, 5] {
        c.a[r] = save[r];
    }
}

/// The main loop's idle work while it waits for a frame: one sorting pass
/// over each display list.
pub fn obj_lists_sort(c: &mut Ctx) {
    let save = c.a;
    for (l, ret) in [(OBJ_LIST0, 0xFF80_5AE0), (OBJ_LIST1, 0xFF80_5B30), (OBJ_LIST2, 0xFF80_5B80)] {
        c.a[0] = c.movi(l);
        c.call(obj_list_sort, ret);
    }
    for r in [0, 1, 2, 4, 5, 7, 8] {
        c.a[r] = save[r];
    }
}

/// A0 = list head: one bubble pass, by z (+C0h) then ypos (+A0h); each
/// out-of-order object is moved one place up (with interrupts off).
pub fn obj_list_sort(c: &mut Ctx) {
    c.a[1] = c.movi(0x8000_0000);
    c.a[5] = c.movi(0x8000_0000);
    c.a[2] = c.ld(c.a[0], 1);
    while c.a[2] != 0 {
        let o = c.a[2];
        c.a[8] = c.ld(o + 0xC0, 1);
        c.a[7] = c.ld(o + 0xA0, 1);
        c.cmp(c.a[8], c.a[1]);
        let swap = if c.cc(crate::ctx::Cc::Gt) {
            false
        } else if c.cc(crate::ctx::Cc::Lt) {
            true
        } else {
            c.cmp(c.a[7], c.a[5]);
            !c.cc(crate::ctx::Cc::Ge)
        };
        if swap {
            // PUSHST; DINT ... POPST: ST as before
            let st = c.st;
            let sp = c.sp.wrapping_sub(0x20);
            c.wl(sp, st);
            let (prev, before) = (c.a[0], c.a[4]);
            c.st_(before, 1, o);
            c.mvm(o, prev, 1);
            c.st_(o, 1, prev);
            c.st = st;
            c.a[4] = c.mov(o);
        } else {
            c.a[4] = c.mov(c.a[0]);
            c.a[0] = c.mov(o);
            c.a[1] = c.mov(c.a[8]);
            c.a[5] = c.mov(c.a[7]);
        }
        c.a[2] = c.ld(c.a[0], 1);
    }
}

/// Every object after A0 in its list whose side (+1C0h) is A1 gets A2.
pub fn obj_side_change(c: &mut Ctx) {
    c.push(c.a[3]);
    loop {
        c.a[0] = c.ld(c.a[0], 1);
        if c.z() {
            break;
        }
        let a = c.a[0].wrapping_add(0x1C0);
        c.a[3] = c.ld(a, 0);
        c.cmp(c.a[3], c.a[1]);
        if c.z() {
            c.st_(a, 0, c.a[2]);
        }
    }
    c.a[3] = c.pop();
}

/// Free every object of the list at A2 (palettes released) and empty it.
pub fn obj_list_free(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[2], 1);
    if c.z() {
        return;
    }
    c.a[1] = c.clr();
    c.st_(c.a[2], 1, c.a[1]);
    loop {
        c.a[1] = c.ld(c.a[0], 1);
        if c.call(super::obj::obj_palette_release, 0xFF9B_6F40) {
            return;
        }
        c.a[2] = c.ld(OBJ_FREE, 1);
        c.st_(c.a[0], 1, c.a[2]);
        c.st_(OBJ_FREE, 1, c.a[0]);
        c.a[0] = c.mov(c.a[1]);
        if c.z() {
            break;
        }
    }
}

/// Append A14 at the end of the list at A0 (A14 ends it).
pub fn list_append(c: &mut Ctx) {
    loop {
        c.a[1] = c.mov(c.a[0]);
        c.a[0] = c.ld(c.a[0], 1);
        if c.z() {
            break;
        }
    }
    c.st_(c.a[1], 1, c.a[14]);
    c.a[0] = c.clr();
    c.st_(c.a[14], 1, c.a[0]);
}

pub fn obj_insert_a8_list1(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    obj_insert_list1(c);
}

/// Empty every object list; chain the 166h+1 free objects (210h bits
/// each from 102D6F0).
pub fn objects_reset(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2160, 0, c.a[0]);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x0105_DB10);
    loop {
        let a = c.a[1];
        c.st_(a, 1, c.a[0]);
        c.a[1] = a.wrapping_add(c.fsize(1));
        c.cmp(c.a[1], 0x0105_DC70);
        if c.z() {
            break;
        }
    }
    c.a[1] = c.movi(0x0102_D6F0);
    c.st_(OBJ_FREE, 1, c.a[1]);
    c.a[3] = c.movi(0x166);
    loop {
        c.a[2] = c.mov(c.a[1]);
        c.a[1] = c.add(c.a[1], 0x210);
        c.st_(c.a[2], 1, c.a[1]);
        c.a[3] = c.a[3].wrapping_sub(1);
        if c.a[3] == 0 {
            break;
        }
    }
}

/// List *A0 appended to the end of list A1; *A0 emptied.
pub fn obj_list_append(c: &mut Ctx) {
    c.mmtm_sp(&[2, 14]);
    c.a[14] = c.clr();
    let a0 = c.a[0];
    c.a[2] = c.ld(a0, 1);
    let a1 = c.a[1];
    c.a[3] = c.ld(a1, 1);
    if !c.z() {
        loop {
            c.a[1] = c.mov(c.a[3]);
            let a3 = c.a[3];
            c.a[3] = c.ld(a3, 1);
            if c.z() {
                break;
            }
        }
    }
    let (a0, a1) = (c.a[0], c.a[1]);
    c.st_(a0, 1, c.a[14]);
    c.st_(a1, 1, c.a[2]);
    c.mmfm_sp(&[2, 14]);
}

/// Z set when the object A8 (its position less the scroll, plus its
/// size 120h) is inside the window 10608E0..1060900; registers kept.
pub fn obj_screen_pos(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3]);
    c.a[2] = c.ld(0x0106_08E0, 1);
    c.a[3] = c.ld(0x0106_0900, 1);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[1] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.sll(c.a[0], 0x10);
    c.a[0] = c.movx(c.a[1], c.a[0]);
    c.a[1] = c.ld(0x0105_D890, 1);
    c.a[4] = c.ld(0x0105_DAE0, 0);
    c.a[1] = c.movx(c.a[4], c.a[1]);
    c.a[0] = c.subxy(c.a[0], c.a[1]);
    c.a[1] = c.ld(c.a[8] + 0x120, 1);
    c.a[1] = c.addxy(c.a[1], c.a[0]);
    let mut out = true;
    c.cmpxy(c.a[0], c.a[3]);
    if c.c() && c.cc(crate::ctx::Cc::Vs) {
        c.cmpxy(c.a[1], c.a[2]);
        if !c.cc(crate::ctx::Cc::Ls) && !c.cc(crate::ctx::Cc::Lt) {
            out = false;
        }
    }
    if out {
        c.a[0] = c.movk(1);
        c.a[0] = c.mov(c.a[0]);
    } else {
        c.a[0] = c.clr();
    }
    c.mmfm_sp(&[0, 1, 2, 3]);
}
