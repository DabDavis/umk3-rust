//! Sound calls (FFB58650-FFB5A830): the sound table, the five sound slots
//! (priorities) and the per-character sound tables. The command itself
//! goes out through sound_send (ROM: it polls the sound board).
//!
//! Sound table entries (FFB54F60, two words): sound id << 8 | priority,
//! then the DCS command. A slot (5 of 40h bits from 10B90B0) holds the
//! playing sound's id word and priority (+10h).

use super::sym::*;
use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFB5_8650, sound_call),
    f!(0xFFB5_A5F0, char_sound),
    f!(0xFFB5_A6C0, opp_char_sound),
    f!(0xFFB5_A7B0, char_sound_random),
    f!(0xFFB5_94D0, sound_slots_clear),
    f!(0xFFB5_8550, pick_random_inline),
    f!(0xFFB5_83F0, attack_sound),
    f!(0xFFB5_67C0, sound_group_table),
    f!(0xFFB5_6560, sound_group_pick),
    f!(0xFFB5_6710, sound_group_done),
    f!(0xFFB5_7BA0, sound_pick_3b),
    f!(0xFFB5_7C30, sound_pick_5),
    f!(0xFFB5_7D00, sound_pick_3c),
    f!(0xFFB5_7D90, pick_random_inline4),
    f!(0xFFB5_7E40, sound_pick_4),
    f!(0xFFB5_7EF0, pick_random_inline2b),
    Func { addr: 0xFFB5_7F60, name: "sound_pick_1F0F", run: sound_pick_1f0f, cycles: 0 },
    f!(0xFFB5_7FD0, hit_sound_mid),
    f!(0xFFB5_8040, hit_sound_hard),
    f!(0xFFB5_80D0, sound_pick_2b),
    f!(0xFFB5_81B0, pick_random_inline5),
    f!(0xFFB5_82D0, hit_sound_low),
    f!(0xFFAE_7510, sound_2_shake),
    f!(0xFFA6_1490, char_sound_jmp),
    f!(0xFFB5_8280, swing_sound_group),
    f!(0xFFB5_A840, char_sound_as_2),
    f!(0xFFB5_A4F0, sound_call_half),
    f!(0xFFB5_A4B0, char_sound_half),
    f!(0xFFA1_B040, sound_group_9),
    f!(0xFFB5_9430, sound_send_clear),
];

const SOUND_TABLE: u32 = 0xFFB5_4F60;
const SOUND_TABLE_END: u32 = 0xFFB5_6560;
/// Code pointers of the slot-found entries (each falls into the next,
/// adding 1 to A3 per step; the last stores the slot).
const SLOT_ENTRY: u32 = 0xFFB5_92D0;
const SLOT_STORE: u32 = 0xFFB5_9250;
const CHAR_SOUNDS: u32 = 0xFFB5_A8C0;
const SLOTS: u32 = 0x010B_90B0;
const SLOTS_END: u32 = 0x010B_91F0;
const SLOT_SIZE: u32 = 0x40;
const SOUND_SEND: u32 = 0xFFB5_A110;
/// sound_call's tail after sound_send: MMFM SP,A0-A5; SETC; RETS.
const AFTER_SEND: u32 = 0xFFB5_9290;

/// A0 = sound number: play it if no slot plays it (sounds 3xh), a slot
/// is free or one has a lower priority. C set: sent (or no such sound).
pub fn sound_call(c: &mut Ctx) {
    c.b[3] = c.ld(SOUND_MUTED, 0);
    if c.b[3] != 0 {
        return;
    }
    let save = c.a;
    c.sp = c.sp.wrapping_sub(6 * 0x20);
    for r in 0..6 {
        let (a, v) = (c.sp + 0x20 * (5 - r as u32), c.a[r]);
        c.wl(a, v);
    }
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], SOUND_TABLE);
    c.cmp(c.a[0], SOUND_TABLE_END);
    if !c.c() {
        return done(c, save, true);
    }
    play_entry(c, save);
}

/// Restore A0-A5 (MMFM) and set C.
fn done(c: &mut Ctx, save: [u32; 15], sent: bool) {
    c.a[..6].copy_from_slice(&save[..6]);
    c.sp = c.sp.wrapping_add(6 * 0x20);
    c.setc(sent);
}

