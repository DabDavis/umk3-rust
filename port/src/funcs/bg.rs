//! Background streaming (FF9669A0-FF9680A0): background blocks become
//! objects as they scroll into the window around the screen and are
//! freed when they leave it.

use super::sym::*;
use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF96_69A0, bg_block_search),
    f!(0xFF96_6C60, bg_layer_stream),
    f!(0xFF94_7A90, bg_stream),
    f!(0xFF94_7C30, bg_layer_window),
    f!(0xFF96_6E80, bg_modules_spawn),
    f!(0xFF96_7250, bg_module_spawn),
    f!(0xFF96_7840, bg_block_obj),
    f!(0xFF96_7DA0, bg_cull),
    f!(0xFF96_6600, bg_clear),
    f!(0xFF9B_62A0, scroll_all_set),
    f!(0xFF96_1FD0, stage_bg_finish),
    f!(0xFF95_A460, obj_set_xy_scrolled),
    f!(0xFF94_80F0, stage_bg_setup),
    f!(0xFF94_7900, stage_bg_load),
    f!(0xFF95_00C0, dl_y_accum),
    f!(0xFF95_0170, dl_layer_switch),
    f!(0xFF95_0080, dl_y_scroll),
    f!(0xFF94_EB70, level_debris_obj_c),
    f!(0xFF94_EBB0, level_debris_obj_b),
    f!(0xFF94_EBF0, level_debris_obj),
    f!(0xFF94_CE50, level_change_proc),
    f!(0xFF94_D4C0, level_change_rising),
    f!(0xFF94_DE00, level_change_waiting),
    f!(0xFF94_DFE0, level_change_dropping),
    f!(0xFF94_E260, level_change_settling),
    f!(0xFF94_E860, level_change_music),
    f!(0xFF94_E930, level_change_music_2),
    f!(0xFF94_E950, level_change_music_3),
    f!(0xFF94_E970, level_change_music_4),
    f!(0xFF94_E9C0, level_change_music_5),
    f!(0xFF94_EAA0, level_change_sound),
    f!(0xFF94_EB60, level_change_sound_slept),
    f!(0xFF95_2D70, stage_init_scorpion_lair),
    f!(0xFF98_E940, gradient_backdrop),
    f!(0xFF98_E9C0, gradient_backdrop_b),
    f!(0xFF98_ED10, gradient_backdrop_c),
    f!(0xFF94_7A10, bg_stream_proc),
    f!(0xFF94_7A80, bg_stream_proc_b),
];

/// Added to the window: 10608E0 to its top left, 1060900 to its bottom right.
const WIN_ADD_TL: u32 = 0x0106_08E0;
const WIN_ADD_BR: u32 = 0x0106_0900;
const XPOS_INT: u32 = 0x90;
const YPOS_INT: u32 = 0xB0;
/// A background object's +20h points at its block's byte in the module
/// table; bit 7 = "has an object".
const BLOCK: u32 = 0x20;
const PALETTE: u32 = 0x140;
const BLIT_PARTS: u32 = 0x1A0;

/// A8 = the list head before the first object, A4 = the window's top left
/// (y:x), A3 = its bottom right: objects wholly outside are unlinked,
/// their palettes released, their blocks marked unspawned, and freed.
pub fn bg_cull(c: &mut Ctx) {
    loop {
        c.a[9] = c.mov(c.a[8]);
        let p = c.a[9];
        c.a[8] = c.ld(p, 1);
        if c.z() {
            return;
        }
        let o = c.a[8];
        c.a[7] = c.ld(o + XPOS_INT, 0);
        c.cmpxy(c.a[4], c.a[7]);
        if !c.cc(Cc::Vs) {
            c.a[0] = c.ld(o + YPOS_INT, 0);
            c.a[0] = c.sll(c.a[0], 0x10);
            c.cmpxy(c.a[4], c.a[0]);
            if !c.c() {
                c.a[1] = c.ld(o + BLIT_PARTS, 1);
                let b = c.a[1];
                c.a[6] = c.ld(b, 0);
                c.a[7] = c.add(c.a[7], c.a[6]);
                c.cmpxy(c.a[7], c.a[3]);
                if !c.cc(Cc::Vs) {
                    c.a[7] = c.ld(b + 0x10, 0);
                    c.a[7] = c.sll(c.a[7], 0x10);
                    c.a[0] = c.add(c.a[0], c.a[7]);
                    c.cmpxy(c.a[0], c.a[3]);
                    if !c.c() {
                        continue;
                    }
                }
            }
        }
        // off the window
        c.a[0] = c.ld(o + PALETTE, 0);
        if !c.z() {
            c.call(super::palette::palette_release, 0xFF96_7F90);
        }
        let o = c.a[8];
        c.a[0] = c.ld(o + BLOCK, 1);
        let b = c.a[0];
        c.a[7] = c.ldb(b);
        c.a[7] = c.and(c.a[7], 0x7F);
        c.stb(b, c.a[7]);
        c.mvm(o, c.a[9], 1);
        c.a[0] = c.ld(OBJ_FREE, 1);
        c.st_(o, 1, c.a[0]);
        c.st_(OBJ_FREE, 1, o);
        c.a[8] = c.mov(c.a[9]);
    }
}

