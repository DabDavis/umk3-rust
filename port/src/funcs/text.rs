//! Text: the formatter's character reader and string widths.

use crate::ctx::{Cc, Ctx};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFFB6_FDA0, fmt_getc),
    f!(0xFFB7_02B0, text_line_width),
    f!(0xFFB9_E110, text_width),
    f!(0xFFB6_F490, text_justify),
    f!(0xFFB9_5540, str_copy),
    f!(0xFFB7_0650, fmt_decimal),
    f!(0xFFBB_ED20, to_decimal_digits),
    f!(0xFFBB_EE20, nibbles_to_digits),
    f!(0xFFB6_F5B0, font_spacing),
    f!(0xFFB6_E210, text_format),
    f!(0xFFB6_E250, text_format_nested),
    f!(0xFFB6_FFE0, fmt_next),
    f!(0xFFB6_F7B0, fmt_flags),
    f!(0xFFB6_FAA0, fmt_width),
    f!(0xFFB6_FC50, fmt_size),
    f!(0xFFB7_0080, fmt_arg),
    f!(0xFFB7_0180, fmt_ctrl_arg),
    f!(0xFFB7_10B0, fmt_bcd),
    f!(0xFFB7_0B60, fmt_hex),
    f!(0xFFB9_A300, text_macro),
    f!(0xFFB6_C200, text_print),
    f!(0xFFB6_C290, text_print_ret),
    f!(0xFFB7_1630, text_block_load),
    f!(0xFFBC_1980, hw_info_str_cat),
    f!(0xFFBC_1880, hw_info_line_end),
    f!(0xFFB7_0590, num_to_str),
    f!(0xFFBC_1250, num_str_capped),
    f!(0xFFB6_2D70, text_style_a),
    f!(0xFFB9_5480, num_str_copy),
    f!(0xFFB6_2FE0, text_style_c),
    f!(0xFFB7_1690, text_block_print),
    f!(0xFFB6_3040, text_style_d),
    f!(0xFFB6_C830, text_draw_18001),
    f!(0xFFB6_C750, text_draw_30001),
];

/// Control-code argument lengths (bytes), one per code 1-1Fh.
const CTRL_ARGS: u32 = 0xFFB6_FEE0;
/// Font for text_width: glyph pointers from ' '.
const FONT_TW: u32 = 0xFFB9_C530;

/// Next string byte from A8 into A0 (zero-extended). C: a control code
/// (1-1Fh) with A1 = its argument bytes. Z: end of string.
pub fn fmt_getc(c: &mut Ctx) {
    c.a[0] = c.ldb(c.a[8]);
    c.a[0] = c.sll(c.a[0], 0x18);
    c.a[0] = c.srl(c.a[0], 0x18);
    c.a[8] = c.a[8].wrapping_add(8);
    c.cmp(c.a[0], 0);
    if !c.z() {
        c.cmp(c.a[0], 0x20);
        if c.c() {
            c.a[1] = c.mov(c.a[0]);
            c.a[1] = c.dec(c.a[1], 1);
            c.a[1] = c.sll(c.a[1], 3);
            c.a[1] = c.add(c.a[1], CTRL_ARGS);
            c.a[1] = c.ldb(c.a[1]);
            c.setc(true);
        }
    }
    c.a[0] = c.mov(c.a[0]);
}

/// Width (x half) of the line at A8 in the font A11, into A7: glyph
/// widths plus the spacing A10 (control 6 sets it); a space is half
/// glyph 27h ('H') wide. Ends at the end of the string or a CR.
pub fn text_line_width(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 6, 8, 10]);
    c.a[2] = c.clr();
    c.a[6] = c.movi(0x27);
    c.a[6] = c.sll(c.a[6], 5);
    c.a[6] = c.add(c.a[6], c.a[11]);
    c.a[6] = c.ld(c.a[6], 1);
    c.a[6] = c.ld(c.a[6], 0);
    c.a[6] = c.srl(c.a[6], 1);
    loop {
        c.call(fmt_getc, 0xFFB7_0380);
        if c.z() {
            break;
        }
        if c.c() {
            c.cmp(c.a[0], 0xD);
            if c.z() {
                break;
            }
            c.cmp(c.a[0], 6);
            if c.z() {
                let a = c.a[8];
                c.a[10] = c.ld(a, 1);
                c.a[8] = a.wrapping_add(c.fsize(1));
            } else {
                c.a[1] = c.sll(c.a[1], 3);
                c.a[8] = c.add(c.a[8], c.a[1]);
            }
            continue;
        }
        c.cmp(c.a[0], 0x20);
        if c.z() {
            c.a[2] = c.addxy(c.a[2], c.a[6]);
        } else {
            c.a[0] = c.sub(c.a[0], 0x21);
            c.a[0] = c.sll(c.a[0], 5);
            c.a[0] = c.add(c.a[0], c.a[11]);
            c.a[0] = c.ld(c.a[0], 1);
            c.a[0] = c.ld(c.a[0], 0);
            c.a[2] = c.addxy(c.a[2], c.a[0]);
            c.a[0] = c.movx(c.a[10], c.a[0]);
            c.a[2] = c.addxy(c.a[2], c.a[0]);
        }
    }
    c.a[7] = c.mov(c.a[2]);
    c.mmfm_sp(&[0, 1, 2, 6, 8, 10]);
}

