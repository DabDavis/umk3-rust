//! The camera (camera_proc, FF948800): a process that, every frame, scrolls
//! the background layers toward the fighters (the layer routines: layers.rs)
//! and tracks them vertically. Also the HUD bars' follow step and
//! the sound slot timers, run once a frame.

use crate::ctx::{Cc, Ctx};
use crate::Func;

use super::process::process_sleep;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF94_8800, camera_proc),
    f!(0xFF94_8860, camera_start),
    f!(0xFF94_88E0, camera_frame),
    f!(0xFF94_9050, camera_after_layers),
    f!(0xFF94_90E0, camera_y_track),
    f!(0xFF94_B110, camera_speeds_clear),
    f!(0xFF9A_2E20, world_scroll),
    f!(0xFF81_91E0, run_meter_tick),
    f!(0xFF81_92B0, bar_follow),
    f!(0xFFB5_9570, sound_slot_play),
    f!(0xFFB5_9A20, sound_slot_timers),
    f!(0xFFB5_9B40, sound_slot_timers_1),
    f!(0xFFB5_9CA0, sound_slot_timers_2),
    f!(0xFFB5_9E00, sound_slot_timers_3),
    f!(0xFF94_BA50, scorpion_tele_camera),
    f!(0xFF94_BEA0, scorpion_tele_camera_next),
];

const P1_OBJ: u32 = 0x0106_09D0;
const P2_OBJ: u32 = 0x0106_1580;
const P1_PROC: u32 = 0x0106_0A10;
const P2_PROC: u32 = 0x0106_15C0;
const P1_XVEL_WANT: u32 = 0x0106_0A40;
const P2_XVEL_WANT: u32 = 0x0106_15F0;
const SCROLL_X_PX: u32 = 0x0105_DAE0;
const WORLD_LEFT: u32 = 0x0105_F480;
const WORLD_RIGHT: u32 = 0x0105_F490;
const STAGE_LAYER_RATIOS: u32 = 0x0105_F4A0;
const FLOOR_Y: u32 = 0x0105_F460;
const SHAKE_Y: u32 = 0x0105_D8A0;
const SCROLL_YVEL: u32 = 0x0105_D870;
const XPOS_INT: u32 = 0x90;
const YPOS_INT: u32 = 0xB0;
const FLAGS: u32 = 0x160;

pub fn camera_proc(c: &mut Ctx) {
    c.a[11] = c.clr();
    c.a[0] = c.movi(4);
    c.call(process_sleep, 0xFF94_8860);
}

pub fn camera_start(c: &mut Ctx) {
    camera_speeds_clear(c);
    wait(c);
}

fn wait(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF94_88E0);
}

#[derive(Clone, Copy)]
enum L {
    B50,
    Cb0,
    Da0,
    E80,
    Clear,
}

