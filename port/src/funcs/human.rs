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
    f!(0xFF82_10B0, human_walk_left),
    f!(0xFF82_1160, human_walk_right),
    f!(0xFF82_1470, human_walk_frame),
    f!(0xFF82_1670, human_turn_if_needed),
    f!(0xFFB0_3610, walk_back_params),
    f!(0xFFB0_3690, walk_fwd_params),
    f!(0xFFB0_3750, walk_params_get),
    f!(0xFF82_0000, human_crouch),
    f!(0xFF81_FF60, crouch_held),
    f!(0xFF81_FFA0, crouch_held_animated),
    f!(0xFF81_FFF0, crouch_hold),
    f!(0xFF82_0090, crouch_hold),
    f!(0xFF82_00E0, crouch_wait),
    f!(0xFF82_0170, crouch_frame),
    f!(0xFF82_0220, crouch_turned),
    f!(0xFF82_02E0, crouch_release),
    f!(0xFF82_04B0, crouch_begin),
    f!(0xFFAC_A450, char_anim5_play),
    f!(0xFF82_5A10, back_to_neutral),
    f!(0xFF9C_D3D0, fighter_neutral),
    f!(0xFF82_46F0, attack_check_mark),
    f!(0xFF82_5FC0, wait_new_press),
    f!(0xFF82_6010, wait_new_press_frame),
    f!(0xFF82_0E10, human_crouch_lk),
    f!(0xFF82_0E80, crouch_lk_done),
    f!(0xFF82_0F60, crouch_lk_slept),
    f!(0xFF82_0FE0, crouch_lk_recovered),
    f!(0xFFAC_9D90, anim_play_action0),
    f!(0xFFAC_9DA0, anim_play_action_combo),
    f!(0xFFAC_9E10, anim_play_action_combo_end),
    f!(0xFF81_FD70, human_jump_up),
    f!(0xFF82_2CD0, randper_stick_wait),
    f!(0xFF82_2E20, randper_stick_slept),
    f!(0xFF81_FE30, human_jump_up_go),
    f!(0xFFAC_C540, jump_up_begin),
    f!(0xFFAC_C720, land_begin),
    f!(0xFFAC_C7B0, land_after_sound),
    f!(0xFFAC_C930, land_slept),
    f!(0xFFAC_C9C0, land_done),
    f!(0xFFAC_CD40, land_handler_q),
    f!(0xFF82_5A40, throw_escape_chance),
    f!(0xFF82_5CB0, throw_escaped),
    f!(0xFF82_0770, human_uppercut),
    f!(0xFF82_0800, human_uppercut_done),
    f!(0xFF81_F420, randper_morph),
    f!(0xFF81_F7A0, human_round_begin),
    f!(0xFF81_F8B0, human_wait_fight),
    f!(0xFF82_5350, human_jump_up_kick),
    f!(0xFF82_53E0, human_jump_up_kick_done),
    f!(0xFF82_72F0, smoke_round_start),
    f!(0xFF82_7460, human_smoke_hold),
    f!(0xFF82_75E0, human_smoke_hold_b),
    f!(0xFF82_52B0, human_kunglao_du),
    f!(0xFF82_5340, human_kunglao_du_b),
    f!(0xFF82_0690, human_crouch_lp),
    f!(0xFF82_0720, human_crouch_lp_b),
];

const CROUCH_BLOCK: u32 = 0xFF82_0820;

const RUN_START: u32 = 0xFF82_1770;
const BACK_TO_NEUTRAL: u32 = 0xFF82_5A10;
const WALK_FWD: u32 = 0xFFB0_3690;
const WALK_BACK: u32 = 0xFFB0_3610;

const FIGHT_LIVE: u32 = 0x0106_2150;
const ROUND_END: u32 = 0x0106_22A0;
const FLOOR_Y: u32 = 0x0105_F460;
const MORPH_FRAME_P1: u32 = 0x0106_2B40;

