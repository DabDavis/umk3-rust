//! Special-move input matching: the button and stick histories (rings of
//! 14h longs, code:frame) and the sequence test against a move's input
//! list.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF81_C5B0, input_hist_push),
    f!(0xFF9D_7060, held_buttons_of_a8),
    f!(0xFF9D_6FA0, move_buttons_ok),
    f!(0xFF9C_D0B0, match_input_seq),
    f!(0xFFAB_F7E0, move_dispatch_1),
    f!(0xFF9D_7490, move_1_0),
    f!(0xFF9D_74A0, move_dispatch_1_jmp),
    f!(0xFF9D_72D0, do_move_lk),
    f!(0xFF9D_72B0, do_move_sweep),
    f!(0xFF9D_7230, do_move_uppercut),
    f!(0xFFA9_C540, move_dispatch_3),
    f!(0xFF9F_1F60, pre_liukang_lk_up),
    f!(0xFF9D_6D70, release_check),
    f!(0xFF9D_0660, shang_down),
    f!(0xFF9D_06E0, shangtsung_bl),
    f!(0xFF9D_6EC0, buttons_held_exactly),
    f!(0xFF9E_0FA0, hp_lp_held_exactly),
    f!(0xFF9E_1020, pre_reptile_lpbllk),
    f!(0xFF9F_18A0, pre_scorpion_bffb_lk),
    f!(0xFFAC_9EA0, clear_proc_380),
    f!(0xFFA2_7E80, opp_set_entry_stub),
    f!(0xFFA6_1430, move_begin_action_jmp2),
    f!(0xFFA5_1060, xvel_damp_8b),
    f!(0xFFA5_4820, move_slide),
    f!(0xFFA5_4A60, move_slide_slept),
    f!(0xFFA5_4C70, move_slide_hit),
    f!(0xFFA5_4D10, move_slide_landed),
    f!(0xFFA5_4E40, move_slide_recover),
    f!(0xFFA5_4EF0, move_slide_recover_2),
    f!(0xFFA5_4F80, move_slide_done),
    f!(0xFF9D_4DE0, release_none),
    // (Sindel's air fireball again too soon; Cyrax's bombs let go too soon.)
    f!(0xFF9D_1AD0, release_none),
    f!(0xFF9D_6640, release_none),
    f!(0xFF9D_7300, do_move_hk),
    f!(0xFF9E_0E20, pre_reptile_bb_hplp),
    f!(0xFF9E_0E50, pre_reptile_bb_check),
    f!(0xFF9D_4C40, kano_lk_up),
    f!(0xFFA4_E4D0, move_dispatch_2),
    f!(0xFF9D_7170, do_ermac_bdb_hk),
    f!(0xFF9D_7190, do_reptile_ud_hk),
    f!(0xFF9D_71B0, do_jade_bf_hk),
    f!(0xFF9D_71D0, do_kitana_bbb_hp),
    f!(0xFF9D_71F0, move_babality),
    f!(0xFF9D_7210, do_move_roundhouse),
    f!(0xFF9D_7250, do_move_crouch_lk),
    f!(0xFF9D_7270, do_move_crouch_hk),
    f!(0xFF9D_7290, do_move_crouch_lp),
    f!(0xFF9D_7330, do_stryker_bf_hp),
    f!(0xFF9D_7350, do_kano_df_hplk),
    f!(0xFF9D_7370, do_sonya_leg_grab),
    f!(0xFF9D_7390, do_smoke_uu_rnbl),
    f!(0xFF9D_73B0, do_jax_lk_hold),
    f!(0xFF9D_73D0, do_jax_ff_lplk),
    f!(0xFF9D_73F0, do_kano_df_lplk),
    f!(0xFF9D_7410, do_nightwolf_bbb_hk),
    f!(0xFF9D_7430, do_close_hp_special),
    f!(0xFF9D_7450, do_nightwolf_df_hp),
    f!(0xFF9D_7470, move_1_1),
    f!(0xFF9D_74D0, do_kano_cannonball),
    f!(0xFF9D_74F0, do_sonya_bbd_hk),
    f!(0xFF9D_7510, do_nightwolf_charge),
    f!(0xFF9D_7530, do_jax_ff_hklk),
    f!(0xFF9D_7550, do_subzero_db_lp),
    f!(0xFF9D_7570, do_sindel_bbf_hk),
    f!(0xFF9D_7590, do_kunglao_du),
    f!(0xFF9D_7620, do_kunglao_ud_hk),
    f!(0xFF9D_7640, do_sektor_smoke_ff_lk),
    f!(0xFF9D_7660, do_cyrax_bl_air),
    f!(0xFF9D_7680, do_cyrax_fd_bl),
    f!(0xFF9D_76A0, do_sonya_kitana_207),
    f!(0xFF9D_76C0, do_liukang_lk_hold),
    f!(0xFF9D_76F0, do_liukang_ff_hklk),
    f!(0xFF9D_7720, do_sheeva_du),
    f!(0xFF9D_7750, do_move_slide),
    f!(0xFF9D_7780, do_stryker_ff_hkbl),
    f!(0xFF9D_77B0, do_stryker_fb_lp),
    f!(0xFF9D_77E0, do_kabal_bf_lk),
    f!(0xFF9D_7810, do_sheeva_stomp),
    f!(0xFF9D_7870, do_scorpion_db_hp),
    f!(0xFF9D_78A0, do_reptile_bf_lk),
    f!(0xFF9D_78D0, do_jade_df_lk),
    f!(0xFF9D_7900, do_mileena_ff_lkhp),
    f!(0xFF9D_7930, do_mileena_bbd_hkhp),
    f!(0xFF9D_7960, do_ermac_db_hp),
    f!(0xFF9D_79F0, do_kano_db_hplk),
    f!(0xFF9D_7A10, do_sonya_df_lp),
    f!(0xFF9D_7A30, do_jax_bf_hplplk),
    f!(0xFF9D_7A50, do_jax_ffbb_hplplk),
    f!(0xFF9D_7A70, do_nightwolf_db_lp),
    f!(0xFF9D_7A90, do_subzero_df_hp),
    f!(0xFF9D_7AB0, do_subzero_dbf_hp),
    f!(0xFF9D_7AD0, do_subzero_dfb_hp),
    f!(0xFF9D_7B10, do_sektor_ff_lp),
    f!(0xFF9D_7B30, do_sektor_fdb_hp),
    f!(0xFF9D_7B50, do_cyrax_bb_lk),
    f!(0xFF9D_7B70, do_subzero_iceball),
    f!(0xFF9D_7BA0, do_sindel_df_lk),
    f!(0xFF9D_7BC0, do_kunglao_bf_lp),
    f!(0xFF9D_7BE0, do_cyrax_ff_hk),
    f!(0xFF9D_7C00, do_cyrax_bb_hk),
    f!(0xFF9D_7C20, do_kabal_bb_hp),
    f!(0xFF9D_7C50, do_shang_fbb_lk),
    f!(0xFF9D_7C80, do_shang_bb_hp),
    f!(0xFF9D_7CB0, do_shang_bbf_hp),
    f!(0xFF9D_7CE0, do_shang_bbff_hp),
    f!(0xFF9D_7D10, do_liukang_ff_hplk),
    f!(0xFF9D_7D40, do_liukang_ff_lplk),
    f!(0xFF9D_7D70, do_sheeva_df_hp),
    f!(0xFF9D_7DA0, do_stryker_db_hp),
    f!(0xFF9D_7DD0, do_stryker_db_lp),
    f!(0xFF9D_7E00, do_sindel_ff_lp),
    f!(0xFF9D_7E30, do_kabal_bbb_rn),
    f!(0xFF9D_7E60, do_smoke_bb_lp),
    f!(0xFF9D_7E90, do_kitana_ff_hplp),
    f!(0xFF9D_7EC0, do_jade_bf_lp),
    f!(0xFF9D_7EF0, do_reptile_bb_hplp),
    f!(0xFF9D_7F20, do_reptile_ff_hp),
    f!(0xFF9D_7F50, do_scorpion_bb_lp),
    f!(0xFF9D_7F80, do_jade_bf_hp),
    f!(0xFF9D_7FB0, do_jade_bf_lk),
    f!(0xFF9D_7FE0, do_jade_bbf_lp),
    f!(0xFF9D_8010, do_reptile_ff_hplp),
    f!(0xFF9D_8040, do_mileena_sais),
    f!(0xFF9D_8070, do_csubzero_df_lp),
    f!(0xFF9D_80A0, do_csubzero_db_lk),
    f!(0xFF9D_80D0, do_ermac_db_lp),
    f!(0xFF9D_7990, do_kano_fdf_hklk),
    f!(0xFF9D_8100, move_dispatch_3_jmp),
    f!(0xFF9D_79C0, move_dispatch_2_jmp),
    f!(0xFF9D_4870, release_none_2),
    f!(0xFF9D_A700, pre_nightwolf_ff_lk),
    f!(0xFF9E_02C0, pre_scorpion_db_hp),
    f!(0xFF9F_1C40, pre_kano_df_hplk),
    f!(0xFF9D_5840, subzero_slide_check),
    f!(0xFF9D_5750, subzero_lk),
    f!(0xFF9D_5790, subzero_bl),
    f!(0xFF9D_57D0, subzero_lp),
    f!(0xFFAC_9E70, char_sound_jmp2),
    f!(0xFF9E_0200, pre_jade_bf_hk),
    f!(0xFF9D_FD90, pre_ermac_bdb_hk),
    f!(0xFF9E_09A0, pre_stryker_bf_hp),
    f!(0xFF9E_3C40, pre_sindel_fff_hp),
    f!(0xFF9F_1EF0, pre_sheeva_du_uhplpblhklk),
    f!(0xFF9E_5720, pre_csubzero_db_lk),
    f!(0xFF9E_5590, pre_subzero_db_lp),
    f!(0xFF9E_0010, pre_mileena_bbd_hkhp),
    f!(0xFF9F_1CB0, pre_kabal_bf_lk),
    f!(0xFF9E_0A60, pre_scorpion_bl),
    f!(0xFF9E_05F0, pre_kitana_bbb_hp),
    f!(0xFF9F_00C0, pre_kunglao_fdf_rn),
    f!(0xFF9F_1620, pre_sektor_rnrnrnrn_drn),
    f!(0xFF9E_10F0, pre_smoke_ff_lk),
    f!(0xFF9D_FCB0, ermac_check),
    f!(0xFF9D_FD20, classic_subzero_check),
    f!(0xFF9D_8720, side_proc_alive),
    f!(0xFF9D_1AF0, sindel_hk),
    f!(0xFF9D_6B30, sektor_lk),
    f!(0xFF9D_1390, sonya_lp),
    f!(0xFF9D_11D0, sonya_hk),
    f!(0xFF9D_0CB0, smoke_bl),
    f!(0xFFA5_7130, liukang_hklk_end),
    f!(0xFFA5_71F0, liukang_hklk_end_slept),
    f!(0xFFA5_72E0, liukang_hklk_end_landed),
    f!(0xFF9D_0760, shangtsung_lp),
    f!(0xFF9D_0830, shang_morph_sonya_go),
    f!(0xFF9D_15C0, shang_sonya_check),
    f!(0xFF9D_20A0, kunglao_hk),
    f!(0xFF9D_1F40, kunglao_lp),
    f!(0xFF9D_5350, subzero_hp),
    f!(0xFF9D_55F0, subzero_hp_go),
    f!(0xFF9D_1900, sindel_lk),
    f!(0xFF9D_4890, kano_bl),
    f!(0xFF9D_6660, sektor_lp),
    f!(0xFF9D_68D0, sektor_hp),
    f!(0xFF9D_0A10, kabal_lp),
    f!(0xFF9D_5ED0, cyrax_bl),
    f!(0xFF9D_8B10, shang_morph_kano),
    f!(0xFF9D_8B30, shang_morph_sonya),
    f!(0xFF9D_8B50, shang_morph_jax),
    f!(0xFF9D_8B70, shang_morph_nightwolf),
    f!(0xFF9D_8B90, shang_morph_subzero),
    f!(0xFF9D_8BB0, shang_morph_stryker),
    f!(0xFF9D_8BD0, shang_morph_sindel),
    f!(0xFF9D_8BF0, shang_morph_sektor),
    f!(0xFF9D_8C10, shang_morph_cyrax),
    f!(0xFF9D_8C30, shang_morph_kunglao),
    f!(0xFF9D_8C50, shang_morph_kabal),
    f!(0xFF9D_8C70, shang_morph_sheeva),
    f!(0xFF9D_8C90, shang_morph_liukang),
    f!(0xFF9D_8CD0, shang_morph_kitana),
    f!(0xFF9D_8CF0, shang_morph_jade),
    f!(0xFF9D_8D10, shang_morph_mileena),
    f!(0xFF9D_8D30, shang_morph_scorpion),
    f!(0xFF9D_8D50, shang_morph_reptile),
    f!(0xFF9D_8D70, shang_morph_ermac),
    f!(0xFF9D_8D90, shang_morph_15),
    f!(0xFF9D_FC40, mileena_check),
    f!(0xFF9F_04E0, stage_fatality_check),
    f!(0xFFAC_9F40, move_begin_action_jmp),
    f!(0xFFA2_7F70, stage_fatality),
    f!(0xFFA2_8140, stage_fatality_b),
    f!(0xFFA2_8190, stage_fatality_c),
    f!(0xFFA2_8200, stage_fatality_d),
    f!(0xFFA2_82D0, stage_fatality_e),
    f!(0xFF9F_0F30, pre_shang_rnrnrn_hp_up),
    f!(0xFF9F_1020, pre_dist_mercy),
    f!(0xFF9F_10D0, pre_dist_round_end),
    f!(0xFF9F_1A10, pre_mercy_round_end),
    f!(0xFF9F_1A50, pre_round_end_3),
    f!(0xFF9F_0CB0, pre_mileena_bbbf_lk),
    f!(0xFF9E_5960, pre_subzero_df_lp),
    f!(0xFF9E_0CE0, pre_kitana_ff_hplp),
    f!(0xFF9E_0670, pre_jax_ff_lplk),
    f!(0xFF9E_07E0, pre_smoke_bb_lp),
    f!(0xFF9D_FEB0, pre_mileena_hp_up),
    f!(0xFF9E_7A90, pre_jax_bf_hplplk),
    f!(0xFF9E_E580, pre_shang_bb_hp),
    f!(0xFF9E_0DE0, pre_reptile_ff_hplp),
    f!(0xFF9D_1E20, kunglao_up),
    f!(0xFF9D_47E0, jax_lk_up),
    f!(0xFF9E_01D0, pre_jade_bbf_lp),
    f!(0xFF9D_A4D0, pre_cyrax_bb_lk),
    f!(0xFF9E_03E0, pre_jade_df_lk),
    f!(0xFF9E_F4C0, pre_kabal_bbb_rn),
    f!(0xFF9F_1B10, pre_kano_fdf_hklk),
    f!(0xFF9F_84B0, kombo_cond_df),
    f!(0xFF9D_1690, sonya_grab_check),
];