/// A1 = x to center the string A0 on a 400-wide screen (200 - width/2);
/// returns through B6 (EXGPC B6).
pub fn text_width(c: &mut Ctx) {
    c.setf(8, false, 0);
    c.a[1] = c.clr();
    c.a[2] = c.mov(c.a[0]);
    loop {
        let a = c.a[0];
        c.a[4] = c.ld(a, 0);
        c.a[0] = a.wrapping_add(c.fsize(0));
        if c.z() {
            break;
        }
        c.a[4] = c.sub(c.a[4], 0x20);
        c.a[4] = c.sll(c.a[4], 5);
        c.a[4] = c.add(c.a[4], FONT_TW);
        c.a[4] = c.ld(c.a[4], 1);
        let a = c.a[4];
        c.a[5] = c.ld(a, 1);
        c.a[4] = a.wrapping_add(c.fsize(1));
        c.b[7] = c.mov(c.a[5]);
        c.a[6] = c.clr();
        c.a[6] = c.movx(c.a[5], c.a[6]);
        c.a[6] = c.add(c.a[6], 7);
        c.a[6] = c.srl(c.a[6], 3);
        c.a[6] = c.sll(c.a[6], 3);
        c.a[6] = c.movx(c.a[5], c.a[6]);
        c.a[6] = c.add(c.a[6], 2);
        c.a[1] = c.add(c.a[1], c.a[6]);
    }
    c.setf(0x10, true, 0);
    c.a[0] = c.mov(c.a[2]);
    c.a[1] = c.srl(c.a[1], 1);
    c.a[2] = c.movi(0xC8);
    c.a[2] = c.sub(c.a[2], c.a[1]);
    c.a[1] = c.mov(c.a[2]);
    let r = c.b[6];
    c.b[6] = 0xFFB9_E2F0;
    c.jump = Some(r);
}

/// Move the pen A9 left for the justification in A14's low 2 bits: 1 =
/// centred (half the line width), 2 = right (the whole width).
pub fn text_justify(c: &mut Ctx) {
    c.push(c.a[7]);
    c.a[7] = c.clr();
    c.a[7] = c.movx(c.a[14], c.a[7]);
    c.a[7] = c.sll(c.a[7], 0x1E);
    c.a[7] = c.srl(c.a[7], 0x1E);
    c.a[7] = c.dec(c.a[7], 1);
    if !c.flag(crate::ctx::ST_N) {
        if c.z() {
            c.call(text_line_width, 0xFFB6_F560);
            c.a[7] = c.srl(c.a[7], 1);
        } else {
            c.call(text_line_width, 0xFFB6_F530);
        }
        c.a[9] = c.subxy(c.a[9], c.a[7]);
    }
    c.a[7] = c.pop();
}

/// Copy the string A8 to A7 (A7, A8 left on the terminator).
pub fn str_copy(c: &mut Ctx) {
    c.push(c.a[0]);
    loop {
        let v = c.rf(c.a[8], 8);
        c.wf(c.a[7], 8, v);
        c.a[0] = c.ldb(c.a[7]);
        if c.z() {
            break;
        }
        c.a[7] = c.add(c.a[7], 8);
        c.a[8] = c.add(c.a[8], 8);
    }
    c.a[0] = c.pop();
}

/// A8 = num_str_buf holding A8 in decimal, flags A4: bit 6 signed, 2
/// a '+' too, 3 thousands commas, 5 zero padding; A3 the width (digits
/// counted down from it, the rest padded). Built backwards on the stack.
pub fn fmt_decimal(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3, 5, 9]);
    c.a[5] = c.clr();
    if c.btst(c.a[4], 6) {
        c.a[8] = c.mov(c.a[8]);
        if c.flag(crate::ctx::ST_N) {
            c.a[8] = c.neg(c.a[8]);
            c.a[5] = c.inc(c.a[5], 1);
        }
    }
    c.a[1] = c.clr();
    c.a[2] = c.clr();
    c.pushf(0, c.a[1]);
    c.a[1] = c.movk(0xA);
    c.a[9] = c.mov(c.a[8]);
    loop {
        c.a[8] = c.clr();
        let (q, r) = c.divu_even(c.a[1], c.a[8], c.a[9]);
        c.a[8] = q;
        c.a[9] = r;
        c.a[9] = c.add(c.a[9], 0x30);
        c.pushf(0, c.a[9]);
        c.a[3] = c.dec(c.a[3], 1);
        c.a[9] = c.mov(c.a[8]);
        if c.z() {
            break;
        }
        if !c.btst(c.a[4], 3) {
            continue;
        }
        c.a[2] = c.inc(c.a[2], 1);
        c.cmp(c.a[2], 3);
        if c.c() {
            continue;
        }
        c.a[2] = c.movi(0x2C);
        c.pushf(0, c.a[2]);
        c.a[2] = c.clr();
    }
    c.a[3] = c.mov(c.a[3]);
    if !c.z() && !c.flag(crate::ctx::ST_N) {
        c.a[2] = if c.btst(c.a[4], 5) { c.movi(0x30) } else { c.movi(0x20) };
        loop {
            c.pushf(0, c.a[2]);
            c.a[3] = c.a[3].wrapping_sub(1);
            if c.a[3] == 0 {
                break;
            }
        }
    }
    if c.btst(c.a[4], 6) {
        c.a[5] = c.mov(c.a[5]);
        if !c.z() {
            c.a[2] = c.movi(0x2D);
            c.pushf(0, c.a[2]);
        } else if c.btst(c.a[4], 2) {
            c.a[2] = c.movi(0x2B);
            c.pushf(0, c.a[2]);
        }
    }
    c.a[1] = c.movi(0x010B_9210);
    c.a[8] = c.mov(c.a[1]);
    loop {
        c.a[9] = c.popf(0);
        c.stb(c.a[1], c.a[9]);
        c.a[1] = c.add(c.a[1], 8);
        c.a[9] = c.mov(c.a[9]);
        if c.z() {
            break;
        }
    }
    c.mmfm_sp(&[1, 2, 3, 5, 9]);
}

