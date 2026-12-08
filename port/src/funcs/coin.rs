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
    f!(0xFFB9_5F10, coin_left),
    f!(0xFFB9_5F90, coin_center),
    f!(0xFFB9_6010, coin_bill),
    f!(0xFFB9_6090, coin_right),
    f!(0xFFB9_6100, coin_switch),
    f!(0xFFB9_63C0, coin_switch_frame),
    f!(0xFFB9_6680, coin_switch_adj1),
    f!(0xFFB9_6950, coin_switch_counted),
    f!(0xFFB9_6990, coin_switch_added),
    f!(0xFFB9_6AD0, coin_in_attract),
    f!(0xFFB9_6B40, coin_in_attract_cleared),
    f!(0xFFB9_6B90, coin_in_attract_slept),
    f!(0xFFB9_6F80, coin_stat_inc),
    f!(0xFFB9_7000, cmos_stat_inc_a0),
    f!(0xFFB9_4E90, credits_text),
    f!(0xFFB9_75B0, credits_store),
    f!(0xFFB9_8B60, credits_take_start),
    f!(0xFFB9_3450, credits_line_draw),
    f!(0xFFB9_3610, credits_line_drawn),
    f!(0xFFB9_7080, coin_units_add),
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

/// The coin switch processes: A8 = coin adjustment (units per coin), A10
/// = the slot's debounce state bytes, A11 = slot number.
pub fn coin_left(c: &mut Ctx) {
    c.a[8] = c.movi(2);
    c.a[10] = c.movi(0x010B_A800);
    c.a[11] = c.movi(1);
    coin_switch(c);
}
pub fn coin_center(c: &mut Ctx) {
    c.a[8] = c.movi(3);
    c.a[10] = c.movi(0x010B_A810);
    c.a[11] = c.movi(2);
    coin_switch(c);
}
pub fn coin_bill(c: &mut Ctx) {
    c.a[8] = c.movi(0x18);
    c.a[10] = c.movi(0x010B_A820);
    c.a[11] = c.movi(5);
    coin_switch(c);
}
pub fn coin_right(c: &mut Ctx) {
    c.a[8] = c.movi(4);
    c.a[10] = c.movi(0x010B_A808);
    c.a[11] = c.movi(3);
    coin_switch(c);
}

/// Not in game state 8, the slot's coin value non-zero, no slam: arm the
/// debounce (2Bh, 4) and wait up to 100h frames for it to accept (bit 1)
/// or reject (bit 2). Accepted: count the coin (meters, stats) and add
/// its credit units, then the attract or in-game coin handling.
pub fn coin_switch(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 8);
    if c.z() {
        return coin_die(c);
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::cmos::adj_get, 0xFFB9_61B0) {
        return;
    }
    c.a[8] = c.mov(c.a[0]);
    if c.z() {
        return coin_die(c);
    }
    if c.call(slam_proc_find, 0xFFB9_6200) {
        return;
    }
    if !c.z() {
        return coin_die(c);
    }
    c.a[0] = c.movi(0x8C00);
    let (a, v) = (c.a[13] + 0x20, c.a[0]);
    c.st_(a, 0, v);
    c.a[0] = c.ldb(c.a[10]);
    if !c.z() {
        return coin_die(c);
    }
    c.a[1] = c.movi(0x2B);
    let (a, v) = (c.a[10] + 0x28, c.a[1]);
    c.stb(a, v);
    c.a[1] = c.movi(4);
    let (a, v) = (c.a[10] + 0x50, c.a[1]);
    c.stb(a, v);
    c.a[1] = c.movi(1);
    let (a, v) = (c.a[10], c.a[1]);
    c.stb(a, v);
    c.a[9] = c.movi(0x100);
    coin_switch_sleep(c);
}

fn coin_switch_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFB9_63C0);
}