// ROM continuations
const TURN_AROUND: u32 = 0xFFAC_A240;
const WAIT_FIGHT_START_LOOP: u32 = 0xFF81_F8B0;
const BLOCK: u32 = 0xFF82_38C0;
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
        c.jump = Some(if c.cc(Cc::Hi) { 0xFF82_0000 } else { CROUCH_HELD });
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
    for (bit, to) in [(3, 0xFF82_1160), (2, 0xFF82_10B0), (0, 0xFF81_FD70), (1, 0xFF82_0000)] {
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

/// Walking: stick bit A0 (4 left, 8 right) in +290h (the mask the walk
/// frame tests), forward or back by A8's facing.
pub fn human_walk_left(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.a[4] = c.and(c.a[4], 0x10);
    c.a[4] = c.xor(c.a[4], 0x10);
    c.a[0] = c.movi(4);
    walk(c);
}

pub fn human_walk_right(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    c.a[4] = c.and(c.a[4], 0x10);
    c.a[0] = c.movi(8);
    walk(c);
}

/// A4 = 0: forward (RUN held with meter: run instead). Animation 1 or 2
/// at the character's walk rate and speed (+230h: which one, +1B0h: the
/// script start).
fn walk(c: &mut Ctx) {
    let a13 = c.a[13];
    c.st_(a13 + 0x290, 0, c.a[0]);
    c.a[2] = c.clr();
    c.st_(a13 + 0x1F0, 0, 0);
    c.a[5] = c.movi(WALK_FWD);
    c.a[9] = c.movk(1);
    c.a[4] = c.mov(c.a[4]);
    if !c.z() {
        c.a[5] = c.movi(WALK_BACK);
    }
    c.cmp(c.a[5], WALK_FWD);
    if c.z() {
        super::input::run_button_ok(c);
        if c.c() {
            c.jump = Some(RUN_START);
            return;
        }
    }
    let params: fn(&mut Ctx) = if c.a[5] == WALK_FWD { walk_fwd_params } else { walk_back_params };
    if c.call(params, 0xFF82_1330) {
        return;
    }
    c.a[9] = c.mov(c.a[2]);
    if c.call(super::anim::anim_set_rate, 0xFF82_1370) {
        return;
    }
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::obj::set_xvel_want, 0xFF82_13B0) {
        return;
    }
    c.st_(a13 + 0x230, 0, c.a[9]);
    if c.call(super::obj::char_anim, 0xFF82_1400) {
        return;
    }
    c.st_(a13 + 0x1B0, 1, c.a[9]);
    walk_sleep(c);
}

fn walk_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF82_1470);
}

/// Each frame: the round over; RUN (forward); an angled jump; turning
/// round; the animation; the stick released: stop, back to neutral.
pub fn human_walk_frame(c: &mut Ctx) {
    if c.call(round_end_jump, 0xFF82_1490) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        super::input::run_button_ok(c);
        if c.c() {
            c.jump = Some(RUN_START);
            return;
        }
    }
    if c.call(super::fx::human_angled_jump_chk, 0xFF82_1530) {
        return;
    }
    if c.call(human_turn_if_needed, 0xFF82_1550) {
        return;
    }
    if c.call(super::anim::anim_tick, 0xFF82_1580) {
        return;
    }
    super::input::stick_held_masked(c);
    if !c.z() {
        return walk_sleep(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x1B0, 1);
    c.a[0] = c.sub(c.a[0], c.a[9]);
    c.a[0] = c.abs(c.a[0]);
    c.a[0] = c.srl(c.a[0], 5);
    c.cmp(c.a[0], 3);
    if c.call(super::obj::fighter_stop, 0xFF82_1650) {
        return;
    }
    c.jump = Some(BACK_TO_NEUTRAL);
}