/// FFB58750: A0 = sound table entry; A0-A5 saved on the stack.
fn play_entry(c: &mut Ctx, save: [u32; 15]) {
    let f0 = c.fsize(0);
    c.a[1] = c.ld(c.a[0], 0);
    c.a[0] = c.a[0].wrapping_add(f0);
    if c.a[1] == 0 {
        return done(c, save, true);
    }
    c.a[4] = c.mov(c.a[1]);
    c.a[1] = c.srl(c.a[1], 8);
    c.a[4] = c.sll(c.a[4], 24);
    c.a[4] = c.srl(c.a[4], 24);
    c.a[3] = c.ld(c.a[0], 0);
    c.a[0] = c.a[0].wrapping_add(f0);
    c.a[5] = c.mov(c.a[1]);
    c.a[5] = c.srl(c.a[5], 4);
    c.a[5] = c.sll(c.a[5], 12);
    c.cmp(c.a[5], 0x3000);
    let mut search_same = false;
    if c.a[5] == 0x3000 {
        // sounds 30h-3Fh: not again while a slot plays it
        c.a[5] = c.movi(SLOTS);
        loop {
            c.a[0] = c.ld(c.a[5], 0);
            c.cmp(c.a[1], c.a[0]);
            if c.a[1] == c.a[0] {
                return done(c, save, false);
            }
            c.a[5] = c.add(c.a[5], SLOT_SIZE);
            c.cmp(c.a[5], SLOTS_END);
            if c.a[5] == SLOTS_END {
                break;
            }
        }
    } else {
        c.cmp(c.a[5], 0x4000);
        if c.a[5] == 0x4000 {
            // sounds 40h-4Fh replace a slot playing the same sound; 41h
            // from P2's side is 42h
            c.a[5] = c.mov(c.a[1]);
            c.a[5] = c.sll(c.a[5], 8);
            c.cmp(c.a[5], 0x4100);
            if c.a[5] == 0x4100 {
                c.a[2] = c.ld(c.a[8] + 0x1C0, 0);
                c.cmp(c.a[2], 1);
                if c.a[2] != 1 {
                    c.a[1] = c.movi(0x42);
                }
            }
            search_same = true;
        }
    }
    if search_same {
        c.b[0] = c.clr();
        c.b[0] = c.not(c.b[0]);
        c.a[2] = c.movi(SLOTS - SLOT_SIZE + 0x10);
        c.a[5] = c.movi(SLOTS - SLOT_SIZE);
        loop {
            c.b[0] = c.inc(c.b[0], 1);
            c.cmp(c.b[0], 5);
            if c.b[0] == 5 {
                break;
            }
            c.a[2] = c.add(c.a[2], SLOT_SIZE);
            c.a[5] = c.add(c.a[5], SLOT_SIZE);
            c.a[0] = c.ld(c.a[5], 0);
            c.cmp(c.a[1], c.a[0]);
            if c.a[1] == c.a[0] {
                c.b[0] = c.sll(c.b[0], 5);
                c.b[0] = c.add(c.b[0], SLOT_ENTRY);
                c.b[0] = c.ld(c.b[0], 1);
                let incs = SLOT_STORE.wrapping_sub(c.b[0]) / 0x10;
                return slot_found(c, incs);
            }
        }
    }
    // a free slot (A3 + its number)
    for k in 0..5 {
        c.a[5] = c.movi(SLOTS + k * SLOT_SIZE);
        c.a[2] = c.movi(SLOTS + k * SLOT_SIZE + 0x10);
        c.a[0] = c.ld(SLOTS + k * SLOT_SIZE, 0);
        if c.a[0] == 0 {
            return slot_found(c, k);
        }
    }
    // none free: the one with the lowest id word, if below ours
    c.a[14] = c.clr();
    c.a[5] = c.movi(SLOTS);
    for k in 1..5 {
        let a5 = c.a[5];
        c.a[0] = c.ld(a5, 0);
        c.a[2] = c.ld(SLOTS + k * SLOT_SIZE, 0);
        c.cmp(c.a[2], c.a[0]);
        if c.c() {
            c.a[5] = c.movi(SLOTS + k * SLOT_SIZE);
            c.a[14] = c.movk(k);
        }
    }
    c.a[3] = c.add(c.a[3], c.a[14]);
    c.a[2] = c.mov(c.a[5]);
    c.a[2] = c.add(c.a[2], 0x10);
    let a5 = c.a[5];
    c.a[0] = c.ld(a5, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.c() {
        return done(c, save, false);
    }
    slot_found(c, 0);
}

/// A5/A2 = the slot's id/priority words, A3 + `incs` = the DCS command:
/// take the slot and send it (sound_send, then the ROM tail).
fn slot_found(c: &mut Ctx, incs: u32) {
    for _ in 0..incs {
        c.a[3] = c.inc(c.a[3], 1);
    }
    let (a5, a2) = (c.a[5], c.a[2]);
    c.st_(a5, 0, c.a[1]);
    c.st_(a2, 0, c.a[4]);
    c.push(AFTER_SEND);
    c.jump = Some(SOUND_SEND);
}

/// A0 = sound index in A8's character's sound table.
pub fn char_sound(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[1] = c.sll(c.a[1], 5);
    c.a[1] = c.add(c.a[1], CHAR_SOUNDS);
    c.a[1] = c.ld(c.a[1], 1);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], c.a[1]);
    let save = c.a;
    c.sp = c.sp.wrapping_sub(6 * 0x20);
    for r in 0..6 {
        let (a, v) = (c.sp + 0x20 * (5 - r as u32), c.a[r]);
        c.wl(a, v);
    }
    play_entry(c, save);
}

