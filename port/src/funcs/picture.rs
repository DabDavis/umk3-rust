//! The compressed full-screen pictures (MIDWAY PRESENTS): LZ with
//! Huffman-coded match offsets and lengths, decoded straight into
//! screen rows (bitmap_row). Field sizes change as the CPU's do (SETF).

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF80_3340, huff_get),
    f!(0xFF80_2E50, lz_decode),
    f!(0xFF80_34C0, bitmap_row),
    f!(0xFF80_2000, huff_build),
];

const SWITCHES: u32 = 0x0187_FFA0;
const WATCHDOG: u32 = 0x0187_FFB0;
const BITMAP_SKIPPED: u32 = 0x0106_32F0;

/// MOVE *Ra+,Rd,0 (field 0).
fn ld0_inc(c: &mut Ctx, ra: usize) -> u32 {
    let a = c.a[ra];
    let v = c.ld(a, 0);
    c.a[ra] = a.wrapping_add(c.fsize(0));
    v
}

/// MOVE *As+,*Ad+,F.
fn mv_inc(c: &mut Ctx, s: usize, d: usize, f: u32) {
    let (a, b) = (c.a[s], c.a[d]);
    c.mvm(a, b, f);
    let n = c.fsize(f);
    c.a[s] = a.wrapping_add(n);
    c.a[d] = b.wrapping_add(n);
}

/// Read a Huffman code bit by bit from A8 (bit stream) against the
/// table at A5 (code, length pairs, field 1): A7 = its index.
pub fn huff_get(c: &mut Ctx) {
    c.a[2] = c.movk(1);
    c.setf(1, false, 0);
    c.a[7] = ld0_inc(c, 8);
    c.a[7] = c.rl_(c.a[7], 0x1F);
    c.b[6] = c.clr();
    let mut first = true;
    loop {
        if !first {
            c.b[6] = c.inc(c.b[6], 1);
        }
        first = false;
        let a = c.a[5];
        c.a[3] = c.ld(a, 1);
        let a = a.wrapping_add(c.fsize(1));
        c.a[4] = c.ld(a, 1);
        c.a[5] = a.wrapping_add(c.fsize(1));
        c.a[14] = c.movk(0x20);
        c.a[14] = c.sub(c.a[14], c.a[2]);
        c.a[3] = c.rl_(c.a[3], c.a[14]);
        loop {
            c.cmpxy(c.a[7], c.a[3]);
            if !c.z() {
                break;
            }
            c.cmp(c.a[4], c.a[2]);
            if c.z() {
                c.a[7] = c.mov(c.b[6]);
                return;
            }
            c.a[14] = ld0_inc(c, 8);
            c.a[7] = c.or(c.a[7], c.a[14]);
            c.a[2] = c.inc(c.a[2], 1);
            c.a[7] = c.rl_(c.a[7], 0x1F);
            c.a[3] = c.rl_(c.a[3], 0x1F);
        }
    }
}