/// A0 = x, A1..A2 = a table of 40h-bit blocks sorted by their x (word at
/// +10h): A0 = the first block at or past x (its +0), or 0. A binary
/// search down to 5 blocks, then a scan.
pub fn bg_block_search(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 8, 9, 10]);
    c.a[9] = c.clr();
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.a[2] = c.srl(c.a[2], 6);
    c.a[1] = c.add(c.a[1], 0x10);
    c.a[14] = c.movk(5);
    loop {
        c.a[10] = c.mov(c.a[2]);
        c.a[10] = c.sub(c.a[10], c.a[9]);
        c.cmp(c.a[10], c.a[14]);
        if c.cc(Cc::Le) {
            break;
        }
        c.a[10] = c.srl(c.a[10], 1);
        c.a[10] = c.add(c.a[10], c.a[9]);
        c.a[8] = c.mov(c.a[10]);
        c.a[8] = c.sll(c.a[8], 6);
        c.a[8] = c.add(c.a[8], c.a[1]);
        let p = c.a[8];
        c.a[8] = c.ld(p, 0);
        c.cmp(c.a[8], c.a[0]);
        if c.cc(Cc::Lt) {
            c.a[9] = c.mov(c.a[10]);
        } else {
            c.a[2] = c.mov(c.a[10]);
        }
    }
    c.a[9] = c.sll(c.a[9], 6);
    c.a[2] = c.sll(c.a[2], 6);
    c.a[9] = c.add(c.a[9], c.a[1]);
    c.a[2] = c.add(c.a[2], c.a[1]);
    c.a[8] = c.movi(0x40);
    loop {
        let p = c.a[9];
        c.a[10] = c.ld(p, 0);
        c.cmp(c.a[10], c.a[0]);
        if c.cc(Cc::Ge) {
            c.a[0] = c.mov(c.a[9]);
            c.a[0] = c.sub(c.a[0], 0x10);
            break;
        }
        c.a[9] = c.add(c.a[9], c.a[8]);
        c.cmp(c.a[9], c.a[2]);
        if !c.cc(Cc::Le) {
            c.a[0] = c.clr();
            break;
        }
    }
    c.mmfm_sp(&[1, 2, 8, 9, 10]);
}

/// A0 = the module list (a module pointer, then x and y words: 8000h =
/// at the previous module's end, 8001h = at its start), A3/A4 = the
/// window, A7 = the modules' spawned-byte table: spawn the module's blocks
/// that are in the window, positioned by the module's offset (A9).
pub fn bg_modules_spawn(c: &mut Ctx) {
    c.a[9] = c.clr();
    c.a[11] = c.clr();
    c.a[6] = c.mov(c.a[7]);
    c.a[7] = c.mov(c.a[6]);
    let p = c.a[0];
    c.a[8] = c.ld(p, 1);
    c.a[0] = p.wrapping_add(0x20);
    let m = c.a[8];
    c.a[10] = c.ld(m, 1);
    c.a[8] = m.wrapping_add(0x20);
    let p = c.a[0];
    c.a[14] = c.ld(p, 0);
    c.a[0] = p.wrapping_add(c.fsize(0));
    c.a[14] = c.zext(c.a[14], 0);
    c.cmp(c.a[14], 0x8000);
    if c.z() {
        c.a[14] = c.mov(c.a[11]);
        c.a[14] = c.subxy(c.a[14], c.a[10]);
    } else {
        c.cmp(c.a[14], 0x8001);
        if c.z() {
            c.a[14] = c.mov(c.a[11]);
        }
    }
    let p = c.a[0];
    c.a[5] = c.ld(p, 0);
    c.a[0] = p.wrapping_add(c.fsize(0));
    c.a[5] = c.zext(c.a[5], 0);
    c.cmp(c.a[5], 0x8000);
    if c.z() {
        c.a[5] = c.mov(c.a[11]);
        c.a[5] = c.subxy(c.a[5], c.a[10]);
    } else {
        c.cmp(c.a[5], 0x8001);
        if c.z() {
            c.a[5] = c.mov(c.a[11]);
        } else {
            c.a[5] = c.sll(c.a[5], 0x10);
        }
    }
    c.a[14] = c.movy(c.a[5], c.a[14]);
    c.a[9] = c.mov(c.a[14]);
    c.a[11] = c.mov(c.a[9]);
    c.a[11] = c.addxy(c.a[11], c.a[10]);
    let m = c.a[8];
    c.a[10] = c.ld(m, 0);
    c.a[8] = m.wrapping_add(c.fsize(0));
    c.a[6] = c.add(c.a[6], c.a[10]);
    c.cmpxy(c.a[11], c.a[3]);
    if c.cc(Cc::Vs) || c.c() {
        return;
    }
    c.cmpxy(c.a[4], c.a[9]);
    if c.cc(Cc::Vs) || c.c() {
        return;
    }
    let m = c.a[8];
    c.a[1] = c.ld(m, 1);
    c.a[2] = c.mov(c.a[10]);
    c.a[2] = c.sll(c.a[2], 6);
    c.a[2] = c.add(c.a[2], c.a[1]);
    c.a[5] = c.ld(m + 0x20, 1);
    c.a[10] = c.ld(m + 0x40, 1);
    c.a[8] = m.wrapping_add(0x60);
    c.a[3] = c.subxy(c.a[3], c.a[9]);
    c.a[4] = c.subxy(c.a[4], c.a[9]);
    c.call(bg_module_spawn, 0xFF96_7220);
    c.a[3] = c.addxy(c.a[3], c.a[9]);
    c.a[4] = c.addxy(c.a[4], c.a[9]);
}

/// Block A0's size entry: A14 = A5 + (its +30h low 12 bits) * 50h.
fn size_entry(c: &mut Ctx, tmp: usize) {
    let b = c.a[0];
    c.a[14] = c.ld(b + 0x30, 0);
    c.a[14] = c.sll(c.a[14], 0x14);
    c.a[14] = c.srl(c.a[14], 0x14);
    c.a[tmp] = c.mov(c.a[14]);
    c.a[14] = c.sll(c.a[14], 6);
    c.a[tmp] = c.sll(c.a[tmp], 4);
    c.a[14] = c.add(c.a[14], c.a[tmp]);
    c.a[14] = c.add(c.a[14], c.a[5]);
}

/// A1..A2 = the module's blocks (sorted by x), A3/A4 = the window
/// relative to the module, A5 = sizes, A7 = spawned bytes, A10 =
/// palettes: give each block in the window without an object one.
pub fn bg_module_spawn(c: &mut Ctx) {
    c.mmtm_sp(&[0, 6, 7, 11]);
    c.a[0] = c.movx(c.a[3], c.a[0]);
    c.a[0] = c.sext(c.a[0], 0);
    c.a[0] = c.sub(c.a[0], 0xFA);
    c.call(bg_block_search, 0xFF96_72D0);
    if !c.z() {
        spawn_blocks(c);
    }
    c.mmfm_sp(&[0, 6, 7, 11]);
}