/// A3 = A7 (under 1000000) as BCD, six digits; returns through B6.
pub fn to_decimal_digits(c: &mut Ctx) {
    c.a[3] = c.clr();
    c.a[0] = c.movi(0x1_86A0);
    loop {
        c.a[3] = c.sll(c.a[3], 4);
        c.a[1] = c.mov(c.a[7]);
        c.a[1] = c.divu_odd(c.a[0], c.a[1]);
        c.a[3] = c.or(c.a[3], c.a[1]);
        c.a[1] = c.mpyu(c.a[0], c.a[1]) as u32;
        c.a[7] = c.sub(c.a[7], c.a[1]);
        c.a[1] = c.mov(c.a[0]);
        c.a[0] = c.movk(0xA);
        c.a[1] = c.divu_odd(c.a[0], c.a[1]);
        c.a[0] = c.mov(c.a[1]);
        if c.z() {
            break;
        }
    }
    let r = c.b[6];
    c.b[6] = 0xFFBB_EE20;
    c.jump = Some(r);
}

/// A2 = the eight BCD digits of A0 as a number; returns through B6.
pub fn nibbles_to_digits(c: &mut Ctx) {
    c.a[2] = c.clr();
    c.a[1] = c.movk(1);
    c.a[4] = c.movk(8);
    loop {
        c.a[3] = c.mov(c.a[0]);
        c.a[3] = c.and(c.a[3], 0xF);
        c.a[3] = c.mpyu(c.a[1], c.a[3]) as u32;
        c.a[2] = c.add(c.a[2], c.a[3]);
        c.a[0] = c.srl(c.a[0], 4);
        c.a[3] = c.movk(0xA);
        c.a[1] = c.mpyu(c.a[3], c.a[1]) as u32;
        c.a[4] = c.a[4].wrapping_sub(1);
        if c.a[4] == 0 {
            break;
        }
    }
    let r = c.b[6];
    c.b[6] = 0xFFBB_EF00;
    c.jump = Some(r);
}

/// A6 = the font A11's spacing as y:x (13h:Ah, Fh:6, or from glyph 27h:
/// x half its width, y its height and a half).
pub fn font_spacing(c: &mut Ctx) {
    c.push(c.a[7]);
    c.a[6] = c.movi(0x13_000A);
    c.cmp(c.a[11], 0xFFB6_41F0);
    if !c.z() {
        c.a[6] = c.movi(0xF_0006);
        c.cmp(c.a[11], 0xFFB6_4D90);
        if !c.z() {
            c.a[6] = c.movi(0x27);
            c.a[6] = c.sll(c.a[6], 5);
            c.a[6] = c.add(c.a[6], c.a[11]);
            c.a[6] = c.ld(c.a[6], 1);
            c.a[6] = c.ld(c.a[6], 1);
            c.a[7] = c.movy(c.a[6], c.a[7]);
            c.a[6] = c.zext(c.a[6], 0);
            c.a[6] = c.srl(c.a[6], 1);
            c.a[6] = c.movy(c.a[7], c.a[6]);
            c.a[7] = c.srl(c.a[7], 0x11);
            c.a[7] = c.sll(c.a[7], 0x10);
            c.a[6] = c.addxy(c.a[6], c.a[7]);
        }
    }
    c.a[7] = c.pop();
}

/// Nesting depth of text_format (at most 5) and its per-level buffers
/// (320h bits each).
const FMT_DEPTH: u32 = 0x010B_A390;
const FMT_BUFS: u32 = 0x010B_93F0;
/// num_str_buf: where the number formatters leave their string.
const NUM_STR_BUF: u32 = 0x010B_9210;
/// Macro strings for bytes 80h-C0h.
const MACRO_STRINGS: u32 = 0xFFB9_A410;

/// Format the string A8 with the arguments at A6 (a printf): depth reset,
/// then text_format_nested.
pub fn text_format(c: &mut Ctx) {
    c.a[14] = c.clr();
    c.st_(FMT_DEPTH, 0, c.a[14]);
    text_format_nested(c);
}