pub fn coin_switch_frame(c: &mut Ctx) {
    c.a[0] = c.ldb(c.a[10]);
    if c.btst(c.a[0], 2) {
        c.a[0] = c.or(c.a[0], 8);
        let (a, v) = (c.a[10], c.a[0]);
        c.stb(a, v);
        return coin_die(c);
    }
    if !c.btst(c.a[0], 1) {
        c.a[9] = c.a[9].wrapping_sub(1);
        if c.a[9] != 0 {
            return coin_switch_sleep(c);
        }
        return coin_die(c);
    }
    c.a[0] = c.clr();
    let a = c.a[10];
    c.stb(a, 0);
    if c.call(slam_proc_find, 0xFFB9_64C0) {
        return;
    }
    if !c.z() {
        return coin_die(c);
    }
    if c.call(super::cmos::dsw_read_bits, 0xFFB9_6500) {
        return;
    }
    c.a[0] = c.and(c.a[0], 0x4000);
    if !c.z() {
        return coin_mech(c);
    }
    c.a[0] = c.movi(0x19);
    if c.call(super::cmos::adj_get, 0xFFB9_6590) {
        return;
    }
    if !c.z() {
        c.a[0] = c.movi(0x19);
        c.a[0] = c.add(c.a[0], c.a[11]);
        if c.call(super::cmos::adj_get, 0xFFB9_6600) {
            return;
        }
        c.a[2] = c.mov(c.a[0]);
        c.a[1] = c.movi(0x010B_A8A0);
        c.a[1] = c.movi(0x010B_A8A0);
        return coin_meter_add(c);
    }
    if super::call_ptr(c, 0xFFBB_8270, 0xFFB9_6680) {
        return;
    }
    coin_switch_adj1(c);
}

pub fn coin_switch_adj1(c: &mut Ctx) {
    c.a[6] = c.add(c.a[6], 0xC0);
    c.a[2] = c.mov(c.a[11]);
    c.a[2] = c.dec(c.a[2], 1);
    c.a[2] = c.sll(c.a[2], 4);
    c.a[6] = c.add(c.a[6], c.a[2]);
    c.a[2] = c.ld(c.a[6], 0);
    c.a[2] = c.mov(c.a[2]);
    if !c.z() {
        c.a[1] = c.movi(0x010B_A8A0);
        return coin_meter_add(c);
    }
    c.a[0] = c.movk(2);
    coin_mech(c);
}

/// The coin meters (10BA8A0: one, or a second for slot 3).
fn coin_mech(c: &mut Ctx) {
    c.a[1] = c.movi(0x010B_A8A0);
    c.cmp(c.a[0], 2);
    if !c.z() {
        c.cmp(c.a[11], 1);
        if !c.z() {
            c.cmp(c.a[11], 3);
            if !c.z() {
                return coin_counted(c);
            }
            c.a[1] = c.add(c.a[1], 0x10);
        }
    }
    c.a[2] = c.movk(1);
    coin_meter_add(c);
}

fn coin_meter_add(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[1], 0);
    c.a[0] = c.add(c.a[0], c.a[2]);
    let (a, v) = (c.a[1], c.a[0]);
    c.st_(a, 0, v);
    if c.call(super::misc::coin_meter_find, 0xFFB9_6890) {
        return;
    }
    if c.z() {
        c.a[1] = c.movi(0x8C0A);
        c.a[7] = c.movi(0xFFB9_2430);
        if c.call(super::process::process_create, 0xFFB9_6930) {
            return;
        }
    }
    coin_counted(c);
}

fn coin_counted(c: &mut Ctx) {
    if c.call(coin_stat_inc, 0xFFB9_6950) {
        return;
    }
    coin_switch_counted(c);
}

pub fn coin_switch_counted(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[8]);
    if c.z() {
        return coin_die(c);
    }
    if super::call_ptr(c, 0xFFB9_7080, 0xFFB9_6990) {
        return;
    }
    coin_switch_added(c);
}