fn spawn_blocks(c: &mut Ctx) {
    c.a[6] = c.movi(0x40);
    c.a[8] = c.mov(c.a[0]);
    c.a[8] = c.sub(c.a[8], c.a[1]);
    c.a[8] = c.srl(c.a[8], 6);
    c.a[8] = c.add(c.a[8], c.a[7]);
    c.a[8] = c.sub(c.a[8], 8);
    c.a[0] = c.sub(c.a[0], c.a[6]);
    // blocks starting left of the window's right edge
    loop {
        c.a[8] = c.inc(c.a[8], 1);
        c.a[0] = c.add(c.a[0], c.a[6]);
        c.cmp(c.a[0], c.a[2]);
        if c.cc(Cc::Ge) {
            return;
        }
        let s = c.a[8];
        c.a[11] = c.ldb(s);
        if c.cc(Cc::Mi) {
            continue;
        }
        let b = c.a[0];
        c.a[11] = c.ld(b + 0x10, 0);
        c.cmpxy(c.a[11], c.a[3]);
        if !c.cc(Cc::Vs) {
            break;
        }
        size_entry(c, 1);
        let e = c.a[14];
        c.a[1] = c.ld(e, 0);
        c.a[1] = c.add(c.a[1], c.a[11]);
        c.cmpxy(c.a[1], c.a[3]);
        if c.cc(Cc::Vs) {
            continue;
        }
        c.a[1] = c.ld(b + 0x20, 0);
        c.a[1] = c.sll(c.a[1], 0x10);
        c.cmpxy(c.a[4], c.a[1]);
        if c.c() {
            continue;
        }
        c.a[11] = c.ld(e + 0x10, 0);
        c.a[11] = c.sll(c.a[11], 0x10);
        c.a[1] = c.add(c.a[1], c.a[11]);
        c.cmpxy(c.a[1], c.a[3]);
        if c.c() {
            continue;
        }
        c.a[7] = c.mov(c.a[0]);
        c.call(bg_block_obj, 0xFF96_75B0);
        if c.c() {
            return;
        }
    }
    // the rest, up to the first starting past the window
    c.a[8] = c.dec(c.a[8], 1);
    c.a[0] = c.sub(c.a[0], c.a[6]);
    loop {
        c.a[8] = c.inc(c.a[8], 1);
        c.a[0] = c.add(c.a[0], c.a[6]);
        c.cmp(c.a[0], c.a[2]);
        if c.cc(Cc::Ge) {
            return;
        }
        let s = c.a[8];
        c.a[11] = c.ldb(s);
        if c.cc(Cc::Mi) {
            continue;
        }
        let b = c.a[0];
        c.a[1] = c.ld(b + 0x20, 0);
        c.a[1] = c.sll(c.a[1], 0x10);
        c.cmpxy(c.a[4], c.a[1]);
        if c.c() {
            continue;
        }
        size_entry(c, 11);
        let e = c.a[14];
        c.a[11] = c.ld(e + 0x10, 0);
        c.a[11] = c.sll(c.a[11], 0x10);
        c.a[1] = c.add(c.a[1], c.a[11]);
        c.cmpxy(c.a[1], c.a[3]);
        if c.c() {
            continue;
        }
        c.a[1] = c.ld(b + 0x10, 0);
        c.cmpxy(c.a[4], c.a[1]);
        if c.cc(Cc::Vs) {
            return;
        }
        c.a[7] = c.mov(c.a[0]);
        c.call(bg_block_obj, 0xFF96_7800);
        if c.c() {
            return;
        }
    }
}

/// A7 = block (+0 flags and palette index, +10h x:y, +30h size index),
/// A8 = its spawned byte: an object for it, inserted through B0 (always
/// obj_insert_list). C set when no object was free.
pub fn bg_block_obj(c: &mut Ctx) {
    c.mmtm_sp(&[0, 2, 3, 4]);
    c.call(super::objlist::obj_alloc, 0xFF96_7890);
    if c.z() {
        c.setc(true);
        c.mmfm_sp(&[0, 2, 3, 4]);
        return;
    }
    let s = c.a[8];
    c.a[14] = c.ldb(s);
    c.a[14] = c.or(c.a[14], 0x80);
    c.stb(s, c.a[14]);
    let o = c.a[0];
    c.st_(o + 0x20, 1, s);
    let b = c.a[7];
    c.a[1] = c.ld(b + 0x10, 1);
    c.a[1] = c.addxy(c.a[1], c.a[9]);
    c.st_(o + XPOS_INT, 0, c.a[1]);
    c.a[1] = c.srl(c.a[1], 0x10);
    c.st_(o + YPOS_INT, 0, c.a[1]);
    c.a[4] = c.ld(b, 0);
    c.a[3] = c.mov(c.a[4]);
    c.a[3] = c.srl(c.a[3], 8);
    c.a[3] = c.sll(c.a[3], 0x18);
    c.a[3] = c.srl(c.a[3], 0x18);
    c.st_(o + 0xC0, 1, c.a[3]);
    c.a[1] = c.ld(b + 0x30, 0);
    c.a[14] = c.movx(c.a[1], c.a[14]);
    c.a[14] = c.sll(c.a[14], 0x10);
    c.a[14] = c.srl(c.a[14], 0x1C);
    c.a[14] = c.sll(c.a[14], 4);
    c.a[1] = c.sll(c.a[1], 0x14);
    c.a[1] = c.srl(c.a[1], 0x14);
    c.a[3] = c.mov(c.a[1]);
    c.a[1] = c.sll(c.a[1], 6);
    c.a[3] = c.sll(c.a[3], 4);
    c.a[1] = c.add(c.a[1], c.a[3]);
    c.a[1] = c.add(c.a[1], c.a[5]);
    c.a[3] = c.mov(c.a[4]);
    c.a[4] = c.sll(c.a[4], 0x1C);
    c.a[4] = c.srl(c.a[4], 0x1C);
    c.a[4] = c.add(c.a[4], c.a[14]);
    c.a[4] = c.sll(c.a[4], 5);
    c.a[4] = c.add(c.a[4], c.a[10]);
    c.a[2] = c.mov(c.a[0]);
    let p = c.a[4];
    c.a[0] = c.ld(p, 1);
    c.call(super::palette::palette_get_bg, 0xFF96_7B80);
    if c.z() {
        c.a[0] = c.clr();
    }
    let o = c.a[2];
    c.st_(o + PALETTE, 0, c.a[0]);
    c.a[0] = c.mov(c.a[2]);
    c.a[4] = c.movi(0x8002);
    c.a[3] = c.srl(c.a[3], 4);
    c.a[3] = c.sll(c.a[3], 0x1E);
    if !c.c() {
        c.a[4] = c.inc(c.a[4], 1);
    }
    c.a[3] = c.srl(c.a[3], 0x1A);
    c.a[4] = c.add(c.a[4], c.a[3]);
    c.st_(o + BLIT_PARTS, 1, c.a[1]);
    c.call(super::image::image_blit_regs_b, 0xFF96_7CB0);
    let o = c.a[0];
    c.st_(o + 0x120, 1, c.a[2]);
    c.st_(o + 0x100, 1, c.a[3]);
    c.st_(o + 0xF0, 0, c.a[4]);
    assert_eq!(c.b[0], 0xFF80_7170, "bg_block_obj: B0 is not obj_insert_list");
    c.call(super::objlist::obj_insert_list, 0xFF96_7D20);
    c.setc(false);
    c.mmfm_sp(&[0, 2, 3, 4]);
}