const FRAME_COUNT: u32 = 0x0105_D800;
const P1_OBJ: u32 = 0x0106_09D0;
const IN0: u32 = 0x0187_FF80;

/// A1 = history (write pointer, then the ring at +20h..+2A0h), A0 = code:
/// store code:frame_count, advance.
pub fn input_hist_push(c: &mut Ctx) {
    c.a[7] = c.mov(c.a[0]);
    c.a[4] = c.ld(FRAME_COUNT, 0);
    c.a[7] = c.sll(c.a[7], 16);
    c.a[7] = c.or(c.a[7], c.a[4]);
    let a1 = c.a[1];
    c.a[0] = c.ld(a1, 1);
    c.a[4] = c.mov(a1);
    c.a[4] = c.add(c.a[4], 0x2A0);
    let a0 = c.a[0];
    c.st_(a0, 1, c.a[7]);
    c.a[0] = a0.wrapping_add(0x20);
    c.cmp(c.a[0], c.a[4]);
    if !c.c() {
        c.a[0] = c.mov(a1);
        c.a[0] = c.add(c.a[0], 0x20);
    }
    c.st_(a1, 1, c.a[0]);
}

/// A2 = the buttons A8's side holds (IN0, active high here).
pub fn held_buttons_of_a8(c: &mut Ctx) {
    c.a[2] = c.ld(IN0, 1);
    c.a[2] = c.not(c.a[2]);
    c.a[3] = c.movi(0x70070);
    c.a[4] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[8], c.a[4]);
    if !c.z() {
        c.a[3] = c.movi(0x707000);
    }
    c.a[2] = c.and(c.a[2], c.a[3]);
}

/// A0/A1 = buttons allowed for P1/P2: Z when A8 holds no other one.
pub fn move_buttons_ok(c: &mut Ctx) {
    held_buttons_of_a8(c);
    c.a[4] = c.ld(P1_OBJ, 1);
    c.cmp(c.a[4], c.a[8]);
    if !c.z() {
        c.a[0] = c.mov(c.a[1]);
    }
    c.a[0] = c.not(c.a[0]);
    c.a[2] = c.and(c.a[2], c.a[0]);
    c.a[2] = c.mov(c.a[2]);
}

/// A11 = the move's input list: time limit (0: no input needed), then
/// codes newest first (below 6: buttons, else stick; the stick codes are
/// for facing right, the list's mirror at +60h words is used when the
/// opponent is on the left), 0-ended. C set when the history ends with
/// them within the limit (and A0/A1 allow the held buttons).
pub fn match_input_seq(c: &mut Ctx) {
    c.push(c.a[8]);
    move_buttons_ok(c);
    if !c.z() {
        return fail(c);
    }
    let f0 = c.fsize(0);
    c.a[9] = c.ld(c.a[11], 0);
    c.a[11] = c.a[11].wrapping_add(f0);
    if c.z() {
        return ok(c);
    }
    c.push(c.a[13]);
    c.a[13] = c.ld(c.a[13] + 0x290, 1);
    super::obj::opp_is_right(c);
    c.a[13] = c.pop();
    c.push(c.st);
    c.a[7] = c.ld(c.a[11], 0);
    c.cmp(c.a[7], 6);
    if c.cc(Cc::Ge) {
        super::input::stick_hist_of_a8(c);
    } else {
        super::input::press_hist_of_a8(c);
    }
    c.popst();
    if !c.c() {
        c.a[11] = c.add(c.a[11], 0x60);
    }
    c.a[10] = c.ld(FRAME_COUNT, 0);
    loop {
        c.a[8] = c.ld(c.a[11], 0);
        c.a[11] = c.a[11].wrapping_add(f0);
        if c.z() {
            break;
        }
        super::input::hist_prev(c);
        c.a[8] = c.sll(c.a[8], 16);
        c.cmpxy(c.a[0], c.a[8]);
        if !c.z() {
            return fail(c);
        }
    }
    c.a[0] = c.zext(c.a[0], 0);
    c.a[10] = c.sub(c.a[10], c.a[0]);
    c.cmp(c.a[10], c.a[9]);
    if c.cc(Cc::Hi) {
        return fail(c);
    }
    ok(c);
}

fn fail(c: &mut Ctx) {
    c.a[8] = c.pop();
    c.setc(false);
}
fn ok(c: &mut Ctx) {
    c.a[8] = c.pop();
    c.setc(true);
}

/// Jump to move_table_1 entry A0.
pub fn move_dispatch_1(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFAB_F840);
    c.a[0] = c.ld(c.a[0], 1);
    let to = c.a[0];
    super::jump_ptr(c, to);
}

pub fn move_1_0(c: &mut Ctx) {
    c.a[0] = c.clr();
    move_dispatch_1(c);
}

pub fn move_dispatch_1_jmp(c: &mut Ctx) {
    move_dispatch_1(c);
}

pub fn do_move_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x11);
    move_dispatch_1(c);
}

pub fn do_move_sweep(c: &mut Ctx) {
    c.a[0] = c.movk(0x12);
    move_dispatch_1(c);
}

pub fn do_move_uppercut(c: &mut Ctx) {
    c.a[0] = c.movk(0x16);
    move_dispatch_1(c);
}

/// JUMP to entry A0 of move_table_3.
pub fn move_dispatch_3(c: &mut Ctx) {
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFA9_C5A0);
    c.a[0] = c.ld(c.a[0], 1);
    super::jump_ptr(c, c.a[0]);
}

