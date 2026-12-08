//! Start-up and video set-up: RAM / VRAM clears, the blitter's register
//! file, video_reset's lists, the sound board's reset pulse, the blit
//! queue and the picture decoder's tables.

use crate::ctx::{Cc, Ctx, ST_N};
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF81_C9D0, ram_clear),
    f!(0xFFB9_EC00, diag_ram_clear),
    f!(0xFF96_AEB0, vram_clear),
    f!(0xFF96_AC70, vram_clear_all),
    f!(0xFF80_6130, video_reset_b),
    f!(0xFF80_67B0, blit_regs_init),
    f!(0xFF81_D030, io_init),
    f!(0xFF96_ABF0, blit_wait_idle),
    f!(0xFFB5_A350, sound_reset_pulse),
    f!(0xFFB5_A110, sound_send),
    f!(0xFFB5_A2B0, sound_wait_ready),
    f!(0xFF80_80F0, blit_queue_add_a14),
    f!(0xFF80_8140, blit_queue_add_body),
    f!(0xFF80_82B0, blit_queue_add),
    f!(0xFF80_82E0, blit_queue_add_jr),
    f!(0xFF9A_36F0, dma_cmd_push),
    f!(0xFF96_2A80, dl_b8_set),
    f!(0xFF80_25E0, bitmap_tables),
    f!(0xFF80_2640, lz_window),
    f!(0xFF96_BA90, bitmap_header),
    f!(0xFF96_B9D0, bitmap_palette),
    f!(0xFF80_1000, video_init_regs),
];

/// MMTM Rp,list (not SP): store the A registers `regs` (ascending) below
/// `p` as the CPU does (the lowest register at the highest address); the
/// new pointer.
fn mmtm(c: &mut Ctx, mut p: u32, regs: &[usize]) -> u32 {
    for &r in regs {
        p = p.wrapping_sub(0x20);
        let v = c.a[r];
        c.wl(p, v);
    }
    p
}

/// MOVE Rs,*Rd+,F repeated `n` times from `a` (DSJS loop): the end address.
fn fill(c: &mut Ctx, mut a: u32, f: u32, v: u32, n: u32) -> u32 {
    let w = c.fsize(f);
    for _ in 0..n {
        c.st_(a, f, v);
        a = a.wrapping_add(w);
    }
    a
}

const VIDEO_CONTROL: u32 = 0x01B0_0000;
const VIDEO_CONTROL_COPY: u32 = 0x0105_BB10;
const FRAME_TASK_ENABLE: u32 = 0x0105_D820;
const SOUND_MUTED: u32 = 0x0106_2100;
const SOUND_PORT: u32 = 0x0168_0000;
/// Sound board control (bit 4: reset line).
const SOUND_CTRL: u32 = 0x0187_FF90;
/// Sound board status byte (MOVB; sign: ready for a byte).
const SOUND_STATUS: u32 = 0x0187_FFC4;
const BLIT_QUEUE_PTR: u32 = 0x0101_F700;
const BLIT_QUEUE_LOCK: u32 = 0x0101_F720;
/// The queue's floor: a push that would go below it is dropped.
const BLIT_QUEUE_FLOOR: u32 = 0x0101_F730;
const DMA_STATUS: u32 = 0x01A0_0010;
const DMA_CONFIG: u32 = 0x01A0_0080;
const OBJ_FREE: u32 = 0x0106_08C0;

/// (reset, diag) MMFM SP,A3 then JUMP A3: RAM 1000000-1300000 cleared
/// (the stack too, after the return address is taken).
pub fn ram_clear(c: &mut Ctx) {
    c.a[3] = c.pop();
    c.a[0] = c.clr();
    c.a[1] = c.movi(0x0100_0000);
    c.a[2] = c.movi(0x1_8000);
    let (a1, v) = (c.a[1], c.a[0]);
    c.a[1] = fill(c, a1, 1, v, 0x1_8000);
    c.a[2] = 0;
    c.jump = Some(c.a[3]);
}

