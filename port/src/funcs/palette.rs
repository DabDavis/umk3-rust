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
    f!(0xFF96_85F0, pal_queue_reset),
    f!(0xFF96_D4C0, palette_fade_slots),
    f!(0xFF96_D030, palette_fade_in0),
    f!(0xFF96_D260, palette_fade_round),
    f!(0xFF96_D140, palette_fade_b),
    f!(0xFF96_D2F0, palette_fade_out2),
    f!(0xFF96_CE10, fade_out_all),
    f!(0xFF96_C630, fade_in_screen),
    f!(0xFF96_BC90, round_fade_in),
    f!(0xFF96_BB30, fade_out_wait),
    f!(0xFF96_BC30, screen_fade_out),
    f!(0xFF96_C830, fade_wait),
    f!(0xFF96_C890, fade_waited),
    f!(0xFF96_EB70, fade_pstk_ret),
    f!(0xFF9B_77F0, pal_cycle_proc),
    f!(0xFF9B_79F0, pal_cycle_next),
    f!(0xFF96_8290, pal_queue_flush),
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
    // The native machine builds a screen in one frame, the board in several,
    // the interrupt emptying the queue meanwhile: full, it is emptied here
    // (the fighter select with the hidden fighters out queues more than it
    // holds; all of it would be lost).
    if c.mem.mend() && c.rl(PAL_QUEUE_END) == c.a[3] {
        let (a, st) = (c.a, c.st);
        pal_queue_flush_full(c);
        (c.a, c.st) = (a, st);
    }
    c.a[3] = s3;
}

/// Empties a queue whose read pointer has been caught up with.
fn pal_queue_flush_full(c: &mut Ctx) {
    let mut p = c.rl(PAL_QUEUE_END);
    for _ in 0..(PAL_QUEUE_END - PAL_QUEUE) / 0x40 {
        let (from, at, n) = (c.rl(p), c.rf(p + 0x20, 16), c.rf(p + 0x30, 16));
        for i in 0..n {
            let v = c.rf(from + i * 16, 16);
            c.wf(0x0188_0000 + (at + i) * 16, 16, v);
        }
        p += 0x40;
        if p >= PAL_QUEUE_END {
            p = PAL_QUEUE;
        }
    }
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
    palette_fade_slots(c);
}

/// The palette_fade_all loop with fade table A11 (registers saved).
pub fn palette_fade_slots(c: &mut Ctx) {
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

/// A0 = n*101h for palette A0's slot n (A3 = n*100h+1), 0 if it is
/// not loaded.
pub fn pal_queue_reset(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3]);
    c.a[3] = c.movi(0x5A);
    c.a[1] = c.movi(PALETTE_SLOTS);
    loop {
        c.a[2] = c.ld(c.a[1], 1);
        c.cmp(c.a[2], c.a[0]);
        if c.z() {
            c.a[3] = c.sub(c.a[3], 0x5A);
            c.a[3] = c.neg(c.a[3]);
            c.a[0] = c.mov(c.a[3]);
            c.a[3] = c.sll(c.a[3], 8);
            c.a[0] = c.add(c.a[0], c.a[3]);
            c.a[3] = c.inc(c.a[3], 1);
            break;
        }
        c.a[1] = c.add(c.a[1], 0x40);
        c.a[3] = c.a[3].wrapping_sub(1);
        if c.a[3] == 0 {
            c.a[0] = c.clr();
            break;
        }
    }
    c.mmfm_sp(&[1, 2, 3]);
}

/// palette_fade_all with fade table FF96E3F0h, A14 0.
pub fn palette_fade_in0(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 6, 7, 8, 9, 11]);
    c.a[14] = c.clr();
    c.a[11] = c.movi(0xFF96_E3F0);
    palette_fade_slots(c);
}

/// Every palette but list FF96EBC0h, fade table FF96E4B0h.
pub fn palette_fade_round(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF96_EBC0);
    c.mmtm_sp(&[0, 1, 2, 6, 7, 8, 9, 11]);
    c.a[11] = c.movi(0xFF96_E4B0);
    palette_fade_slots(c);
}