/// C = Liu Kang may start the move: the opponent's action is not 600h
/// and LK was pressed under 80h frames ago.
pub fn pre_liukang_lk_up(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFF9F_1F90) {
        return;
    }
    c.cmp(c.a[1], 0x600);
    if c.z() {
        return c.setc(false);
    }
    c.a[0] = c.movi(0x0106_24D0);
    if c.call(super::obj::frames_since_press, 0xFF9F_2020) {
        return;
    }
    c.cmp(c.a[1], 0x80);
    let lo = c.c();
    c.setc(!lo);
}

/// CALLed with a press-frame address (long) and a frame count (word)
/// after the call (popped): pressed more than that many frames ago, the
/// move kind A6 (0-7, else 0) jumps by move_kind_table; else on after
/// the words.
pub fn release_check(c: &mut Ctx) {
    c.a[5] = c.pop();
    let a5 = c.a[5];
    c.a[0] = c.ld(a5, 1);
    c.a[5] = a5.wrapping_add(c.fsize(1));
    let a5 = c.a[5];
    c.a[3] = c.ld(a5, 0);
    c.a[5] = a5.wrapping_add(c.fsize(0));
    if c.call(super::obj::frames_since_press, 0xFF9D_6DE0) {
        return;
    }
    c.cmp(c.a[1], c.a[3]);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.jump = Some(c.a[5]);
        return;
    }
    c.cmp(c.a[6], 7);
    if !c.cc(crate::ctx::Cc::Ls) {
        c.a[6] = c.clr();
    }
    c.a[6] = c.sll(c.a[6], 5);
    c.a[6] = c.add(c.a[6], 0xFF9E_FE10);
    c.a[6] = c.ld(c.a[6], 1);
    c.jump = Some(c.a[6]);
}

/// Shang Tsung's down / block button: unless morphed (shang_sonya_check
/// C: FF9D0830), scan his special table.
pub fn shang_down(c: &mut Ctx) {
    shang_scan(c, 0xFF9D_0680, 0xFF9E_C2A0);
}

pub fn shangtsung_bl(c: &mut Ctx) {
    shang_scan(c, 0xFF9D_0700, 0xFF9E_D520);
}

fn shang_scan(c: &mut Ctx, ret: u32, table: u32) {
    if super::call_ptr(c, 0xFF9D_15C0, ret) {
        return;
    }
    if c.c() {
        return super::jump_ptr(c, 0xFF9D_0830);
    }
    c.a[14] = c.movi(table);
    super::jump_ptr(c, 0xFF9C_CEC0);
}

/// C = A8's held buttons are exactly A0 (p1) or A1 (p2).
pub fn buttons_held_exactly(c: &mut Ctx) {
    c.a[4] = c.ld(0x0106_09D0, 1);
    c.cmp(c.a[8], c.a[4]);
    if !c.z() {
        c.a[0] = c.mov(c.a[1]);
    }
    if c.call(held_buttons_of_a8, 0xFF9D_6F40) {
        return;
    }
    c.cmp(c.a[0], c.a[2]);
    let z = c.z();
    c.setc(z);
}

/// C = exactly HP and LP held.
pub fn hp_lp_held_exactly(c: &mut Ctx) {
    c.a[0] = c.movi(0x1_0010);
    c.a[1] = c.movi(0x10_1000);
    buttons_held_exactly(c);
}

/// C = Reptile's move may start: back held and exactly LP, BL and LK.
pub fn pre_reptile_lpbllk(c: &mut Ctx) {
    if c.call(super::input::stick_back_held, 0xFF9E_1050) {
        return;
    }
    if !c.c() {
        return c.setc(false);
    }
    c.a[0] = c.movi(0x3_0020);
    c.a[1] = c.movi(0x30_2000);
    buttons_held_exactly(c);
}

/// Scorpion's BFFB LK: within 70h, then finisher_precheck.
pub fn pre_scorpion_bffb_lk(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFF9F_18D0) {
        return;
    }
    c.cmp(c.a[3], 0x70);
    if c.cc(crate::ctx::Cc::Hi) {
        return c.setc(false);
    }
    super::jump_ptr(c, 0xFF9F_1900);
}

/// Byte 380h of the process cleared.
pub fn clear_proc_380(c: &mut Ctx) {
    c.a[0] = c.clr();
    let a13 = c.a[13];
    c.stb(a13 + 0x380, c.a[0]);
}

pub fn opp_set_entry_stub(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8B20);
}

pub fn move_begin_action_jmp2(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9D_9280);
}

/// The wanted x speed: xvel less an eighth.
pub fn xvel_damp_8b(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[0] = c.ld(a8 + 0x40, 1);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sra(c.a[1], 3);
    c.a[0] = c.sub(c.a[0], c.a[1]);
    super::jump_ptr(c, 0xFF82_2BA0);
}

/// The slide (action 210h): 8 px/tick at the opponent (Bh for char
/// 15h), up to 1Ch ticks, hitting from tick 8 on. A hit (not blocked):
/// half speed, 3 ticks, stop, wait for the opponent to leave the
/// ground. A miss: stopped, action 613h, 16h ticks. Then the two
/// recovery frames (4 ticks each).
pub fn move_slide(c: &mut Ctx) {
    c.a[1] = c.movi(0x210);
    if super::call_ptr(c, 0xFF9D_9280, 0xFFA5_4870) {
        return;
    }
    c.a[0] = c.movi(0x8_0000);
    let a8 = c.a[8];
    c.a[14] = c.ld(a8 + 0x1F0, 0);
    c.cmp(c.a[14], 0x15);
    if c.z() {
        c.a[0] = c.movi(0xB_0000);
    }
    if super::call_ptr(c, 0xFF9B_47A0, 0xFFA5_4950) {
        return;
    }
    c.a[9] = c.movk(2);
    if super::call_ptr(c, 0xFFA6_13A0, 0xFFA5_4980) {
        return;
    }
    c.a[0] = c.movk(4);
    if c.call(super::anim::anim_set_rate, 0xFFA5_49C0) {
        return;
    }
    c.a[0] = c.movk(6);
    if super::call_ptr(c, 0xFFA6_1490, 0xFFA5_49F0) {
        return;
    }
    c.a[10] = c.movi(0x1C);
    slide_sleep(c);
}

fn slide_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA5_4A60);
}

pub fn move_slide_slept(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA5_4A90) {
        return;
    }
    c.cmp(c.a[10], 0x14);
    if !c.cc(Cc::Hi) {
        c.a[0] = c.movi(0x10);
        if super::call_ptr(c, 0xFFAF_F400, 0xFFA5_4B10) {
            return;
        }
        if c.c() {
            c.b[2] = c.mov(c.b[2]);
            if !c.z() {
                return slide_miss(c);
            }
            c.a[9] = c.movi(0x2_0002);
            if super::call_ptr(c, 0xFF9B_B2C0, 0xFFA5_4BC0) {
                return;
            }
            let a8 = c.a[8];
            c.a[0] = c.ld(a8 + 0x40, 1);
            c.a[0] = c.sra(c.a[0], 1);
            if super::call_ptr(c, 0xFF82_2BA0, 0xFFA5_4C20) {
                return;
            }
            c.a[0] = c.movi(3);
            c.call(super::process::process_sleep, 0xFFA5_4C70);
            return;
        }
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return slide_sleep(c);
    }
    slide_miss(c);
}

fn slide_miss(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_4D50)
        || super::call_ptr(c, 0xFF9B_0310, 0xFFA5_4D80)
        || super::call_ptr(c, 0xFF9B_0190, 0xFFA5_4DB0)
    {
        return;
    }
    c.a[0] = c.movi(0x613);
    let a13 = c.a[13];
    c.st_(a13 + 0x1F0, 0, c.a[0]);
    c.a[0] = c.movi(0x16);
    c.call(super::process::process_sleep, 0xFFA5_4E40);
}

pub fn move_slide_hit(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF82_2B40, 0xFFA5_4CA0) {
        return;
    }
    super::pstk_call(c, 0xFFA5_4CA0, 0xFF9B_0AD0);
}

pub fn move_slide_landed(c: &mut Ctx) {
    move_slide_recover(c);
}

pub fn move_slide_recover(c: &mut Ctx) {
    c.a[9] = c.movi(0x1_0002);
    if super::call_ptr(c, 0xFF9B_B2C0, 0xFFA5_4EA0) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFFA5_4EF0);
}

pub fn move_slide_recover_2(c: &mut Ctx) {
    c.a[9] = c.movk(2);
    if super::call_ptr(c, 0xFF9B_B2C0, 0xFFA5_4F30) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFFA5_4F80);
}

pub fn move_slide_done(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2B60);
    if super::call_ptr(c, 0xFF9B_84A0, 0xFFA5_4FE0) {
        return;
    }
    super::jump_ptr(c, 0xFFA6_13D0);
}

pub fn release_none(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9D_86F0);
}

/// The HK move (10h, move_dispatch_1).
pub fn do_move_hk(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    super::jump_ptr(c, 0xFF9D_74A0);
}

/// C = Reptile's BB HP+LP may start: BL pressed 60h+ frames ago, the
/// opponent not Kahn, under 4 hits, exactly HP and LP held.
pub fn pre_reptile_bb_hplp(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2D70);
    pre_reptile_bb_check(c);
}

pub fn pre_reptile_bb_check(c: &mut Ctx) {
    if c.call(super::obj::frames_since_press, 0xFF9E_0E80) {
        return;
    }
    c.cmp(c.a[1], 0x60);
    if c.c() {
        return c.setc(false);
    }
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x140, 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x1F0, 0);
    c.cmp(c.a[0], 0x19);
    if c.z() {
        return c.setc(false);
    }
    if c.call(super::obj::opp_hit_count, 0xFF9E_0F60) {
        return;
    }
    c.cmp(c.a[0], 4);
    if c.cc(Cc::Ge) {
        return c.setc(false);
    }
    hp_lp_held_exactly(c);
}

