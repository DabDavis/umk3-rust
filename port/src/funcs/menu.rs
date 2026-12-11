//! The mode select screen; the fighter picker's slot lookup.

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFA6_14D0, mode_select),
    f!(0xFFA6_3610, mode_slide),
    f!(0xFFA6_3A90, mode_credits_watch),
    f!(0xFFA6_3B20, mode_credits_tick),
    f!(0xFFA6_3B70, mode_credits_redraw),
    f!(0xFFA6_3C40, mode_credits_again),
    f!(0xFFA6_9D60, picker_slot_of),
    f!(0xFFA6_34F0, mode_set_palette),
    f!(0xFFA6_E8E0, team_slot_taken),
    f!(0xFFA6_FCD0, picker_fighter_swap),
    f!(0xFFA6_9A70, team_slot_join),
    f!(0xFFA6_E670, pick_announce),
    f!(0xFFA6_E6C0, pick_announce_wait),
    f!(0xFFA6_E7F0, pick_announce_slept),
    f!(0xFFA6_E8B0, pick_announce_done),
    f!(0xFFA6_72A0, mode_pick_normal),
    f!(0xFFA6_8CF0, portrait_setup),
    f!(0xFFA6_9240, picker_start_teams),
    f!(0xFFA6_3EC0, text_to_list),
    f!(0xFFA6_3FC0, text_to_list_done),
    f!(0xFF9A_E380, mode_boxes_create),
    f!(0xFFA6_AFD0, picker_fighter_proc),
    f!(0xFFA6_B370, picker_fighter_tick),
    f!(0xFFA6_3DB0, mode_text_list),
    f!(0xFFA6_3EB0, mode_text_list_done),
    f!(0xFFA6_3740, mode_pick_shake),
    f!(0xFFA6_9170, picker_start),
    f!(0xFFA6_8620, fighter_select_wait),
    f!(0xFFA6_8640, fighter_select_timer),
    f!(0xFFA6_8710, fighter_select_tick),
    f!(0xFFA6_8A10, fighter_select_done),
    f!(0xFFA6_8BF0, fighter_select_end),
    f!(0xFFA7_27C0, picker_force),
    f!(0xFFA6_DDA0, team_pal_step),
    f!(0xFFA6_DE20, team_pal_step_done),
    f!(0xFFA6_ECC0, picker_sound),
    f!(0xFFA6_37D0, mode_music),
    f!(0xFFA6_3880, mode_music_next),
    f!(0xFFB9_5690, select_mode_nop),
    f!(0xFFA6_D6D0, team_picker_done),
    f!(0xFFA6_83E0, fighter_select_title),
    f!(0xFFA6_8490, fighter_select_titled),
    f!(0xFFA6_85F0, fighter_select_go),
    f!(0xFFA6_DA80, picker_box_image),
    f!(0xFFA6_D5E0, team_picker_normal),
    f!(0xFFA6_4AE0, mode_join_labels),
    f!(0xFFA6_4DC0, mode_join_labels_2),
    f!(0xFFA6_4EB0, mode_join_labels_blink),
    f!(0xFFA6_4F10, mode_join_labels_off),
    f!(0xFFA6_4FD0, mode_join_labels_on),
    f!(0xFFA6_5080, mode_join_labels_loop),
    f!(0xFFA7_4BE0, portrait_anim_proc),
    f!(0xFFA7_4C90, portrait_anim_played),
    f!(0xFF9A_C6A0, continue_screen_build),
    f!(0xFF9A_CEC0, continue_slide_down),
    f!(0xFF9A_CE60, continue_slide_up),
    f!(0xFF9A_D020, continue_slide_hook),
    f!(0xFF9A_CB10, continue_text_pick),
    f!(0xFF9A_D0F0, continue_text_xy),
    f!(0xFF9A_D400, countdown_digit),
    f!(0xFF9A_C860, credits_text_pick),
    f!(0xFF9A_CAC0, credits_text_continue),
    f!(0xFFB9_8870, credits_short_continue),
    f!(0xFF9A_BF60, obj_list1_merge),
    f!(0xFF80_8AD0, start_press_select),
    f!(0xFF9A_C330, wait_credit_change),
    f!(0xFF9A_C3C0, wait_credit_change_b),
    f!(0xFF9A_C410, credits_redraw),
    f!(0xFF9A_C560, credits_redraw_b),
    f!(0xFF9A_A6F0, credits_screen),
    f!(0xFF9A_A960, credits_screen_b),
    f!(0xFF9A_A9D0, credits_screen_c),
    f!(0xFF9A_AE00, credits_screen_p1),
    f!(0xFF9A_AF00, credits_screen_p1_b),
    f!(0xFF9A_B020, credits_screen_p1_c),
    f!(0xFF9A_B040, credits_screen_p2),
    f!(0xFF9A_B140, credits_screen_p2_b),
    f!(0xFF9A_B260, continue_countdown),
    f!(0xFF9A_B280, continue_slide_in),
    f!(0xFF9A_B810, continue_slide_wait),
    f!(0xFF9A_BAD0, continue_count_start),
    f!(0xFF9A_BCA0, continue_count_tick),
    f!(0xFFA6_F370, picker_move_to),
    f!(0xFFA6_BA00, team_picker),
    f!(0xFFA6_BD50, team_picker_boxes),
    f!(0xFFA6_C6A0, team_picker_wait),
    f!(0xFFA6_C760, team_picker_ready),
    f!(0xFFA6_C770, team_picker_input),
    f!(0xFFA6_C7C0, team_picker_input_b),
    f!(0xFFA6_CD30, team_picker_chosen),
    f!(0xFFA6_D330, team_picker_flash_b),
    f!(0xFFA6_D400, team_picker_flash_c),
    f!(0xFFA6_7C20, fighter_select),
    f!(0xFFB9_29D0, mode_select_proc),
    f!(0xFFB9_2A80, mode_select_proc_b),
    f!(0xFFB9_2C80, select_mode_screen),
    f!(0xFFB9_2DD0, select_mode_screen_b),
    f!(0xFFB9_2E60, select_mode_screen_c),
    f!(0xFFB9_2ED0, select_mode_screen_d),
    f!(0xFFB9_3280, select_mode_screen_e),
    f!(0xFFB9_3390, select_mode_screen_f),
    f!(0xFFB9_33E0, select_mode_screen_g),
    f!(0xFFA6_42F0, mode_select_setup),
    f!(0xFFA6_4470, mode_select_setup_b),
    f!(0xFFA6_4570, mode_select_setup_c),
    f!(0xFFA6_4640, mode_select_setup_d),
    f!(0xFFA6_4810, mode_select_setup_e),
    f!(0xFFA6_48E0, mode_select_setup_f),
    f!(0xFFB9_3940, select_mode_price),
    f!(0xFFB9_3B10, select_mode_price_b),
    f!(0xFFB5_E310, team_picker_enter),
    f!(0xFF9C_1350, attract_screen_clear),
    f!(0xFF9C_13E0, attract_screen_clear_b),
    f!(0xFF9C_1450, attract_screen_clear_c),
    f!(0xFF9C_1480, attract_screen_reset),
    f!(0xFF9C_1780, attract_crash_check),
    f!(0xFFB9_2B00, coin_attract_start),
    f!(0xFF9B_FEC0, midway_presents),
    f!(0xFF9B_FFA0, midway_presents_b),
    f!(0xFF9C_0060, midway_presents_c),
    f!(0xFF9C_0130, midway_presents_d),
    f!(0xFF9C_01D0, midway_presents_e),
    f!(0xFF9B_FB10, attract_presents),
    f!(0xFF9B_FB90, attract_presents_b),
    f!(0xFF9B_FCD0, attract_presents_c),
    f!(0xFF9B_FD60, attract_presents_d),
    f!(0xFF9B_FE50, attract_presents_e),
    f!(0xFF9B_F300, attract_advisory),
    f!(0xFF9B_F420, attract_advisory_b),
    f!(0xFF9B_F4F0, attract_advisory_c),
    f!(0xFF9B_F5E0, attract_advisory_d),
    f!(0xFF9C_01F0, midway_presents_show),
    f!(0xFF9C_0360, midway_presents_show_b),
];

/// Game state 14h, then the screen (mode_select_setup, process stack).
pub fn mode_select(c: &mut Ctx) {
    if c.call(super::obj::frame_task_on, 0xFFA6_1500) {
        return;
    }
    c.a[0] = c.movi(0x14);
    c.st_(0x0106_0960, 0, c.a[0]);
    super::pstk_call(c, 0xFFA6_1550, 0xFFA6_42F0);
}

/// Move every object of background list A11 (105DBD0 - 20h A11) A1 in x.
pub fn mode_slide(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[2] = c.movi(0x0105_DBD0);
    c.a[2] = c.sub(c.a[2], c.a[0]);
    c.push(c.a[8]);
    c.a[8] = c.ld(c.a[2], 1);
    loop {
        let a = c.a[8].wrapping_add(0x90);
        c.a[0] = c.ld(a, 0);
        c.a[0] = c.add(c.a[0], c.a[1]);
        c.st_(a, 0, c.a[0]);
        c.a[8] = c.ld(c.a[8], 1);
        if c.z() {
            break;
        }
    }
    c.a[8] = c.pop();
}

const CREDITS_GET: u32 = 0xFFB9_7B20;

/// Every 3 ticks: when the credits change, redraw the credits line.
pub fn mode_credits_watch(c: &mut Ctx) {
    if super::mainmenu::here(c) {
        return super::process::process_die(c);
    }
    if super::call_ptr(c, CREDITS_GET, 0xFFA6_3AC0) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFA6_3B20);
}

pub fn mode_credits_tick(c: &mut Ctx) {
    if super::call_ptr(c, CREDITS_GET, 0xFFA6_3B50) {
        return;
    }
    c.cmp(c.a[10], c.a[0]);
    if c.z() {
        c.a[0] = c.movi(3);
        c.call(super::process::process_sleep, 0xFFA6_3B20);
        return;
    }
    mode_credits_redraw(c);
}

pub fn mode_credits_redraw(c: &mut Ctx) {
    if super::mainmenu::here(c) {
        return super::process::process_die(c);
    }
    c.a[2] = c.movi(0x0105_DC10);
    if c.call(super::objlist::obj_list_free, 0xFFA6_3BD0) {
        return;
    }
    super::pstk_call(c, 0xFFA6_3BD0, 0xFFB9_3450);
}

pub fn mode_credits_again(c: &mut Ctx) {
    mode_credits_watch(c);
}

/// A0 = the picker slot (60h-bit entries from FFA69E80) whose character
/// (+40h) is A0.
pub fn picker_slot_of(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3]);
    c.a[3] = c.clr();
    c.a[3] = c.not(c.a[3]);
    c.a[1] = c.movi(0xFFA6_9E80);
    loop {
        c.a[3] = c.inc(c.a[3], 1);
        let a1 = c.a[1];
        c.a[2] = c.ld(a1.wrapping_add(0x40), 0);
        c.a[1] = c.add(a1, 0x60);
        c.cmp(c.a[2], c.a[0]);
        if c.z() {
            break;
        }
    }
    c.a[0] = c.mov(c.a[3]);
    c.mmfm_sp(&[1, 2, 3]);
}

/// Palette A1 on every object of list A11 (lists before 105DBD0).
pub fn mode_set_palette(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[2] = c.movi(0x0105_DBD0);
    c.a[2] = c.sub(c.a[2], c.a[0]);
    c.pushf(1, c.a[8]);
    c.a[8] = c.ld(c.a[2], 1);
    loop {
        c.a[0] = c.mov(c.a[1]);
        if c.call(super::objfx::obj_set_palette, 0xFFA6_35B0) {
            return;
        }
        c.a[8] = c.ld(c.a[8], 1);
        if c.z() {
            break;
        }
    }
    c.mmfm_sp(&[8]);
}

/// C clear if fighter A1's picker slot is one of the 7 words at A2.
pub fn team_slot_taken(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.mov(c.a[1]);
    if c.call(picker_slot_of, 0xFFA6_E930) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    let mut found = false;
    for _ in 0..7 {
        let a = c.a[2];
        c.a[3] = c.ld(a, 0);
        c.a[2] = a.wrapping_add(c.fsize(0));
        c.cmp(c.a[3], c.a[1]);
        if c.z() {
            found = true;
            break;
        }
    }
    c.setc(!found);
    c.mmfm_sp(&[0, 1]);
}