/// char_sound with the opponent's character's table.
pub fn opp_char_sound(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[1] = c.ld(a8 + 0x1F0, 0);
    c.push(c.a[1]);
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.mvm(c.a[1] + 0x1F0, a8 + 0x1F0, 0);
    if c.call(char_sound, 0xFFB5_A760) {
        return;
    }
    c.a[1] = c.pop();
    c.st_(a8 + 0x1F0, 0, c.a[1]);
}

/// A0 = first << 16 | count: char_sound of a random one of them.
pub fn char_sound_random(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.zext(c.a[0], 0);
    c.a[1] = c.srl(c.a[1], 16);
    super::random::random(c);
    c.a[0] = c.dec(c.a[0], 1);
    c.a[0] = c.add(c.a[0], c.a[1]);
    char_sound(c);
}

pub fn sound_slots_clear(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.movi(SLOTS);
    loop {
        let a1 = c.a[1];
        c.st_(a1, 0, 0);
        c.a[1] = c.a[1].wrapping_add(c.fsize(0));
        c.cmp(c.a[1], SLOTS_END);
        if c.a[1] == SLOTS_END {
            break;
        }
    }
}

/// Returns to an inline table of A0 sound entries (20h bits each): drop
/// the return address, pick one at random and play it (ROM, FFB58750,
/// with A0-A5 saved).
pub fn pick_random_inline(c: &mut Ctx) {
    c.a[1] = c.pop();
    c.b[3] = c.ld(0x0106_2100, 0);
    if !c.z() {
        c.jump = Some(0xFFB5_A2A0);
        return;
    }
    super::random::random(c);
    c.a[0] = c.dec(c.a[0], 1);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.mmtm_sp(&[0, 1, 2, 3, 4, 5]);
    c.jump = Some(0xFFB5_8750);
}

/// One of 4 swing sounds (inline table at FFB58420).
pub fn attack_sound(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    c.push(0xFFB5_8420);
    pick_random_inline(c);
}

/// A0 = group: A0 = its table.
pub fn sound_group_table(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFB5_6820);
    c.a[0] = c.ld(c.a[0], 1);
}

/// A0 = sound group: its entry count, then per character variant (by
/// FFB57A00[char]; negative: none) a list of that many; play one at
/// random.
pub fn sound_group_pick(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3, 4]);
    sound_group_table(c);
    let a0 = c.a[0];
    c.a[2] = c.ld(a0, 0);
    c.a[0] = a0.wrapping_add(c.fsize(0));
    c.a[3] = c.mov(c.a[2]);
    c.a[2] = c.sll(c.a[2], 5);
    c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[1] = c.add(c.a[1], 0xFFB5_7A00);
    c.a[1] = c.ld(c.a[1], 0);
    if c.cc(crate::ctx::Cc::Mi) {
        return sound_group_done(c);
    }
    if !c.z() {
        loop {
            c.a[0] = c.add(c.a[0], c.a[2]);
            c.a[1] = c.a[1].wrapping_sub(1);
            if c.a[1] == 0 {
                break;
            }
        }
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[3]);
    c.a[3] = c.movi(0xFFB5_6710);
    c.push(c.a[3]);
    c.push(c.a[1]);
    pick_random_inline(c);
}

/// FFB56710: MMFM SP,A1-A4.
pub fn sound_group_done(c: &mut Ctx) {
    c.mmfm_sp(&[1, 2, 3, 4]);
}