/// Kano's LK release: the cannonball (release_check on LK, 50h frames)
/// unless the opponent is in 600h or LK was pressed under 40h frames
/// ago.
pub fn kano_lk_up(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFF9D_4C70) {
        return;
    }
    c.cmp(c.a[1], 0x600);
    if c.z() {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    c.a[0] = c.movi(0x0106_2DB0);
    if c.call(super::obj::frames_since_press, 0xFF9D_4D10) {
        return;
    }
    c.cmp(c.a[1], 0x40);
    if c.c() {
        return super::jump_ptr(c, 0xFF9D_86F0);
    }
    c.a[6] = c.clr();
    c.a[7] = c.movi(0xFF9D_74D0);
    c.push(0xFF9D_4DB0);
    release_check(c);
}

pub fn do_ermac_bdb_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0x1C);
    move_dispatch_1(c);
}

pub fn do_reptile_ud_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0x1B);
    move_dispatch_1(c);
}

pub fn do_jade_bf_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0x1A);
    move_dispatch_1(c);
}

pub fn do_kitana_bbb_hp(c: &mut Ctx) {
    c.a[0] = c.movk(0x19);
    move_dispatch_1(c);
}

pub fn move_babality(c: &mut Ctx) {
    c.a[0] = c.movk(0x18);
    move_dispatch_1(c);
}

pub fn do_move_roundhouse(c: &mut Ctx) {
    c.a[0] = c.movk(0x17);
    move_dispatch_1(c);
}

pub fn do_move_crouch_lk(c: &mut Ctx) {
    c.a[0] = c.movk(0x15);
    move_dispatch_1(c);
}

pub fn do_move_crouch_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0x14);
    move_dispatch_1(c);
}

pub fn do_move_crouch_lp(c: &mut Ctx) {
    c.a[0] = c.movk(0x13);
    move_dispatch_1(c);
}

pub fn do_stryker_bf_hp(c: &mut Ctx) {
    c.a[0] = c.movk(0xB);
    move_dispatch_1(c);
}

pub fn do_kano_df_hplk(c: &mut Ctx) {
    c.a[0] = c.movk(0xA);
    move_dispatch_1(c);
}

pub fn do_sonya_leg_grab(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    move_dispatch_1(c);
}

pub fn do_smoke_uu_rnbl(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    move_dispatch_1(c);
}

pub fn do_jax_lk_hold(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    move_dispatch_1(c);
}

pub fn do_jax_ff_lplk(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    move_dispatch_1(c);
}

pub fn do_kano_df_lplk(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    move_dispatch_1(c);
}

pub fn do_nightwolf_bbb_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    move_dispatch_1(c);
}

pub fn do_close_hp_special(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    move_dispatch_1(c);
}

pub fn do_nightwolf_df_hp(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    move_dispatch_1(c);
}

pub fn move_1_1(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    move_dispatch_1(c);
}

pub fn do_kano_cannonball(c: &mut Ctx) {
    c.a[0] = c.clr();
    move_dispatch_2(c);
}

pub fn do_sonya_bbd_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    move_dispatch_2(c);
}

pub fn do_nightwolf_charge(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    move_dispatch_2(c);
}

pub fn do_jax_ff_hklk(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    move_dispatch_2(c);
}

pub fn do_subzero_db_lp(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    move_dispatch_2(c);
}

pub fn do_sindel_bbf_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    move_dispatch_2(c);
}

pub fn do_kunglao_du(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    move_dispatch_2(c);
}

pub fn do_kunglao_ud_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    move_dispatch_2(c);
}

pub fn do_sektor_smoke_ff_lk(c: &mut Ctx) {
    c.a[0] = c.movk(0x8);
    move_dispatch_2(c);
}

pub fn do_cyrax_bl_air(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    move_dispatch_2(c);
}

pub fn do_cyrax_fd_bl(c: &mut Ctx) {
    c.a[0] = c.movk(0xA);
    move_dispatch_2(c);
}

pub fn do_sonya_kitana_207(c: &mut Ctx) {
    c.a[0] = c.movk(0xC);
    move_dispatch_2(c);
}

pub fn do_liukang_lk_hold(c: &mut Ctx) {
    c.a[0] = c.movi(0xD);
    move_dispatch_2(c);
}

pub fn do_liukang_ff_hklk(c: &mut Ctx) {
    c.a[0] = c.movi(0xE);
    move_dispatch_2(c);
}

pub fn do_sheeva_du(c: &mut Ctx) {
    c.a[0] = c.movi(0xF);
    move_dispatch_2(c);
}

pub fn do_move_slide(c: &mut Ctx) {
    c.a[0] = c.movi(0x10);
    move_dispatch_2(c);
}

pub fn do_stryker_ff_hkbl(c: &mut Ctx) {
    c.a[0] = c.movi(0x11);
    move_dispatch_2(c);
}

pub fn do_stryker_fb_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    move_dispatch_2(c);
}

pub fn do_kabal_bf_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x13);
    move_dispatch_2(c);
}

pub fn do_sheeva_stomp(c: &mut Ctx) {
    c.a[0] = c.movi(0x14);
    move_dispatch_2(c);
}

pub fn do_scorpion_db_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x16);
    move_dispatch_2(c);
}

pub fn do_reptile_bf_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x17);
    move_dispatch_2(c);
}

pub fn do_jade_df_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x18);
    move_dispatch_2(c);
}

pub fn do_mileena_ff_lkhp(c: &mut Ctx) {
    c.a[0] = c.movi(0x19);
    move_dispatch_2(c);
}

pub fn do_mileena_bbd_hkhp(c: &mut Ctx) {
    c.a[0] = c.movi(0x1A);
    move_dispatch_2(c);
}

pub fn do_ermac_db_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x1B);
    move_dispatch_2(c);
}

pub fn do_kano_db_hplk(c: &mut Ctx) {
    c.a[0] = c.clr();
    move_dispatch_3(c);
}

pub fn do_sonya_df_lp(c: &mut Ctx) {
    c.a[0] = c.movk(0x1);
    move_dispatch_3(c);
}

pub fn do_jax_bf_hplplk(c: &mut Ctx) {
    c.a[0] = c.movk(0x2);
    move_dispatch_3(c);
}

pub fn do_jax_ffbb_hplplk(c: &mut Ctx) {
    c.a[0] = c.movk(0x3);
    move_dispatch_3(c);
}

pub fn do_nightwolf_db_lp(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    move_dispatch_3(c);
}

pub fn do_subzero_df_hp(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    move_dispatch_3(c);
}

pub fn do_subzero_dbf_hp(c: &mut Ctx) {
    c.a[0] = c.movk(0x6);
    move_dispatch_3(c);
}

pub fn do_subzero_dfb_hp(c: &mut Ctx) {
    c.a[0] = c.movk(0x7);
    move_dispatch_3(c);
}

pub fn do_sektor_ff_lp(c: &mut Ctx) {
    c.a[0] = c.movk(0x9);
    move_dispatch_3(c);
}

pub fn do_sektor_fdb_hp(c: &mut Ctx) {
    c.a[0] = c.movk(0xA);
    move_dispatch_3(c);
}

pub fn do_cyrax_bb_lk(c: &mut Ctx) {
    c.a[0] = c.movk(0xB);
    move_dispatch_3(c);
}

pub fn do_subzero_iceball(c: &mut Ctx) {
    c.a[0] = c.movi(0xC);
    move_dispatch_3(c);
}

pub fn do_sindel_df_lk(c: &mut Ctx) {
    c.a[0] = c.movk(0xD);
    move_dispatch_3(c);
}

pub fn do_kunglao_bf_lp(c: &mut Ctx) {
    c.a[0] = c.movk(0xE);
    move_dispatch_3(c);
}

pub fn do_cyrax_ff_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0xF);
    move_dispatch_3(c);
}

pub fn do_cyrax_bb_hk(c: &mut Ctx) {
    c.a[0] = c.movk(0x10);
    move_dispatch_3(c);
}

pub fn do_kabal_bb_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x11);
    move_dispatch_3(c);
}

pub fn do_shang_fbb_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x12);
    move_dispatch_3(c);
}

pub fn do_shang_bb_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x13);
    move_dispatch_3(c);
}

pub fn do_shang_bbf_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x14);
    move_dispatch_3(c);
}

pub fn do_shang_bbff_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x15);
    move_dispatch_3(c);
}

pub fn do_liukang_ff_hplk(c: &mut Ctx) {
    c.a[0] = c.movi(0x16);
    move_dispatch_3(c);
}

pub fn do_liukang_ff_lplk(c: &mut Ctx) {
    c.a[0] = c.movi(0x17);
    move_dispatch_3(c);
}

pub fn do_sheeva_df_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x18);
    move_dispatch_3(c);
}

pub fn do_stryker_db_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x19);
    move_dispatch_3(c);
}

pub fn do_stryker_db_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x1A);
    move_dispatch_3(c);
}

pub fn do_sindel_ff_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x1B);
    move_dispatch_3(c);
}

pub fn do_kabal_bbb_rn(c: &mut Ctx) {
    c.a[0] = c.movi(0x1C);
    move_dispatch_3(c);
}

pub fn do_smoke_bb_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x1E);
    move_dispatch_3(c);
}

pub fn do_kitana_ff_hplp(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    move_dispatch_3(c);
}

pub fn do_jade_bf_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x21);
    move_dispatch_3(c);
}

pub fn do_reptile_bb_hplp(c: &mut Ctx) {
    c.a[0] = c.movi(0x22);
    move_dispatch_3(c);
}

pub fn do_reptile_ff_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x23);
    move_dispatch_3(c);
}

pub fn do_scorpion_bb_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x24);
    move_dispatch_3(c);
}

pub fn do_jade_bf_hp(c: &mut Ctx) {
    c.a[0] = c.movi(0x25);
    move_dispatch_3(c);
}

pub fn do_jade_bf_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x26);
    move_dispatch_3(c);
}

pub fn do_jade_bbf_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x27);
    move_dispatch_3(c);
}

pub fn do_reptile_ff_hplp(c: &mut Ctx) {
    c.a[0] = c.movi(0x28);
    move_dispatch_3(c);
}

pub fn do_mileena_sais(c: &mut Ctx) {
    c.a[0] = c.movi(0x29);
    move_dispatch_3(c);
}

pub fn do_csubzero_df_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x2A);
    move_dispatch_3(c);
}

pub fn do_csubzero_db_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x2B);
    move_dispatch_3(c);
}

