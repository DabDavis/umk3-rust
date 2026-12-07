//! Projectiles: the shared flight driver (projectile_fly_with) and the
//! per-character projectiles that use it.

use crate::ctx::Ctx;
use crate::Func;

use super::anim::anim_tick;
use super::misc::obj_offscreen;
use super::process::process_sleep;
use super::spear::projectile_end;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFAB_4A30, projectile_fly_with),
    f!(0xFFAB_4AD0, proj_fly_frame),
    f!(0xFFAB_4B40, proj_fly_check),
    f!(0xFFAB_4DD0, proj_flip_keep),
    f!(0xFFAB_5290, obj_front_x),
    f!(0xFFAB_5340, obj_left_x_a3),
    f!(0xFFAA_8220, move_begin_action_flip),
    f!(0xFFAA_2340, jade_bbf_lp),
    f!(0xFFAA_2360, jade_bf_lk),
    f!(0xFFAA_2390, jade_bf_hp),
    f!(0xFFAA_23D0, jade_bf_lp),
    f!(0xFFAA_25C0, jade_bf_lp_slept),
    f!(0xFFAA_2640, jade_bf_lp_thrown),
    f!(0xFFAA_27F0, jade_bf_lp_wait),
    f!(0xFFAA_2870, jade_bf_lp_done),
    f!(0xFFAA_28A0, jade_bf_lp_proj),
    f!(0xFFAA_2A20, jade_proj_flown),
    f!(0xFFAA_2B20, jade_proj_out_frame),
    f!(0xFFAA_2CD0, jade_proj_back_frame),
    f!(0xFFAA_2D20, proj_cb_jade_bf_lp),
    f!(0xFFAA_2F00, jade_boomerang_trail),
    f!(0xFFAA_3000, jade_boomerang_ghost),
    f!(0xFFAA_31E0, jade_boomerang_ghost_done),
    f!(0xFFAA_6FF0, stryker_db_lp),
    f!(0xFFAA_7060, stryker_db_hp),
    f!(0xFFAA_7190, stryker_grenade_wound),
    f!(0xFFAA_7440, stryker_grenade_thrown),
    f!(0xFFAA_7490, stryker_grenade_done),
    f!(0xFFAA_74E0, stryker_db_hp_proj),
    f!(0xFFAA_76E0, stryker_grenade_hit),
    f!(0xFFAA_77E0, proj_dir_flip),
    f!(0xFFAA_3240, kitana_ff_hplp),
    f!(0xFFAA_3410, kitana_fan_thrown),
    f!(0xFFAA_35B0, kitana_fan_played),
    f!(0xFFAA_3640, kitana_fan_wait),
    f!(0xFFAA_36C0, kitana_fan_done),
    f!(0xFFAA_3810, kitana_air_fan_thrown),
    f!(0xFFAA_39B0, kitana_air_fan_done),
    f!(0xFFAB_8500, air_move_drop),
    f!(0xFFAB_8600, air_move_land),
    f!(0xFFAA_81E0, move_begin_air_flip),
    f!(0xFFAA_39E0, kitana_fan_proj),
    f!(0xFFAA_3B90, kitana_fan_flown),
    f!(0xFFAA_3E50, kitana_fan_lift_frame),
    f!(0xFFAA_40D0, kitana_fan_out_frame),
    f!(0xFFAB_5BD0, proc_id_side),
    f!(0xFFAA_1C40, reptile_ff_hplp),
    f!(0xFFAA_1D30, reptile_bb_hplp),
    f!(0xFFAA_1EB0, reptile_ball_thrown),
    f!(0xFFAA_1F70, reptile_ball_wait),
    f!(0xFFAA_1FF0, reptile_ball_done),
    f!(0xFFAA_2020, reptile_bb_hplp_proj),
    f!(0xFFAA_2180, reptile_ball_hit),
    f!(0xFFAA_22B0, reptile_ball_end),
    f!(0xFFAA_22D0, proj_cb_reptile_bb),
];