/// Replace the picker's fighter process (A13+2F0h): its attached object,
/// process and object gone, a new picker_fighter_proc.
pub fn picker_fighter_swap(c: &mut Ctx) {
    use super::process::{process_create, process_kill};
    c.a[5] = c.ld(c.a[13] + 0x2F0, 1);
    c.a[0] = c.ld(c.a[5] + 0xC0, 1);
    c.mmtm_sp(&[0, 8, 13]);
    c.a[8] = c.mov(c.a[0]);
    c.a[13] = c.mov(c.a[5]);
    if c.call(super::obj::delete_attached_obj, 0xFFA6_FD80) {
        return;
    }
    c.mmfm_sp(&[0, 8, 13]);
    c.a[1] = c.mov(c.a[0]);
    c.a[0] = c.ld(c.a[0] + 0x20, 1);
    if c.call(process_kill, 0xFFA6_FE00) {
        return;
    }
    c.a[0] = c.mov(c.a[1]);
    if c.call(super::obj::obj_delete, 0xFFA6_FE40) {
        return;
    }
    c.a[1] = c.movi(1);
    c.a[7] = c.movi(0xFFA6_AFD0);
    if c.call(process_create, 0xFFA6_FEC0) {
        return;
    }
    let (a0, a5) = (c.a[0], c.a[5]);
    c.mvm(a5 + 0x310, a0 + 0x310, 1);
    c.st_(c.a[13] + 0x2F0, 1, a0);
    c.a[0] = c.mov(c.a[5]);
    process_kill(c);
}

/// A team slot (*A5: 1 joins as 3) gets its picker process (A6 at +310h,
/// A4 the byte at +390h).
pub fn team_slot_join(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[5], 0);
    c.cmp(c.a[1], 3);
    if !c.z() {
        c.cmp(c.a[1], 1);
        if !c.z() {
            return;
        }
        c.a[1] = c.movi(3);
    }
    c.st_(c.a[5], 0, c.a[1]);
    if c.call(super::process::process_create_once, 0xFFA6_9B40) {
        return;
    }
    if !c.c() {
        return;
    }
    c.st_(c.a[0] + 0x310, 1, c.a[6]);
    c.stb(c.a[0] + 0x390, c.a[4]);
}

/// The picked fighter's name: after 8 frames, wait for any other
/// announcer (process 108h) to finish, say sound A10+28h, 48 frames.
pub fn pick_announce(c: &mut Ctx) {
    c.a[0] = c.movi(8);
    c.call(super::process::process_sleep, 0xFFA6_E6C0);
}

pub fn pick_announce_wait(c: &mut Ctx) {
    use super::process::{process_find, process_sleep};
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.movi(0x108);
    if c.call(process_find, 0xFFA6_E730) {
        return;
    }
    if !c.z() {
        c.a[0] = c.ld(c.a[0] + 0xE0, 1);
        c.cmp(c.a[0], 0xFFA6_E6C0);
        if !c.z() {
            c.a[0] = c.movi(1);
            c.call(process_sleep, 0xFFA6_E7F0);
            return;
        }
    }
    c.a[10] = c.add(c.a[10], 0x28);
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::sound::sound_call, 0xFFA6_E860) {
        return;
    }
    c.a[0] = c.movi(0x30);
    c.call(process_sleep, 0xFFA6_E8B0);
}

pub fn pick_announce_slept(c: &mut Ctx) {
    pick_announce_wait(c);
}

pub fn pick_announce_done(c: &mut Ctx) {
    super::process::process_die(c);
}

/// Take the credits for player A9's start (continue if its state is 2).
pub fn mode_pick_normal(c: &mut Ctx) {
    if super::mainmenu::free(c) {
        return;
    }
    c.a[0] = c.movi(0x0106_09A0);
    c.a[9] = c.mov(c.a[9]);
    if !c.z() {
        c.a[0] = c.movi(0x0106_1550);
    }
    c.a[0] = c.ld(c.a[0], 0);
    c.a[7] = c.movi(0xFFB9_8D60);
    c.cmp(c.a[0], 2);
    if !c.z() {
        c.a[7] = c.movi(0xFFB9_8B60);
    }
    let to = c.a[7];
    super::call_ptr(c, to, 0xFFA6_73D0);
}

/// Portrait A8 adjusted by the packed nibbles A4: rows dropped (bits
/// 12-15, also stepping the image a row of 180h/150h bits per row), more
/// rows (8-11), a palette offset (4-7) and a colour (0-3).
pub fn portrait_setup(c: &mut Ctx) {
    let a8 = c.a[8];
    c.a[5] = c.mov(c.a[4]);
    if c.z() {
        return;
    }
    c.a[5] = c.zext(c.a[5], 0);
    c.a[5] = c.srl(c.a[5], 0xC);
    if !c.z() {
        c.a[0] = c.ld(a8 + 0x130, 0);
        c.a[0] = c.sub(c.a[0], c.a[5]);
        c.st_(a8 + 0x130, 0, c.a[0]);
        c.a[1] = c.movi(0x180);
        c.a[0] = c.ld(a8 + 0x1A0, 1);
        c.cmp(c.a[0], 0xFFD5_C1C0);
        if !c.z() {
            c.cmp(c.a[0], 0xFFD5_C560);
            if !c.z() {
                c.a[1] = c.movi(0x150);
            }
        }
        c.a[0] = c.ld(a8 + 0x100, 1);
        loop {
            c.a[0] = c.add(c.a[0], c.a[1]);
            c.a[5] = c.a[5].wrapping_sub(1);
            if c.a[5] == 0 {
                break;
            }
        }
        c.st_(a8 + 0x100, 1, c.a[0]);
    }
    c.a[5] = c.mov(c.a[4]);
    if !c.z() {
        c.a[5] = c.sll(c.a[5], 0x14);
        c.a[5] = c.srl(c.a[5], 0x1C);
        if !c.z() {
            c.a[0] = c.ld(a8 + 0x130, 0);
            c.a[0] = c.sub(c.a[0], c.a[5]);
            c.st_(a8 + 0x130, 0, c.a[0]);
        }
    }
    c.a[5] = c.mov(c.a[4]);
    if !c.z() {
        c.a[5] = c.sll(c.a[5], 0x18);
        c.a[5] = c.srl(c.a[5], 0x1C);
        c.st_(a8 + 0xE0, 0, c.a[5]);
        c.a[5] = c.ld(a8 + 0xF0, 0);
        c.a[5] = c.or(c.a[5], 0x40);
        c.st_(a8 + 0xF0, 0, c.a[5]);
    }
    c.a[5] = c.mov(c.a[4]);
    if c.z() {
        return;
    }
    c.a[5] = c.sll(c.a[5], 0x1C);
    c.a[5] = c.srl(c.a[5], 0x1C);
    if c.z() {
        return;
    }
    c.a[5] = c.sll(c.a[5], 8);
    c.a[4] = c.ld(a8 + 0xE0, 0);
    c.a[4] = c.or(c.a[4], c.a[5]);
    c.st_(a8 + 0xE0, 0, c.a[4]);
    c.a[5] = c.ld(a8 + 0xF0, 0);
    c.a[5] = c.or(c.a[5], 0x40);
    c.st_(a8 + 0xF0, 0, c.a[5]);
}

/// Both players' team pickers (team_picker, ids 0Bh/0Ch).
pub fn picker_start_teams(c: &mut Ctx) {
    for (id, tab, st, side, ret) in [(0xB, 0xFFA6_DE50, 0x0106_09A0, 0, 0xFFA6_9320), (0xC, 0xFFA6_DFA0, 0x0106_1550, 1, 0xFFA6_9400)] {
        c.a[7] = c.movi(0xFFA6_BA00);
        c.a[0] = c.movi(id);
        c.a[6] = c.movi(tab);
        c.a[5] = c.movi(st);
        c.a[4] = if side == 0 { c.clr() } else { c.movk(1) };
        if c.call(team_slot_join, ret) {
            return;
        }
    }
}

/// Print A8 (style A) into its own object list: the objects it makes
/// are chained after A10 instead of joining obj_list1.
pub fn text_to_list(c: &mut Ctx) {
    c.a[11] = c.ld(0x0105_DC30, 1);
    super::cpu::mmtm12(c, &[10, 11]);
    c.a[0] = c.clr();
    c.st_(0x0105_DC30, 1, c.a[0]);
    super::pstk_call(c, 0xFFA6_3F50, 0xFFB6_2D70);
}

pub fn text_to_list_done(c: &mut Ctx) {
    super::cpu::mmfm12(c, &[10, 11]);
    c.a[7] = c.ld(0x0105_DC30, 1);
    c.st_(c.a[10], 1, c.a[7]);
    c.st_(0x0105_DC30, 1, c.a[11]);
    super::pstk_ret(c, 0xFFA6_4070);
}

/// Boxes (colour A11, side A1) from the list A0 (w, h, x, y; ends at a
/// negative word), chained from the free object at entry through +20h.
pub fn mode_boxes_create(c: &mut Ctx) {
    c.st_(c.a[13] + 0x290, 0, c.a[1]);
    c.a[9] = c.ld(super::sym::OBJ_FREE, 1);
    c.a[10] = c.mov(c.a[9]);
    loop {
        c.mmtm_sp(&[0, 5, 6]);
        c.a[0] = c.mov(c.a[11]);
        if c.call(super::create::box_obj_create, 0xFF9A_E440) || c.call(super::obj::flags_set_1, 0xFF9A_E470) {
            return;
        }
        c.mmfm_sp(&[0, 5, 6]);
        let a8 = c.a[8];
        c.a[2] = c.ld(c.a[13] + 0x290, 0);
        c.st_(a8 + 0x1C0, 0, c.a[2]);
        let next = |c: &mut Ctx| {
            let a = c.a[0];
            let v = c.ld(a, 0);
            c.a[0] = a.wrapping_add(c.fsize(0));
            v
        };
        c.a[3] = next(c);
        c.st_(a8 + 0x120, 0, c.a[3]);
        c.a[2] = next(c);
        c.st_(a8 + 0x130, 0, c.a[2]);
        c.a[2] = c.sll(c.a[2], 0x10);
        c.a[3] = c.or(c.a[3], c.a[2]);
        c.st_(c.a[9] + 0x20, 1, a8);
        c.st_(a8 + 0x150, 0, c.a[11]);
        c.a[1] = next(c);
        c.st_(a8 + 0x90, 0, c.a[1]);
        c.a[1] = next(c);
        c.st_(a8 + 0xB0, 0, c.a[1]);
        c.pushf(1, c.a[0]);
        if c.call(super::objlist::obj_insert_a8_list1, 0xFF9A_E630) {
            return;
        }
        c.mmfm_sp(&[0]);
        c.a[9] = c.mov(c.a[8]);
        c.a[1] = c.ld(c.a[0], 0);
        if c.flag(crate::ctx::ST_N) {
            break;
        }
    }
}

/// A fighter standing on the select screen (from the picker A13+310h);
/// on side 2 it swaps to the alternate palette while player 1 has the
/// same character.
pub fn picker_fighter_proc(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x310, 1);
    c.a[11] = c.ld(c.a[0] + 0x130, 0);
    c.st_(a13 + 0x20, 0, c.a[11]);
    c.a[10] = c.ld(c.a[0] + 0x140, 0);
    c.a[9] = c.ld(c.a[0] + 0x150, 0);
    c.mmtm_sp(&[0, 1, 2, 9, 10]);
    c.a[9] = c.ld(a13 + 0x310, 1);
    c.a[9] = c.ld(c.a[9] + 0x60, 1);
    c.a[9] = c.ld(c.a[9], 0);
    c.a[1] = c.movi(0x15F);
    if c.call(super::fighter::picker_stance_create, 0xFFA6_B120) {
        return;
    }
    c.mmfm_sp(&[0, 1, 2, 9, 10]);
    c.a[0] = c.mov(c.a[9]);
    c.a[0] = c.add(c.a[0], 0x1000);
    c.st_(c.a[8] + 0xD0, 0, c.a[0]);
    c.st_(c.a[8] + 0x90, 0, c.a[10]);
    c.a[0] = c.ld(c.a[13] + 0x310, 1);
    c.a[0] = c.ld(c.a[0] + 0x40, 1);
    c.cmp(c.a[0], 0x0187_FF80);
    if !c.z() && c.call(super::obj::obj_flip_x, 0xFFA6_B260) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(c.a[13] + 0x190, 1, c.a[0]);
    if c.call(super::input::fighter_stance, 0xFFA6_B2C0) {
        return;
    }
    let (a8, a13) = (c.a[8], c.a[13]);
    c.mvm(a8 + 0xB0, a13 + 0x200, 0);
    if c.call(super::anim::anim_tick, 0xFFA6_B320) {
        return;
    }
    picker_fighter_wait(c);
}

