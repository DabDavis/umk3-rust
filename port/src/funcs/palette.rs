//! Palette slots (FF968150-FF9692A0): 5Ah slots of 40h bits at
//! palette_slots: +0 the palette's ROM pointer, +20h users, +30h the frame
//! the last user let go (a slot is not reused in that same frame). A
//! palette number is slot << 8 | slot. New palettes go through the upload
//! queue (pal_queue_add; the display interrupt copies them to the hardware).

use super::sym::*;
use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF96_8150, pal_queue_add),
    f!(0xFF96_8A30, palette_get),
    f!(0xFF96_8C50, palette_get_bg),
    f!(0xFF96_9050, palette_release),
    f!(0xFF96_8780, palette_init),
    f!(0xFF96_80B0, pal_queue_clear),
    f!(0xFF96_D470, palette_fade_all),
];

const SLOTS: u32 = 0x5A;
const SLOT_SIZE: u32 = 0x40;
const USERS: u32 = 0x20;
const FREED: u32 = 0x30;
/// Slots 0-22h for objects, 23h-59h for backgrounds.
const BG_FIRST: u32 = 0x23;

/// Queue an upload: A0 = colours, A1 = palette number << 8 (first colour
/// index), A2 = count. Entries of 40h bits in a ring (1069860-106A060).
pub fn pal_queue_add(c: &mut Ctx) {
    let s3 = c.a[3];
    c.a[3] = c.ld(PAL_QUEUE_WRITE, 1);
    let mut p = c.a[3];
    c.st_(p, 1, c.a[0]);
    p = p.wrapping_add(c.fsize(1));
    c.st_(p, 0, c.a[1]);
    p = p.wrapping_add(c.fsize(0));
    c.st_(p, 0, c.a[2]);
    p = p.wrapping_add(c.fsize(0));
    c.a[3] = p;
    c.cmp(c.a[3], PAL_QUEUE_END);
    if !c.cc(Cc::Lt) {
        c.a[3] = c.movi(PAL_QUEUE);
    }
    c.st_(PAL_QUEUE_WRITE, 1, c.a[3]);
    c.a[3] = s3;
}

/// Look for the slot already holding A0 among all of them (A1 = it, A3 =
/// slots left counting the match, Z set) or run out (A3 = 0).
fn find(c: &mut Ctx) -> bool {
    c.a[3] = c.movi(SLOTS);
    c.a[1] = c.movi(PALETTE_SLOTS);
    loop {
        c.a[2] = c.ld(c.a[1], 1);
        c.cmp(c.a[2], c.a[0]);
        if c.a[2] == c.a[0] {
            return true;
        }
        c.a[1] = c.add(c.a[1], SLOT_SIZE);
        c.a[3] = c.a[3].wrapping_sub(1);
        if c.a[3] == 0 {
            return false;
        }
    }
}

/// Look for a free slot from A1, A3 of them: unused, and not let go this
/// frame. True: A1 = it.
fn find_free(c: &mut Ctx) -> bool {
    loop {
        c.a[2] = c.ld(c.a[1] + USERS, 0);
        if c.a[2] == 0 {
            c.a[2] = c.ld(c.a[1] + FREED, 0);
            if c.a[2] == 0 {
                return true;
            }
            c.a[4] = c.ld(FRAME_COUNT, 0);
            c.cmp(c.a[4], c.a[2]);
            if c.a[4] != c.a[2] {
                return true;
            }
        }
        c.a[1] = c.add(c.a[1], SLOT_SIZE);
        c.a[3] = c.a[3].wrapping_sub(1);
        if c.a[3] == 0 {
            c.a[3] = c.mov(c.a[3]);
            return false;
        }
    }
}

/// Load the palette A0 (count word, colours) into the free slot A1 (A3
/// left of the 5Ah, counting it), then take it.
fn load_and_take(c: &mut Ctx, save: [u32; 15]) {
    let (s0, s1, s2) = (c.a[0], c.a[1], c.a[2]);
    c.a[1] = c.mov(c.a[3]);
    c.a[1] = c.sub(c.a[1], SLOTS);
    c.a[1] = c.neg(c.a[1]);
    c.a[1] = c.sll(c.a[1], 8);
    let p = c.a[0];
    c.a[2] = c.ld(p, 0);
    c.a[0] = p.wrapping_add(c.fsize(0));
    // MMTM SP,A0-A2 ... CALLR pal_queue_add ... MMFM SP,A0-A2
    c.sp = c.sp.wrapping_sub(0x60);
    c.call(pal_queue_add, 0xFF96_8F30);
    c.sp = c.sp.wrapping_add(0x60);
    c.a[0] = s0;
    c.a[1] = s1;
    c.a[2] = s2;
    if c.z() {
        return restore(c, save);
    }
    let (a, v) = (c.a[1], c.a[0]);
    c.st_(a, 1, v);
    take(c, save);
}

/// A1 = slot, A3 = slots left counting it: A0 = its palette number, one
/// more user.
fn take(c: &mut Ctx, save: [u32; 15]) {
    c.a[3] = c.sub(c.a[3], SLOTS);
    c.a[3] = c.neg(c.a[3]);
    c.a[0] = c.mov(c.a[3]);
    c.a[3] = c.sll(c.a[3], 8);
    c.a[0] = c.add(c.a[0], c.a[3]);
    let a1 = c.a[1];
    c.a[2] = c.ld(a1 + USERS, 0);
    c.a[2] = c.inc(c.a[2], 1);
    c.st_(a1 + USERS, 0, c.a[2]);
    restore(c, save);
}

