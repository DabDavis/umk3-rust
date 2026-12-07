//! Scorpion's spear: the rope's length and position, the pull, the
//! victim reeled in; and the attached-object helpers it shares.

use super::obj::{obj_nudge, x_distance};
use super::process::process_sleep;
use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFAA_0820, spear_attach),
    f!(0xFFAA_0D00, spear_nudge_pair),
    f!(0xFFAA_0E10, spear_nudge_pair_ret),
    f!(0xFFAA_0620, spear_rope_len),
    f!(0xFFAA_0720, spear_rope_x),
    f!(0xFFAA_0A20, spear_rope_obj),
    f!(0xFFAA_0FE0, spear_pull_in),
    f!(0xFFAA_10C0, spear_pull_in_tick),
    f!(0xFFAA_1290, spear_pull_in_held),
    f!(0xFFAB_45F0, attached_obj_create),
    f!(0xFF9B_CB30, obj_nudge_a5),
    f!(0xFFA9_FCF0, spear_pull),
    f!(0xFFAA_00F0, spear_pull_up),
    f!(0xFFAA_0170, spear_pull_down),
    f!(0xFFAA_0260, spear_pull_hand_over),
    f!(0xFFAA_0310, spear_pull_reel),
    f!(0xFFAA_0410, spear_pull_tick),
    f!(0xFFA9_EDA0, spear_proc),
    f!(0xFFA9_F460, spear_fly_tick),
    f!(0xFFA9_F970, spear_blink_1),
    f!(0xFFA9_F9F0, spear_blink_2),
    f!(0xFFA9_FA70, spear_blink_3),
    f!(0xFFA9_FAF0, spear_blink_4),
    f!(0xFFA9_FB70, spear_blink_5),
    f!(0xFFA9_FBF0, spear_blink_end),
    f!(0xFFA9_FC50, spear_step),
    f!(0xFFA9_FCC0, spear_step_ret),
    f!(0xFFAB_56C0, set_action_500),
    f!(0xFFAB_51E0, projectile_end),
    f!(0xFF92_A700, ascr_nudge_a5_48),
    f!(0xFFA9_E830, scorpion_bb_lp),
    f!(0xFFA9_E860, spear_throw),
    f!(0xFFA9_EA80, spear_throw_played),
    f!(0xFFA9_EC60, spear_throw_slept),
    f!(0xFFA9_ECF0, spear_throw_done),
];

/// The spear head (A10) on the opponent: aligned and flipped to it (its
/// y kept), nudged back by the opponent character's word (FFAA0E40).
pub fn spear_attach(c: &mut Ctx) {
    c.push(c.a[8]);
    let a10 = c.a[10];
    c.a[7] = c.ld(a10.wrapping_add(0xB0), 0);
    c.a[1] = c.ld(c.a[13].wrapping_add(0x140), 1);
    c.a[0] = c.mov(a10);
    if c.call(super::objfx::obj_align_to, 0xFFAA_08B0) {
        return;
    }
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::objfx::obj_flip_x_parts, 0xFFAA_08F0) {
        return;
    }
    c.st_(c.a[10].wrapping_add(0xB0), 0, c.a[7]);
    c.a[8] = c.pop();
    c.a[0] = c.movi(0xFFAA_0E40);
    if c.call(super::attack::opp_char_word, 0xFFAA_0990) {
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    c.a[1] = c.clr();
    c.a[5] = c.mov(c.a[10]);
    c.call(obj_nudge_a5, 0xFFAA_09F0);
}

/// Process-stack call: nudge A10 and A11 by A1 (y), wait 2.
pub fn spear_nudge_pair(c: &mut Ctx) {
    c.push(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.clr();
    if c.call(obj_nudge, 0xFFAA_0D60) {
        return;
    }
    c.a[8] = c.mov(c.a[11]);
    if c.call(obj_nudge, 0xFFAA_0DA0) {
        return;
    }
    c.a[8] = c.pop();
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFAA_0E10);
}

pub fn spear_nudge_pair_ret(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_0E30);
}

/// The rope (A10) as long as the fighters are apart less its own
/// offset (+120h).
pub fn spear_rope_len(c: &mut Ctx) {
    c.push(c.a[8]);
    if c.call(x_distance, 0xFFAA_0660) {
        return;
    }
    let a10 = c.a[10];
    c.a[0] = c.ld(a10.wrapping_add(0x120), 0);
    c.a[8] = c.mov(a10);
    c.a[3] = c.sub(c.a[3], c.a[0]);
    c.a[3] = c.abs(c.a[3]);
    c.a[4] = c.mov(c.a[3]);
    c.a[3] = c.clr();
    if c.call(spear_rope_x, 0xFFAA_06F0) {
        return;
    }
    c.a[8] = c.pop();
}