/// A0 = the layer's module list, A3/A4 = the window's corners (y:x), A7 =
/// spawned bytes, A8 = the layer's object list: offset the window, widen
/// it by 28h x 8 each way, cull, then spawn. Every register is kept.
pub fn bg_layer_stream(c: &mut Ctx) {
    let all: Vec<usize> = (0..=14).collect();
    c.mmtm_sp(&all);
    c.sp = c.sp.wrapping_sub(0x20);
    let (a, v) = (c.sp, c.b[0]);
    c.wl(a, v);
    c.mmtm_sp(&[0, 7]);
    c.a[0] = c.ld(WIN_ADD_TL, 1);
    c.a[3] = c.addxy(c.a[3], c.a[0]);
    c.a[0] = c.ld(WIN_ADD_BR, 1);
    c.a[4] = c.addxy(c.a[4], c.a[0]);
    c.a[0] = c.movi(0x8_0028 + crate::native::stream_extra());
    c.a[3] = c.subxy(c.a[3], c.a[0]);
    c.a[4] = c.addxy(c.a[4], c.a[0]);
    c.b[4] = c.mov(c.a[8]);
    c.call(bg_cull, 0xFF96_6DC0);
    c.mmfm_sp(&[0, 7]);
    c.b[0] = c.movi(0xFF80_7170);
    c.call(bg_modules_spawn, 0xFF96_6E30);
    let a = c.sp;
    c.b[0] = c.rl(a);
    c.sp = a.wrapping_add(0x20);
    c.mmfm_sp(&all);
}

/// Stream every background layer (bg_layer_table: a layer's list head,
/// x and y words, A7; a list head of 1 is skipped, FF966980 ends), one
/// object list each from obj_list0 down.
pub fn bg_stream(c: &mut Ctx) {
    crate::native::note_stream();
    c.a[1] = c.movi(0xFF94_7CD0);
    c.a[8] = c.movi(0x0105_DC10);
    loop {
        for r in [7, 4, 3, 0] {
            let a = c.a[1];
            c.a[r] = c.rl(a);
            c.a[1] = a.wrapping_add(0x20);
        }
        c.a[8] = c.sub(c.a[8], 0x20);
        c.cmp(c.a[8], 0x0105_DAF0);
        if c.z() {
            return;
        }
        c.a[0] = c.ld(c.a[0], 1);
        c.cmp(c.a[0], 1);
        if c.z() {
            continue;
        }
        c.cmp(c.a[0], 0xFF96_6980);
        if c.z() {
            return;
        }
        if c.call(bg_layer_window, 0xFF94_7C10) {
            return;
        }
    }
}

/// A3 / A4 point at the layer's x and y (16.16): bg_layer_stream with
/// A3 = A4 = their integer parts as y:x.
pub fn bg_layer_window(c: &mut Ctx) {
    c.a[3] = c.ld(c.a[3], 1);
    c.a[4] = c.ld(c.a[4], 1);
    c.a[3] = c.srl(c.a[3], 16);
    c.a[4] = c.srl(c.a[4], 16);
    c.a[4] = c.sll(c.a[4], 16);
    c.a[3] = c.or(c.a[3], c.a[4]);
    c.a[4] = c.mov(c.a[3]);
    bg_layer_stream(c);
}

/// All scroll x positions (layers and camera) = A0.
pub fn scroll_all_set(c: &mut Ctx) {
    for a in [0x0105_DAB0, 0x0105_DAD0, 0x0105_DA90, 0x0105_DA70, 0x0105_DA50, 0x0105_DA30, 0x0105_DA10, 0x0105_D9F0, 0x0105_D9D0] {
        c.st_(a, 1, c.a[0]);
    }
}

/// Empty the background: object lists, block flags, module lists (to the
/// empty module FF966980), scrolls at 0, camera speeds cleared.
pub fn bg_clear(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.movi(0x0106_3340);
    c.a[1] = c.clr();
    for a in [0x0105_DBF0, 0x0105_DBD0, 0x0105_DBB0, 0x0105_DB90, 0x0105_DB70, 0x0105_DB50, 0x0105_DB30, 0x0105_DB10] {
        c.st_(a, 1, c.a[1]);
    }
    fill_to(c, 0x0106_9860);
    c.a[1] = c.movi(0xFF96_6980);
    c.a[0] = c.movi(0x0106_9760);
    fill_to(c, 0x0106_9860);
    c.a[0] = c.clr();
    c.call(scroll_all_set, 0xFF96_6920);
    c.call(super::camera::camera_speeds_clear, 0xFF96_6950);
    c.mmfm_sp(&[0, 1]);
}

fn fill_to(c: &mut Ctx, end: u32) {
    loop {
        let a = c.a[0];
        c.st_(a, 1, c.a[1]);
        c.a[0] = a.wrapping_add(c.fsize(1));
        c.cmp(c.a[0], end);
        if c.z() {
            break;
        }
    }
}