/// Facing away: drop the return address, turn around (process-stack
/// call), then back to neutral.
pub fn human_turn_if_needed(c: &mut Ctx) {
    super::obj::facing_opponent(c);
    if c.c() {
        return;
    }
    c.a[0] = c.pop();
    c.a[7] = c.add(0xFF82_16E0, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    c.jump = Some(TURN_AROUND);
}

/// A0 = a per-character table of rate:speed longs: A0 = the rate, A1 =
/// the speed << 4.
pub fn walk_params_get(c: &mut Ctx) {
    super::obj::char_long(c);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.zext(c.a[0], 0);
    c.a[1] = c.srl(c.a[1], 16);
    c.a[1] = c.sll(c.a[1], 4);
}

/// A2 = animation 2 (walk back), A0 = rate, A1 = x speed (away).
pub fn walk_back_params(c: &mut Ctx) {
    c.a[2] = c.movk(2);
    c.a[0] = c.movi(0xFFB0_3B10);
    walk_params_get(c);
    c.a[1] = c.neg(c.a[1]);
    mirror(c);
}

/// A2 = animation 1 (walk forward), A0 = rate, A1 = x speed (toward).
pub fn walk_fwd_params(c: &mut Ctx) {
    c.a[2] = c.movk(1);
    c.a[0] = c.movi(0xFFB0_37D0);
    walk_params_get(c);
    mirror(c);
}

fn mirror(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    if c.btst(c.a[4], 4) {
        c.a[1] = c.neg(c.a[1]);
    }
}

/// GETPC A7 at `at`; ADDI 60h,A7; MOVE A7,-*A12: a process-stack call
/// returning to `at` + 70h.
fn pstk_ret(c: &mut Ctx, at: u32) {
    c.a[7] = c.add(at + 0x10, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
}

/// Crouch down (process-stack call to crouch_begin), then hold.
pub fn human_crouch(c: &mut Ctx) {
    super::obj::set_handler_p(c);
    pstk_ret(c, 0xFF82_0020);
    crouch_begin(c);
}

/// Back to standing with down held and already low (as after a hit taken
/// crouching): straight to the crouch's frame (animation 4, a step on),
/// then crouched.
pub fn crouch_held(c: &mut Ctx) {
    c.a[9] = c.movk(4);
    if c.call(super::obj::char_anim, 0xFF81_FFA0) {
        return;
    }
    crouch_held_animated(c);
}

pub fn crouch_held_animated(c: &mut Ctx) {
    c.a[9] = c.add(c.a[9], 0x40);
    if c.call(super::anim::anim_step, 0xFF81_FFF0) {
        return;
    }
    crouch_hold(c);
}

pub fn crouch_hold(c: &mut Ctx) {
    c.b[0] = c.movi(0xFF82_3500);
    super::obj::set_side_handler(c);
    crouch_wait(c);
}

pub fn crouch_wait(c: &mut Ctx) {
    c.a[0] = c.movi(0x302);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF82_0170);
}

/// Each frame crouched: turn round (animation 5), BL: crouch block, the
/// round over; down still held: stay, else stand up.
pub fn crouch_frame(c: &mut Ctx) {
    super::obj::facing_opponent(c);
    if !c.c() {
        pstk_ret(c, 0xFF82_01B0);
        return char_anim5_play(c);
    }
    super::input::crouch_time_inc(c);
    super::hit::bl_held(c);
    if c.c() {
        c.jump = Some(CROUCH_BLOCK);
        return;
    }
    if c.call(round_end_jump, 0xFF82_02A0) {
        return;
    }
    stick_held(c);
    if c.btst(c.a[0], 1) {
        return crouch_wait(c);
    }
    crouch_release(c);
}

/// Back from turning round.
pub fn crouch_turned(c: &mut Ctx) {
    crouch_hold(c);
}

/// Stand up (process-stack call), then back to neutral (ROM).
pub fn crouch_release(c: &mut Ctx) {
    super::obj::set_handler_p(c);
    if c.call(super::obj::face_opponent, 0xFF82_0330) {
        return;
    }
    pstk_ret(c, 0xFF82_0330);
    super::input::stand_up(c);
}

/// Stop, face the opponent, play animation 4 (crouching), action 302h.
pub fn crouch_begin(c: &mut Ctx) {
    if c.call(super::obj::fighter_stop, 0xFF82_04D0) {
        return;
    }
    if c.call(super::obj::face_opponent, 0xFF82_0500) {
        return;
    }
    c.a[9] = c.movk(4);
    if c.call(super::obj::char_anim, 0xFF82_0540) {
        return;
    }
    c.a[0] = c.movk(2);
    c.a[1] = c.movi(0x302);
    super::play::anim_play_action(c);
}

/// Play animation 5 (turning round while crouched).
pub fn char_anim5_play(c: &mut Ctx) {
    c.a[9] = c.movk(5);
    if c.call(super::obj::char_anim, 0xFFAC_A490) {
        return;
    }
    c.a[0] = c.movk(2);
    super::play::anim_play(c);
}

/// JA fighter_neutral.
pub fn back_to_neutral(c: &mut Ctx) {
    fighter_neutral(c);
}

/// Every move ends here. In the air: fall to the ground (ROM, FFAF1130,
/// with A0-A3 its arguments). Else stop, end the combo, reset the process
/// stack, the morph timer; then collapse (+210h bit 6), stand (bit 0:
/// human) or think (the CPU).
pub fn fighter_neutral(c: &mut Ctx) {
    super::obj::fighter_grounded(c);
    if c.c() {
        c.a[0] = c.clr();
        c.a[1] = c.clr();
        c.a[2] = c.movi(0x6000);
        c.a[3] = c.movk(5);
        c.jump = Some(0xFFAF_1130);
        return;
    }
    if c.call(super::obj::fighter_stop, 0xFF9C_D4C0) {
        return;
    }
    if c.call(super::combo::combo_end, 0xFF9C_D4F0) {
        return;
    }
    proc_stack_reset(c);
    if c.call(morph_timeout, 0xFF9C_D550) {
        return;
    }
    c.a[4] = c.ld(c.a[13] + 0x210, 0);
    if c.btst(c.a[4], 6) {
        c.jump = Some(0xFFB5_FB00);
        return;
    }
    if c.btst(c.a[4], 0) {
        return human_stand(c);
    }
    c.jump = Some(0xFFB2_10E0);
}

/// attack_check; a hit: A11 = -1 (check no more).
pub fn attack_check_mark(c: &mut Ctx) {
    if c.call(super::hit::attack_check, 0xFF82_4720) {
        return;
    }
    if c.c() {
        c.a[11] = c.clr();
        c.a[11] = c.not(c.a[11]);
    }
}

/// A process-stack call: for up to A10 frames, check attack A11 (until
/// it hits; negative: no check) and wait for a new button press. C set
/// with one (and facing the opponent), A0 = it.
pub fn wait_new_press(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF82_6010);
}