/// palette_fade_all with fade table FF96DF80h.
pub fn palette_fade_b(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 6, 7, 8, 9, 11]);
    c.a[11] = c.movi(0xFF96_DF80);
    palette_fade_slots(c);
}

/// Every palette but list FF96EBC0h, fade table FF96E410h.
pub fn palette_fade_out2(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF96_EBC0);
    c.mmtm_sp(&[0, 1, 2, 6, 7, 8, 9, 11]);
    c.a[11] = c.movi(0xFF96_E410);
    palette_fade_slots(c);
}

/// A fade_out_proc (800h) and every palette but list FF96EBC0h faded.
pub fn fade_out_all(c: &mut Ctx) {
    c.a[9] = c.movi(0x800);
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFF96_E630);
    if c.call(super::process::process_create, 0xFF96_CEB0) {
        return;
    }
    c.a[0] = c.movi(0xFF96_EBC0);
    palette_fade_all(c);
}

/// Fade the screen in (800h, palettes but list FF96EBC0h), A10 frames'
/// wait; a process-stack call.
pub fn fade_in_screen(c: &mut Ctx) {
    let a10 = c.a[10];
    c.push(a10);
    c.a[0] = c.movi(0xFF96_EBC0);
    if c.call(palette_fade_in0, 0xFF96_C6A0) || c.call(super::obj::frame_task_on, 0xFF96_C6D0) {
        return;
    }
    c.a[0] = c.movi(0xFF96_EBC0);
    if c.call(palette_fade_b, 0xFF96_C730) {
        return;
    }
    c.a[9] = c.movi(0x800);
    c.a[10] = c.ld(0x0105_D7E0, 0);
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFF96_E7A0);
    if c.call(super::process::process_create, 0xFF96_C800) {
        return;
    }
    c.a[0] = c.pop();
    fade_wait(c);
}

/// The round's fade in (400h), A10 frames' wait.
pub fn round_fade_in(c: &mut Ctx) {
    let a10 = c.a[10];
    c.push(a10);
    c.a[0] = c.movi(0xFF96_EBC0);
    if c.call(palette_fade_in0, 0xFF96_BD00) {
        return;
    }
    c.a[9] = c.movi(0x400);
    c.a[10] = c.ld(0x0105_D7E0, 0);
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFF96_E7A0);
    if c.call(super::process::process_create, 0xFF96_BDD0)
        || c.call(palette_fade_round, 0xFF96_BE00)
        || c.call(super::obj::frame_task_on, 0xFF96_BE30)
    {
        return;
    }
    c.a[0] = c.pop();
    fade_wait(c);
}

/// Fade out (400h), A10 frames' wait.
pub fn fade_out_wait(c: &mut Ctx) {
    c.a[9] = c.movi(0x400);
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFF96_E630);
    if c.call(super::process::process_create, 0xFF96_BBD0) || c.call(palette_fade_out2, 0xFF96_BC00) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    fade_wait(c);
}

pub fn screen_fade_out(c: &mut Ctx) {
    if c.call(fade_out_all, 0xFF96_BC60) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    fade_wait(c);
}

/// Sleep A0 frames (if any), then back to the caller.
pub fn fade_wait(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[0]);
    if c.z() {
        return fade_pstk_ret(c);
    }
    c.call(super::process::process_sleep, 0xFF96_C890);
}

pub fn fade_waited(c: &mut Ctx) {
    fade_pstk_ret(c);
}

pub fn fade_pstk_ret(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF96_EB90);
}