pub fn coin_switch_added(c: &mut Ctx) {
    if c.call(super::cmos::cmos_page_0, 0xFFB9_69C0) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2100, 0, c.a[0]);
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 8);
    if !c.c() {
        c.a[0] = c.movk(8);
    }
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFB9_6D20);
    c.a[0] = c.ld(c.a[0], 1);
    super::jump_ptr(c, c.a[0]);
}

pub fn coin_in_attract(c: &mut Ctx) {
    c.a[0] = c.movi(0);
    let (a, v) = (c.a[13] + 0x20, c.a[0]);
    c.st_(a, 0, v);
    if super::call_ptr(c, 0xFFB5_9430, 0xFFB9_6B40) {
        return;
    }
    coin_in_attract_cleared(c);
}

pub fn coin_in_attract_cleared(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFB9_6B90);
}

pub fn coin_in_attract_slept(c: &mut Ctx) {
    if c.call(coin_sound, 0xFFB9_6BB0) {
        return;
    }
    c.a[0] = c.movi(0x11);
    let (a, v) = (c.a[13] + 0x20, c.a[0]);
    c.st_(a, 0, v);
    super::jump_ptr(c, 0xFFB9_2B00);
}

pub fn coin_die(c: &mut Ctx) {
    super::process::process_die(c);
}

pub fn coin_stat_inc(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.mov(c.a[11]);
    if c.call(cmos_stat_inc_a0, 0xFFB9_6FD0) {
        return;
    }
    c.mmfm_sp(&[0]);
}

pub fn cmos_stat_inc_a0(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    if c.call(super::stats::cmos_stat_inc, 0xFFB9_7050) {
        return;
    }
    c.mmfm_sp(&[0]);
}

/// A8 = the credits text: "FREE PLAY" (FFB958F0), else "CREDITS: n" and,
/// with coin units adding up toward a credit, "n/m" (leading zero cut);
/// built in 10B93F0, copied to num_str_buf. C clear.
pub fn credits_text(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 7, 10]);
    if c.call(free_play, 0xFFB9_4ED0) {
        return;
    }
    if !c.z() {
        c.a[8] = c.movi(0xFFB9_58F0);
    } else {
        c.a[7] = c.movi(0x010B_93F0);
        c.a[8] = c.movi(0xFFB9_56E0);
        if c.call(super::text::str_copy, 0xFFB9_4FB0) {
            return;
        }
        if c.call(super::misc::credits_get_checked, 0xFFB9_4FD0) {
            return;
        }
        c.a[10] = c.mov(c.a[0]);
        if c.call(super::text::num_str_copy, 0xFFB9_5000) {
            return;
        }
        'units: {
            c.a[0] = c.movi(0xA);
            if c.call(super::cmos::adj_get, 0xFFB9_5050) {
                return;
            }
            if c.z() {
                break 'units;
            }
            if c.call(super::misc::cmos_page_40, 0xFFB9_5080) {
                return;
            }
            if c.call(coin_units_get, 0xFFB9_50A0) {
                return;
            }
            if c.call(super::cmos::cmos_page_0, 0xFFB9_50D0) {
                return;
            }
            c.a[0] = c.mov(c.a[0]);
            if c.z() {
                break 'units;
            }
            c.a[10] = c.mov(c.a[10]);
            if c.z() {
                c.a[8] = c.movi(0x010B_93F0);
                loop {
                    c.a[1] = c.ldb(c.a[8]);
                    if c.z() {
                        break;
                    }
                    c.cmp(c.a[1], 0x30);
                    if c.z() {
                        c.a[1] = c.clr();
                        let a = c.a[8];
                        c.stb(a, 0);
                        c.a[7] = c.mov(c.a[8]);
                        break;
                    }
                    c.a[8] = c.add(c.a[8], 8);
                }
            }
            c.a[8] = c.movi(0xFFB9_56D0);
            if c.call(super::text::str_copy, 0xFFB9_5250) {
                return;
            }
            if c.call(super::text::num_str_copy, 0xFFB9_5270) {
                return;
            }
            c.a[8] = c.movi(0xFFB9_56C0);
            if c.call(super::text::str_copy, 0xFFB9_52D0) {
                return;
            }
            c.a[0] = c.movi(6);
            if c.call(super::cmos::adj_get, 0xFFB9_5320) {
                return;
            }
            if c.call(super::text::num_str_copy, 0xFFB9_5340) {
                return;
            }
        }
        c.a[7] = c.movi(0x010B_9210);
        c.a[8] = c.movi(0x010B_93F0);
        if c.call(super::text::str_copy, 0xFFB9_53C0) {
            return;
        }
        c.a[8] = c.movi(0x010B_9210);
    }
    c.setc(false);
    c.mmfm_sp(&[0, 1, 7, 10]);
}