/// A projectile process's flight (process-stack call): A6 = per-frame
/// callback (kept in +230h), A11 = its attack. Each frame: animate, the
/// callback, gone off the screen -> projectile_end; a hit (or a reflect
/// by a Jax/Kahn-like opponent, action 402h or opponent char 18h, turns it
/// around) -> back to the caller.
pub fn projectile_fly_with(c: &mut Ctx) {
    let (a, v) = (c.a[13] + 0x230, c.a[6]);
    c.st_(a, 1, v);
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::throw::attack_desc_save, 0xFFAB_4A80) {
        return;
    }
    proj_fly_sleep(c);
}

fn proj_fly_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAB_4AD0);
}

pub fn proj_fly_frame(c: &mut Ctx) {
    if c.call(anim_tick, 0xFFAB_4B00) {
        return;
    }
    c.a[6] = c.ld(c.a[13] + 0x230, 1);
    if !c.z() && super::call_ptr(c, c.a[6], 0xFFAB_4B40) {
        return;
    }
    proj_fly_check(c);
}

pub fn proj_fly_check(c: &mut Ctx) {
    if c.call(obj_offscreen, 0xFFAB_4B60) {
        return;
    }
    if !c.c() {
        return projectile_end(c);
    }
    c.a[1] = c.ld(c.a[13] + 0x140, 1);
    c.a[1] = c.ld(c.a[1] + 0x1F0, 0);
    c.cmp(c.a[1], 0x18);
    let mut test = c.z();
    if !test {
        if c.call(super::obj::opp_action, 0xFFAB_4C10) {
            return;
        }
        c.cmp(c.a[1], 0x402);
        test = c.z();
    }
    if test {
        c.a[0] = c.mov(c.a[11]);
        if c.call(super::hit::attack_test, 0xFFAB_4C80) {
            return;
        }
        if c.c() {
            if c.call(proj_flip_keep, 0xFFAB_4D40) {
                return;
            }
            c.a[1] = c.ld(c.a[13] + 0x1D0, 0);
            c.a[0] = c.ld(c.a[8] + 0x40, 1);
            c.a[0] = c.abs(c.a[0]);
            if c.call(super::objfx::set_xvel_forward, 0xFFAB_4DC0) {
                return;
            }
            return proj_fly_sleep(c);
        }
    }
    c.a[0] = c.mov(c.a[11]);
    if c.call(super::throw::attack_desc_save, 0xFFAB_4CC0) {
        return;
    }
    if c.call(super::attack::projectile_hit, 0xFFAB_4CE0) {
        return;
    }
    if !c.c() {
        return proj_fly_sleep(c);
    }
    super::pstk_ret(c, 0xFFAB_4D10);
}

/// Reflected: the projectile now belongs to the opponent's side (opp
/// obj/proc from the old opponent's process), flipped in place.
pub fn proj_flip_keep(c: &mut Ctx) {
    c.a[6] = c.ld(c.a[13] + 0x170, 1);
    let v = c.rf(c.a[6] + 0x140, 32);
    let a = c.a[13] + 0x140;
    c.wf(a, 32, v);
    let v = c.rf(c.a[6] + 0x170, 32);
    let a = c.a[13] + 0x170;
    c.wf(a, 32, v);
    if c.call(obj_front_x, 0xFFAB_4E70) {
        return;
    }
    let v = c.a[3];
    c.push(v);
    if c.call(super::obj::obj_flip_x, 0xFFAB_4EB0) {
        return;
    }
    if c.call(obj_front_x, 0xFFAB_4ED0) {
        return;
    }
    c.mmfm_sp(&[4]);
    c.a[3] = c.sub(c.a[3], c.a[4]);
    c.a[3] = c.abs(c.a[3]);
    c.a[3] = c.neg(c.a[3]);
    let v = c.a[3];
    c.push(v);
    if c.call(super::hit::obj_right_x, 0xFFAB_4F60) {
        return;
    }
    if c.call(super::hit::obj_left_x, 0xFFAB_4F90) {
        return;
    }
    c.a[2] = c.sub(c.a[2], c.a[3]);
    c.a[2] = c.abs(c.a[2]);
    c.mmfm_sp(&[3]);
    c.a[3] = c.add(c.a[3], c.a[2]);
    c.a[0] = c.mov(c.a[3]);
    c.a[1] = c.clr();
    c.call(super::obj::obj_nudge, 0xFFAB_5030);
}

