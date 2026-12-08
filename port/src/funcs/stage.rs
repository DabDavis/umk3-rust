//! Stage set-up and stage animations (bridge, subway, temple ...).
//! (Drafted by tools/asm2rs.py from the disassembly, then checked with natcheck.)

#![allow(unused_imports)]
use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF95_F320, stage_init_subway),
    f!(0xFF95_6420, stage_init_graveyard),
    f!(0xFF95_9170, stage_init_bridge),
    f!(0xFF95_D250, stage_init_temple),
    f!(0xFF95_98B0, bridge_drift_proc),
    f!(0xFF95_98D0, bridge_drift_proc_b),
    f!(0xFF95_9910, bridge_drift_proc_c),
    f!(0xFF95_9A10, bridge_drift_proc_d),
    f!(0xFF95_9AB0, bridge_drift_proc_e),
    f!(0xFF95_9C10, bridge_drift_proc_f),
    f!(0xFF96_0810, stage_objs_list),
    f!(0xFF96_03D0, subway_trains_loop),
    f!(0xFF96_0420, subway_trains_loop_b),
    f!(0xFF96_0500, subway_trains_loop_c),
    f!(0xFF96_0580, subway_trains_loop_d),
    f!(0xFF96_06B0, subway_trains_loop_e),
    f!(0xFF96_2540, stage_objs_create),
    f!(0xFF99_1A50, crumble_kahn_proc),
    f!(0xFF99_1CF0, crumble_kahn_proc_b),
    f!(0xFFB3_AF60, rain_demo),
    f!(0xFF95_C060, scale_center_pos),
    f!(0xFF95_9F40, bridge_piece_proc),
    f!(0xFF95_A0D0, bridge_piece_proc_b),
    f!(0xFF95_9C20, bridge_obj_proc),
    f!(0xFF95_9CC0, bridge_obj_proc_b),
    f!(0xFF95_9DB0, bridge_piece_drift),
    f!(0xFF95_9EC0, bridge_piece_drift_b),
    f!(0xFF95_A120, bridge_spawner),
    f!(0xFF95_A1C0, bridge_spawner_b),
    f!(0xFF95_A2C0, bridge_piece_new),
    f!(0xFF95_CAB0, street_anim_obj),
    f!(0xFF95_CB70, street_anim_obj_b),
    f!(0xFF95_5690, stage_init_soul_chamber),
    f!(0xFF95_6AE0, graveyard_anim_loop),
    f!(0xFF95_6B80, graveyard_anim_loop_b),
    f!(0xFF95_6C30, graveyard_anim_loop_c),
    f!(0xFF95_9790, bridge_pieces_proc),
    f!(0xFF95_97B0, bridge_pieces_proc_b),
    f!(0xFF95_97F0, bridge_pieces_proc_c),
    f!(0xFF95_9810, bridge_pieces_proc_d),
    f!(0xFF95_98A0, bridge_pieces_proc_e),
    f!(0xFF95_D960, temple_anim_proc),
    f!(0xFF95_D9D0, temple_anim_proc_b),
    f!(0xFF95_DAC0, temple_anim_proc_c),
    f!(0xFF96_BE70, gradient_fade_in),
    f!(0xFF96_C030, gradient_fade_in_b),
    f!(0xFF99_1820, crumble_kahn_shot),
    f!(0xFF99_18F0, crumble_kahn_shot_b),
    f!(0xFF99_1960, crumble_kahn_shot_c),
    f!(0xFF95_FA00, subway_obj),
    f!(0xFF95_5850, soul_chamber_anim),
    f!(0xFF95_5900, soul_chamber_anim_b),
    f!(0xFF99_1770, crumble_stage),
    f!(0xFF95_96E0, bridge_sound_loop),
    f!(0xFF95_9780, bridge_sound_loop_b),
    f!(0xFF95_C9E0, rooftop_anim_obj),
    f!(0xFF95_E480, stage_init_rooftop),
    f!(0xFF95_3800, stage_init_river),
    f!(0xFF95_C940, stage_init_street),
    f!(0xFF9A_95C0, light_on),
    f!(0xFF95_1E20, stage_init_desert),
    f!(0xFF95_B760, stage_init_kahn_tower),
];

/// the subway's extra objects (FFCE3F00, FFCE4020 at y 190h in list 105DBB0 ...)
pub fn stage_init_subway(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_3F00);
    if c.call(super::create::stage_obj_alloc, 0xFF95_F380) {
        return;
    }
    c.a[4] = c.movi(0x00AC_0190);
    if c.call(super::obj::obj_set_xy, 0xFF95_F3E0) {
        return;
    }
    c.b[4] = c.movi(0x0105_DBB0);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_insert_list, 0xFF95_F450) {
        return;
    }
    c.a[5] = c.movi(0xFFCE_4020);
    if c.call(super::create::stage_obj_alloc, 0xFF95_F4B0) {
        return;
    }
    c.a[4] = c.movi(0x00C1_0190);
    if c.call(super::obj::obj_set_xy, 0xFF95_F510) {
        return;
    }
    c.b[4] = c.movi(0x0105_DBB0);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_insert_list, 0xFF95_F580) {
        return;
    }
    c.a[9] = c.movk(0x3);
    c.a[4] = c.movi(0x00AC_0180);
    stage_init_subway_f5c0(c);
}