/// A process-stack call: decode the picture (A8 stream, A9 window
/// pointer masked by A0, A11 bytes left; B0 / B1 the Huffman tables,
/// B5 / B9 bytes buffered / per row, B10 the row routine). A switch
/// pressed (1C30000h of 187FFA0) stops it (bitmap_skipped). The
/// watchdog is fed every 4000h bytes.
pub fn lz_decode(c: &mut Ctx) {
    c.b[2] = c.movi(0x4000);
    c.setf(0x10, false, 1);
    c.st_(c.b[8], 1, c.b[4]);
    loop {
        c.setf(1, false, 0);
        c.a[14] = ld0_inc(c, 8);
        if c.z() {
            c.setf(6, false, 0);
            c.a[1] = ld0_inc(c, 8);
            c.a[5] = c.mov(c.b[1]);
            if c.call(huff_get, 0xFF80_31A0) {
                return;
            }
            c.a[7] = c.sll(c.a[7], 6);
            c.a[1] = c.or(c.a[1], c.a[7]);
            c.a[1] = c.inc(c.a[1], 1);
            c.a[1] = c.sll(c.a[1], 3);
            c.a[5] = c.mov(c.b[0]);
            if c.call(huff_get, 0xFF80_3210) {
                return;
            }
            c.setf(8, false, 0);
            c.cmp(c.a[7], 0x3F);
            if c.z() {
                c.a[3] = ld0_inc(c, 8);
                c.a[7] = c.add(c.a[7], c.a[3]);
            }
            c.a[7] = c.add(c.a[7], 2);
            c.a[2] = c.mov(c.a[9]);
            c.a[2] = c.sub(c.a[2], c.a[1]);
            c.a[2] = c.and(c.a[2], c.a[0]);
            c.a[2] = c.or(c.a[2], c.a[6]);
            c.a[11] = c.sub(c.a[11], c.a[7]);
            c.b[6] = c.mov(c.a[7]);
            c.b[5] = c.add(c.b[5], c.b[6]);
            loop {
                mv_inc(c, 2, 9, 0);
                c.a[2] = c.and(c.a[2], c.a[0]);
                c.a[9] = c.and(c.a[9], c.a[0]);
                c.a[7] = c.a[7].wrapping_sub(1);
                if c.a[7] == 0 {
                    break;
                }
            }
        } else {
            c.setf(8, false, 0);
            mv_inc(c, 8, 9, 0);
            c.a[9] = c.and(c.a[9], c.a[0]);
            c.b[5] = c.inc(c.b[5], 1);
            c.a[11] = c.dec(c.a[11], 1);
        }
        c.cmp(c.b[9], c.b[5]);
        if !c.cc(Cc::Gt) {
            if super::call_ptr(c, c.b[10], 0xFF80_2F40) {
                return;
            }
        }
        c.setf(0x20, true, 0);
        c.a[14] = c.ld(SWITCHES, 0);
        c.setf(8, false, 0);
        c.a[14] = c.not(c.a[14]);
        c.a[14] = c.and(c.a[14], 0x01C3_0000);
        if !c.z() {
            c.setf(0x10, true, 0);
            c.setf(0x20, false, 1);
            c.a[14] = c.movk(1);
            c.st_(BITMAP_SKIPPED, 0, c.a[14]);
            return ret12(c, 0xFF80_3140);
        }
        c.b[2] = c.dec(c.b[2], 1);
        if c.z() {
            c.b[2] = c.movi(0x4000);
            c.st_(WATCHDOG, 0, c.b[2]);
        }
        c.a[11] = c.mov(c.a[11]);
        if !c.cc(Cc::Gt) {
            break;
        }
    }
    c.setf(0x10, true, 0);
    c.setf(0x20, false, 1);
    ret12(c, 0xFF80_30B0);
}

/// MMFM A12,A7; EXGPC A7 at `at`.
fn ret12(c: &mut Ctx, at: u32) {
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = at + 0x10;
    c.jump = Some(r);
}

/// Copy the buffered rows (B9 bytes each, field 1 at a time from B3,
/// wrapping by A0) to the screen at A10, a row (1000h) up each, while
/// B5 holds a row.
pub fn bitmap_row(c: &mut Ctx) {
    loop {
        c.a[2] = c.mov(c.a[10]);
        c.a[1] = c.mov(c.b[3]);
        c.a[5] = c.mov(c.b[9]);
        c.a[5] = c.srl(c.a[5], 2);
        if c.c() {
            mv_inc(c, 1, 2, 1);
            c.a[1] = c.and(c.a[1], c.a[0]);
        }
        loop {
            mv_inc(c, 1, 2, 1);
            c.a[1] = c.and(c.a[1], c.a[0]);
            mv_inc(c, 1, 2, 1);
            c.a[1] = c.and(c.a[1], c.a[0]);
            c.a[5] = c.a[5].wrapping_sub(1);
            if c.a[5] == 0 {
                break;
            }
        }
        c.a[10] = c.sub(c.a[10], 0x1000);
        c.b[3] = c.mov(c.a[1]);
        c.b[5] = c.sub(c.b[5], c.b[9]);
        c.cmp(c.b[5], c.b[9]);
        if !c.cc(Cc::Ge) {
            return;
        }
    }
}