fn picker_fighter_wait(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA6_B370);
}

pub fn picker_fighter_tick(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFFA6_B3A0) {
        return;
    }
    c.a[7] = c.ld(c.a[8] + 0x1C0, 0);
    c.cmp(c.a[7], 2);
    if !c.z() {
        return picker_fighter_wait(c);
    }
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.a[7] = c.ld(c.a[8] + 0x1F0, 0);
    c.a[4] = c.ld(c.a[8] + 0x160, 0);
    if c.btst(c.a[4], 6) {
        c.cmp(c.a[7], c.a[0]);
        if c.z() {
            return picker_fighter_wait(c);
        }
        c.a[4] = c.and(c.a[4], 0xFFFF_FFBF);
        c.st_(c.a[8] + 0x160, 0, c.a[4]);
        c.a[0] = c.movi(0xFFB0_48E0);
    } else {
        c.cmp(c.a[7], c.a[0]);
        if !c.z() {
            return picker_fighter_wait(c);
        }
        c.a[4] = c.or(c.a[4], 0x40);
        c.st_(c.a[8] + 0x160, 0, c.a[4]);
        c.a[0] = c.movi(0xFFB0_4C20);
    }
    if c.call(super::obj::char_long, 0xFFA6_B610) || c.call(super::animcmd::palette_temp, 0xFFA6_B640) {
        return;
    }
    picker_fighter_wait(c);
}

/// text_to_list with text style C.
pub fn mode_text_list(c: &mut Ctx) {
    c.a[11] = c.ld(0x0105_DC30, 1);
    super::cpu::mmtm12(c, &[10, 11]);
    c.a[0] = c.clr();
    c.st_(0x0105_DC30, 1, c.a[0]);
    super::pstk_call(c, 0xFFA6_3E40, 0xFFB6_2FE0);
}

pub fn mode_text_list_done(c: &mut Ctx) {
    text_to_list_done(c);
}

pub fn mode_pick_shake(c: &mut Ctx) {
    c.a[11] = c.movi(0x0008_0008);
    if c.call(super::attack::shake_screen, 0xFFA6_37A0) {
        return;
    }
    super::process::process_die(c);
}

/// Switch on play_mode (2 cases inline).
pub fn picker_start(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(2);
    c.push(0xFFA6_91E0);
    super::misc::switch_inline(c);
}

/// The select screen: wait (3 frames a tick, 140h ticks, 3C0h in play
/// mode) until the four picker processes (0Bh-0Eh) are gone, or force
/// them; then the players' states from their chars (none picked = 0),
/// game state 0Dh, and clear the screen's objects and processes.
pub fn fighter_select_wait(c: &mut Ctx) {
    if c.call(picker_start, 0xFFA6_8640) {
        return;
    }
    fighter_select_timer(c);
}

pub fn fighter_select_timer(c: &mut Ctx) {
    c.a[11] = c.movi(0x140);
    c.a[0] = c.ld(0x0106_2FF0, 0);
    if !c.z() {
        c.a[11] = c.movi(0x3C0);
    }
    fighter_select_sleep(c);
}

fn fighter_select_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFFA6_8710);
}

pub fn fighter_select_tick(c: &mut Ctx) {
    c.a[11] = c.dec(c.a[11], 1);
    if c.z() {
        for (id, r) in [(0xB, 0xFFA6_8900), (0xC, 0xFFA6_8940), (0xD, 0xFFA6_8980), (0xE, 0xFFA6_89C0)] {
            c.a[0] = c.movi(id);
            if c.call(picker_force, r) {
                return;
            }
        }
    } else {
        for (id, r) in [(0xB, 0xFFA6_8780), (0xC, 0xFFA6_87E0), (0xD, 0xFFA6_8840), (0xE, 0xFFA6_88A0)] {
            c.a[0] = c.movi(id);
            if c.call(super::misc::process_find_id, r) {
                return;
            }
            if !c.z() {
                return fighter_select_sleep(c);
            }
        }
    }
    c.a[0] = c.movi(0x1C);
    c.call(super::process::process_sleep, 0xFFA6_8A10);
}

pub fn fighter_select_done(c: &mut Ctx) {
    for (ch, st) in [(0x0106_0A30, 0x0106_09A0), (0x0106_15E0, 0x0106_1550)] {
        c.a[1] = c.movi(1);
        c.a[0] = c.ld(ch, 0);
        if c.cc(crate::ctx::Cc::Mi) {
            c.a[1] = c.clr();
        }
        c.st_(st, 0, c.a[1]);
    }
    c.a[0] = c.movi(0xD);
    c.st_(0x0106_0960, 0, c.a[0]);
    c.a[0] = c.movi(0x20);
    c.call(super::process::process_sleep, 0xFFA6_8BF0);
}

pub fn fighter_select_end(c: &mut Ctx) {
    c.a[0] = c.movi(0x802);
    if c.call(super::misc::obj_kill_id, 0xFFA6_8C40) {
        return;
    }
    c.a[0] = c.movi(0x803);
    if c.call(super::misc::obj_kill_id, 0xFFA6_8C90) {
        return;
    }
    if c.call(super::misc::process_kill_transient, 0xFFA6_8CC0) {
        return;
    }
    super::pstk_ret(c, 0xFFA6_8CE0);
}

/// Picker process A0 still running: make it pick now (FFA6CD30).
pub fn picker_force(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    if c.call(super::misc::process_find_id, 0xFFA7_2810) {
        return;
    }
    if c.z() {
        return;
    }
    c.a[7] = c.movi(0xFFA6_CD30);
    c.call(super::process::process_set_entry, 0xFFA7_2880);
}

/// Process-stack call: A8's palette = A0, 2 frames.
pub fn team_pal_step(c: &mut Ctx) {
    if c.call(super::objfx::obj_set_palette, 0xFFA6_DDD0) {
        return;
    }
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFFA6_DE20);
}

pub fn team_pal_step_done(c: &mut Ctx) {
    super::pstk_ret(c, 0xFFA6_DE40);
}

/// Sound B1 (picker 0Bh) or B2 (the others).
pub fn picker_sound(c: &mut Ctx) {
    c.mmtm_sp(&[0, 3, 4]);
    c.a[0] = c.ld(c.a[13] + 0x20, 0);
    c.cmp(c.a[0], 0xB);
    if !c.z() {
        c.b[1] = c.mov(c.b[2]);
    }
    c.a[0] = c.mov(c.b[1]);
    if c.call(super::sound::sound_call, 0xFFA6_ED80) {
        return;
    }
    c.mmfm_sp(&[0, 3, 4]);
}

/// Mode select music (38h), then one of nine jingles every 100h frames.
pub fn mode_music(c: &mut Ctx) {
    c.a[3] = c.movi(0x38);
    if super::call_ptr(c, 0xFFB5_A110, 0xFFA6_3820) {
        return;
    }
    c.a[10] = c.clr();
    mode_music_wait(c);
}

fn mode_music_wait(c: &mut Ctx) {
    c.a[0] = c.movi(0x100);
    c.call(super::process::process_sleep, 0xFFA6_3880);
}

pub fn mode_music_next(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[10]);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFFA6_3960);
    c.a[0] = c.ld(c.a[0], 0);
    if c.call(super::sound::sound_call, 0xFFA6_3910) {
        return;
    }
    c.a[10] = c.inc(c.a[10], 1);
    c.cmp(c.a[10], 9);
    if c.z() {
        c.a[10] = c.clr();
    }
    mode_music_wait(c);
}

pub fn select_mode_nop(c: &mut Ctx) {
    super::process::process_die(c);
}

/// A team picker finished: picker 0Ch sets p1_state, 0Eh p2_state to 4.
pub fn team_picker_done(c: &mut Ctx) {
    c.a[0] = c.movi(4);
    c.a[1] = c.ld(c.a[13] + 0x20, 0);
    c.cmp(c.a[1], 0xB);
    if !c.z() {
        c.cmp(c.a[1], 0xD);
        if !c.z() {
            c.cmp(c.a[1], 0xC);
            if c.z() {
                c.st_(0x0106_09A0, 0, c.a[0]);
            } else {
                c.cmp(c.a[1], 0xE);
                if c.z() {
                    c.st_(0x0106_1550, 0, c.a[0]);
                }
            }
        }
    }
    super::process::process_die(c);
}

/// The select screen's title (A0), the stage name for stages 0-0Ah, the
/// select music (32h), the pickers, then the wait.
pub fn fighter_select_title(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[0]);
    c.a[9] = c.movi(0x8_00C8);
    super::pstk_call(c, 0xFFA6_8420, 0xFFB6_2D70);
}

pub fn fighter_select_titled(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2260, 0);
    c.cmp(c.a[0], 0xA);
    if !c.cc(crate::ctx::Cc::Hi) {
        c.a[0] = c.sll(c.a[0], 5);
        c.a[0] = c.add(c.a[0], 0xFFA7_4E20);
        c.a[8] = c.ld(c.a[0], 1);
        c.a[9] = c.movi(0xEC_00C8);
    }
    if c.call(super::obj::frame_task_on, 0xFFA6_85A0) {
        return;
    }
    c.a[3] = c.movi(0x32);
    if super::call_ptr(c, 0xFFB5_A110, 0xFFA6_85F0) {
        return;
    }
    fighter_select_go(c);
}

pub fn fighter_select_go(c: &mut Ctx) {
    if c.call(picker_start, 0xFFA6_8610) {
        return;
    }
    fighter_select_timer(c);
}

/// The picker's box image table (by play mode 2 or not), entry A0, into
/// +140h.
pub fn picker_box_image(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFA6_DBA0);
    c.a[14] = c.ld(0x0106_2FF0, 0);
    c.cmp(c.a[14], 2);
    if c.z() {
        c.a[1] = c.movi(0xFFA6_DCA0);
    }
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.a[0] = c.ld(c.a[0], 1);
    let (a, v) = (c.a[13] + 0x140, c.a[0]);
    c.st_(a, 1, v);
}

/// A normal (one fighter) pick: the picker's side state 4.
pub fn team_picker_normal(c: &mut Ctx) {
    c.a[0] = c.movi(4);
    c.a[2] = c.movi(0x0106_09A0);
    c.a[1] = c.ld(c.a[13] + 0x20, 0);
    c.cmp(c.a[1], 0xB);
    if !c.z() {
        c.a[2] = c.movi(0x0106_1550);
    }
    let (a, v) = (c.a[2], c.a[0]);
    c.st_(a, 0, v);
    super::process::process_die(c);
}

/// The mode select's two side labels ("PRESS START"-style lists, by
/// adjustment 12h and who is playing), blinking every 0Ah frames (their
/// list heads 105DB50/105DB30 cleared and restored).
pub fn mode_join_labels(c: &mut Ctx) {
    if super::mainmenu::here(c) {
        return super::process::process_die(c);
    }
    c.a[10] = c.movi(0xFFA6_4110);
    c.a[11] = c.movi(0xFFA6_4248);
    c.a[0] = c.movi(0x12);
    if c.call(super::cmos::adj_get, 0xFFA6_4B90) {
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.z() {
        c.a[0] = c.ld(0x0106_09A0, 0);
        c.cmp(c.a[0], 1);
        if !c.z() {
            c.a[10] = c.movi(0xFFA6_4080);
        }
        c.a[0] = c.ld(0x0106_1550, 0);
        c.cmp(c.a[0], 1);
        if !c.z() {
            c.a[11] = c.movi(0xFFA6_41B8);
        }
    }
    let v = c.a[11];
    c.push(v);
    c.a[8] = c.mov(c.a[10]);
    c.a[9] = c.movi(0xCD_0050);
    c.a[10] = c.movi(0x0105_DB50);
    super::pstk_call(c, 0xFFA6_4D50, 0xFFA6_3DB0);
}

pub fn mode_join_labels_2(c: &mut Ctx) {
    c.mmfm_sp(&[8]);
    c.a[9] = c.movi(0xCD_013C);
    c.a[10] = c.movi(0x0105_DB30);
    super::pstk_call(c, 0xFFA6_4E40, 0xFFA6_3DB0);
}

pub fn mode_join_labels_blink(c: &mut Ctx) {
    c.a[10] = c.ld(0x0105_DB50, 1);
    c.a[11] = c.ld(0x0105_DB30, 1);
    mode_join_labels_off(c);
}

pub fn mode_join_labels_off(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_DB50, 1, c.a[0]);
    c.st_(0x0105_DB30, 1, c.a[0]);
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFA6_4FD0);
}