/// A3 = the x of A8's front (right edge, or left if flipped).
pub fn obj_front_x(c: &mut Ctx) {
    c.a[14] = c.movi(0xFF9B_D670);
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    if !c.btst(c.a[4], 4) {
        return super::hit::obj_right_x(c);
    }
    c.a[14] = c.movi(0xFFAB_5340);
    obj_left_x_a3(c);
}

pub fn obj_left_x_a3(c: &mut Ctx) {
    if c.call(super::hit::obj_left_x, 0xFFAB_5370) {
        return;
    }
    c.a[3] = c.mov(c.a[2]);
}

/// move_begin_action, flipped if A10.
pub fn move_begin_action_flip(c: &mut Ctx) {
    if c.call(super::misc::move_begin_action, 0xFFAA_8250) {
        return;
    }
    c.a[10] = c.mov(c.a[10]);
    if !c.z() {
        c.call(super::obj::obj_flip_x, 0xFFAA_82E0);
    }
}

/// Jade's boomerangs: +310h = its curve (0 straight, 1 comes back, else
/// added to yvel each frame).
pub fn jade_bbf_lp(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    jade_boomerang(c);
}
pub fn jade_bf_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x5000);
    jade_boomerang(c);
}
pub fn jade_bf_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFFF_4000);
    jade_boomerang(c);
}
pub fn jade_bf_lp(c: &mut Ctx) {
    c.a[0] = c.clr();
    jade_boomerang(c);
}

fn jade_boomerang(c: &mut Ctx) {
    let (a, v) = (c.a[13] + 0x310, c.a[0]);
    c.st_(a, 1, v);
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x20);
    if c.call(move_begin_action_flip, 0xFFAA_2450) {
        return;
    }
    for (k, r) in [(0, 0xFFAA_2490), (3, 0xFFAA_24D0), (4, 0xFFAA_2510)] {
        c.a[0] = if k == 0 { c.clr() } else { c.movk(k) };
        if c.call(super::sound::char_sound, r) {
            return;
        }
    }
    c.a[9] = c.movk(2);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_2540) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_2570) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(process_sleep, 0xFFAA_25C0);
}

pub fn jade_bf_lp_slept(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_25D0, 0xFF9B_B540);
}

pub fn jade_bf_lp_thrown(c: &mut Ctx) {
    let v = c.a[8];
    c.push(v);
    c.a[8] = c.ld(c.a[13] + 0x190, 1);
    c.a[0] = c.movi(0x90000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_26C0) {
        return;
    }
    c.mmfm_sp(&[8]);
    c.a[7] = c.movi(0xFFAA_28A0);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_2730) {
        return;
    }
    let v = c.rf(c.a[13] + 0x310, 32);
    let a = c.a[0] + 0x310;
    c.wf(a, 32, v);
    c.a[0] = c.movi(0x604);
    let (a, v) = (c.a[13] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    c.a[0] = c.movi(0x20);
    c.call(process_sleep, 0xFFAA_27F0);
}

pub fn jade_bf_lp_wait(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_2800, 0xFF9B_B540);
}

pub fn jade_bf_lp_done(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_2890);
}

/// The boomerang: flies forward at 9 (callback proj_cb_jade_bf_lp, attack
/// 14h); after a hit (B2 = 0) it keeps going behind the opponent, after a
/// block it bounces back up and away; off the screen it ends.
pub fn jade_bf_lp_proj(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    let (a, v) = (c.a[13] + 0x250, c.a[0]);
    c.st_(a, 0, v);
    c.a[9] = c.movk(4);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_2900) {
        return;
    }
    c.a[1] = c.movk(2);
    c.a[0] = c.movi(0x90000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_2960) {
        return;
    }
    c.a[11] = c.movi(0x14);
    c.a[6] = c.movi(0xFFAA_2D20);
    super::pstk_call(c, 0xFFAA_29B0, 0xFFAB_4A30);
}