/// A8's x moved by A4 - A3 (the other way when flipped); its width
/// (+E0h) = A4.
pub fn spear_rope_x(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[5] = c.ld(a8.wrapping_add(0x90), 0);
    c.a[7] = c.ld(a8.wrapping_add(0xF0), 0);
    if c.btst(c.a[7], 4) {
        c.a[5] = c.add(c.a[5], c.a[3]);
        c.a[5] = c.sub(c.a[5], c.a[4]);
    } else {
        c.a[5] = c.sub(c.a[5], c.a[3]);
        c.a[5] = c.add(c.a[5], c.a[4]);
    }
    c.st_(a8.wrapping_add(0x90), 0, c.a[5]);
    c.st_(a8.wrapping_add(0xE0), 0, c.a[4]);
}

/// The rope object: character 12h's sound 2 (A8 posing as it), then
/// an object from image (A11) aligned to A8, in front,
/// nudged FF30h, 12h.
pub fn spear_rope_obj(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[0] = c.ld(a8.wrapping_add(0x1F0), 0);
    c.push(c.a[0]);
    c.a[0] = c.movk(0x12);
    c.st_(a8.wrapping_add(0x1F0), 0, c.a[0]);
    c.a[0] = c.movk(2);
    if c.call(super::sound::char_sound, 0xFFAA_0AC0) {
        return;
    }
    c.a[0] = c.pop();
    c.st_(c.a[8].wrapping_add(0x1F0), 0, c.a[0]);
    c.push(c.a[8]);
    c.a[5] = c.ld(c.a[11], 1);
    if c.call(super::create::obj_create, 0xFFAA_0B50) || c.call(super::objlist::obj_insert_a8, 0xFFAA_0B80) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[8] = c.pop();
    let a = c.a[10].wrapping_add(0xF0);
    c.a[4] = c.ld(a, 0);
    c.a[4] = c.or(c.a[4], 0x40);
    c.st_(a, 0, c.a[4]);
    c.a[1] = c.mov(c.a[8]);
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objfx::obj_align_to, 0xFFAA_0C70) {
        return;
    }
    c.a[0] = c.movi(0xFFFF_FF30);
    c.a[1] = c.movi(0x12);
    c.a[5] = c.mov(c.a[10]);
    c.call(obj_nudge_a5, 0xFFAA_0CF0);
}

/// The speared opponent flies in (x speed 80000h) until within 40h,
/// then stands dazed (animation 25h) up to 40h ticks or until grounded;
/// then FF9CD3D0.
pub fn spear_pull_in(c: &mut Ctx) {
    c.a[0] = c.movi(0x8_0000);
    if c.call(super::obj::set_xvel_toward, 0xFFAA_1040) || c.call(super::obj::flags_set_4, 0xFFAA_1070) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_10C0);
}

pub fn spear_pull_in_tick(c: &mut Ctx) {
    if c.call(x_distance, 0xFFAA_10F0) {
        return;
    }
    c.cmp(c.a[3], 0x40);
    if c.cc(Cc::Hi) {
        c.a[0] = c.movi(1);
        c.call(process_sleep, 0xFFAA_10C0);
        return;
    }
    c.a[0] = c.movi(0x623);
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[0]);
    if c.call(super::obj::fighter_stop, 0xFFAA_1190) {
        return;
    }
    c.a[9] = c.movi(0x25);
    if c.call(super::fighter::char_anim_at, 0xFFAA_11E0) {
        return;
    }
    c.a[0] = c.movk(8);
    if c.call(super::anim::anim_set_rate, 0xFFAA_1220) {
        return;
    }
    c.a[11] = c.movi(0x40);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_1290);
}

pub fn spear_pull_in_held(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_12C0) || c.call(super::obj::opp_grounded, 0xFFAA_12F0) {
        return;
    }
    if !c.c() {
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            c.a[0] = c.movi(1);
            c.call(process_sleep, 0xFFAA_1290);
            return;
        }
    }
    super::jump_ptr(c, 0xFF9C_D3D0);
}