/// Copy the string A8 into the next level's buffer, expanding % codes
/// (%s string, %p string pointer, %b BCD, %d %u decimal, %x %X hex, %c
/// char, with flags, width and size h l L), \\ codes for control bytes and
/// macro bytes (80h up). A8 = the buffer, A3 = the next argument.
pub fn text_format_nested(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 4, 5, 6, 7]);
    c.a[7] = c.ld(FMT_DEPTH, 0);
    c.cmp(c.a[7], 5);
    if !c.c() {
        c.a[8] = c.movi(0xFFB6_E200);
        c.a[3] = c.mov(c.a[6]);
        c.mmfm_sp(&[0, 1, 2, 4, 5, 6, 7]);
        return;
    }
    c.a[14] = c.ld(FMT_DEPTH, 0);
    c.a[14] = c.inc(c.a[14], 1);
    c.st_(FMT_DEPTH, 0, c.a[14]);
    c.a[0] = c.movi(0x320);
    c.a[7] = c.mpyu(c.a[0], c.a[7]) as u32;
    c.a[7] = c.add(c.a[7], FMT_BUFS);
    c.a[5] = c.mov(c.a[7]);
    c.a[6] = c.mov(c.a[8]);
    loop {
        c.a[0] = c.ldb(c.a[6]);
        c.a[6] = c.add(c.a[6], 8);
        c.a[0] = c.mov(c.a[0]);
        if c.z() {
            break;
        }
    }
    c.a[6] = c.add(c.a[6], 0xF);
    c.a[6] = c.srl(c.a[6], 4);
    c.a[6] = c.sll(c.a[6], 4);
    // Copy the rest of the string A8 to A7, then A8 = A1.
    fn copy(c: &mut Ctx) {
        loop {
            c.a[0] = c.ldb(c.a[8]);
            if c.z() {
                break;
            }
            c.a[8] = c.add(c.a[8], 8);
            c.stb(c.a[7], c.a[0]);
            c.a[7] = c.add(c.a[7], 8);
        }
        c.a[8] = c.mov(c.a[1]);
    }
    loop {
        c.call(fmt_getc, 0xFFB6_E4A0);
        if c.c() {
            c.stb(c.a[7], c.a[0]);
            c.a[7] = c.add(c.a[7], 8);
            loop {
                c.a[1] = c.mov(c.a[1]);
                if c.z() {
                    break;
                }
                let v = c.rf(c.a[8], 8);
                c.wf(c.a[7], 8, v);
                c.a[8] = c.add(c.a[8], 8);
                c.a[7] = c.add(c.a[7], 8);
                c.a[1] = c.dec(c.a[1], 1);
            }
            continue;
        }
        if c.btst(c.a[0], 7) {
            c.a[1] = c.mov(c.a[8]);
            c.call(text_macro, 0xFFB6_E5A0);
            if !c.z() {
                copy(c);
                continue;
            }
            c.a[8] = c.mov(c.a[1]);
        }
        c.cmp(c.a[0], 0x25);
        if c.z() {
            c.call(fmt_next, 0xFFB6_E610);
            c.cmp(c.a[0], 0x25);
            if !c.z() {
                c.call(fmt_flags, 0xFFB6_E670);
                c.call(fmt_width, 0xFFB6_E690);
                c.call(fmt_size, 0xFFB6_E6B0);
                c.cmp(c.a[0], 0x73);
                if c.z() {
                    c.a[1] = c.mov(c.a[8]);
                    let a = c.a[6];
                    c.a[8] = c.ld(a, 1);
                    c.a[6] = a.wrapping_add(c.fsize(1));
                    c.call(text_format_nested, 0xFFB6_E720);
                    copy(c);
                    continue;
                }
                c.cmp(c.a[0], 0x70);
                if c.z() {
                    c.a[1] = c.mov(c.a[8]);
                    let a = c.a[6];
                    c.a[8] = c.ld(a, 1);
                    c.a[6] = a.wrapping_add(c.fsize(1));
                    c.a[8] = c.ld(c.a[8], 1);
                    c.call(text_format_nested, 0xFFB6_E7B0);
                    copy(c);
                    continue;
                }
                c.a[1] = c.mov(c.a[8]);
                c.call(fmt_arg, 0xFFB6_E7F0);
                c.cmp(c.a[0], 0x62);
                if c.z() {
                    c.call(fmt_bcd, 0xFFB6_E840);
                    copy(c);
                    continue;
                }
                c.cmp(c.a[0], 0x64);
                if c.z() {
                    c.a[14] = c.movk(1);
                    c.a[14] = c.sll(c.a[14], 6);
                    c.a[4] = c.or(c.a[4], c.a[14]);
                    c.cmp(c.a[2], 0x10);
                    if c.z() {
                        c.a[8] = c.sext(c.a[8], 0);
                    } else {
                        c.cmp(c.a[2], 8);
                        if c.z() {
                            c.a[8] = c.sll(c.a[8], 0x18);
                            c.a[8] = c.sra(c.a[8], 0x18);
                        }
                    }
                    c.call(fmt_decimal, 0xFFB6_E970);
                    copy(c);
                    continue;
                }
                c.cmp(c.a[0], 0x75);
                if c.z() {
                    c.call(fmt_decimal, 0xFFB6_E9D0);
                    copy(c);
                    continue;
                }
                c.cmp(c.a[0], 0x78);
                if c.z() {
                    c.call(fmt_hex, 0xFFB6_EA30);
                    copy(c);
                    continue;
                }
                c.cmp(c.a[0], 0x58);
                if c.z() {
                    c.a[14] = c.movk(1);
                    c.a[14] = c.sll(c.a[14], 7);
                    c.a[4] = c.or(c.a[4], c.a[14]);
                    c.call(fmt_hex, 0xFFB6_EAC0);
                    copy(c);
                    continue;
                }
                c.cmp(c.a[0], 0x63);
                if c.z() {
                    c.stb(c.a[7], c.a[8]);
                    c.a[7] = c.add(c.a[7], 8);
                    c.a[8] = c.mov(c.a[1]);
                }
                continue;
            }
        } else {
            c.cmp(c.a[0], 0x5C);
            if c.z() {
                c.call(fmt_next, 0xFFB6_EC20);
                c.cmp(c.a[0], 0x5C);
                if !c.z() {
                    c.a[3] = c.clr();
                    c.cmp(c.a[0], 0x2A);
                    if c.z() {
                        c.a[3] = c.movk(1);
                        c.call(fmt_next, 0xFFB6_ECC0);
                    }
                    // \a..\p: control bytes with an argument; \n \u \v plain.
                    const CTRL: [(u32, u32, u32, u32); 9] = [
                        (0x61, 1, 0x10, 0xFFB6_ED50),
                        (0x62, 2, 0x10, 0xFFB6_EE00),
                        (0x63, 3, 0x10, 0xFFB6_EEB0),
                        (0x64, 4, 0x20, 0xFFB6_EF60),
                        (0x65, 5, 0x20, 0xFFB6_F010),
                        (0x69, 6, 0x20, 0xFFB6_F0C0),
                        (0x6E, 0xD, 0, 0),
                        (0x66, 7, 0x20, 0xFFB6_F1D0),
                        (0x70, 8, 0x20, 0xFFB6_F280),
                    ];
                    let mut emit = false;
                    'sel: {
                        for &(ch, code, size, ret) in &CTRL {
                            c.cmp(c.a[0], ch);
                            if c.z() {
                                c.a[0] = c.movi(code);
                                if ret == 0 {
                                    emit = true;
                                } else {
                                    c.a[2] = c.movi(size);
                                    c.call(fmt_ctrl_arg, ret);
                                }
                                break 'sel;
                            }
                        }
                        for (ch, code) in [(0x75, 0xA), (0x76, 0xB)] {
                            c.cmp(c.a[0], ch);
                            if c.z() {
                                c.a[0] = c.movi(code);
                                emit = true;
                                break 'sel;
                            }
                        }
                    }
                    if !emit {
                        continue;
                    }
                }
            }
        }
        // Emit A0; the terminator ends the level.
        c.stb(c.a[7], c.a[0]);
        c.a[7] = c.add(c.a[7], 8);
        c.a[0] = c.mov(c.a[0]);
        if !c.z() {
            continue;
        }
        c.a[8] = c.mov(c.a[5]);
        c.a[14] = c.ld(FMT_DEPTH, 0);
        c.a[14] = c.dec(c.a[14], 1);
        c.st_(FMT_DEPTH, 0, c.a[14]);
        break;
    }
    c.a[3] = c.mov(c.a[6]);
    c.mmfm_sp(&[0, 1, 2, 4, 5, 6, 7]);
}