pub fn jade_proj_flown(c: &mut Ctx) {
    c.b[2] = c.mov(c.b[2]);
    if c.z() {
        if c.call(super::spear::set_action_500, 0xFFAA_2A60) {
            return;
        }
        c.a[0] = c.movi(0x50);
        let (a, v) = (c.a[8] + 0xD0, c.a[0]);
        c.st_(a, 0, v);
        return jade_proj_out_tick(c);
    }
    c.a[0] = c.movk(2);
    if c.call(super::anim::anim_set_rate, 0xFFAA_2BB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFD_0000);
    let (a, v) = (c.a[8] + 0x60, c.a[1]);
    c.st_(a, 1, v);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    let (a, v) = (c.a[8] + 0x40, c.a[0]);
    c.st_(a, 1, v);
    jade_proj_back_tick(c);
}

fn jade_proj_out_tick(c: &mut Ctx) {
    if c.call(anim_tick, 0xFFAA_2AD0) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_2B20);
}

pub fn jade_proj_out_frame(c: &mut Ctx) {
    if c.call(obj_offscreen, 0xFFAA_2B50) {
        return;
    }
    if c.c() {
        return jade_proj_out_tick(c);
    }
    projectile_end(c);
}

fn jade_proj_back_tick(c: &mut Ctx) {
    if c.call(anim_tick, 0xFFAA_2C80) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_2CD0);
}

pub fn jade_proj_back_frame(c: &mut Ctx) {
    if c.call(obj_offscreen, 0xFFAA_2D00) {
        return;
    }
    if c.c() {
        return jade_proj_back_tick(c);
    }
    projectile_end(c);
}

/// Per frame: the ghost trail; then by +310h: 0 nothing, 1 turn back
/// once still on screen... (off screen: nothing), else yvel += it.
pub fn proj_cb_jade_bf_lp(c: &mut Ctx) {
    if c.call(jade_boomerang_trail, 0xFFAA_2D40) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x310, 1);
    if c.z() {
        return;
    }
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.a[1] = c.ld(c.a[8] + 0x60, 1);
        c.a[1] = c.add(c.a[1], c.a[0]);
        let (a, v) = (c.a[8] + 0x60, c.a[1]);
        c.st_(a, 1, v);
        return;
    }
    if c.call(obj_offscreen, 0xFFAA_2E50) {
        return;
    }
    if c.c() {
        return;
    }
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    let (a, v) = (c.a[8] + 0x40, c.a[0]);
    c.st_(a, 1, v);
    c.a[0] = c.movi(0xFFAA_2F00);
    let (a, v) = (c.a[13] + 0x230, c.a[0]);
    c.st_(a, 1, v);
}

/// Every second frame a ghost image process (11Eh).
pub fn jade_boomerang_trail(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x250, 0);
    c.a[0] = c.dec(c.a[0], 1);
    if c.z() {
        c.a[1] = c.movi(0x11E);
        c.a[7] = c.movi(0xFFAA_3000);
        if c.call(super::process::process_create, 0xFFAA_2FC0) {
            return;
        }
        c.a[0] = c.movk(2);
    }
    let (a, v) = (c.a[13] + 0x250, c.a[0]);
    c.st_(a, 0, v);
}

/// A copy of the boomerang's frame that plays animation 3 and goes.
pub fn jade_boomerang_ghost(c: &mut Ctx) {
    c.a[10] = c.mov(c.a[8]);
    c.a[0] = c.movk(0x10);
    let (a, v) = (c.a[8] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    c.a[9] = c.movk(4);
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_3070) {
        return;
    }
    if c.call(super::obj::anim_skip_segment, 0xFFAA_30A0) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    c.a[9] = c.a[9].wrapping_add(0x20);
    if c.call(super::create::obj_create, 0xFFAA_30E0) {
        return;
    }
    c.a[1] = c.mov(c.a[10]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objfx::obj_align_to, 0xFFAA_3130) {
        return;
    }
    if c.call(super::objlist::obj_insert_a8, 0xFFAA_3160) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_3170, 0xFF9B_BDE0);
}

