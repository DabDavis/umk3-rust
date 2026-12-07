//! Rewritten functions, grouped like the decomp's subsystems.

use crate::Func;

pub mod air;
pub mod anim;
pub mod attack;
pub mod bg;
pub mod camera;
pub mod cmos;
pub mod cpu;
pub mod fade;
pub mod floor;
pub mod fx;
pub mod combo;
pub mod hit;
pub mod hud;
pub mod human;
pub mod image;
pub mod input;
pub mod jump;
pub mod moves;
pub mod obj;
pub mod objlist;
pub mod palette;
pub mod play;
pub mod process;
pub mod push;
pub mod random;
pub mod react;
pub mod sound;
pub mod stats;
pub mod tower;

/// Every module's table.
pub static ALL: &[&[Func]] = &[random::FUNCS, obj::FUNCS, process::FUNCS, objlist::FUNCS, anim::FUNCS, palette::FUNCS, sound::FUNCS, cmos::FUNCS, hit::FUNCS, jump::FUNCS, play::FUNCS, input::FUNCS, push::FUNCS, camera::FUNCS, stats::FUNCS, image::FUNCS, moves::FUNCS, fx::FUNCS, human::FUNCS, combo::FUNCS, attack::FUNCS, air::FUNCS, cpu::FUNCS, react::FUNCS, fade::FUNCS, floor::FUNCS, bg::FUNCS, tower::FUNCS, hud::FUNCS];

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
