//! Small helpers called from many places, and the special-move input
//! scanner.

use super::image::obj_set_image_keep;
use super::input::edge_distances;
use super::moves::match_input_seq;
use super::obj::opp_action;
use super::palette::palette_release;
use super::process::{process_die, process_sleep};
use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF95_3E00, obj_image_keep_pos),
    f!(0xFFB2_8F30, nearest_edge),
    f!(0xFFB3_A0F0, opp_action_stub),
    f!(0xFF9B_A150, anim_last_frame),
    f!(0xFF9B_71E0, obj_kill_class),
    f!(0xFF9B_7330, obj_kill_class_loop),
    f!(0xFFAE_EC70, hit_count_inc),
    f!(0xFFAE_F350, hit_history),
    f!(0xFFB5_4020, shake_proc),
    f!(0xFFB5_40E0, shake_slept),
    f!(0xFFB5_4100, die_jmp),
    f!(0xFFB4_7F10, health_fill_step),
    f!(0xFF9C_CEA0, special_scan_next),
    f!(0xFF9C_CEC0, special_move_scan),
    f!(0xFF9C_CFB0, special_scan_checked),
    f!(0xFFA8_7020, tower_proj_x_add),
    f!(0xFFB9_8300, cmos_page_40),
    f!(0xFFB2_9AC0, back_to_edge),
    f!(0xFFB2_9000, room_behind),
    f!(0xFFB3_A030, edge_distances_stub),
    f!(0xFF9D_92A0, move_begin),
    f!(0xFF9D_9300, move_begin_face),
    f!(0xFFB4_EC70, puff_obj),
    f!(0xFFB4_6AE0, puff_random),
    f!(0xFFAB_5860, obj_offscreen),
    f!(0xFFAF_0EF0, anim_step_sleep),
    f!(0xFFAF_0F60, anim_step_slept),
    f!(0xFF9B_82C0, zero_longs_list),
    f!(0xFF9B_8260, zero_words_list),
    f!(0xFF82_2610, air_cb_jump_angled),
    f!(0xFF82_2690, air_cb_called),
    f!(0xFF82_27E0, angled_jump_sound),
    f!(0xFF9B_8320, side_word),
    f!(0xFF9B_C5F0, anim_step_both),
    f!(0xFF9B_A0C0, anim_skip_segments),
    f!(0xFF9B_3ED0, char_jump_nz),
    f!(0xFF9B_6C10, process_replace),
    f!(0xFFB3_9E20, hit_repeats_one),
    f!(0xFFB2_94C0, opp_hit_react),
    f!(0xFF9A_98C0, dark_flash),
    f!(0xFFB9_7B20, credits_get),
    f!(0xFFB2_8BC0, cpu_reset),
    f!(0xFF81_2C80, finish_him_wait),
    f!(0xFF81_2CD0, finish_him_slept),
    f!(0xFF9B_9050, call_as_opponent),
    f!(0xFF9B_90C0, call_as_opponent_back),
    f!(0xFF9B_9530, pop_a8_a13),
    f!(0xFFB3_9690, lk_press_age_opp),
    f!(0xFFB3_9430, cpu_opp_kano_charge),
    f!(0xFF9F_7B10, close_hp_buttons),
    f!(0xFF9F_7EB0, close_hp_cond_back),
    f!(0xFFAE_E630, react_common),
    f!(0xFFAE_E9F0, react_hist_shift),
    f!(0xFFB4_6600, jade_df_lk_puff),
    f!(0xFFB4_66D0, jade_puff_done),
    f!(0xFFB2_1FF0, cpu_hold_range_test),
    f!(0xFFB2_6F00, cpu_chance),
    f!(0xFFB2_71D0, chance_jump_inline),
    f!(0xFFB2_5720, cpu_maybe_pause),
    f!(0xFFB2_25F0, cpu_vs_air),
    f!(0xFF81_2330, count_if_1),
    f!(0xFF9B_1B00, back_to_wall),
    f!(0xFFAE_9F70, corner_pushback),
    f!(0xFFAF_0610, block_pushback),
    f!(0xFFB3_9CD0, hit_repeats),
    f!(0xFFB5_4E90, danger_step),
    f!(0xFFB5_4F30, danger_slept),
    f!(0xFF9A_F220, hit_count_clear),
    f!(0xFFB5_8340, thud_sound),
    f!(0xFFB5_84A0, swing_sound_big),
    f!(0xFF9B_6B70, obj_kill_id),
    f!(0xFF9B_6D80, process_find_id),
    f!(0xFF9B_6570, process_kill_transient),
    f!(0xFF9A_E220, switch_inline),
    f!(0xFFAE_B280, react_knock_proc_2),
    f!(0xFFB5_4A60, danger_proc),
    f!(0xFFB5_4D80, danger_stepped_1),
    f!(0xFFB5_4E10, danger_stepped_2),
    f!(0xFFAC_9F10, move_begin_jmp),
    f!(0xFFAA_8260, move_begin_flip),
    f!(0xFFB3_A0C0, proc_stack_reset_jmp),
    f!(0xFF9D_8350, finisher_input_go),
    f!(0xFF9D_84C0, finisher_input_air),
    f!(0xFF9D_8550, finisher_input_flags),
    f!(0xFF9D_85D0, finisher_input_health),
    f!(0xFF9A_E2B0, lookup_inline),
    f!(0xFFAB_6040, char_anim_alt_stub2),
    f!(0xFFAB_6070, char_sound_stub),
    f!(0xFFB3_A150, char_word_stub),
    f!(0xFFB9_7B00, credits_get_checked),
    f!(0xFFB9_9060, credits_set),
    f!(0xFFB9_2930, coin_meter_find),
    f!(0xFFB9_7000, cmos_stat_inc_a0),
    f!(0xFFB8_2090, process_create_same),
    f!(0xFF9D_9280, move_begin_action),
    f!(0xFF9D_9240, move_begin_air),
    f!(0xFFA6_13A0, char_anim_alt_jmp),
    f!(0xFFA6_1370, char_anim_jmp),
    f!(0xFF9A_F580, cmos_count_every),
    f!(0xFF9B_90D0, opp_set_on_ground),
    f!(0xFFB9_7780, credits_room),
    f!(0xFFB9_6F80, coin_stat_inc),
    f!(0xFFB9_5600, select_mode_spawn),
    f!(0xFF9B_57D0, morph_back),
    f!(0xFF9B_5C50, morph_back_2),
    f!(0xFF9B_5CC0, morph_back_3),
    f!(0xFF9B_5D30, morph_back_done),
    f!(0xFF9B_5EB0, morph_back_slept),
    f!(0xFF9B_5EE0, morph_back_step),
    f!(0xFF9B_5F80, morph_back_step_slept),
    f!(0xFFB4_5FA0, puff_spawner),
    f!(0xFFB4_60D0, puff_spawner_slept),
    f!(0xFFB4_61A0, puff_spawner_piece),
    f!(0xFFB4_6870, body_explode_puff),
    f!(0xFFB4_69D0, puff_play),
    f!(0xFFB4_6A80, puff_done),
    f!(0xFFB4_EA70, missile_puff),
    f!(0xFFB4_EB30, missile_puff_insert),
    f!(0xFFB4_EC10, missile_puff_done),
    f!(0xFFAF_05D0, block_pushback_3),
    f!(0xFF8A_70C0, ascr_count_1),
    f!(0xFF8A_72D0, ascr_rate_6b),
    f!(0xFF8A_7280, ascr_palette_rate3),
    f!(0xFF8F_70E0, ascr_palette_temp),
    f!(0xFFA2_7BC0, sound_stop_proc),
    f!(0xFFA2_7C10, sound_stop_proc_slept),
    f!(0xFFA2_7C60, sound_stop_die),
    f!(0xFFA2_7C90, finisher_end),
    f!(0xFFB2_8FA0, room_ahead),
    f!(0xFFAC_1550, babality_run),
    f!(0xFFAC_15E0, babality_run_b),
    f!(0xFFAC_1690, babality_run_c),
    f!(0xFFAC_16A0, babality_begin),
    f!(0xFFAC_1780, babality_begin_b),
    f!(0xFFAC_1840, babality_victim),
    f!(0xFFAC_1940, babality_victim_b),
    f!(0xFFAC_1BC0, babality_victim_c),
    f!(0xFF9B_9740, approx_dist),
    f!(0xFF9B_6510, screen_reset),
];

