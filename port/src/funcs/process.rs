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
    f!(0xFF96_97F0, process_sleep),
    f!(0xFF96_9800, process_sleep_a7),
    f!(0xFF96_9950, process_die),
    f!(0xFF96_97A0, process_main_dispatch),
    f!(0xFF9B_6C70, process_create_once),
    f!(0xFF96_9A70, process_init),
    f!(0xFF9B_8550, process_idle),
    f!(0xFF9B_85A0, process_idle_slept),
];

const ID: u32 = 0x20;
const SLEEP: u32 = 0x30;
/// Saved A12..A7 start here.
const SAVE: u32 = 0x40;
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

/// MOVI ticks,A0 ; CALLA process_sleep: the running process (A13) sleeps
/// A0 ticks and resumes after the call; the next one runs.
pub fn process_sleep(c: &mut Ctx) {
    let sp = c.sp;
    c.a[7] = c.ld(sp, 1);
    c.sp = sp.wrapping_add(c.fsize(1));
    process_sleep_a7(c);
}

/// The same with the resume PC already in A7.
pub fn process_sleep_a7(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[13]);
    c.a[1] = c.add(c.a[1], SAVE_END);
    for r in 7..=12 {
        c.a[1] = c.a[1].wrapping_sub(0x20);
        let (a, v) = (c.a[1], c.a[r]);
        c.wl(a, v);
    }
    c.a[1] = c.a[1].wrapping_sub(c.fsize(0));
    let (a, v) = (c.a[1], c.a[0]);
    c.st_(a, 0, v);
    dispatch(c);
}

/// The dispatcher (FF969860): from the process after A13, count each
/// one's sleep down and resume the first that reaches 0 (its A7-A12 back,
/// JUMP A7). At the end of the list, return to the main loop: RETS, done
/// here as a jump so that a rewrite that called process_sleep through
/// `Ctx::call` does not go on with its own code.
fn dispatch(c: &mut Ctx) {
    loop {
        c.a[13] = c.ld(c.a[13], 1);
        if c.a[13] == 0 {
            let r = c.pop();
            c.jump = Some(r);
            return;
        }
        let p = c.a[13];
        c.a[0] = c.ld(p + SLEEP, 0);
        c.a[0] = c.dec(c.a[0], 1);
        c.st_(p + SLEEP, 0, c.a[0]);
        if c.cc(crate::ctx::Cc::Gt) {
            continue;
        }
        c.a[1] = c.mov(p);
        c.a[1] = c.add(c.a[1], SAVE);
        for r in (7..=12).rev() {
            let a = c.a[1];
            c.a[r] = c.rl(a);
            c.a[1] = c.a[1].wrapping_add(0x20);
        }
        c.jump = Some(c.a[7]);
        return;
    }
}

/// The running process ends: unlink A13, free it, run the next one.
pub fn process_die(c: &mut Ctx) {
    c.a[1] = c.movi(PROC_ACTIVE);
    loop {
        c.a[2] = c.mov(c.a[1]);
        c.a[1] = c.ld(c.a[1], 1);
        c.cmp(c.a[13], c.a[1]);
        if c.a[13] == c.a[1] {
            break;
        }
    }
    let (p, prev) = (c.a[1], c.a[2]);
    c.mvm(p, prev, 1);
    c.a[0] = c.ld(PROC_FREE, 1);
    c.st_(p, 1, c.a[0]);
    c.st_(PROC_FREE, 1, p);
    c.a[13] = c.mov(c.a[2]);
    dispatch(c);
}

/// process_main_loop after a frame came (FF9697A0): frames_pending = 0,
/// then run the processes from the head of the list (A13 = proc_active).
pub fn process_main_dispatch(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(FRAMES_PENDING, 0, 0);
    dispatch(c);
}

/// Create process A0 (id A0, entry A7) unless one with that id runs:
/// C set if created.
pub fn process_create_once(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.push(c.a[0]);
    if c.call(process_find, 0xFF9B_6CD0) {
        return;
    }
    c.a[0] = c.pop();
    if !c.z() {
        c.setc(false);
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    if c.call(process_create, 0xFF9B_6D60) {
        return;
    }
    c.setc(true);
}

/// No active processes; the pool (A8h+1 blocks of 6F0h at 106A110)
/// chained free. A13 = proc_active.
pub fn process_init(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3]);
    c.a[3] = c.movi(0xA8);
    c.a[0] = c.clr();
    c.st_(PROC_ACTIVE, 1, c.a[0]);
    c.a[1] = c.movi(0x0106_A110);
    c.st_(PROC_FREE, 1, c.a[1]);
    loop {
        c.a[2] = c.mov(c.a[1]);
        c.a[1] = c.add(c.a[1], 0x6F0);
        c.st_(c.a[2], 1, c.a[1]);
        c.a[3] = c.a[3].wrapping_sub(1);
        if c.a[3] == 0 {
            break;
        }
    }
    c.st_(c.a[2], 1, c.a[0]);
    c.a[13] = c.movi(PROC_ACTIVE);
    c.mmfm_sp(&[0, 1, 2, 3]);
}

/// Sleep 40h frames, forever.
pub fn process_idle(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    c.call(process_sleep, 0xFF9B_85A0);
}

pub fn process_idle_slept(c: &mut Ctx) {
    process_idle(c);
}