fn stage_init_subway_f5c0(c: &mut Ctx) {
    loop {
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[4]);
        c.b[4] = c.movi(0x0105_DBF0);
        if super::call_ptr(c, 0xFF95_FA00, 0xFF95_F620) {  // subway_obj
            return;
        }
        c.a[4] = c.ld(c.sp, 1);
        c.a[4] = c.add(c.a[4], 0x0015_0000);
        c.b[4] = c.movi(0x0105_DBF0);
        if super::call_ptr(c, 0xFF95_FA00, 0xFF95_F6B0) {  // subway_obj
            return;
        }
        c.mmfm_sp(&[4]);
        c.a[4] = c.add(c.a[4], 0x1C0);
        c.a[9] = c.a[9].wrapping_sub(1);
        if c.a[9] != 0 {
            continue;
        }
        c.a[9] = c.movk(0x2);
        c.a[4] = c.movi(0x00AC_0260);
        return stage_init_subway_f740(c);
    }
}

fn stage_init_subway_f740(c: &mut Ctx) {
    loop {
        c.sp = c.sp.wrapping_sub(c.fsize(1));
        c.st_(c.sp, 1, c.a[4]);
        c.b[4] = c.movi(0x0105_DBD0);
        if super::call_ptr(c, 0xFF95_FA00, 0xFF95_F7A0) {  // subway_obj
            return;
        }
        c.a[4] = c.ld(c.sp, 1);
        c.a[4] = c.add(c.a[4], 0x0015_0000);
        c.b[4] = c.movi(0x0105_DBD0);
        if super::call_ptr(c, 0xFF95_FA00, 0xFF95_F830) {  // subway_obj
            return;
        }
        c.mmfm_sp(&[4]);
        c.a[4] = c.add(c.a[4], 0x1C0);
        c.a[9] = c.a[9].wrapping_sub(1);
        if c.a[9] != 0 {
            continue;
        }
        c.a[0] = c.movi(0xFF96_1530);
        if super::call_ptr(c, 0xFF96_0810, 0xFF95_F8D0) {  // stage_objs_list
            return;
        }
        c.a[10] = c.mov(c.a[0]);
        c.st_(0x0105_DB90, 1, c.a[10]);
        c.a[0] = c.movi(0xFF96_0A90);
        if super::call_ptr(c, 0xFF96_0810, 0xFF95_F960) {  // stage_objs_list
            return;
        }
        c.a[11] = c.mov(c.a[0]);
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF96_03D0);
        if c.call(super::process::process_create, 0xFF95_F9F0) {
            return;
        }
        return;
    }
}

pub fn stage_init_graveyard(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_6440);
    c.a[4] = c.movi(0x0018_0040);
    if c.call(super::create::obj_create_at, 0xFF95_64B0) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFF95_6AE0);
    if c.call(super::process::process_create, 0xFF95_6530) {
        return;
    }
    c.b[4] = c.movi(0x0105_DB10);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_insert_list, 0xFF95_65A0) {
        return;
    }
    c.a[0] = c.movk(0x3);
    if super::call_ptr(c, 0xFF96_A630, 0xFF95_65E0) {  // random
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x1);
    c.a[0] = c.sll(c.a[0], 0x5);
    c.a[0] = c.add(c.a[0], 0xFF95_68B0);
    c.a[10] = c.ld(c.a[0], 1);
    c.a[11] = c.movk(0x4);
    stage_init_graveyard_6650(c);
}

fn stage_init_graveyard_6650(c: &mut Ctx) {
    loop {
        c.a[0] = c.mov(c.a[11]);
        c.a[0] = c.sub(c.a[0], 0x1);
        c.a[0] = c.sll(c.a[0], 0x5);
        c.a[0] = c.add(c.a[0], c.a[10]);
        c.a[5] = c.ld(c.a[0], 1);
        if c.call(super::create::obj_create, 0xFF95_66D0) {
            return;
        }
        c.a[0] = c.mov(c.a[11]);
        c.a[0] = c.sub(c.a[0], 0x1);
        c.a[0] = c.sll(c.a[0], 0x4);
        c.a[0] = c.add(c.a[0], 0xFF95_6A90);
        let a = c.a[0];
        c.a[0] = c.a[0].wrapping_add(c.fsize(0));
        c.a[1] = c.ld(a, 0);
        c.a[0] = c.ld(0x0105_DAC0, 0);
        c.a[1] = c.add(c.a[1], c.a[0]);
        c.st_(c.a[8] + 0x90, 0, c.a[1]);
        c.a[0] = c.ld(0x0105_F460, 0);
        c.a[0] = c.sub(c.a[0], 0x58);
        c.st_(c.a[8] + 0xB0, 0, c.a[0]);
        c.b[4] = c.movi(0x0105_DAF0);
        c.a[0] = c.mov(c.a[8]);
        if c.call(super::objlist::obj_insert_list, 0xFF95_6880) {
            return;
        }
        c.a[11] = c.a[11].wrapping_sub(1);
        if c.a[11] != 0 {
            continue;
        }
        return;
    }
}

pub fn stage_init_bridge(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFF95_96E0);
    if c.call(super::process::process_create, 0xFF95_91F0) {
        return;
    }
    c.a[5] = c.movk(0x2);
    stage_init_bridge_9200(c);
}