/// A8/A0: the fighter on the left and its x, A9/A1 the one on the right.
/// Close together: scroll when their middle is over 4Bh from the
/// screen's; apart: when one is within 28h of an edge. Scrolling picks a
/// layer routine by the faster fighter's speed (the speed tables at
/// FF9495B0 right, FF949810 left).
pub fn camera_frame(c: &mut Ctx) {
    c.a[8] = c.ld(P2_OBJ, 1);
    c.a[1] = c.ld(c.a[8] + XPOS_INT, 0);
    c.a[9] = c.ld(P1_OBJ, 1);
    c.a[0] = c.ld(c.a[9] + XPOS_INT, 0);
    c.cmp(c.a[1], c.a[0]);
    if !c.cc(Cc::Gt) {
        c.a[1] = c.xor(c.a[1], c.a[0]);
        c.a[0] = c.xor(c.a[0], c.a[1]);
        c.a[1] = c.xor(c.a[1], c.a[0]);
        c.a[9] = c.xor(c.a[9], c.a[8]);
        c.a[8] = c.xor(c.a[8], c.a[9]);
        c.a[9] = c.xor(c.a[9], c.a[8]);
    }
    c.a[2] = c.mov(c.a[1]);
    c.a[2] = c.sub(c.a[2], c.a[0]);
    c.a[3] = c.mov(c.a[2]);
    c.a[2] = c.srl(c.a[2], 1);
    c.a[2] = c.add(c.a[2], c.a[0]);
    c.cmp(c.a[3], 0x64);
    let mut l = if c.cc(Cc::Hi) {
        L::B50
    } else {
        c.a[3] = c.ld(SCROLL_X_PX, 0);
        c.a[3] = c.add(c.a[3], 0xC7);
        c.a[2] = c.sub(c.a[2], c.a[3]);
        c.a[2] = c.abs(c.a[2]);
        c.cmp(c.a[2], 0x4B);
        if c.cc(Cc::Ls) {
            L::Clear
        } else {
            c.cmp(c.a[3], c.a[0]);
            if c.cc(Cc::Gt) { L::Da0 } else { L::Cb0 }
        }
    };
    loop {
        l = match l {
            L::B50 => {
                c.a[3] = c.ld(SCROLL_X_PX, 0);
                c.a[4] = c.mov(c.a[3]);
                c.a[4] = c.add(c.a[4], 0x167);
                c.a[3] = c.add(c.a[3], 0x28);
                c.a[5] = c.ld(c.a[8] + FLAGS, 0);
                if c.btst(c.a[5], 10) {
                    c.a[1] = c.mov(c.a[0]);
                }
                c.a[5] = c.ld(c.a[9] + FLAGS, 0);
                if c.btst(c.a[5], 10) {
                    c.a[0] = c.mov(c.a[1]);
                }
                c.cmp(c.a[0], c.a[3]);
                if c.cc(Cc::Lt) {
                    L::Da0
                } else {
                    c.cmp(c.a[1], c.a[4]);
                    if c.cc(Cc::Le) { L::Clear } else { L::Cb0 }
                }
            }
            L::Cb0 => {
                c.a[3] = c.ld(WORLD_RIGHT, 0);
                c.a[1] = c.ld(SCROLL_X_PX, 0);
                c.cmp(c.a[1], c.a[3]);
                if c.cc(Cc::Ge) {
                    L::Clear
                } else {
                    c.a[2] = c.movi(0xFF94_95B0);
                    c.a[3] = c.movi(0xFF94_9D90);
                    L::E80
                }
            }
            L::Da0 => {
                c.a[2] = c.ld(WORLD_LEFT, 0);
                c.a[1] = c.ld(SCROLL_X_PX, 0);
                c.cmp(c.a[1], c.a[2]);
                if c.cc(Cc::Le) {
                    c.a[0] = c.mov(c.a[0]);
                    L::Clear
                } else {
                    c.a[2] = c.movi(0xFF94_9810);
                    c.a[3] = c.movi(0xFF94_9D00);
                    L::E80
                }
            }
            L::E80 => {
                c.a[4] = c.ld(P1_XVEL_WANT, 1);
                c.a[5] = c.ld(P2_XVEL_WANT, 1);
                c.a[4] = c.abs(c.a[4]);
                c.a[5] = c.abs(c.a[5]);
                c.cmp(c.a[4], c.a[5]);
                if c.c() {
                    c.a[4] = c.mov(c.a[5]);
                }
                c.a[4] = c.mov(c.a[4]);
                if !c.z() {
                    // (speed, routine) pairs: the first speed >= A4, or the
                    // last pair before the 0 end
                    c.a[5] = c.mov(c.a[2]);
                    loop {
                        let a5 = c.a[5];
                        c.a[3] = c.ld(a5, 1);
                        c.a[5] = a5.wrapping_add(0x20);
                        if c.z() {
                            c.a[5] = c.sub(c.a[5], 0x40);
                            break;
                        }
                        c.cmp(c.a[3], c.a[4]);
                        if !c.c() {
                            break;
                        }
                        c.a[5] = c.add(c.a[5], 0x20);
                    }
                    c.a[3] = c.ld(c.a[5], 1);
                }
                c.b[0] = c.ld(STAGE_LAYER_RATIOS, 1);
                if super::call_ptr(c, c.a[3], 0xFF94_9050) {
                    return;
                }
                return camera_after_layers(c);
            }
            L::Clear => {
                camera_speeds_clear(c);
                return camera_after_layers(c);
            }
        };
    }
}

/// After the layer routine: track y, sleep a frame.
pub fn camera_after_layers(c: &mut Ctx) {
    camera_y_track(c);
    wait(c);
}