/// A10 = a new object for process A13 (its +190h), with A8's character,
/// z 51h, side from the character's long (FFAB4840; low word on side 1),
/// at A8's position; gravity A0.
pub fn attached_obj_create(c: &mut Ctx) {
    c.push(c.a[8]);
    if c.call(super::create::proc_obj_create, 0xFFAB_4630) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.st_(c.a[8].wrapping_add(0x20), 1, c.a[0]);
    c.a[8] = c.pop();
    let (a8, a10) = (c.a[8], c.a[10]);
    c.mvm(a8.wrapping_add(0x1F0), a10.wrapping_add(0x1F0), 0);
    c.st_(c.a[13].wrapping_add(0x190), 1, a10);
    c.a[0] = c.movi(0x51);
    c.st_(a10.wrapping_add(0xC0), 1, c.a[0]);
    c.a[0] = c.movi(0xFFAB_4840);
    if c.call(super::obj::char_long, 0xFFAB_4770) {
        return;
    }
    c.a[1] = c.ld(c.a[8].wrapping_add(0x1C0), 0);
    c.cmp(c.a[1], 1);
    if !c.z() {
        c.a[0] = c.srl(c.a[0], 0x10);
    }
    c.st_(c.a[10].wrapping_add(0x1C0), 0, c.a[0]);
    c.a[0] = c.mov(c.a[10]);
    c.call(super::animcmd::obj_copy_pos, 0xFFAB_4830);
}

/// obj_nudge on A5.
pub fn obj_nudge_a5(c: &mut Ctx) {
    c.push(c.a[8]);
    c.a[8] = c.mov(c.a[5]);
    if c.call(obj_nudge, 0xFF9B_CB70) {
        return;
    }
    c.a[8] = c.pop();
}

/// The spear hit: action 11Ah, the head shows segment 3 of animation 9
/// (alternate table), the opponent stopped on the ground (action 623h)
/// with the head on it; shake both 6 times; then the opponent's process
/// goes to spear_pull_in and the rope follows it in until it stops;
/// head gone, stamp 1062C90, FF9CD3D0.
pub fn spear_pull(c: &mut Ctx) {
    c.a[1] = c.movi(0x11A);
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[1]);
    c.push(c.a[8]);
    c.a[9] = c.movk(9);
    c.a[14] = c.movk(3);
    if c.call(super::throw::char_anim_alt_segment, 0xFFA9_FD90) {
        return;
    }
    c.a[1] = c.ld(c.a[9].wrapping_add(0x40), 1);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::image::obj_set_image_keep, 0xFFA9_FDF0) {
        return;
    }
    c.a[8] = c.pop();
    c.a[0] = c.movi(0x1E);
    if super::call_ptr(c, 0xFF9B_C430, 0xFFA9_FE60) {
        return;
    }
    c.a[11] = c.ld(c.a[13].wrapping_add(0x140), 1);
    c.push(c.a[10]);
    if c.call(super::obj::opp_stop, 0xFFA9_FEC0) || super::call_ptr(c, 0xFF9B_90D0, 0xFFA9_FEF0) {
        return;
    }
    c.a[10] = c.pop();
    c.a[0] = c.movi(0x4E);
    c.st_(c.a[11].wrapping_add(0xC0), 1, c.a[0]);
    c.a[0] = c.movi(0x4F);
    c.st_(c.a[10].wrapping_add(0xC0), 1, c.a[0]);
    if super::call_ptr(c, 0xFFAB_5440, 0xFFA9_FFB0) {
        return;
    }
    c.a[0] = c.ld(c.a[13].wrapping_add(0x170), 1);
    c.a[1] = c.movi(0x623);
    c.st_(c.a[0].wrapping_add(0x1F0), 0, c.a[1]);
    if c.call(spear_attach, 0xFFAA_0030) || c.call(spear_rope_len, 0xFFAA_0050) {
        return;
    }
    c.a[9] = c.movk(6);
    pull_shake(c);
}

fn pull_shake(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFFF_FFFE);
    super::pstk_call(c, 0xFFAA_0080, 0xFFAA_0D00);
}

pub fn spear_pull_up(c: &mut Ctx) {
    c.a[1] = c.movk(2);
    super::pstk_call(c, 0xFFAA_0100, 0xFFAA_0D00);
}

pub fn spear_pull_down(c: &mut Ctx) {
    c.a[9] = c.a[9].wrapping_sub(1);
    if c.a[9] != 0 {
        return pull_shake(c);
    }
    c.a[9] = c.movk(9);
    if super::call_ptr(c, 0xFFAB_6040, 0xFFAA_01B0)
        || c.call(super::obj::anim_skip_segment, 0xFFAA_01E0)
        || c.call(super::anim::anim_step, 0xFFAA_0210)
    {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFFAA_0260);
}