pub fn wait_new_press_frame(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    if !c.cc(Cc::Mi) && c.call(attack_check_mark, 0xFF82_6050) {
        return;
    }
    super::input::press_last(c);
    c.a[1] = c.ld(c.a[13] + 0x270, 1);
    c.cmp(c.a[1], c.a[0]);
    if !c.z() {
        super::obj::facing_opponent(c);
    } else {
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            return wait_new_press(c);
        }
        c.setc(false);
    }
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFF82_6140;
    c.jump = Some(r);
}

/// Crouching LK: the sweep move (ROM, do_move_crouch_lk; a process-stack
/// call back to crouch_lk_done).
pub fn human_crouch_lk(c: &mut Ctx) {
    pstk_ret(c, 0xFF82_0E10);
    c.jump = Some(0xFF9D_7250);
}

/// Action 60Bh; recover 6 frames (10 against the CPU).
pub fn crouch_lk_done(c: &mut Ctx) {
    c.a[0] = c.movi(0x60B);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[14] = c.movk(6);
    super::obj::opp_is_human(c);
    if !c.c() {
        c.a[14] = c.movk(0xA);
    }
    c.a[0] = c.mov(c.a[14]);
    c.call(process_sleep, 0xFF82_0F60);
}

/// The rest of the animation, 2 frames a step.
pub fn crouch_lk_slept(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    pstk_ret(c, 0xFF82_0F70);
    anim_play_action0(c);
}

/// Crouch time += 8; down held: crouch on, else stand up.
pub fn crouch_lk_recovered(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x220, 0);
    c.a[0] = c.add(c.a[0], 8);
    c.st_(a13 + 0x220, 0, c.a[0]);
    stick_held(c);
    if c.btst(c.a[0], 1) {
        return crouch_hold(c);
    }
    crouch_release(c);
}

/// anim_play_action with action 0, then combo_end (process-stack call).
pub fn anim_play_action0(c: &mut Ctx) {
    c.a[1] = c.clr();
    anim_play_action_combo(c);
}