fn restore(c: &mut Ctx, save: [u32; 15]) {
    c.a[1..5].copy_from_slice(&save[1..5]);
}

/// A0 = palette (ROM: count, colours): A0 = its palette number, loading
/// it into an object slot if no slot has it; Z set when none is free.
pub fn palette_get(c: &mut Ctx) {
    let save = c.a;
    if find(c) {
        return take(c, save);
    }
    c.a[1] = c.movi(PALETTE_SLOTS);
    c.a[3] = c.movi(BG_FIRST);
    if !find_free(c) {
        return restore(c, save);
    }
    c.a[3] = c.add(c.a[3], SLOTS - BG_FIRST);
    load_and_take(c, save);
}

/// The same, with a background slot (23h-59h).
pub fn palette_get_bg(c: &mut Ctx) {
    let save = c.a;
    if find(c) {
        return take(c, save);
    }
    c.a[1] = c.movi(PALETTE_SLOTS + BG_FIRST * SLOT_SIZE);
    c.a[3] = c.movi(SLOTS - BG_FIRST);
    if !find_free(c) {
        return restore(c, save);
    }
    load_and_take(c, save);
}

/// A0 = palette number: one user less; the last one marks the frame.
pub fn palette_release(c: &mut Ctx) {
    let (s0, s1) = (c.a[0], c.a[1]);
    c.a[0] = c.sll(c.a[0], 24);
    c.a[0] = c.srl(c.a[0], 24);
    c.cmp(c.a[0], SLOTS);
    if !c.c() {
        panic!("palette_release: bad palette {:X} (SYSTEM LOCK UP - 1)", c.a[0]);
    }
    c.a[1] = c.movi(SLOT_SIZE);
    let p = c.mpyu(c.a[0], c.a[1]);
    c.a[1] = p as u32;
    c.a[1] = c.add(c.a[1], PALETTE_SLOTS);
    let a1 = c.a[1];
    c.a[0] = c.ld(a1 + USERS, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.cc(Cc::Mi) {
        panic!("palette_release: slot {:08X} has no user (SYSTEM LOCK UP - 2)", a1);
    }
    c.st_(a1 + USERS, 0, c.a[0]);
    if !c.cc(Cc::P) {
        c.a[0] = c.ld(FRAME_COUNT, 0);
        c.st_(a1 + FREED, 0, c.a[0]);
    }
    c.a[0] = s0;
    c.a[1] = s1;
}

/// Empty the palette upload queue.
pub fn pal_queue_clear(c: &mut Ctx) {
    c.a[0] = c.movi(PAL_QUEUE);
    c.st_(PAL_QUEUE_END, 1, c.a[0]);
    c.st_(PAL_QUEUE_WRITE, 1, c.a[0]);
}

fn clear_words(c: &mut Ctx, at: u32, n: u32) {
    c.a[0] = c.movi(at);
    c.a[2] = c.movi(n);
    loop {
        let a = c.a[0];
        c.st_(a, 0, c.a[1]);
        c.a[0] = a.wrapping_add(c.fsize(0));
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] == 0 {
            break;
        }
    }
}

/// Empty the queue and clear the palette slots (and 105D1B0).
pub fn palette_init(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2]);
    c.call(pal_queue_clear, 0xFF96_87C0);
    c.a[1] = c.clr();
    clear_words(c, PALETTE_SLOTS, 0x168);
    clear_words(c, 0x0105_D1B0, 0x60);
    c.mmfm_sp(&[0, 1, 2]);
}

/// A fade process (fade_step_proc, id 101h) for every palette slot in
/// use whose palette is not in the 0-ended list A0; A11 = FF96E0B0.
pub fn palette_fade_all(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 6, 7, 8, 9, 11]);
    c.a[11] = c.movi(0xFF96_E0B0);
    c.a[6] = c.mov(c.a[0]);
    c.a[9] = c.clr();
    c.a[9] = c.dec(c.a[9], 1);
    c.a[2] = c.movi(0x0105_BAF0);
    'slot: loop {
        c.a[2] = c.add(c.a[2], 0x40);
        c.a[9] = c.inc(c.a[9], 1);
        c.cmp(c.a[9], 0x5A);
        if c.cc(Cc::Ge) {
            break;
        }
        let a2 = c.a[2];
        c.a[1] = c.ld(a2.wrapping_add(0x20), 0);
        if c.z() {
            continue;
        }
        c.a[8] = c.ld(a2, 1);
        c.a[7] = c.mov(c.a[6]);
        if !c.z() {
            loop {
                let a7 = c.a[7];
                c.a[1] = c.ld(a7, 1);
                c.a[7] = a7.wrapping_add(0x20);
                if c.z() {
                    break;
                }
                c.cmp(c.a[1], c.a[8]);
                if c.z() {
                    continue 'slot;
                }
            }
        }
        c.a[1] = c.movi(0x101);
        c.a[7] = c.movi(0xFF96_D700);
        c.call(super::process::process_create, 0xFF96_D6C0);
    }
    c.mmfm_sp(&[0, 1, 2, 6, 7, 8, 9, 11]);
}
