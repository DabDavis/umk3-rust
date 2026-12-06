//! A human-controlled fighter standing (FF81F920): the per-frame loop that
//! reads the stick and BL and branches to the moves (still ROM: walking,
//! jumping, crouching, blocking, the button handlers).

use crate::ctx::{Cc, Ctx};
use crate::Func;

use super::input::stick_held;
use super::process::process_sleep;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF81_F920, human_stand),
    f!(0xFF81_FA80, human_stand_loop),
    f!(0xFF81_FC00, human_stand_frame),
    f!(0xFF9B_2200, proc_stack_reset),
    f!(0xFF9A_FAA0, obj_height),
    f!(0xFF82_6620, round_end_jump),
    f!(0xFF9B_5760, is_shang),
    f!(0xFF9B_55F0, morph_timeout),
];

const FIGHT_LIVE: u32 = 0x0106_2150;
const ROUND_END: u32 = 0x0106_22A0;
const FLOOR_Y: u32 = 0x0105_F460;
const MORPH_FRAME_P1: u32 = 0x0106_2B40;

// ROM continuations
const TURN_AROUND: u32 = 0xFFAC_A240;
const WAIT_FIGHT_START_LOOP: u32 = 0xFF81_F8B0;
const BLOCK: u32 = 0xFF82_38C0;
const WALK_RIGHT: u32 = 0xFF82_1160;
const WALK_LEFT: u32 = 0xFF82_10B0;
const JUMP_UP: u32 = 0xFF81_FD70;
const CROUCH: u32 = 0xFF82_0000;
const CROUCH_HELD: u32 = 0xFF81_FF60;
const MORPH_BACK: u32 = 0xFF9B_57D0;

/// The process stack (A12) back to its base, A13 + 6F0h.
pub fn proc_stack_reset(c: &mut Ctx) {
    c.a[12] = c.mov(c.a[13]);
    c.a[12] = c.add(c.a[12], 0x6F0);
}

/// A1 = A8's height above the floor (from its top).
pub fn obj_height(c: &mut Ctx) {
    super::hit::obj_top_y(c);
    c.a[1] = c.ld(FLOOR_Y, 0);
    c.a[1] = c.sub(c.a[1], c.a[0]);
}

/// The round is over: go to its handler (finish him, P1 won, P2 won).
pub fn round_end_jump(c: &mut Ctx) {
    c.a[0] = c.ld(ROUND_END, 0);
    if c.z() {
        return;
    }
    c.cmp(c.a[0], 4);
    if c.cc(Cc::Hi) {
        c.jump = Some(0xFF82_6790);
        return;
    }
    c.a[0] = c.dec(c.a[0], 1);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFF82_6710);
    c.a[0] = c.ld(c.a[0], 1);
    c.jump = Some(c.a[0]);
}

/// C set when the process is Shang Tsung (+210h bit 9).
pub fn is_shang(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[13] + 0x210, 0);
    let s = c.btst(c.a[4], 9);
    c.setc(s);
}

/// Shang Tsung morphed for 200h frames since the morph: drop the return
/// address and morph back (ROM).
pub fn morph_timeout(c: &mut Ctx) {
    is_shang(c);
    if !c.c() {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0xC);
    if c.z() {
        return;
    }
    c.a[0] = c.movi(MORPH_FRAME_P1);
    super::obj::frames_since_press(c);
    c.cmp(c.a[1], 0x200);
    if c.c() {
        return;
    }
    c.a[0] = c.pop();
    c.jump = Some(MORPH_BACK);
}

/// Standing: the stand handler, a fresh process stack; down held: crouch
/// (high: FF820000, else straight to the crouch frame); else the stance.
pub fn human_stand(c: &mut Ctx) {
    super::obj::set_handler_q(c);
    proc_stack_reset(c);
    stick_held(c);
    if c.btst(c.a[0], 1) {
        obj_height(c);
        c.cmp(c.a[1], 0x60);
        c.jump = Some(if c.cc(Cc::Hi) { CROUCH } else { CROUCH_HELD });
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x220, 0, 0);
    if c.call(super::input::fighter_stance, 0xFF81_FA80) {
        return;
    }
    human_stand_loop(c);
}

/// Turned away: turn around (process-stack call, back at FF81FB30). The
/// round over: its handler. Fight not live: wait for it. Else a frame.
pub fn human_stand_loop(c: &mut Ctx) {
    super::obj::facing_opponent(c);
    if !c.c() {
        c.a[7] = c.add(0xFF81_FAD0, 0x60);
        c.a[12] = c.a[12].wrapping_sub(0x20);
        let (a, v) = (c.a[12], c.a[7]);
        c.wl(a, v);
        c.jump = Some(TURN_AROUND);
        return;
    }
    if c.call(round_end_jump, 0xFF81_FB70) {
        return;
    }
    c.a[0] = c.ld(FIGHT_LIVE, 0);
    if c.z() {
        c.jump = Some(WAIT_FIGHT_START_LOOP);
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF81_FC00);
}

/// BL: block. Stick right/left/up/down: walk, jump, crouch. Else the
/// morph timer, the stance animation, and the loop.
pub fn human_stand_frame(c: &mut Ctx) {
    super::hit::bl_held(c);
    if c.c() {
        c.jump = Some(BLOCK);
        return;
    }
    stick_held(c);
    for (bit, to) in [(3, WALK_RIGHT), (2, WALK_LEFT), (0, JUMP_UP), (1, CROUCH)] {
        if c.btst(c.a[0], bit) {
            c.jump = Some(to);
            return;
        }
    }
    if c.call(morph_timeout, 0xFF81_FD30) {
        return;
    }
    if c.call(super::anim::anim_tick, 0xFF81_FD60) {
        return;
    }
    human_stand_loop(c);
}