/// One of 3 sounds from the inline table at FFB57BD0.
pub fn sound_pick_3b(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    c.push(0xFFB5_7BD0);
    pick_random_inline(c);
}

/// One of 5 sounds from the inline table at FFB57C60.
pub fn sound_pick_5(c: &mut Ctx) {
    c.a[0] = c.movk(5);
    c.push(0xFFB5_7C60);
    pick_random_inline(c);
}

/// One of 3 sounds from the inline table at FFB57D30.
pub fn sound_pick_3c(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    c.push(0xFFB5_7D30);
    pick_random_inline(c);
}

/// One of 4 sounds from the inline table at FFB57DC0.
pub fn pick_random_inline4(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    c.push(0xFFB5_7DC0);
    pick_random_inline(c);
}

/// One of 4 sounds from the inline table at FFB57E70.
pub fn sound_pick_4(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    c.push(0xFFB5_7E70);
    pick_random_inline(c);
}

/// One of 2 sounds from the inline table at FFB57F20.
pub fn pick_random_inline2b(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.push(0xFFB5_7F20);
    pick_random_inline(c);
}

/// One of 2 sounds from the inline table at FFB57F90.
pub fn sound_pick_1f0f(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.push(0xFFB5_7F90);
    pick_random_inline(c);
}

/// One of 2 sounds from the inline table at FFB58000.
pub fn hit_sound_mid(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.push(0xFFB5_8000);
    pick_random_inline(c);
}

/// One of 3 sounds from the inline table at FFB58070.
pub fn hit_sound_hard(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    c.push(0xFFB5_8070);
    pick_random_inline(c);
}

/// One of 2 sounds from the inline table at FFB58100.
pub fn sound_pick_2b(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.push(0xFFB5_8100);
    pick_random_inline(c);
}

/// One of 5 sounds from the inline table at FFB581E0.
pub fn pick_random_inline5(c: &mut Ctx) {
    c.a[0] = c.movk(5);
    c.push(0xFFB5_81E0);
    pick_random_inline(c);
}

/// One of 2 sounds from the inline table at FFB58300.
pub fn hit_sound_low(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.push(0xFFB5_8300);
    pick_random_inline(c);
}

/// Sound group 2 and a 60006h screen shake.
pub fn sound_2_shake(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(sound_group_pick, 0xFFAE_7550) {
        return;
    }
    c.a[11] = c.movi(0x0006_0006);
    super::attack::shake_screen(c);
}

pub fn char_sound_jmp(c: &mut Ctx) {
    char_sound(c);
}

/// The big swing sound, then sound group 0.
pub fn swing_sound_group(c: &mut Ctx) {
    if c.call(super::misc::swing_sound_big, 0xFFB5_82A0) {
        return;
    }
    c.a[0] = c.clr();
    sound_group_pick(c);
}

/// char_sound A0 as character A1.
pub fn char_sound_as_2(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[2] = c.ld(a8 + 0x1F0, 0);
    c.push(c.a[2]);
    c.st_(a8 + 0x1F0, 0, c.a[1]);
    if c.call(char_sound, 0xFFB5_A8B0) {
        return;
    }
    c.a[1] = c.pop();
    c.st_(a8 + 0x1F0, 0, c.a[1]);
}

/// B2 = 0: the high word of A0, else the low: sound_call / char_sound.
fn sound_half(c: &mut Ctx) {
    c.b[2] = c.mov(c.b[2]);
    if c.z() {
        c.a[0] = c.srl(c.a[0], 0x10);
    }
    c.a[0] = c.zext(c.a[0], 0);
    super::jump_ptr(c, c.a[14]);
}

pub fn sound_call_half(c: &mut Ctx) {
    c.a[14] = c.movi(0xFFB5_8650);
    sound_half(c);
}

pub fn char_sound_half(c: &mut Ctx) {
    c.a[14] = c.movi(0xFFB5_A5F0);
    sound_half(c);
}

pub fn sound_group_9(c: &mut Ctx) {
    c.a[0] = c.movk(9);
    super::jump_ptr(c, 0xFFB5_6560);
}

/// Sound command 0 (all off) and the sound slots cleared.
pub fn sound_send_clear(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[3] = c.clr();
    if super::call_ptr(c, 0xFFB5_A110, 0xFFB5_9480) || super::call_ptr(c, 0xFFB5_94D0, 0xFFB5_94A0) {
        return;
    }
    c.mmfm_sp(&[0, 1]);
}