fn stage_init_bridge_9200(c: &mut Ctx) {
    loop {
        c.a[9] = c.movi(0xFF95_AA00);
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_9790);
        if c.call(super::process::process_create, 0xFF95_92B0) {
            return;
        }
        c.a[9] = c.movi(0xFF95_AB60);
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_9790);
        if c.call(super::process::process_create, 0xFF95_9360) {
            return;
        }
        c.a[9] = c.movi(0xFF95_ACC0);
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_9790);
        if c.call(super::process::process_create, 0xFF95_9410) {
            return;
        }
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_9790);
        if c.call(super::process::process_create, 0xFF95_9490) {
            return;
        }
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_9790);
        if c.call(super::process::process_create, 0xFF95_9510) {
            return;
        }
        c.a[9] = c.movi(0xFF95_AA00);
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_98B0);
        if c.call(super::process::process_create, 0xFF95_95C0) {
            return;
        }
        c.a[9] = c.movi(0xFF95_AB60);
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_98B0);
        if c.call(super::process::process_create, 0xFF95_9670) {
            return;
        }
        c.a[5] = c.a[5].wrapping_sub(1);
        if c.a[5] != 0 {
            continue;
        }
        c.a[6] = c.movi(0xFF95_A5E0);
        return super::jump_ptr(c, 0xFF96_2390);
    }
}

pub fn stage_init_temple(c: &mut Ctx) {
    c.a[10] = c.movk(0xA);
    c.a[11] = c.movi(0xFFFF_FFFF);
    stage_init_temple_d280(c);
}

fn stage_init_temple_d280(c: &mut Ctx) {
    loop {
        c.a[5] = c.movi(0xFFCE_93C0);
        c.a[6] = c.movi(0xFFD2_A030);
        if c.call(super::create::obj_create, 0xFF95_D310) {
            return;
        }
        c.st_(c.a[8] + 0x90, 0, c.a[11]);
        c.a[0] = c.movi(0xB8);
        c.st_(c.a[8] + 0xB0, 0, c.a[0]);
        c.b[4] = c.movi(0x0105_DB50);
        c.a[0] = c.mov(c.a[8]);
        if c.call(super::objlist::obj_insert_list, 0xFF95_D3E0) {
            return;
        }
        c.a[9] = c.mov(c.a[8]);
        c.a[5] = c.movi(0xFFCE_9330);
        if c.call(super::create::obj_create, 0xFF95_D450) {
            return;
        }
        c.b[4] = c.movi(0x0105_DB50);
        c.a[0] = c.mov(c.a[8]);
        if c.call(super::objlist::obj_insert_list, 0xFF95_D4C0) {
            return;
        }
        c.a[0] = c.ld(c.a[9] + 0x90, 0);
        c.a[0] = c.add(c.a[0], 0x7);
        c.st_(c.a[8] + 0x90, 0, c.a[0]);
        c.a[0] = c.ld(c.a[9] + 0xB0, 0);
        c.a[0] = c.sub(c.a[0], 0xC);
        c.st_(c.a[8] + 0xB0, 0, c.a[0]);
        c.a[1] = c.movi(0x8);
        c.a[7] = c.movi(0xFF95_D960);
        if c.call(super::process::process_create, 0xFF95_D5F0) {
            return;
        }
        c.a[11] = c.add(c.a[11], 0x96);
        c.a[10] = c.a[10].wrapping_sub(1);
        if c.a[10] != 0 {
            continue;
        }
        c.a[6] = c.movi(0xFF95_D690);
        if super::call_ptr(c, 0xFF96_2540, 0xFF95_D680) {  // stage_objs_create
            return;
        }
        return;
    }
}

/// stage_init_bridge's process: pieces drift (bridge_piece_drift) by their xvel, speeds capped at 3.0
pub fn bridge_drift_proc(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF95_A120, 0xFF95_98D0) {  // bridge_spawner
        return;
    }
    bridge_drift_proc_b(c);
}

pub fn bridge_drift_proc_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF95_A2C0, 0xFF95_98F0) {  // bridge_piece_new
        return;
    }
    if super::call_ptr(c, 0xFF95_9F40, 0xFF95_9910) {  // bridge_piece_proc
        return;
    }
    bridge_drift_proc_c(c);
}

pub fn bridge_drift_proc_c(c: &mut Ctx) {
    c.a[10] = c.movi(0xFFFF_D800);
    bridge_drift_proc_9930(c);
}

fn bridge_drift_proc_9930(c: &mut Ctx) {
    c.a[1] = c.movi(0xFFFF_C000);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.abs(c.a[0]);
    c.cmp(c.a[0], 0x8000);
    if c.cc(Cc::Hi) {
        return bridge_drift_proc_99e0(c);
    }
    c.a[10] = c.movi(0x5000);
    bridge_drift_proc_99e0(c);
}

fn bridge_drift_proc_99e0(c: &mut Ctx) {
    c.a[2] = c.mov(c.a[10]);
    if super::call_ptr(c, 0xFF95_9DB0, 0xFF95_9A10) {  // bridge_piece_drift
        return;
    }
    bridge_drift_proc_d(c);
}

pub fn bridge_drift_proc_d(c: &mut Ctx) {
    c.cmp(c.a[1], 0xFFFE_0000);
    if c.cc(Cc::Gt) {
        return bridge_drift_proc_9930(c);
    }
    bridge_drift_proc_9a50(c);
}