/// Scroll y (scroll_yvel) to keep both fighters (their ground y while
/// in the air, flags bit 7) in view: up 1.5 px a frame toward shake_y
/// = 105F470, down when both are near it.
pub fn camera_y_track(c: &mut Ctx) {
    c.a[3] = c.ld(FLOOR_Y, 0);
    c.a[5] = c.ld(0x0105_F470, 0);
    c.a[6] = c.ld(P1_OBJ, 1);
    c.a[4] = c.ld(c.a[6] + FLAGS, 0);
    c.a[6] = c.ld(c.a[6] + YPOS_INT, 0);
    if c.btst(c.a[4], 7) {
        c.a[6] = c.ld(P1_PROC, 1);
        c.a[6] = c.ld(c.a[6] + 0x200, 0);
    }
    c.a[7] = c.ld(P2_OBJ, 1);
    c.a[4] = c.ld(c.a[7] + FLAGS, 0);
    c.a[7] = c.ld(c.a[7] + YPOS_INT, 0);
    if c.btst(c.a[4], 7) {
        c.a[7] = c.ld(P2_PROC, 1);
        c.a[7] = c.ld(c.a[7] + 0x200, 0);
    }
    c.a[0] = c.ld(SHAKE_Y, 0);
    c.a[1] = c.mov(c.a[0]);
    c.a[1] = c.add(c.a[1], 0x28);
    let v;
    'd: {
        c.cmp(c.a[6], c.a[1]);
        let near = c.cc(Cc::Le) || {
            c.cmp(c.a[7], c.a[1]);
            c.cc(Cc::Le)
        };
        if !near {
            c.cmp(c.a[0], c.a[5]);
            if c.z() {
                v = 0;
                break 'd;
            }
            if c.cc(Cc::Gt) {
                c.st_(SHAKE_Y, 0, c.a[5]);
                v = 0;
                break 'd;
            }
            v = 0x18000;
            break 'd;
        }
        c.a[5] = c.sub(c.a[5], 0x10);
        c.cmp(c.a[0], c.a[5]);
        if c.cc(Cc::Le) {
            v = 0;
            break 'd;
        }
        c.a[1] = c.sub(c.a[1], c.a[6]);
        c.a[1] = c.abs(c.a[1]);
        c.cmp(c.a[1], 2);
        if c.c() {
            v = 0;
            break 'd;
        }
        c.a[1] = c.sub(c.a[1], c.a[7]);
        c.a[1] = c.abs(c.a[1]);
        c.cmp(c.a[1], 2);
        if c.c() {
            v = 0;
            break 'd;
        }
        v = 0xFFFE_8000;
    }
    c.a[0] = if v == 0 { c.clr() } else { c.movi(v) };
    c.st_(SCROLL_YVEL, 1, c.a[0]);
}

pub fn camera_speeds_clear(c: &mut Ctx) {
    c.b[0] = c.clr();
    for a in [0x105D9B0, 0x105D990, 0x105D970, 0x105D950, 0x105D930, 0x105D910, 0x105D8F0, 0x105D8D0, 0x105D8B0] {
        c.st_(a, 1, 0);
    }
}

pub fn world_scroll(c: &mut Ctx) {
    c.a[2] = c.movi(0xFFD3_B660);
    c.a[4] = c.movi(0xFFD3_B6D0);
    c.a[0] = c.ld(0x0105_E350, 1);
    c.a[1] = c.movi(0xFFD3_B5F0);
    c.a[3] = c.ld(c.a[1] + 0x40, 1);
    c.cmp(c.a[3], c.a[0]);
    if c.z() {
        c.a[3] = c.ld(c.a[2] + 0x40, 1);
        c.a[4] = c.movi(0xFFD3_B740);
    }
    c.st_(0x0105_E350, 1, c.a[3]);
    c.a[3] = c.ld(c.a[4] + 0x40, 1);
    c.st_(0x0105_E290, 1, c.a[3]);
}

/// A2 = the rest timer, A0 = the meter, A1 = the shown bar: resting,
/// count down; else refill the meter by 1 (to 30h). Then bar_follow.
pub fn run_meter_tick(c: &mut Ctx) {
    c.a[5] = c.ld(c.a[2], 0);
    if !c.z() {
        c.a[5] = c.dec(c.a[5], 1);
        c.st_(c.a[2], 0, c.a[5]);
        return bar_follow(c);
    }
    c.a[5] = c.ld(c.a[0], 0);
    c.a[5] = c.inc(c.a[5], 1);
    c.cmp(c.a[5], 0x30);
    if !c.cc(Cc::Le) {
        c.a[5] = c.movi(0x30);
    }
    c.st_(c.a[0], 0, c.a[5]);
    bar_follow(c);
}

/// A0 = a value, A1 = its bar: the bar moves 1 a frame toward it (at
/// least 3 while it is above 0; down to 0 fast when it is 0; negative:
/// leave it).
pub fn bar_follow(c: &mut Ctx) {
    c.a[4] = c.ld(c.a[0], 0);
    if c.cc(Cc::Mi) {
        return;
    }
    if c.z() {
        c.a[5] = c.ld(c.a[1], 0);
        if !c.z() {
            c.a[5] = c.dec(c.a[5], 1);
            c.cmp(c.a[5], 3);
            if c.c() {
                c.a[5] = c.clr();
            }
        }
    } else {
        c.a[5] = c.ld(c.a[1], 0);
        c.cmp(c.a[5], c.a[4]);
        if !c.z() {
            let lo = c.c();
            c.a[6] = 1;
            if !lo {
                c.a[6] = c.neg(c.a[6]);
            }
            c.a[5] = c.add(c.a[5], c.a[6]);
        }
        c.cmp(c.a[5], 3);
        if c.c() {
            c.a[5] = c.movk(3);
        }
    }
    let a1 = c.a[1];
    c.st_(a1, 0, c.a[5]);
}