pub fn spear_pull_hand_over(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAA_0FE0);
    if c.call(super::hit::opp_process_set_entry, 0xFFAA_02C0) {
        return;
    }
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFAA_0310);
}

pub fn spear_pull_reel(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    if c.call(super::random::random, 0xFFAA_0350) {
        return;
    }
    c.a[0] = c.dec(c.a[0], 1);
    if super::call_ptr(c, 0xFFAB_6070, 0xFFAA_0380) {
        return;
    }
    c.a[0] = c.movk(3);
    if c.call(super::anim::anim_set_rate, 0xFFAA_03C0) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_0410);
}

pub fn spear_pull_tick(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFAA_0440)
        || c.call(spear_attach, 0xFFAA_0460)
        || c.call(spear_rope_len, 0xFFAA_0480)
    {
        return;
    }
    let (a8, a10) = (c.a[8], c.a[10]);
    c.a[4] = c.ld(a10.wrapping_add(0xF0), 0);
    if !c.btst(c.a[4], 4) {
        c.mvm(a8.wrapping_add(0x90), a10.wrapping_add(0x90), 0);
    }
    c.a[0] = c.ld(c.a[11].wrapping_add(0x40), 1);
    if !c.z() {
        c.a[0] = c.movi(1);
        c.call(process_sleep, 0xFFAA_0410);
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::obj::obj_delete, 0xFFAA_0560) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[13].wrapping_add(0x190), 1, c.a[0]);
    c.a[0] = c.movi(0x0106_2C90);
    if c.call(super::obj::stamp_frame, 0xFFAA_05F0) {
        return;
    }
    super::jump_ptr(c, 0xFF9C_D3D0);
}

/// The thrown spear: A11 = Scorpion's object, A8 = the rope; the head
/// (A10, attached object, animation 9 segment 4) at Scorpion, the rope
/// nudged A0, A1; then it flies.
pub fn spear_proc(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.clr();
    let (a8, a11) = (c.a[8], c.a[11]);
    c.mvm(a11.wrapping_add(0x1F0), a8.wrapping_add(0x1F0), 0);
    c.mmtm_sp(&[0, 1]);
    c.push(c.a[8]);
    c.a[8] = c.mov(c.a[11]);
    c.a[9] = c.movk(9);
    c.a[14] = c.movk(4);
    if c.call(super::throw::char_anim_alt_segment, 0xFFA9_EE80) || c.call(attached_obj_create, 0xFFA9_EEA0) {
        return;
    }
    c.a[8] = c.pop();
    c.a[0] = c.movi(0xFFAA_0A00);
    c.st_(c.a[10].wrapping_add(0x1A0), 1, c.a[0]);
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objlist::obj_insert, 0xFFA9_EF50) {
        return;
    }
    let (a8, a10, a11) = (c.a[8], c.a[10], c.a[11]);
    c.mvm(a11.wrapping_add(0x1F0), a10.wrapping_add(0x1F0), 0);
    c.mvm(a8.wrapping_add(0x40), a10.wrapping_add(0x40), 1);
    c.push(a8);
    c.a[8] = c.mov(a11);
    c.a[0] = c.mov(a10);
    if c.call(super::animcmd::obj_copy_pos, 0xFFA9_F010) {
        return;
    }
    c.a[8] = c.pop();
    c.a[10] = c.xor(c.a[10], c.a[8]);
    c.a[8] = c.xor(c.a[8], c.a[10]);
    c.a[10] = c.xor(c.a[10], c.a[8]);
    c.a[5] = c.mov(c.a[10]);
    c.mmfm_sp(&[0, 1]);
    if c.call(obj_nudge_a5, 0xFFA9_F0C0) {
        return;
    }
    spear_fly(c);
}