pub fn mode_join_labels_on(c: &mut Ctx) {
    c.st_(0x0105_DB50, 1, c.a[10]);
    c.st_(0x0105_DB30, 1, c.a[11]);
    c.a[0] = c.movi(0xA);
    c.call(super::process::process_sleep, 0xFFA6_5080);
}

pub fn mode_join_labels_loop(c: &mut Ctx) {
    mode_join_labels_off(c);
}

/// Process: animation FFA74CC0 (5 ticks a frame), then idle.
pub fn portrait_anim_proc(c: &mut Ctx) {
    c.a[9] = c.movi(0xFFA7_4CC0);
    c.a[0] = c.movk(5);
    super::pstk_call(c, 0xFFA7_4C20, 0xFF9B_BDE0);
}

pub fn portrait_anim_played(c: &mut Ctx) {
    super::process::process_idle(c);
}

/// The continue box (FFD7C370, list 1) on the side that is not playing,
/// its countdown digit at 9 (kept at 230h). Registers kept.
pub fn continue_screen_build(c: &mut Ctx) {
    const R: [usize; 7] = [0, 1, 5, 8, 9, 10, 11];
    c.mmtm_sp(&R);
    c.a[5] = c.movi(0xFFD7_C370);
    if c.call(super::create::obj_create, 0xFF9A_C720) {
        return;
    }
    c.a[0] = c.movk(2);
    let a8 = c.a[8];
    c.st_(a8 + 0xD0, 0, c.a[0]);
    if c.call(continue_text_xy, 0xFF9A_C770)
        || c.call(super::obj::obj_set_xy, 0xFF9A_C7A0)
        || c.call(super::objlist::obj_insert_a8_list1, 0xFF9A_C7D0)
    {
        return;
    }
    c.a[9] = c.mov(c.a[8]);
    c.a[11] = c.movk(9);
    if c.call(countdown_digit, 0xFF9A_C810) {
        return;
    }
    let (a13, a8) = (c.a[13], c.a[8]);
    c.st_(a13 + 0x230, 1, a8);
    c.mmfm_sp(&R);
}

/// The list from A0 jumps up C0h and slides down 3 px/tick (up: down
/// C0h, sliding up): each object y + A1, yvel A2,
/// flags bit 0 cleared.
pub fn continue_slide_down(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFFF_FF40);
    c.a[2] = c.movi(0x30000);
    slide_list(c);
}

pub fn continue_slide_up(c: &mut Ctx) {
    c.a[1] = c.movi(0xC0);
    c.a[2] = c.movi(0xFFFD_0000);
    slide_list(c);
}

fn slide_list(c: &mut Ctx) {
    loop {
        let a0 = c.a[0];
        c.a[3] = c.ld(a0 + 0xB0, 0);
        c.a[3] = c.add(c.a[3], c.a[1]);
        c.st_(a0 + 0xB0, 0, c.a[3]);
        c.st_(a0 + 0x60, 1, c.a[2]);
        c.a[3] = c.ld(a0 + 0x160, 0);
        c.a[3] = c.and(c.a[3], 0xFFFF_FFFE);
        c.st_(a0 + 0x160, 0, c.a[3]);
        c.a[0] = c.ld(a0, 1);
        if c.z() {
            return;
        }
    }
}

/// Frame hook: count 1062450 down; at 0 freeze (1062170).
pub fn continue_slide_hook(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2450, 0);
    c.a[0] = c.dec(c.a[0], 1);
    c.st_(0x0106_2450, 0, c.a[0]);
    if c.z() {
        c.a[0] = c.movk(1);
        c.st_(0x0106_2170, 0, c.a[0]);
    }
}

/// A8 = the continue text: FF9ADB80 without enough credits to continue,
/// else FF9ACDB0 for a 1-credit continue, FF9ACCD0 (and the price in
/// 1062240) otherwise.
pub fn continue_text_pick(c: &mut Ctx) {
    if c.call(credits_short_continue, 0xFF9A_CB40) {
        return;
    }
    if !c.c() {
        c.a[8] = c.movi(0xFF9A_DB80);
        return;
    }
    c.a[0] = c.movi(0xC);
    if c.call(super::cmos::adj_get, 0xFF9A_CBC0) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_CDB0);
    c.cmp(c.a[0], 1);
    if !c.z() {
        c.st_(0x0106_2240, 1, c.a[0]);
        c.a[8] = c.movi(0xFF9A_CCD0);
    }
}

/// A4 = the continue box place: E00068 when p1 is out (state 2), else
/// E00128.
pub fn continue_text_xy(c: &mut Ctx) {
    c.a[4] = c.movi(0x00E0_0068);
    c.a[0] = c.ld(0x0106_09A0, 0);
    c.cmp(c.a[0], 2);
    if !c.z() {
        c.a[4] = c.movi(0x00E0_0128);
    }
}

/// A8 shows countdown digit A11 (images FFB643D0).
pub fn countdown_digit(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[11]);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFB6_43D0);
    let a0 = c.a[0];
    c.a[1] = c.ld(a0, 1);
    c.call(super::image::obj_set_image_keep, 0xFF9A_D490);
}

/// Text block load, A8 = FF9ADA60, then case A0 of table FF9AC950.
pub fn credits_text_pick(c: &mut Ctx) {
    let a0 = c.a[0];
    c.push(a0);
    if c.call(super::text::text_block_load, 0xFF9A_C8A0) {
        return;
    }
    c.a[8] = c.movi(0xFF9A_DA60);
    c.a[14] = c.pop();
    c.a[14] = c.sll(c.a[14], 5);
    c.a[14] = c.add(c.a[14], 0xFF9A_C950);
    c.a[14] = c.ld(c.a[14], 1);
    super::jump_ptr(c, c.a[14]);
}

pub fn credits_text_continue(c: &mut Ctx) {
    if c.call(continue_text_pick, 0xFF9A_CAE0) {
        return;
    }
    c.call(continue_screen_build, 0xFF9A_CB00);
}

/// C = enough credits to continue (free play: adj 12h, Z clear; else
/// credits >= adj Ch, the continue price).
pub fn credits_short_continue(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1]);
    c.a[0] = c.movi(0x12);
    if c.call(super::cmos::adj_get, 0xFFB9_88E0) {
        return;
    }
    c.a[0] = c.mov(c.a[0]);
    if c.z() {
        if c.call(super::misc::credits_get, 0xFFB9_8920) {
            return;
        }
        c.a[1] = c.mov(c.a[0]);
        c.cmp(c.a[0], 1);
        if !c.c() {
            c.a[0] = c.movi(0xC);
            if c.call(super::cmos::adj_get, 0xFFB9_89B0) {
                return;
            }
            c.cmp(c.a[1], c.a[0]);
        }
    }
    c.mmfm_sp(&[0, 1]);
}

/// obj_list1 appended to obj_list0, then the whole list slides up.
pub fn obj_list1_merge(c: &mut Ctx) {
    c.a[0] = c.movi(0x0105_DC30);
    c.a[1] = c.movi(0x0105_DC10);
    if c.call(super::objlist::obj_list_append, 0xFF9A_BFF0) {
        return;
    }
    c.a[0] = c.ld(0x0105_DC10, 1);
    continue_slide_up(c);
}

pub fn start_press_select(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF80_8C00);
}

const OBJ_LIST0: u32 = 0x0105_DC10;
const OBJ_LIST1: u32 = 0x0105_DC30;

/// Every 3 frames till the credit count changes, then the credits line
/// redrawn (old list 1 freed; the new objects, z 14h, become list 1).
pub fn wait_credit_change(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_7B20, 0xFF9A_C360) {
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    credit_sleep(c);
}

fn credit_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(3);
    c.call(super::process::process_sleep, 0xFF9A_C3C0);
}

pub fn wait_credit_change_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_7B20, 0xFF9A_C3F0) {
        return;
    }
    c.cmp(c.a[10], c.a[0]);
    if c.z() {
        return credit_sleep(c);
    }
    credits_redraw(c);
}

pub fn credits_redraw(c: &mut Ctx) {
    c.a[1] = c.ld(OBJ_LIST0, 1);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[1]);
    c.wl(a, v);
    c.a[0] = c.clr();
    c.st_(OBJ_LIST0, 1, c.a[0]);
    c.a[2] = c.movi(OBJ_LIST1);
    if super::call_ptr(c, 0xFF9B_6EB0, 0xFF9A_C4F0) {
        return;
    }
    super::pstk_call(c, 0xFF9A_C4F0, 0xFFB9_3450);
}

pub fn credits_redraw_b(c: &mut Ctx) {
    let a12 = c.a[12];
    c.a[1] = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[4] = c.movk(0x14);
    c.a[0] = c.ld(OBJ_LIST0, 1);
    c.a[2] = c.mov(c.a[0]);
    loop {
        let a = c.a[0] + 0xB0;
        c.st_(a, 0, c.a[4]);
        c.a[0] = c.ld(c.a[0], 1);
        if c.z() {
            break;
        }
    }
    c.mvm(OBJ_LIST0, OBJ_LIST1, 1);
    c.st_(OBJ_LIST0, 1, c.a[1]);
    wait_credit_change(c);
}

const P1_STATE: u32 = 0x0106_09A0;
const P2_STATE: u32 = 0x0106_1550;

/// The continue screen (a process-stack call; eq_either finds no side
/// in state 2: straight back): game state 3, the loser's match wins cleared, the
/// screen cleared, the stage background, credit prices from adjustment
/// 0Bh, each waiting side's text, the panels slide in, then a 9..0
/// countdown (faster with a button held) that restarts on a credit.
pub fn credits_screen(c: &mut Ctx) {
    if super::mainmenu::next_match(c) {
        return;
    }
    c.a[0] = c.ld(P1_STATE, 0);
    c.a[1] = c.ld(P2_STATE, 0);
    c.a[2] = c.movi(2);
    if super::call_ptr(c, 0xFF9B_2330, 0xFF9A_A7A0) {
        return;
    }
    if !c.z() {
        return super::pstk_ret(c, 0xFF9A_BF50);
    }
    c.a[0] = c.movk(3);
    c.st_(0x0106_0960, 0, c.a[0]);
    c.a[6] = c.movi(0x0106_22F0);
    c.a[0] = c.ld(P1_STATE, 0);
    c.cmp(c.a[0], 2);
    if !c.z() {
        c.a[6] = c.movi(0x0106_2300);
    }
    c.a[0] = c.clr();
    let a6 = c.a[6];
    c.st_(a6, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_6570, 0xFF9A_A910) {
        return;
    }
    c.a[0] = c.movi(4);
    c.call(super::process::process_sleep, 0xFF9A_A960);
}

pub fn credits_screen_b(c: &mut Ctx) {
    super::pstk_call(c, 0xFF9A_A960, 0xFF9B_1D20);
}