pub fn jade_boomerang_ghost_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFAA_3220) {
        return;
    }
    super::jump_ptr(c, 0xFFAB_60D0);
}

/// Stryker's grenades: A11 = 1 high (D B HP, action 18h), 0 low (D B LP,
/// action 19h).
pub fn stryker_db_lp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x19);
    if c.call(move_begin_action_flip, 0xFFAA_7040) {
        return;
    }
    c.a[11] = c.clr();
    stryker_grenade(c);
}

pub fn stryker_db_hp(c: &mut Ctx) {
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x18);
    if c.call(move_begin_action_flip, 0xFFAA_70B0) {
        return;
    }
    c.a[11] = c.movk(1);
    stryker_grenade(c);
}

fn stryker_grenade(c: &mut Ctx) {
    c.a[9] = c.clr();
    if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_70F0) {
        return;
    }
    c.a[0] = c.movi(0x3_0003);
    super::pstk_call(c, 0xFFAA_7120, 0xFF9B_B840);
}

pub fn stryker_grenade_wound(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::sound_group_pick, 0xFFAA_71D0) {
        return;
    }
    c.a[0] = c.movk(1);
    if c.call(super::misc::char_sound_stub, 0xFFAA_7200) {
        return;
    }
    let v = c.a[9];
    c.push(v);
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim_alt_skip, 0xFFAA_7250) {
        return;
    }
    if c.call(super::spear::attached_obj_create, 0xFFAA_7270) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.a[1] = c.movi(0x20);
    c.a[5] = c.mov(c.a[10]);
    if c.call(super::spear::obj_nudge_a5, 0xFFAA_72F0) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objlist::obj_insert, 0xFFAA_7330) {
        return;
    }
    c.mmfm_sp(&[9]);
    c.a[7] = c.movi(0xFFAA_74E0);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_73A0) {
        return;
    }
    if c.call(super::fighter::action_604, 0xFFAA_73C0) {
        return;
    }
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_73D0, 0xFF9B_B540);
}

pub fn stryker_grenade_thrown(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    c.call(process_sleep, 0xFFAA_7490);
}

pub fn stryker_grenade_done(c: &mut Ctx) {
    c.a[9] = c.clr();
    c.a[0] = c.movk(3);
    super::play::char_anim_alt_pstk(c);
}

/// The grenade: lobbed (yvel -3, or -6 when high) at 8 forward,
/// gravity in proj_cb_stryker_db_hp, attack 10h; a hit explodes it.
pub fn stryker_db_hp_proj(c: &mut Ctx) {
    c.a[9] = c.clr();
    if c.call(super::obj::char_anim_alt_skip, 0xFFAA_7520) {
        return;
    }
    c.a[0] = c.movi(0xFFFD_0000);
    c.a[11] = c.mov(c.a[11]);
    if !c.z() {
        c.a[0] = c.movi(0xFFFA_0000);
    }
    let (a, v) = (c.a[8] + 0x60, c.a[0]);
    c.st_(a, 1, v);
    c.a[0] = c.movi(0x80000);
    c.a[1] = c.movk(4);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_7620) {
        return;
    }
    c.a[11] = c.movi(0x10);
    c.a[6] = c.movi(0xFFAA_7770);
    super::pstk_call(c, 0xFFAA_7670, 0xFFAB_4A30);
}

pub fn stryker_grenade_hit(c: &mut Ctx) {
    c.a[11] = c.movi(0);
    if c.call(proj_dir_flip, 0xFFAA_7720) {
        return;
    }
    c.a[0] = c.clr();
    if c.call(super::misc::char_sound_stub, 0xFFAA_7750) {
        return;
    }
    projectile_end(c);
}