/// A0 = slot, A1 = its command list: run the next command (A3, its low
/// byte - 1 indexes the handlers at FFB59640; ROM).
pub fn sound_slot_play(c: &mut Ctx) {
    let a1 = c.a[1];
    c.a[3] = c.ld(a1, 0);
    c.a[1] = a1.wrapping_add(c.fsize(0));
    c.a[3] = c.sll(c.a[3], 16);
    c.a[3] = c.srl(c.a[3], 16);
    c.a[2] = c.mov(c.a[3]);
    c.a[2] = c.sll(c.a[2], 24);
    c.a[2] = c.srl(c.a[2], 24);
    c.a[2] = c.dec(c.a[2], 1);
    c.a[2] = c.sll(c.a[2], 5);
    c.a[2] = c.add(c.a[2], 0xFFB5_9640);
    c.a[2] = c.ld(c.a[2], 1);
    c.jump = Some(c.a[2]);
}

/// Each sound slot (state, timer +10h, command pointer +20h) whose timer
/// runs out goes on with its commands.
pub fn sound_slot_timers(c: &mut Ctx) {
    timers_from(c, 0);
}
pub fn sound_slot_timers_1(c: &mut Ctx) {
    timers_from(c, 1);
}
pub fn sound_slot_timers_2(c: &mut Ctx) {
    timers_from(c, 2);
}
pub fn sound_slot_timers_3(c: &mut Ctx) {
    timers_from(c, 3);
}

const SLOT_RET: [u32; 5] = [0xFFB5_9B40, 0xFFB5_9CA0, 0xFFB5_9E00, 0xFFB5_9F60, 0xFFB5_A0C0];

fn timers_from(c: &mut Ctx, k: usize) {
    for i in k..5 {
        let slot = 0x010B_90B0 + 0x40 * i as u32;
        c.a[0] = c.ld(slot + 0x10, 0);
        if c.z() {
            continue;
        }
        c.a[0] = c.dec(c.a[0], 1);
        c.st_(slot + 0x10, 0, c.a[0]);
        if !c.z() {
            if i == 3 {
                return;
            }
            continue;
        }
        c.a[1] = c.ld(slot + 0x20, 1);
        if c.z() {
            c.st_(slot, 0, c.a[1]);
            continue;
        }
        c.a[0] = c.movi(slot);
        if c.call(sound_slot_play, SLOT_RET[i]) {
            return;
        }
        if i >= 3 {
            return;
        }
    }
}

/// The camera while Scorpion (action 215h) teleports: scroll toward the
/// side his opponent is near, until a world edge; otherwise camera_proc.
pub fn scorpion_tele_camera(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x250, 1);
    c.a[7] = c.ld(c.a[0] + 0x1F0, 0);
    c.cmp(c.a[7], 0x215);
    if !c.z() {
        return camera_proc(c);
    }
    c.a[2] = c.ld(c.a[13] + 0x230, 1);
    c.a[3] = c.ld(0x0105_DAE0, 0);
    c.a[4] = c.mov(c.a[3]);
    c.a[4] = c.add(c.a[4], 0x167);
    c.a[3] = c.add(c.a[3], 0x28);
    c.a[0] = c.ld(c.a[2] + 0x90, 0);
    c.cmp(c.a[0], c.a[3]);
    let mut clear = false;
    if c.cc(Cc::Lt) {
        c.a[0] = c.ld(0x0105_F480, 0);
        c.a[1] = c.ld(0x0105_DAE0, 0);
        c.a[1] = c.sub(c.a[1], c.a[0]);
        c.a[1] = c.abs(c.a[1]);
        c.cmp(c.a[1], 6);
        if c.c() {
            clear = true;
        } else {
            c.b[0] = c.ld(0x0105_F4A0, 1);
            c.a[5] = c.movi(0xFF94_9C20);
        }
    } else {
        c.cmp(c.a[0], c.a[4]);
        if c.cc(Cc::Le) {
            clear = true;
        } else {
            c.a[0] = c.ld(0x0105_F490, 0);
            c.a[1] = c.ld(0x0105_DAE0, 0);
            c.a[1] = c.sub(c.a[1], c.a[0]);
            c.a[1] = c.abs(c.a[1]);
            c.cmp(c.a[1], 6);
            if c.c() {
                clear = true;
            } else {
                c.b[0] = c.ld(0x0105_F4A0, 1);
                c.a[5] = c.movi(0xFF94_9C90);
            }
        }
    }
    if clear {
        c.a[5] = c.movi(0xFF94_B110);
    }
    if super::call_ptr(c, c.a[5], 0xFF94_BE10) {
        return;
    }
    c.a[0] = c.clr();
    c.st_(0x0105_D870, 1, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF94_BEA0);
}

pub fn scorpion_tele_camera_next(c: &mut Ctx) {
    scorpion_tele_camera(c);
}