fn bridge_drift_proc_9a50(c: &mut Ctx) {
    c.a[1] = c.movi(0x3000);
    c.a[2] = c.movi(0x3000);
    if super::call_ptr(c, 0xFF95_9DB0, 0xFF95_9AB0) {  // bridge_piece_drift
        return;
    }
    bridge_drift_proc_e(c);
}

pub fn bridge_drift_proc_e(c: &mut Ctx) {
    c.cmp(c.a[2], 0x0003_0000);
    if c.cc(Cc::Lt) {
        return bridge_drift_proc_9b20(c);
    }
    c.a[2] = c.movi(0x0003_0000);
    bridge_drift_proc_9b20(c);
}

fn bridge_drift_proc_9b20(c: &mut Ctx) {
    c.cmp(c.a[1], 0x0003_0000);
    if c.cc(Cc::Lt) {
        return bridge_drift_proc_9a50(c);
    }
    c.a[1] = c.movi(0x3000);
    c.a[2] = c.movi(0xFFFF_E000);
    super::pstk_call(c, 0xFF95_9BA0, 0xFF95_9C20);  // bridge_obj_proc
}

pub fn bridge_drift_proc_f(c: &mut Ctx) {
    bridge_drift_proc_b(c);
}

/// A0 = list of (image, x, y) until 0: objects created into a chain (subway)
pub fn stage_objs_list(c: &mut Ctx) {
    c.a[1] = c.ld(0x0106_08C0, 1);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[1]);
    c.a[9] = c.clr();
    stage_objs_list_0860(c);
}

fn stage_objs_list_0860(c: &mut Ctx) {
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[5] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return stage_objs_list_0a30(c);
    }
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[6] = c.ld(a, 1);
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[4] = c.ld(a, 1);
    c.mmtm_sp(&[0, 4]);
    if c.call(super::create::obj_create, 0xFF96_08F0) {
        return;
    }
    c.mmfm_sp(&[0, 4]);
    if c.call(super::obj::obj_set_xy, 0xFF96_0940) {
        return;
    }
    let a = c.a[0];
    c.a[0] = c.a[0].wrapping_add(c.fsize(1));
    c.a[4] = c.ld(a, 1);
    if c.cc(Cc::Eq) {
        return stage_objs_list_0990(c);
    }
    if c.call(super::objfx::obj_flip_x_parts, 0xFF96_0990) {
        return;
    }
    stage_objs_list_0990(c);
}

fn stage_objs_list_0990(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[0]);
    c.a[0] = c.mov(c.a[8]);
    c.a[9] = c.mov(c.a[9]);
    if c.cc(Cc::Eq) {
        return stage_objs_list_09f0(c);
    }
    c.st_(c.a[9], 1, c.a[8]);
    stage_objs_list_09f0(c);
}

fn stage_objs_list_09f0(c: &mut Ctx) {
    c.a[9] = c.mov(c.a[8]);
    c.mmfm_sp(&[0]);
    stage_objs_list_0860(c);
}

fn stage_objs_list_0a30(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.st_(c.a[9], 1, c.a[0]);
    c.mmfm_sp(&[0]);
}

/// stage_init_subway's process: after 40h frames, subway_train_proc both ways five times, random gaps
pub fn subway_trains_loop(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    if c.call(super::process::process_sleep, 0xFF96_0420) {
        return;
    }
    subway_trains_loop_b(c);
}

pub fn subway_trains_loop_b(c: &mut Ctx) {
    c.a[9] = c.ld(0x0105_DBF0, 1);
    subway_trains_loop_0450(c);
}

fn subway_trains_loop_0450(c: &mut Ctx) {
    c.a[0] = c.movk(0x5);
    subway_trains_loop_0460(c);
}

fn subway_trains_loop_0460(c: &mut Ctx) {
    c.st_(c.a[13] + 0x1E0, 0, c.a[0]);
    c.a[8] = c.mov(c.a[10]);
    super::pstk_call(c, 0xFF96_0490, 0xFF96_06C0);  // subway_train_proc
}

pub fn subway_trains_loop_c(c: &mut Ctx) {
    c.a[8] = c.mov(c.a[11]);
    super::pstk_call(c, 0xFF96_0510, 0xFF96_06C0);  // subway_train_proc
}

pub fn subway_trains_loop_d(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[13] + 0x1E0, 0);
    c.a[0] = c.a[0].wrapping_sub(1);
    if c.a[0] != 0 {
        return subway_trains_loop_0460(c);
    }
    c.st_(0x0105_DBF0, 1, c.a[9]);
    c.st_(0x0105_DB90, 1, c.a[10]);
    c.a[0] = c.movi(0x20);
    if super::call_ptr(c, 0xFF96_A630, 0xFF96_0660) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x20);
    if c.call(super::process::process_sleep, 0xFF96_06B0) {
        return;
    }
    subway_trains_loop_e(c);
}

pub fn subway_trains_loop_e(c: &mut Ctx) {
    subway_trains_loop_0450(c);
}

