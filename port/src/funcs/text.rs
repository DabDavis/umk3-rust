//! Text: the formatter's character reader and string widths.

use crate::ctx::Ctx;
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