use super::anim::anim_step;
use super::input::a2_flags_set_8;
use super::obj::delete_attached_obj;
use super::combo::combo_end;
use super::obj::frames_since_press;
use super::call_ptr;
use super::cmos::{cmos_page_0, cmos_peek_byte};
use super::obj::{anim_skip_segment, char_long};
use super::process::{process_create, process_kill_id};
use super::cmos::cmos_page;
use super::combo::fighter_palette;
use super::create::obj_create;
use super::hit::{obj_left_x, obj_right_x};
use super::input::draw_in_front;
use super::obj::{face_opponent, fighter_stop, flags_set_4, obj_nudge, proc_flag0, set_handler_p, set_on_ground};
use super::objfx::{obj_align_to, pop12};
use super::objlist::obj_insert_a8;
use super::random::{random_range, random_signed};
use super::sound::sound_call;
use crate::ctx::{Cc, ST_N};

const SCROLL_X_PX: u32 = 0x0105_DAE0;


const OBJ_FREE: u32 = 0x0106_08C0;
const OBJ_LISTS: [u32; 3] = [0x0105_DC10, 0x0105_DC30, 0x0105_DC50];
const P1_OBJ: u32 = 0x0106_09D0;
const HIT_HISTORY_P1: u32 = 0x0106_2330;
const HIT_HISTORY_P2: u32 = 0x0106_2390;
const SHAKE_Y: u32 = 0x0105_D8A0;
const MOVE_KIND_TABLE: u32 = 0xFF9E_FE10;

/// obj_set_image_keep, A8's position kept.
pub fn obj_image_keep_pos(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[6] = c.ld(a8 + 0x90, 0);
    c.a[7] = c.ld(a8 + 0xB0, 0);
    if c.call(obj_set_image_keep, 0xFF95_3E70) {
        return;
    }
    let (a6, a7) = (c.a[6], c.a[7]);
    c.st_(a8 + 0x90, 0, a6);
    c.st_(a8 + 0xB0, 0, a7);
}

/// A5 = the smaller of edge_distances' A5 / A6 (unsigned).
pub fn nearest_edge(c: &mut Ctx) {
    if c.call(edge_distances, 0xFFB2_8F60) {
        return;
    }
    c.cmp(c.a[6], c.a[5]);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[5] = c.mov(c.a[6]);
    }
}

pub fn opp_action_stub(c: &mut Ctx) {
    opp_action(c);
}

/// A9 to the last frame of its script (the long before the 0 end).
pub fn anim_last_frame(c: &mut Ctx) {
    loop {
        c.a[0] = c.ld(c.a[9], 1);
        c.a[9] = c.a[9].wrapping_add(0x20);
        if c.z() {
            break;
        }
    }
    c.a[9] = c.sub(c.a[9], 0x40);
}

/// Free every object whose class (1C0h) masked by A1 is A0 & A1.
pub fn obj_kill_class(c: &mut Ctx) {
    c.mmtm_sp(&[0, 2, 3, 4, 5]);
    c.a[0] = c.and(c.a[0], c.a[1]);
    let rets = [0xFF9B_7260, 0xFF9B_72B0, 0xFF9B_7300];
    for i in 0..3 {
        c.a[2] = c.movi(OBJ_LISTS[i]);
        if c.call(obj_kill_class_loop, rets[i]) {
            return;
        }
    }
    c.mmfm_sp(&[0, 2, 3, 4, 5]);
}

/// The list after A2: matching objects unlinked, palettes released, put
/// on the free list.
pub fn obj_kill_class_loop(c: &mut Ctx) {
    loop {
        c.a[3] = c.mov(c.a[2]);
        c.a[2] = c.ld(c.a[2], 1);
        if c.z() {
            return;
        }
        let a2 = c.a[2];
        c.a[4] = c.ld(a2 + 0x1C0, 0);
        c.a[4] = c.and(c.a[4], c.a[1]);
        c.cmp(c.a[4], c.a[0]);
        if !c.z() {
            continue;
        }
        let a0 = c.a[0];
        c.push(a0);
        c.a[0] = c.ld(a2 + 0x140, 0);
        if c.call(palette_release, 0xFF9B_7410) {
            return;
        }
        c.mmfm_sp(&[0]);
        let a3 = c.a[3];
        c.mvm(a2, a3, 1);
        c.a[5] = c.ld(OBJ_FREE, 1);
        c.st_(a2, 1, c.a[5]);
        c.st_(OBJ_FREE, 1, a2);
        c.a[2] = c.mov(a3);
    }
}

/// hit_count (A13+390h, a byte) + 1.
pub fn hit_count_inc(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ldb(a13 + 0x390);
    c.a[0] = c.inc(c.a[0], 1);
    c.stb(a13 + 0x390, c.a[0]);
}

/// A0 = A8's hit history (p1's or p2's).
pub fn hit_history(c: &mut Ctx) {
    let a1 = c.a[1];
    c.push(a1);
    c.a[0] = c.movi(HIT_HISTORY_P1);
    c.a[1] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[1]);
    if !c.z() {
        c.a[0] = c.movi(HIT_HISTORY_P2);
    }
    c.mmfm_sp(&[1]);
}

/// A process: the screen shaken A10 times, by A11 alternately up and
/// down every 3 frames.
pub fn shake_proc(c: &mut Ctx) {
    c.a[6] = c.ld(SHAKE_Y, 0);
    c.a[6] = c.sub(c.a[6], c.a[11]);
    c.st_(SHAKE_Y, 0, c.a[6]);
    c.a[0] = c.movi(3);
    c.call(process_sleep, 0xFFB5_40E0);
}

pub fn shake_slept(c: &mut Ctx) {
    c.a[11] = c.neg(c.a[11]);
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return shake_proc(c);
    }
    process_die(c);
}

pub fn die_jmp(c: &mut Ctx) {
    process_die(c);
}

/// The health bars filling: each player's health A8, capped at A10 / A11.
pub fn health_fill_step(c: &mut Ctx) {
    c.a[6] = c.mov(c.a[8]);
    c.cmp(c.a[6], c.a[10]);
    if !c.c() {
        c.a[6] = c.mov(c.a[10]);
    }
    let a6 = c.a[6];
    c.st_(0x0105_EC90, 0, a6);
    c.st_(0x0106_0A60, 0, a6);
    c.a[7] = c.mov(c.a[8]);
    c.cmp(c.a[7], c.a[11]);
    if !c.c() {
        c.a[7] = c.mov(c.a[11]);
    }
    let a7 = c.a[7];
    c.st_(0x0105_EBD0, 0, a7);
    c.st_(0x0106_1610, 0, a7);
}

pub fn special_scan_next(c: &mut Ctx) {
    c.a[14] = c.add(c.a[14], 0x160);
    special_move_scan(c);
}

/// A14 = the char's special move list (160h an entry, ended by 0): the
/// first whose input sequence (+90h) matched and whose check (+50h, if
/// any) passes goes to its kind's handler (move_kind_table), A7 = its
/// routine. None: the process dies.
pub fn special_move_scan(c: &mut Ctx) {
    loop {
        let a14 = c.a[14];
        c.a[0] = c.ld(a14, 1);
        if c.z() {
            return process_die(c);
        }
        c.a[1] = c.ld(a14 + 0x20, 1);
        c.a[11] = c.mov(a14);
        c.a[11] = c.add(c.a[11], 0x90);
        if c.call(match_input_seq, 0xFF9C_CF50) {
            return;
        }
        if c.c() {
            c.a[7] = c.ld(a14 + 0x50, 1);
            if c.z() {
                return special_go(c);
            }
            c.push(a14);
            c.push(0xFF9C_CFB0);
            c.jump = Some(c.a[7]);
            return;
        }
        c.a[14] = c.add(c.a[14], 0x160);
    }
}

/// Back from a move's check: C = go.
pub fn special_scan_checked(c: &mut Ctx) {
    c.mmfm_sp(&[14]);
    if c.c() {
        special_go(c);
    } else {
        special_scan_next(c);
    }
}

fn special_go(c: &mut Ctx) {
    let a14 = c.a[14];
    c.a[7] = c.ld(a14 + 0x70, 1);
    c.a[0] = c.ld(a14 + 0x40, 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], MOVE_KIND_TABLE);
    c.a[0] = c.ld(c.a[0], 1);
    c.jump = Some(c.a[0]);
}

/// A2 += 120h00h / A9's low word.
pub fn tower_proj_x_add(c: &mut Ctx) {
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.zext(c.a[3], 0);
    c.a[1] = c.movi(0x120);
    c.a[1] = c.sll(c.a[1], 8);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
    c.a[2] = c.add(c.a[2], c.a[1]);
}

/// CMOS page 40h (A1 kept).
pub fn cmos_page_40(c: &mut Ctx) {
    c.mmtm_sp(&[1]);
    c.a[1] = c.movi(0x40);
    if c.call(cmos_page, 0xFFB9_8370) {
        return;
    }
    c.mmfm_sp(&[1]);
}

/// C: at most 90h of room behind A8.
pub fn back_to_edge(c: &mut Ctx) {
    if c.call(room_behind, 0xFFB2_9AE0) {
        return;
    }
    c.cmp(c.a[5], 0x90);
    let far = c.cc(Cc::Hi);
    c.setc(!far);
}

