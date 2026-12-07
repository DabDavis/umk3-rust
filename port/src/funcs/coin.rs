//! Coin slots: the per-frame debounce of the five coin switches.

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[f!(0xFFB9_9500, coin_debounce)];

/// Slot state bytes, slots 1-4 (byte 5 at COIN_SLOT5); +28h a debounce
/// counter per slot, +50h a release counter.
const COIN_SLOT_STATE: u32 = 0x010B_A800;
const COIN_SLOT5: u32 = 0x010B_A820;
/// Switch mask (word) per slot.
const COIN_MASKS: u32 = 0xFFB9_9BE0;
const SWITCHES: u32 = 0x0187_FFB0;

/// Each slot whose state is set: count its debounce/release down and
/// move it on (bit 0 seen, 2 counting, 3 counted) while the switch is
/// read from the input word.
pub fn coin_debounce(c: &mut Ctx) {
    c.a[0] = c.ld(COIN_SLOT_STATE, 1);
    if c.z() {
        c.a[10] = c.ld(COIN_SLOT5, 0);
        c.a[10] = c.sll(c.a[10], 0x18);
        c.a[10] = c.srl(c.a[10], 0x18);
        if c.z() {
            return;
        }
    }
    c.a[10] = c.movi(COIN_SLOT_STATE);
    c.a[9] = c.movi(5);
    loop {
        slot(c);
        c.a[10] = c.add(c.a[10], 8);
        c.a[9] = c.a[9].wrapping_sub(1);
        if c.a[9] == 0 {
            break;
        }
    }
}

fn dec_byte(c: &mut Ctx, at: u32) -> bool {
    let a = c.a[10].wrapping_add(at);
    c.a[3] = c.ldb(a);
    c.a[3] = c.dec(c.a[3], 1);
    c.stb(a, c.a[3]);
    c.z()
}

fn slot(c: &mut Ctx) {
    c.cmp(c.a[9], 1);
    if c.z() {
        c.a[0] = c.ld(COIN_SLOT5, 0);
        c.a[0] = c.sll(c.a[0], 0x18);
        c.a[0] = c.srl(c.a[0], 0x18);
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.srl(c.a[0], 8);
    c.a[1] = c.and(c.a[1], 0xFF);
    if c.z() {
        return;
    }
    if c.btst(c.a[1], 2) {
        if !c.btst(c.a[1], 3) {
            if !dec_byte(c, 0x28) {
                return check(c);
            }
            c.a[1] = c.or(c.a[1], 8);
            c.stb(c.a[10], c.a[1]);
        }
        let a = c.a[10].wrapping_add(0x50);
        c.a[3] = c.ldb(a);
        if !c.z() {
            return check(c);
        }
        c.stb(c.a[10], c.a[3]);
        return;
    }
    if !c.btst(c.a[1], 0) {
        if dec_byte(c, 0x28) {
            c.stb(c.a[10], c.a[3]);
        }
        return;
    }
    if !dec_byte(c, 0x28) {
        return check(c);
    }
    c.a[3] = c.movi(4);
    c.stb(c.a[10], c.a[3]);
    c.a[3] = c.movi(0x80);
    c.stb(c.a[10].wrapping_add(0x28), c.a[3]);
    check(c)
}

/// The switch (active low): pressed resets the release count (4); else
/// count it down
/// and at 0 a seen slot (bit 0) goes to counting (2, 80h).
fn check(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[9]);
    c.a[8] = c.dec(c.a[8], 1);
    c.a[8] = c.sll(c.a[8], 4);
    c.a[8] = c.add(c.a[8], COIN_MASKS);
    c.a[8] = c.ld(c.a[8], 0);
    c.a[2] = c.ld(SWITCHES, 0);
    c.a[2] = c.and(c.a[2], c.a[8]);
    c.a[2] = c.sll(c.a[2], 0x10);
    if c.z() {
        c.a[1] = c.movi(4);
        c.stb(c.a[10].wrapping_add(0x50), c.a[1]);
        return;
    }
    let a = c.a[10].wrapping_add(0x50);
    c.a[3] = c.ldb(a);
    if !c.z() {
        c.a[3] = c.dec(c.a[3], 1);
        c.stb(a, c.a[3]);
        if !c.z() {
            return;
        }
    }
    if !c.btst(c.a[1], 0) {
        return;
    }
    c.a[3] = c.movi(2);
    c.stb(c.a[10], c.a[3]);
    c.a[3] = c.movi(0x80);
    c.stb(c.a[10].wrapping_add(0x28), c.a[3]);
}
