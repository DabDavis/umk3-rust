//! Audit statistics in CMOS (page 40h, 60h bits each at 1400000h: a long
//! value and a word checksum at +40h), the play-time audit, and the main
//! loop (FF969610).

use crate::ctx::{Cc, Ctx};
use crate::Func;

use super::cmos::{cmos_page, cmos_page_0, cmos_read_byte, cmos_read_long, cmos_read_word, cmos_write_long, cmos_write_word};

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFB8_FDF0, cmos_stat_addr),
    f!(0xFFB8_FEF0, cmos_stat_checksum_ok),
    f!(0xFFB9_00C0, cmos_stat_sum_put),
    f!(0xFFB9_0190, cmos_stat_sum_fix),
    f!(0xFFB9_0260, cmos_stat_get),
    f!(0xFFB9_03A0, cmos_stat_set),
    f!(0xFFB9_04A0, cmos_stats_clear),
    f!(0xFFB9_0590, cmos_stat_set_plain),
    f!(0xFFB9_0640, cmos_stat_add),
    f!(0xFFB9_0750, cmos_stat_inc),
    f!(0xFFB9_9180, audit_time_tick),
    f!(0xFF96_9610, process_main_loop),
    f!(0xFF96_9640, process_main_idle),
];

/// Set when a stat's checksum was bad on read (the next write keeps it
/// bad: XORed into the new checksum).
const STAT_BAD: u32 = 0x010B_A590;
const STATS: u32 = 0x0140_0000;
const PLAY_FRAMES: u32 = 0x010B_A8F0;
const P1_STATE: u32 = 0x0106_09A0;
const P2_STATE: u32 = 0x0106_1550;
const PROC_ACTIVE: u32 = 0x0106_A0A0;
const FRAMES_PENDING: u32 = 0x0106_A0E0;
const FRAMES_THIS_PASS: u32 = 0x0106_A0F0;
const FRAMES_AVG: u32 = 0x0106_A100;

/// A0 = stat: A7 = its CMOS address.
pub fn cmos_stat_addr(c: &mut Ctx) {
    let s1 = c.a[1];
    c.a[1] = c.movi(0x40);
    cmos_page(c);
    c.a[7] = c.movi(0x60);
    c.a[7] = c.mpyu(c.a[0], c.a[7]) as u32;
    c.a[7] = c.add(c.a[7], STATS);
    c.a[1] = s1;
}

/// A1 = stat A0's checksum (low word of NOT its byte sum); Z: it matches.
pub fn cmos_stat_checksum_ok(c: &mut Ctx) {
    let (s0, s4, s7) = (c.a[0], c.a[4], c.a[7]);
    cmos_stat_addr(c);
    let a7 = c.a[7];
    c.a[4] = c.movi(4);
    c.a[1] = c.clr();
    loop {
        cmos_read_byte(c);
        c.a[1] = c.add(c.a[1], c.a[0]);
        c.a[4] = c.a[4].wrapping_sub(1);
        if c.a[4] == 0 {
            break;
        }
    }
    c.a[1] = c.not(c.a[1]);
    c.a[1] = c.and(c.a[1], 0xFFFF);
    c.a[7] = a7;
    c.a[7] = c.add(c.a[7], 0x40);
    cmos_read_word(c);
    c.cmp(c.a[1], c.a[0]);
    c.a[0] = s0;
    c.a[4] = s4;
    c.a[7] = s7;
}

/// Stat A0's checksum = A1.
pub fn cmos_stat_sum_put(c: &mut Ctx) {
    let (s0, s7) = (c.a[0], c.a[7]);
    cmos_stat_addr(c);
    c.a[7] = c.add(c.a[7], 0x40);
    c.a[0] = c.mov(c.a[1]);
    cmos_write_word(c);
    c.a[0] = s0;
    c.a[7] = s7;
}

/// Rewrite stat A0's checksum (XOR STAT_BAD).
pub fn cmos_stat_sum_fix(c: &mut Ctx) {
    let (s1, s2) = (c.a[1], c.a[2]);
    cmos_stat_checksum_ok(c);
    c.a[2] = c.ld(STAT_BAD, 0);
    c.a[1] = c.xor(c.a[1], c.a[2]);
    cmos_stat_sum_put(c);
    c.a[1] = s1;
    c.a[2] = s2;
}

/// A1 = stat A0 (a bad checksum sets STAT_BAD).
pub fn cmos_stat_get(c: &mut Ctx) {
    let (s0, s7) = (c.a[0], c.a[7]);
    cmos_stat_checksum_ok(c);
    if !c.z() {
        c.a[1] = c.movk(1);
        c.st_(STAT_BAD, 0, c.a[1]);
    }
    cmos_stat_addr(c);
    c.a[7] = c.add(c.a[7], 0);
    cmos_read_long(c);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = s0;
    c.a[7] = s7;
}