/// The rest of a stage header at A0: the floor's image, palette, y,
/// scroll, hook; the floor on.
pub fn stage_bg_finish(c: &mut Ctx) {
    let a = c.a[0];
    c.a[1] = c.ld(a, 1);
    c.a[0] = a.wrapping_add(c.fsize(1));
    c.a[1] = c.add(c.a[1], 0x0200_0960);
    c.st_(0x0105_F420, 1, c.a[1]);
    let a = c.a[0];
    c.a[1] = c.ld(a, 1);
    c.a[0] = a.wrapping_add(c.fsize(1));
    c.pushf(1, c.a[0]);
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::palette::palette_get, 0xFF96_20A0) {
        return;
    }
    c.st_(0x0105_F3E0, 1, c.a[0]);
    c.mmfm_sp(&[0]);
    c.a[1] = c.clr();
    c.st_(0x0105_F390, 1, c.a[1]);
    let a = c.a[0];
    c.a[1] = c.ld(a, 0);
    c.a[0] = a.wrapping_add(c.fsize(0));
    c.st_(0x0105_F3C0, 0, c.a[1]);
    c.a[2] = c.ld(0x0105_D8A0, 0);
    c.a[2] = c.add(c.a[2], 0xFE);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.st_(0x0105_F3B0, 0, c.a[2]);
    for dst in [0x0105_F440, 0x0105_F400] {
        let a = c.a[0];
        c.a[1] = c.ld(a, 1);
        c.a[0] = a.wrapping_add(c.fsize(1));
        c.st_(dst, 1, c.a[1]);
    }
    c.a[0] = c.movk(1);
    c.st_(0x0105_F360, 0, c.a[0]);
}

/// obj_set_xy at A4 plus the scroll (105DAC0, shake_y).
pub fn obj_set_xy_scrolled(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_DAC0, 0);
    c.a[1] = c.ld(0x0105_D8A0, 0);
    c.a[1] = c.sll(c.a[1], 0x10);
    c.a[1] = c.or(c.a[1], c.a[0]);
    c.a[4] = c.addxy(c.a[4], c.a[1]);
    c.call(super::obj::obj_set_xy, 0xFF95_A520);
}

/// MOVE *A0+,Rd,F.
fn ld_post(c: &mut Ctx, f: u32) -> u32 {
    let a = c.a[0];
    let v = c.ld(a, f);
    c.a[0] = a.wrapping_add(c.fsize(f));
    v
}

/// Set up a stage from its header at A0: layer lists cleared, floor and
/// shake y, scroll, world edges, the stage's init routine, layer ratios
/// and list, layer pointers (1: kept, FFFFh: end, FFFEh: y fixups), then
/// the floor (stage_bg_finish).
pub fn stage_bg_setup(c: &mut Ctx) {
    c.a[1] = c.clr();
    for a in [0x0106_3360, 0x0106_3FE0, 0x0106_4C60, 0x0106_58E0, 0x0106_6560, 0x0106_71E0, 0x0106_7E60, 0x0106_8AE0] {
        c.st_(a, 1, c.a[1]);
    }
    c.a[1] = ld_post(c, 0);
    c.cmp(c.a[1], 0x1BC);
    if !c.z() {
        c.st_(0x0105_D7E0, 0, c.a[1]);
    }
    c.a[1] = ld_post(c, 0);
    c.st_(0x0105_D8A0, 0, c.a[1]);
    c.st_(0x0105_F470, 0, c.a[1]);
    c.a[2] = ld_post(c, 0);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.st_(FLOOR_Y, 0, c.a[1]);
    c.a[1] = ld_post(c, 0);
    c.cmp(c.a[1], 0xFFFF_FFFE);
    if !c.z() {
        c.a[1] = c.sll(c.a[1], 0x10);
        c.pushf(1, c.a[0]);
        c.a[0] = c.mov(c.a[1]);
        if c.call(scroll_all_set, 0xFF94_8450) {
            return;
        }
        c.mmfm_sp(&[0]);
    }
    c.a[1] = ld_post(c, 0);
    c.st_(0x0105_F480, 0, c.a[1]);
    c.a[1] = ld_post(c, 0);
    c.st_(0x0105_F490, 0, c.a[1]);
    c.a[1] = ld_post(c, 1);
    c.mmtm_sp(&[0, 9, 10, 11]);
    let to = c.a[1];
    if super::call_ptr(c, to, 0xFF94_8530) {
        return;
    }
    c.mmfm_sp(&[0, 9, 10, 11]);
    c.a[1] = ld_post(c, 1);
    c.st_(0x0105_F4A0, 1, c.a[1]);
    c.a[1] = ld_post(c, 1);
    c.st_(0x0105_D830, 1, c.a[1]);
    c.a[1] = ld_post(c, 1);
    let mut fix = false;
    loop {
        c.a[2] = ld_post(c, 1);
        c.cmp(c.a[2], 1);
        if c.z() {
            let a = c.a[1];
            c.st_(a, 1, c.a[2]);
            c.a[1] = a.wrapping_add(c.fsize(1));
            continue;
        }
        c.cmp(c.a[2], 0xFFFF_FFFF);
        if c.z() {
            break;
        }
        c.cmp(c.a[2], 0xFFFF_FFFE);
        if c.z() {
            fix = true;
            break;
        }
        c.a[0] = c.sub(c.a[0], 0x20);
        let a = c.a[1];
        c.st_(a, 1, c.a[0]);
        c.a[1] = a.wrapping_add(c.fsize(1));
        c.a[0] = c.add(c.a[0], 0x40);
    }
    if fix {
        loop {
            c.a[1] = ld_post(c, 1);
            if c.z() {
                break;
            }
            c.a[2] = ld_post(c, 1);
            c.a[1] = c.ld(c.a[1], 0);
            c.a[1] = c.srl(c.a[1], 1);
            c.a[1] = c.sub(c.a[1], 0xC7);
            c.a[1] = c.sll(c.a[1], 0x10);
            c.st_(c.a[2], 1, c.a[1]);
        }
    }
    c.a[1] = c.ld(c.a[0], 1);
    if !c.z() {
        c.call(stage_bg_finish, 0xFF94_8750);
    }
}