/// Store A0 credits (capped at credits_max, which also clears the coin
/// units) in CMOS 1401AA0.
pub fn credits_store(c: &mut Ctx) {
    c.mmtm_sp(&[0, 6, 7]);
    if c.call(credits_max, 0xFFB9_75F0) {
        return;
    }
    c.cmp(c.a[0], c.a[1]);
    if !c.c() {
        if super::call_ptr(c, 0xFFB9_7820, 0xFFB9_7630) {
            return;
        }
        c.a[0] = c.mov(c.a[1]);
    }
    c.a[7] = c.movi(0x0140_1AA0);
    if c.call(super::cmos::cmos_poke_byte, 0xFFB9_76A0) {
        return;
    }
    c.mmfm_sp(&[0, 6, 7]);
}

/// Take the credits to start (adjustment 0Bh, counted in 10BA8E0), the
/// credits text, stat 2Ah.
pub fn credits_take_start(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 8]);
    if c.call(super::misc::credits_get_checked, 0xFFB9_8BA0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.movi(0xB);
    if c.call(super::cmos::adj_get, 0xFFB9_8C00) {
        return;
    }
    c.a[14] = c.ld(0x010B_A8E0, 0);
    c.a[14] = c.add(c.a[14], c.a[0]);
    c.st_(0x010B_A8E0, 0, c.a[14]);
    if c.call(super::misc::credits_set, 0xFFB9_8C90) {
        return;
    }
    if c.call(credits_text, 0xFFB9_8CB0) {
        return;
    }
    if c.call(super::cmos::credits_take_nop, 0xFFB9_8CE0) {
        return;
    }
    c.a[0] = c.movi(0x2A);
    if c.call(super::stats::cmos_stat_inc, 0xFFB9_8D30) {
        return;
    }
    c.mmfm_sp(&[0, 1, 8]);
}

/// Process-stack call: the credits line (text block FFB95950, or
/// FFB95A10 when obj_list1 was empty) printed into obj_list0 while
/// obj_list1 is set aside.
pub fn credits_line_draw(c: &mut Ctx) {
    c.a[2] = c.ld(0x0105_DC30, 1);
    c.a[0] = c.clr();
    c.st_(0x0105_DC30, 1, c.a[0]);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[2]);
    c.wl(a, v);
    c.a[8] = c.movi(0xFFB9_5950);
    c.a[2] = c.mov(c.a[2]);
    if c.z() {
        c.a[8] = c.movi(0xFFB9_5A10);
    }
    if c.call(super::text::text_block_load, 0xFFB9_3580) || c.call(credits_text, 0xFFB9_35A0) {
        return;
    }
    super::pstk_call(c, 0xFFB9_35A0, 0xFFB6_C200);
}

pub fn credits_line_drawn(c: &mut Ctx) {
    let v = c.rl(0x0105_DC30);
    c.wl(0x0105_DC10, v);
    let a = c.a[12];
    c.a[2] = c.rl(a);
    c.a[12] = a.wrapping_add(0x20);
    c.st_(0x0105_DC30, 1, c.a[2]);
    super::pstk_ret(c, 0xFFB9_36D0);
}