/// (diag, B registers) VRAM 0-200000h cleared; EXGPC B6 back.
pub fn diag_ram_clear(c: &mut Ctx) {
    c.b[2] = c.clr();
    c.b[3] = c.movi(0);
    c.b[4] = c.movi(0x1_0000);
    let (b3, v) = (c.b[3], c.b[2]);
    c.b[3] = fill(c, b3, 1, v, 0x1_0000);
    c.b[4] = 0;
    let r = c.b[6];
    c.b[6] = 0xFFB9_EC90;
    c.jump = Some(r);
}

/// The bitmap VRAM (0-1FE000h) cleared with frame_task held off and the
/// blitter's config 0.
pub fn vram_clear(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.mmtm_sp(&[1, 2, 3]);
    c.a[3] = c.ld(FRAME_TASK_ENABLE, 0);
    c.a[1] = c.clr();
    c.st_(FRAME_TASK_ENABLE, 0, 0);
    c.a[1] = c.clr();
    c.st_(DMA_CONFIG, 0, 0);
    c.a[1] = c.movi(0);
    c.a[2] = c.movi(0xFF00);
    let (a1, v) = (c.a[1], c.a[0]);
    c.a[1] = fill(c, a1, 1, v, 0xFF00);
    c.a[2] = 0;
    let a3 = c.a[3];
    c.st_(FRAME_TASK_ENABLE, 0, a3);
    c.mmfm_sp(&[1, 2, 3]);
}

/// All of VRAM (0-200000h) cleared (reset_hw_init).
pub fn vram_clear_all(c: &mut Ctx) {
    c.a[0] = c.clr();
    c.mmtm_sp(&[1, 2]);
    c.a[1] = c.clr();
    c.st_(DMA_CONFIG, 0, 0);
    c.a[1] = c.movi(0);
    c.a[2] = c.movi(0x1_0000);
    let (a1, v) = (c.a[1], c.a[0]);
    c.a[1] = fill(c, a1, 1, v, 0x1_0000);
    c.a[2] = 0;
    c.mmfm_sp(&[1, 2]);
}

/// video_reset after its INTENB write (FF806050-FF806120 stay ROM: an
/// I/O register): the zero lists, blitter idle, screen tables, the
/// palettes, bg_clear, the display lists' heads, the object free list
/// (166h objects of 210h from 102D6F0, also the blit queue's start), then
/// on into blit_regs_init.
pub fn video_reset_b(c: &mut Ctx) {
    c.a[1] = c.movi(0xFF80_68A0);
    if c.call(super::misc::zero_words_list, 0xFF80_6190) {
        return;
    }
    c.a[1] = c.movi(0xFF80_69E0);
    if c.call(super::misc::zero_longs_list, 0xFF80_61F0) {
        return;
    }
    if c.call(blit_wait_idle, 0xFF80_6220) {
        return;
    }
    let a0 = c.a[0];
    c.st_(DMA_CONFIG, 0, a0);
    c.a[0] = c.movi(0xFFFF_FFFF);
    c.st_(0x0105_B990, 1, 0xFFFF_FFFF);
    c.st_(0x0105_B9B0, 1, 0xFFFF_FFFF);
    c.a[0] = c.ld(0x0187_FFA0, 1);
    let a0 = c.a[0];
    c.st_(0x0105_B9D0, 1, a0);
    c.st_(0x0105_B9F0, 1, a0);
    c.a[1] = c.movi(0x1F_E000);
    c.a[14] = c.movi(0x3F3F_3F3F);
    c.b[0] = c.movi(0x200);
    let (a1, v) = (c.a[1], c.a[14]);
    c.a[1] = fill(c, a1, 0, v, 0x200);
    c.b[0] = 0;
    if c.call(super::palette::palette_init, 0xFF80_6430) {
        return;
    }
    c.a[0] = c.movk(1);
    c.st_(0x0106_2160, 0, 1);
    c.a[0] = c.movi(0xFFDD_6A90);
    if c.call(super::palette::palette_get, 0xFF80_64D0) {
        return;
    }
    c.mmfm_sp(&[0, 1, 2, 3, 4, 5]);
    if c.call(super::bg::bg_clear, 0xFF80_6520) {
        return;
    }
    c.mmtm_sp(&[0, 1, 2, 3]);
    c.a[3] = c.movi(0x166);
    c.a[0] = c.movi(0);
    c.st_(0x0106_08E0, 1, 0);
    c.st_(0x0106_0920, 1, 0);
    c.a[0] = c.movi(0xFE_0190);
    c.st_(0x0106_0900, 1, 0xFE_0190);
    c.st_(0x0106_0940, 1, 0xFE_0190);
    c.a[1] = c.movi(0x0102_D6F0);
    c.st_(BLIT_QUEUE_PTR, 1, 0x0102_D6F0);
    c.a[1] = c.movi(0x0102_D6F0);
    c.st_(OBJ_FREE, 1, 0x0102_D6F0);
    loop {
        c.a[2] = c.mov(c.a[1]);
        c.a[1] = c.add(c.a[1], 0x210);
        let (a2, a1) = (c.a[2], c.a[1]);
        c.st_(a2, 1, a1);
        c.a[3] = c.a[3].wrapping_sub(1);
        if c.a[3] == 0 {
            break;
        }
    }
    let (a2, a0) = (c.a[2], c.a[0]);
    c.st_(a2, 1, a0);
    c.mmfm_sp(&[0, 1, 2, 3]);
    blit_regs_init(c);
}