/// Load stage A11 (stage_bg_table) and start its streaming process.
pub fn stage_bg_load(c: &mut Ctx) {
    c.a[11] = c.sll(c.a[11], 5);
    c.a[11] = c.add(c.a[11], 0xFF95_01F0);
    c.a[11] = c.ld(c.a[11], 1);
    c.a[0] = c.mov(c.a[11]);
    if c.call(stage_bg_setup, 0xFF94_7980) {
        return;
    }
    c.a[1] = c.movi(7);
    c.a[7] = c.movi(0xFF94_7A10);
    c.call(super::process::process_create, 0xFF94_7A00);
}

/// Display-list hook: 1062870 += the scroll y speed (A4 the sum).
pub fn dl_y_accum(c: &mut Ctx) {
    c.a[7] = c.ld(0x0105_D870, 1);
    c.a[4] = c.ld(0x0106_2870, 1);
    c.a[4] = c.add(c.a[4], c.a[7]);
    c.st_(0x0106_2870, 1, c.a[4]);
}

/// Display-list hook: A3 = FF950040 while 1062AC0 is set.
pub fn dl_layer_switch(c: &mut Ctx) {
    c.a[7] = c.ld(0x0106_2AC0, 0);
    if !c.z() {
        c.a[3] = c.movi(0xFF95_0040);
    }
}

/// Display-list hook: A4 = scroll y.
pub fn dl_y_scroll(c: &mut Ctx) {
    c.a[4] = c.ld(0x0105_D890, 1);
}

/// A level-change debris object (image FFCE3CC0 / 3C30 / 3BA0) 60h
/// above 105F470, at z 0 (A5 kept).
pub fn level_debris_obj_c(c: &mut Ctx) {
    c.a[6] = c.movi(0xFFCE_3CC0);
    level_debris(c);
}

pub fn level_debris_obj_b(c: &mut Ctx) {
    c.a[6] = c.movi(0xFFCE_3C30);
    level_debris(c);
}

pub fn level_debris_obj(c: &mut Ctx) {
    c.a[6] = c.movi(0xFFCE_3BA0);
    level_debris(c);
}