/// A coin: if credits have room, add its units (A3 units, A4 bonus
/// threshold from the adjustments) and turn whole credits (CMOS
/// 1401AD0, coin units / A2) into credits; checksum.
pub fn coin_units_add(c: &mut Ctx) {
    let all: [usize; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    c.mmtm_sp(&all);
    if super::call_ptr(c, 0xFFB9_7780, 0xFFB9_70C0) {
        return;
    }
    if c.c() {
        if cu_body(c) {
            return;
        }
    }
    c.mmfm_sp(&all);
}

/// FFB970D0..FFB97580; true if it ended in ROM.
fn cu_body(c: &mut Ctx) -> bool {
    if super::call_ptr(c, 0xFFB9_81C0, 0xFFB9_70F0)
        || super::call_ptr(c, 0xFFB9_7940, 0xFFB9_7110)
        || super::call_ptr(c, 0xFFB9_7C20, 0xFFB9_7130)
    {
        return true;
    }
    c.mov(c.a[3]);
    if !c.z() && super::call_ptr(c, 0xFFB9_7E20, 0xFFB9_7170) {
        return true;
    }
    c.mov(c.a[4]);
    if !c.z() {
        c.a[7] = c.movi(0x0140_1AF0);
        if super::call_ptr(c, 0xFFB9_1B50, 0xFFB9_71F0) {
            return true;
        }
        c.a[0] = c.add(c.a[0], c.a[8]);
        if super::call_ptr(c, 0xFFB9_1EA0, 0xFFB9_7230) {
            return true;
        }
        c.a[0] = c.sub(c.a[0], c.a[4]);
        if c.c() {
            return super::call_ptr(c, 0xFFB9_80E0, 0xFFB9_7580);
        }
        c.a[0] = c.clr();
        if super::call_ptr(c, 0xFFB9_1EA0, 0xFFB9_7290) {
            return true;
        }
    }
    c.a[6] = c.clr();
    c.a[10] = c.clr();
    c.a[8] = c.clr();
    c.a[7] = c.movi(0x0140_1AD0);
    if super::call_ptr(c, 0xFFB9_1B50, 0xFFB9_7320) {
        return true;
    }
    c.a[9] = c.mov(c.a[0]);
    c.mov(c.a[3]);
    if !c.z() {
        let (q, r) = c.divu_even(c.a[3], c.a[8], c.a[9]);
        c.a[8] = q;
        c.a[9] = r;
        c.a[0] = c.mov(c.a[9]);
        if super::call_ptr(c, 0xFFB9_1EA0, 0xFFB9_73A0) {
            return true;
        }
        c.a[6] = c.mov(c.a[8]);
        c.a[10] = c.mov(c.a[8]);
    }
    c.a[8] = c.clr();
    if super::call_ptr(c, 0xFFB9_7CC0, 0xFFB9_73F0) {
        return true;
    }
    c.a[9] = c.mov(c.a[0]);
    c.mov(c.a[2]);
    if !c.z() {
        let (q, r) = c.divu_even(c.a[2], c.a[8], c.a[9]);
        c.a[8] = q;
        c.a[9] = r;
        c.a[0] = c.mov(c.a[9]);
        if super::call_ptr(c, 0xFFB9_7D70, 0xFFB9_7460) {
            return true;
        }
        c.a[6] = c.add(c.a[6], c.a[8]);
    }
    c.a[1] = c.mov(c.a[6]);
    c.a[0] = c.movi(7);
    if super::call_ptr(c, 0xFFB9_0640, 0xFFB9_74D0) || super::call_ptr(c, 0xFFB9_7B20, 0xFFB9_74F0) {
        return true;
    }
    c.a[0] = c.add(c.a[0], c.a[6]);
    if super::call_ptr(c, 0xFFB9_75B0, 0xFFB9_7520) {
        return true;
    }
    c.mov(c.a[10]);
    if !c.z() && super::call_ptr(c, 0xFFB9_7820, 0xFFB9_7560) {
        return true;
    }
    super::call_ptr(c, 0xFFB9_80E0, 0xFFB9_7580)
}