/// The DMA interrupt's B registers: B8 queue end 0, B9 2, B11 the
/// blitter's register file top (1A000C0), B12 80000h, B14 = blit_queue_ptr's
/// address (the queue read pointer), B13 (blits pending) 0.
pub fn blit_regs_init(c: &mut Ctx) {
    c.b[8] = c.clr();
    c.b[9] = c.movi(2);
    c.b[11] = c.movi(0x01A0_00C0);
    c.b[12] = c.movi(0x8_0000);
    c.a[1] = c.movi(BLIT_QUEUE_PTR);
    c.b[14] = c.mov(c.a[1]);
    c.b[13] = c.clr();
}

/// The blitter's control registers at start-up.
pub fn io_init(c: &mut Ctx) {
    c.a[2] = c.movi(0x30);
    c.st_(0x01A0_00F0, 0, 0x30);
    c.a[2] = c.movi(0x01FC_0000);
    c.st_(0x01A0_00C0, 1, 0x01FC_0000);
    c.a[2] = c.movk(0x10);
    c.st_(0x01A0_00F0, 0, 0x10);
    c.a[2] = c.movi(0x01FF_0000);
    c.st_(0x01A0_00C0, 1, 0x01FF_0000);
    c.a[2] = c.movi(0x30);
    c.st_(0x01A0_00F0, 0, 0x30);
}

/// Wait until the blitter's busy bit (status sign) is clear.
pub fn blit_wait_idle(c: &mut Ctx) {
    let a0 = c.a[0];
    c.pushf(1, a0);
    loop {
        c.a[0] = c.ld(DMA_STATUS, 0);
        if !c.flag(ST_N) {
            break;
        }
    }
    c.a[0] = c.pop();
}

/// The sound board's reset line pulsed (30h, a delay, 20h).
pub fn sound_reset_pulse(c: &mut Ctx) {
    c.mmtm_sp(&[0]);
    c.a[0] = c.movi(0x30);
    c.st_(SOUND_CTRL, 0, 0x30);
    c.a[0] = c.movi(0x1770);
    c.a[0] = 0;
    c.a[0] = c.movi(0x20);
    c.st_(SOUND_CTRL, 0, 0x20);
    c.mmfm_sp(&[0]);
}

/// A3 = a sound command (two bytes): unless sound_muted, the high byte
/// then the low one to SOUND_PORT, each after sound_wait_ready (given up
/// when the board never gets ready for the first).
pub fn sound_send(c: &mut Ctx) {
    c.mmtm_sp(&[0, 1, 2, 3, 4]);
    c.a[0] = c.ld(SOUND_MUTED, 0);
    if c.cc(Cc::Eq) {
        c.a[0] = c.mov(c.a[3]);
        c.a[3] = c.sll(c.a[3], 0x10);
        c.a[3] = c.srl(c.a[3], 0x18);
        if c.call(sound_wait_ready, 0xFFB5_A1C0) {
            return;
        }
        if c.flag(ST_N) {
            let a3 = c.a[3];
            c.st_(SOUND_PORT, 0, a3);
            c.a[0] = c.sll(c.a[0], 0x18);
            c.a[0] = c.srl(c.a[0], 0x18);
            if c.call(sound_wait_ready, 0xFFB5_A240) {
                return;
            }
            let a0 = c.a[0];
            c.st_(SOUND_PORT, 0, a0);
        }
    }
    c.mmfm_sp(&[0, 1, 2, 3, 4]);
}