/// Build a Huffman decode table at A7 from the code-length counts at A8
/// (bytes: n-1, then per entry count<<4 | length-1), checked against the
/// symbol list after it. A0 = 0 (Z) when built, 1 (a fatal lockup
/// first) when the counts disagree. The table: one long per symbol
/// (y = length, x = symbol), the canonical codes written over the
/// lengths' words, and the symbols' order at 10B6E90.
pub fn huff_build(c: &mut Ctx) {
    let v = c.a[4];
    c.push(v);
    c.a[5] = c.mov(c.a[7]);
    c.a[4] = c.clr();
    let v = c.a[8];
    c.push(v);
    c.setf(8, false, 0);
    let f1 = c.fsize(1);
    let rd8 = |c: &mut Ctx| {
        let v = c.ld(c.a[8], 0);
        c.a[8] = c.a[8].wrapping_add(8);
        v
    };
    c.a[0] = rd8(c);
    c.a[0] = c.inc(c.a[0], 1);
    c.a[3] = c.movk(0xF);
    c.a[6] = c.clr();
    loop {
        c.a[1] = rd8(c);
        c.a[4] = c.add(c.a[4], c.a[1]);
        c.a[2] = c.mov(c.a[1]);
        c.a[2] = c.srl(c.a[2], 4);
        c.a[2] = c.inc(c.a[2], 1);
        c.a[6] = c.add(c.a[6], c.a[2]);
        c.a[1] = c.and(c.a[1], c.a[3]);
        c.a[1] = c.inc(c.a[1], 1);
        c.a[11] = c.mov(c.a[1]);
        c.a[11] = c.sll(c.a[11], 16);
        c.a[1] = c.movy(c.a[11], c.a[1]);
        loop {
            let (a, v) = (c.a[7], c.a[1]);
            c.st_(a, 1, v);
            c.a[7] = c.a[7].wrapping_add(f1);
            c.a[2] = c.a[2].wrapping_sub(1);
            if c.a[2] == 0 {
                break;
            }
        }
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] == 0 {
            break;
        }
    }
    c.mmfm_sp(&[8]);
    c.a[2] = c.clr();
    c.a[0] = rd8(c);
    c.a[0] = c.inc(c.a[0], 1);
    loop {
        c.a[1] = rd8(c);
        c.a[2] = c.add(c.a[2], c.a[1]);
        c.a[0] = c.a[0].wrapping_sub(1);
        if c.a[0] == 0 {
            break;
        }
    }
    c.setf(16, true, 0);
    c.cmp(c.a[4], c.a[2]);
    if !c.z() {
        c.a[14] = c.movk(9);
        c.st_(0x01D0_1010, 0, c.a[14]);
        c.b[0] = c.movi(8);
        if super::call_ptr(c, 0xFFB6_1330, 0xFF80_25C0) {
            return;
        }
        c.a[0] = c.movk(1);
        c.mmfm_sp(&[4]);
        c.a[0] = c.mov(c.a[0]);
        return;
    }
    // order the symbols by length (a selection sort that marks taken
    // entries with 7654h)
    c.a[0] = c.movi(0x010B_6E90);
    c.a[9] = c.mov(c.a[6]);
    loop {
        c.a[7] = c.mov(c.a[5]);
        c.a[14] = c.movi(0x6543);
        c.b[6] = c.mov(c.a[6]);
        c.a[1] = c.movi(0x7654);
        loop {
            c.a[2] = c.ld(c.a[7], 0);
            c.cmp(c.a[2], c.a[14]);
            if !c.cc(Cc::Ge) {
                c.a[14] = c.mov(c.a[2]);
                c.a[11] = c.mov(c.a[7]);
            }
            c.a[7] = c.add(c.a[7], 0x20);
            c.b[6] = c.b[6].wrapping_sub(1);
            if c.b[6] == 0 {
                break;
            }
        }
        let (a, v) = (c.a[11], c.a[1]);
        c.st_(a, 0, v);
        let (a, v) = (c.a[0], c.a[11]);
        c.st_(a, 1, v);
        c.a[0] = c.a[0].wrapping_add(f1);
        c.a[9] = c.a[9].wrapping_sub(1);
        if c.a[9] == 0 {
            break;
        }
    }
    // canonical codes, longest first, bit-reversed into each entry
    c.a[11] = c.clr();
    c.a[1] = c.clr();
    c.a[2] = c.clr();
    c.a[14] = c.mov(c.a[6]);
    loop {
        c.a[0] = c.a[0].wrapping_sub(f1);
        c.a[7] = c.ld(c.a[0], 1);
        c.a[11] = c.add(c.a[11], c.a[1]);
        c.a[3] = c.ldb(c.a[7].wrapping_add(0x10));
        c.cmp(c.a[2], c.a[3]);
        if !c.z() {
            c.a[2] = c.mov(c.a[3]);
            c.a[3] = c.movk(0x10);
            c.a[3] = c.sub(c.a[3], c.a[2]);
            c.a[1] = c.movk(1);
            c.a[1] = c.sll(c.a[1], c.a[3]);
        }
        c.a[5] = c.mov(c.a[11]);
        c.a[9] = c.movk(0x10);
        loop {
            c.a[5] = c.sll(c.a[5], 1);
            c.a[3] = c.movy(c.a[5], c.a[3]);
            c.a[3] = c.srl(c.a[3], 1);
            c.a[5] = c.zext(c.a[5], 0);
            c.a[9] = c.a[9].wrapping_sub(1);
            if c.a[9] == 0 {
                break;
            }
        }
        let (a, v) = (c.a[7], c.a[3]);
        c.st_(a, 0, v);
        c.a[14] = c.a[14].wrapping_sub(1);
        if c.a[14] == 0 {
            break;
        }
    }
    c.a[0] = c.clr();
    c.mmfm_sp(&[4]);
    c.a[0] = c.mov(c.a[0]);
}