/// A5 = the distance to the wall behind A8.
pub fn room_behind(c: &mut Ctx) {
    if c.call(edge_distances, 0xFFB2_9020) {
        return;
    }
    let a8 = c.a[8];
    c.a[4] = c.ld(a8 + 0xF0, 0);
    if c.btst(c.a[4], 4) {
        c.a[5] = c.mov(c.a[6]);
    }
}

pub fn edge_distances_stub(c: &mut Ctx) {
    edge_distances(c);
}

/// A special move starts: stopped, on the ground, facing the opponent,
/// in front, its palette; A13+210h bit 4; handler P.
pub fn move_begin(c: &mut Ctx) {
    if c.call(fighter_stop, 0xFF9D_92D0) || c.call(set_on_ground, 0xFF9D_9300) {
        return;
    }
    move_begin_face(c);
}

pub fn move_begin_face(c: &mut Ctx) {
    if c.call(face_opponent, 0xFF9D_9330)
        || c.call(flags_set_4, 0xFF9D_9360)
        || c.call(draw_in_front, 0xFF9D_9390)
        || c.call(fighter_palette, 0xFF9D_93C0)
    {
        return;
    }
    let a13 = c.a[13];
    c.a[4] = c.ld(a13 + 0x210, 0);
    c.a[4] = c.or(c.a[4], 0x10);
    c.st_(a13 + 0x210, 0, c.a[4]);
    set_handler_p(c);
}

/// A puff of smoke at A8 (z A6); the process gets id 19h.
pub fn puff_obj(c: &mut Ctx) {
    c.a[0] = c.movi(0x19);
    let a13 = c.a[13];
    c.st_(a13 + 0x20, 0, c.a[0]);
    c.a[10] = c.mov(c.a[8]);
    c.a[5] = c.movi(0xFFD7_1EB0);
    if c.call(obj_create, 0xFFB4_ED20) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0xC0, 1, c.a[6]);
    c.a[0] = c.mov(a8);
    c.a[1] = c.mov(c.a[10]);
    obj_align_to(c);
}

/// A puff (z 51h) somewhere around A8, shown.
pub fn puff_random(c: &mut Ctx) {
    c.a[6] = c.movi(0x51);
    if c.call(puff_obj, 0xFFB4_6B20) {
        return;
    }
    c.a[0] = c.movi(0x20);
    if c.call(random_signed, 0xFFB4_6B70) {
        return;
    }
    c.a[14] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x70);
    c.a[1] = c.clr();
    if c.call(random_range, 0xFFB4_6BE0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[14]);
    if c.call(obj_nudge, 0xFFB4_6C30) {
        return;
    }
    c.call(obj_insert_a8, 0xFFB4_6C60);
}

/// C: A8 has gone off the screen's side it is moving toward.
pub fn obj_offscreen(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[4] = c.ld(a8 + 0x160, 0);
    let left;
    if c.btst(c.a[4], 1) {
        c.a[0] = c.ld(a8 + 0x40, 1);
        if c.flag(ST_N) {
            if c.call(obj_right_x, 0xFFAB_59C0) {
                return;
            }
            left = true;
        } else {
            if c.call(obj_left_x, 0xFFAB_5A60) {
                return;
            }
            left = false;
        }
    } else {
        c.a[0] = c.ld(a8 + 0x40, 1);
        if c.flag(ST_N) {
            c.a[3] = c.ld(a8 + 0x90, 0);
            c.a[2] = c.ld(a8 + 0x120, 0);
            c.a[3] = c.add(c.a[3], c.a[2]);
            left = true;
        } else {
            c.a[2] = c.ld(a8 + 0x90, 0);
            left = false;
        }
    }
    c.a[5] = c.ld(SCROLL_X_PX, 0);
    if left {
        c.cmp(c.a[5], c.a[3]);
        let off = c.cc(Cc::Le);
        c.setc(off);
    } else {
        c.a[5] = c.add(c.a[5], 0x18F);
        c.cmp(c.a[5], c.a[2]);
        let on = c.cc(Cc::Lt);
        c.setc(!on);
    }
}

/// A process-stack call: anim_step, then sleep A11 frames.
pub fn anim_step_sleep(c: &mut Ctx) {
    if c.call(anim_step, 0xFFAF_0F20) {
        return;
    }
    c.a[0] = c.mov(c.a[11]);
    c.call(process_sleep, 0xFFAF_0F60);
}

pub fn anim_step_slept(c: &mut Ctx) {
    let r = pop12(c);
    c.a[7] = 0xFFAF_0F90;
    c.jump = Some(r);
}

/// Zero the longs whose addresses A1 lists (ended by 0).
pub fn zero_longs_list(c: &mut Ctx) {
    zero_list(c, 1);
}

/// The same for words (field 0).
pub fn zero_words_list(c: &mut Ctx) {
    zero_list(c, 0);
}

fn zero_list(c: &mut Ctx, f: u32) {
    c.a[0] = c.clr();
    loop {
        c.a[2] = c.ld(c.a[1], 1);
        c.a[1] = c.a[1].wrapping_add(0x20);
        if c.z() {
            return;
        }
        let a2 = c.a[2];
        c.st_(a2, f, 0);
    }
}

/// An angled jump's air routine: for the CPU its own (A13+230h); for a
/// human the jump sound every 12 frames and, once falling back near
/// the ground (20 or less), handler P and no air routine.
pub fn air_cb_jump_angled(c: &mut Ctx) {
    if c.call(proc_flag0, 0xFF82_2640) {
        return;
    }
    if !c.c() {
        let a13 = c.a[13];
        c.a[6] = c.ld(a13 + 0x230, 1);
        if c.z() {
            return;
        }
        c.push(0xFF82_2690);
        c.jump = Some(c.a[6]);
        return;
    }
    if c.call(angled_jump_sound, 0xFF82_26C0) {
        return;
    }
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[0] = c.ld(a8 + 0x60, 1);
    if c.flag(ST_N) {
        return;
    }
    c.a[2] = c.ld(a8 + 0xB0, 0);
    c.a[0] = c.ld(a13 + 0x200, 0);
    c.a[0] = c.sub(c.a[0], c.a[2]);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0x14);
    if c.cc(Cc::Hi) {
        return;
    }
    if c.call(set_handler_p, 0xFF82_27A0) {
        return;
    }
    c.a[6] = c.clr();
    c.st_(a13 + 0x290, 1, 0);
}

/// Back from the CPU's air routine.
pub fn air_cb_called(_c: &mut Ctx) {}

/// Every 12th call (A11 counts), the jump sound for A8's side.
pub fn angled_jump_sound(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return;
    }
    c.a[11] = c.movk(0xC);
    c.a[0] = c.movi(0xC0_00C1);
    if c.call(side_word, 0xFF82_2860) {
        return;
    }
    c.call(sound_call, 0xFF82_2890);
}

/// A0's low word for side 2, else its high word.
pub fn side_word(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[2] = c.ld(a8 + 0x1C0, 0);
    c.cmp(c.a[2], 2);
    if !c.z() {
        c.a[0] = c.srl(c.a[0], 0x10);
    }
    c.a[0] = c.zext(c.a[0], 0);
}

/// anim_step for A8 / A9, then for the opponent: A10 (its object) /
/// A11 (its script, advanced). Flags from the second step.
pub fn anim_step_both(c: &mut Ctx) {
    if c.call(anim_step, 0xFF9B_C610) {
        return;
    }
    c.mmtm_sp(&[8, 9, 13]);
    let a13 = c.a[13];
    c.a[13] = c.ld(a13 + 0x170, 1);
    c.a[8] = c.mov(c.a[10]);
    c.a[9] = c.mov(c.a[11]);
    if c.call(anim_step, 0xFF9B_C690) {
        return;
    }
    let st = c.st;
    c.push(st);
    c.a[11] = c.a[9];
    c.popst();
    c.mmfm_sp(&[8, 9, 13]);
}

/// anim_skip_segment A14 - 1 times.
pub fn anim_skip_segments(c: &mut Ctx) {
    loop {
        c.a[14] = c.dec(c.a[14], 1);
        if c.z() {
            return;
        }
        if c.call(anim_skip_segment, 0xFF9B_A100) {
            return;
        }
    }
}

/// Jump to A8's char's entry of the A0 table, if not 0.
pub fn char_jump_nz(c: &mut Ctx) {
    if c.call(char_long, 0xFF9B_3EF0) {
        return;
    }
    if !c.z() {
        super::jump_ptr(c, c.a[0]);
    }
}

/// Kill the processes with id A0 (process_kill_id), then create one
/// with that id.
pub fn process_replace(c: &mut Ctx) {
    if c.call(process_kill_id, 0xFF9B_6C30) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    process_create(c);
}