/// Stat A0 = A1.
pub fn cmos_stat_set(c: &mut Ctx) {
    let (s0, s7) = (c.a[0], c.a[7]);
    cmos_stat_addr(c);
    c.a[7] = c.add(c.a[7], 0);
    c.a[0] = c.mov(c.a[1]);
    cmos_write_long(c);
    c.a[0] = s0;
    c.a[7] = s7;
    cmos_stat_sum_fix(c);
}

/// Stats A0 to A1 = 0.
pub fn cmos_stats_clear(c: &mut Ctx) {
    let (s0, s1, s2) = (c.a[0], c.a[1], c.a[2]);
    c.a[2] = c.mov(c.a[1]);
    c.a[1] = c.clr();
    c.st_(STAT_BAD, 0, 0);
    loop {
        cmos_stat_set(c);
        c.a[0] = c.inc(c.a[0], 1);
        c.cmp(c.a[0], c.a[2]);
        if !c.cc(Cc::Ls) {
            break;
        }
    }
    c.a[0] = s0;
    c.a[1] = s1;
    c.a[2] = s2;
}

/// Stat A0 = 0.
pub fn cmos_stat_set_plain(c: &mut Ctx) {
    let s1 = c.a[1];
    c.a[1] = c.clr();
    c.st_(STAT_BAD, 0, 0);
    cmos_stat_set(c);
    c.a[1] = s1;
}

/// Stat A0 += A1.
pub fn cmos_stat_add(c: &mut Ctx) {
    let (s1, s2) = (c.a[1], c.a[2]);
    c.a[2] = c.clr();
    c.st_(STAT_BAD, 0, 0);
    c.a[2] = c.mov(c.a[1]);
    cmos_stat_get(c);
    c.a[1] = c.add(c.a[1], c.a[2]);
    cmos_stat_set(c);
    cmos_page_0(c);
    c.a[1] = s1;
    c.a[2] = s2;
}

/// Stat A0 += 1.
pub fn cmos_stat_inc(c: &mut Ctx) {
    let s1 = c.a[1];
    c.a[1] = c.movk(1);
    cmos_stat_add(c);
    c.a[1] = s1;
}

/// Count frames; every 37h (a second at 54.7 Hz): stats 46h and 45h
/// (time powered, time in game?) and, by the number of players in, stat
/// FFB994E0[n - 1].
pub fn audit_time_tick(c: &mut Ctx) {
    let (s0, s1, s2) = (c.a[0], c.a[1], c.a[2]);
    c.a[0] = c.ld(PLAY_FRAMES, 0);
    c.a[1] = c.ld(FRAMES_PENDING, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(PLAY_FRAMES, 0, c.a[0]);
    c.cmp(c.a[0], 0x37);
    if !c.c() {
        c.a[0] = c.clr();
        c.st_(PLAY_FRAMES, 0, 0);
        c.a[0] = c.movi(0x46);
        cmos_stat_inc(c);
        c.a[0] = c.movi(0x45);
        cmos_stat_inc(c);
        c.a[0] = c.clr();
        c.a[2] = c.ld(P1_STATE, 0);
        if !c.z() {
            c.a[0] = c.inc(c.a[0], 1);
        }
        c.a[2] = c.ld(P2_STATE, 0);
        if !c.z() {
            c.a[0] = c.inc(c.a[0], 1);
        }
        c.a[0] = c.mov(c.a[0]);
        if !c.z() {
            c.a[0] = c.dec(c.a[0], 1);
            c.a[0] = c.sll(c.a[0], 4);
            c.a[0] = c.add(c.a[0], 0xFFB9_94E0);
            c.a[0] = c.ld(c.a[0], 0);
            cmos_stat_inc(c);
        }
    }
    c.a[0] = s0;
    c.a[1] = s1;
    c.a[2] = s2;
}

/// The main loop, called once a frame (the dispatcher returns from it at
/// the end of the process list): A13 = the process list head, then the
/// idle passes.
pub fn process_main_loop(c: &mut Ctx) {
    c.a[13] = c.movi(PROC_ACTIVE);
    c.jump = Some(0xFF96_9640);
}

/// One pass: sort the object lists; no frame yet: again (a jump back
/// here, so the display interrupt can come in between); else average the
/// frames per pass, count play time and run the processes.
pub fn process_main_idle(c: &mut Ctx) {
    if c.call(super::objlist::obj_lists_sort, 0xFF96_9670) {
        return;
    }
    c.a[0] = c.ld(FRAMES_PENDING, 0);
    if c.z() {
        c.jump = Some(0xFF96_9640);
        return;
    }
    c.st_(FRAMES_THIS_PASS, 0, c.a[0]);
    c.a[0] = c.sll(c.a[0], 1);
    c.a[1] = c.ld(FRAMES_AVG, 0);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.a[1] = c.srl(c.a[1], 1);
    c.st_(FRAMES_AVG, 0, c.a[1]);
    audit_time_tick(c);
    super::process::process_main_dispatch(c);
}