pub fn anim_play_action_combo(c: &mut Ctx) {
    pstk_ret(c, 0xFFAC_9DA0);
    super::play::anim_play_action(c);
}

pub fn anim_play_action_combo_end(c: &mut Ctx) {
    if c.call(super::combo::combo_end, 0xFFAC_9E40) {
        return;
    }
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFFAC_9E70;
    c.jump = Some(r);
}

/// Up: face the opponent, give the stick 3 frames to go diagonal (an
/// angled jump instead), then jump straight up.
pub fn human_jump_up(c: &mut Ctx) {
    if c.call(super::obj::face_opponent, 0xFF81_FDA0) {
        return;
    }
    super::obj::set_handler_p(c);
    pstk_ret(c, 0xFF81_FDC0);
    randper_stick_wait(c);
}

/// A process-stack call: up to 3 frames, up-right or up-left held: drop
/// the call, angled jump (ROM, FF8220C0 / FF822A10).
pub fn randper_stick_wait(c: &mut Ctx) {
    c.a[11] = c.movk(3);
    stick_wait(c);
}

fn stick_wait(c: &mut Ctx) {
    stick_held(c);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.and(c.a[0], 9);
    c.cmp(c.a[0], 9);
    let to = if c.z() {
        Some(0xFF82_20C0)
    } else {
        c.a[1] = c.and(c.a[1], 5);
        c.cmp(c.a[1], 5);
        if c.z() { Some(0xFF82_2A10) } else { None }
    };
    if let Some(to) = to {
        let a12 = c.a[12];
        c.a[0] = c.rl(a12);
        c.a[12] = a12.wrapping_add(0x20);
        c.jump = Some(to);
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF82_2E20);
}

pub fn randper_stick_slept(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return stick_wait(c);
    }
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFF82_2E60;
    c.jump = Some(r);
}

/// The jump handler, A10 = height above the floor, A11 = no air routine;
/// jump_up_begin (process-stack call; it lands through land_begin).
pub fn human_jump_up_go(c: &mut Ctx) {
    c.b[0] = c.movi(0xFF82_3780);
    super::obj::set_side_handler(c);
    super::obj::height_above_floor(c);
    c.a[10] = c.mov(c.a[0]);
    c.a[11] = c.clr();
    pstk_ret(c, 0xFF81_FED0);
    jump_up_begin(c);
}

/// Sound group 1, action 30Ah, animation 16h from its second frame,
/// yvel -A0000h, gravity 8000h, rate 4, air routine A11; fighter_jump
/// returns to land_begin (ROM).
pub fn jump_up_begin(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    if c.call(super::sound::sound_group_pick, 0xFFAC_C580) {
        return;
    }
    c.a[0] = c.movi(0x30A);
    c.st_(c.a[13] + 0x1F0, 0, c.a[0]);
    c.a[9] = c.movk(0x16);
    if c.call(super::obj::char_anim, 0xFFAC_C600) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0x20);
    c.a[6] = c.mov(c.a[11]);
    c.a[0] = c.clr();
    c.a[1] = c.movi(0xFFF6_0000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movk(4);
    pstk_ret(c, 0xFFAC_C6B0);
    super::jump::fighter_jump(c);
}

/// Landing (a process-stack call): action 304h, sound 18h, two frames of
/// animation 16h (3 frames each), the stand handler, the combo over.
/// Without process flag 0: ROM (FFB39160).
pub fn land_begin(c: &mut Ctx) {
    c.a[1] = c.movi(0x304);
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    c.a[0] = c.movi(0x18);
    if c.call(super::sound::sound_call, 0xFFAC_C7B0) {
        return;
    }
    land_after_sound(c);
}

pub fn land_after_sound(c: &mut Ctx) {
    c.a[9] = c.movi(0x16);
    if c.call(super::obj::char_anim, 0xFFAC_C800) {
        return;
    }
    super::obj::proc_flag0(c);
    if !c.c() {
        c.jump = Some(0xFFB3_9160);
        return;
    }
    if c.call(land_handler_q, 0xFFAC_C880) {
        return;
    }
    c.a[10] = c.mov(c.a[9]);
    c.a[9] = c.add(c.a[9], 0x20);
    if c.call(super::anim::anim_step, 0xFFAC_C8E0) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFAC_C930);
}