/// The next non-control byte of the format into A0 (control codes and
/// their arguments skipped).
pub fn fmt_next(c: &mut Ctx) {
    c.pushf(1, c.a[1]);
    loop {
        c.call(fmt_getc, 0xFFB7_0010);
        if !c.c() {
            break;
        }
        c.a[1] = c.sll(c.a[1], 3);
        c.a[8] = c.add(c.a[8], c.a[1]);
    }
    c.mmfm_sp(&[1]);
}

/// A4 = the % flags: - left (bit 0), ^ centre (1), + (2), , (3), # (4).
pub fn fmt_flags(c: &mut Ctx) {
    c.a[4] = c.clr();
    loop {
        let (set, clear) = match () {
            _ if { c.cmp(c.a[0], 0x2D); c.z() } => (0, Some(1)),
            _ if { c.cmp(c.a[0], 0x5E); c.z() } => (1, Some(0)),
            _ if { c.cmp(c.a[0], 0x2B); c.z() } => (2, None),
            _ if { c.cmp(c.a[0], 0x2C); c.z() } => (3, None),
            _ if { c.cmp(c.a[0], 0x23); c.z() } => (4, None),
            _ => return,
        };
        c.a[14] = c.movk(1);
        c.a[14] = c.sll(c.a[14], set);
        c.a[4] = c.or(c.a[4], c.a[14]);
        if let Some(k) = clear {
            c.a[14] = c.movk(1);
            c.a[14] = c.sll(c.a[14], k);
            c.a[4] = c.and(c.a[4], !c.a[14]);
        }
        c.call(fmt_next, 0xFFB6_FA80);
    }
}