/// The second move table (1Dh entries; above that, back to FF9CD3D0).
pub fn move_dispatch_2(c: &mut Ctx) {
    c.cmp(c.a[0], 0x1D);
    if c.cc(Cc::Hi) {
        return super::jump_ptr(c, 0xFF9C_D3D0);
    }
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFA4_E590);
    c.a[0] = c.ld(c.a[0], 1);
    super::jump_ptr(c, c.a[0]);
}

pub fn do_ermac_db_lp(c: &mut Ctx) {
    c.a[0] = c.movi(0x2C);
    move_dispatch_3(c);
}

pub fn do_kano_fdf_hklk(c: &mut Ctx) {
    c.a[0] = c.movi(0x1C);
    move_dispatch_2(c);
}

pub fn move_dispatch_3_jmp(c: &mut Ctx) {
    move_dispatch_3(c);
}

pub fn move_dispatch_2_jmp(c: &mut Ctx) {
    move_dispatch_2(c);
}

pub fn release_none_2(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9D_86F0);
}

/// Nightwolf's FF LK: LK pressed at least 20h frames ago.
pub fn pre_nightwolf_ff_lk(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2CB0);
    if c.call(super::obj::frames_since_press, 0xFF9D_A760) {
        return;
    }
    c.cmp(c.a[1], 0x20);
    let lo = c.c();
    c.setc(!lo);
}

/// Scorpion's DB HP: the opponent hit under 5 times and HP pressed at
/// least 50h frames ago.
pub fn pre_scorpion_db_hp(c: &mut Ctx) {
    if c.call(super::obj::opp_hit_count, 0xFF9E_02E0) {
        return;
    }
    c.cmp(c.a[0], 5);
    if c.cc(Cc::Ge) {
        return c.setc(false);
    }
    c.a[0] = c.movi(0x0106_2C50);
    if c.call(super::obj::frames_since_press, 0xFF9E_0380) {
        return;
    }
    c.cmp(c.a[1], 0x50);
    let lo = c.c();
    c.setc(!lo);
}

/// Kano's DF HPLK: not while the opponent's action is 60Ch.
pub fn pre_kano_df_hplk(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFF9F_1C70) {
        return;
    }
    c.cmp(c.a[1], 0x60C);
    let eq = c.z();
    c.setc(!eq);
}

/// CALLed: back + LP BL LK held starts the slide (do_move_slide) in
/// place of the caller's move; else C clear, back to the caller (C as
/// stick_back_held / buttons_held_exactly left it).
pub fn subzero_slide_check(c: &mut Ctx) {
    if c.call(super::input::stick_back_held, 0xFF9D_5870) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[0] = c.movi(0x3_0020);
    c.a[1] = c.movi(0x30_2000);
    if c.call(buttons_held_exactly, 0xFF9D_5910) {
        return;
    }
    if !c.c() {
        return;
    }
    c.a[0] = c.pop();
    c.a[7] = c.movi(0xFF9D_7750);
    super::jump_ptr(c, 0xFF9D_84C0);
}

pub fn subzero_lk(c: &mut Ctx) {
    if c.call(subzero_slide_check, 0xFF9D_5770) {
        return;
    }
    super::jump_ptr(c, 0xFF9D_86F0);
}

pub fn subzero_bl(c: &mut Ctx) {
    if c.call(subzero_slide_check, 0xFF9D_57B0) {
        return;
    }
    super::jump_ptr(c, 0xFF9D_86F0);
}

pub fn subzero_lp(c: &mut Ctx) {
    if c.call(subzero_slide_check, 0xFF9D_57F0) {
        return;
    }
    c.a[14] = c.movi(0xFF9E_52B0);
    super::jump_ptr(c, 0xFF9C_CEC0);
}

pub fn char_sound_jmp2(c: &mut Ctx) {
    super::sound::char_sound(c);
}

/// C = button A0 pressed at least `n` frames ago.
fn pressed_since(c: &mut Ctx, at: u32, ret: u32, n: u32) {
    c.a[0] = c.movi(at);
    if c.call(super::obj::frames_since_press, ret) {
        return;
    }
    c.cmp(c.a[1], n);
    let lo = c.c();
    c.setc(!lo);
}

/// Jade's BF HK: HK pressed at least 80h frames ago.
pub fn pre_jade_bf_hk(c: &mut Ctx) {
    pressed_since(c, 0x0106_2C70, 0xFF9E_0260, 0x80);
}

/// Ermac's BDB HK: the opponent hit at most 4 times, button 1062D50
/// pressed at least 80h frames ago.
pub fn pre_ermac_bdb_hk(c: &mut Ctx) {
    if c.call(super::obj::opp_hit_count, 0xFF9D_FDB0) {
        return;
    }
    c.cmp(c.a[0], 4);
    if c.cc(Cc::Gt) {
        return c.setc(false);
    }
    pressed_since(c, 0x0106_2D50, 0xFF9D_FE50, 0x80);
}

pub fn pre_stryker_bf_hp(c: &mut Ctx) {
    pressed_since(c, 0x0106_2D30, 0xFF9E_0A00, 0x50);
}

/// Sindel's FFF HP: the opponent hit under 3 times and not a boss.
pub fn pre_sindel_fff_hp(c: &mut Ctx) {
    if c.call(super::obj::opp_hit_count, 0xFF9E_3C60) {
        return;
    }
    c.cmp(c.a[0], 3);
    if c.cc(Cc::Ge) {
        return c.setc(false);
    }
    if c.call(super::obj::opp_is_boss, 0xFF9E_3CD0) {
        return;
    }
    let boss = c.c();
    c.setc(!boss);
}

/// Sheeva's stomp: not while the opponent's action is 503h.
pub fn pre_sheeva_du_uhplpblhklk(c: &mut Ctx) {
    if c.call(super::obj::opp_action, 0xFF9F_1F20) {
        return;
    }
    c.cmp(c.a[1], 0x503);
    let eq = c.z();
    c.setc(!eq);
}

/// C clear if the opponent's action is `act` (else as it was, A1 the
/// action); true if ended in ROM.
fn opp_not(c: &mut Ctx, ret: u32, act: u32) -> Option<bool> {
    if c.call(super::obj::opp_action, ret) {
        return None;
    }
    c.cmp(c.a[1], act);
    Some(!c.z())
}

/// Opponent hit under `n` times.
fn hits_under(c: &mut Ctx, ret: u32, n: u32) -> Option<bool> {
    if c.call(super::obj::opp_hit_count, ret) {
        return None;
    }
    c.cmp(c.a[0], n);
    Some(!c.cc(Cc::Ge))
}

/// Button A0 pressed at least `n` frames ago.
fn since(c: &mut Ctx, at: u32, ret: u32, n: u32) -> Option<bool> {
    c.a[0] = c.movi(at);
    if c.call(super::obj::frames_since_press, ret) {
        return None;
    }
    c.cmp(c.a[1], n);
    Some(!c.c())
}

macro_rules! chk {
    ($c:expr, $e:expr) => {
        match $e {
            None => return,
            Some(false) => return $c.setc(false),
            Some(true) => {}
        }
    };
}

/// Classic Sub-Zero's DB LK: not vs 610h, both walls 60h+ away, LK
/// pressed C0h+ ago, the opponent hit under twice.
pub fn pre_csubzero_db_lk(c: &mut Ctx) {
    chk!(c, opp_not(c, 0xFF9E_5750, 0x610));
    if c.call(super::input::opp_wall_dists, 0xFF9E_57C0) {
        return;
    }
    c.cmp(c.a[5], 0x60);
    if c.c() {
        return c.setc(false);
    }
    c.cmp(c.a[6], 0x60);
    if c.c() {
        return c.setc(false);
    }
    chk!(c, since(c, 0x0106_2CF0, 0xFF9E_58A0, 0xC0));
    chk!(c, hits_under(c, 0xFF9E_5900, 2));
    c.setc(true);
}

/// Sub-Zero's DB LP (freeze): the opponent not hit, LP pressed 100h+
/// ago, not vs 610h.
pub fn pre_subzero_db_lp(c: &mut Ctx) {
    chk!(c, hits_under(c, 0xFF9E_55B0, 1));
    chk!(c, since(c, 0x0106_2B20, 0xFF9E_5650, 0x100));
    chk!(c, opp_not(c, 0xFF9E_56C0, 0x610));
    c.setc(true);
}

pub fn pre_mileena_bbd_hkhp(c: &mut Ctx) {
    chk!(c, hits_under(c, 0xFF9E_0030, 3));
    chk!(c, since(c, 0x0106_2CB0, 0xFF9E_00D0, 0x20));
    chk!(c, since(c, 0x0106_2CD0, 0xFF9E_0170, 0x20));
    c.setc(true);
}

/// Kabal's BF LK: the opponent's process 390h at most 1, its action not
/// 60Ch/60Bh/617h/600h/509h.
pub fn pre_kabal_bf_lk(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x170, 1);
    let a0 = c.a[0];
    c.a[0] = c.ld(a0 + 0x390, 0);
    c.cmp(c.a[0], 1);
    if c.cc(Cc::Hi) {
        return c.setc(false);
    }
    chk!(c, opp_not(c, 0xFF9F_1D50, 0x60C));
    for a in [0x60B, 0x617, 0x600] {
        c.cmp(c.a[1], a);
        if c.z() {
            return c.setc(false);
        }
    }
    c.cmp(c.a[1], 0x10D);
    c.cmp(c.a[1], 0x509);
    let eq = c.z();
    c.setc(!eq);
}

/// Scorpion's BL (teleport punch counter?): no boss, A8 A0h+ up, the
/// opponent grounded within 50h both ways, its action not 507h.
pub fn pre_scorpion_bl(c: &mut Ctx) {
    if c.call(super::obj::opp_is_boss, 0xFF9E_0A90) {
        return;
    }
    if c.c() {
        return c.setc(false);
    }
    if c.call(super::obj::height_above_floor, 0xFF9E_0AE0) {
        return;
    }
    c.cmp(c.a[0], 0xA0);
    if c.c() {
        return c.setc(false);
    }
    if c.call(super::obj::opp_grounded, 0xFF9E_0B50) {
        return;
    }
    if !c.c() {
        return c.setc(false);
    }
    if c.call(super::obj::x_distance, 0xFF9E_0BA0) {
        return;
    }
    c.cmp(c.a[3], 0x50);
    if c.cc(Cc::Hi) {
        return c.setc(false);
    }
    if c.call(super::obj::y_distance, 0xFF9E_0C10) {
        return;
    }
    c.cmp(c.a[3], 0x50);
    if c.cc(Cc::Hi) {
        return c.setc(false);
    }
    chk!(c, opp_not(c, 0xFF9E_0C80, 0x507));
    c.setc(true);
}