pub fn credits_screen_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF96_6600, 0xFF9A_AA00) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(super::sym::P1_OBJ, 1, c.a[0]);
    c.st_(super::sym::P2_OBJ, 1, c.a[0]);
    c.st_(0x0105_F350, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_2E10, 0xFF9A_AAD0) {
        return;
    }
    c.a[0] = c.movi(0xFF95_0D50);
    if super::call_ptr(c, 0xFF94_80F0, 0xFF9A_AB30) || super::call_ptr(c, 0xFF94_7A90, 0xFF9A_AB60) {
        return;
    }
    c.a[0] = c.movi(0xB);
    if super::call_ptr(c, 0xFFB9_0B90, 0xFF9A_ABB0) {
        return;
    }
    c.st_(0x0106_2240, 1, c.a[0]);
    for a in [0x0106_3180, 0x0106_31A0, 0x0106_31C0] {
        c.a[0] = c.sll(c.a[0], 1);
        c.st_(a, 1, c.a[0]);
    }
    c.a[8] = c.movi(0xFF9A_C040);
    c.a[9] = c.movi(0x00A7_0065);
    c.a[0] = c.ld(P1_STATE, 0);
    c.cmp(c.a[0], 2);
    if c.z() {
        c.a[9] = c.movi(0x00A7_0128);
    }
    super::pstk_call(c, 0xFF9A_AD90, 0xFFB6_2FE0);
}

/// Player 1 out (state 2): their text block and credits line.
pub fn credits_screen_p1(c: &mut Ctx) {
    c.a[0] = c.ld(P1_STATE, 0);
    c.cmp(c.a[0], 2);
    if !c.z() {
        return credits_screen_p2(c);
    }
    c.a[8] = c.movi(0xFF9A_D770);
    super::pstk_call(c, 0xFF9A_AE90, 0xFFB7_1690);
}

pub fn credits_screen_p1_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_D990);
    c.a[0] = c.ld(P1_STATE, 0);
    if c.call(credits_text_pick, 0xFF9A_AF80) {
        return;
    }
    c.a[9] = c.movi(0x00B6_0065);
    super::pstk_call(c, 0xFF9A_AFB0, 0xFFB6_2D70);
}

pub fn credits_screen_p1_c(c: &mut Ctx) {
    if c.call(obj_list1_merge, 0xFF9A_B040) {
        return;
    }
    credits_screen_p2(c);
}

pub fn credits_screen_p2(c: &mut Ctx) {
    c.a[0] = c.ld(P2_STATE, 0);
    c.cmp(c.a[0], 2);
    if !c.z() {
        return continue_slide_in(c);
    }
    c.a[8] = c.movi(0xFF9A_D880);
    super::pstk_call(c, 0xFF9A_B0D0, 0xFFB7_1690);
}

pub fn credits_screen_p2_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9A_D990);
    c.a[0] = c.ld(P2_STATE, 0);
    if c.call(credits_text_pick, 0xFF9A_B1C0) {
        return;
    }
    c.a[9] = c.movi(0x00B6_0128);
    super::pstk_call(c, 0xFF9A_B1F0, 0xFFB6_2D70);
}

pub fn continue_countdown(c: &mut Ctx) {
    if c.call(obj_list1_merge, 0xFF9A_B280) {
        return;
    }
    continue_slide_in(c);
}

/// Split list `head` at the first object with z 64h: the rest go to `to`.
fn split_at_z64(c: &mut Ctx, head: u32, to: u32) {
    c.a[0] = c.movi(head);
    loop {
        c.a[1] = c.mov(c.a[0]);
        c.a[0] = c.ld(c.a[0], 1);
        c.a[14] = c.ld(c.a[0] + 0xC0, 1);
        c.cmp(c.a[14], 0x64);
        if c.z() {
            break;
        }
    }
    c.a[14] = c.clr();
    let a1 = c.a[1];
    c.st_(a1, 1, c.a[14]);
    c.st_(to, 1, c.a[0]);
}

/// A palette cycle, the panels (lists 105DBF0/105DBB0 down, 105DBD0/
/// 105DB90 up) sliding in on the frame hook, the sound; then waits.
pub fn continue_slide_in(c: &mut Ctx) {
    c.a[11] = c.movi(0xFF9A_D590);
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9B_77F0);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFF9A_B330) {
        return;
    }
    split_at_z64(c, 0x0105_DBF0, 0x0105_DBB0);
    split_at_z64(c, 0x0105_DBD0, 0x0105_DB90);
    for (l, f, r) in [
        (0x0105_DBF0, continue_slide_down as fn(&mut Ctx), 0xFF9A_B560),
        (0x0105_DBB0, continue_slide_down, 0xFF9A_B5B0),
        (0x0105_DBD0, continue_slide_up, 0xFF9A_B600),
        (0x0105_DB90, continue_slide_up, 0xFF9A_B650),
    ] {
        c.a[0] = c.ld(l, 1);
        if c.call(f, r) {
            return;
        }
    }
    c.a[0] = c.movi(0x41);
    c.st_(0x0106_2450, 0, c.a[0]);
    c.a[0] = c.movi(0xFF9A_D020);
    c.st_(0x0105_D850, 1, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0106_2170, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_26A0, 0xFF9A_B770) {
        return;
    }
    c.a[0] = c.movi(3);
    if super::call_ptr(c, 0xFFB5_8650, 0xFF9A_B7C0) {
        return;
    }
    slide_sleep(c);
}

fn slide_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFF9A_B810);
}

/// Till the slide is done (1062170): sound 4, the lower lists freed, a
/// shake, the credits line process, 20h frames.
pub fn continue_slide_wait(c: &mut Ctx) {
    c.a[0] = c.ld(0x0106_2170, 0);
    if c.z() {
        return slide_sleep(c);
    }
    c.a[0] = c.movi(4);
    if super::call_ptr(c, 0xFFB5_8650, 0xFF9A_B8A0) {
        return;
    }
    c.a[0] = c.movk(1);
    c.st_(0x0106_2160, 0, c.a[0]);
    c.a[2] = c.movi(0x0105_DBB0);
    if super::call_ptr(c, 0xFF9B_6EB0, 0xFF9A_B940) {
        return;
    }
    c.a[2] = c.movi(0x0105_DB90);
    if super::call_ptr(c, 0xFF9B_6EB0, 0xFF9A_B9A0) {
        return;
    }
    c.a[11] = c.movi(0x30005);
    if super::call_ptr(c, 0xFFB5_3F20, 0xFF9A_BA00) {
        return;
    }
    c.a[1] = c.movi(0xF);
    c.a[7] = c.movi(0xFF9A_C410);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFF9A_BA80) {
        return;
    }
    c.a[0] = c.movi(0x20);
    c.call(super::process::process_sleep, 0xFF9A_BAD0);
}

/// Music 38h, 3 restarts allowed (1E0h).
pub fn continue_count_start(c: &mut Ctx) {
    c.a[3] = c.movi(0x38);
    if super::call_ptr(c, 0xFFB5_A110, 0xFF9A_BB20) {
        return;
    }
    c.a[0] = c.movk(3);
    let a = c.a[13] + 0x1E0;
    c.st_(a, 0, c.a[0]);
    count_restart(c);
}

fn count_restart(c: &mut Ctx) {
    c.a[8] = c.ld(c.a[13] + 0x230, 1);
    if super::call_ptr(c, 0xFFB9_7B20, 0xFF9A_BBA0) {
        return;
    }
    let a = c.a[13] + 0x1D0;
    c.st_(a, 0, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0106_21A0, 0, c.a[0]);
    c.a[11] = c.movk(9);
    count_digit(c);
}

fn count_digit(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9A_D400, 0xFF9A_BC30) {
        return;
    }
    c.a[10] = c.movi(0x30);
    count_sleep(c);
}

fn count_sleep(c: &mut Ctx) {
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFF9A_BCA0);
}

/// Each 2 frames: credits changed: restart; 10621A0 set (and restarts
/// left): restart; a button held: at most 5 more; 30h per digit.
pub fn continue_count_tick(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_7B20, 0xFF9A_BCD0) {
        return;
    }
    c.a[1] = c.ld(c.a[13] + 0x1D0, 0);
    c.cmp(c.a[1], c.a[0]);
    if !c.z() {
        return count_restart(c);
    }
    c.a[0] = c.ld(0x0106_21A0, 0);
    if !c.z() {
        c.a[0] = c.clr();
        c.st_(0x0106_21A0, 0, c.a[0]);
        let a = c.a[13] + 0x1E0;
        c.a[0] = c.ld(a, 0);
        if !c.z() {
            c.a[0] = c.dec(c.a[0], 1);
            c.st_(a, 0, c.a[0]);
            return count_restart(c);
        }
    }
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[0] = c.and(c.a[0], 0x0077_7070);
    if !c.z() {
        c.cmp(c.a[10], 5);
        if !c.cc(crate::ctx::Cc::Ls) {
            c.a[10] = c.movk(5);
        }
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return count_sleep(c);
    }
    c.a[11] = c.dec(c.a[11], 1);
    if !c.cc(crate::ctx::Cc::Mi) {
        return count_digit(c);
    }
    if super::call_ptr(c, 0xFF9A_D1C0, 0xFF9A_BF30) {
        return;
    }
    super::pstk_ret(c, 0xFF9A_BF50);
}

/// Fighter select: move the cursor (A1 slot, A2 direction table, A3/A4
/// x/y step) skipping hidden fighters 8/9/A (Mileena, Ermac, classic
/// Sub-Zero) unless unlocked; sets the slot's fighter, the sound, moves
/// the cursor objects, then swaps the fighter shown.
pub fn picker_move_to(c: &mut Ctx) {
    const MILEENA: u32 = 0x0106_21E0;
    const ERMAC: u32 = 0x0106_21F0;
    const CSZ: u32 = 0x0106_2200;
    c.a[0] = c.mov(c.a[1]);
    if c.call(picker_slot_of, 0xFFA6_F3B0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[1] = c.add(c.a[1], c.a[2]);
    c.a[1] = c.ld(c.a[1], 0);
    // is the target a hidden fighter that is locked?
    let mut hidden = false;
    for (flag, id) in [(MILEENA, 8), (ERMAC, 9), (CSZ, 0xA)] {
        c.b[1] = c.ld(flag, 0);
        if !c.z() {
            continue;
        }
        c.a[6] = c.movk(id);
        c.cmp(c.a[1], c.a[6]);
        if c.z() {
            hidden = true;
            break;
        }
    }
    if hidden {
        pm_skip(c, MILEENA, ERMAC, CSZ);
    }
    pm_go(c);
}

/// FFA6F550: step over the locked fighter A6 in the table's direction.
fn pm_skip(c: &mut Ctx, mileena: u32, ermac: u32, csz: u32) {
    c.cmp(c.a[2], 0xFFA6_EDB0);
    if c.z() {
        c.a[4] = c.sll(c.a[4], 1);
        c.a[1] = c.sub(c.a[1], 6);
        return;
    }
    c.cmp(c.a[2], 0xFFA6_EF10);
    if c.z() {
        c.a[4] = c.sll(c.a[4], 1);
        c.a[1] = c.add(c.a[1], 5);
        return;
    }
    c.cmp(c.a[2], 0xFFA6_F070);
    if c.z() {
        c.a[14] = c.mov(c.a[3]);
        for (flag, id, last) in [(csz, 0xA, false), (ermac, 9, false), (mileena, 8, true)] {
            c.cmp(c.a[6], id);
            if !c.z() {
                if last {
                    return;
                }
                continue;
            }
            c.b[1] = c.ld(flag, 0);
            if !c.z() {
                return;
            }
            c.a[3] = c.add(c.a[3], c.a[14]);
            c.a[1] = c.mov(c.a[6]);
            c.a[1] = c.dec(c.a[1], 1);
            if !last {
                c.a[6] = c.dec(c.a[6], 1);
            }
        }
        // falls into the FFA6F1D0 test, which fails for this table
        c.cmp(c.a[2], 0xFFA6_F1D0);
        return;
    }
    c.cmp(c.a[2], 0xFFA6_F1D0);
    if !c.z() {
        return;
    }
    c.a[14] = c.mov(c.a[3]);
    for (flag, id, last) in [(mileena, 8, false), (ermac, 9, false), (csz, 0xA, true)] {
        c.cmp(c.a[6], id);
        if !c.z() {
            if last {
                return;
            }
            continue;
        }
        c.b[1] = c.ld(flag, 0);
        if !c.z() {
            return;
        }
        c.a[3] = c.add(c.a[3], c.a[14]);
        c.a[1] = c.mov(c.a[6]);
        c.a[1] = c.inc(c.a[1], 1);
        if !last {
            c.a[6] = c.inc(c.a[6], 1);
        }
    }
}

/// FFA6FAD0
fn pm_go(c: &mut Ctx) {
    c.a[1] = c.sll(c.a[1], 5);
    c.a[5] = c.mov(c.a[1]);
    c.a[1] = c.sll(c.a[1], 1);
    c.a[1] = c.add(c.a[1], c.a[5]);
    c.a[1] = c.add(c.a[1], 0xFFA6_9E80);
    c.a[1] = c.ld(c.a[1] + 0x40, 0);
    c.a[5] = c.ld(c.a[13] + 0x2D0, 1);
    let a5 = c.a[5];
    c.st_(a5, 0, c.a[1]);
    c.b[1] = c.movi(0xC);
    c.b[2] = c.movi(0xD);
    if c.call(picker_sound, 0xFFA6_FBF0) {
        return;
    }
    c.a[7] = c.mov(c.a[8]);
    loop {
        let a7 = c.a[7];
        c.a[5] = c.ld(a7 + 0x90, 0);
        c.a[5] = c.add(c.a[5], c.a[3]);
        c.st_(a7 + 0x90, 0, c.a[5]);
        c.a[5] = c.ld(a7 + 0xB0, 0);
        c.a[5] = c.add(c.a[5], c.a[4]);
        c.st_(a7 + 0xB0, 0, c.a[5]);
        c.a[7] = c.ld(a7 + 0x20, 1);
        if c.z() {
            break;
        }
    }
    picker_fighter_swap(c)
}

/// Fighter select, one side (A13+310h: the side's setup block): the
/// fighter shown (process), the cursor palette cycler, the box grid
/// (one box object per slot from FFA6FF60, the cursor on top), a wait
/// while the attract/demo processes Bh/Dh run (play mode 1), then the
/// input loop: a direction moves to the next free slot (picker_move), a
/// button picks (team_picker_chosen).
pub fn team_picker(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x310, 1);
    c.a[1] = c.ld(c.a[0] + 0x130, 0);
    c.a[7] = c.ld(c.a[0] + 0xA0, 1);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFA6_BA90) {
        return;
    }
    let a13 = c.a[13];
    c.st_(a13 + 0x2F0, 1, c.a[0]);
    let a0 = c.a[0];
    c.mvm(a13 + 0x310, a0 + 0x310, 1);
    for (src, dst) in [(0x40, 0x100), (0x60, 0x2D0), (0x80, 0x170)] {
        c.a[0] = c.ld(a13 + 0x310, 1);
        c.a[0] = c.ld(c.a[0] + src, 1);
        c.st_(a13 + dst, 1, c.a[0]);
    }
    c.push(c.a[11]);
    c.a[0] = c.ld(a13 + 0x310, 1);
    c.a[11] = c.ld(c.a[0] + 0x20, 1);
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF9B_77F0);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFA6_BCD0) {
        return;
    }
    let a13 = c.a[13];
    c.st_(a13 + 0x250, 1, c.a[0]);
    c.a[11] = c.pop();
    c.a[0] = c.ldb(a13 + 0x390);
    if c.call(picker_box_image, 0xFFA6_BD50) {
        return;
    }
    team_picker_boxes(c)
}