/// A palette-cycling process: A11 = table (a word whose high byte is the
/// colour index, frames per step, then one colour word per step; 8000h
/// loops back). Each step queues one colour into the slot of palette
/// FFDD6A90h.
pub fn pal_cycle_proc(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFDD_6A90);
    let f0 = c.fsize(0);
    c.a[10] = c.ld(c.a[11], 0);
    c.a[11] = c.a[11].wrapping_add(f0);
    c.a[10] = c.srl(c.a[10], 8);
    c.a[9] = c.ld(c.a[11], 0);
    c.a[11] = c.a[11].wrapping_add(f0);
    if c.call(super::palette::pal_queue_reset, 0xFF9B_78A0) {
        return;
    }
    if c.z() {
        c.b[0] = c.movi(8);
        if super::call_ptr(c, 0xFFB6_12D0, 0xFF9B_7900) {
            return;
        }
    }
    c.a[0] = c.srl(c.a[0], 8);
    c.a[2] = c.mov(c.a[0]);
    c.a[2] = c.sll(c.a[2], 8);
    c.a[10] = c.or(c.a[10], c.a[2]);
    c.a[8] = c.mov(c.a[11]);
    pal_cycle_step(c);
}

fn pal_cycle_step(c: &mut Ctx) {
    c.a[2] = c.movk(1);
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(pal_queue_add, 0xFF9B_79B0) {
        return;
    }
    c.a[0] = c.mov(c.a[9]);
    c.call(super::process::process_sleep, 0xFF9B_79F0);
}

pub fn pal_cycle_next(c: &mut Ctx) {
    c.a[8] = c.add(c.a[8], 0x10);
    c.a[0] = c.ld(c.a[8], 0);
    c.a[0] = c.sll(c.a[0], 16);
    c.a[0] = c.srl(c.a[0], 16);
    c.cmp(c.a[0], 0x8000);
    if c.z() {
        c.a[8] = c.mov(c.a[11]);
    }
    pal_cycle_step(c);
}

/// Display interrupt: copy the queued palettes into palette RAM
/// (1880000h + index * 10h). Each entry: source (long), index (word),
/// count of colours (word, copied 1, 2, 4 then 8 at a time). The read
/// pointer lives at PAL_QUEUE_END, the ring wraps there.
pub fn pal_queue_flush(c: &mut Ctx) {
    c.a[0] = c.ld(PAL_QUEUE_END, 1);
    c.a[1] = c.ld(PAL_QUEUE_WRITE, 1);
    c.cmp(c.a[1], c.a[0]);
    if c.z() {
        return;
    }
    c.a[5] = c.movi(0x0188_0000);
    let (f0, f1) = (c.fsize(0), c.fsize(1));
    loop {
        c.a[2] = c.ld(c.a[0], 1);
        c.a[0] = c.a[0].wrapping_add(f1);
        c.a[3] = c.ld(c.a[0], 0);
        c.a[0] = c.a[0].wrapping_add(f0);
        c.a[4] = c.ld(c.a[0], 0);
        c.a[0] = c.a[0].wrapping_add(f0);
        c.a[3] = c.zext(c.a[3], 0);
        c.a[3] = c.sll(c.a[3], 4);
        c.a[3] = c.add(c.a[3], c.a[5]);
        c.a[4] = c.srl(c.a[4], 1);
        if c.c() {
            pq_copy(c, f0);
        }
        c.a[4] = c.srl(c.a[4], 1);
        if c.c() {
            pq_copy(c, f1);
        }
        c.a[4] = c.srl(c.a[4], 1);
        if c.c() {
            pq_copy(c, f1);
            pq_copy(c, f1);
        }
        if !c.z() {
            loop {
                for _ in 0..4 {
                    pq_copy(c, f1);
                }
                c.a[4] = c.a[4].wrapping_sub(1);
                if c.a[4] == 0 {
                    break;
                }
            }
        }
        c.cmp(c.a[0], PAL_QUEUE_END);
        if !c.cc(Cc::Lt) {
            c.a[0] = c.movi(PAL_QUEUE);
        }
        c.cmp(c.a[1], c.a[0]);
        if c.z() {
            break;
        }
    }
    c.st_(PAL_QUEUE_END, 1, c.a[0]);
}

/// MOVE *A2+,*A3+ of `w` bits (no flags).
fn pq_copy(c: &mut Ctx, w: u32) {
    let v = c.rf(c.a[2], w);
    let a3 = c.a[3];
    c.wf(a3, w, v);
    c.a[2] = c.a[2].wrapping_add(w);
    c.a[3] = c.a[3].wrapping_add(w);
}