/// A6 = list of (count?, x/y, image list) until 0: objects (rooftop, temple, Kahn's tower)
pub fn stage_objs_create(c: &mut Ctx) {
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(0));
    c.a[3] = c.ld(a, 0);
    if c.cc(Cc::Eq) {
        return super::jump_ptr(c, 0xFF96_2A90);
    }
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(1));
    c.a[4] = c.ld(a, 1);
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(1));
    c.a[9] = c.ld(a, 1);
    let a = c.a[9];
    c.a[9] = c.a[9].wrapping_add(c.fsize(1));
    c.a[5] = c.ld(a, 1);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[4]);
    if c.call(super::create::obj_create, 0xFF96_25D0) {
        return;
    }
    c.mmfm_sp(&[4]);
    if c.call(super::obj::obj_set_xy, 0xFF96_2620) {
        return;
    }
    c.btst(c.a[3], 0xF);
    if c.cc(Cc::Eq) {
        return stage_objs_create_26d0(c);
    }
    c.a[3] = c.and(c.a[3], 0x7FFF);
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[6]);
    if c.call(super::objfx::obj_flip_x_parts, 0xFF96_26B0) {
        return;
    }
    c.mmfm_sp(&[6]);
    stage_objs_create_26d0(c);
}

fn stage_objs_create_26d0(c: &mut Ctx) {
    let a = c.a[6];
    c.a[6] = c.a[6].wrapping_add(c.fsize(1));
    c.a[0] = c.ld(a, 1);
    c.b[4] = c.mov(c.a[0]);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_insert_list, 0xFF96_2730) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFF95_A530);
    if c.call(super::process::process_create, 0xFF96_27B0) {
        return;
    }
    c.st_(c.a[0] + 0x80, 0, c.a[3]);
    stage_objs_create(c);
}

/// recreate Kahn's fighter (the side with char 19h), processes 1 / 2 killed, at the view centre
pub fn crumble_kahn_proc(c: &mut Ctx) {
    c.b[0] = c.movi(0xFFB0_1AF0);
    c.a[0] = c.ld(0x0106_0A30, 0);
    c.cmp(c.a[0], 0x19);
    if c.cc(Cc::Eq) {
        return crumble_kahn_proc_1b10(c);
    }
    c.b[0] = c.movi(0xFFB0_1E30);
    crumble_kahn_proc_1b10(c);
}

fn crumble_kahn_proc_1b10(c: &mut Ctx) {
    if super::call_ptr(c, c.b[0], 0xFF99_1B20) {
        return;
    }
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_kill_id, 0xFF99_1B70) {
        return;
    }
    c.a[0] = c.movi(0x2);
    if c.call(super::process::process_kill_id, 0xFF99_1BC0) {
        return;
    }
    if super::call_ptr(c, 0xFF99_2040, 0xFF99_1BE0) {  // obj_to_view_centre
        return;
    }
    c.a[9] = c.movk(0x6);
    c.a[14] = c.movk(0x3);
    if c.call(super::throw::char_anim_segment, 0xFF99_1C30) {
        return;
    }
    if c.call(super::anim::anim_step, 0xFF99_1C60) {
        return;
    }
    c.a[0] = c.movi(0x5);
    super::pstk_call(c, 0xFF99_1C80, 0xFF9B_B540);  // anim_play
}

pub fn crumble_kahn_proc_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// (attract, seen frame 1754 with --snap: "RAIN" in the HUD, purple ninja vs Shao Kahn)
pub fn rain_demo(c: &mut Ctx) {
    c.a[0] = c.movi(0xFFB3_B2B0);
    if c.call(super::animcmd::palette_temp, 0xFFB3_AFC0) {
        return;
    }
    c.a[0] = c.ld(c.a[13] + 0x210, 0);
    c.a[0] = c.and(c.a[0], 0xFFFF_FFDF);
    c.st_(c.a[13] + 0x210, 0, c.a[0]);
    c.a[0] = c.clr();
    c.a[0] = c.movk(0x1A);
    c.st_(0x0106_0A30, 0, c.a[0]);
    if c.call(super::hud::hud_redraw, 0xFFB3_B0B0) {
        return;
    }
    if super::call_ptr(c, 0xFF9A_34C0, 0xFFB3_B0E0) {  // hud_names_redraw
        return;
    }
    super::jump_ptr(c, 0xFFB3_B0E0);  // demo_run_punch
}

/// as banner_scale_pos: x = C7h - (A11 / (A9 & FFFFh)) / 2, y = 4Eh - ...
pub fn scale_center_pos(c: &mut Ctx) {
    c.a[1] = c.mov(c.a[11]);
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.zext(c.a[3], 0);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
    c.a[2] = c.movi(0xC7);
    c.a[1] = c.srl(c.a[1], 0x1);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.st_(c.a[8] + 0x90, 0, c.a[2]);
    c.a[1] = c.mov(c.a[10]);
    c.a[3] = c.mov(c.a[9]);
    c.a[3] = c.srl(c.a[3], 0x10);
    c.a[1] = c.divs_odd(c.a[3], c.a[1]);
    c.a[2] = c.movi(0x4E);
    c.a[1] = c.srl(c.a[1], 0x1);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.st_(c.a[8] + 0xB0, 0, c.a[2]);
}

