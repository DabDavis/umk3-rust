//! Rewritten functions, grouped like the decomp's subsystems.

use crate::Func;

pub mod air;
pub mod anim;
pub mod animcmd;
pub mod attack;
pub mod bg;
pub mod boot;
pub mod buttons;
pub mod camera;
pub mod cmos;
pub mod coin;
pub mod cpu;
pub mod fade;
pub mod fighter;
pub mod test;
pub mod diag;
pub mod game;
pub mod attract;
pub mod stage;
pub mod realm;
pub mod boss;
pub mod kode;
pub mod finish;
pub mod floor;
pub mod fx;
pub mod combo;
pub mod create;
pub mod hit;
pub mod hud;
pub mod human;
pub mod image;
pub mod input;
pub mod jump;
pub mod layers;
pub mod mainmenu;
pub mod menu;
pub mod misc;
pub mod moves;
pub mod normals;
pub mod obj;
pub mod objfx;
pub mod objlist;
pub mod palette;
pub mod picture;
pub mod play;
pub mod process;
pub mod push;
pub mod random;
pub mod react;
pub mod render;
pub mod round;
pub mod sound;
pub mod spear;
pub mod specials;
pub mod stats;
pub mod text;
pub mod throw;
pub mod tower;
pub mod proj;
pub mod special;
pub mod vs;

/// Every module's table.
pub static ALL: &[&[Func]] = &[random::FUNCS, obj::FUNCS, process::FUNCS, objlist::FUNCS, anim::FUNCS, palette::FUNCS, sound::FUNCS, cmos::FUNCS, hit::FUNCS, jump::FUNCS, play::FUNCS, input::FUNCS, push::FUNCS, camera::FUNCS, stats::FUNCS, image::FUNCS, moves::FUNCS, fx::FUNCS, human::FUNCS, combo::FUNCS, attack::FUNCS, air::FUNCS, cpu::FUNCS, react::FUNCS, fade::FUNCS, floor::FUNCS, bg::FUNCS, tower::FUNCS, hud::FUNCS, render::FUNCS, create::FUNCS, objfx::FUNCS, misc::FUNCS, animcmd::FUNCS, specials::FUNCS, layers::FUNCS, round::FUNCS, buttons::FUNCS, picture::FUNCS, text::FUNCS, coin::FUNCS, fighter::FUNCS, normals::FUNCS, throw::FUNCS, menu::FUNCS, mainmenu::FUNCS, spear::FUNCS, proj::FUNCS, special::FUNCS, vs::FUNCS, boot::FUNCS, finish::FUNCS, test::FUNCS, diag::FUNCS, kode::FUNCS, game::FUNCS, attract::FUNCS, stage::FUNCS, realm::FUNCS, boss::FUNCS];

/// The rewrite whose entry is `addr`, if any.
pub fn find(addr: u32) -> Option<fn(&mut crate::Ctx)> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static MAP: OnceLock<HashMap<u32, fn(&mut crate::Ctx)>> = OnceLock::new();
    MAP.get_or_init(|| ALL.iter().flat_map(|m| m.iter()).map(|f| (f.addr, f.run)).collect()).get(&addr).copied()
}

/// CALL Rs (a code pointer) returning to `ret`: the rewrite at `addr` if
/// there is one, else into ROM. True if the callee ended in ROM (as
/// `Ctx::call`).
pub fn call_ptr(c: &mut crate::Ctx, addr: u32, ret: u32) -> bool {
    match find(addr) {
        Some(f) => c.call(f, ret),
        None => {
            c.push(ret);
            c.jump = Some(addr);
            true
        }
    }
}

/// JUMP Rs: the rewrite at `addr`, else into ROM.
pub fn jump_ptr(c: &mut crate::Ctx, addr: u32) {
    match find(addr) {
        Some(f) => f(c),
        None => c.jump = Some(addr),
    }
}

/// Program ROM addresses this code reads or calls (names from symbols.txt).
pub mod sym {
    pub const RANDOM_SEED: u32 = 0x0105_B950;
    /// HCOUNT (low word) and VCOUNT: the beam position, used as entropy.
    pub const IO_HCOUNT: u32 = 0xC000_01C0;
    pub const OBJ_FREE: u32 = 0x0106_08C0;
    pub const OBJ_LIST0: u32 = 0x0105_DC10;
    pub const OBJ_LIST1: u32 = 0x0105_DC30;
    pub const OBJ_LIST2: u32 = 0x0105_DC50;
    pub const PALETTE_SLOTS: u32 = 0x0105_BB30;
    /// Palette upload queue: a ring 1069860-106A060, its read/write pointers.
    pub const PAL_QUEUE: u32 = 0x0106_9860;
    pub const PAL_QUEUE_END: u32 = 0x0106_A060;
    pub const PAL_QUEUE_WRITE: u32 = 0x0106_A080;
    pub const SOUND_MUTED: u32 = 0x0106_2100;
    pub const PROC_ACTIVE: u32 = 0x0106_A0A0;
    pub const PROC_FREE: u32 = 0x0106_A0C0;
    pub const FRAMES_PENDING: u32 = 0x0106_A0E0;
    pub const FRAME_COUNT: u32 = 0x0105_D800;
    pub const FRAME_TASK_ENABLE: u32 = 0x0105_D820;
    pub const FLOOR_Y: u32 = 0x0105_F460;
    pub const PUSH_OFF_TIMER: u32 = 0x0106_2140;
    /// Player blocks (struct player): p1 10609A0, p2 1061550.
    pub const P1_OBJ: u32 = 0x0106_09D0;
    pub const P2_OBJ: u32 = 0x0106_1580;
    pub const P1_HANDLER: u32 = 0x0106_09F0;
    pub const P2_HANDLER: u32 = 0x0106_15A0;
    pub const P1_XVEL_WANT: u32 = 0x0106_0A40;
    pub const P2_XVEL_WANT: u32 = 0x0106_15F0;
    /// Per-character animation tables (long per character id).
    pub const CHAR_ANIMS: u32 = 0xFFB0_2B90;
    pub const CHAR_ANIMS_ALT: u32 = 0xFFB0_2ED0;
}

/// GETPC A7 at `at`; ADDI 60h,A7; MOVE A7,-*A12,1; JA `to`: a
/// process-stack call that comes back at `at` + 70h.
pub fn pstk_call(c: &mut crate::Ctx, at: u32, to: u32) {
    c.a[7] = c.add(at + 0x10, 0x60);
    c.a[12] = c.a[12].wrapping_sub(0x20);
    let (a, v) = (c.a[12], c.a[7]);
    c.wl(a, v);
    jump_ptr(c, to);
}

/// MMFM A12,A7; EXGPC A7 at `at`: back to the process-stack caller.
pub fn pstk_ret(c: &mut crate::Ctx, at: u32) {
    let a12 = c.a[12];
    let r = c.rl(a12);
    c.a[12] = a12.wrapping_add(0x20);
    c.a[7] = at + 0x10;
    c.jump = Some(r);
}
