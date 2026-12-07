//! Button and stick events: a process started for each press or release
//! (from the switch scan) runs one of these stubs: it is gated by the
//! player's state and game state, logged in the input history, the
//! press time stamped, and the char's handler for that input run
//! (button_press_moves / button_release_moves; specials.rs).

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF81_ADD0, p1_press_hp),
    f!(0xFF81_AE30, p1_press_lp),
    f!(0xFF81_AF00, p1_press_bl_go),
    f!(0xFF81_AF50, p1_press_hk),
    f!(0xFF81_AFA0, p1_press_lk),
    f!(0xFF81_AFF0, p1_press_up),
    f!(0xFF81_B050, p1_press_down),
    f!(0xFF81_B0B0, p1_press_left),
    f!(0xFF81_B110, p1_press_right),
    f!(0xFF81_B170, p2_press_hp),
    f!(0xFF81_B1D0, p2_press_lp),
    f!(0xFF81_B2A0, p2_press_bl_go),
    f!(0xFF81_B2F0, p2_press_hk),
    f!(0xFF81_B340, p2_press_lk),
    f!(0xFF81_B390, p2_press_up),
    f!(0xFF81_B3F0, p2_press_down),
    f!(0xFF81_B450, p2_press_right),
    f!(0xFF81_B4B0, p2_press_left),
    f!(0xFF81_B510, p1_press_rn),
    f!(0xFF81_B560, p2_press_rn),
    f!(0xFF81_B610, p1_release_hp),
    f!(0xFF81_B670, p1_release_lp),
    f!(0xFF81_B6D0, p1_release_bl),
    f!(0xFF81_B730, p1_release_hk),
    f!(0xFF81_B790, p1_release_lk),
    f!(0xFF81_B7F0, p1_release_rn),
    f!(0xFF81_B850, p2_release_rn),
    f!(0xFF81_B8B0, p2_release_hp),
    f!(0xFF81_B910, p2_release_lp),
    f!(0xFF81_B970, p2_release_bl),
    f!(0xFF81_B9D0, p2_release_hk),
    f!(0xFF81_BA30, p2_release_lk),
    f!(0xFF81_AE80, p1_press_bl),
    f!(0xFF81_B220, p2_press_bl),
    f!(0xFF81_BAF0, button_event),
    f!(0xFF81_C720, button_gate_p1),
    f!(0xFF81_C6D0, button_gate_p2),
];

const GAME_STATE: u32 = 0x0106_0960;
const P1_STATE: u32 = 0x0106_09A0;
const P2_STATE: u32 = 0x0106_1550;
const P1_OBJ: u32 = 0x0106_09D0;
const P2_OBJ: u32 = 0x0106_1580;
const P1_PROC: u32 = 0x0106_0A10;
const P2_PROC: u32 = 0x0106_15C0;
/// Per player: a table by input of processes' entries to restart.
const P1_INPUT_ENTRIES: u32 = 0x0106_09F0;
const P2_INPUT_ENTRIES: u32 = 0x0106_15A0;
const FRAME_COUNT: u32 = 0x0105_D800;
const BUTTON_FRAME_PTRS: u32 = 0xFF81_C330;
const BUTTON_PRESS_MOVES: u32 = 0xFF9C_D620;
const BUTTON_RELEASE_MOVES: u32 = 0xFF9D_2210;
const PROCESS_DIE: u32 = 0xFF96_9950;

/// The tails the stubs jump to: (A2 player, A3 press).
#[derive(Clone, Copy)]
struct Tail(bool, bool);
const P1_PRESS: Tail = Tail(false, true);
const P2_PRESS: Tail = Tail(true, true);
const P1_RELEASE: Tail = Tail(false, false);
const P2_RELEASE: Tail = Tail(true, false);