/// A3 + 1 if the next word at A0 (advanced) is A1.
pub fn hit_repeats_one(c: &mut Ctx) {
    c.a[2] = c.ld(c.a[0], 0);
    c.a[0] = c.a[0].wrapping_add(c.fsize(0));
    c.cmp(c.a[2], c.a[1]);
    if c.z() {
        c.a[3] = c.inc(c.a[3], 1);
    }
}

/// C: the opponent's action is 503h.
pub fn opp_hit_react(c: &mut Ctx) {
    if c.call(opp_action_stub, 0xFFB2_94E0) {
        return;
    }
    c.cmp(c.a[1], 0x503);
    let hit = c.z();
    c.setc(hit);
}

/// The dark-flash timer (1062FC0h) to 18h.
pub fn dark_flash(c: &mut Ctx) {
    let a14 = c.a[14];
    c.push(a14);
    c.a[14] = c.movi(0x18);
    c.st_(0x0106_2FC0, 0, 0x18);
    c.mmfm_sp(&[14]);
}

/// A0 = the credits (CMOS byte 1401AA0h, page 40h).
pub fn credits_get(c: &mut Ctx) {
    c.mmtm_sp(&[7]);
    if c.call(cmos_page_40, 0xFFB9_7B60) {
        return;
    }
    c.a[7] = c.movi(0x0140_1AA0);
    if c.call(cmos_peek_byte, 0xFFB9_7BC0) || c.call(cmos_page_0, 0xFFB9_7BF0) {
        return;
    }
    c.mmfm_sp(&[7]);
}

/// combo_end; last_opp_action 0.
pub fn cpu_reset(c: &mut Ctx) {
    if c.call(combo_end, 0xFFB2_8BF0) {
        return;
    }
    c.a[0] = c.clr();
    let a13 = c.a[13];
    c.st_(a13 + 0x160, 0, 0);
}

/// A process-stack call: wait up to A11 frames for a finisher (A11 kept)
/// or a kode battle (A11 0).
pub fn finish_him_wait(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF81_2CD0);
}

pub fn finish_him_slept(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2130, 0);
    if c.z() {
        c.a[0] = c.ld(0x0106_2230, 0);
        if c.z() {
            c.a[11] = c.a[11].wrapping_sub(1);
            if c.a[11] != 0 {
                return finish_him_wait(c);
            }
        }
        c.a[11] = c.clr();
    }
    let r = super::objfx::pop12(c);
    c.a[7] = 0xFF81_2DA0;
    c.jump = Some(r);
}

/// CALL A0 as the opponent (A8, A13 = its object and process).
pub fn call_as_opponent(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13 + 0x140, 1);
    c.a[13] = c.ld(a13 + 0x170, 1);
    if call_ptr(c, c.a[0], 0xFF9B_90C0) {
        return;
    }
    pop_a8_a13(c);
}

pub fn call_as_opponent_back(c: &mut Ctx) {
    pop_a8_a13(c);
}

/// MMFM SP,A8,A13; RETS: the shared end of the opponent calls.
pub fn pop_a8_a13(c: &mut Ctx) {
    c.mmfm_sp(&[8, 13]);
}

/// A1 = frames since the last LK press.
pub fn lk_press_age_opp(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_24D0);
    c.call(frames_since_press, 0xFFB3_96F0);
}

/// C: the opponent is Kano (char 0), holding LK (its input bit) for
/// 48h frames or more.
pub fn cpu_opp_kano_charge(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x140, 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x1F0, 0);
    c.cmp(c.a[0], 0);
    if !c.z() {
        return c.setc(false);
    }
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[1] = c.movi(0x20_0000);
    let a8 = c.a[8];
    c.a[2] = c.ld(a8 + 0x1C0, 0);
    c.cmp(c.a[2], 1);
    if !c.z() {
        c.a[1] = c.movi(0x2_0000);
    }
    c.a[0] = c.and(c.a[0], c.a[1]);
    if c.z() {
        return c.setc(false);
    }
    c.a[0] = c.movi(0xFFB3_9690);
    if c.call(call_as_opponent, 0xFFB3_9630) {
        return;
    }
    c.cmp(c.a[1], 0x48);
    let short = c.c();
    c.setc(!short);
}

/// A11 = a close-HP kombo list (70h an entry, bit 15 of the first word
/// on the last): C if an entry's button (+20h low byte) is pressed alone
/// (at most one other of the 5 buttons held, A10 = the one checked) and
/// its condition (+40h low byte: kombo_conds entry + 1, 0 = none)
/// holds; A0 = the list. Else C clear, A11 kept.
pub fn close_hp_buttons(c: &mut Ctx) {
    let a11 = c.a[11];
    c.push(a11);
    chb_from(c, false);
}

/// Back from the condition: C = it holds.
pub fn close_hp_cond_back(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    if c.c() {
        return chb_found(c);
    }
    chb_from(c, true);
}

fn chb_found(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.setc(true);
}

/// The entry loop; `next`: start at loc_FF9F7EE0 (this entry failed).
fn chb_from(c: &mut Ctx, mut next: bool) {
    loop {
        if !next {
            match chb_entry(c) {
                Some(true) => return chb_found(c),
                Some(false) => {}
                None => return,
            }
        }
        next = false;
        let a11 = c.a[11];
        c.a[0] = c.ld(a11, 0);
        if c.btst(c.a[0], 15) {
            c.setc(false);
            c.mmfm_sp(&[11]);
            return;
        }
        c.a[11] = c.add(c.a[11], 0x70);
    }
}

/// One entry: Some(true) it matched, Some(false) it did not, None the
/// condition is ROM code (to come back at close_hp_cond_back).
fn chb_entry(c: &mut Ctx) -> Option<bool> {
    let a11 = c.a[11];
    c.a[0] = c.ld(a11 + 0x20, 0);
    c.a[0] = c.sll(c.a[0], 0x18);
    c.a[0] = c.srl(c.a[0], 0x18);
    c.a[14] = c.mov(c.a[0]);
    c.a[0] = c.sll(c.a[0], 6);
    c.a[0] = c.add(c.a[0], 0xFF81_C330);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x20, 1);
    c.a[1] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[1]);
    if !c.z() {
        c.a[0] = c.add(c.a[0], 0x10);
    }
    c.a[1] = c.ld(c.a[0], 0);
    if c.z() {
        return Some(false);
    }
    c.a[1] = c.movi(0x0106_2590);
    c.a[0] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[0]);
    if !c.z() {
        c.a[1] = c.add(c.a[1], 0x10);
    }
    c.a[2] = c.clr();
    c.a[0] = c.clr();
    loop {
        c.a[4] = c.ld(c.a[1], 0);
        c.a[1] = c.a[1].wrapping_add(c.fsize(0));
        if !c.z() {
            c.cmp(c.a[10], c.a[0]);
            if !c.z() {
                c.a[2] = c.inc(c.a[2], 1);
            }
        }
        c.a[1] = c.add(c.a[1], 0x10);
        c.a[0] = c.inc(c.a[0], 1);
        c.cmp(c.a[0], 5);
        if c.z() {
            break;
        }
    }
    c.cmp(c.a[2], 1);
    if c.cc(Cc::Hi) {
        return Some(false);
    }
    c.a[0] = c.ld(a11 + 0x40, 0);
    c.a[0] = c.and(c.a[0], 0xFF);
    if c.z() {
        return Some(true);
    }
    c.a[0] = c.dec(c.a[0], 1);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFF9F_8230);
    c.a[0] = c.ld(c.a[0], 1);
    c.push(a11);
    if call_ptr(c, c.a[0], 0xFF9F_7EB0) {
        return None;
    }
    c.mmfm_sp(&[11]);
    Some(c.c())
}

/// A hit reaction starts: hit_count + 1, no gravity, A13+210h bit 2 (and
/// a kode battle when bit 3 was set), attached object deleted, flags
/// cleared of 4/20h/80h/100h and given 10h, no pending attack, palette,
/// facing the opponent, stopped; then react_hist_shift.
pub fn react_common(c: &mut Ctx) {
    c.mmtm_sp(&[5, 6]);
    if c.call(hit_count_inc, 0xFFAE_E670) {
        return;
    }
    let (a8, a13) = (c.a[8], c.a[13]);
    c.a[7] = c.clr();
    c.st_(a8 + 0x20, 1, 0);
    c.a[4] = c.ld(a13 + 0x210, 0);
    if c.btst(c.a[4], 3) {
        c.a[0] = c.movk(1);
        c.st_(0x0106_2230, 0, 1);
    }
    c.a[4] = c.or(c.a[4], 4);
    c.st_(a13 + 0x210, 0, c.a[4]);
    if c.call(delete_attached_obj, 0xFFAE_E7A0) {
        return;
    }
    c.a[4] = c.ld(a8 + 0x160, 0);
    for m in [0xFFFF_FFFB, 0xFFFF_FFDF, 0xFFFF_FF7F, 0xFFFF_FEFF] {
        c.a[4] = c.and(c.a[4], m);
    }
    c.a[4] = c.or(c.a[4], 0x10);
    c.st_(a8 + 0x160, 0, c.a[4]);
    c.a[2] = c.mov(a8);
    if c.call(a2_flags_set_8, 0xFFAE_E910) {
        return;
    }
    c.a[0] = c.clr();
    c.stb(a13 + 0x380, 0);
    c.st_(a13 + 0x350, 0, 0);
    if c.call(fighter_palette, 0xFFAE_E990) || c.call(face_opponent, 0xFFAE_E9C0) || c.call(fighter_stop, 0xFFAE_E9F0) {
        return;
    }
    react_hist_shift(c);
}