pub fn pre_kitana_bbb_hp(c: &mut Ctx) {
    chk!(c, hits_under(c, 0xFF9E_0610, 1));
    c.setc(true);
}

pub fn pre_kunglao_fdf_rn(c: &mut Ctx) {
    chk!(c, opp_not(c, 0xFF9F_00F0, 0x62B));
    c.setc(true);
}

/// Sektor's finisher: C0h+ away, then finisher_precheck.
pub fn pre_sektor_rnrnrnrn_drn(c: &mut Ctx) {
    if c.call(super::obj::x_distance, 0xFF9F_1650) {
        return;
    }
    c.cmp(c.a[3], 0xC0);
    if c.c() {
        return c.setc(false);
    }
    super::jump_ptr(c, 0xFF9F_1900);
}

pub fn pre_smoke_ff_lk(c: &mut Ctx) {
    chk!(c, hits_under(c, 0xFF9E_1110, 2));
    chk!(c, opp_not(c, 0xFF9E_1180, 0x616));
    c.setc(true);
}

/// C = Ermac / classic Sub-Zero unlocked.
pub fn ermac_check(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_21F0, 0);
    let z = c.z();
    c.setc(!z);
}

pub fn classic_subzero_check(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2200, 0);
    let z = c.z();
    c.setc(!z);
}

/// C = this side's process 7000800h (any) exists.
pub fn side_proc_alive(c: &mut Ctx) {
    c.a[0] = c.movi(0x0700_0800);
    if c.call(super::misc::side_word, 0xFF9D_8780) {
        return;
    }
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_find, 0xFF9D_87D0) {
        return;
    }
    let z = c.z();
    c.setc(!z);
}

/// match_input_seq on buttons A0/A1 and list A11: Some(matched), None
/// if it ended in ROM.
fn seq(c: &mut Ctx, a0: u32, a1: u32, list: u32, ret: u32) -> Option<bool> {
    c.a[0] = c.movi(a0);
    c.a[1] = c.movi(a1);
    c.a[11] = c.movi(list);
    if c.call(match_input_seq, ret) {
        return None;
    }
    Some(c.c())
}

fn no_move(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9D_86F0);
}

fn start_move(c: &mut Ctx, entry: u32) {
    c.a[7] = c.movi(entry);
    super::jump_ptr(c, 0xFF9D_84C0);
}

fn start_move_flags(c: &mut Ctx, entry: u32) {
    c.a[7] = c.movi(entry);
    super::jump_ptr(c, 0xFF9D_8550);
}

/// Sindel's HK: BBF HK (not on a boss).
pub fn sindel_hk(c: &mut Ctx) {
    match seq(c, 0x40, 0x4000, 0xFF9D_9A60, 0xFF9D_1B80) {
        None => return,
        Some(false) => return no_move(c),
        _ => {}
    }
    if c.call(super::obj::opp_is_boss, 0xFF9D_1BD0) {
        return;
    }
    if c.c() {
        return no_move(c);
    }
    start_move(c, 0xFF9D_7570);
}

/// Sektor's LK: FF LK (the opponent hit under twice, not in 616h).
pub fn sektor_lk(c: &mut Ctx) {
    match seq(c, 0x2_0000, 0x20_0000, 0xFF9D_97F0, 0xFF9D_6BE0) {
        None => return,
        Some(false) => return no_move(c),
        _ => {}
    }
    if c.call(super::obj::opp_hit_count, 0xFF9D_6C20) {
        return;
    }
    c.cmp(c.a[0], 2);
    if c.cc(Cc::Ge) {
        return no_move(c);
    }
    if c.call(super::obj::opp_action, 0xFF9D_6C90) {
        return;
    }
    c.cmp(c.a[1], 0x616);
    if c.z() {
        return no_move(c);
    }
    start_move_flags(c, 0xFF9D_7640);
}

/// Sonya's LP: DF LP, else the leg grab.
pub fn sonya_lp(c: &mut Ctx) {
    match seq(c, 0x1_0000, 0x10_0000, 0xFF9D_9CD0, 0xFF9D_1440) {
        None => return,
        Some(true) => return start_move(c, 0xFF9D_7A10),
        _ => {}
    }
    if super::call_ptr(c, 0xFF9D_1690, 0xFF9D_14C0) {
        return;
    }
    if !c.c() {
        return no_move(c);
    }
    start_move(c, 0xFF9D_7370);
}

/// Sonya's HK: BBD HK (not vs 61Ah).
pub fn sonya_hk(c: &mut Ctx) {
    match seq(c, 0x40, 0x4000, 0xFF9D_9C00, 0xFF9D_1260) {
        None => return,
        Some(false) => return no_move(c),
        _ => {}
    }
    if c.call(super::obj::opp_action, 0xFF9D_12B0) {
        return;
    }
    c.cmp(c.a[1], 0x61A);
    if c.z() {
        return no_move(c);
    }
    start_move(c, 0xFF9D_74F0);
}

/// Smoke's BL: in the air (A0h+ up), the opponent within 58h both ways
/// and B8h+ above the floor, no boss, not in 507h: the air throw; else
/// the special scan (FF9E17C0).
pub fn smoke_bl(c: &mut Ctx) {
    'scan: {
        if c.call(super::obj::height_above_floor, 0xFF9D_0CE0) {
            return;
        }
        c.cmp(c.a[0], 0xA0);
        if c.c() {
            break 'scan;
        }
        if c.call(super::obj::x_distance, 0xFF9D_0D40) {
            return;
        }
        c.cmp(c.a[3], 0x58);
        if c.cc(Cc::Hi) {
            break 'scan;
        }
        if c.call(super::obj::y_distance, 0xFF9D_0DA0) {
            return;
        }
        c.cmp(c.a[3], 0x58);
        if c.cc(Cc::Hi) {
            break 'scan;
        }
        let a10 = c.a[10];
        c.a[2] = c.ld(a10 + 0xB0, 0);
        c.a[0] = c.ld(super::sym::FLOOR_Y, 0);
        c.a[0] = c.sub(c.a[0], c.a[2]);
        c.cmp(c.a[0], 0xB8);
        if c.c() {
            break 'scan;
        }
        if c.call(super::obj::opp_is_boss, 0xFF9D_0E90) {
            return;
        }
        if c.c() {
            break 'scan;
        }
        if c.call(super::obj::opp_action, 0xFF9D_0ED0) {
            return;
        }
        c.cmp(c.a[1], 0x507);
        if c.z() {
            break 'scan;
        }
        return start_move_flags(c, 0xFFAB_6100);
    }
    c.a[14] = c.movi(0xFF9E_17C0);
    super::jump_ptr(c, 0xFF9C_CEC0);
}

/// Liu Kang's bicycle kick ends: action 612h, stopped 14h ticks, falls
/// down, landing animation (alt 3).
pub fn liukang_hklk_end(c: &mut Ctx) {
    c.a[1] = c.movi(0x612);
    let a13 = c.a[13];
    c.st_(a13 + 0x1F0, 0, c.a[1]);
    if c.call(super::obj::fighter_stop, 0xFFA5_71A0) {
        return;
    }
    c.a[0] = c.movi(0x14);
    c.call(super::process::process_sleep, 0xFFA5_71F0);
}

pub fn liukang_hklk_end_slept(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.a[1] = c.clr();
    c.a[2] = c.movi(0xA000);
    c.a[3] = c.movi(0xFFF);
    c.a[6] = c.clr();
    super::pstk_call(c, 0xFFA5_7270, 0xFF9B_41E0);
}

pub fn liukang_hklk_end_landed(c: &mut Ctx) {
    c.a[9] = c.movk(3);
    if c.call(super::obj::char_anim_alt_skip, 0xFFA5_7320) {
        return;
    }
    c.a[0] = c.movk(3);
    super::jump_ptr(c, 0xFF9B_B540);
}

pub fn shangtsung_lp(c: &mut Ctx) {
    shang_scan(c, 0xFF9D_0780, 0xFF9E_D960);
}

/// Shang Tsung morphs into Sonya.
pub fn shang_morph_sonya_go(c: &mut Ctx) {
    start_move(c, 0xFF9D_8B30);
}

/// C = LP BL LK held exactly and down held.
pub fn shang_sonya_check(c: &mut Ctx) {
    c.a[0] = c.movi(0x5_0020);
    c.a[1] = c.movi(0x50_2000);
    if c.call(buttons_held_exactly, 0xFF9D_1640) {
        return;
    }
    if !c.c() {
        return c.setc(false);
    }
    super::input::down_held(c);
}

/// Kung Lao's HK: UD HK in the air (A0h+ up) only.
pub fn kunglao_hk(c: &mut Ctx) {
    match seq(c, 0x40, 0x4000, 0xFF9D_A1B0, 0xFF9D_2130) {
        None => return,
        Some(false) => return no_move(c),
        _ => {}
    }
    if c.call(super::obj::height_above_floor, 0xFF9D_2180) {
        return;
    }
    c.cmp(c.a[0], 0xA0);
    if c.c() {
        return no_move(c);
    }
    start_move_flags(c, 0xFF9D_7620);
}

/// Kung Lao's LP: BF LP (the hat) unless one is out.
pub fn kunglao_lp(c: &mut Ctx) {
    match seq(c, 0x1_0000, 0x10_0000, 0xFF9D_A280, 0xFF9D_1FF0) {
        None => return,
        Some(false) => return no_move(c),
        _ => {}
    }
    if c.call(side_proc_alive, 0xFF9D_2030) {
        return;
    }
    if c.c() {
        return no_move(c);
    }
    start_move(c, 0xFF9D_7BC0);
}