/// An explosion (misc proc 10h) at A8's x/y, A11's x negated when A8 is
/// flipped.
pub fn proj_dir_flip(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[8] + 0xF0, 0);
    if c.btst(c.a[4], 4) {
        c.a[0] = c.mov(c.a[11]);
        c.a[0] = c.sext(c.a[0], 0);
        c.a[0] = c.neg(c.a[0]);
        c.a[0] = c.zext(c.a[0], 0);
        c.a[11] = c.movx(c.a[0], c.a[11]);
    }
    c.a[10] = c.ld(c.a[8] + 0x90, 0);
    c.a[0] = c.ld(c.a[8] + 0xB0, 0);
    c.a[0] = c.sll(c.a[0], 16);
    c.a[10] = c.or(c.a[10], c.a[0]);
    c.a[0] = c.movi(0x10);
    super::combo::spawn_misc_proc(c);
}

/// Kitana's fan throw (F F HP+LP): on the ground action 1Eh, in the air
/// 1Fh (then the drop and landing).
pub fn kitana_ff_hplp(c: &mut Ctx) {
    c.a[0] = c.clr();
    if c.call(super::sound::char_sound, 0xFFAA_3280) {
        return;
    }
    c.a[0] = c.movi(0x0106_2C30);
    if c.call(super::obj::stamp_frame, 0xFFAA_32E0) {
        return;
    }
    if c.call(super::obj::fighter_grounded, 0xFFAA_3310) {
        return;
    }
    if c.c() {
        c.a[10] = c.clr();
        if c.call(move_begin_air_flip, 0xFFAA_3720) {
            return;
        }
        c.a[1] = c.movi(0x1F);
        let (a, v) = (c.a[13] + 0x1F0, c.a[1]);
        c.st_(a, 0, v);
        c.a[9] = c.clr();
        if c.call(super::misc::char_anim_alt_stub2, 0xFFAA_3790) {
            return;
        }
        c.a[0] = c.movk(2);
        return super::pstk_call(c, 0xFFAA_37A0, 0xFF9B_B540);
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x1E);
    if c.call(move_begin_action_flip, 0xFFAA_3370) {
        return;
    }
    c.a[9] = c.movi(0x3_0024);
    super::pstk_call(c, 0xFFAA_33A0, 0xFF9B_B100);
}

fn kitana_fan_spawn(c: &mut Ctx, r: [u32; 3]) -> bool {
    c.a[0] = c.ld(c.a[13] + 0x190, 1);
    if c.call(super::animcmd::obj_copy_pos, r[0]) {
        return true;
    }
    c.a[5] = c.mov(c.a[0]);
    c.a[0] = c.movi(0);
    c.a[1] = c.movi(0x18);
    if c.call(super::spear::obj_nudge_a5, r[1]) {
        return true;
    }
    c.a[7] = c.movi(0xFFAA_39E0);
    if c.call(super::fighter::spawn_side_proc, r[2]) {
        return true;
    }
    c.a[0] = c.movk(3);
    false
}

pub fn kitana_fan_thrown(c: &mut Ctx) {
    if kitana_fan_spawn(c, [0xFFAA_3460, 0xFFAA_34E0, 0xFFAA_3530]) {
        return;
    }
    super::pstk_call(c, 0xFFAA_3540, 0xFF9B_B540);
}

pub fn kitana_fan_played(c: &mut Ctx) {
    c.a[0] = c.movi(0x604);
    let (a, v) = (c.a[13] + 0x1F0, c.a[0]);
    c.st_(a, 0, v);
    c.a[0] = c.movi(0x20);
    c.call(process_sleep, 0xFFAA_3640);
}

pub fn kitana_fan_wait(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_3650, 0xFF9B_B540);
}

pub fn kitana_fan_done(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_36E0);
}

pub fn kitana_air_fan_thrown(c: &mut Ctx) {
    if kitana_fan_spawn(c, [0xFFAA_3860, 0xFFAA_38E0, 0xFFAA_3930]) {
        return;
    }
    super::pstk_call(c, 0xFFAA_3940, 0xFF9B_B540);
}

pub fn kitana_air_fan_done(c: &mut Ctx) {
    air_move_drop(c);
}

