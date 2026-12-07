//! Coin slots: the per-frame debounce of the five coin switches.

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFB9_9500, coin_debounce),
    f!(0xFFB9_7CC0, coin_units_get),
    f!(0xFFB9_5B80, free_play),
    f!(0xFFB9_7F10, coin_cmos_checksum),
    f!(0xFFB9_7D70, coin_units_set),
    f!(0xFFB9_2710, coin_meter_on),
    f!(0xFFB9_2820, coin_meter_off),
    f!(0xFFB9_9C30, slam_proc_find),
    f!(0xFFB9_6C60, coin_sound),
    f!(0xFFB9_76D0, credits_max),
    f!(0xFFB9_7940, coin_units_adjs),
    f!(0xFFB9_80E0, coin_cmos_checksum_write),
    f!(0xFFB9_7C20, coin_units_addto),
    f!(0xFFB9_2430, coin_meter_proc),
    f!(0xFFB9_2640, coin_meter_ticked),
    f!(0xFFB9_26D0, coin_meter_next),
    f!(0xFFB9_81C0, coin_cmos_check),
    f!(0xFFB9_6C10, coin_in_game),
    f!(0xFFB9_6C30, coin_proc_die),
];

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

/// A0 = the coin units word from CMOS 1401AB0.
pub fn coin_units_get(c: &mut Ctx) {
    c.mmtm_sp(&[7]);
    c.a[7] = c.movi(0x0140_1AB0);
    if c.call(super::cmos::cmos_read_word, 0xFFB9_7D40) {
        return;
    }
    c.mmfm_sp(&[7]);
}

/// Z clear if free play (adjustment 12h).
pub fn free_play(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    if c.call(super::cmos::adj_get, 0xFFB9_5BD0) {
        return;
    }
    c.a[0] = c.mov(c.a[0]);
}

/// Z if the coin bytes' checksum (1401AA0, 7 bytes, complemented) matches
/// the byte at 1401B10.
pub fn coin_cmos_checksum(c: &mut Ctx) {
    use super::cmos::{cmos_peek_byte, cmos_read_byte};
    c.mmtm_sp(&[0, 2, 7]);
    if c.call(super::misc::cmos_page_40, 0xFFB9_7F50) {
        return;
    }
    c.a[7] = c.movi(0x0140_1AA0);
    c.a[2] = c.movi(7);
    c.a[1] = c.clr();
    loop {
        if c.call(cmos_read_byte, 0xFFB9_7FE0) {
            return;
        }
        c.a[1] = c.add(c.a[1], c.a[0]);
        c.a[2] = c.a[2].wrapping_sub(1);
        if c.a[2] == 0 {
            break;
        }
    }
    c.a[1] = c.not(c.a[1]);
    c.a[1] = c.and(c.a[1], 0xFF);
    c.a[7] = c.movi(0x0140_1B10);
    if c.call(cmos_peek_byte, 0xFFB9_80A0) {
        return;
    }
    c.cmp(c.a[1], c.a[0]);
    c.mmfm_sp(&[0, 2, 7]);
}

/// Store A0 as the coin units word (CMOS 1401AB0).
pub fn coin_units_set(c: &mut Ctx) {
    c.mmtm_sp(&[7]);
    c.a[7] = c.movi(0x0140_1AB0);
    if c.call(super::cmos::cmos_write_word, 0xFFB9_7DF0) {
        return;
    }
    c.mmfm_sp(&[7]);
}

/// Coin meter bits A0 on (the latch copy 10629B0, out with bit 5).
pub fn coin_meter_on(c: &mut Ctx) {
    c.pushf(1, c.a[1]);
    c.a[1] = c.ld(0x0106_29B0, 0);
    c.a[1] = c.or(c.a[1], c.a[0]);
    c.st_(0x0106_29B0, 0, c.a[1]);
    c.a[1] = c.or(c.a[1], 0x20);
    c.st_(0x0187_FF90, 0, c.a[1]);
    c.mmfm_sp(&[1]);
}

/// Coin meter bits A0 off.
pub fn coin_meter_off(c: &mut Ctx) {
    c.pushf(1, c.a[1]);
    c.a[1] = c.ld(0x0106_29B0, 0);
    c.a[1] = c.and(c.a[1], !c.a[0]);
    c.st_(0x0106_29B0, 0, c.a[1]);
    c.a[1] = c.or(c.a[1], 0x20);
    c.st_(0x0187_FF90, 0, c.a[1]);
    c.mmfm_sp(&[1]);
}

/// The slam tilt process (id 8C08h), if any.
pub fn slam_proc_find(c: &mut Ctx) {
    c.a[0] = c.movi(0x8C08);
    c.a[1] = c.movi(0xFFFF);
    c.call(super::process::process_find, 0xFFB9_9CC0);
}