/// random drift, anim with random 0..30h frame waits
pub fn bridge_piece_proc(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.a[0] = c.movi(0x0002_0000);
    if super::call_ptr(c, 0xFF96_A6C0, 0xFF95_9FC0) {  // random_signed
        return;
    }
    c.a[0] = c.sub(c.a[0], 0x4000);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.movi(0x20);
    c.a[1] = c.movi(0x8);
    if super::call_ptr(c, 0xFF9A_F680, 0xFF95_A070) {  // random_range
        return;
    }
    c.a[10] = c.mov(c.a[0]);
    bridge_piece_proc_a080(c);
}

fn bridge_piece_proc_a080(c: &mut Ctx) {
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF95_A0D0) {
        return;
    }
    bridge_piece_proc_b(c);
}

pub fn bridge_piece_proc_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFF95_A100) {
        return;
    }
    c.a[10] = c.a[10].wrapping_sub(1);
    if c.a[10] != 0 {
        return bridge_piece_proc_a080(c);
    }
    c.jump = Some(c.a[11]);
}

/// (bridge) anim_tick each frame, a layer offset (105xxxx)
pub fn bridge_obj_proc(c: &mut Ctx) {
    c.st_(c.a[13] + 0x230, 0, c.a[1]);
    c.st_(c.a[13] + 0x250, 0, c.a[2]);
    bridge_obj_proc_9c60(c);
}

fn bridge_obj_proc_9c60(c: &mut Ctx) {
    c.a[1] = c.ld(c.a[13] + 0x230, 0);
    c.a[2] = c.ld(c.a[13] + 0x250, 0);
    if super::call_ptr(c, 0xFF95_9DB0, 0xFF95_9CC0) {  // bridge_piece_drift
        return;
    }
    bridge_obj_proc_b(c);
}

pub fn bridge_obj_proc_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFF95_9CF0) {
        return;
    }
    c.a[1] = c.ld(0x0105_DAC0, 0);
    c.a[1] = c.add(c.a[1], 0x18F);
    c.a[0] = c.ld(c.a[8] + 0x90, 0);
    c.cmp(c.a[0], c.a[1]);
    if c.cc(Cc::Lt) {
        return bridge_obj_proc_9c60(c);
    }
    super::pstk_ret(c, 0xFF95_9DA0);
}

/// random drift (xvel +-2.0), random 8..28h frames
pub fn bridge_piece_drift(c: &mut Ctx) {
    c.a[0] = c.ld(c.a[8] + 0x60, 1);
    c.a[0] = c.add(c.a[0], c.a[2]);
    c.st_(c.a[8] + 0x60, 1, c.a[0]);
    c.a[0] = c.ld(c.a[8] + 0x40, 1);
    c.a[0] = c.add(c.a[0], c.a[1]);
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
    c.mmfm_sp(&[11]);
    c.a[0] = c.movi(0x1);
    if c.call(super::process::process_sleep, 0xFF95_9EC0) {
        return;
    }
    bridge_piece_drift_b(c);
}

pub fn bridge_piece_drift_b(c: &mut Ctx) {
    if c.call(super::anim::anim_tick, 0xFF95_9EF0) {
        return;
    }
    c.a[1] = c.ld(c.a[8] + 0x40, 1);
    c.a[2] = c.ld(c.a[8] + 0x60, 1);
    c.jump = Some(c.a[11]);
}

/// random waits, new objects drifting (random x 40h..C0h, speed 4.0..8.0)
pub fn bridge_spawner(c: &mut Ctx) {
    c.mmfm_sp(&[11]);
    c.a[0] = c.movi(0x30);
    if super::call_ptr(c, 0xFF96_A630, 0xFF95_A190) {  // random
        return;
    }
    if c.call(super::process::process_sleep, 0xFF95_A1C0) {
        return;
    }
    bridge_spawner_b(c);
}

pub fn bridge_spawner_b(c: &mut Ctx) {
    c.a[0] = c.movk(0x4);
    if c.call(super::anim::anim_set_rate, 0xFF95_A200) {
        return;
    }
    c.a[5] = c.ld(c.a[9], 1);
    if c.call(super::create::obj_create, 0xFF95_A240) {
        return;
    }
    c.b[4] = c.movi(0x0105_DB90);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_insert_list, 0xFF95_A2B0) {
        return;
    }
    c.jump = Some(c.a[11]);
}

pub fn bridge_piece_new(c: &mut Ctx) {
    c.a[4] = c.movi(0xFFF0);
    c.a[0] = c.movi(0x40);
    c.a[1] = c.movi(0x80);
    if super::call_ptr(c, 0xFF9A_F680, 0xFF95_A360) {  // random_range
        return;
    }
    c.a[0] = c.sll(c.a[0], 0x10);
    c.a[4] = c.addxy(c.a[4], c.a[0]);
    if c.call(super::bg::obj_set_xy_scrolled, 0xFF95_A3A0) {
        return;
    }
    c.a[0] = c.movi(0x0004_0000);
    c.a[1] = c.movi(0x0004_0000);
    if super::call_ptr(c, 0xFF9A_F680, 0xFF95_A430) {  // random_range
        return;
    }
    c.st_(c.a[8] + 0x40, 1, c.a[0]);
}

/// stage_init_street's process: object FFCE87B0 at (1FFh, -0Dh) in layer 105DB50, anim_play_b FF95CC60 (6)
pub fn street_anim_obj(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_87B0);
    c.a[4] = c.movi(0xFFF3_01FF);
    if c.call(super::create::obj_create_xy, 0xFF95_CB40) {
        return;
    }
    c.b[4] = c.movi(0x0105_DB50);
    street_anim_obj_b(c);
}

