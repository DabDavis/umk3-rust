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