pub fn team_picker_boxes(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x310, 1);
    c.a[11] = c.ld(c.a[0] + 0x100, 0);
    c.a[0] = c.ld(a13 + 0x310, 1);
    c.a[4] = c.ld(c.a[0] + 0xC0, 1);
    let a4 = c.a[4];
    c.a[5] = c.ld(a4 + 0x20, 0);
    c.a[6] = c.ld(a4 + 0x30, 0);
    c.a[4] = c.ld(a4 + 0x40, 0);
    c.a[5] = c.sub(c.a[5], 4);
    c.a[6] = c.sub(c.a[6], 4);
    c.a[0] = c.ld(a13 + 0x310, 1);
    c.a[2] = c.ld(c.a[0] + 0x110, 0);
    c.st_(a13 + 0x290, 0, c.a[2]);
    c.a[0] = c.ld(a13 + 0x2D0, 1);
    let a0 = c.a[0];
    c.st_(a0, 0, c.a[4]);
    c.a[0] = c.movi(0xFFA6_FF60);
    c.a[9] = c.ld(super::sym::OBJ_FREE, 1);
    c.a[10] = c.mov(c.a[9]);
    loop {
        c.mmtm_sp(&[0, 5, 6]);
        c.a[0] = c.mov(c.a[11]);
        if super::call_ptr(c, 0xFF9B_2370, 0xFFA6_BFB0) || super::call_ptr(c, 0xFF9B_04F0, 0xFFA6_BFE0) {
            return;
        }
        c.mmfm_sp(&[0, 5, 6]);
        c.a[2] = c.ld(c.a[13] + 0x290, 0);
        let a8 = c.a[8];
        c.st_(a8 + 0x1C0, 0, c.a[2]);
        let fs = c.fsize(0);
        c.a[3] = c.ld(c.a[0], 0);
        c.a[0] = c.a[0].wrapping_add(fs);
        c.st_(a8 + 0x120, 0, c.a[3]);
        c.a[2] = c.ld(c.a[0], 0);
        c.a[0] = c.a[0].wrapping_add(fs);
        c.st_(a8 + 0x130, 0, c.a[2]);
        c.a[2] = c.sll(c.a[2], 0x10);
        c.a[3] = c.or(c.a[3], c.a[2]);
        let a9 = c.a[9];
        c.st_(a9 + 0x20, 1, a8);
        c.st_(a8 + 0x150, 0, c.a[11]);
        c.a[1] = c.ld(c.a[0], 0);
        c.a[0] = c.a[0].wrapping_add(fs);
        c.a[1] = c.add(c.a[1], c.a[5]);
        c.st_(a8 + 0x90, 0, c.a[1]);
        c.a[1] = c.ld(c.a[0], 0);
        c.a[0] = c.a[0].wrapping_add(fs);
        c.a[1] = c.add(c.a[1], c.a[6]);
        c.st_(a8 + 0xB0, 0, c.a[1]);
        c.push(c.a[0]);
        if super::call_ptr(c, 0xFF9B_6620, 0xFFA6_C1C0) {
            return;
        }
        c.a[0] = c.pop();
        c.a[9] = c.mov(c.a[8]);
        c.cmp(c.a[0], 0xFFA7_0060);
        if c.z() {
            break;
        }
    }
    // the cursor
    c.a[5] = c.movi(0xFFD7_C370);
    if super::call_ptr(c, 0xFF9B_30E0, 0xFFA6_C290) {
        return;
    }
    c.a[0] = c.movi(0xFFDD_7450);
    if super::call_ptr(c, 0xFF9B_7690, 0xFFA6_C2F0) {
        return;
    }
    let a13 = c.a[13];
    c.a[2] = c.ld(a13 + 0x290, 0);
    let a8 = c.a[8];
    c.st_(a8 + 0x1C0, 0, c.a[2]);
    c.a[0] = c.ld(a13 + 0x310, 1);
    c.a[5] = c.ld(c.a[0] + 0x120, 0);
    c.a[1] = c.ld(a13 + 0x140, 1);
    if super::call_ptr(c, 0xFF80_7AD0, 0xFFA6_C3C0) {
        return;
    }
    let (a8, a9) = (c.a[8], c.a[9]);
    c.st_(a9 + 0x20, 1, a8);
    c.mvm(a9 + 0x150, a8 + 0x150, 0);
    c.a[0] = c.ld(a9 + 0xB0, 0);
    c.a[0] = c.add(c.a[0], c.a[5]);
    c.st_(a8 + 0xB0, 0, c.a[0]);
    c.a[0] = c.ld(a9 + 0x90, 0);
    c.a[0] = c.sub(c.a[0], 0x1D);
    c.st_(a8 + 0x90, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_6660, 0xFFA6_C4F0) {
        return;
    }
    c.a[0] = c.clr();
    let a8 = c.a[8];
    c.st_(a8 + 0x20, 1, c.a[0]);
    c.a[8] = c.mov(c.a[10]);
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.cmp(c.a[0], 1);
    if c.z() {
        c.a[10] = c.movi(0xB);
        c.a[0] = c.ld(c.a[13] + 0x20, 0);
        c.cmp(c.a[0], 0xC);
        if c.z() {
            return tp_wait(c);
        }
        c.a[10] = c.movi(0xD);
        c.cmp(c.a[0], 0xE);
        if c.z() {
            return tp_wait(c);
        }
    }
    tp_settle(c)
}

/// FFA6C650: wait for the process A10 to end.
fn tp_wait(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA6_C6A0);
}

pub fn team_picker_wait(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[1] = c.not(c.a[1]);
    c.a[0] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF96_A170, 0xFFA6_C700) {
        return;
    }
    if !c.z() {
        return tp_wait(c);
    }
    tp_settle(c)
}

/// FFA6C710
fn tp_settle(c: &mut Ctx) {
    c.a[0] = c.movi(0x20);
    c.call(super::process::process_sleep, 0xFFA6_C760);
}

pub fn team_picker_ready(c: &mut Ctx) {
    c.a[10] = c.clr();
    team_picker_input(c)
}

pub fn team_picker_input(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA6_C7C0);
}

/// A frame of input: A10 is the repeat delay (Ch).
pub fn team_picker_input_b(c: &mut Ctx) {
    c.mov(c.a[10]);
    if !c.z() {
        c.a[10] = c.dec(c.a[10], 1);
    }
    c.a[0] = c.ld(0x0187_FF80, 1);
    c.a[0] = c.not(c.a[0]);
    c.a[2] = c.ld(c.a[13] + 0x310, 1);
    c.a[2] = c.ld(c.a[2] + 0xE0, 1);
    c.a[0] = c.and(c.a[0], c.a[2]);
    if !c.z() {
        // FFA6CD30 is also a process entry
        c.jump = Some(0xFFA6_CD30);
        return;
    }
    if super::call_ptr(c, 0xFF82_30A0, 0xFFA6_C8C0) {
        return;
    }
    if c.z() {
        return team_picker_input(c);
    }
    c.mov(c.a[10]);
    if !c.z() {
        return team_picker_input(c);
    }
    c.a[10] = c.movk(0xC);
    c.a[1] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[1] = c.ld(c.a[1], 0);
    // up, down, left, right: (taken table, return, move table, dx, dy)
    let dirs: [(u32, u32, u32, u32, u32, u32); 4] = [
        (0, 0xFFA6_EAF0, 0xFFA6_C9A0, 0xFFA6_EDB0, 0, 0xFFFF_FFC9),
        (1, 0xFFA6_EB60, 0xFFA6_CAA0, 0xFFA6_EF10, 0, 0x37),
        (2, 0xFFA6_EBE0, 0xFFA6_CBA0, 0xFFA6_F070, 0xFFFF_FFCF, 0),
        (3, 0xFFA6_EC50, 0xFFA6_CCA0, 0xFFA6_F1D0, 0x31, 0),
    ];
    for (bit, taken, ret, table, dx, dy) in dirs {
        c.btst(c.a[0], bit);
        if c.z() {
            continue;
        }
        c.a[2] = c.movi(taken);
        if c.call(team_slot_taken, ret) {
            return;
        }
        if !c.c() {
            continue;
        }
        c.a[2] = c.movi(table);
        if bit < 2 {
            c.a[3] = c.clr();
            c.a[4] = c.movi(dy);
        } else {
            c.a[3] = c.movi(dx);
            c.a[4] = c.clr();
        }
        return super::jump_ptr(c, 0xFFA6_F330);
    }
    team_picker_input(c)
}