/// After an air special: drop (fighter_jump0) and land.
pub fn air_move_drop(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x18000);
    c.a[2] = c.movi(0x8000);
    c.a[3] = c.movi(0xFFF);
    super::pstk_call(c, 0xFFAB_8590, 0xFF9B_41E0);
}

pub fn air_move_land(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFAC_C720);
}

/// move_begin_air, flipped if A10.
pub fn move_begin_air_flip(c: &mut Ctx) {
    if c.call(super::misc::move_begin_air, 0xFFAA_8210) {
        return;
    }
    c.a[10] = c.mov(c.a[10]);
    if !c.z() {
        c.call(super::obj::obj_flip_x, 0xFFAA_82E0);
    }
}

/// The fan: flies at 8 (attack 13h). A hit lifts the opponent (follows
/// it, 30h in front, while it is in react_kunglao_bf_lp's loop... the
/// lift), then it flies up and back off the screen; blocked: straight
/// up and back.
pub fn kitana_fan_proj(c: &mut Ctx) {
    c.a[0] = c.movi(0x0706_0806);
    if c.call(proc_id_side, 0xFFAA_3A30) {
        return;
    }
    c.a[9] = c.movi(0x24);
    c.a[14] = c.movk(4);
    if c.call(super::throw::char_anim_segment, 0xFFAA_3A90) {
        return;
    }
    c.a[1] = c.movk(1);
    c.a[0] = c.movi(0x80000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_3AF0) {
        return;
    }
    c.a[11] = c.movi(0x13);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFAA_3B20, 0xFFAB_4A30);
}

pub fn kitana_fan_flown(c: &mut Ctx) {
    if c.call(super::spear::set_action_500, 0xFFAA_3BB0) {
        return;
    }
    c.a[0] = c.movi(0x50);
    let (a, v) = (c.a[8] + 0xC0, c.a[0]);
    c.st_(a, 1, v);
    c.b[2] = c.mov(c.b[2]);
    if !c.z() {
        return kitana_fan_away(c);
    }
    c.a[0] = c.movk(1);
    if c.call(super::misc::char_sound_stub, 0xFFAA_3C40) {
        return;
    }
    if c.call(super::obj::obj_stop, 0xFFAA_3C70) {
        return;
    }
    kitana_fan_lift(c);
}

fn kitana_fan_lift(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[8] + 0xB0, 0);
    let v = c.a[1];
    c.push(v);
    if c.call(super::obj::move_to_opponent, 0xFFAA_3CD0) {
        return;
    }
    if c.call(super::obj::obj_flip_x, 0xFFAA_3D00) {
        return;
    }
    c.mmfm_sp(&[1]);
    let (a, v) = (c.a[8] + 0xB0, c.a[1]);
    c.st_(a, 0, v);
    c.a[0] = c.movi(0xFFD0);
    c.a[1] = c.clr();
    if c.call(super::obj::obj_nudge, 0xFFAA_3DA0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3DD0) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFFAA_3E00) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_3E50);
}

pub fn kitana_fan_lift_frame(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[0], 0xFFAE_E220);
    if c.z() {
        return kitana_fan_lift(c);
    }
    c.a[1] = c.movk(5);
    c.a[0] = c.movi(0xB0000);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_3F40) {
        return;
    }
    kitana_fan_away(c);
}

fn kitana_fan_away(c: &mut Ctx) {
    c.a[0] = c.movk(3);
    if c.call(super::misc::char_sound_stub, 0xFFAA_3F70) {
        return;
    }
    c.a[0] = c.movk(1);
    if c.call(super::anim::anim_set_rate, 0xFFAA_3FB0) {
        return;
    }
    c.a[1] = c.movi(0xFFFB_0000);
    let (a, v) = (c.a[8] + 0x60, c.a[1]);
    c.st_(a, 1, v);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.neg(c.a[0]);
    let (a, v) = (c.a[8] + 0x40, c.a[0]);
    c.st_(a, 1, v);
    kitana_fan_out_tick(c);
}

fn kitana_fan_out_tick(c: &mut Ctx) {
    if c.call(anim_tick, 0xFFAA_4080) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFFAA_40D0);
}