fn level_debris(c: &mut Ctx) {
    let a5 = c.a[5];
    c.push(a5);
    c.a[5] = c.mov(c.a[6]);
    if c.call(super::create::obj_create, 0xFF94_EC70) {
        return;
    }
    c.a[0] = c.ld(0x0105_F470, 0);
    c.a[0] = c.sub(c.a[0], 0x60);
    let a8 = c.a[8];
    c.st_(a8 + 0xB0, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(a8 + 0xD0, 0, c.a[0]);
    c.a[5] = c.pop();
}

/// Process: the level change (an uppercut through the ceiling): a row
/// of floor debris across the screen and two pieces at the victim, the
/// view rises 10 px/tick out of the stage; then the fighters and lists
/// move to the new stage (A13 310h background, 2F0h layers, 2B0h y,
/// 2D0h stage number), the view drops in and settles; the fight
/// processes are made again and the new stage's music plays.
pub fn level_change_proc(c: &mut Ctx) {
    c.a[3] = c.movi(0x3E1);
    if super::call_ptr(c, 0xFFB5_A110, 0xFF94_CEA0) || c.call(super::camera::camera_speeds_clear, 0xFF94_CED0) {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    if c.call(level_debris_obj, 0xFF94_CF00) {
        return;
    }
    let a9 = c.a[9];
    c.a[0] = c.ld(a9 + 0x90, 0);
    if super::call_ptr(c, 0xFF9B_2610, 0xFF94_CF50) || c.call(super::objlist::obj_insert_a8, 0xFF94_CF80) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    let a10 = c.a[10];
    c.a[5] = c.ld(a10 + 0x90, 0);
    loop {
        if c.call(level_debris_obj, 0xFF94_CFD0) {
            return;
        }
        let (a8, a10) = (c.a[8], c.a[10]);
        c.mvm(a10 + 0xB0, a8 + 0xB0, 0);
        c.a[0] = c.ld(a8 + 0x120, 0);
        c.a[4] = c.mov(c.a[5]);
        c.a[4] = c.sub(c.a[4], c.a[0]);
        c.st_(a8 + 0x90, 0, c.a[4]);
        if c.call(super::objlist::obj_insert_a8, 0xFF94_D090) {
            return;
        }
        c.a[5] = c.mov(c.a[4]);
        c.a[3] = c.ld(0x0105_DAE0, 0);
        c.a[4] = c.sub(c.a[4], c.a[3]);
        c.cmp(c.a[4], 0xFFFF_FFF0);
        if !c.cc(Cc::Gt) {
            break;
        }
    }
    let a10 = c.a[10];
    c.a[5] = c.ld(a10 + 0x90, 0);
    loop {
        if c.call(level_debris_obj, 0xFF94_D150) {
            return;
        }
        let (a8, a10) = (c.a[8], c.a[10]);
        c.mvm(a10 + 0xB0, a8 + 0xB0, 0);
        c.a[0] = c.ld(a10 + 0x120, 0);
        c.a[4] = c.mov(c.a[5]);
        c.a[4] = c.add(c.a[4], c.a[0]);
        c.st_(a8 + 0x90, 0, c.a[4]);
        if c.call(super::objlist::obj_insert_a8, 0xFF94_D210) {
            return;
        }
        c.a[5] = c.mov(c.a[4]);
        c.a[3] = c.ld(0x0105_DAE0, 0);
        c.a[4] = c.sub(c.a[4], c.a[3]);
        c.cmp(c.a[4], 0x18F);
        if !c.cc(Cc::Lt) {
            break;
        }
    }
    if c.call(level_debris_obj_b, 0xFF94_D2B0) {
        return;
    }
    c.a[0] = c.movk(1);
    let (a8, a9) = (c.a[8], c.a[9]);
    c.st_(a8 + 0xD0, 0, c.a[0]);
    c.a[4] = c.ld(a9 + 0x90, 0);
    c.a[3] = c.ld(a8 + 0x120, 0);
    c.a[4] = c.sub(c.a[4], c.a[3]);
    c.st_(a8 + 0x90, 0, c.a[4]);
    let a13 = c.a[13];
    c.st_(a13 + 0x230, 1, a8);
    if c.call(level_debris_obj_c, 0xFF94_D390) {
        return;
    }
    c.a[0] = c.movk(1);
    let (a8, a9, a13) = (c.a[8], c.a[9], c.a[13]);
    c.st_(a8 + 0xD0, 0, c.a[0]);
    c.mvm(a9 + 0x90, a8 + 0x90, 0);
    c.st_(a13 + 0x250, 1, a8);
    c.a[0] = c.movi(0xFFF6_0000);
    c.st_(0x0105_D870, 1, c.a[0]);
    lc_sleep(c, 0xFF94_D4C0);
}

fn lc_sleep(c: &mut Ctx, ret: u32) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

pub fn level_change_rising(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_D8A0, 0);
    c.a[1] = c.ld(0x0105_F470, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    c.a[2] = c.ld(0x0105_F3C0, 0);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    if c.cc(Cc::P) {
        return lc_sleep(c, 0xFF94_D4C0);
    }
    c.a[0] = c.ld(0x0105_F3E0, 1);
    if super::call_ptr(c, 0xFF96_9050, 0xFF94_D5E0) {
        return;
    }
    c.a[0] = c.movi(0x117);
    if c.call(super::process::process_kill_id, 0xFF94_D630) {
        return;
    }
    c.a[0] = c.movi(0x117);
    if super::call_ptr(c, 0xFF9B_6B70, 0xFF94_D680) {
        return;
    }
    c.a[0] = c.ld(0x0106_09D0, 1);
    if super::call_ptr(c, 0xFF80_7440, 0xFF94_D6E0) {
        return;
    }
    c.a[0] = c.ld(0x0106_1580, 1);
    if super::call_ptr(c, 0xFF80_7440, 0xFF94_D740) {
        return;
    }
    c.a[5] = c.ld(0x0106_08C0, 1);
    let a5 = c.a[5];
    c.a[6] = c.ld(a5, 1);
    let a6 = c.a[6];
    c.a[0] = c.ld(a6, 1);
    c.st_(0x0106_08C0, 1, c.a[0]);
    c.push(a5);
    c.a[5] = c.ld(0x0106_1580, 1);
    if c.call(super::obj::obj_a5_to_screen, 0xFF94_D850) {
        return;
    }
    c.a[5] = c.ld(0x0106_09D0, 1);
    if c.call(super::obj::obj_a5_to_screen, 0xFF94_D8B0) {
        return;
    }
    c.a[5] = c.pop();
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xFF94_ED40);
    let f = c.fsize(1);
    loop {
        let a1 = c.a[1];
        c.a[2] = c.ld(a1, 1);
        c.a[1] = a1.wrapping_add(f);
        if c.z() {
            break;
        }
        let a1 = c.a[1];
        c.a[3] = c.ld(a1, 1);
        c.a[1] = a1.wrapping_add(f);
        let (a2, a3) = (c.a[2], c.a[3]);
        c.a[4] = c.ld(a2, 1);
        c.st_(a2, 1, c.a[0]);
        c.st_(a3, 1, c.a[4]);
    }
    c.mvm(0x0105_D890, 0x0106_2870, 1);
    let (a5, a6) = (c.a[5], c.a[6]);
    c.st_(a5, 1, a6);
    c.st_(a6, 1, c.a[0]);
    c.st_(0x0105_DC10, 1, a5);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x310, 1);
    if super::call_ptr(c, 0xFF94_80F0, 0xFF94_DA90) || c.call(super::obj::world_bounds_wide, 0xFF94_DAC0) {
        return;
    }
    c.a[0] = c.movk(1);
    c.st_(0x0106_2AC0, 0, c.a[0]);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x2F0, 1);
    c.st_(0x0105_D830, 1, c.a[0]);
    if super::call_ptr(c, 0xFF94_7A90, 0xFF94_DB80) {
        return;
    }
    c.a[5] = c.ld(0x0105_D8A0, 0);
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x2B0, 0);
    c.a[5] = c.add(c.a[5], c.a[0]);
    c.st_(0x0105_D8A0, 0, c.a[5]);
    c.a[5] = c.ld(0x0106_1580, 1);
    if c.call(super::obj::obj_to_screen_a5, 0xFF94_DC70) {
        return;
    }
    c.a[5] = c.ld(0x0106_09D0, 1);
    if c.call(super::obj::obj_to_screen_a5, 0xFF94_DCD0) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2AC0, 0, c.a[0]);
    c.a[0] = c.movi(9);
    if c.call(super::process::process_kill_id, 0xFF94_DD60) {
        return;
    }
    c.a[0] = c.movi(6);
    if c.call(super::process::process_kill_id, 0xFF94_DDB0) {
        return;
    }
    lc_sleep(c, 0xFF94_DE00);
}

pub fn level_change_waiting(c: &mut Ctx) {
    let a9 = c.a[9];
    c.a[0] = c.ld(a9 + 0xB0, 0);
    c.cmp(c.a[0], 0xF8);
    if c.cc(Cc::Gt) {
        return lc_sleep(c, 0xFF94_DE00);
    }
    for (off, ret) in [(0x230, 0xFF94_DED0), (0x250, 0xFF94_DF50)] {
        let a13 = c.a[13];
        c.a[0] = c.ld(a13 + off, 1);
        c.b[4] = c.movi(0x0106_2850);
        if super::call_ptr(c, 0xFF80_7170, ret) {
            return;
        }
    }
    c.a[0] = c.movk(2);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFF94_DF90) {
        return;
    }
    lc_sleep(c, 0xFF94_DFE0);
}

pub fn level_change_dropping(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_D8A0, 0);
    c.a[1] = c.ld(0x0105_F470, 0);
    c.a[1] = c.add(c.a[1], 0x3F);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Gt) {
        return lc_sleep(c, 0xFF94_DFE0);
    }
    c.a[2] = c.clr();
    c.st_(0x0105_D870, 1, c.a[2]);
    c.a[1] = c.sub(c.a[1], c.a[0]);
    for a in [0x0105_D8A0, 0x0106_2880] {
        c.a[2] = c.ld(a, 0);
        c.a[2] = c.sub(c.a[2], c.a[1]);
        c.st_(a, 0, c.a[2]);
    }
    c.a[0] = c.movi(0xFFFE_0000);
    c.st_(0x0105_D870, 1, c.a[0]);
    lc_sleep(c, 0xFF94_E260);
}