/// A pick: the announcer, the chosen fighter's box (1D0h = the fighter)
/// lit (E0Eh), sound, the side's process told (team_picker_enter), a
/// CMOS count; the box flashes 6 times, gets its palette, the grid goes;
/// then by play mode.
pub fn team_picker_chosen(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x2D0, 1);
    c.a[2] = c.mov(c.a[0]);
    c.a[0] = c.ld(c.a[0], 0);
    c.mmtm_sp(&[0, 10]);
    c.a[10] = c.mov(c.a[0]);
    c.a[1] = c.movi(0x108);
    c.a[7] = c.movi(0xFFA6_E670);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFA6_CE20) {
        return;
    }
    c.mmfm_sp(&[0, 10]);
    c.a[0] = c.movi(5);
    if super::call_ptr(c, 0xFF9B_2D00, 0xFFA6_CE90) {
        return;
    }
    c.a[1] = c.ld(c.a[0] + 0x230, 1);
    c.a[0] = c.ld(c.a[2], 0);
    let a13 = c.a[13];
    c.st_(a13 + 0x230, 0, c.a[0]);
    c.a[2] = c.mov(c.a[1]);
    loop {
        c.a[1] = c.mov(c.a[2]);
        c.a[4] = c.ld(c.a[1] + 0x1D0, 0);
        c.a[2] = c.ld(c.a[1] + 0x20, 1);
        c.cmp(c.a[4], c.a[0]);
        if c.z() {
            break;
        }
    }
    c.a[8] = c.mov(c.a[1]);
    c.a[0] = c.movi(0xE0E);
    let a8 = c.a[8];
    c.st_(a8 + 0x150, 0, c.a[0]);
    c.b[1] = c.movi(0xE);
    c.b[2] = c.movi(0xF);
    if c.call(picker_sound, 0xFFA6_D010) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x310, 1);
    c.a[3] = c.ld(c.a[0] + 0x130, 0);
    c.a[6] = c.ld(c.a[0] + 0x60, 1);
    c.a[6] = c.ld(c.a[6], 0);
    c.a[0] = c.mov(c.a[3]);
    if super::call_ptr(c, 0xFF9B_2D00, 0xFFA6_D0C0) {
        return;
    }
    c.a[7] = c.movi(0xFFB5_E310);
    if super::call_ptr(c, 0xFF9B_6980, 0xFFA6_D120) {
        return;
    }
    c.a[0] = c.mov(c.a[6]);
    c.a[0] = c.add(c.a[0], 8);
    if super::call_ptr(c, 0xFFB9_0750, 0xFFA6_D180) {
        return;
    }
    c.a[11] = c.movk(6);
    c.a[10] = c.movi(0xF04C);
    c.a[9] = c.movi(0xF042);
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.cmp(c.a[0], 0xE);
    if c.z() {
        c.a[9] = c.movi(0x8042);
    }
    tp_flash(c);
}

/// FFA6D270: one flash (lit palette, 2 frames; own palette, 2 frames).
fn tp_flash(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFDD_6A90);
    let a8 = c.a[8];
    c.st_(a8 + 0xF0, 0, c.a[10]);
    super::pstk_call(c, 0xFFA6_D2C0, 0xFFA6_DDA0);
}

pub fn team_picker_flash_b(c: &mut Ctx) {
    let a8 = c.a[8];
    c.st_(a8 + 0xF0, 0, c.a[9]);
    c.a[1] = c.ld(a8 + 0x1A0, 1);
    c.a[0] = c.ld(c.a[1] + 0x70, 1);
    super::pstk_call(c, 0xFFA6_D390, 0xFFA6_DDA0);
}

pub fn team_picker_flash_c(c: &mut Ctx) {
    c.a[11] = c.a[11].wrapping_sub(1);
    if c.a[11] != 0 {
        return tp_flash(c);
    }
    c.a[0] = c.ld(c.a[13] + 0x230, 0);
    c.a[0] = c.sll(c.a[0], 5);
    c.a[0] = c.add(c.a[0], 0xFFA7_57F0);
    c.a[0] = c.ld(c.a[0], 1);
    if !c.z() && super::call_ptr(c, 0xFF9B_7690, 0xFFA6_D4C0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x290, 0);
    if super::call_ptr(c, 0xFF9B_6B70, 0xFFA6_D510) {
        return;
    }
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(2);
    c.push(0xFFA6_D580);
    super::misc::switch_inline(c);
}

/// The fighter select screen: background, players' fighters cleared
/// (-1), the portrait grid from FFA69E80 (hidden fighters' slots show
/// FFD5C1C0 until unlocked), then the title by play mode.
pub fn fighter_select(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_6510, 0xFFA6_7C50) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2120, 0, c.a[0]);
    if super::call_ptr(c, 0xFF81_4420, 0xFFA6_7CC0)
        || super::call_ptr(c, 0xFFB5_9430, 0xFFA6_7CF0)
        || super::call_ptr(c, 0xFF9B_2680, 0xFFA6_7D20)
    {
        return;
    }
    c.a[0] = c.movi(0xFF95_8900);
    if super::call_ptr(c, 0xFF94_80F0, 0xFFA6_7D80) || super::call_ptr(c, 0xFF94_7A90, 0xFFA6_7DB0) {
        return;
    }
    c.a[0] = c.movi(0x7C00);
    c.st_(0x0105_D7E0, 0, c.a[0]);
    c.a[0] = c.movi(0xFF96_27E0);
    c.st_(0x0105_D830, 1, c.a[0]);
    c.a[0] = c.clr();
    c.st_(0x0106_2150, 0, c.a[0]);
    c.a[0] = c.not(c.a[0]);
    for a in [0x0106_0A30, 0x0106_15E0, 0x0106_0980, 0x0106_0990] {
        c.st_(a, 0, c.a[0]);
    }
    c.a[0] = c.movi(0xFFA6_9E80);
    c.a[7] = c.mov(c.a[0]);
    c.a[9] = c.ld(super::sym::OBJ_FREE, 1);
    let a = c.a[13] + 0x230;
    c.st_(a, 1, c.a[9]);
    loop {
        c.a[5] = c.ld(c.a[7], 1);
        c.a[7] = c.a[7].wrapping_add(c.fsize(1));
        if c.z() {
            break;
        }
        c.cmp(c.a[5], 3);
        if !c.cc(crate::ctx::Cc::Hi) {
            c.a[6] = c.mov(c.a[5]);
            c.a[5] = c.movi(0xFFD5_C1C0);
            c.a[6] = c.dec(c.a[6], 1);
            c.a[6] = c.sll(c.a[6], 6);
            c.a[6] = c.add(c.a[6], 0xFFA6_A6E0);
            c.a[14] = c.ld(c.a[6] + 0x20, 1);
            c.a[14] = c.ld(c.a[14], 0);
            if !c.z() {
                c.a[5] = c.ld(c.a[6], 1);
            }
        }
        c.push(c.a[7]);
        if super::call_ptr(c, 0xFF9B_30A0, 0xFFA6_8170) {
            return;
        }
        c.a[7] = c.pop();
        let (a8, a9) = (c.a[8], c.a[9]);
        c.st_(a9 + 0x20, 1, a8);
        c.a[9] = c.mov(a8);
        c.a[4] = c.ld(c.a[7], 1);
        c.a[7] = c.a[7].wrapping_add(c.fsize(1));
        if super::call_ptr(c, 0xFF9B_2560, 0xFFA6_8200) {
            return;
        }
        c.a[4] = c.ld(c.a[7], 0);
        c.a[7] = c.a[7].wrapping_add(c.fsize(0));
        let a8 = c.a[8];
        c.st_(a8 + 0x1D0, 0, c.a[4]);
        c.a[1] = c.movi(0xE0E);
        c.st_(a8 + 0x150, 0, c.a[1]);
        c.a[4] = c.ld(c.a[7], 0);
        c.a[7] = c.a[7].wrapping_add(c.fsize(0));
        if c.call(portrait_setup, 0xFFA6_82A0) || super::call_ptr(c, 0xFF9B_6660, 0xFFA6_82D0) {
            return;
        }
    }
    c.a[0] = c.clr();
    let a = c.a[8] + 0x20;
    c.st_(a, 1, c.a[0]);
    c.a[0] = c.ld(0x0106_2FF0, 0);
    c.a[1] = c.movk(2);
    c.push(0xFFA6_8380);
    super::misc::lookup_inline(c);
}

/// The select-mode screen as a process.
pub fn mode_select_proc(c: &mut Ctx) {
    if super::mainmenu::here(c) {
        return super::mainmenu::process(c);
    }
    c.a[0] = c.clr();
    c.st_(0x010B_A8D0, 0, c.a[0]);
    super::pstk_call(c, 0xFFB9_2A10, 0xFFB9_2C80);
}

pub fn mode_select_proc_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);
}

/// The select-mode text (a process-stack call): title, price, credits
/// line, the mode choices; unless free play, the per-side price lines
/// (adjustments Bh/Ch: FFB945E8 for 1); a DSW bit 5 note; 80h frames.
pub fn select_mode_screen(c: &mut Ctx) {
    c.a[0] = c.ld(0x010B_A8D0, 0);
    if c.z() {
        c.a[0] = c.movk(1);
        c.st_(0x010B_A8D0, 0, c.a[0]);
    }
    c.a[8] = c.movi(0xFFB9_38A0);
    c.a[9] = c.movi(0xD_00C8);
    super::pstk_call(c, 0xFFB9_2D60, 0xFFB6_2D70);
}

pub fn select_mode_screen_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_3940, 0xFFB9_2DF0) {
        return;
    }
    super::pstk_call(c, 0xFFB9_2DF0, 0xFFB9_3450);
}

pub fn select_mode_screen_c(c: &mut Ctx) {
    super::pstk_call(c, 0xFFB9_2E60, 0xFFB9_5600);
}

pub fn select_mode_screen_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB9_5B80, 0xFFB9_2EF0) {
        return;
    }
    if !c.z() {
        return select_mode_screen_e(c);
    }
    for (adj, line, mode) in [(0xB, 0x010B_AA48u32, 0x010B_AA28u32), (0xC, 0x010B_AA88, 0x010B_AA68)] {
        c.a[14] = c.movi(0xFFB9_45E0);
        c.st_(line, 1, c.a[14]);
        c.a[0] = c.movi(adj);
        if super::call_ptr(c, 0xFFB9_0B90, if adj == 0xB { 0xFFB9_2FB0 } else { 0xFFB9_3120 }) {
            return;
        }
        c.st_(mode, 1, c.a[0]);
        c.cmp(c.a[0], 1);
        if c.z() {
            c.a[14] = c.movi(0xFFB9_45E8);
            c.st_(line, 1, c.a[14]);
        }
    }
    c.a[8] = c.movi(0xFFB9_4210);
    super::pstk_call(c, 0xFFB9_3210, 0xFFB7_1690);
}

pub fn select_mode_screen_e(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFBA_A5C0, 0xFFB9_32B0) {
        return;
    }
    c.a[0] = c.and(c.a[0], 0x20);
    if !c.z() {
        c.a[8] = c.movi(0xFFB9_36E0);
        return super::pstk_call(c, 0xFFB9_3320, 0xFFB7_1690);
    }
    select_mode_screen_f(c)
}

pub fn select_mode_screen_f(c: &mut Ctx) {
    c.a[0] = c.movi(0x80);
    c.call(super::process::process_sleep, 0xFFB9_33E0);
}

pub fn select_mode_screen_g(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x010B_A8D0, 0, c.a[0]);
    super::pstk_ret(c, 0xFFB9_3440);
}

/// The mode select screen (a process-stack call): background 15h, the
/// two mode lists with their titles (each list's objects moved from
/// obj_list1 to its own list), the join labels and select-mode processes.
pub fn mode_select_setup(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_6460, 0xFFA6_4320) {
        return;
    }
    c.a[11] = c.movi(0x15);
    if super::call_ptr(c, 0xFF94_7900, 0xFFA6_4370) {
        return;
    }
    c.a[8] = c.movi(0xFFA6_5090);
    c.a[9] = c.movi(0x38_0045);
    c.a[10] = c.movi(0x0105_DBD0);
    super::pstk_call(c, 0xFFA6_4400, 0xFFA6_3EC0);
}

pub fn mode_select_setup_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFA6_5200);
    c.a[9] = c.movi(0x4A_00C7);
    c.a[10] = c.movi(0x0105_DBB0);
    super::pstk_call(c, 0xFFA6_4500, 0xFFA6_3DB0);
}

pub fn mode_select_setup_c(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFA6_51E0);
    c.a[9] = c.movi(0x32_00C7);
    super::pstk_call(c, 0xFFA6_45D0, 0xFFB6_2D70);
}

/// FFA64640/FFA648E0: the text objects just made (obj_list1) appended
/// to the list A0.
fn ms_take_list(c: &mut Ctx, list: u32, ret: u32) -> bool {
    c.a[14] = c.ld(super::sym::OBJ_LIST1, 1);
    c.a[0] = c.clr();
    c.st_(super::sym::OBJ_LIST1, 1, c.a[0]);
    c.a[0] = c.movi(list);
    super::call_ptr(c, 0xFF9A_E190, ret)
}

