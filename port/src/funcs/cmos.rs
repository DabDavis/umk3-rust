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
    f!(0xFFB6_BB30, streak_table_sum),
    f!(0xFFB6_BC50, cmos_page_c0),
    f!(0xFFB6_BD10, cmos_page_0_ret),
    f!(0xFFBA_A5C0, dsw_read_bits),
    f!(0xFFBB_8480, to_bcd),
    f!(0xFFB9_0EE0, adj_names_match),
    f!(0xFFB9_7AA0, adj_get_page40),
    f!(0xFFB6_BA30, streak_sum_get),
    f!(0xFF81_D4D0, dip_options),
    f!(0xFFB7_C640, test_mode_wanted),
    f!(0xFF81_D4C0, credits_take_nop),
    f!(0xFFB6_B260, streak_table_verify),
    f!(0xFFB9_0880, adj_verify),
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

/// CMOS page C0h selected (A1 kept).
pub fn cmos_page_c0(c: &mut Ctx) {
    c.push(c.a[1]);
    c.a[1] = c.movi(0xC0);
    c.call(cmos_page, 0xFFB6_BCB0);
    c.call(nop_a0, 0xFFB6_BCE0);
    c.a[1] = c.pop();
}

/// Back to CMOS page 0.
pub fn cmos_page_0_ret(c: &mut Ctx) {
    c.call(cmos_page_0, 0xFFB6_BD40);
    nop_a0(c);
}

/// A5 = the sum of the streak table's bytes (every 10h bits, 140C000 up
/// to the stored sum at 140C870).
pub fn streak_table_sum(c: &mut Ctx) {
    c.call(cmos_page_c0, 0xFFB6_BB50);
    c.a[7] = c.movi(0x0140_C000);
    c.a[5] = c.clr();
    loop {
        c.a[0] = c.ldb(c.a[7]);
        c.a[0] = c.sll(c.a[0], 0x18);
        c.a[0] = c.srl(c.a[0], 0x18);
        c.a[5] = c.add(c.a[5], c.a[0]);
        c.a[7] = c.add(c.a[7], 0x10);
        c.cmp(c.a[7], 0x0140_C870);
        if c.z() {
            break;
        }
    }
    c.call(cmos_page_0_ret, 0xFFB6_BC40);
}

/// A0 = the DIP switches (active low, the two banks swapped) with each
/// bank's bit order reversed: bit 7-n of bank 1, 15-n of bank 2.
pub fn dsw_read_bits(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3]);
    c.a[0] = c.ld(0x0187_FFA0, 0);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.and(c.a[1], 0xFF00);
    c.a[0] = c.and(c.a[0], 0xFF);
    c.a[0] = c.sll(c.a[0], 8);
    c.a[1] = c.srl(c.a[1], 8);
    c.a[0] = c.or(c.a[0], c.a[1]);
    c.a[0] = c.not(c.a[0]);
    c.a[1] = c.clr();
    c.a[2] = c.movi(7);
    loop {
        if c.btst(c.a[0], c.a[2] & 31) {
            c.a[3] = c.movk(7);
            c.a[3] = c.sub(c.a[3], c.a[2]);
            c.a[14] = c.movk(1);
            c.a[14] = c.sll(c.a[14], c.a[3]);
            c.a[1] = c.or(c.a[1], c.a[14]);
        }
        c.push(c.a[2]);
        c.a[2] = c.add(c.a[2], 8);
        if c.btst(c.a[0], c.a[2] & 31) {
            c.a[3] = c.movk(0xF);
            c.a[3] = c.sub(c.a[3], c.a[2]);
            c.a[3] = c.add(c.a[3], 8);
            c.a[14] = c.movk(1);
            c.a[14] = c.sll(c.a[14], c.a[3]);
            c.a[1] = c.or(c.a[1], c.a[14]);
        }
        c.a[2] = c.pop();
        c.a[2] = c.dec(c.a[2], 1);
        if c.flag(crate::ctx::ST_N) {
            break;
        }
    }
    c.a[0] = c.mov(c.a[1]);
    c.mmfm_sp(&[1, 2, 3]);
}