pub fn land_slept(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[10]);
    if c.call(super::anim::anim_step, 0xFFAC_C970) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFAC_C9C0);
}

pub fn land_done(c: &mut Ctx) {
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = 0xFFAC_C9F0;
    c.jump = Some(r);
}

pub fn land_handler_q(c: &mut Ctx) {
    super::obj::set_handler_q(c);
    super::combo::combo_end(c);
}

/// The CPU may escape a throw (chance per skill from FF825CF0, not in
/// FINISH HIM, not against action 610h): both returns dropped, the
/// opponent's process restarted at FF825960, 4 frames, neutral.
pub fn throw_escape_chance(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[0], 3);
    if c.z() {
        return;
    }
    c.a[0] = super::cpu::skill_ld(c);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFF82_5CF0);
    c.a[0] = c.ld(c.a[0], 0);
    if c.call(super::random::random_permille, 0xFF82_5B50) {
        return;
    }
    if !c.c() {
        return;
    }
    if c.call(super::obj::opp_action, 0xFF82_5B90) {
        return;
    }
    c.cmp(c.a[1], 0x610);
    if c.z() {
        return;
    }
    c.mmfm_sp(&[7]);
    c.mmfm_sp(&[7]);
    c.a[7] = c.movi(0xFF82_5960);
    if c.call(super::hit::opp_proc_restart, 0xFF82_5C60) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFF82_5CB0);
}

pub fn throw_escaped(c: &mut Ctx) {
    fighter_neutral(c);
}

pub fn human_uppercut(c: &mut Ctx) {
    if c.call(super::obj::set_handler_p, 0xFF82_0790) {
        return;
    }
    super::pstk_call(c, 0xFF82_0790, 0xFF9D_7230);
}

pub fn human_uppercut_done(c: &mut Ctx) {
    back_to_neutral(c);
}

/// Random-per-round fighter: a new character (any of 15h but the
/// current), HUD, its sound and palette, standing on the floor; then as a
/// round begins.
pub fn randper_morph(c: &mut Ctx) {
    c.a[5] = c.movi(0x0106_0A30);
    c.a[0] = c.ld(super::sym::P1_OBJ, 1);
    c.cmp(c.a[8], c.a[0]);
    if c.a[8] != c.a[0] {
        c.a[5] = c.movi(0x0106_15E0);
    }
    loop {
        c.a[0] = c.movk(0x15);
        if c.call(super::random::random, 0xFF81_F510) {
            return;
        }
        c.a[0] = c.dec(c.a[0], 1);
        c.a[1] = c.ld(c.a[8] + 0x1F0, 0);
        c.cmp(c.a[1], c.a[0]);
        if !c.z() {
            break;
        }
    }
    let (a, v) = (c.a[8] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    let (a, v) = (c.a[5], c.a[0]);
    c.st_(a, 0, v);
    if c.call(super::hud::hud_redraw, 0xFF81_F5C0) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[0] = c.add(c.a[0], 0x28);
    if c.call(super::sound::sound_call, 0xFF81_F630) {
        return;
    }
    if c.call(super::obj::flags_clr_20, 0xFF81_F660) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[0] = c.or(c.a[0], 0x20);
    let (a, v) = (c.a[13] + 0x210, c.a[0]);
    c.st_(a, 0, v);
    if c.call(super::combo::fighter_palette, 0xFF81_F700) {
        return;
    }
    c.a[9] = c.clr();
    if c.call(super::fighter::char_anim_at, 0xFF81_F740) {
        return;
    }
    if c.call(super::fighter::stand_on_floor, 0xFF81_F770) {
        return;
    }
    let v = c.rf(c.a[8] + 0xB0, 16);
    let a = c.a[13] + 0x200;
    c.wf(a, 16, v);
    human_round_begin(c);
}

/// Handler FF823640, +210h bit 0, then a frame's sleep before waiting for
/// the fight to start.
pub fn human_round_begin(c: &mut Ctx) {
    c.b[0] = c.movi(0xFF82_3640);
    if c.call(super::obj::set_side_handler, 0xFF81_F7F0) {
        return;
    }
    c.a[4] = c.ld(c.a[13] + 0x210, 0);
    c.a[4] = c.or(c.a[4], 1);
    let (a, v) = (c.a[13] + 0x210, c.a[4]);
    c.st_(a, 0, v);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF81_F8B0);
}