/// A8's hit history (6 words) shifted up, the reaction A13+360h first
/// (A5, A6 popped).
pub fn react_hist_shift(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[7] = c.ld(a13 + 0x360, 0);
    if c.call(hit_history, 0xFFAE_EA30) {
        return;
    }
    let a0 = c.a[0];
    for (i, r) in [1usize, 2, 3, 4, 5].into_iter().enumerate() {
        c.a[r] = c.ld(a0 + 0x10 * i as u32, 0);
    }
    for (i, r) in [7usize, 1, 2, 3, 4, 5].into_iter().enumerate() {
        let v = c.a[r];
        c.st_(a0 + 0x10 * i as u32, 0, v);
    }
    c.mmfm_sp(&[5, 6]);
}

/// A process: a puff at A8 played every 4 frames, then deleted.
pub fn jade_df_lk_puff(c: &mut Ctx) {
    if c.call(puff_random, 0xFFB4_6620) {
        return;
    }
    c.a[9] = c.movi(0xFFB4_EEB0);
    c.a[0] = c.movk(4);
    super::objfx::getpc_push(c, 0xFFB4_6660);
    super::objfx::anim_play_b(c);
}

pub fn jade_puff_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFB4_6710) {
        return;
    }
    process_die(c);
}

/// C: at least 50h from the nearer wall and 0D0h-100h from the opponent.
pub fn cpu_hold_range_test(c: &mut Ctx) {
    if c.call(nearest_edge, 0xFFB2_2010) {
        return;
    }
    c.cmp(c.a[5], 0x50);
    if c.c() {
        return c.setc(true);
    }
    if c.call(super::obj::x_distance, 0xFFB2_2070) {
        return;
    }
    c.cmp(c.a[3], 0xD0);
    if c.c() {
        return c.setc(true);
    }
    c.cmp(c.a[3], 0x100);
    let far = c.cc(Cc::Hi);
    c.setc(far);
}

/// C with the chance (per mille) A0's table gives for cpu_skill (above 9:
/// 7's).
pub fn cpu_chance(c: &mut Ctx) {
    c.a[1] = super::cpu::skill_ld(c);
    c.cmp(c.a[1], 9);
    if !c.cc(Cc::Le) {
        c.a[1] = c.movk(7);
    }
    c.a[1] = c.sll(c.a[1], 4);
    c.a[1] = c.add(c.a[1], c.a[0]);
    let a1 = c.a[1];
    c.a[0] = c.ld(a1, 0);
    super::random::random_permille(c);
}

/// CALLed with an inline table after the call (chance word, then a code
/// pointer): with the chance jump to the pointer, else past the table
/// (+30h).
pub fn chance_jump_inline(c: &mut Ctx) {
    c.mmfm_sp(&[0]);
    c.a[1] = c.mov(c.a[0]);
    let a1 = c.a[1];
    c.a[0] = c.ld(a1, 0);
    if c.call(super::random::random_permille, 0xFFB2_7240) {
        return;
    }
    let a1 = c.a[1];
    if c.c() {
        c.a[0] = c.ld(a1 + 0x10, 1);
        super::jump_ptr(c, c.a[0]);
    } else {
        c.a[1] = c.add(c.a[1], 0x30);
        super::jump_ptr(c, c.a[1]);
    }
}

/// At cpu_skill 4 or less with pauses left, the CPU may pause (the
/// caller's caller's inline chance table at FFB25820).
pub fn cpu_maybe_pause(c: &mut Ctx) {
    c.a[0] = super::cpu::skill_ld(c);
    c.cmp(c.a[0], 4);
    if c.cc(Cc::Hi) {
        return;
    }
    c.a[0] = c.ld(0x0106_2AD0, 0);
    if c.z() {
        return;
    }
    c.mmfm_sp(&[14]);
    c.push(0xFFB2_5820);
    chance_jump_inline(c);
}

/// C: the opponent is in the air, with the chance from FFB22690.
pub fn cpu_vs_air(c: &mut Ctx) {
    if c.call(super::obj::opp_grounded, 0xFFB2_2620) {
        return;
    }
    if !c.c() {
        return c.setc(false);
    }
    c.a[0] = c.movi(0xFFB2_2690);
    cpu_chance(c);
}

/// A0 + 1 if A1 is 1; flags from A0.
pub fn count_if_1(c: &mut Ctx) {
    c.cmp(c.a[1], 1);
    if c.z() {
        c.a[0] = c.inc(c.a[0], 1);
    }
    c.a[0] = c.mov(c.a[0]);
}

/// C: A8's back is within 68h of a wall (A0 = 40000h).
pub fn back_to_wall(c: &mut Ctx) {
    if c.call(edge_distances, 0xFF9B_1B30) || c.call(super::obj::opp_is_right, 0xFF9B_1B60) {
        return;
    }
    if !c.c() {
        c.a[5] = c.mov(c.a[6]);
    }
    c.a[0] = c.movi(0x4_0000);
    c.cmp(c.a[5], 0x68);
    let near = c.c();
    c.setc(near);
}

/// Against a wall with hit_count A1 or more: the opponent hops back
/// (corner_pushback_hop).
pub fn corner_pushback(c: &mut Ctx) {
    if c.call(back_to_wall, 0xFFAE_9FA0) {
        return;
    }
    if !c.c() {
        return;
    }
    let a13 = c.a[13];
    c.a[0] = c.ldb(a13 + 0x390);
    c.cmp(c.a[0], c.a[1]);
    if c.c() {
        return;
    }
    c.a[7] = c.movi(0xFFAE_B310);
    c.call(super::hit::opp_process_set_entry, 0xFFAE_A050);
}

/// corner_pushback counting blocks (block_count) instead of hits.
pub fn block_pushback(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ldb(a13 + 0x390);
    let a0 = c.a[0];
    c.push(a0);
    c.a[0] = c.ldb(a13 + 0x388);
    c.stb(a13 + 0x390, c.a[0]);
    if c.call(corner_pushback, 0xFFAF_06A0) {
        return;
    }
    c.mmfm_sp(&[0]);
    let a13 = c.a[13];
    c.stb(a13 + 0x390, c.a[0]);
}

/// A3 = how many of A8's last 6 hits were A1; flags from A3.
pub fn hit_repeats(c: &mut Ctx) {
    if c.call(hit_history, 0xFFB3_9D00) {
        return;
    }
    let a2 = c.a[2];
    c.push(a2);
    c.a[3] = c.clr();
    let mut ret = 0xFFB3_9D40;
    for _ in 0..6 {
        if c.call(hit_repeats_one, ret) {
            return;
        }
        ret += 0x20;
    }
    c.mmfm_sp(&[2]);
    c.a[3] = c.mov(c.a[3]);
}

/// A process-stack call: A8 moved down A1, then 6 frames' sleep.
pub fn danger_step(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0xB0, 0);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(a8 + 0xB0, 0, c.a[0]);
    c.a[0] = c.movi(6);
    c.call(process_sleep, 0xFFB5_4F30);
}

pub fn danger_slept(c: &mut Ctx) {
    let r = super::objfx::pop12(c);
    c.a[7] = 0xFFB5_4F60;
    c.jump = Some(r);
}

/// hit_count 0 (A0 kept).
pub fn hit_count_clear(c: &mut Ctx) {
    let a0 = c.a[0];
    c.push(a0);
    c.a[0] = c.clr();
    let a13 = c.a[13];
    c.stb(a13 + 0x390, 0);
    c.mmfm_sp(&[0]);
}

/// One of the 4 thud sounds after the call (pick_random_inline).
pub fn thud_sound(c: &mut Ctx) {
    c.a[0] = c.movk(4);
    c.push(0xFFB5_8370);
    super::sound::pick_random_inline(c);
}

/// One of the 2 big swing sounds after the call.
pub fn swing_sound_big(c: &mut Ctx) {
    c.a[0] = c.movk(2);
    c.push(0xFFB5_84D0);
    super::sound::pick_random_inline(c);
}

