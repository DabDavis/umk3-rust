//! Random numbers (FF96A4D0-FF96A830, FF9AF680).
//!
//! The generator is a 32-bit shift register in random_seed (SLA 1; a 1 is
//! fed in at bit 1 unless the shift overflowed, then the carry at bit 0),
//! rotated by the beam's horizontal position, so results depend on timing.

use super::sym::*;
use crate::ctx::Ctx;
use crate::Func;

pub static FUNCS: &[Func] = &[
    Func { addr: 0xFF96_A4D0, name: "random_bits", run: random_bits, cycles: 0 },
    Func { addr: 0xFF96_A630, name: "random", run: random, cycles: 0 },
    Func { addr: 0xFF96_A6C0, name: "random_signed", run: random_signed, cycles: 0 },
    Func { addr: 0xFF96_A770, name: "random_permille", run: random_permille, cycles: 0 },
    Func { addr: 0xFF9A_F680, name: "random_range", run: random_range, cycles: 0 },
];

/// A0 = 32 random bits; N Z from A0, V clear.
pub fn random_bits(c: &mut Ctx) {
    let mut s = c.ld(RANDOM_SEED, 1);
    s = c.sla(s, 1);
    if !c.flag(crate::ctx::ST_V) {
        s = c.or(s, 2);
    }
    c.st_(RANDOM_SEED, 1, s);
    // CLR A1 (Z set), ADDC A1,A0: add the shift's carry
    c.clr();
    s = c.addc(s, 0);
    let h = c.ld(IO_HCOUNT, 0);
    s = c.rl_(s, h);
    c.a[0] = c.mov(s);
}

/// A0 = 1..A0 (A0 = 0 gives 1); flags from the INC.
pub fn random(c: &mut Ctx) {
    let n = c.a[0];
    random_bits(c);
    let p = c.mpyu(n, c.a[0]);
    let hi = (p >> 32) as u32;
    c.a[0] = c.inc(hi, 1);
}

/// A0 = -A0+1 .. A0+1 (random(2*A0) - A0); flags from the SUB.
pub fn random_signed(c: &mut Ctx) {
    let n = c.a[0];
    c.a[0] = c.sll(n, 1);
    random(c);
    c.a[0] = c.sub(c.a[0], n);
}

/// A0 = 0..999; flags: CMP of it with the A0 passed in (C set = below it,
/// i.e. "true with A0 per mille chance").
pub fn random_permille(c: &mut Ctx) {
    let chance = c.a[0];
    random_bits(c);
    let k = c.movi(1000);
    let p = c.mpyu(k, c.a[0]);
    c.a[0] = (p >> 32) as u32;
    c.cmp(c.a[0], chance);
}

/// A0 = A1 .. A1+A0-1.
pub fn random_range(c: &mut Ctx) {
    random(c);
    let v = c.dec(c.a[0], 1);
    c.a[0] = c.add(v, c.a[1]);
}