/// Sound on, the coin sound (1Ah), the idle side text.
pub fn coin_sound(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2100, 0, c.a[0]);
    c.a[0] = c.movi(0x1A);
    if c.call(super::sound::sound_call, 0xFFB9_6CF0) {
        return;
    }
    super::hud::hud_idle_side(c);
}

/// A1 = the maximum credits (adjustment 11h).
pub fn credits_max(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.movi(0x11);
    if c.call(super::cmos::adj_get_page40, 0xFFB9_7740) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.mmfm_sp(&[0]);
}

/// A2-A4 = adjustments 6-8 (coin units per slot).
pub fn coin_units_adjs(c: &mut Ctx) {
    use super::cmos::{adj_get, adj_get_page40};
    c.mmtm_sp(&[0]);
    c.a[0] = c.movi(6);
    if c.call(adj_get, 0xFFB9_79B0) {
        return;
    }
    c.a[2] = c.mov(c.a[0]);
    c.a[0] = c.movi(7);
    if c.call(adj_get, 0xFFB9_7A10) {
        return;
    }
    c.a[3] = c.mov(c.a[0]);
    c.a[0] = c.movi(8);
    if c.call(adj_get_page40, 0xFFB9_7A60) {
        return;
    }
    c.a[4] = c.mov(c.a[0]);
    c.mmfm_sp(&[0]);
}

/// Store the coin bytes' checksum.
pub fn coin_cmos_checksum_write(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 7]);
    if c.call(coin_cmos_checksum, 0xFFB9_8120) {
        return;
    }
    c.a[7] = c.movi(0x0140_1B10);
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::cmos::cmos_poke_byte, 0xFFB9_8190) {
        return;
    }
    c.mmfm_sp(&[0, 1, 7]);
}

/// Coin units += A8.
pub fn coin_units_addto(c: &mut Ctx) {
    c.mmtm_sp(&[0, 7]);
    if c.call(coin_units_get, 0xFFB9_7C60) {
        return;
    }
    c.a[0] = c.add(c.a[0], c.a[8]);
    if c.call(coin_units_set, 0xFFB9_7C90) {
        return;
    }
    c.mmfm_sp(&[0, 7]);
}

/// Pulse the coin meters with counts pending (10BA8A0, 10BA8B0): on 7
/// frames, off 7; dies when none.
pub fn coin_meter_proc(c: &mut Ctx) {
    c.a[8] = c.clr();
    c.a[1] = c.ld(0x010B_A8A0, 0);
    if !c.z() {
        c.a[8] = c.movi(1);
        c.a[1] = c.dec(c.a[1], 1);
        c.st_(0x010B_A8A0, 0, c.a[1]);
    }
    c.a[1] = c.ld(0x010B_A8B0, 0);
    if !c.z() {
        c.a[8] = c.or(c.a[8], 2);
        c.a[1] = c.dec(c.a[1], 1);
        c.st_(0x010B_A8B0, 0, c.a[1]);
    }
    c.a[8] = c.mov(c.a[8]);
    if c.z() {
        return super::process::process_die(c);
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(coin_meter_on, 0xFFB9_25F0) {
        return;
    }
    c.a[0] = c.movi(7);
    c.call(super::process::process_sleep, 0xFFB9_2640);
}

pub fn coin_meter_ticked(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(coin_meter_off, 0xFFB9_2680) {
        return;
    }
    c.a[0] = c.movi(7);
    c.call(super::process::process_sleep, 0xFFB9_26D0);
}

pub fn coin_meter_next(c: &mut Ctx) {
    coin_meter_proc(c);
}

/// A bad coin checksum zeroes the 7 coin bytes and rewrites it.
pub fn coin_cmos_check(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 7]);
    if c.call(coin_cmos_checksum, 0xFFB9_8200) {
        return;
    }
    if !c.z() {
        c.a[7] = c.movi(0x0140_1AA0);
        c.a[2] = c.movi(7);
        c.a[0] = c.clr();
        loop {
            if c.call(super::cmos::cmos_poke_byte_next, 0xFFB9_82A0) {
                return;
            }
            c.a[2] = c.a[2].wrapping_sub(1);
            if c.a[2] == 0 {
                break;
            }
        }
        if c.call(coin_cmos_checksum_write, 0xFFB9_82D0) {
            return;
        }
    }
    c.mmfm_sp(&[0, 1, 2, 7]);
}

pub fn coin_in_game(c: &mut Ctx) {
    if c.call(coin_sound, 0xFFB9_6C30) {
        return;
    }
    coin_proc_die(c);
}

pub fn coin_proc_die(c: &mut Ctx) {
    super::process::process_die(c);
}