pub fn street_anim_obj_b(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_insert_list, 0xFF95_CBB0) {
        return;
    }
    c.a[9] = c.movi(0xFF95_CC60);
    c.a[0] = c.movk(0x6);
    super::pstk_call(c, 0xFF95_CBF0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn stage_init_soul_chamber(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_4E60);
    if c.call(super::create::obj_create, 0xFF95_56F0) {
        return;
    }
    c.a[4] = c.movi(0x0048_02C8);
    if c.call(super::obj::obj_set_xy, 0xFF95_5750) {
        return;
    }
    c.b[4] = c.movi(0x0105_DBB0);
    c.a[0] = c.mov(c.a[8]);
    if c.call(super::objlist::obj_insert_list, 0xFF95_57C0) {
        return;
    }
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFF95_5850);
    if c.call(super::process::process_create, 0xFF95_5840) {
        return;
    }
}

/// stage_init_graveyard's process: sleep 40h-80h frames (random), anim_play_b FF956C40 (5), again
pub fn graveyard_anim_loop(c: &mut Ctx) {
    c.a[0] = c.movi(0x40);
    c.a[1] = c.movi(0x40);
    if super::call_ptr(c, 0xFF9A_F680, 0xFF95_6B50) {  // random_range
        return;
    }
    if c.call(super::process::process_sleep, 0xFF95_6B80) {
        return;
    }
    graveyard_anim_loop_b(c);
}

pub fn graveyard_anim_loop_b(c: &mut Ctx) {
    c.a[9] = c.movi(0xFF95_6C40);
    c.a[0] = c.movk(0x5);
    super::pstk_call(c, 0xFF95_6BC0, 0xFF9B_BDE0);  // anim_play_b
}

pub fn graveyard_anim_loop_c(c: &mut Ctx) {
    graveyard_anim_loop(c);
}

/// stage_init_bridge's process: bridge_spawner, bridge_piece_new / _proc, bridge_obj_proc
pub fn bridge_pieces_proc(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF95_A120, 0xFF95_97B0) {  // bridge_spawner
        return;
    }
    bridge_pieces_proc_b(c);
}

pub fn bridge_pieces_proc_b(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF95_A2C0, 0xFF95_97D0) {  // bridge_piece_new
        return;
    }
    if super::call_ptr(c, 0xFF95_9F40, 0xFF95_97F0) {  // bridge_piece_proc
        return;
    }
    bridge_pieces_proc_c(c);
}

pub fn bridge_pieces_proc_c(c: &mut Ctx) {
    if super::call_ptr(c, 0xFF95_9F40, 0xFF95_9810) {  // bridge_piece_proc
        return;
    }
    bridge_pieces_proc_d(c);
}

pub fn bridge_pieces_proc_d(c: &mut Ctx) {
    c.a[1] = c.clr();
    c.a[2] = c.clr();
    super::pstk_call(c, 0xFF95_9830, 0xFF95_9C20);  // bridge_obj_proc
}

pub fn bridge_pieces_proc_e(c: &mut Ctx) {
    bridge_pieces_proc_b(c);
}

/// stage_init_temple's process: random sleep, anim_play_b FF95DAF0 (3-4 times), then idle
pub fn temple_anim_proc(c: &mut Ctx) {
    c.a[0] = c.movk(0xA);
    if super::call_ptr(c, 0xFF96_A630, 0xFF95_D9A0) {  // random
        return;
    }
    if c.call(super::process::process_sleep, 0xFF95_D9D0) {
        return;
    }
    temple_anim_proc_b(c);
}

pub fn temple_anim_proc_b(c: &mut Ctx) {
    c.a[9] = c.movi(0xFF95_DAF0);
    c.a[0] = c.movk(0x2);
    if super::call_ptr(c, 0xFF96_A630, 0xFF95_DA40) {  // random
        return;
    }
    c.a[0] = c.add(c.a[0], 0x3);
    super::pstk_call(c, 0xFF95_DA50, 0xFF9B_BDE0);  // anim_play_b
}

pub fn temple_anim_proc_c(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF9B_8550);  // process_idle
}

/// gradient_backdrop: FF96C590 / FF96C1E0 setups, frame_task_on, fade_in_proc (process 101h), sleep 3
pub fn gradient_fade_in(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF96_EBA0);
    if super::call_ptr(c, 0xFF96_C590, 0xFF96_BED0) {  // palette_fade_set
        return;
    }
    if c.call(super::obj::frame_task_on, 0xFF96_BF00) {
        return;
    }
    c.a[0] = c.movi(0xFF96_EBC0);
    if super::call_ptr(c, 0xFF96_C1E0, 0xFF96_BF60) {  // palette_fade_ramp
        return;
    }
    c.a[1] = c.movi(0x101);
    c.a[7] = c.movi(0xFF96_C050);
    if c.call(super::process::process_create, 0xFF96_BFE0) {
        return;
    }
    c.a[0] = c.movi(0x3);
    if c.call(super::process::process_sleep, 0xFF96_C030) {
        return;
    }
    gradient_fade_in_b(c);
}

pub fn gradient_fade_in_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_EB70);
}