/// Free the objects of class A0 exactly.
pub fn obj_kill_id(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    obj_kill_class(c);
}

/// process_find with id A0 exactly.
pub fn process_find_id(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    super::process::process_find(c);
}

/// Kill the processes with id bit 15 clear.
pub fn process_kill_transient(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x8000);
    super::process::process_kill_class(c);
}

/// Jump through the table after the call (on the stack) at entry A0, 0
/// if A0 is not below A1.
pub fn switch_inline(c: &mut Ctx) {
    c.cmp(c.a[1], c.a[0]);
    if c.c() {
        c.a[0] = c.clr();
    }
    c.a[0] = c.sll(c.a[0], 5);
    c.mmfm_sp(&[1]);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 1);
    let to = c.a[0];
    super::jump_ptr(c, to);
}

pub fn react_knock_proc_2(c: &mut Ctx) {
    c.a[1] = c.movk(1);
    block_pushback(c);
}

/// The DANGER sign for side A11 (id 16h/17h): a sound, then 12 swings
/// of danger_step, deleted.
pub fn danger_proc(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_0960, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        return super::jump_ptr(c, 0xFFB5_4100);
    }
    c.a[5] = c.movi(0xFFD3_AB80);
    if c.call(super::create::obj_create_flag1, 0xFFB5_4B30) {
        return;
    }
    c.a[7] = c.movi(0x16);
    c.a[4] = c.movi(0x0027_0092);
    c.a[11] = c.dec(c.a[11], 1);
    if !c.z() {
        c.a[7] = c.movi(0x17);
        c.a[4] = c.movi(0x0027_00D7);
    }
    c.st_(c.a[13] + 0x20, 0, c.a[7]);
    c.st_(c.a[8] + 0x1C0, 0, c.a[7]);
    if c.call(super::obj::obj_set_xy, 0xFFB5_4C60) || c.call(super::objlist::obj_insert_a8, 0xFFB5_4C90) {
        return;
    }
    c.a[0] = c.movi(0x71);
    if c.call(super::sound::sound_call, 0xFFB5_4CE0) {
        return;
    }
    c.a[10] = c.movk(0xC);
    danger_swing(c);
}

fn danger_swing(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFFF_FF80);
    super::pstk_call(c, 0xFFB5_4D10, 0xFFB5_4E90);
}

pub fn danger_stepped_1(c: &mut Ctx) {
    c.a[1] = c.movi(0x80);
    super::pstk_call(c, 0xFFB5_4DA0, 0xFFB5_4E90);
}

pub fn danger_stepped_2(c: &mut Ctx) {
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return danger_swing(c);
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFB5_4E60) {
        return;
    }
    process_die(c);
}

pub fn move_begin_jmp(c: &mut Ctx) {
    move_begin(c);
}

/// move_begin, flipped if A10.
pub fn move_begin_flip(c: &mut Ctx) {
    if c.call(move_begin, 0xFFAA_8290) {
        return;
    }
    c.a[10] = c.mov(c.a[10]);
    if !c.z() {
        c.call(super::obj::obj_flip_x, 0xFFAA_82E0);
    }
}

pub fn proc_stack_reset_jmp(c: &mut Ctx) {
    super::human::proc_stack_reset(c);
}

/// A finisher input completed: if FINISH HIM is on (round_end 3, no
/// finisher yet), the opponent stands and is in its dizzy routine
/// (FFB5DC70), and this fighter is grounded and alive, its process
/// resumes at FF9CD3D0. The input process dies.
pub fn finisher_input_go(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[0], 3);
    if !c.z() {
        return process_die(c);
    }
    c.a[0] = c.ld(0x0106_2130, 0);
    if !c.z() {
        return process_die(c);
    }
    if c.call(super::obj::opp_grounded, 0xFF9D_8420) {
        return;
    }
    if c.c() {
        return process_die(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[0] = c.ld(c.a[0] + 0xE0, 1);
    c.cmp(c.a[0], 0xFFB5_DC70);
    if !c.z() {
        return process_die(c);
    }
    finisher_input_air(c);
}

pub fn finisher_input_air(c: &mut Ctx) {
    c.pushf(1, c.a[13]);
    c.a[13] = c.ld(c.a[13] + 0x290, 1);
    if c.call(super::obj::fighter_grounded, 0xFF9D_8520) {
        return;
    }
    c.mmfm_sp(&[13]);
    if c.c() {
        return process_die(c);
    }
    finisher_input_flags(c);
}

pub fn finisher_input_flags(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x290, 1);
    c.a[4] = c.ld(c.a[0] + 0x210, 0);
    c.a[4] = c.and(c.a[4], 0x1C);
    if !c.z() {
        return process_die(c);
    }
    finisher_input_health(c);
}

pub fn finisher_input_health(c: &mut Ctx) {
    if c.call(super::hit::side_health, 0xFF9D_8600) {
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if !c.z() {
        c.a[0] = c.ld(c.a[13] + 0x290, 1);
        if c.call(super::process::process_set_entry, 0xFF9D_8670) {
            return;
        }
        c.a[7] = c.movi(0xFF9C_D3D0);
        c.a[1] = c.ld(c.a[0] + 0x40, 1);
        c.a[1] = c.a[1].wrapping_sub(c.fsize(1));
        c.st_(c.a[1], 1, c.a[7]);
        c.st_(c.a[0] + 0x40, 1, c.a[1]);
    }
    process_die(c);
}

/// A0 = entry A0 (0 if not below A1) of the table after the call; jump
/// past the table (A1 entries).
pub fn lookup_inline(c: &mut Ctx) {
    c.mmfm_sp(&[2]);
    c.cmp(c.a[1], c.a[0]);
    if c.c() {
        c.a[0] = c.clr();
    }
    c.a[0] = c.sll(c.a[0], 5);
    c.a[1] = c.sll(c.a[1], 5);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.a[1] = c.add(c.a[1], 0x20);
    c.a[0] = c.add(c.a[0], c.a[2]);
    c.a[0] = c.ld(c.a[0], 1);
    let to = c.a[1];
    super::jump_ptr(c, to);
}

pub fn char_anim_alt_stub2(c: &mut Ctx) {
    super::obj::char_anim_alt(c);
}

pub fn char_sound_stub(c: &mut Ctx) {
    super::sound::char_sound(c);
}

pub fn char_word_stub(c: &mut Ctx) {
    super::input::char_word(c);
}

/// credits_get after the coin CMOS check.
pub fn credits_get_checked(c: &mut Ctx) {
    if c.call(super::coin::coin_cmos_check, 0xFFB9_7B20) {
        return;
    }
    credits_get(c);
}

/// Credits = A1 - A0 (0 if below), checksummed.
pub fn credits_set(c: &mut Ctx) {
    c.a[1] = c.sub(c.a[1], c.a[0]);
    if c.c() {
        c.a[1] = c.clr();
    }
    if c.call(cmos_page_40, 0xFFB9_90B0) {
        return;
    }
    c.a[7] = c.movi(0x0140_1AA0);
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::cmos::cmos_poke_byte, 0xFFB9_9120) || c.call(super::coin::coin_cmos_checksum_write, 0xFFB9_9140) {
        return;
    }
    c.call(super::cmos::cmos_page_0, 0xFFB9_9170);
}

/// The coin meter process (id 8C0Ah).
pub fn coin_meter_find(c: &mut Ctx) {
    c.a[0] = c.movi(0x8C0A);
    c.a[1] = c.movi(0xFFFF);
    c.call(super::process::process_find, 0xFFB9_29C0);
}

/// cmos_stat_inc keeping A0.
pub fn cmos_stat_inc_a0(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    if c.call(super::stats::cmos_stat_inc, 0xFFB9_7050) {
        return;
    }
    c.mmfm_sp(&[0]);
}

/// process_create with this process's id.
pub fn process_create_same(c: &mut Ctx) {
    c.mmtm_sp(&[1]);
    c.a[1] = c.ld(c.a[13] + 0x20, 0);
    if c.call(super::process::process_create, 0xFFB8_2100) {
        return;
    }
    c.mmfm_sp(&[1]);
}

/// Action A1, then move_begin.
pub fn move_begin_action(c: &mut Ctx) {
    c.st_(c.a[13] + 0x1F0, 0, c.a[1]);
    move_begin(c);
}

/// move_begin without the landing.
pub fn move_begin_air(c: &mut Ctx) {
    if c.call(fighter_stop, 0xFF9D_9270) {
        return;
    }
    move_begin_face(c);
}

pub fn char_anim_alt_jmp(c: &mut Ctx) {
    super::obj::char_anim_alt(c);
}

pub fn char_anim_jmp(c: &mut Ctx) {
    super::obj::char_anim(c);
}