pub fn mode_select_setup_d(c: &mut Ctx) {
    if ms_take_list(c, 0x0105_DBB0, 0xFFA6_4710) {
        return;
    }
    c.a[8] = c.movi(0xFFA6_52E0);
    c.a[9] = c.movi(0x4A_0148);
    c.a[10] = c.movi(0x0105_DB90);
    super::pstk_call(c, 0xFFA6_47A0, 0xFFA6_3DB0);
}

pub fn mode_select_setup_e(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFA6_52C0);
    c.a[9] = c.movi(0x32_0148);
    super::pstk_call(c, 0xFFA6_4870, 0xFFB6_2D70);
}

pub fn mode_select_setup_f(c: &mut Ctx) {
    if ms_take_list(c, 0x0105_DB90, 0xFFA6_49B0) {
        return;
    }
    c.a[1] = c.movi(0x28);
    c.a[7] = c.movi(0xFFA6_4AE0);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFA6_4A30) {
        return;
    }
    c.a[1] = c.movi(0x28);
    c.a[7] = c.movi(0xFFB9_29D0);
    if super::call_ptr(c, 0xFF96_9DD0, 0xFFA6_4AB0) {
        return;
    }
    super::pstk_ret(c, 0xFFA6_4AD0);
}

/// The price line: with credits enough for a start (adjustment 11h),
/// FFB940C0 printed (A2 = 1); else the operator's custom message (CMOS
/// page, EABCh marker, up to 3 lines).
pub fn select_mode_price(c: &mut Ctx) {
    c.a[2] = c.clr();
    if super::call_ptr(c, 0xFFB9_5B80, 0xFFB9_3970) {
        return;
    }
    if c.z() {
        c.a[0] = c.movi(0x11);
        if super::call_ptr(c, 0xFFB9_0B90, 0xFFB9_39D0) {
            return;
        }
        if !c.z() {
            c.a[1] = c.mov(c.a[0]);
            if super::call_ptr(c, 0xFFB9_7B00, 0xFFB9_3A10) {
                return;
            }
            if !c.z() {
                c.cmp(c.a[0], c.a[1]);
                if !c.c() {
                    c.a[8] = c.movi(0xFFB9_40C0);
                    if super::call_ptr(c, 0xFFB7_1630, 0xFFB9_3AA0) {
                        return;
                    }
                    return super::pstk_call(c, 0xFFB9_3AA0, 0xFFB6_C200);
                }
            }
        }
    }
    if super::call_ptr(c, 0xFFB9_10C0, 0xFFB9_3B70) {
        return;
    }
    c.a[7] = c.movi(0x0140_8AE0);
    if super::call_ptr(c, 0xFFB9_1B50, 0xFFB9_3BD0) {
        return;
    }
    c.cmp(c.a[0], 0xEABC);
    if !c.z() {
        return;
    }
    if super::call_ptr(c, 0xFFB9_45F0, 0xFFB9_3C30) {
        return;
    }
    if c.z() {
        return;
    }
    c.a[2] = c.movk(1);
    c.a[0] = c.sll(c.a[0], 4);
    c.a[0] = c.add(c.a[0], 0xFFB9_4590);
    c.a[9] = c.ld(c.a[0], 0);
    for (line, r1, r2) in [
        (0x0140_8780u32, 0xFFB9_3CF0u32, 0xFFB9_3D20u32),
        (0x0140_88A0, 0xFFB9_3D70, 0xFFB9_3DA0),
        (0x0140_89C0, 0xFFB9_3DF0, 0xFFB9_3E20),
    ] {
        c.a[10] = c.movi(line);
        if super::call_ptr(c, 0xFFB9_47B0, r1) {
            return;
        }
        if !c.z() && super::call_ptr(c, 0xFFB9_3E40, r2) {
            return;
        }
    }
}

pub fn select_mode_price_b(c: &mut Ctx) {
    c.a[2] = c.movi(1);
}

/// The picked fighter's process: flag 20h off, move_begin keeping the
/// gravity, then by character (6: FFB5F0B0, else FFB5E530).
pub fn team_picker_enter(c: &mut Ctx) {
    let a13 = c.a[13];
    c.a[0] = c.ld(a13 + 0x210, 0);
    c.a[0] = c.and(c.a[0], 0xFFFF_FFDF);
    c.st_(a13 + 0x210, 0, c.a[0]);
    c.a[9] = c.ld(c.a[8] + 0x20, 1);
    if super::call_ptr(c, 0xFF9D_92A0, 0xFFB5_E3D0) {
        return;
    }
    let a8 = c.a[8];
    c.st_(a8 + 0x20, 1, c.a[9]);
    c.a[0] = c.ld(a8 + 0x1F0, 0);
    c.cmp(c.a[0], 6);
    if c.z() {
        return super::jump_ptr(c, 0xFFB5_F0B0);
    }
    super::jump_ptr(c, 0xFFB5_E530)
}

/// Attract: fade the screen out (20h), clear it, 6 frames.
pub fn attract_screen_clear(c: &mut Ctx) {
    c.a[10] = c.movi(0x20);
    super::pstk_call(c, 0xFF9C_1370, 0xFF96_BC30);
}

pub fn attract_screen_clear_b(c: &mut Ctx) {
    if c.call(attract_screen_reset, 0xFF9C_1400) {
        return;
    }
    c.a[0] = c.movi(6);
    c.call(super::process::process_sleep, 0xFF9C_1450);
}

pub fn attract_screen_clear_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF9C_1470);
}

pub fn attract_screen_reset(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF96_AEB0, 0xFF9C_14B0) || super::call_ptr(c, 0xFF9B_6510, 0xFF9C_14E0) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0106_2120, 0, c.a[0]);
    c.a[0] = c.movk(1);
    c.st_(0x0106_2160, 0, c.a[0]);
}

/// Called from the attract loop: adjustment 22h = EDB0h shows the
/// system report; back to the caller by its address.
pub fn attract_crash_check(c: &mut Ctx) {
    c.a[5] = c.pop();
    c.a[0] = c.movi(0x22);
    if super::call_ptr(c, 0xFFB9_0B90, 0xFF9C_17F0) {
        return;
    }
    c.cmp(c.a[0], 0xEDB0);
    if c.z() {
        c.jump = Some(0xFFB6_1B70);
        return;
    }
    c.jump = Some(c.a[5]);
}

/// A coin in attract: frame task on, HUD hidden, game variables reset,
/// player 1 joins.
pub fn coin_attract_start(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0105_D7E0, 0, c.a[0]);
    c.st_(0x0105_D810, 0, c.a[0]);
    c.a[0] = c.movk(1);
    c.st_(super::sym::FRAME_TASK_ENABLE, 0, c.a[0]);
    c.st_(0x0106_2160, 0, c.a[0]);
    if super::call_ptr(c, 0xFF9B_2E10, 0xFFB9_2C10) || super::call_ptr(c, 0xFF81_3FA0, 0xFFB9_2C40) {
        return;
    }
    c.a[4] = c.clr();
    super::jump_ptr(c, 0xFF80_9570);
}

/// "Midway presents" (a process-stack call): the bitmap; skipped, the
/// display restarts and back; else the sound, 100h + 140h frames, clear.
pub fn midway_presents(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_32F0, 0, c.a[0]);
    c.a[10] = c.movi(0xA0);
    c.a[10] = c.clr();
    super::pstk_call(c, 0xFF9B_FF30, 0xFF9C_01F0);
}

pub fn midway_presents_b(c: &mut Ctx) {
    c.a[3] = c.ld(0x0106_32F0, 0);
    if c.z() {
        c.a[3] = c.movi(0x38);
        if super::call_ptr(c, 0xFFB5_A110, 0xFF9C_00E0) {
            return;
        }
        c.a[0] = c.movi(0x100);
        c.call(super::process::process_sleep, 0xFF9C_0130);
        return;
    }
    if super::call_ptr(c, 0xFF9B_2150, 0xFF9C_0010) {
        return;
    }
    c.a[0] = c.movi(0x10);
    c.call(super::process::process_sleep, 0xFF9C_0060);
}

pub fn midway_presents_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF9C_0080);
}

pub fn midway_presents_d(c: &mut Ctx) {
    c.a[0] = c.movi(0x79);
    if super::call_ptr(c, 0xFFB5_8650, 0xFF9C_0180) {
        return;
    }
    c.a[0] = c.movi(0x140);
    c.call(super::process::process_sleep, 0xFF9C_01D0);
}

pub fn midway_presents_e(c: &mut Ctx) {
    attract_screen_clear_b(c)
}

/// Attract "presents" title (a process-stack call): sound 8Eh, the
/// text, fade in 10h, the display on, 2 frames of 1062160h set.
pub fn attract_presents(c: &mut Ctx) {
    if super::call_ptr(c, 0xFFB5_9430, 0xFF9B_FB40) {
        return;
    }
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFF9B_FB90);
}

pub fn attract_presents_b(c: &mut Ctx) {
    c.a[0] = c.movi(0x8E);
    if super::call_ptr(c, 0xFFB5_8650, 0xFF9B_FBE0) || super::call_ptr(c, 0xFF9C_0E30, 0xFF9B_FC00) {
        return;
    }
    c.a[9] = c.movi(0x70_00C8);
    c.a[8] = c.movi(0xFF9C_03C0);
    super::pstk_call(c, 0xFF9B_FC60, 0xFFB6_2D70);
}

pub fn attract_presents_c(c: &mut Ctx) {
    c.a[10] = c.movi(0x10);
    super::pstk_call(c, 0xFF9B_FCF0, 0xFF96_C630);
}

pub fn attract_presents_d(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9C_2120, 0xFF9B_FD90) || super::call_ptr(c, 0xFF9B_2150, 0xFF9B_FDC0) {
        return;
    }
    c.a[0] = c.movk(1);
    c.st_(0x0106_2160, 0, c.a[0]);
    c.a[0] = c.movi(2);
    c.call(super::process::process_sleep, 0xFF9B_FE50);
}

pub fn attract_presents_e(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(0x0106_2160, 0, c.a[0]);
    super::pstk_ret(c, 0xFF9B_FEB0);
}

/// The advisory screen: backdrop, text, fade in over 180h, then clear.
pub fn attract_advisory(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9C_0E30, 0xFF9B_F320)
        || super::call_ptr(c, 0xFF9C_2120, 0xFF9B_F350)
        || super::call_ptr(c, 0xFF96_AEB0, 0xFF9B_F380)
    {
        return;
    }
    c.a[0] = c.movi(0xFF9C_1570);
    super::pstk_call(c, 0xFF9B_F3B0, 0xFF98_E940);
}

pub fn attract_advisory_b(c: &mut Ctx) {
    c.a[8] = c.movi(0xFF9B_F600);
    c.a[9] = c.movi(0x50_00C8);
    super::pstk_call(c, 0xFF9B_F480, 0xFFB6_2FE0);
}

pub fn attract_advisory_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_26A0, 0xFF9B_F520) || super::call_ptr(c, 0xFF9B_2190, 0xFF9B_F550) {
        return;
    }
    c.a[10] = c.movi(0x180);
    super::pstk_call(c, 0xFF9B_F570, 0xFF96_C630);
}

pub fn attract_advisory_d(c: &mut Ctx) {
    attract_screen_clear(c)
}

/// The display reset around the bitmap (bitmap_show).
pub fn midway_presents_show(c: &mut Ctx) {
    c.mmtm_sp(&[0, 10]);
    if super::call_ptr(c, 0xFF9B_2150, 0xFF9C_0240)
        || super::call_ptr(c, 0xFF80_6050, 0xFF9C_0270)
        || super::call_ptr(c, 0xFF9C_2120, 0xFF9C_02A0)
        || super::call_ptr(c, 0xFF9B_2150, 0xFF9C_02D0)
    {
        return;
    }
    c.mmfm_sp(&[0, 10]);
    super::pstk_call(c, 0xFF9C_02F0, 0xFF96_B1F0);
}

pub fn midway_presents_show_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF9B_2190, 0xFF9C_0390) {
        return;
    }
    super::pstk_ret(c, 0xFF9C_03B0);
}