/// Sub-Zero's HP: DF / DBF / DFB HP, unless this side's ice (2040205h)
/// is out on this side.
pub fn subzero_hp(c: &mut Ctx) {
    for (list, ret, entry) in [
        (0xFF9D_9DA0, 0xFF9D_53E0, 0xFF9D_7A90),
        (0xFF9D_9E70, 0xFF9D_54C0, 0xFF9D_7AB0),
        (0xFF9D_9F40, 0xFF9D_55A0, 0xFF9D_7AD0),
    ] {
        match seq(c, 0x10, 0x1000, list, ret) {
            None => return,
            Some(true) => {
                c.a[7] = c.movi(entry);
                return subzero_hp_go(c);
            }
            _ => {}
        }
    }
    no_move(c);
}

pub fn subzero_hp_go(c: &mut Ctx) {
    c.a[0] = c.movi(0x0204_0205);
    if c.call(super::misc::side_word, 0xFF9D_5650) {
        return;
    }
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_find, 0xFF9D_56A0) {
        return;
    }
    if c.z() {
        return super::jump_ptr(c, 0xFF9D_84C0);
    }
    let (a0, a8) = (c.a[0], c.a[8]);
    c.a[0] = c.ld(a0 + 0x230, 0);
    c.a[1] = c.ld(a8 + 0x1C0, 0);
    c.cmp(c.a[1], c.a[0]);
    if c.z() {
        return no_move(c);
    }
    super::jump_ptr(c, 0xFF9D_84C0);
}

/// Sindel's LK: DF LK in the air (B0h+ up), on release.
pub fn sindel_lk(c: &mut Ctx) {
    match seq(c, 0x2_0000, 0x20_0000, 0xFF9D_9B30, 0xFF9D_19B0) {
        None => return,
        Some(false) => return no_move(c),
        _ => {}
    }
    if c.call(super::obj::height_above_floor, 0xFF9D_1A00) {
        return;
    }
    c.cmp(c.a[0], 0xB0);
    if c.c() {
        return no_move(c);
    }
    c.a[6] = c.movk(1);
    c.a[7] = c.movi(0xFF9D_7BA0);
    c.push(0xFF9D_1AA0);
    release_check(c);
}

/// Kano's BL: the air throw (as smoke_bl, the height difference
/// absolute, 50h).
pub fn kano_bl(c: &mut Ctx) {
    if c.call(super::obj::opp_is_boss, 0xFF9D_48C0) {
        return;
    }
    if c.c() {
        return no_move(c);
    }
    if c.call(super::obj::height_above_floor, 0xFF9D_4910) {
        return;
    }
    c.cmp(c.a[0], 0xA0);
    if c.c() {
        return no_move(c);
    }
    if c.call(super::obj::x_distance, 0xFF9D_4980) {
        return;
    }
    c.cmp(c.a[3], 0x50);
    if c.cc(Cc::Hi) {
        return no_move(c);
    }
    if c.call(super::obj::y_distance, 0xFF9D_49F0) {
        return;
    }
    c.cmp(c.a[3], 0x50);
    if c.cc(Cc::Hi) {
        return no_move(c);
    }
    let a10 = c.a[10];
    c.a[2] = c.ld(a10 + 0xB0, 0);
    c.a[0] = c.ld(super::sym::FLOOR_Y, 0);
    c.a[0] = c.sub(c.a[0], c.a[2]);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0xB8);
    if c.c() {
        return no_move(c);
    }
    if c.call(super::obj::opp_action, 0xFF9D_4B10) {
        return;
    }
    c.cmp(c.a[1], 0x507);
    if c.z() {
        return no_move(c);
    }
    start_move_flags(c, 0xFFAB_6100);
}

/// Sektor's LP / HP: FF LP / FDB HP unless his missile (8050705h /
/// 8040704h, this side) is out.
pub fn sektor_lp(c: &mut Ctx) {
    sektor_missile(c, 0x1_0000, 0x10_0000, 0xFF9D_9570, 0xFF9D_6710, 0x0805_0705, 0xFF9D_6770, 0xFF9D_67C0, 0xFF9D_7B10);
}

pub fn sektor_hp(c: &mut Ctx) {
    sektor_missile(c, 0x10, 0x1000, 0xFF9D_9640, 0xFF9D_6960, 0x0804_0704, 0xFF9D_69D0, 0xFF9D_6A20, 0xFF9D_7B30);
}

#[allow(clippy::too_many_arguments)]
fn sektor_missile(c: &mut Ctx, b0: u32, b1: u32, list: u32, r1: u32, id: u32, r2: u32, r3: u32, entry: u32) {
    match seq(c, b0, b1, list, r1) {
        None => return,
        Some(false) => return no_move(c),
        _ => {}
    }
    c.a[0] = c.movi(id);
    if c.call(super::misc::side_word, r2) {
        return;
    }
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::process::process_find, r3) {
        return;
    }
    if !c.z() {
        return no_move(c);
    }
    start_move(c, entry);
}

pub fn kabal_lp(c: &mut Ctx) {
    no_move(c);
}

/// Cyrax's BL: FD BL (the bomb), else the air grab (no boss, the
/// opponent off the ground and rising, or A3 at least 30h: the ROM
/// compares A3 where it computed the height into A2).
pub fn cyrax_bl(c: &mut Ctx) {
    match seq(c, 0x20, 0x2000, 0xFF9D_98C0, 0xFF9D_5F60) {
        None => return,
        Some(true) => return start_move_flags(c, 0xFF9D_7680),
        _ => {}
    }
    match seq(c, 0x20, 0x2000, 0xFF9D_9990, 0xFF9D_6050) {
        None => return,
        Some(false) => return no_move(c),
        _ => {}
    }
    if c.call(super::obj::opp_is_boss, 0xFF9D_60A0) {
        return;
    }
    if c.c() {
        return no_move(c);
    }
    if c.call(super::obj::opp_grounded, 0xFF9D_60F0) {
        return;
    }
    if !c.c() {
        return no_move(c);
    }
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x140, 1);
    let a0 = c.a[0];
    c.a[1] = c.ld(a0 + 0x60, 1);
    if !c.cc(Cc::Mi) {
        c.a[1] = c.ld(a0 + 0xB0, 0);
        c.a[2] = c.ld(a13 + 0x170, 1);
        let a2 = c.a[2];
        c.a[2] = c.ld(a2 + 0x200, 0);
        c.a[2] = c.sub(c.a[2], c.a[1]);
        c.a[2] = c.abs(c.a[2]);
        c.cmp(c.a[3], 0x30);
        if c.c() {
            return no_move(c);
        }
    }
    start_move(c, 0xFF9D_7660);
}

