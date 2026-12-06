//! CMOS access (FFB908E0-FFB920B0): the battery-backed RAM, one byte per
//! word (low byte), at 1400000h; a write needs a write to cmos_unlock
//! first. Words and longs are stored high byte first, one byte per CMOS
//! word (A7 = address, advanced by the *_next forms). The game
//! adjustments are longs at 1408000h + 40h * n, with a checksum word at
//! 1408B00h over B0h bytes.

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFB9_1A40, cmos_page),
    f!(0xFFB9_10C0, cmos_page_adj),
    f!(0xFFB9_1160, cmos_page_0),
    f!(0xFFB9_1530, nop_a0),
    f!(0xFFB9_1570, nop_a0),
    f!(0xFFB9_1A50, cmos_peek_byte),
    f!(0xFFB9_1AA0, cmos_poke_byte),
    f!(0xFFB9_1AF0, cmos_read_byte),
    f!(0xFFB9_1B50, cmos_read_word),
    f!(0xFFB9_1C70, cmos_read_word_next),
    f!(0xFFB9_1CD0, cmos_read_long),
    f!(0xFFB9_1E50, cmos_poke_byte_next),
    f!(0xFFB9_1EA0, cmos_write_word),
    f!(0xFFB9_1F60, cmos_write_word_next),
    f!(0xFFB9_1FB0, cmos_write_long),
    f!(0xFFB9_08E0, adj_checksum_ok),
    f!(0xFFB9_0AB0, adj_fix_checksum),
    f!(0xFFB9_0E50, adj_addr),
    f!(0xFFB9_0B90, adj_get),
    f!(0xFFB9_0D20, adj_set),
];

const CMOS_UNLOCK: u32 = 0x0148_0000;
const ADJ_BASE: u32 = 0x0140_8000;
const ADJ_CHECKSUM: u32 = 0x0140_8B00;
const ADJ_BYTES: u32 = 0xB0;
/// Defaults (a long per adjustment), used while the checksum is bad.
const ADJ_DEFAULTS: u32 = 0xFFB9_15B0;

/// Select a CMOS page: a no-op on this board.
pub fn cmos_page(_c: &mut Ctx) {}
/// cmos_page(40h): only the MOVI's flags are left.
pub fn cmos_page_adj(c: &mut Ctx) {
    c.movi(0x40);
}
/// (PUSHST ... POPST: flags kept.)
pub fn cmos_page_0(_c: &mut Ctx) {}
/// MOVE A0,-*SP ; MMFM SP,A0: nothing.
pub fn nop_a0(_c: &mut Ctx) {}

/// A0 = byte at A7.
pub fn cmos_peek_byte(c: &mut Ctx) {
    let v = c.rfs(c.a[7], 8);
    c.a[0] = c.mov(v);
    c.a[0] = c.and(c.a[0], 0xFF);
}

/// Byte A0 to A7.
pub fn cmos_poke_byte(c: &mut Ctx) {
    let v = c.a[0];
    c.wf(CMOS_UNLOCK, 8, v);
    c.wf(c.a[7], 8, v);
}

pub fn cmos_read_byte(c: &mut Ctx) {
    cmos_peek_byte(c);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[0] = c.mov(c.a[0]);
}

pub fn cmos_read_word(c: &mut Ctx) {
    let (s1, s7) = (c.a[1], c.a[7]);
    cmos_read_byte(c);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.and(c.a[1], 0xFF);
    c.a[1] = c.sll(c.a[1], 8);
    cmos_peek_byte(c);
    c.a[0] = c.and(c.a[0], 0xFF);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.a[1] = s1;
    c.a[7] = s7;
}

pub fn cmos_read_word_next(c: &mut Ctx) {
    cmos_read_word(c);
    c.a[7] = c.add(c.a[7], 0x20);
    c.a[0] = c.mov(c.a[0]);
}

pub fn cmos_read_long(c: &mut Ctx) {
    let (s1, s7) = (c.a[1], c.a[7]);
    cmos_read_word_next(c);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.and(c.a[1], 0xFFFF);
    c.a[1] = c.sll(c.a[1], 16);
    cmos_read_word(c);
    c.a[0] = c.and(c.a[0], 0xFFFF);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.a[1] = s1;
    c.a[7] = s7;
}

