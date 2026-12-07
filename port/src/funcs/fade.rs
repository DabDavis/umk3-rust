//! Palette fades (FF96D700-FF96EB60): a fade process steps a palette's
//! brightness through a list of levels, one per frame, and colour_scale
//! scales one 15-bit colour.

use super::palette::pal_queue_add;
use super::process::{process_die, process_sleep};
use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF96_D700, fade_step_proc),
    f!(0xFF96_D870, fade_step_slept),
    f!(0xFF96_D8D0, fade_step_done),
    f!(0xFF96_D900, fade_palette_step),
    f!(0xFF96_E990, colour_scale),
    f!(0xFF96_E630, fade_out_proc),
    f!(0xFF96_E760, fade_out_next),
    f!(0xFF96_E7A0, fade_proc),
    f!(0xFF96_E880, fade_next),
];

/// The process: A8 = palette (count word, colours), A9 = palette number
/// (low byte), A11 = the levels (words, 80h = full; negative ends), A13 =
/// the process. Each frame the palette scaled to the next level goes to
/// the process's buffer (+100h) and then to the upload queue.
pub fn fade_step_proc(c: &mut Ctx) {
    c.a[9] = c.sll(c.a[9], 0x18);
    c.a[9] = c.srl(c.a[9], 0x10);
    step(c);
}

pub fn fade_step_slept(c: &mut Ctx) {
    step(c);
}

pub fn fade_step_done(c: &mut Ctx) {
    process_die(c);
}

fn step(c: &mut Ctx) {
    let p = c.a[11];
    c.a[2] = c.ld(p, 0);
    c.a[11] = p.wrapping_add(c.fsize(0));
    if c.cc(Cc::Mi) {
        c.a[0] = c.movi(1);
        c.call(process_sleep, 0xFF96_D8D0);
        return;
    }
    c.a[0] = c.mov(c.a[13]);
    c.a[0] = c.add(c.a[0], 0x100);
    c.a[1] = c.mov(c.a[8]);
    c.call(fade_palette_step, 0xFF96_D7A0);
    c.a[1] = c.mov(c.a[9]);
    c.a[0] = c.mov(c.a[13]);
    c.a[0] = c.add(c.a[0], 0x100);
    let p = c.a[0];
    c.a[2] = c.ld(p, 0);
    c.a[0] = p.wrapping_add(c.fsize(0));
    c.call(pal_queue_add, 0xFF96_D820);
    c.a[0] = c.movi(1);
    c.call(process_sleep, 0xFF96_D870);
}

/// A1 = palette (count word, colours), A2 = level (80h = unchanged): the
/// count and the colours times A2/80h, each component capped, to A0.
pub fn fade_palette_step(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9, 10, 11]);
    let p = c.a[1];
    c.a[14] = c.ld(p, 0);
    c.a[1] = p.wrapping_add(c.fsize(0));
    let (d, v) = (c.a[0], c.a[14]);
    c.st_(d, 0, v);
    c.a[0] = d.wrapping_add(c.fsize(0));
    c.a[14] = c.sll(c.a[14], 0x17);
    c.a[14] = c.srl(c.a[14], 0x17);
    c.a[4] = c.movi(0x7C00);
    c.a[6] = c.movi(0x3E0);
    c.a[8] = c.movi(0x1F);
    c.a[9] = c.mov(c.a[4]);
    c.a[10] = c.mov(c.a[6]);
    c.a[11] = c.mov(c.a[8]);
    c.a[9] = c.sll(c.a[9], 7);
    c.a[10] = c.sll(c.a[10], 7);
    c.a[11] = c.sll(c.a[11], 7);
    loop {
        let p = c.a[1];
        c.a[3] = c.ld(p, 0);
        c.a[1] = p.wrapping_add(c.fsize(0));
        c.a[5] = c.mov(c.a[3]);
        c.a[7] = c.mov(c.a[3]);
        c.a[3] = c.and(c.a[3], c.a[4]);
        c.a[5] = c.and(c.a[5], c.a[6]);
        c.a[7] = c.and(c.a[7], c.a[8]);
        c.a[3] = c.mpyu(c.a[2], c.a[3]) as u32;
        c.a[5] = c.mpyu(c.a[2], c.a[5]) as u32;
        c.a[7] = c.mpyu(c.a[2], c.a[7]) as u32;
        c.cmp(c.a[3], c.a[9]);
        if !c.cc(Cc::Le) {
            c.a[3] = c.mov(c.a[9]);
        }
        c.cmp(c.a[5], c.a[10]);
        if !c.cc(Cc::Le) {
            c.a[5] = c.mov(c.a[10]);
        }
        c.cmp(c.a[7], c.a[11]);
        if !c.cc(Cc::Le) {
            c.a[7] = c.mov(c.a[11]);
        }
        c.a[3] = c.and(c.a[3], c.a[9]);
        c.a[5] = c.and(c.a[5], c.a[10]);
        c.a[3] = c.or(c.a[3], c.a[5]);
        c.a[3] = c.or(c.a[3], c.a[7]);
        c.a[3] = c.srl(c.a[3], 7);
        let (d, v) = (c.a[0], c.a[3]);
        c.st_(d, 0, v);
        c.a[0] = d.wrapping_add(c.fsize(0));
        c.a[14] = c.a[14].wrapping_sub(1);
        if c.a[14] == 0 {
            break;
        }
    }
    c.mmfm_sp(&[8, 9, 10, 11]);
}