pub fn shang_morph_kano(c: &mut Ctx) {
    c.a[9] = c.clr();
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_sonya(c: &mut Ctx) {
    c.a[9] = c.movk(0x1);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_jax(c: &mut Ctx) {
    c.a[9] = c.movk(0x2);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_nightwolf(c: &mut Ctx) {
    c.a[9] = c.movk(0x3);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_subzero(c: &mut Ctx) {
    c.a[9] = c.movk(0x4);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_stryker(c: &mut Ctx) {
    c.a[9] = c.movk(0x5);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_sindel(c: &mut Ctx) {
    c.a[9] = c.movk(0x6);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_sektor(c: &mut Ctx) {
    c.a[9] = c.movk(0x7);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_cyrax(c: &mut Ctx) {
    c.a[9] = c.movk(0x8);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_kunglao(c: &mut Ctx) {
    c.a[9] = c.movk(0x9);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_kabal(c: &mut Ctx) {
    c.a[9] = c.movk(0xA);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_sheeva(c: &mut Ctx) {
    c.a[9] = c.movk(0xB);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_liukang(c: &mut Ctx) {
    c.a[9] = c.movk(0xD);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_kitana(c: &mut Ctx) {
    c.a[9] = c.movk(0xF);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_jade(c: &mut Ctx) {
    c.a[9] = c.movk(0x10);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_mileena(c: &mut Ctx) {
    c.a[9] = c.movk(0x11);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_scorpion(c: &mut Ctx) {
    c.a[9] = c.movk(0x12);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_reptile(c: &mut Ctx) {
    c.a[9] = c.movk(0x13);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_ermac(c: &mut Ctx) {
    c.a[9] = c.movk(0x14);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn shang_morph_15(c: &mut Ctx) {
    c.a[9] = c.movk(0x15);
    super::jump_ptr(c, 0xFF9D_8DD0);
}

pub fn mileena_check(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_21E0, 0);
    let z = c.z();
    c.setc(!z);
}

/// Stage fatality input: only on the stages with one (0, 0Ch, 7, 0Ah)
/// and facing each other, else FF9F2080.
pub fn stage_fatality_check(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2260, 0);
    let ok = c.z() || [0xC, 7, 0xA].iter().any(|&k| {
        c.cmp(c.a[0], k);
        c.z()
    });
    if !ok {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    if c.call(super::obj::opp_facing_me, 0xFF9F_05F0) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    super::jump_ptr(c, 0xFF9F_0D00);
}

pub fn move_begin_action_jmp(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9D_9280);
}

/// The stage fatality: sounds stop, finisher kind 2, the opponent's
/// process told to fall (EDB00h), then crouch, uppercut, and the
/// uppercut's last frames into FFA27EB0.
pub fn stage_fatality(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9D_92A0, 0xFFA2_7FA0) {
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFFA2_7BC0);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFA2_8020) {
        return;
    }
    c.a[1] = c.movk(2);
    c.st_(0x0106_2130, 0, c.a[1]);
    c.a[0] = c.ld(c.a[13] + 0x170, 1);
    c.a[1] = c.movi(0xEDB00);
    let a = c.a[0] + 0x80;
    c.st_(a, 1, c.a[1]);
    super::pstk_call(c, 0xFFA2_80D0, 0xFF82_04B0);
}

pub fn stage_fatality_b(c: &mut Ctx) {
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFA2_8190);
}

pub fn stage_fatality_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFA2_8190, 0xFF9D_7230);
}

pub fn stage_fatality_d(c: &mut Ctx) {
    c.a[9] = c.movi(0xB);
    if super::call_ptr(c, 0xFF9B_9F90, 0xFFA2_8250) {
        return;
    }
    c.a[0] = c.movk(5);
    super::pstk_call(c, 0xFFA2_8260, 0xFF9B_B540);
}

pub fn stage_fatality_e(c: &mut Ctx) {
    super::jump_ptr(c, 0xFFA2_7EB0);
}

/// None: ended in ROM; Some(false): the check failed (C cleared).
fn chk(c: &mut Ctx, r: Option<bool>) -> Option<()> {
    match r {
        None => None,
        Some(false) => {
            c.setc(false);
            None
        }
        Some(true) => Some(()),
    }
}

/// Shang's morph (RN RN RN HP up): HP held 40h frames, 70h-A0h off, mercy.
pub fn pre_shang_rnrnrn_hp_up(c: &mut Ctx) {
    let r = since(c, 0x0106_2450, 0xFF9F_0F90, 0x40);
    if chk(c, r).is_none() {
        return;
    }
    c.a[5] = c.movi(0x70);
    c.a[6] = c.movi(0xA0);
    pre_dist_mercy(c);
}

/// Distance A5..A6 from the opponent and the given-mercy test passed,
/// the round end state 3.
pub fn pre_dist_mercy(c: &mut Ctx) {
    if dist_between(c, 0xFF9F_1050).is_none() {
        return;
    }
    pre_mercy_round_end(c);
}

/// Distance A5..A6, the round end state 3.
pub fn pre_dist_round_end(c: &mut Ctx) {
    if dist_between(c, 0xFF9F_1100).is_none() {
        return;
    }
    pre_round_end_3(c);
}

fn dist_between(c: &mut Ctx, ret: u32) -> Option<()> {
    if c.call(super::obj::x_distance, ret) {
        return None;
    }
    c.cmp(c.a[3], c.a[5]);
    let near = c.c();
    let far = !near && {
        c.cmp(c.a[3], c.a[6]);
        c.cc(Cc::Hi)
    };
    chk(c, Some(!near && !far))
}

pub fn pre_mercy_round_end(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9F_1AC0, 0xFF9F_1A30) {
        return;
    }
    if !c.c() {
        return c.setc(false);
    }
    pre_round_end_3(c);
}

pub fn pre_round_end_3(c: &mut Ctx) {
    c.a[4] = c.ld(0x0106_22A0, 0);
    c.cmp(c.a[4], 3);
    let eq = c.z();
    c.setc(eq);
}

/// Mileena's BBBF LK: F0h-150h off, round end state 3.
pub fn pre_mileena_bbbf_lk(c: &mut Ctx) {
    c.a[5] = c.movi(0xF0);
    c.a[6] = c.movi(0x150);
    pre_dist_round_end(c);
}

/// Sub-Zero's DF LP (ice shower): opponent hit under 2 times, neither of
/// the side's two processes (2040205h, 7070807h by side) running, the
/// opponent's action not 509h.
pub fn pre_subzero_df_lp(c: &mut Ctx) {
    let r = hits_under(c, 0xFF9E_5980, 2);
    if chk(c, r).is_none() {
        return;
    }
    for (id, r1, r2) in [(0x0204_0205, 0xFF9E_59F0, 0xFF9E_5A70), (0x0707_0807, 0xFF9E_5AF0, 0xFF9E_5B40)] {
        c.a[0] = c.movi(id);
        if super::call_ptr(c, 0xFF9B_8320, r1) {
            return;
        }
        c.a[1] = c.clr();
        c.a[1] = c.not(c.a[1]);
        if super::call_ptr(c, 0xFF96_A170, r2) {
            return;
        }
        if !c.z() {
            return c.setc(false);
        }
    }
    let r = opp_not(c, 0xFF9E_5B90, 0x509);
    if chk(c, r).is_none() {
        return;
    }
    c.setc(true);
}

/// Kitana's FF HPLP: HP+LP held exactly, LP (1062C30) A0h frames ago.
pub fn pre_kitana_ff_hplp(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9E_0FA0, 0xFF9E_0D00) {
        return;
    }
    if !c.c() {
        return c.setc(false);
    }
    let r = since(c, 0x0106_2C30, 0xFF9E_0D80, 0xA0);
    if chk(c, r).is_none() {
        return;
    }
    c.setc(true);
}

/// Jax's FF LPLK: 30h frames, the opponent not in 509h or 600h.
pub fn pre_jax_ff_lplk(c: &mut Ctx) {
    let r = since(c, 0x0106_2CB0, 0xFF9E_06D0, 0x30);
    if chk(c, r).is_none() {
        return;
    }
    let r = opp_not(c, 0xFF9E_0740, 0x509);
    if chk(c, r).is_none() {
        return;
    }
    c.cmp(c.a[1], 0x600);
    let eq = c.z();
    c.setc(!eq);
}

pub fn pre_smoke_bb_lp(c: &mut Ctx) {
    let r = since(c, 0x0106_2CB0, 0xFF9E_0840, 0x30);
    if chk(c, r).is_none() {
        return;
    }
    let r = since(c, 0x0106_2C90, 0xFF9E_08E0, 0x60);
    if chk(c, r).is_none() {
        return;
    }
    let r = hits_under(c, 0xFF9E_0940, 5);
    if chk(c, r).is_none() {
        return;
    }
    c.setc(true);
}

pub fn pre_mileena_hp_up(c: &mut Ctx) {
    let r = since(c, 0x0106_2CB0, 0xFF9D_FF10, 0x20);
    if chk(c, r).is_none() {
        return;
    }
    let r = since(c, 0x0106_2450, 0xFF9D_FFB0, 0x28);
    if chk(c, r).is_none() {
        return;
    }
    c.setc(true);
}

pub fn pre_jax_bf_hplplk(c: &mut Ctx) {
    pressed_since(c, 0x0106_2C10, 0xFF9E_7AF0, 0x80);
}

pub fn pre_shang_bb_hp(c: &mut Ctx) {
    pressed_since(c, 0x0106_2DB0, 0xFF9E_E5E0, 0x38);
}

pub fn pre_reptile_ff_hplp(c: &mut Ctx) {
    c.a[0] = c.movi(0x0106_2D90);
    pre_reptile_bb_check(c);
}

/// Kung Lao's down-up: the sequence (list FF9DA0E0) starts do_kunglao_du.
pub fn kunglao_up(c: &mut Ctx) {
    match seq(c, 0x30070, 0x0030_7000, 0xFF9D_A0E0, 0xFF9D_1ED0) {
        None => (),
        Some(false) => no_move(c),
        Some(true) => start_move(c, 0xFF9D_7590),
    }
}

/// Jax's LK release: held long enough (inline: button, frames) starts
/// do_jax_lk_hold.
pub fn jax_lk_up(c: &mut Ctx) {
    c.a[6] = c.clr();
    c.a[7] = c.movi(0xFF9D_73B0);
    c.push(0xFF9D_4840);
    release_check(c);
}

/// Jade's BBF LP: only against a human (opp_is_human).
pub fn pre_jade_bbf_lp(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_1550);
}

/// Cyrax's net: the opponent hit under 3 times, not in 607h; press
/// slots 1062CB0 30h frames ago or more, 1062BA0 50h.
pub fn pre_cyrax_bb_lk(c: &mut Ctx) {
    chk!(c, hits_under(c, 0xFF9D_A4F0, 3));
    chk!(c, opp_not(c, 0xFF9D_A560, 0x607));
    chk!(c, since(c, 0x0106_2CB0, 0xFF9D_A600, 0x30));
    chk!(c, since(c, 0x0106_2BA0, 0xFF9D_A6A0, 0x50));
    c.setc(true);
}

/// Jade's DF LK: the opponent not in 60Ch, 509h or 600h, hit under 2
/// times; press slot 1062CB0 20h frames ago or more.
pub fn pre_jade_df_lk(c: &mut Ctx) {
    chk!(c, opp_not(c, 0xFF9E_0410, 0x60C));
    c.cmp(c.a[1], 0x509);
    if c.z() {
        return c.setc(false);
    }
    c.cmp(c.a[1], 0x600);
    if c.z() {
        return c.setc(false);
    }
    chk!(c, hits_under(c, 0xFF9E_04F0, 2));
    chk!(c, since(c, 0x0106_2CB0, 0xFF9E_0590, 0x20));
    c.setc(true);
}

/// Kabal's spin (BBB RN): no process 206h or 207h, the opponent hit
/// under 3 times and not in 617h.
pub fn pre_kabal_bbb_rn(c: &mut Ctx) {
    for (id, r) in [(0x206, 0xFF9E_F530), (0x207, 0xFF9E_F5C0)] {
        c.a[1] = c.clr();
        c.a[1] = c.not(c.a[1]);
        c.a[0] = c.movi(id);
        if super::call_ptr(c, 0xFF96_A170, r) {
            return;
        }
        if !c.z() {
            return c.setc(false);
        }
    }
    chk!(c, hits_under(c, 0xFF9E_F600, 3));
    chk!(c, opp_not(c, 0xFF9E_F670, 0x617));
    c.setc(true);
}

/// Kano's FDF HKLK: press slots 1062DB0 40h frames ago or more,
/// 1062CB0 28h.
pub fn pre_kano_fdf_hklk(c: &mut Ctx) {
    chk!(c, since(c, 0x0106_2DB0, 0xFF9F_1B70, 0x40));
    chk!(c, since(c, 0x0106_2CB0, 0xFF9F_1C00, 0x28));
    c.setc(true);
}

/// Kombo condition: down-forward input (seq FF9E6B00, 10h frames).
pub fn kombo_cond_df(c: &mut Ctx) {
    let a = c.a[13] + 0x290;
    c.st_(a, 1, c.a[13]);
    c.a[0] = c.movi(0x10);
    c.a[1] = c.movi(0x1000);
    c.a[11] = c.movi(0xFF9E_6B00);
    super::jump_ptr(c, 0xFF9C_D0B0);
}

/// Sonya's leg grab input: LP+BL... held exactly, the opponent not in
/// 506h/600h, then down held.
pub fn sonya_grab_check(c: &mut Ctx) {
    c.a[0] = c.movi(0x1_0020);
    c.a[1] = c.movi(0x10_2000);
    if super::call_ptr(c, 0xFF9D_6EC0, 0xFF9D_1710) {
        return;
    }
    if !c.c() {
        return super::jump_ptr(c, 0xFF9F_2080);
    }
    if super::call_ptr(c, 0xFF9A_FA50, 0xFF9D_1760) {
        return;
    }
    for k in [0x506, 0x600] {
        c.cmp(c.a[1], k);
        if c.z() {
            return super::jump_ptr(c, 0xFF9F_2080);
        }
    }
    super::jump_ptr(c, 0xFF82_6E50)
}