/// MOVI/MOVK code,A0; MOVI history,A1; then A2 / A3 and button_event.
fn stub(c: &mut Ctx, movi: bool, code: u32, hist: u32, t: Tail) {
    c.a[0] = if movi { c.movi(code) } else { c.movk(code) };
    c.a[1] = c.movi(hist);
    c.a[2] = if t.0 { c.movk(1) } else { c.clr() };
    c.a[3] = if t.1 { c.movk(1) } else { c.clr() };
    button_event(c);
}

/// Block pressed in game state 1 (attract): the EJB code entry instead.
pub fn p1_press_bl(c: &mut Ctx) {
    c.a[0] = c.ld(GAME_STATE, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return super::jump_ptr(c, 0xFFB6_03B0);
    }
    p1_press_bl_go(c);
}

pub fn p2_press_bl(c: &mut Ctx) {
    c.a[0] = c.ld(GAME_STATE, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return super::jump_ptr(c, 0xFFB6_03D0);
    }
    p2_press_bl_go(c);
}

/// A0 input code, A1 history, A2 player (0 / 1), A3 press (1) or
/// release (0).
pub fn button_event(c: &mut Ctx) {
    c.a[4] = c.movi(0xFF81_C720);
    c.a[2] = c.mov(c.a[2]);
    let gate: fn(&mut Ctx) = if c.z() {
        button_gate_p1
    } else {
        c.a[4] = c.movi(0xFF81_C6D0);
        button_gate_p2
    };
    if c.call(gate, 0xFF81_BB80) {
        return;
    }
    c.push(c.a[0]);
    if c.call(super::moves::input_hist_push, 0xFF81_BBB0) {
        return;
    }
    c.a[0] = c.pop();
    c.a[2] = c.mov(c.a[2]);
    let (opp, opp_proc, me_proc, me) = if c.z() { (P2_OBJ, P2_PROC, P1_PROC, P1_OBJ) } else { (P1_OBJ, P1_PROC, P2_PROC, P2_OBJ) };
    c.a[8] = c.ld(opp, 1);
    if c.z() {
        return super::jump_ptr(c, PROCESS_DIE);
    }
    let a13 = c.a[13];
    c.st_(a13.wrapping_add(0x140), 1, c.a[8]);
    c.a[8] = c.ld(opp_proc, 1);
    c.st_(a13.wrapping_add(0x170), 1, c.a[8]);
    c.a[8] = c.ld(me_proc, 1);
    c.st_(a13.wrapping_add(0x290), 1, c.a[8]);
    c.mvm(c.a[8].wrapping_add(0x100), a13.wrapping_add(0x100), 1);
    c.a[8] = c.ld(me, 1);
    c.a[3] = c.mov(c.a[3]);
    if !c.z() {
        c.a[4] = c.ld(P1_INPUT_ENTRIES, 1);
        c.a[5] = c.ld(P1_PROC, 1);
        c.a[2] = c.mov(c.a[2]);
        if !c.z() {
            c.a[4] = c.ld(P2_INPUT_ENTRIES, 1);
            c.a[5] = c.ld(P2_PROC, 1);
        }
        c.a[6] = c.mov(c.a[0]);
        c.a[6] = c.sll(c.a[6], 5);
        c.a[6] = c.add(c.a[6], c.a[4]);
        c.a[7] = c.ld(c.a[6], 1);
        if !c.z() {
            c.push(c.a[0]);
            c.a[0] = c.mov(c.a[5]);
            if c.call(super::process::process_set_entry, 0xFF81_C060) {
                return;
            }
            c.a[0] = c.pop();
        }
        c.mmtm_sp(&[0, 1]);
        c.a[0] = c.sll(c.a[0], 6);
        c.a[4] = c.mov(c.a[0]);
        c.a[0] = c.add(c.a[0], BUTTON_FRAME_PTRS);
        c.a[1] = c.ld(c.a[0], 1);
        c.a[4] = c.ld(c.a[0].wrapping_add(0x20), 1);
        c.a[2] = c.mov(c.a[2]);
        if !c.z() {
            c.a[1] = c.add(c.a[1], 0x10);
            c.a[4] = c.add(c.a[4], 0x10);
        }
        c.a[0] = c.ld(FRAME_COUNT, 0);
        c.st_(c.a[1], 0, c.a[0]);
        c.st_(c.a[4], 0, c.a[0]);
        c.mmfm_sp(&[0, 1]);
    }
    c.a[4] = c.movi(BUTTON_PRESS_MOVES);
    c.a[3] = c.mov(c.a[3]);
    if c.z() {
        c.a[4] = c.movi(BUTTON_RELEASE_MOVES);
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sll(c.a[1], 5);
    c.a[1] = c.add(c.a[1], c.a[4]);
    c.a[1] = c.ld(c.a[1], 1);
    c.a[4] = c.ld(c.a[8].wrapping_add(0x1F0), 0);
    c.a[4] = c.sll(c.a[4], 5);
    c.a[4] = c.add(c.a[4], c.a[1]);
    c.a[4] = c.ld(c.a[4], 1);
    if c.z() {
        return super::jump_ptr(c, PROCESS_DIE);
    }
    super::jump_ptr(c, c.a[4]);
}

/// The input counts only if the player is in (state 1) and the game is
/// fighting (state 2) or in states 9 / 13h; in states 9 / 13h a press
/// (A3) instead marks the input's frame flag and ends (process_die), as
/// does anything else.
pub fn button_gate_p1(c: &mut Ctx) {
    c.b[1] = c.clr();
    c.b[0] = c.ld(P1_STATE, 0);
    gate(c);
}

pub fn button_gate_p2(c: &mut Ctx) {
    c.b[1] = c.movk(1);
    c.b[0] = c.ld(P2_STATE, 0);
    gate(c);
}

fn gate(c: &mut Ctx) {
    c.b[2] = c.ld(GAME_STATE, 0);
    c.cmp(c.b[2], 0x13);
    if !c.z() {
        c.cmp(c.b[0], 1);
        if !c.z() {
            c.b[0] = c.pop();
            return super::jump_ptr(c, PROCESS_DIE);
        }
        c.b[0] = c.mov(c.b[2]);
        c.cmp(c.b[0], 9);
        if !c.z() {
            c.cmp(c.b[0], 2);
            if c.z() {
                return;
            }
            c.b[0] = c.pop();
            return super::jump_ptr(c, PROCESS_DIE);
        }
    }
    c.b[0] = c.pop();
    c.a[3] = c.mov(c.a[3]);
    if !c.z() {
        c.a[0] = c.sll(c.a[0], 6);
        c.a[0] = c.add(c.a[0], BUTTON_FRAME_PTRS);
        c.a[0] = c.ld(c.a[0], 1);
        c.a[1] = c.mov(c.b[1]);
        c.a[1] = c.sll(c.a[1], 4);
        c.a[0] = c.add(c.a[0], c.a[1]);
        c.a[1] = c.movk(1);
        c.st_(c.a[0], 0, c.a[1]);
    }
    super::jump_ptr(c, PROCESS_DIE);
}

pub fn p1_press_hp(c: &mut Ctx) {
    stub(c, true, 0x0, 0x0106_0AD0, P1_PRESS);
}
pub fn p1_press_lp(c: &mut Ctx) {
    stub(c, false, 0x1, 0x0106_0AD0, P1_PRESS);
}
pub fn p1_press_bl_go(c: &mut Ctx) {
    stub(c, false, 0x2, 0x0106_0AD0, P1_PRESS);
}
pub fn p1_press_hk(c: &mut Ctx) {
    stub(c, false, 0x3, 0x0106_0AD0, P1_PRESS);
}
pub fn p1_press_lk(c: &mut Ctx) {
    stub(c, false, 0x4, 0x0106_0AD0, P1_PRESS);
}
pub fn p1_press_up(c: &mut Ctx) {
    stub(c, true, 0x6, 0x0106_0D70, P1_PRESS);
}
pub fn p1_press_down(c: &mut Ctx) {
    stub(c, true, 0x7, 0x0106_0D70, P1_PRESS);
}
pub fn p1_press_left(c: &mut Ctx) {
    stub(c, true, 0x8, 0x0106_0D70, P1_PRESS);
}
pub fn p1_press_right(c: &mut Ctx) {
    stub(c, true, 0x9, 0x0106_0D70, P1_PRESS);
}
pub fn p2_press_hp(c: &mut Ctx) {
    stub(c, true, 0x0, 0x0106_1680, P2_PRESS);
}
pub fn p2_press_lp(c: &mut Ctx) {
    stub(c, false, 0x1, 0x0106_1680, P2_PRESS);
}
pub fn p2_press_bl_go(c: &mut Ctx) {
    stub(c, false, 0x2, 0x0106_1680, P2_PRESS);
}
pub fn p2_press_hk(c: &mut Ctx) {
    stub(c, false, 0x3, 0x0106_1680, P2_PRESS);
}
pub fn p2_press_lk(c: &mut Ctx) {
    stub(c, false, 0x4, 0x0106_1680, P2_PRESS);
}
pub fn p2_press_up(c: &mut Ctx) {
    stub(c, true, 0x6, 0x0106_1920, P2_PRESS);
}
pub fn p2_press_down(c: &mut Ctx) {
    stub(c, true, 0x7, 0x0106_1920, P2_PRESS);
}
pub fn p2_press_right(c: &mut Ctx) {
    stub(c, true, 0x9, 0x0106_1920, P2_PRESS);
}
pub fn p2_press_left(c: &mut Ctx) {
    stub(c, true, 0x8, 0x0106_1920, P2_PRESS);
}
pub fn p1_press_rn(c: &mut Ctx) {
    stub(c, false, 0x5, 0x0106_0AD0, P1_PRESS);
}
pub fn p2_press_rn(c: &mut Ctx) {
    stub(c, false, 0x5, 0x0106_1680, P2_PRESS);
}
pub fn p1_release_hp(c: &mut Ctx) {
    stub(c, true, 0x0, 0x0106_1010, P1_RELEASE);
}
pub fn p1_release_lp(c: &mut Ctx) {
    stub(c, true, 0x1, 0x0106_1010, P1_RELEASE);
}
pub fn p1_release_bl(c: &mut Ctx) {
    stub(c, true, 0x2, 0x0106_1010, P1_RELEASE);
}
pub fn p1_release_hk(c: &mut Ctx) {
    stub(c, true, 0x3, 0x0106_1010, P1_RELEASE);
}
pub fn p1_release_lk(c: &mut Ctx) {
    stub(c, true, 0x4, 0x0106_1010, P1_RELEASE);
}
pub fn p1_release_rn(c: &mut Ctx) {
    stub(c, true, 0x5, 0x0106_1010, P1_RELEASE);
}
pub fn p2_release_rn(c: &mut Ctx) {
    stub(c, true, 0x5, 0x0106_1BC0, P2_RELEASE);
}
pub fn p2_release_hp(c: &mut Ctx) {
    stub(c, true, 0x0, 0x0106_1BC0, P2_RELEASE);
}
pub fn p2_release_lp(c: &mut Ctx) {
    stub(c, true, 0x1, 0x0106_1BC0, P2_RELEASE);
}
pub fn p2_release_bl(c: &mut Ctx) {
    stub(c, true, 0x2, 0x0106_1BC0, P2_RELEASE);
}
pub fn p2_release_hk(c: &mut Ctx) {
    stub(c, true, 0x3, 0x0106_1BC0, P2_RELEASE);
}
pub fn p2_release_lk(c: &mut Ctx) {
    stub(c, true, 0x4, 0x0106_1BC0, P2_RELEASE);
}