/// A3 = the field width (decimal digits); a leading 0 sets A4 bit 5.
pub fn fmt_width(c: &mut Ctx) {
    c.pushf(1, c.a[1]);
    c.a[1] = c.movk(0xA);
    c.a[3] = c.clr();
    c.cmp(c.a[0], 0x30);
    if c.z() {
        c.a[14] = c.movk(1);
        c.a[14] = c.sll(c.a[14], 5);
        c.a[4] = c.or(c.a[4], c.a[14]);
        c.call(fmt_next, 0xFFB6_FB50);
    }
    loop {
        c.cmp(c.a[0], 0x30);
        if c.cc(Cc::Lt) {
            break;
        }
        c.cmp(c.a[0], 0x39);
        if c.cc(Cc::Gt) {
            break;
        }
        c.a[0] = c.sub(c.a[0], 0x30);
        c.a[3] = c.mpyu(c.a[1], c.a[3]) as u32;
        c.a[3] = c.add(c.a[3], c.a[0]);
        c.call(fmt_next, 0xFFB6_FC10);
    }
    c.mmfm_sp(&[1]);
}

/// A2 = the argument size in bits: 10h, h 8, l or L 20h.
pub fn fmt_size(c: &mut Ctx) {
    c.a[2] = c.movk(0x10);
    loop {
        c.cmp(c.a[0], 0x68);
        if c.z() {
            c.a[2] = c.movk(8);
        } else {
            c.cmp(c.a[0], 0x6C);
            if c.z() {
                c.a[2] = c.movk(0x20);
            } else {
                c.cmp(c.a[0], 0x4C);
                if !c.z() {
                    return;
                }
                c.a[2] = c.movk(0x20);
            }
        }
        c.call(fmt_next, 0xFFB6_FD80);
    }
}

/// A8 = the next argument (a pointer at A6) read A2 bits wide.
pub fn fmt_arg(c: &mut Ctx) {
    let a = c.a[6];
    c.a[8] = c.ld(a, 1);
    c.a[6] = a.wrapping_add(c.fsize(1));
    c.cmp(c.a[2], 0x10);
    if c.z() {
        c.a[8] = c.ld(c.a[8], 0);
        c.a[8] = c.zext(c.a[8], 0);
    } else {
        c.cmp(c.a[2], 0x20);
        if c.z() {
            c.a[8] = c.ld(c.a[8], 1);
        } else {
            c.a[8] = c.ldb(c.a[8]);
            c.a[8] = c.sll(c.a[8], 0x18);
            c.a[8] = c.srl(c.a[8], 0x18);
        }
    }
}

/// Emit control byte A0 and its argument (A2 bits) from the arguments at
/// A6; A3 set: the argument is a pointer to it.
pub fn fmt_ctrl_arg(c: &mut Ctx) {
    c.stb(c.a[7], c.a[0]);
    c.a[7] = c.add(c.a[7], 8);
    c.a[3] = c.mov(c.a[3]);
    let mut src = 6;
    if !c.z() {
        let a = c.a[6];
        c.a[3] = c.ld(a, 1);
        c.a[6] = a.wrapping_add(c.fsize(1));
        src = 3;
    }
    c.cmp(c.a[2], 0x10);
    let f = if c.z() { 0 } else { 1 };
    c.mvm(c.a[src], c.a[7], f);
    let n = c.fsize(f);
    c.a[src] = c.a[src].wrapping_add(n);
    c.a[7] = c.a[7].wrapping_add(n);
}

/// A8 = num_str_buf holding the characters pushed on the stack (last
/// first, up to the 0 pushed first).
fn num_str_out(c: &mut Ctx) {
    c.a[1] = c.movi(NUM_STR_BUF);
    c.a[8] = c.mov(c.a[1]);
    loop {
        c.a[9] = c.popf(0);
        c.stb(c.a[1], c.a[9]);
        c.a[1] = c.add(c.a[1], 8);
        c.a[9] = c.mov(c.a[9]);
        if c.z() {
            break;
        }
    }
}

/// Pad with A3 (if positive) spaces, or zeros with A4 bit 5.
fn num_pad(c: &mut Ctx) {
    c.a[3] = c.mov(c.a[3]);
    if !c.z() && !c.flag(crate::ctx::ST_N) {
        c.a[2] = if c.btst(c.a[4], 5) { c.movi(0x30) } else { c.movi(0x20) };
        loop {
            c.pushf(0, c.a[2]);
            c.a[3] = c.a[3].wrapping_sub(1);
            if c.a[3] == 0 {
                break;
            }
        }
    }
}

/// A8 = num_str_buf holding the BCD A8 (leading zero nibbles dropped, a
/// nibble over 9 as a space), width A3, flags A4 as fmt_decimal.
pub fn fmt_bcd(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3, 5, 9]);
    c.a[1] = c.mov(c.a[8]);
    c.a[2] = c.movk(1);
    c.a[5] = c.mov(c.a[2]);
    c.a[1] = c.srl(c.a[1], 4);
    loop {
        c.a[9] = c.mov(c.a[1]);
        c.a[1] = c.srl(c.a[1], 4);
        c.a[2] = c.inc(c.a[2], 1);
        c.a[9] = c.sll(c.a[9], 0x1C);
        c.a[9] = c.srl(c.a[9], 0x1C);
        if !c.z() {
            c.a[5] = c.mov(c.a[2]);
        }
        c.cmp(c.a[2], 8);
        if !c.c() {
            break;
        }
    }
    c.a[2] = c.clr();
    c.pushf(0, c.a[2]);
    loop {
        c.a[9] = c.mov(c.a[8]);
        c.a[8] = c.srl(c.a[8], 4);
        c.a[9] = c.sll(c.a[9], 0x1C);
        c.a[9] = c.srl(c.a[9], 0x1C);
        c.a[9] = c.add(c.a[9], 0x30);
        c.cmp(c.a[9], 0x39);
        if !c.cc(Cc::Ls) {
            c.a[9] = c.movi(0x20);
        }
        c.pushf(0, c.a[9]);
        c.a[3] = c.dec(c.a[3], 1);
        c.a[5] = c.dec(c.a[5], 1);
        if c.z() {
            break;
        }
        c.a[2] = c.inc(c.a[2], 1);
        c.cmp(c.a[2], 3);
        if c.c() {
            continue;
        }
        if !c.btst(c.a[4], 3) {
            continue;
        }
        c.a[2] = c.movi(0x2C);
        c.pushf(0, c.a[2]);
        c.a[2] = c.clr();
    }
    num_pad(c);
    num_str_out(c);
    c.mmfm_sp(&[1, 2, 3, 5, 9]);
}