pub fn kitana_fan_out_frame(c: &mut Ctx) {
    if c.call(obj_offscreen, 0xFFAA_40F0) {
        return;
    }
    if c.c() {
        return kitana_fan_out_tick(c);
    }
    projectile_end(c);
}

/// The process id (+20h) = A0 with this side's word.
pub fn proc_id_side(c: &mut Ctx) {
    if c.call(super::misc::side_word, 0xFFAB_5C00) {
        return;
    }
    let (a, v) = (c.a[13] + 0x20, c.a[0]);
    c.st_(a, 0, v);
}

/// Reptile's forceballs: F F HP+LP fast (7, action 22h), B B HP+LP slow
/// (3, action 21h); the speed goes to the ball's A10.
pub fn reptile_ff_hplp(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2D90);
    if c.call(super::obj::stamp_frame, 0xFFAA_1CA0) {
        return;
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x22);
    if c.call(move_begin_action_flip, 0xFFAA_1CF0) {
        return;
    }
    c.a[11] = c.movi(0x70000);
    reptile_ball(c);
}

pub fn reptile_bb_hplp(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2D70);
    if c.call(super::obj::stamp_frame, 0xFFAA_1D90) {
        return;
    }
    c.a[10] = c.clr();
    c.a[1] = c.movi(0x21);
    if c.call(move_begin_action_flip, 0xFFAA_1DE0) {
        return;
    }
    c.a[11] = c.movi(0x30000);
    reptile_ball(c);
}

fn reptile_ball(c: &mut Ctx) {
    c.a[9] = c.movi(0x3_0005);
    super::pstk_call(c, 0xFFAA_1E40, 0xFF9B_B1A0);
}

pub fn reptile_ball_thrown(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAA_2020);
    if c.call(super::fighter::spawn_side_proc, 0xFFAA_1F00) {
        return;
    }
    let (a, v) = (c.a[0] + 0x80, c.a[11]);
    c.st_(a, 1, v);
    c.a[0] = c.movi(8);
    c.call(process_sleep, 0xFFAA_1F70);
}

pub fn reptile_ball_wait(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFAA_1F80, 0xFF9B_B540);
}

pub fn reptile_ball_done(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAA_2010);
}

/// The ball: attack 11h, a sound every 3 frames; on a hit or block it
/// stops and plays its burst.
pub fn reptile_bb_hplp_proj(c: &mut Ctx) {
    c.a[9] = c.movk(5);
    c.a[14] = c.movk(3);
    if c.call(super::throw::char_anim_alt_segment, 0xFFAA_2070) {
        return;
    }
    c.a[1] = c.movk(3);
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::objfx::set_xvel_forward, 0xFFAA_20B0) {
        return;
    }
    c.a[11] = c.movi(0x11);
    c.a[10] = c.movk(3);
    c.a[6] = c.movi(0xFFAA_22D0);
    super::pstk_call(c, 0xFFAA_2110, 0xFFAB_4A30);
}

pub fn reptile_ball_hit(c: &mut Ctx) {
    if c.call(super::obj::obj_stop, 0xFFAA_21B0) {
        return;
    }
    c.a[0] = c.movk(5);
    if c.call(super::misc::char_sound_stub, 0xFFAA_21E0) {
        return;
    }
    c.a[9] = c.movk(5);
    c.a[14] = c.movk(4);
    if c.call(super::throw::char_anim_alt_segment, 0xFFAA_2230) {
        return;
    }
    c.a[0] = c.movk(3);
    super::pstk_call(c, 0xFFAA_2240, 0xFF9B_B540);
}

pub fn reptile_ball_end(c: &mut Ctx) {
    projectile_end(c);
}

pub fn proj_cb_reptile_bb(c: &mut Ctx) {
    c.a[10] = c.dec(c.a[10], 1);
    if !c.z() {
        return;
    }
    c.a[10] = c.movk(3);
    c.a[0] = c.movk(0x12);
    c.call(super::misc::char_sound_stub, 0xFFAA_2330);
}