/// Poll the sound board's status up to 107ACh times: N set when ready
/// (A1 the status), else A4 0 with N clear.
pub fn sound_wait_ready(c: &mut Ctx) {
    c.a[4] = c.movi(0x1_07AC);
    loop {
        c.a[1] = c.ldb(SOUND_STATUS);
        if c.flag(ST_N) {
            return;
        }
        c.a[4] = c.a[4].wrapping_sub(1);
        if c.a[4] == 0 {
            break;
        }
    }
    c.a[4] = c.sra(c.a[4], 1);
}

/// A14 = a blit job's first two longs (A2, A4): blit_queue_add with them.
pub fn blit_queue_add_a14(c: &mut Ctx) {
    c.mmtm_sp(&[2, 4, 13]);
    let a14 = c.a[14];
    c.a[2] = c.ld(a14, 1);
    c.a[4] = c.ld(a14.wrapping_add(0x40), 1);
    blit_queue_add_body(c);
}

/// (A2, A4, A13 pushed) blit_queue_lock held while A1-A5 are stored below
/// blit_queue_ptr, unless the pointer is already at the floor (then the
/// lock stays set).
pub fn blit_queue_add_body(c: &mut Ctx) {
    c.a[13] = c.movk(1);
    c.st_(BLIT_QUEUE_LOCK, 0, 1);
    c.a[13] = c.ld(BLIT_QUEUE_PTR, 1);
    c.cmp(c.a[13], BLIT_QUEUE_FLOOR);
    if !c.cc(Cc::Ls) {
        let p = c.a[13];
        c.a[13] = mmtm(c, p, &[1, 2, 3, 4, 5]);
        let a13 = c.a[13];
        c.st_(BLIT_QUEUE_PTR, 1, a13);
        c.a[13] = c.clr();
        c.st_(BLIT_QUEUE_LOCK, 0, 0);
    }
    c.mmfm_sp(&[2, 4, 13]);
}

/// Push A1-A5 (a blitter job) onto the blit queue.
pub fn blit_queue_add(c: &mut Ctx) {
    c.mmtm_sp(&[2, 4, 13]);
    blit_queue_add_body(c);
}

pub fn blit_queue_add_jr(c: &mut Ctx) {
    blit_queue_add(c);
}

/// A7 = a DMA command block: its words/longs packed into A1-A6 (A6 gets
/// control | 8002h in its high word) and stored below A0.
pub fn dma_cmd_push(c: &mut Ctx) {
    let a7 = c.a[7];
    c.a[5] = c.ld(a7.wrapping_add(0x40), 1);
    c.a[6] = c.ld(a7.wrapping_add(0x10), 0);
    c.a[3] = c.ld(a7, 0);
    c.a[6] = c.sll(c.a[6], 0x10);
    c.a[3] = c.or(c.a[3], c.a[6]);
    c.a[6] = c.ld(a7.wrapping_add(0x60), 0);
    c.a[6] = c.or(c.a[6], 0x8002);
    c.a[6] = c.sll(c.a[6], 0x10);
    let a0 = c.a[0];
    c.a[0] = mmtm(c, a0, &[1, 2, 3, 4, 5, 6]);
}

/// (display list walk) B8 = A1: where the DMA interrupt stops.
pub fn dl_b8_set(c: &mut Ctx) {
    c.b[8] = c.mov(c.a[1]);
}

/// bitmap_decode's code tables (B0, B1), then lz_window.
pub fn bitmap_tables(c: &mut Ctx) {
    c.b[0] = c.movi(0x010B_2E90);
    c.b[1] = c.movi(0x010B_4E90);
    lz_window(c);
}