/// Stance until fight_live (process-stack call), then human_stand.
pub fn human_wait_fight(c: &mut Ctx) {
    super::pstk_call(c, 0xFF81_F8B0, 0xFF9B_09B0);
}

pub fn human_jump_up_kick(c: &mut Ctx) {
    if c.call(super::obj::set_handler_p, 0xFF82_5370) {
        return;
    }
    super::pstk_call(c, 0xFF82_5370, 0xFFAC_A970);
}

pub fn human_jump_up_kick_done(c: &mut Ctx) {
    back_to_neutral(c);
}

/// Round start for Smoke (0Eh): a misc process 1Fh; the human-Smoke
/// code held (proc_flag0): a process watching for it (human_smoke_hold).
pub fn smoke_round_start(c: &mut Ctx) {
    c.a[0] = c.movi(0x1F);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFF82_7340) {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x1F0, 0);
    c.cmp(c.a[0], 0xE);
    if !c.z() {
        return;
    }
    if super::call_ptr(c, 0xFF9B_15F0, 0xFF82_73C0) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[1] = c.movi(0x2A);
    c.a[7] = c.movi(0xFF82_7460);
    super::call_ptr(c, 0xFF96_9DD0, 0xFF82_7450);
}

/// The player's buttons (bits A9) must read exactly A10 for 20h frames
/// with the fight not live: then the fighter's process becomes
/// human_smoke_morph.
pub fn human_smoke_hold(c: &mut Ctx) {
    c.a[10] = c.movi(0x40074);
    c.a[9] = c.movi(0x70074);
    c.a[0] = c.ld(super::sym::P1_OBJ, 1);
    c.cmp(c.a[8], c.a[0]);
    if !c.z() {
        c.a[10] = c.movi(0x0040_7800);
        c.a[9] = c.movi(0x0070_7800);
    }
    c.a[11] = c.movi(0x20);
    smoke_hold_sleep(c);
}

fn smoke_hold_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFF82_75E0);
}

pub fn human_smoke_hold_b(c: &mut Ctx) {
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[0] = c.and(c.a[0], c.a[9]);
    c.cmp(c.a[10], c.a[0]);
    if !c.z() {
        return super::jump_ptr(c, 0xFF96_9950);
    }
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return smoke_hold_sleep(c);
    }
    c.a[0] = c.ld(0x0106_2150, 0);
    if !c.z() {
        return super::jump_ptr(c, 0xFF96_9950);
    }
    c.a[0] = c.ld(0x0106_0A10, 1);
    c.a[1] = c.ld(super::sym::P1_OBJ, 1);
    c.cmp(c.a[8], c.a[1]);
    if !c.z() {
        c.a[0] = c.ld(0x0106_15C0, 1);
    }
    c.a[7] = c.movi(0xFF82_7870);
    if super::call_ptr(c, 0xFF9B_6980, 0xFF82_77F0) {
        return;
    }
    super::jump_ptr(c, 0xFF96_9950);
}

pub fn human_kunglao_du(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_6890, 0xFF82_52D0) {
        return;
    }
    super::pstk_call(c, 0xFF82_52D0, 0xFFAC_A810);
}

pub fn human_kunglao_du_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF82_5A10);
}

/// Human crouching low punch; then still crouching (stick down) or up.
pub fn human_crouch_lp(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_6890, 0xFF82_06B0) {
        return;
    }
    super::pstk_call(c, 0xFF82_06B0, 0xFF9D_7290);
}

pub fn human_crouch_lp_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_30A0, 0xFF82_0740) {
        return;
    }
    c.btst(c.a[0], 1);
    if !c.z() {
        return super::jump_ptr(c, 0xFF82_0090);
    }
    super::jump_ptr(c, 0xFF82_02E0)
}
