//! The cooperative process system's list functions (FF969C10-FF96A2A0):
//! create, kill, find. Processes are 6F0h-bit blocks in proc_pool on two
//! linked lists, proc_active and proc_free (struct proc in symbols.txt).

use super::sym::*;
use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF96_9C10, process_kill),
    f!(0xFF96_9DD0, process_create),
    f!(0xFF96_9FA0, process_kill_class),
    f!(0xFF9B_6BC0, process_kill_id),
    f!(0xFF96_A170, process_find),
    f!(0xFF9B_6980, process_set_entry),
];

const ID: u32 = 0x20;
/// Saved A12..A7 end here (MMTM from +100h down).
const SAVE_END: u32 = 0x100;
const STACK_TOP: u32 = 0x6F0;

/// A0 = process (not the running one): unlink it and free it.
pub fn process_kill(c: &mut Ctx) {
    c.cmp(c.a[13], c.a[0]);
    if c.a[13] == c.a[0] {
        return;
    }
    let (s1, s2) = (c.a[1], c.a[2]);
    c.a[1] = c.movi(PROC_ACTIVE);
    loop {
        c.a[2] = c.mov(c.a[1]);
        c.a[1] = c.ld(c.a[1], 1);
        if c.a[1] == 0 {
            // FF969CB0: fatal_lockup 5 (not on the list)
            panic!("process_kill: {:08X} is not active (SYSTEM LOCK UP - 5)", c.a[0]);
        }
        c.cmp(c.a[0], c.a[1]);
        if c.a[0] == c.a[1] {
            break;
        }
    }
    let (p, prev) = (c.a[0], c.a[2]);
    c.mvm(p, prev, 1);
    c.a[1] = c.ld(PROC_FREE, 1);
    c.st_(p, 1, c.a[1]);
    c.st_(PROC_FREE, 1, p);
    c.a[1] = s1;
    c.a[2] = s2;
}

/// A1 = id, A7 = entry, A8-A11 copied: A0 = the new process (after A13 in
/// the active list, sleeping 1 tick) or 0 when none is free.
pub fn process_create(c: &mut Ctx) {
    let (s2, s12) = (c.a[2], c.a[12]);
    c.a[0] = c.ld(PROC_FREE, 1);
    if c.a[0] != 0 {
        let p = c.a[0];
        c.a[2] = c.ld(p, 1);
        c.st_(PROC_FREE, 1, c.a[2]);
        let a13 = c.a[13];
        c.mvm(a13, p, 1);
        c.st_(a13, 1, p);
        c.a[2] = c.mov(p);
        c.a[2] = c.add(c.a[2], SAVE_END);
        c.a[12] = c.mov(p);
        c.a[12] = c.add(c.a[12], STACK_TOP);
        // MMTM A2,A7-A12
        for r in 7..=12 {
            c.a[2] = c.a[2].wrapping_sub(0x20);
            let (a, v) = (c.a[2], c.a[r]);
            c.wl(a, v);
        }
        c.a[12] = c.movk(1);
        let w = c.fsize(0);
        c.a[2] = c.a[2].wrapping_sub(w);
        let a = c.a[2];
        c.st_(a, 0, 1);
        c.a[2] = c.a[2].wrapping_sub(w);
        let (a, id) = (c.a[2], c.a[1]);
        c.st_(a, 0, id);
    }
    c.a[2] = s2;
    c.a[12] = s12;
}

/// Kill every other process whose (id & A1) == (A0 & A1).
pub fn process_kill_class(c: &mut Ctx) {
    let save = c.a;
    c.a[0] = c.and(c.a[0], c.a[1]);
    c.a[2] = c.movi(PROC_ACTIVE);
    loop {
        c.a[3] = c.mov(c.a[2]);
        c.a[2] = c.ld(c.a[2], 1);
        if c.a[2] == 0 {
            break;
        }
        c.a[4] = c.ld(c.a[2] + ID, 0);
        c.a[4] = c.and(c.a[4], c.a[1]);
        c.cmp(c.a[4], c.a[0]);
        if c.a[4] != c.a[0] {
            continue;
        }
        c.cmp(c.a[13], c.a[2]);
        if c.a[13] == c.a[2] {
            continue;
        }
        let (p, prev) = (c.a[2], c.a[3]);
        c.mvm(p, prev, 1);
        c.a[5] = c.ld(PROC_FREE, 1);
        c.st_(p, 1, c.a[5]);
        c.st_(PROC_FREE, 1, p);
        c.a[2] = c.mov(c.a[3]);
    }
    c.a[..6].copy_from_slice(&save[..6]);
}

/// A0 = id: kill every other process with exactly that id.
pub fn process_kill_id(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    process_kill_class(c);
}

/// A0 = id, A1 = mask: A0 = the first other process with (id & A1) ==
/// (A0 & A1), or 0.
pub fn process_find(c: &mut Ctx) {
    let (s1, s2, s4) = (c.a[1], c.a[2], c.a[4]);
    c.a[0] = c.sext(c.a[0], 0);
    c.a[0] = c.and(c.a[0], c.a[1]);
    c.a[2] = c.movi(PROC_ACTIVE);
    loop {
        c.a[2] = c.ld(c.a[2], 1);
        if c.a[2] == 0 {
            break;
        }
        c.a[4] = c.ld(c.a[2] + ID, 0);
        c.a[4] = c.and(c.a[4], c.a[1]);
        c.cmp(c.a[4], c.a[0]);
        if c.a[4] != c.a[0] {
            continue;
        }
        c.cmp(c.a[13], c.a[2]);
        if c.a[13] != c.a[2] {
            break;
        }
    }
    c.a[0] = c.mov(c.a[2]);
    c.a[1] = s1;
    c.a[2] = s2;
    c.a[4] = s4;
}

/// A0 = process, A7 = entry: it resumes at A7 next tick with a fresh stack.
pub fn process_set_entry(c: &mut Ctx) {
    let (s0, s2) = (c.a[0], c.a[2]);
    c.a[0] = c.add(c.a[0], 0x30);
    c.a[2] = c.movk(1);
    let a = c.a[0];
    c.st_(a, 0, 1);
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.a[2] = c.mov(c.a[0]);
    c.a[2] = c.add(c.a[2], 0x6B0);
    let (a, v) = (c.a[0], c.a[2]);
    c.st_(a, 1, v);
    c.a[0] = c.add(c.a[0], 0xA0);
    let (a, v) = (c.a[0], c.a[7]);
    c.st_(a, 1, v);
    c.a[0] = s0;
    c.a[2] = s2;
}