/// A frame of flight: the rope (A10) stretched from Scorpion to the
/// head (DFh, or FFh for character 12h, less the distance); a hit on
/// the opponent (not in action 402h) ends it.
fn spear_fly(c: &mut Ctx) {
    let (a8, a10, a11) = (c.a[8], c.a[10], c.a[11]);
    c.a[0] = c.ld(a11.wrapping_add(0x90), 0);
    c.a[1] = c.ld(a8.wrapping_add(0x90), 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[0] = c.abs(c.a[0]);
    c.a[3] = c.movi(0xDF);
    c.a[4] = c.ld(a11.wrapping_add(0x1F0), 0);
    c.cmp(c.a[4], 0x12);
    if !c.z() {
        c.a[3] = c.movi(0xFF);
    }
    c.a[3] = c.sub(c.a[3], c.a[0]);
    c.a[3] = c.abs(c.a[3]);
    c.a[4] = c.ld(a10.wrapping_add(0xF0), 0);
    let flipped = c.btst(c.a[4], 4);
    c.a[2] = c.ld(a10.wrapping_add(0xE0), 0);
    c.st_(a10.wrapping_add(0xE0), 0, c.a[3]);
    c.a[3] = c.sub(c.a[3], c.a[2]);
    c.a[0] = c.ld(a10.wrapping_add(0x90), 0);
    c.a[0] = if flipped { c.sub(c.a[0], c.a[3]) } else { c.add(c.a[0], c.a[3]) };
    c.st_(a10.wrapping_add(0x90), 0, c.a[0]);
    if c.call(super::obj::opp_action, 0xFFA9_F390) {
        return;
    }
    c.cmp(c.a[1], 0x402);
    if !c.z() {
        c.a[0] = c.movi(0x14);
        if c.call(super::attack::projectile_hit, 0xFFA9_F400) {
            return;
        }
        if c.c() {
            return spear_hit(c);
        }
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFA9_F460);
}

pub fn spear_fly_tick(c: &mut Ctx) {
    c.push(c.a[8]);
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::misc::obj_offscreen, 0xFFA9_F4A0) {
        return;
    }
    c.a[8] = c.pop();
    if c.c() {
        return spear_fly(c);
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::obj::obj_delete, 0xFFA9_F510) {
        return;
    }
    projectile_end(c);
}

/// Hit: action 500h, the rope and its process gone, the head stopped.
/// Spear thrown from FFA9EC60 with B2 = 0: Scorpion's process pulls
/// (spear_pull, head in +80h and +190h); else the opponent reacts
/// (FFADA030) and the head blinks (oflags, 3 ticks each) and goes.
fn spear_hit(c: &mut Ctx) {
    if c.call(set_action_500, 0xFFA9_F550) {
        return;
    }
    c.a[0] = c.ld(c.a[8].wrapping_add(0x20), 1);
    if c.call(super::process::process_kill, 0xFFA9_F5A0) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFA9_F5E0) {
        return;
    }
    c.a[8] = c.mov(c.a[10]);
    if c.call(super::obj::obj_stop, 0xFFA9_F620) {
        return;
    }
    c.a[0] = c.ld(c.a[13].wrapping_add(0x2B0), 1);
    c.a[1] = c.ld(c.a[0].wrapping_add(0xE0), 1);
    c.cmp(c.a[1], 0xFFA9_EC60);
    if c.z() {
        c.b[2] = c.mov(c.b[2]);
        if c.z() {
            c.a[7] = c.movi(0xFFA9_FCF0);
            if c.call(super::process::process_set_entry, 0xFFA9_F720) {
                return;
            }
            let a0 = c.a[0];
            c.st_(a0.wrapping_add(0x80), 1, c.a[8]);
            c.st_(a0.wrapping_add(0x190), 1, c.a[8]);
            return super::process::process_die(c);
        }
    } else {
        c.push(c.a[10]);
        c.a[7] = c.movi(0xFFAD_A030);
        if super::call_ptr(c, 0xFF9B_8B20, 0xFFA9_F800) {
            return;
        }
        c.a[10] = c.pop();
    }
    c.a[0] = c.movi(0xD0D);
    c.st_(c.a[10].wrapping_add(0x150), 0, c.a[0]);
    c.a[9] = c.ld(c.a[10].wrapping_add(0xF0), 0);
    c.a[11] = c.mov(c.a[9]);
    c.a[11] = c.and(c.a[11], 0xFFF0);
    c.a[11] = c.or(c.a[11], 0x8008);
    c.a[0] = c.mov(c.a[11]);
    super::pstk_call(c, 0xFFA9_F900, 0xFFA9_FC50);
}

fn blink(c: &mut Ctx, r: usize, at: u32) {
    c.a[0] = c.mov(c.a[r]);
    super::pstk_call(c, at, 0xFFA9_FC50);
}