pub fn cmos_poke_byte_next(c: &mut Ctx) {
    cmos_poke_byte(c);
    c.a[7] = c.add(c.a[7], 0x10);
}

pub fn cmos_write_word(c: &mut Ctx) {
    let (s0, s1, s7) = (c.a[0], c.a[1], c.a[7]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.srl(c.a[0], 8);
    cmos_poke_byte_next(c);
    c.a[0] = c.mov(c.a[1]);
    cmos_poke_byte(c);
    c.a[0] = s0;
    c.a[1] = s1;
    c.a[7] = s7;
}

pub fn cmos_write_word_next(c: &mut Ctx) {
    cmos_write_word(c);
    c.a[7] = c.add(c.a[7], 0x20);
}

pub fn cmos_write_long(c: &mut Ctx) {
    let (s0, s1, s7) = (c.a[0], c.a[1], c.a[7]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.srl(c.a[0], 16);
    cmos_write_word_next(c);
    c.a[0] = c.mov(c.a[1]);
    cmos_write_word(c);
    c.a[0] = s0;
    c.a[1] = s1;
    c.a[7] = s7;
}

/// A1 = the adjustments' checksum (low word of NOT the byte sum); Z set
/// when it matches the stored one.
pub fn adj_checksum_ok(c: &mut Ctx) {
    let (s0, s6, s7) = (c.a[0], c.a[6], c.a[7]);
    c.a[7] = c.movi(ADJ_BASE);
    c.a[6] = c.movi(ADJ_BYTES);
    c.a[1] = c.clr();
    loop {
        cmos_read_byte(c);
        c.a[1] = c.add(c.a[1], c.a[0]);
        c.a[6] = c.a[6].wrapping_sub(1);
        if c.a[6] == 0 {
            break;
        }
    }
    c.a[1] = c.not(c.a[1]);
    c.a[1] = c.and(c.a[1], 0xFFFF);
    c.a[7] = c.movi(ADJ_CHECKSUM);
    cmos_read_word(c);
    c.cmp(c.a[1], c.a[0]);
    c.a[0] = s0;
    c.a[6] = s6;
    c.a[7] = s7;
}

/// Store the adjustments' checksum.
pub fn adj_fix_checksum(c: &mut Ctx) {
    let (s0, s1, s7) = (c.a[0], c.a[1], c.a[7]);
    adj_checksum_ok(c);
    c.a[0] = c.mov(c.a[1]);
    c.a[7] = c.movi(ADJ_CHECKSUM);
    cmos_write_word(c);
    c.a[0] = s0;
    c.a[1] = s1;
    c.a[7] = s7;
}

/// A0 = adjustment number: A7 = its CMOS address.
pub fn adj_addr(c: &mut Ctx) {
    c.a[7] = c.movi(0x40);
    let p = c.mpyu(c.a[0], c.a[7]);
    c.a[7] = p as u32;
    c.a[7] = c.add(c.a[7], ADJ_BASE);
}

/// A0 = adjustment number: A0 = its value (the default while the
/// checksum is bad); N Z from it.
pub fn adj_get(c: &mut Ctx) {
    let (s1, s7) = (c.a[1], c.a[7]);
    let n = c.a[0];
    adj_checksum_ok(c);
    c.a[0] = n;
    if !c.z() {
        c.a[0] = c.sll(c.a[0], 5);
        c.a[0] = c.add(c.a[0], ADJ_DEFAULTS);
        c.a[0] = c.ld(c.a[0], 1);
    } else {
        adj_addr(c);
        cmos_read_long(c);
    }
    c.a[0] = c.mov(c.a[0]);
    c.a[1] = s1;
    c.a[7] = s7;
}

/// A0 = adjustment number, A1 = value (the checksum is left to the caller).
pub fn adj_set(c: &mut Ctx) {
    let (s0, s7) = (c.a[0], c.a[7]);
    adj_addr(c);
    c.a[0] = c.mov(c.a[1]);
    cmos_write_long(c);
    c.a[0] = s0;
    c.a[7] = s7;
}