/// Count stat A0; C (and the count reset) once it reaches A2.
pub fn cmos_count_every(c: &mut Ctx) {
    if c.call(super::stats::cmos_stat_inc, 0xFF9A_F5B0) || c.call(super::stats::cmos_stat_get, 0xFF9A_F5E0) {
        return;
    }
    c.cmp(c.a[1], c.a[2]);
    if c.c() {
        c.setc(false);
        return;
    }
    c.a[1] = c.clr();
    if c.call(super::stats::cmos_stat_set, 0xFF9A_F640) {
        return;
    }
    c.setc(true);
}

/// set_on_ground for the opponent.
pub fn opp_set_on_ground(c: &mut Ctx) {
    c.mmtm_sp(&[8, 13]);
    let a13 = c.a[13];
    c.a[8] = c.ld(a13 + 0x140, 1);
    c.a[13] = c.ld(a13 + 0x170, 1);
    if c.call(set_on_ground, 0xFF9B_9530) {
        return;
    }
    pop_a8_a13(c);
}

/// Flags as credits_max - credits (A0, A1 kept).
pub fn credits_room(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    if c.call(super::coin::credits_max, 0xFFB9_77C0) || c.call(credits_get_checked, 0xFFB9_77E0) {
        return;
    }
    c.cmp(c.a[0], c.a[1]);
    c.mmfm_sp(&[0, 1]);
}

/// Count coin stat A11.
pub fn coin_stat_inc(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.mov(c.a[11]);
    if c.call(cmos_stat_inc_a0, 0xFFB9_6FD0) {
        return;
    }
    c.mmfm_sp(&[0]);
}

/// A do-nothing process with this one's id, then back.
pub fn select_mode_spawn(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFB9_5690);
    if c.call(process_create_same, 0xFFB9_5660) {
        return;
    }
    super::pstk_ret(c, 0xFFB9_5680);
}

/// Shang Tsung changes back: action 401h, the morph sound, the morph
/// palette (FF8E91D0 per character), y moved by the height difference,
/// three morph frames (4 ticks each), then as Shang (char Ch): palette,
/// stance, on the floor; after 4 ticks to FF9CD3D0.
pub fn morph_back(c: &mut Ctx) {
    c.a[1] = c.movi(0x401);
    if c.call(move_begin_action, 0xFF9B_5820) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::flags_clr_20, 0xFF9B_5860) {
        return;
    }
    c.a[0] = c.movk(4);
    c.a[1] = c.movi(0xC);
    if call_ptr(c, 0xFFB5_A840, 0xFF9B_58C0) {
        return;
    }
    c.a[0] = c.movi(0xFF8E_91D0);
    if c.call(char_long, 0xFF9B_5920) {
        return;
    }
    c.a[9] = c.mov(c.a[0]);
    c.a[0] = c.add(c.a[0], 0x60);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[0] = c.ld(c.a[0], 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x70, 1);
    if c.call(super::animcmd::palette_temp, 0xFF9B_59C0) {
        return;
    }
    c.a[9] = c.add(c.a[9], 0xA0);
    if call_ptr(c, 0xFF9B_0130, 0xFF9B_5A10) {
        return;
    }
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x1F0, 0);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFFB0_5190);
    c.a[0] = c.ld(c.a[0], 0);
    c.a[1] = c.movi(0xFFB0_5190);
    let a1 = c.a[1];
    c.a[1] = c.ld(a1 + 0xC0, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[2] = c.ld(a8 + 0xB0, 0);
    c.a[2] = c.add(c.a[2], c.a[0]);
    c.st_(a8 + 0xB0, 0, c.a[2]);
    let a9 = c.a[9];
    c.push(a9);
    c.a[9] = c.ld(a8 + 0x1F0, 0);
    c.cmp(c.a[9], 0xF);
    if !c.c() && c.call(super::obj::flags_clr_shadow, 0xFF9B_5BC0) {
        return;
    }
    c.a[9] = c.pop();
    super::pstk_call(c, 0xFF9B_5BE0, 0xFF9B_5EE0);
}

pub fn morph_back_2(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9B_5C50, 0xFF9B_5EE0);
}

pub fn morph_back_3(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9B_5CC0, 0xFF9B_5EE0);
}

pub fn morph_back_done(c: &mut Ctx) {
    c.a[0] = c.movk(0xC);
    let a8 = c.a[8];
    c.st_(a8 + 0x1F0, 0, c.a[0]);
    if c.call(super::combo::flags_200_by_char, 0xFF9B_5D90) || c.call(fighter_palette, 0xFF9B_5DC0) {
        return;
    }
    c.a[9] = c.clr();
    if c.call(super::anim::char_anim_step, 0xFF9B_5E00) || c.call(super::fighter::stand_on_floor, 0xFF9B_5E30) {
        return;
    }
    let (a8, a13) = (c.a[8], c.a[13]);
    c.mvm(a8 + 0xB0, a13 + 0x200, 0);
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFF9B_5EB0);
}

pub fn morph_back_slept(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9C_D3D0);
}

/// Process-stack call: one animation step, A9 back 40h, 4 ticks.
pub fn morph_back_step(c: &mut Ctx) {
    if c.call(anim_step, 0xFF9B_5F10) {
        return;
    }
    c.a[9] = c.sub(c.a[9], 0x40);
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFF9B_5F80);
}

pub fn morph_back_step_slept(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF9B_5FA0);
}

/// Process (id 18h): two puff pieces, then every 5 ticks two more while
/// A8 is Smoke (16h/Eh) not hidden (flags bit 5).
pub fn puff_spawner(c: &mut Ctx) {
    c.a[0] = c.movi(0x18);
    let a13 = c.a[13];
    c.st_(a13 + 0x20, 0, c.a[0]);
    puff_pair(c);
}

fn puff_pair(c: &mut Ctx) {
    c.a[5] = c.movk(2);
    loop {
        c.a[1] = c.movi(0x19);
        c.a[7] = c.movi(0xFFB4_61A0);
        if c.call(process_create, 0xFFB4_6070) {
            return;
        }
        c.a[5] = c.a[5].wrapping_sub(1);
        if c.a[5] == 0 {
            break;
        }
    }
    puff_wait(c);
}

fn puff_wait(c: &mut Ctx) {
    c.a[0] = c.movi(5);
    c.call(process_sleep, 0xFFB4_60D0);
}

pub fn puff_spawner_slept(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[4] = c.ld(a8 + 0x1F0, 0);
    c.cmp(c.a[4], 0x16);
    if !c.z() {
        c.cmp(c.a[4], 0xE);
        if !c.z() {
            return puff_wait(c);
        }
    }
    c.a[4] = c.ld(a8 + 0x160, 0);
    if c.btst(c.a[4], 5) {
        return puff_wait(c);
    }
    puff_pair(c);
}

/// Process: a puff (z 51h) somewhere around A8 (x +-18h, y 20h-40h),
/// drifting up 1-3 px/tick and sideways up to 1.5; it plays out.
pub fn puff_spawner_piece(c: &mut Ctx) {
    c.a[6] = c.movi(0x51);
    if c.call(puff_obj, 0xFFB4_61E0) {
        return;
    }
    c.a[0] = c.movi(0x18);
    if c.call(random_signed, 0xFFB4_6230) {
        return;
    }
    c.a[14] = c.mov(c.a[0]);
    c.a[0] = c.movi(0x40);
    c.a[1] = c.movi(0x20);
    if c.call(random_range, 0xFFB4_62B0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[14]);
    if c.call(obj_nudge, 0xFFB4_6300) {
        return;
    }
    c.a[0] = c.movi(0x3_0000);
    c.a[1] = c.movi(0x1_0000);
    if c.call(random_range, 0xFFB4_6390) {
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x1_8000);
    if c.call(random_signed, 0xFFB4_6420) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x40, 1, c.a[0]);
    if c.call(obj_insert_a8, 0xFFB4_6470) {
        return;
    }
    puff_play(c);
}

/// Process: a body-explosion puff (puff_random), up 1-3 px/tick,
/// sideways up to 2.
pub fn body_explode_puff(c: &mut Ctx) {
    if c.call(puff_random, 0xFFB4_6890) {
        return;
    }
    c.a[0] = c.movi(0x3_0000);
    c.a[1] = c.movi(0x1_0000);
    if c.call(random_range, 0xFFB4_6920) {
        return;
    }
    c.a[0] = c.neg(c.a[0]);
    let a8 = c.a[8];
    c.st_(a8 + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x2_0000);
    if c.call(random_signed, 0xFFB4_69B0) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x40, 1, c.a[0]);
    puff_play(c);
}

/// The puff animation (FFB4EEB0), then the object deleted.
pub fn puff_play(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFB4_EEB0);
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFB4_6A10, 0xFF9B_BDE0);
}

pub fn puff_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFB4_6AC0) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