/// stage FF9542C0, process 100h crumble_kahn_proc, shake_screen(A11), wait A10 frames
pub fn crumble_kahn_shot(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF95_42C0);
    if super::call_ptr(c, 0xFF99_1990, 0xFF99_1870) {  // kahn_crumble_bg
        return;
    }
    c.a[1] = c.movi(0x100);
    c.a[7] = c.movi(0xFF99_1A50);
    if c.call(super::process::process_create, 0xFF99_18F0) {
        return;
    }
    crumble_kahn_shot_b(c);
}

pub fn crumble_kahn_shot_b(c: &mut Ctx) {
    if c.call(super::attack::shake_screen, 0xFF99_1920) {
        return;
    }
    c.a[0] = c.mov(c.a[10]);
    if c.call(super::process::process_sleep, 0xFF99_1960) {
        return;
    }
    crumble_kahn_shot_c(c);
}

pub fn crumble_kahn_shot_c(c: &mut Ctx) {
    super::pstk_ret(c, 0xFF99_1980);
}

/// stage_init_subway: a stage object (FFCE3F90 ...) through stage_obj_alloc, placed, listed
pub fn subway_obj(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[4]);
    c.a[5] = c.movi(0xFFCE_3F90);
    if c.call(super::create::stage_obj_alloc, 0xFF95_FA70) {
        return;
    }
    c.mmfm_sp(&[4]);
    if c.call(super::obj::obj_set_xy, 0xFF95_FAC0) {
        return;
    }
    c.a[0] = c.mov(c.a[8]);
    super::jump_ptr(c, 0xFF80_7170);  // obj_insert_list
}

/// stage_init_soul_chamber's process: anim_play_b FF955930 (4), then die
pub fn soul_chamber_anim(c: &mut Ctx) {
    c.a[9] = c.movi(0xFF95_5930);
    c.a[0] = c.movk(0x4);
    super::pstk_call(c, 0xFF95_5890, 0xFF9B_BDE0);  // anim_play_b
}

pub fn soul_chamber_anim_b(c: &mut Ctx) {
    super::jump_ptr(c, 0xFF96_9950);  // process_die
}

/// bg_clear, stage_bg_load(A9), shake_screen(A11), wait A10 frames
pub fn crumble_stage(c: &mut Ctx) {
    c.sp = c.sp.wrapping_sub(c.fsize(1));
    c.st_(c.sp, 1, c.a[11]);
    if c.call(super::bg::bg_clear, 0xFF99_17B0) {
        return;
    }
    c.a[11] = c.mov(c.a[9]);
    if c.call(super::bg::stage_bg_load, 0xFF99_17F0) {
        return;
    }
    c.mmfm_sp(&[11]);
    super::jump_ptr(c, 0xFF99_18F0);
}

/// stage_init_bridge's process: sound 5 every C8h frames
pub fn bridge_sound_loop(c: &mut Ctx) {
    c.a[0] = c.movi(0x5);
    if c.call(super::sound::sound_call, 0xFF95_9730) {
        return;
    }
    c.a[0] = c.movi(0xC8);
    if c.call(super::process::process_sleep, 0xFF95_9780) {
        return;
    }
    bridge_sound_loop_b(c);
}

pub fn bridge_sound_loop_b(c: &mut Ctx) {
    bridge_sound_loop(c);
}

/// stage_init_rooftop's process: object FFCE87B0 at (A8h, -10h) in layer 105DB30, animated
pub fn rooftop_anim_obj(c: &mut Ctx) {
    c.a[5] = c.movi(0xFFCE_87B0);
    c.a[4] = c.movi(0xFFF0_00A8);
    if c.call(super::create::obj_create_xy, 0xFF95_CA70) {
        return;
    }
    c.b[4] = c.movi(0x0105_DB30);
    super::jump_ptr(c, 0xFF95_CB70);
}

pub fn stage_init_rooftop(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFF95_C9E0);
    if c.call(super::process::process_create, 0xFF95_E500) {
        return;
    }
    c.a[6] = c.movi(0xFF95_E550);
    super::jump_ptr(c, 0xFF96_2540);  // stage_objs_create
}

pub fn stage_init_river(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFF95_3A80);
    if c.call(super::process::process_create, 0xFF95_3880) {
        return;
    }
}

pub fn stage_init_street(c: &mut Ctx) {
    c.a[1] = c.movi(0x8);
    c.a[7] = c.movi(0xFF95_CAB0);
    if c.call(super::process::process_create, 0xFF95_C9C0) {
        return;
    }
    super::jump_ptr(c, 0xFF95_9170);  // stage_init_bridge
}

/// frame_hook = world_scroll, world_layers back
pub fn light_on(c: &mut Ctx) {
    c.a[0] = c.movi(0xFF9A_2E20);
    c.st_(0x0105_D850, 1, c.a[0]);
    c.st_(0x0105_D830, 1, c.a[10]);
}

/// stages 2, 0Eh, 12h
pub fn stage_init_desert(c: &mut Ctx) {
    c.a[6] = c.movi(0xFF95_1E70);
    super::jump_ptr(c, 0xFF96_2390);
}

pub fn stage_init_kahn_tower(c: &mut Ctx) {
    c.a[6] = c.movi(0xFF95_B7B0);
    super::jump_ptr(c, 0xFF96_2540);  // stage_objs_create
}