pub fn level_change_settling(c: &mut Ctx) {
    c.a[0] = c.ld(0x0105_D8A0, 0);
    c.a[1] = c.ld(0x0105_F470, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Gt) {
        return lc_sleep(c, 0xFF94_E260);
    }
    c.a[0] = c.clr();
    c.st_(0x0105_D870, 1, c.a[0]);
    c.mvm(0x0105_F470, 0x0105_D8A0, 0);
    for (id, code, ret) in [
        (9, 0xFF96_EBE0, 0xFF94_E3F0),
        (6, 0xFF94_8800, 0xFF94_E470),
        (7, 0xFF94_7A10, 0xFF94_E4F0),
        (0xA, 0xFF81_5150, 0xFF94_E570),
    ] {
        c.a[1] = c.movi(id);
        c.a[7] = c.movi(code);
        if c.call(super::process::process_create, ret) {
            return;
        }
    }
    if c.call(super::hud::hud_idle_side, 0xFF94_E5A0) {
        return;
    }
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x2D0, 0);
    c.st_(0x0106_2260, 0, c.a[0]);
    if c.call(super::obj::stage_desc, 0xFF94_E620) {
        return;
    }
    let a1 = c.a[1];
    c.a[0] = c.ld(a1 + 0x40, 0);
    c.st_(0x0105_F480, 0, c.a[0]);
    c.a[0] = c.ld(a1 + 0x50, 0);
    c.st_(0x0105_F490, 0, c.a[0]);
    if c.call(super::obj::stage_desc, 0xFF94_E6F0) {
        return;
    }
    let a1 = c.a[1];
    c.a[0] = c.ld(a1 + 0xA0, 1);
    c.st_(0x0105_D830, 1, c.a[0]);
    c.a[3] = c.movi(0x0106_2750);
    loop {
        c.a[2] = c.mov(c.a[3]);
        if super::call_ptr(c, 0xFF9B_6EB0, 0xFF94_E7B0) {
            return;
        }
        c.a[3] = c.add(c.a[3], 0x20);
        c.cmp(c.a[3], 0x0106_2870);
        if c.z() {
            break;
        }
    }
    c.a[0] = c.movi(0x40);
    c.call(super::process::process_sleep, 0xFF94_E860);
}

pub fn level_change_music(c: &mut Ctx) {
    c.a[3] = c.movi(0x28);
    c.a[0] = c.ld(0x0106_2260, 0);
    c.cmp(c.a[0], 0xD);
    if c.z() {
        c.a[0] = c.sll(c.a[0], 4);
        c.a[0] = c.add(c.a[0], 0xFF81_2F70);
        let a0 = c.a[0];
        c.a[3] = c.ld(a0, 0);
        return level_change_music_send(c);
    }
    c.cmp(c.a[0], 4);
    if !c.z() {
        return level_change_music_send(c);
    }
    c.call(level_change_sound, 0xFF94_E930);
}

pub fn level_change_music_2(c: &mut Ctx) {
    c.call(level_change_sound, 0xFF94_E950);
}

pub fn level_change_music_3(c: &mut Ctx) {
    c.call(level_change_sound, 0xFF94_E970);
}

pub fn level_change_music_4(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.call(super::process::process_sleep, 0xFF94_E9C0);
}

pub fn level_change_music_5(c: &mut Ctx) {
    c.a[3] = c.movi(0x1D);
    level_change_music_send(c);
}

fn level_change_music_send(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB5_A110, 0xFF94_EA10) {
        return;
    }
    super::process::process_die(c);
}

/// CALLed: sound 44h, then 10 ticks, back to the caller.
pub fn level_change_sound(c: &mut Ctx) {
    c.a[11] = c.pop();
    c.a[3] = c.movi(0x44);
    if super::call_ptr(c, 0xFFB5_A110, 0xFF94_EB10) {
        return;
    }
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFF94_EB60);
}

pub fn level_change_sound_slept(c: &mut Ctx) {
    c.jump = Some(c.a[11]);
}

pub fn stage_init_scorpion_lair(c: &mut Ctx) {
    c.a[6] = c.movi(0xFF95_2DC0);
    super::jump_ptr(c, 0xFF96_2390);
}

/// A backdrop of horizontal bands (a process-stack call): palette A0,
/// 1Fh bands brightening then 20h darkening, 2 px each, queued as
/// blits; 4 frames.
pub fn gradient_backdrop(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF96_8A30, 0xFF98_E970) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFF98_E9C0);
}

pub fn gradient_backdrop_b(c: &mut Ctx) {
    c.a[3] = c.clr();
    c.a[1] = c.movi(0x202);
    c.a[10] = c.movi(0x1F);
    loop {
        if gb_band(c, 0xFF98_EAD0) {
            return;
        }
        c.a[1] = c.add(c.a[1], 0x0101_0000);
        c.a[3] = c.add(c.a[3], 0x2_0000);
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] == 0 {
            break;
        }
    }
    c.a[3] = c.add(c.a[3], 0x84_0000);
    c.a[10] = c.movi(0x20);
    loop {
        if gb_band(c, 0xFF98_EC50) {
            return;
        }
        c.a[1] = c.sub(c.a[1], 0x0101_0000);
        c.a[3] = c.add(c.a[3], 0x2_0000);
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] == 0 {
            break;
        }
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFF98_ED10);
}

fn gb_band(c: &mut Ctx, ret: u32) -> bool {
    c.a[2] = c.movi(0x2_0180);
    c.a[4] = c.movi(0x0200_0000);
    c.a[5] = c.movi(0x800C);
    super::call_ptr(c, 0xFF80_82E0, ret)
}

pub fn gradient_backdrop_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF98_ED30);
}

/// Background streaming every 8 frames.
pub fn bg_stream_proc(c: &mut Ctx) {
    c.a[10] = c.movk(8);
    bg_stream_proc_b(c)
}

pub fn bg_stream_proc_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF94_7A90, 0xFF94_7A40) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    c.call(super::process::process_sleep, 0xFF94_7A80);
}