pub fn spear_blink_1(c: &mut Ctx) {
    blink(c, 9, 0xFFA9_F980);
}
pub fn spear_blink_2(c: &mut Ctx) {
    blink(c, 11, 0xFFA9_FA00);
}
pub fn spear_blink_3(c: &mut Ctx) {
    blink(c, 9, 0xFFA9_FA80);
}
pub fn spear_blink_4(c: &mut Ctx) {
    blink(c, 11, 0xFFA9_FB00);
}
pub fn spear_blink_5(c: &mut Ctx) {
    blink(c, 9, 0xFFA9_FB80);
}

pub fn spear_blink_end(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::obj::obj_delete, 0xFFA9_FC30) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_60D0);
}

/// Process-stack call: A10's oflags = A0, wait 3.
pub fn spear_step(c: &mut Ctx) {
    c.st_(c.a[10].wrapping_add(0xF0), 0, c.a[0]);
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFA9_FCC0);
}

pub fn spear_step_ret(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA9_FCE0);
}

pub fn set_action_500(c: &mut Ctx) {
    c.a[0] = c.movi(0x500);
    c.st_(c.a[13].wrapping_add(0x1F0), 0, c.a[0]);
}

/// A projectile's end: its partner process (+20h) killed, the object
/// gone, then FFAB60D0.
pub fn projectile_end(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8].wrapping_add(0x20), 1);
    if c.call(super::process::process_kill, 0xFFAB_5200) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFAB_5270) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_60D0);
}

/// Animation command: the attached object (190h) nudged 48h, 20h.
pub fn ascr_nudge_a5_48(c: &mut Ctx) {
    c.a[0] = c.movi(0x48);
    c.a[1] = c.movi(0x20);
    let a13 = c.a[13];
    c.a[5] = c.ld(a13 + 0x190, 1);
    super::jump_ptr(c, 0xFF9B_CB30);
}

/// Process-stack call: Scorpion's spear (spear_proc).
pub fn scorpion_bb_lp(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFA9_EDA0);
    spear_throw(c);
}

/// The throw animation (action 1Dh; the opponent's 503h/507h actions
/// keep the short form), the rope, the spear process A7 (its owner A8
/// and process) flying 10 px/tick; action 604h for 30h ticks, then the
/// recovery.
pub fn spear_throw(c: &mut Ctx) {
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a12, a7) = (c.a[12], c.a[7]);
    c.wl(a12, a7);
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x1D);
    if super::call_ptr(c, 0xFFAA_8220, 0xFFA9_E8C0) {
        return;
    }
    c.a[9] = c.movk(9);
    c.a[14] = c.movk(3);
    if super::call_ptr(c, 0xFF9B_A060, 0xFFA9_E910) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    c.a[9] = c.movi(0x1_0009);
    if c.call(super::obj::opp_action, 0xFFA9_E980) {
        return;
    }
    c.cmp(c.a[1], 0x503);
    if !c.z() {
        c.cmp(c.a[1], 0x507);
        if !c.z() {
            c.a[9] = c.movi(0x2_0009);
        }
    }
    super::pstk_call(c, 0xFFA9_EA10, 0xFF9B_B1A0);
}

pub fn spear_throw_played(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAA_0A20, 0xFFA9_EAA0) {
        return;
    }
    let a12 = c.a[12];
    c.a[7] = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    if super::call_ptr(c, 0xFFAB_5540, 0xFFA9_EAE0) {
        return;
    }
    let a0 = c.a[0];
    c.st_(a0 + 0x60, 1, c.a[8]);
    c.st_(a0 + 0x2B0, 1, c.a[13]);
    let a8 = c.a[8];
    c.push(a8);
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.movi(0xA_0000);
    c.a[1] = c.movi(0xFFF);
    if super::call_ptr(c, 0xFFAB_5390, 0xFFA9_EBB0) {
        return;
    }
    c.a[8] = c.pop();
    c.a[0] = c.movi(0x604);
    let a13 = c.a[13];
    c.st_(a13 + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x30);
    c.call(process_sleep, 0xFFA9_EC60);
}

pub fn spear_throw_slept(c: &mut Ctx) {
    c.a[9] = c.movk(9);
    c.a[0] = c.movk(2);
    super::pstk_call(c, 0xFFA9_EC80, 0xFF9B_B630);
}

pub fn spear_throw_done(c: &mut Ctx) {
    c.a[1] = c.clr();
    let a13 = c.a[13];
    c.st_(a13 + 0x1F0, 0, c.a[1]);
    super::pstk_ret(c, 0xFFA9_ED40);
}