/// The LZ window: A0 its mask 1007FFF, A6 its base 1000000; B7 C0C0h, B8
/// the blitter's config register.
pub fn lz_window(c: &mut Ctx) {
    c.a[0] = c.movi(0x0100_7FFF);
    c.a[6] = c.movi(0x0100_0000);
    c.b[7] = c.movi(0xC0C0);
    c.b[8] = c.movi(0x01A0_0080);
}

/// A8 = a picture header: A6 / A1 / A4 / A7 its first four fields (A14
/// the header), B3 = A1 (rows), B9 = A6 (width); A0 0 (Z).
pub fn bitmap_header(c: &mut Ctx) {
    c.a[14] = c.mov(c.a[8]);
    c.a[0] = c.movk(0x1E);
    let w = c.fsize(0);
    for r in [6, 1, 4, 7] {
        let a8 = c.a[8];
        c.a[r] = c.ld(a8, 0);
        c.a[8] = a8.wrapping_add(w);
    }
    c.b[3] = c.mov(c.a[1]);
    c.b[9] = c.mov(c.a[6]);
    c.a[0] = c.clr();
}

/// palette_get of the picture's palette (header A8 - 10h); when found the
/// colour count A7 is stepped over (A8 += A7 words), B4 = the slot, A1 =
/// count * 10h + 1 (NZ).
pub fn bitmap_palette(c: &mut Ctx) {
    c.a[0] = c.mov(c.a[8]);
    c.a[0] = c.dec(c.a[0], 0x10);
    if c.call(super::palette::palette_get, 0xFF96_BA20) {
        return;
    }
    if c.cc(Cc::Eq) {
        return;
    }
    c.a[1] = c.mov(c.a[7]);
    c.a[1] = c.sll(c.a[1], 4);
    c.a[8] = c.add(c.a[8], c.a[1]);
    c.b[4] = c.mov(c.a[0]);
    c.a[1] = c.inc(c.a[1], 1);
}

/// (dma_irq, all blits done) VIDEO_CONTROL bits 8-9 = 1, the blitter's
/// clip / config registers, then the registers fighter_shadow uses (A3
/// command, A6 y, A7 x, A12 source, B0 status, B1 scroll_y, B6 / B7) and
/// both fighters' shadows.
pub fn video_init_regs(c: &mut Ctx) {
    c.a[2] = c.ld(VIDEO_CONTROL_COPY, 0);
    c.a[2] = c.and(c.a[2], 0xFCFF);
    c.a[2] = c.or(c.a[2], 0x100);
    let a2 = c.a[2];
    c.st_(VIDEO_CONTROL, 0, a2);
    c.st_(VIDEO_CONTROL_COPY, 0, a2);
    c.a[2] = c.movi(0x0100_0100);
    c.st_(0x01A0_00A0, 1, 0x0100_0100);
    c.a[2] = c.movi(0x0F0F_0000);
    c.st_(DMA_CONFIG, 1, 0x0F0F_0000);
    c.a[8] = c.movk(1);
    c.st_(0x01A0_0070, 0, 1);
    c.a[8] = c.clr();
    c.a[3] = c.movi(0x01A0_0000);
    c.st_(0x01A0_0000, 0, 0);
    c.a[3] = c.a[3].wrapping_add(c.fsize(0));
    c.a[6] = c.movi(0x01A0_0050);
    c.a[7] = c.movi(0x01A0_0040);
    c.a[12] = c.movi(0x01A0_0020);
    c.b[0] = c.movi(DMA_STATUS);
    c.b[1] = c.ld(0x0105_D890, 1);
    c.b[6] = c.ld(0x0105_F470, 0);
    c.b[7] = c.ld(0x0105_F320, 0);
    let b7 = c.b[7];
    c.pushf(1, b7);
    c.a[8] = c.ld(0x0106_09D0, 1);
    c.b[7] = c.ld(0x0105_F310, 0);
    if c.call(super::render::fighter_shadow, 0xFF80_1430) {
        return;
    }
    c.a[8] = c.ld(0x0106_1580, 1);
    c.b[7] = c.pop();
    super::render::fighter_shadow(c);
}