/// A8 = num_str_buf holding A8 in hex (A4 bit 7 upper case, bit 4 a 0x
/// prefix, bit 3 commas every 3 digits), width A3.
pub fn fmt_hex(c: &mut Ctx) {
    c.mmtm_sp(&[1, 2, 3, 9]);
    c.a[1] = c.clr();
    c.a[2] = c.clr();
    c.pushf(0, c.a[1]);
    c.a[1] = c.movk(0x10);
    c.a[9] = c.mov(c.a[8]);
    loop {
        c.a[8] = c.clr();
        let (q, r) = c.divu_even(c.a[1], c.a[8], c.a[9]);
        c.a[8] = q;
        c.a[9] = r;
        c.a[9] = c.add(c.a[9], 0x30);
        c.cmp(c.a[9], 0x39);
        if !c.cc(Cc::Ls) {
            c.a[9] = if c.btst(c.a[4], 7) { c.add(c.a[9], 7) } else { c.add(c.a[9], 0x27) };
        }
        c.a[3] = c.dec(c.a[3], 1);
        c.pushf(0, c.a[9]);
        c.a[9] = c.mov(c.a[8]);
        if c.z() {
            break;
        }
        c.a[2] = c.inc(c.a[2], 1);
        c.cmp(c.a[2], 3);
        if c.c() {
            continue;
        }
        if !c.btst(c.a[4], 3) {
            continue;
        }
        c.a[2] = c.movi(0x2C);
        c.pushf(0, c.a[2]);
        c.a[2] = c.clr();
    }
    num_pad(c);
    if c.btst(c.a[4], 4) {
        c.a[2] = if c.btst(c.a[4], 7) { c.movi(0x58) } else { c.movi(0x78) };
        c.pushf(0, c.a[2]);
        c.a[2] = c.movi(0x30);
        c.pushf(0, c.a[2]);
    }
    num_str_out(c);
    c.mmfm_sp(&[1, 2, 3, 9]);
}

/// A8 = the macro string for byte A0 (low 7 bits, up to 40h), else 0;
/// Z if none.
pub fn text_macro(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[8] = c.clr();
    c.a[0] = c.sll(c.a[0], 0x19);
    c.a[0] = c.srl(c.a[0], 0x19);
    c.cmp(c.a[0], 0x40);
    if !c.cc(Cc::Hi) {
        c.a[0] = c.sll(c.a[0], 5);
        c.a[0] = c.add(c.a[0], MACRO_STRINGS);
        c.a[8] = c.ld(c.a[0], 1);
    }
    c.a[8] = c.mov(c.a[8]);
    c.mmfm_sp(&[0]);
}

/// Format the string A8 (args A6) and draw it with the routine A1, a
/// process-stack call that comes back at text_print_ret.
pub fn text_print(c: &mut Ctx) {
    if c.call(text_format, 0xFFB6_C220) {
        return;
    }
    super::cpu::mmtm12(c, &[1, 3]);
    c.a[7] = c.add(0xFFB6_C250, 0x40);
    c.a[12] = c.a[12].wrapping_sub(c.fsize(1));
    let (a, v) = (c.a[12], c.a[7]);
    c.st_(a, 1, v);
    let to = c.a[1];
    super::jump_ptr(c, to);
}

/// Drawn: A1 and A8 back, return to the process-stack caller.
pub fn text_print_ret(c: &mut Ctx) {
    super::cpu::mmfm12(c, &[1, 8]);
    super::cpu::mmfm12(c, &[7]);
    let r = c.a[7];
    c.a[7] = 0xFFB6_C2E0;
    c.jump = Some(r);
}

/// MMFM A8,A1,A5,A9-A11 then A0: a text block's registers from A8.
pub fn text_block_load(c: &mut Ctx) {
    for regs in [&[1usize, 5, 9, 10, 11][..], &[0][..]] {
        for &r in regs.iter().rev() {
            let a = c.a[8];
            c.a[r] = c.rl(a);
            c.a[8] = a.wrapping_add(0x20);
        }
    }
}

/// Copy the string A4 to the info line buffer (10BAFB8 on).
pub fn hw_info_str_cat(c: &mut Ctx) {
    c.a[1] = c.movi(0x010B_AFB8);
    c.a[4] = c.sub(c.a[4], 8);
    loop {
        c.a[1] = c.add(c.a[1], 8);
        c.a[4] = c.add(c.a[4], 8);
        let v = c.rf(c.a[4], 8);
        c.wf(c.a[1], 8, v);
        c.a[0] = c.ldb(c.a[4]);
        if c.z() {
            break;
        }
    }
}