/// A0 = colour (5:5:5), A1 = scale (10000h = unchanged): A0 = each
/// component times A1/10000h.
pub fn colour_scale(c: &mut Ctx) {
    c.mmtm_sp(&[3, 4]);
    c.a[4] = c.clr();
    for shift in [0x1B, 0x16, 0x11] {
        c.a[3] = c.mov(c.a[0]);
        c.a[3] = c.sll(c.a[3], shift);
        c.a[3] = c.srl(c.a[3], 0x1B);
        c.a[3] = c.mpyu(c.a[1], c.a[3]) as u32;
        c.a[3] = c.sll(c.a[3], 0xB);
        c.a[3] = c.srl(c.a[3], 0x1B);
        if shift != 0x1B {
            c.a[3] = c.sll(c.a[3], 0x1B - shift);
        }
        c.a[4] = c.or(c.a[4], c.a[3]);
    }
    c.a[0] = c.mov(c.a[4]);
    c.mmfm_sp(&[3, 4]);
}

const FADE_COLOUR: u32 = 0x0105_D7E0;

fn fade_tick(c: &mut Ctx, ret: u32) {
    c.a[0] = c.mov(c.a[10]);
    c.a[1] = c.mov(c.a[8]);
    if c.call(colour_scale, ret - 0x80) {
        return;
    }
    c.st_(FADE_COLOUR, 0, c.a[0]);
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, ret);
}

fn fade_end(c: &mut Ctx) {
    c.a[0] = c.ld(FADE_COLOUR, 0);
    if c.call(colour_scale, 0xFF96_E960) {
        return;
    }
    super::process::process_die(c);
}

/// Fade the colour at 105D7E0 from A10 down to black, A9 a tick.
pub fn fade_out_proc(c: &mut Ctx) {
    c.a[8] = c.movi(0x1_0000);
    c.a[10] = c.ld(FADE_COLOUR, 0);
    fade_tick(c, 0xFF96_E760);
}

pub fn fade_out_next(c: &mut Ctx) {
    c.a[8] = c.sub(c.a[8], c.a[9]);
    if c.cc(Cc::Gt) {
        return fade_tick(c, 0xFF96_E760);
    }
    c.a[1] = c.clr();
    fade_end(c);
}

/// Fade the colour at 105D7E0 up from black to A10, A9 a tick.
pub fn fade_proc(c: &mut Ctx) {
    c.a[8] = c.clr();
    fade_tick(c, 0xFF96_E880);
}

pub fn fade_next(c: &mut Ctx) {
    c.a[8] = c.add(c.a[8], c.a[9]);
    c.cmp(c.a[8], 0x1_0000);
    if c.cc(Cc::Le) {
        return fade_tick(c, 0xFF96_E880);
    }
    c.a[1] = c.movi(0x1_0000);
    fade_end(c);
}