/// A0 in BCD (at most 99999999).
pub fn to_bcd(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3, 4, 5]);
    c.cmp(c.a[0], 0x05F5_E0FF);
    if !c.cc(crate::ctx::Cc::Ls) {
        c.a[0] = c.movi(0x9999_9999);
    } else {
        c.a[1] = c.movi(0xA);
        c.a[5] = c.clr();
        c.a[4] = c.clr();
        c.a[3] = c.mov(c.a[0]);
        loop {
            c.a[2] = c.clr();
            let (q, r) = c.divu_even(c.a[1], c.a[2], c.a[3]);
            c.a[2] = q;
            c.a[3] = r;
            c.a[3] = c.sll(c.a[3], c.a[4]);
            c.a[5] = c.add(c.a[5], c.a[3]);
            c.a[4] = c.add(c.a[4], 4);
            c.a[3] = c.mov(c.a[2]);
            if c.z() {
                break;
            }
        }
        c.a[0] = c.mov(c.a[5]);
    }
    c.mmfm_sp(&[1, 2, 3, 4, 5]);
}

/// Z clear unless the 30 name bytes at CMOS 1408B20 match FFB842D0 (up to
/// a 0).
pub fn adj_names_match(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 7]);
    if c.call(cmos_page_adj, 0xFFB9_0F20) {
        return;
    }
    c.a[7] = c.movi(0x0140_8B20);
    c.a[1] = c.movi(0xFFB8_42D0);
    c.a[2] = c.movi(0x1E);
    loop {
        if c.call(cmos_read_byte, 0xFFB9_0FD0) {
            return;
        }
        c.a[3] = c.ldb(c.a[1]);
        c.a[3] = c.and(c.a[3], 0xFF);
        c.cmp(c.a[0], c.a[3]);
        if !c.z() {
            break;
        }
        c.a[1] = c.add(c.a[1], 8);
        c.a[0] = c.mov(c.a[0]);
        if c.z() {
            break;
        }
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] == 0 {
            c.a[0] = c.clr();
            break;
        }
    }
    c.mmfm_sp(&[0, 1, 2, 3, 7]);
}

pub fn adj_get_page40(c: &mut Ctx) {
    if c.call(adj_get, 0xFFB9_7AD0) {
        return;
    }
    super::misc::cmos_page_40(c);
}

/// A5 = the streak table sum (two CMOS bytes from 140C870).
pub fn streak_sum_get(c: &mut Ctx) {
    if c.call(cmos_page_c0, 0xFFB6_BA50) {
        return;
    }
    c.a[7] = c.movi(0x0140_C870);
    c.a[5] = c.ldb(c.a[7]);
    c.a[5] = c.sll(c.a[5], 0x18);
    c.a[5] = c.srl(c.a[5], 0x18);
    c.a[7] = c.add(c.a[7], 0x10);
    c.a[0] = c.ldb(c.a[7]);
    c.a[0] = c.sll(c.a[0], 0x18);
    c.a[0] = c.srl(c.a[0], 0x10);
    c.a[5] = c.or(c.a[5], c.a[0]);
    c.call(cmos_page_0_ret, 0xFFB6_BB20);
}

/// DIP switches: no_finishers (bit 0), no_blood (bit 1).
pub fn dip_options(c: &mut Ctx) {
    c.a[3] = c.clr();
    if c.call(dsw_read_bits, 0xFF81_D510) {
        return;
    }
    for (bit, at) in [(1, 0x0106_21C0), (2, 0x0106_21D0)] {
        if bit == 2 {
            c.a[3] = c.clr();
        }
        c.a[1] = c.mov(c.a[0]);
        c.a[1] = c.and(c.a[1], bit);
        if !c.z() {
            c.a[3] = c.movk(1);
        }
        c.st_(at, 0, c.a[3]);
    }
}

/// C if test mode is wanted: DIP bit 15 or the test switch.
pub fn test_mode_wanted(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(dsw_read_bits, 0xFFB7_C680) {
        return;
    }
    c.a[0] = c.and(c.a[0], 0x8000);
    if !c.z() {
        c.setc(true);
        return;
    }
    c.a[0] = c.ld(0x0187_FFA0, 1);
    c.a[0] = c.not(c.a[0]);
    let on = c.btst(c.a[0], 0x14);
    c.setc(on);
}

pub fn credits_take_nop(_c: &mut Ctx) {}

/// The win-streak table's checksum; bad: defaults.
pub fn streak_table_verify(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB6_BB30, 0xFFB6_B280) {
        return;
    }
    c.a[6] = c.mov(c.a[5]);
    if super::call_ptr(c, 0xFFB6_BA30, 0xFFB6_B2B0) {
        return;
    }
    c.cmp(c.a[6], c.a[5]);
    if !c.z() {
        super::call_ptr(c, 0xFFB6_B300, 0xFFB6_B2F0);
    }
}

/// Adjustments valid: checksum, then the names (Z set when good).
pub fn adj_verify(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_08E0, 0xFFB9_08A0) {
        return;
    }
    if c.z() {
        super::call_ptr(c, 0xFFB9_0EE0, 0xFFB9_08D0);
    }
}