/// Append the line end string (10BB238 on) to the info line.
pub fn hw_info_line_end(c: &mut Ctx) {
    c.a[2] = c.movi(0x010B_AFB8);
    c.a[3] = c.movi(0x010B_B238);
    loop {
        c.a[2] = c.add(c.a[2], 8);
        c.a[0] = c.ldb(c.a[2]);
        if c.z() {
            break;
        }
    }
    c.a[2] = c.sub(c.a[2], 8);
    loop {
        c.a[2] = c.add(c.a[2], 8);
        c.a[3] = c.add(c.a[3], 8);
        let v = c.rf(c.a[3], 8);
        c.wf(c.a[2], 8, v);
        c.a[0] = c.ldb(c.a[3]);
        if c.z() {
            break;
        }
    }
}

/// A8 = num_str_buf holding A8 in decimal with commas.
pub fn num_to_str(c: &mut Ctx) {
    c.mmtm_sp(&[3, 4, 14]);
    c.a[3] = c.clr();
    c.a[4] = c.clr();
    c.a[14] = c.movk(1);
    c.a[14] = c.sll(c.a[14], 3);
    c.a[4] = c.or(c.a[4], c.a[14]);
    c.call(fmt_decimal, 0xFFB7_0620);
    c.mmfm_sp(&[3, 4, 14]);
}

/// num_str_buf2 = A0 (at most A1) in decimal, leading zeros dropped.
pub fn num_str_capped(c: &mut Ctx) {
    c.cmp(c.a[1], c.a[0]);
    if !c.cc(Cc::Hi) {
        c.a[0] = c.mov(c.a[1]);
    }
    if c.call(super::cmos::to_bcd, 0xFFBC_12B0) {
        return;
    }
    c.a[1] = c.mov(c.a[0]);
    c.a[2] = c.movi(0x010B_B240);
    c.a[3] = c.clr();
    for (i, (mask, sh)) in [(0x0F00_0000, 0x18), (0xF0_0000, 0x14), (0xF_0000, 0x10), (0xF000, 0xC), (0xF00, 8), (0xF0, 4)].into_iter().enumerate() {
        if i > 0 {
            c.a[0] = c.mov(c.a[1]);
        }
        c.a[0] = c.and(c.a[0], mask);
        c.a[0] = c.srl(c.a[0], sh);
        if c.z() {
            c.a[3] = c.mov(c.a[3]);
            if c.z() {
                continue;
            }
        }
        c.a[3] = c.inc(c.a[3], 1);
        c.a[0] = c.add(c.a[0], 0x30);
        c.stb(c.a[2], c.a[0]);
        c.a[2] = c.add(c.a[2], 8);
    }
    c.a[0] = c.mov(c.a[1]);
    c.a[0] = c.and(c.a[0], 0xF);
    c.a[0] = c.add(c.a[0], 0x30);
    c.stb(c.a[2], c.a[0]);
    c.a[2] = c.add(c.a[2], 8);
    c.a[0] = c.clr();
    c.stb(c.a[2], c.a[0]);
}

/// Print A8 in text style A (registers from FFB63170).
pub fn text_style_a(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.movi(0xFFB6_3170);
    c.call(text_block_load, 0xFFB6_2DF0);
    c.mmfm_sp(&[8, 9]);
    text_print(c);
}

/// A0 in decimal with commas, copied to A7.
pub fn num_str_copy(c: &mut Ctx) {
    c.mmtm_sp(&[8]);
    c.a[8] = c.mov(c.a[0]);
    c.call(num_to_str, 0xFFB9_54E0);
    c.call(str_copy, 0xFFB9_5510);
    c.mmfm_sp(&[8]);
}

/// Print A8 in text style C (registers from FFB633E0).
pub fn text_style_c(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.movi(0xFFB6_33E0);
    c.call(text_block_load, 0xFFB6_3120);
    c.mmfm_sp(&[8, 9]);
    text_print(c);
}

pub fn text_block_print(c: &mut Ctx) {
    if c.call(text_block_load, 0xFFB7_16B0) {
        return;
    }
    text_print(c);
}

/// Text block FFB634B0 printed.
pub fn text_style_d(c: &mut Ctx) {
    c.mmtm_sp(&[8, 9]);
    c.a[8] = c.movi(0xFFB6_34B0);
    if super::call_ptr(c, 0xFFB7_1630, 0xFFB6_3120) {
        return;
    }
    c.mmfm_sp(&[8, 9]);
    super::jump_ptr(c, 0xFFB6_C200);
}

/// Text drawing variants: flags A14 (18001h / 30001h), then the shared
/// glyph loop (FFB6C980).
pub fn text_draw_18001(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.movi(0x1_8001);
    super::jump_ptr(c, 0xFFB6_C980);
}

pub fn text_draw_30001(c: &mut Ctx) {
    c.a[4] = c.movi(0x8008);
    c.a[14] = c.movi(0x3_0001);
    super::jump_ptr(c, 0xFFB6_C980);
}