/// Process: a missile's puff (z 0) at A8 + offset A11 (FFB4ED90).
pub fn missile_puff(c: &mut Ctx) {
    c.a[6] = c.clr();
    if c.call(puff_obj, 0xFFB4_EAA0) {
        return;
    }
    c.a[11] = c.sll(c.a[11], 5);
    c.a[11] = c.add(c.a[11], 0xFFB4_ED90);
    let a11 = c.a[11];
    c.a[0] = c.ld(a11, 0);
    let f = c.fsize(0);
    c.a[1] = c.ld(a11 + f, 0);
    c.a[11] = a11.wrapping_add(2 * f);
    if c.call(obj_nudge, 0xFFB4_EB30) {
        return;
    }
    missile_puff_insert(c);
}

pub fn missile_puff_insert(c: &mut Ctx) {
    if c.call(obj_insert_a8, 0xFFB4_EB60) {
        return;
    }
    c.a[9] = c.movi(0xFFB4_EEB0);
    c.a[0] = c.movk(4);
    super::pstk_call(c, 0xFFB4_EBA0, 0xFF9B_BDE0);
}

pub fn missile_puff_done(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::obj::obj_delete, 0xFFB4_EC50) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_4100);
}

pub fn block_pushback_3(c: &mut Ctx) {
    c.a[1] = c.movk(3);
    c.call(block_pushback, 0xFFAF_0600);
}

/// Animation command: A13 230h = 1.
pub fn ascr_count_1(c: &mut Ctx) {
    c.a[0] = c.movk(1);
    let a13 = c.a[13];
    c.st_(a13 + 0x230, 0, c.a[0]);
}

/// Animation commands: rate 6 / the fighter's palette and rate 3.
pub fn ascr_rate_6b(c: &mut Ctx) {
    c.a[0] = c.movk(6);
    let a13 = c.a[13];
    c.st_(a13 + 0x1D0, 0, c.a[0]);
}

pub fn ascr_palette_rate3(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB0_4340, 0xFF8A_72B0) {
        return;
    }
    c.a[0] = c.movk(3);
    let a13 = c.a[13];
    c.st_(a13 + 0x1D0, 0, c.a[0]);
}

/// Animation command: the palette of the image at *(*A9) made temporary.
pub fn ascr_palette_temp(c: &mut Ctx) {
    let a9 = c.a[9];
    c.a[0] = c.ld(a9, 1);
    c.a[0] = c.ld(c.a[0], 1);
    c.a[0] = c.ld(c.a[0] + 0x70, 1);
    super::jump_ptr(c, 0xFFB0_4290);
}

/// Process: 2 ticks, then sound 36h, done.
pub fn sound_stop_proc(c: &mut Ctx) {
    c.a[0] = c.movi(2);
    c.call(process_sleep, 0xFFA2_7C10);
}

pub fn sound_stop_proc_slept(c: &mut Ctx) {
    c.a[3] = c.movi(0x36);
    if super::call_ptr(c, 0xFFB5_A110, 0xFFA2_7C60) {
        return;
    }
    process_die(c);
}

pub fn sound_stop_die(c: &mut Ctx) {
    process_die(c);
}

/// A finisher ends: finisher_kind = FFFFh; its sound (3Bh for kind 3,
/// else 37h; none for 4).
pub fn finisher_end(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_2130, 0);
    c.a[0] = c.movi(0xFFFF_FFFF);
    c.st_(0x0106_2130, 0, c.a[0]);
    c.cmp(c.a[1], 4);
    if c.z() {
        return;
    }
    c.a[3] = c.movi(0x3B);
    c.cmp(c.a[1], 3);
    if !c.z() {
        c.a[3] = c.movi(0x37);
    }
    super::call_ptr(c, 0xFFB5_A110, 0xFFA2_7DE0);
}

/// A5 = the distance to the wall ahead of A8.
pub fn room_ahead(c: &mut Ctx) {
    if c.call(edge_distances_stub, 0xFFB2_8FC0) {
        return;
    }
    c.a[6] = c.xor(c.a[6], c.a[5]);
    c.a[5] = c.xor(c.a[5], c.a[6]);
    c.a[6] = c.xor(c.a[6], c.a[5]);
    let a8 = c.a[8];
    c.a[4] = c.ld(a8 + 0xF0, 0);
    if c.btst(c.a[4], 4) {
        c.a[5] = c.mov(c.a[6]);
    }
}

/// A babality: the finisher begun (5), the victim's process to
/// babality_victim, 50h frames, the finisher over, the palette back,
/// the victory pose.
pub fn babality_run(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFAC_9F10, 0xFFAC_1570) {
        return;
    }
    super::pstk_call(c, 0xFFAC_1570, 0xFFAC_16A0);
}

pub fn babality_run_b(c: &mut Ctx) {
    c.a[7] = c.movi(0xFFAC_1840);
    if super::call_ptr(c, 0xFF9B_8B20, 0xFFAC_1640) {
        return;
    }
    c.a[0] = c.movi(0x50);
    c.call(super::process::process_sleep, 0xFFAC_1690);
}

pub fn babality_run_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFA2_7C90, 0xFFAC_17E0) || super::call_ptr(c, 0xFFB0_4340, 0xFFAC_1810) {
        return;
    }
    super::jump_ptr(c, 0xFFB5_E460);
}

/// A process-stack call: finisher_begin (5), animation 0 at its start,
/// 20h frames.
pub fn babality_begin(c: &mut Ctx) {
    c.a[1] = c.movi(5);
    if super::call_ptr(c, 0xFFA2_7680, 0xFFAC_16F0) {
        return;
    }
    c.a[9] = c.clr();
    if super::call_ptr(c, 0xFF9B_B240, 0xFFAC_1730) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.call(super::process::process_sleep, 0xFFAC_1780);
}

pub fn babality_begin_b(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFAC_17A0);
}

/// The victim turned baby: sound 8Ch, a misc process (1Eh), 8 frames;
/// no shadow, the baby image of their character (table FFAC1C40; its
/// palette if any) on the floor, 30h frames, sound 8Dh, idle.
pub fn babality_victim(c: &mut Ctx) {
    c.a[0] = c.movi(0x8C);
    if super::call_ptr(c, 0xFFB5_8650, 0xFFAC_1890) {
        return;
    }
    c.a[10] = c.mov(c.a[8]);
    c.a[0] = c.movi(0x1E);
    if super::call_ptr(c, 0xFFB3_B6C0, 0xFFAC_18F0) {
        return;
    }
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFAC_1940);
}

pub fn babality_victim_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_0550, 0xFFAC_1970) {
        return;
    }
    c.a[5] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[5] = c.sll(c.a[5], 6);
    c.a[5] = c.add(c.a[5], 0xFFAC_1C40);
    c.a[6] = c.mov(c.a[5]);
    c.a[5] = c.ld(c.a[5], 1);
    if super::call_ptr(c, 0xFF9B_30E0, 0xFFAC_1A20) {
        return;
    }
    c.a[0] = c.ld(c.a[6] + 0x20, 1);
    if !c.z() && super::call_ptr(c, 0xFF9B_7690, 0xFFAC_1A80) {
        return;
    }
    let v = c.ld(c.a[10] + 0x90, 0);
    let a8 = c.a[8];
    c.st_(a8 + 0x90, 0, v);
    c.a[0] = c.ld(super::sym::FLOOR_Y, 0);
    c.a[1] = c.ld(a8 + 0x130, 0);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    c.a[0] = c.dec(c.a[0], 9);
    c.st_(a8 + 0xB0, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_6660, 0xFFAC_1B70) {
        return;
    }
    c.a[0] = c.movi(0x30);
    c.call(super::process::process_sleep, 0xFFAC_1BC0);
}

pub fn babality_victim_c(c: &mut Ctx) {
    c.a[0] = c.movi(0x8D);
    if super::call_ptr(c, 0xFFB5_8650, 0xFFAC_1C10) {
        return;
    }
    super::jump_ptr(c, 0xFF9B_8550);
}

/// A14 = an approximate distance from dx A7, dy A14: the larger plus
/// half the smaller.
pub fn approx_dist(c: &mut Ctx) {
    c.a[7] = c.abs(c.a[7]);
    c.a[14] = c.abs(c.a[14]);
    c.cmp(c.a[7], c.a[14]);
    if !c.c() {
        let (x, y) = (c.a[7], c.a[14]);
        c.a[7] = c.xor(x, y);
        c.a[14] = c.xor(y, c.a[7]);
        c.a[7] = c.xor(c.a[7], c.a[14]);
    }
    c.a[7] = c.srl(c.a[7], 1);
    c.a[14] = c.add(c.a[14], c.a[7]);
}

/// Video reset, sound slots cleared, the transient processes killed.
pub fn screen_reset(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF80_6050, 0xFF9B_6540) || super::call_ptr(c, 0xFFB5_94D0, 0xFF9B_6570) {
        return;
    }
    process_kill_transient(c)
}
