//! The whole game run natively: the rewritten functions driven by a
//! trampoline, the display interrupt's work done in Rust once a frame,
//! blits drawn at once, and the board's other chips stood in for by what
//! the game sees of them. No TMS34010, blitter, PIC or ADSP is emulated.
//!
//! - [`Board`]: memory as the game addresses it (RAM, CMOS, VRAM, palette,
//!   program and graphics ROM, the latches of the I/O chips), a [`Mem`].
//! - [`Machine`]: the CPU's registers and the trampoline. A rewrite either
//!   returns (RETS: the return address is popped) or names where execution
//!   goes on (`Ctx::jump`); each such address must itself be a rewrite.
//! - [`Machine::run_frame`]: the display interrupt, then the main loop until
//!   it is back in its idle pass with no frame pending.
//!
//! Code that waits for the interrupt inside one rewrite (a boot-time wait
//! for the frame counter, say) gets it from [`Board`] itself: after
//! [`INLINE_IRQ_ACCESSES`] memory accesses with no interrupt, the next
//! access runs it in between, as the board would.

use super::{dcs, draw, frame};
use crate::ctx::{Ctx, Mem};

/// TMS34010 I/O registers (word index of C0000000 + 10h n).
pub mod io {
    pub const HEBLNK: usize = 0x01;
    pub const HSBLNK: usize = 0x02;
    pub const VEBLNK: usize = 0x05;
    pub const VSBLNK: usize = 0x06;
    pub const DPYCTL: usize = 0x08;
    pub const DPYSTRT: usize = 0x09;
    pub const INTENB: usize = 0x11;
    pub const DPYTAP: usize = 0x1B;
    pub const HCOUNT: usize = 0x1C;
    pub const VCOUNT: usize = 0x1D;
    pub const DPYADR: usize = 0x1E;
    /// INTENB/INTPEND: display interrupt.
    pub const DI: u16 = 0x0400;
}

/// The visible picture as MAME's screen has it: x 101-500, y 20-273.
pub const VIS_X: (usize, usize) = (101, 501);
pub const VIS_Y: (usize, usize) = (20, 274);
pub const WIDTH: usize = VIS_X.1 - VIS_X.0;
pub const HEIGHT: usize = VIS_Y.1 - VIS_Y.0;
mod save;
pub use save::Saved;

/// MAME midwunit screen: 8 MHz pixel clock, 506 x 289 = 54.7 Hz.
pub const FRAME_SECONDS: f64 = 506.0 * 289.0 / 8e6;

/// Memory accesses without a display interrupt after which one is run in
/// between (a frame is ~114k CPU cycles on the board).
pub const INLINE_IRQ_ACCESSES: u64 = 400_000;
/// Memory accesses in one frame after which run_frame gives up.
pub const STUCK_ACCESSES: u64 = 200_000_000;

const RESET: u32 = 0xFF81_78E0;
/// process_main_idle: the main loop's idle pass.
const MAIN_IDLE: u32 = 0xFF96_9640;
const FRAMES_PENDING: u32 = 0x0106_A0E0;
/// The process pool: A8h blocks of 6F0h from 106A110, free list at 106A0C0.
const PROC_FREE: u32 = 0x0106_A0C0;
const POOL: u32 = 0x0106_A110;
const POOL_END: u32 = POOL + 0xA8 * 0x6F0;
/// A new process's variables and stack (cleared natively, see Board::proc_alloc).
const PROC_VARS: (u32, u32) = (0x100, 0x6F0);
const FRAME_COUNT: u32 = 0x0105_D800;
const PAGE_Y: u32 = 0x0105_D7C0;
const PAGE_MODE: u32 = 0x0105_D810;
const FRAME_TASK_ON: u32 = 0x0105_D820;
const PAL_QUEUE_FLUSH: u32 = 0xFF96_8290;
const COIN_DEBOUNCE: u32 = 0xFFB9_9500;
/// The interrupt's own stack (outside the board's address space).
const IRQ_STACK_TOP: u32 = 0x0E00_0000;
const IRQ_STACK_WORDS: usize = 0x1000;

/// Wolf-unit DMA blitter register indices (MAME's numbering, see frame::Blit).
const DMA_COMMAND: usize = 1;
const DMA_PALETTE: usize = 8;
const DMA_CONFIG: usize = 15;

/// A picture wider than the board's, `margin` more columns each side.
/// The game itself is not changed: each frame, before the real drawing,
/// [`Board::wide_pass`] runs the background streaming (with a wider
/// window) and the frame's object walk (with a wider clip) on a
/// throwaway copy-on-write view of RAM, and its blits are drawn here,
/// `margin` pixels to the right, with clips at the screen's edges opened.
/// The game's direct blits and the CPU's VRAM writes are copied here too.
pub struct Wide {
    pub margin: usize,
    /// 1024 entries a row, 512 rows (both pages), as VRAM's rows. With
    /// `lazy`, drawing into it waits in `pending` until it is looked at
    /// ([`Wide::flush`]): with the display list on, the picture is only
    /// wanted for screens without one.
    pub buf: Vec<u16>,
    lazy: bool,
    pending: Vec<WideOp>,
    /// The game's bg_stream count when last seen, and the frame it changed.
    streams: u64,
    streamed_at: u64,
    /// For measuring blits (see [`Wide::extent`]).
    scratch: super::list::Scratch,
    extents: super::FastMap<[u16; 13], Option<(i32, i32)>>,
    /// How many columns of a layer's art the mirror may cut off to put its
    /// axis somewhere plain (UMK3_EDGECUT, default 40), and its working.
    cut: i32,
    layer_buf: Vec<u16>,
    /// (Columns in from the end: to the axis, and to the art's last.)
    axes: std::collections::HashMap<(u8, bool, u64), (i32, i32)>,
    /// The mode select's margin strips' sources, for a margin width
    /// ([`mode_margins`]).
    mode_from: Option<(i32, [Vec<i32>; 2])>,
    /// Margins made by the texture library ([`grow_margins`]): for which
    /// art (a hash), and their blits (page 0's rows). The last few kept.
    tex: Vec<(u64, Vec<frame::Blit>)>,
    /// Where the next texture's pixels go in the graphics ROM's empty end.
    tex_next: usize,
    /// Background layers' ends grown by the texture library
    /// ([`Wide::layer_ext`]), by module, side and palettes; None: could not
    /// be made. And where the next one's pixels go.
    ext: super::FastMap<(u32, bool, u64), Option<LayerExt>>,
    ext_next: usize,
    ext_seen: std::collections::HashSet<(u32, bool)>,
    /// Palettes only the margins use ([`wide_palettes`]): bank
    /// [`WIDE_BANK`] + i holds the ROM palette `.0`, last used in frame `.1`.
    pal_banks: Vec<(u32, u64)>,
    /// Where the fight stages' layers are carried on past their ends.
    edges: super::edges::Edges,
}

/// Palette RAM banks the game never uses (its slots are 0-59h of 80h).
const WIDE_BANK: u16 = 0x5A;

/// A background layer's end grown outwards ([`Wide::layer_ext`]): its
/// pixels in the graphics ROM, a blit's worth for each palette bank
/// (first the main bank's underlay); `cols` wide and `rows` tall, from
/// `start` columns past the layer's module end (outwards; its art's last
/// column + 1), its rows from `row` rows below the page's top when the
/// layer's rows were `kyp` below it.
#[derive(Clone)]
struct LayerExt {
    banks: Vec<(u16, u32)>,
    cols: i32,
    rows: i32,
    start: i32,
    row: i32,
    kyp: i32,
}

/// Background layers' module ends grown by the texture library (see
/// [`mirror_apply`]): module, side (L, R or B for both), picked by eye
/// from each stage's ends grown and mirrored (UMK3_EXTDUMP).
const EXT_ENDS: &[(u32, char)] = &[
    // Kahn's Tower: the brick wall, a niche no longer repeated in the
    // margins. (Others tried: the Subway's and Rooftop's walls and the
    // River's water never show; the Desert's sky, the Bridge, the Lair's
    // lava, Pit 3 and the Tower's floor and statues came out as blocks,
    // stray fragments or holes; the rest no better than mirrored.)
    (0xFFD0_9EF0, 'B'),
];

/// Background layers' module ends not mirrored at all (module, side as in
/// [`EXT_ENDS`]): the art just stops, the layers behind showing past it.
/// The last columns given (the end's own piece) are also left out of the
/// layer's underlay, which then carries the rest of it on behind.
const NO_MIRROR: &[(u32, char, i32)] = &[
    // Kahn's Tower: the wall's front layer ends in a ledge with a statue,
    // which mirrored stood back to back with its twin.
    (0xFFD0_9E60, 'B', 135),
    // Kahn's Kave: both layers run out at the ends (the original shows
    // black past them inside the 4:3 picture too); mirrored, about their
    // ends or the screen's edge, the cave wall slid and flipped as it
    // scrolled. Not mirrored at all (no underlay either).
    (0xFFCE_C480, 'B', i32::MAX / 2),
    (0xFFCE_C510, 'B', i32::MAX / 2),
    // The Portal: the spires and bridge at its ends stood twinned; past
    // them the sky (grown from its clouds) shows.
    (0xFFD0_C2E0, 'B', i32::MAX / 2),
];

/// The [`NO_MIRROR`] end's piece's width, if the end is one.
fn no_mirror(module: u32, left: bool) -> Option<i32> {
    NO_MIRROR.iter().find(|&&(m, l, _)| m == module && (l == if left { 'L' } else { 'R' } || l == 'B')).map(|e| e.2)
}

/// The graphics ROM's other empty stretch: grown layer ends' pixels.
const EXT_BASE: usize = 0x100_0000;
const EXT_END: usize = 0x140_0000;

impl Wide {
    pub const STRIDE: usize = 1024;
    pub fn new(margin: usize) -> Self {
        Wide {
            margin: margin.min(300),
            buf: vec![0; Self::STRIDE * 512],
            lazy: false,
            pending: Vec::new(),
            streams: 0,
            streamed_at: 0,
            scratch: Default::default(),
            extents: Default::default(),
            cut: std::env::var("UMK3_EDGECUT").ok().and_then(|v| v.parse().ok()).unwrap_or(40).clamp(0, 64),
            layer_buf: vec![0; 1024 * 512],
            axes: Default::default(),
            mode_from: None,
            tex: Vec::new(),
            tex_next: TEX_BASE,
            ext: Default::default(),
            ext_next: EXT_BASE,
            ext_seen: Default::default(),
            pal_banks: vec![(0, 0); 0x80 - WIDE_BANK as usize],
            edges: Default::default(),
        }
    }
    /// The picture's width.
    pub fn width(&self) -> usize {
        WIDTH + 2 * self.margin
    }
    /// Not drawn by anything (the margins of an erased page): black.
    pub const NONE: u16 = 0xffff;

    /// A blit as drawn into the wide picture.
    pub fn widen(&self, regs: &[u16; 18]) -> [u16; 18] {
        use draw::{COMMAND, HEIGHT, LEFTCLIP, OFFSETHI, OFFSETLO, RIGHTCLIP, WIDTH as W, XSTART};
        let m = self.margin as u16;
        let mut r = *regs;
        // A floor row (floor_rows: one line, the screen's width, from an
        // image three screens wide): start it `margin` earlier, wider.
        if r[HEIGHT] == 1 && r[W] == WIDTH as u16 {
            let bpp = match (r[COMMAND] >> 12) & 7 {
                0 => 8,
                b => b as u32,
            };
            let off = (r[OFFSETLO] as u32 | (r[OFFSETHI] as u32) << 16).wrapping_sub(bpp * m as u32);
            (r[OFFSETLO], r[OFFSETHI]) = (off as u16, (off >> 16) as u16);
            r[W] += 2 * m;
            r[XSTART] = r[XSTART].wrapping_sub(m) & 0x3ff;
        }
        // A colour fill (mode C: no source pixels) about the screen's width
        // from its left edge (gradient_backdrop's bands): fill the margins
        // too, exactly as it would have.
        if r[COMMAND] & 0x0f == 0x0c && r[W] >= 384 && r[W] <= WIDTH as u16 && (r[XSTART] & 0x3ff).abs_diff(PAGE_X as u16) <= 8 {
            r[XSTART] = (PAGE_X as u16).wrapping_sub(m) & 0x3ff;
            r[W] = WIDTH as u16 + 2 * m;
        }
        r[XSTART] = r[XSTART].wrapping_add(m) & 0x3ff;
        let (l, rt) = (r[LEFTCLIP] & 0x3ff, r[RIGHTCLIP] & 0x3ff);
        // (The game's own clip is 0..1FFh, the page; nearer ones, and ones
        // in the margins, are the wide pass's own: see [`clip_col`].)
        let m = m as i32;
        r[LEFTCLIP] = if l == 0 { 0 } else { (clip_dec(l) + m).max(0) as u16 };
        r[RIGHTCLIP] = if rt == 0x1ff || rt == 0x3ff { 0x3ff } else { (clip_dec(rt) + m).clamp(0, 0x3fe) as u16 };
        r
    }

    fn blit(&mut self, regs: &[u16; 18], gfx: &[u8]) {
        if self.lazy {
            // (Widened now: as the wide state stands at this blit.)
            let r = self.widen(regs);
            self.pending.push(WideOp::Blit(r));
            if self.pending.len() > PENDING_MAX {
                self.flush(gfx);
            }
            return;
        }
        let r = self.widen(regs);
        draw::execute_to(&r, gfx, &mut self.buf, Self::STRIDE);
    }

    /// A CPU write into VRAM (two pixels at `at`), copied.
    fn write(&mut self, at: usize, v: [u16; 2], gfx: &[u8]) {
        if self.lazy {
            self.pending.push(WideOp::Write(at, v));
            if self.pending.len() > PENDING_MAX {
                self.flush(gfx);
            }
            return;
        }
        self.buf[at..at + 2].copy_from_slice(&v);
    }

    /// One row filled, all its columns.
    fn fill_row(&mut self, row: usize, v: u16, gfx: &[u8]) {
        let op = WideOp::Row(row, v);
        if self.lazy {
            self.pending.push(op);
            if self.pending.len() > PENDING_MAX {
                self.flush(gfx);
            }
            return;
        }
        op.run(&mut self.buf, Self::STRIDE, gfx);
    }

    /// Draws what waits, in order.
    pub fn flush(&mut self, gfx: &[u8]) {
        let mut pending = std::mem::take(&mut self.pending);
        for op in pending.drain(..) {
            op.run(&mut self.buf, Self::STRIDE, gfx);
        }
        self.pending = pending;
    }

    /// The page's rows from `y0` filled with `row` (one line, all
    /// [`Wide::STRIDE`] columns). What waits to be drawn only into them
    /// is dropped.
    fn erase(&mut self, y0: usize, row: Vec<u16>) {
        if self.lazy {
            self.pending.retain(|op| !op.inside(y0, Self::STRIDE));
            self.pending.push(WideOp::Erase(y0, row));
        } else {
            erase_rows(&mut self.buf, Self::STRIDE, y0, &row);
        }
    }
}

/// Drawing that waits, into the wide picture ([`Wide::lazy`]) or VRAM
/// ([`Board::set_lazy`]).
enum WideOp {
    Blit([u16; 18]),
    Write(usize, [u16; 2]),
    /// One row filled with one pixel.
    Row(usize, u16),
    /// A page's rows filled: the first, and what with.
    Erase(usize, Vec<u16>),
}

/// The rows an erase fills.
const ERASE_ROWS: usize = 254;

impl WideOp {
    /// Draws only into the rows an erase from `y0` fills (the rows mod 512).
    fn inside(&self, y0: usize, stride: usize) -> bool {
        let within = |t: usize, n: usize| ((t + 512 - y0) & 511) + n <= ERASE_ROWS;
        match self {
            // (A blit draws only within its clip window's rows.)
            WideOp::Blit(b) => {
                let (t, bt) = ((b[draw::TOPCLIP] & 0x1ff) as usize, (b[draw::BOTCLIP] & 0x1ff) as usize);
                t > bt || within(t, bt - t + 1)
            }
            WideOp::Write(at, _) => within(at / stride, 1),
            WideOp::Row(y, _) => within(*y, 1),
            WideOp::Erase(y, _) => *y == y0,
        }
    }

    fn run(&self, buf: &mut [u16], stride: usize, gfx: &[u8]) {
        match self {
            WideOp::Blit(r) => {
                draw::execute_to(r, gfx, buf, stride);
            }
            WideOp::Write(at, v) => buf[*at..*at + 2].copy_from_slice(v),
            WideOp::Row(y, v) => buf[y * stride..][..stride].fill(*v),
            WideOp::Erase(y0, row) => erase_rows(buf, stride, *y0, row),
        }
    }
}

/// (VRAM has 1024 rows, and the board's erase runs on into the second 512;
/// the wide picture's wrap.)
fn erase_rows(buf: &mut [u16], stride: usize, y0: usize, row: &[u16]) {
    let rows = buf.len() / stride;
    for r in 0..ERASE_ROWS {
        buf[((y0 + r) % rows) * stride..][..stride].copy_from_slice(row);
    }
}

/// Waiting drawing past which it is done anyway (a few frames' worth: all
/// of it at once is not to be a stall).
const PENDING_MAX: usize = 1 << 11;

/// bg_layer_table: 8 x (block flags base, &scroll_y, &layer_x, &module list).
const BG_LAYER_TABLE: u32 = 0xFF94_7CD0;
/// A layer's block flags: the byte at base - 8 + block index (bit 7 =
/// spawned; one bit address apart), at most C80h of them.
const BG_FLAGS_LEN: u32 = 0xC80;
/// The 4:3 picture's left column in blit coordinates (the page's x offset).
const PAGE_X: i32 = 0x38;

/// Scenery past a layer's art: where a background layer's art ends in the
/// wide picture's margins (or within [`MIRROR_SLACK`] of the 4:3 edge:
/// some art ends in a few clear columns), its blits near that end are
/// drawn again mirrored (x-flipped, clipped to the outside) about an axis
/// at the end or a little inside it ([`Wide::pick_axis`]), right
/// after themselves so the layers keep their order. Far layers are often
/// exactly one screen wide and never scroll, so the margins would
/// otherwise be bare. Gaps the 4:3 picture shows are left alone.
/// Blits are in the game's columns (before [`Wide::widen`]).
/// [`mirror_layers`] reads which layer each blit is (game memory);
/// [`mirror_apply`] adds the blits (graphics ROM).
const MIRROR_SLACK: i32 = 4;

/// How many empty columns at a layer's end [`Wide::pick_axis`] trims off.
const PICK_TRIM: i32 = 16;

/// Which layer each blit is, and where each layer's art (all its
/// module's blocks) starts and ends, in blit columns.
#[derive(Default)]
struct LayerInfo {
    layer: Vec<Option<u8>>,
    /// Each layer's blocks as (x0, x1, y0, y1) in blit columns and rows
    /// (rows mod 512), when known.
    blocks: [Option<Vec<(i32, i32, i32, i32)>>; 8],
    /// Each layer's module (its art's address): what a mirror axis is kept for.
    module: [u32; 8],
    /// Each layer's module's place (its list entry's x, y), and the offset
    /// from module to blit columns and rows.
    place: [(i32, i32); 8],
    k: [Option<(i32, i32)>; 8],
    /// Which of its layer's blocks each blit is (the game's own blits).
    block: Vec<Option<u32>>,
    /// The palette slots' colours' addresses (as palette_get_bg finds them).
    slots: Vec<u32>,
    /// With UMK3_PANODUMP: the layers' colours as in ROM (by address).
    colours: super::FastMap<u32, Vec<u16>>,
}

fn mirror_layers(mem: &mut dyn Mem, blits: &[frame::Blit], tags: &[u64], margin: i32) -> LayerInfo {
    let rw = |m: &mut dyn Mem, a: u32| m.rd(a);
    let rl = |m: &mut dyn Mem, a: u32| m.rd(a) as u32 | (m.rd(a + 16) as u32) << 16;
    // Each layer's flag bytes (one per block, from base - 8), and its
    // module's art in the layer's columns: the module (one a layer: a
    // pointer, then x and y words) holds its size, block count, blocks
    // (40h bits: +10h x, +30h low 12 bits size index) and size table
    // (50h bits an entry, +0 width).
    let mut flags = [0u32; 8];
    let mut art: [Option<Vec<(i32, i32, i32, i32)>>; 8] = Default::default();
    let mut modules = [0u32; 8];
    let mut places = [(0i32, 0i32); 8];
    for i in 0..8 {
        let t = BG_LAYER_TABLE + i as u32 * 0x80;
        flags[i] = rl(mem, t).wrapping_sub(8);
        let list_at = rl(mem, t + 0x60);
        if !(0x0100_0000..0x0140_0000).contains(&list_at) {
            continue;
        }
        let list = rl(mem, list_at);
        if list < 0xFF80_0000 || list == 0xFF96_6980 {
            continue;
        }
        let module = rl(mem, list);
        if !(0xFF80_0000..0xFFFF_0000).contains(&module) {
            continue;
        }
        let size = rw(mem, module) as i16 as i32;
        let size_y = rw(mem, module + 0x10) as i16 as i32;
        let mx = match rw(mem, list + 0x20) {
            0x8000 => -size,
            0x8001 => 0,
            x => x as i16 as i32,
        };
        let my = match rw(mem, list + 0x30) {
            0x8000 => -size_y,
            0x8001 => 0,
            y => y as i16 as i32,
        };
        let (n, blocks, sizes) = (rw(mem, module + 0x20) as u32, rl(mem, module + 0x30), rl(mem, module + 0x50));
        if n == 0 || n > BG_FLAGS_LEN || blocks < 0xFF80_0000 || sizes < 0xFF80_0000 {
            continue;
        }
        let mut v = Vec::with_capacity(n as usize);
        for j in 0..n {
            let b = blocks + j * 0x40;
            let (x, y) = (rw(mem, b + 0x10) as i16 as i32 + mx, rw(mem, b + 0x20) as i16 as i32 + my);
            let idx = rw(mem, b + 0x30) as u32 & 0xfff;
            let (w, h) = (rw(mem, sizes + idx * 0x50) as i16 as i32, rw(mem, sizes + idx * 0x50 + 0x10) as i16 as i32);
            v.push((x, x + w, y, y + h));
        }
        art[i] = Some(v);
        modules[i] = module;
        places[i] = (mx, my);
    }
    let mut info = LayerInfo { module: modules, place: places, ..Default::default() };
    // Layer to blit columns: the commonest offset among a layer's
    // blits from their blocks' places in the module.
    let mut ks: Vec<std::collections::HashMap<(i32, i32), u32>> = vec![Default::default(); 8];
    for (b, &t) in blits.iter().zip(tags) {
        let l = if t == 0 || t >> 48 == frame::TAG_FLOOR >> 48 {
            info.block.push(None);
            None
        } else {
            // A background block's object holds its flag byte's address.
            let obj = ((t >> 32) as u32 & 0x00FF_FFFE) | 0x0100_0000;
            let s = rl(mem, obj + 0x20);
            let l = flags.iter().position(|&f| (f..f + BG_FLAGS_LEN).contains(&s));
            info.block.push(l.map(|l| s.wrapping_sub(flags[l]).wrapping_sub(1)));
            if let Some(l) = l {
                // Its block: the flag bit's index, less one.
                let j = s.wrapping_sub(flags[l]).wrapping_sub(1) as usize;
                if let Some(&(x0, _, y0, _)) = art[l].as_ref().and_then(|v| v.get(j)) {
                    // (A flipped blit's x is its right column.)
                    let w = (b[draw::WIDTH] & 0x3ff) as i32;
                    let x = (b[draw::XSTART] & 0x3ff) as i32 - if b[draw::COMMAND] & 0x10 != 0 { w - 1 } else { 0 };
                    // (Columns wrap at 1024: the place nearest the wide
                    // screen, as it was drawn; streamed blocks lie just
                    // past either edge.)
                    let (vl, vr) = (PAGE_X - margin, PAGE_X + WIDTH as i32 + margin);
                    let dist = |a: i32| if a + w <= vl { vl - (a + w) } else if a >= vr { a - vr } else { 0 };
                    let x = [x, x - 1024, x + 1024].into_iter().min_by_key(|&a| dist(a)).unwrap();
                    let kx = x - x0;
                    let ky = ((b[draw::YSTART] & 0x1ff) as i32 - y0).rem_euclid(512);
                    *ks[l].entry((kx, ky)).or_default() += 1;
                }
            }
            l.map(|l| l as u8)
        };
        info.layer.push(l);
    }
    // A frame without a vote (few blocks drawn) keeps the layer's last
    // offset, moved as its scroll has: the module is still there.
    thread_local! {
        static LAST: std::cell::RefCell<super::FastMap<(usize, u32), (i32, i32)>> = Default::default();
    }
    for (i, k) in ks.iter().enumerate() {
        let t = BG_LAYER_TABLE + i as u32 * 0x80;
        // (The layer's x and y scrolls, 16.16, through its pointers.)
        let (px, py) = (rl(mem, t + 0x40), rl(mem, t + 0x20));
        let (lx, ly) = ((rl(mem, px) >> 16) as i16 as i32, (rl(mem, py) >> 16) as i16 as i32);
        let voted = k.iter().max_by_key(|e| (*e.1, std::cmp::Reverse(*e.0))).map(|(&kxy, _)| kxy);
        let kxy = LAST.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() > 64 {
                m.clear();
            }
            match voted {
                Some((kx, ky)) if modules[i] != 0 => {
                    m.insert((i, modules[i]), (kx + lx, ky + ly));
                    Some((kx, ky))
                }
                Some(v) => Some(v),
                None if art[i].is_some() && info.layer.iter().any(|&l| l == Some(i as u8)) => {
                    m.get(&(i, modules[i])).map(|&(x, y)| (x - lx, (y - ly).rem_euclid(512)))
                }
                None => None,
            }
        });
        info.k[i] = kxy.filter(|_| art[i].is_some());
        info.blocks[i] = match (art[i].take(), kxy) {
            (Some(v), Some((kx, ky))) => {
                Some(v.into_iter().map(|(x0, x1, y0, y1)| (x0 + kx, x1 + kx, (y0 + ky).rem_euclid(512), (y0 + ky).rem_euclid(512) + (y1 - y0))).collect())
            }
            _ => None,
        };
    }
    info
}

/// A module's block as drawn: its place in the module, size, image
/// (graphics offset), blitter command, palette (its colours' address).
#[derive(Clone, Copy)]
pub(super) struct Block {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) w: i32,
    pub(super) h: i32,
    pub(super) offset: u32,
    pub(super) command: u16,
    pub(super) colours: u32,
    /// Its object's depth (+C0h): a layer's objects are kept sorted by it,
    /// then by y (obj_insert_list).
    pub(super) z: u32,
}

thread_local! {
    static MODULES: std::cell::RefCell<super::FastMap<u32, std::rc::Rc<Vec<Block>>>> = Default::default();
}

/// Forgets the modules read (the level editor changed the ROM's copy).
pub(super) fn modules_forget() {
    MODULES.with(|m| m.borrow_mut().clear());
}

fn module_blocks_cached(module: u32) -> Option<std::rc::Rc<Vec<Block>>> {
    MODULES.with(|m| m.borrow().get(&module).cloned())
}

/// A module's blocks (as bg_block_obj and image_blit_regs_b make their
/// objects), read once: the module is in ROM.
pub(super) fn module_blocks(mem: &mut dyn Mem, module: u32) -> std::rc::Rc<Vec<Block>> {
    if let Some(v) = MODULES.with(|m| m.borrow().get(&module).cloned()) {
        return v;
    }
    let rw = |m: &mut dyn Mem, a: u32| m.rd(a);
    let rl = |m: &mut dyn Mem, a: u32| m.rd(a) as u32 | (m.rd(a + 16) as u32) << 16;
    let (n, blocks, sizes, colours) = (rw(mem, module + 0x20) as u32, rl(mem, module + 0x30), rl(mem, module + 0x50), rl(mem, module + 0x70));
    let mut v = Vec::with_capacity(n as usize);
    for j in 0..n.min(BG_FLAGS_LEN) {
        let b = blocks + j * 0x40;
        let (w0, w30) = (rw(mem, b) as u32, rw(mem, b + 0x30) as u32);
        let hd = sizes + (w30 & 0xfff) * 0x50;
        // Flags: 8002h, +1 unless bit 6, flips from bits 4-5; the image's
        // +40h ORed in. Colours: (bits 0-3, +30h's top 4 bits above) into
        // the module's colour table.
        let flags = 0x8002 | (w0 >> 6 & 1 ^ 1) | (w0 >> 4 & 3) << 4;
        let pal = (w0 & 0xf) + (w30 >> 12 << 4);
        v.push(Block {
            x: rw(mem, b + 0x10) as i16 as i32,
            y: rw(mem, b + 0x20) as i16 as i32,
            w: rw(mem, hd) as i16 as i32,
            h: rw(mem, hd + 0x10) as i16 as i32,
            offset: rl(mem, hd + 0x20),
            command: (flags | rw(mem, hd + 0x40) as u32) as u16,
            colours: rl(mem, colours + pal * 0x20),
            z: w0 >> 8 & 0xff,
        });
    }
    let v = std::rc::Rc::new(v);
    MODULES.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 64 {
            m.clear();
        }
        m.insert(module, v.clone());
    });
    v
}

/// The whole of each background layer near the screen, not only what the
/// game streamed in: each of its module's blocks the game did not draw
/// this frame, within `extra` columns of the wide picture, drawn as the
/// game would (from its module, at the layer's offset, with the palette
/// the game loaded for its colours; one not loaded is left out), behind
/// the layer's own blits. Tagged per block (scenery).
fn layer_fill(mem: &mut dyn Mem, info: &mut LayerInfo, out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>, margin: i32) {
    use draw::{COMMAND, HEIGHT, OFFSETHI, OFFSETLO, PALETTE, WIDTH, XSTART, YSTART};
    let (blits, tags) = out;
    let width = WIDTH as i32 + 2 * margin;
    let extra = 160.min((1024 - width) / 2 - 8);
    let (vl, vr) = (PAGE_X - margin - extra, PAGE_X + WIDTH as i32 + margin + extra);
    // Colours' address -> palette slot, as palette_get_bg finds it.
    let rl = |m: &mut dyn Mem, a: u32| m.rd(a) as u32 | (m.rd(a + 16) as u32) << 16;
    let slots: Vec<u32> = (0..0x5A).map(|i| rl(mem, 0x0105_BB30 + i * 0x40)).collect();
    info.slots = slots.clone();
    if super::env_flag!("UMK3_PANODUMP").is_some() {
        // (A count, then the colours, a word each.)
        for l in 0..8 {
            let m = info.module[l];
            if m == 0 || info.k[l].is_none() {
                continue;
            }
            for b in module_blocks(mem, m).iter() {
                if !info.colours.contains_key(&b.colours) {
                    let n = mem.rd(b.colours).min(256) as u32;
                    let v = (0..n).map(|i| mem.rd(b.colours + 0x10 + i * 0x10)).collect();
                    info.colours.insert(b.colours, v);
                }
            }
        }
    }
    let mut add: Vec<(usize, Vec<(frame::Blit, u64)>)> = vec![];
    for l in 0..8 {
        let (Some((kx, ky)), m) = (info.k[l], info.module[l]) else { continue };
        let Some(first) = info.layer.iter().position(|&x| x == Some(l as u8)) else { continue };
        let template = blits[first];
        let drawn: std::collections::HashSet<u32> =
            info.layer.iter().zip(&info.block).filter(|(x, _)| **x == Some(l as u8)).filter_map(|(_, j)| *j).collect();
        let (mx, my) = info.place[l];
        // Rows: unwrapped, from the layer's blits wholly inside the page's
        // rows (a module can be taller than the screen: Pit 3's shaft
        // below the bridge; wrapped at 512 its blocks came up on screen).
        let (top, bot) = ((template[draw::TOPCLIP] & 0x1ff) as i32, (template[draw::BOTCLIP] & 0x1ff) as i32);
        let blocks = module_blocks(mem, m);
        let mut kys: super::FastMap<i32, u32> = Default::default();
        for i in first..blits.len() {
            let (Some(j), true) = (info.block[i], info.layer[i] == Some(l as u8)) else { continue };
            let Some(b) = blocks.get(j as usize) else { continue };
            let y = (blits[i][YSTART] & 0x1ff) as i32 - if b.command & 0x20 != 0 { b.h - 1 } else { 0 };
            if y >= top && y + b.h <= bot + 1 {
                *kys.entry(y - (b.y + my)).or_default() += 1;
            }
        }
        let Some(kyt) = kys.iter().max_by_key(|e| (*e.1, *e.0)).map(|e| *e.0) else { continue };
        let mut v = vec![];
        let check = super::env_flag!("UMK3_FILLCHECK").is_some();
        for (j, b) in module_blocks(mem, m).iter().enumerate() {
            let x = b.x + mx + kx;
            if check && drawn.contains(&(j as u32)) {
                // UMK3_FILLCHECK=1: the game's own blits of a block against
                // the one made here (stderr).
                let slot = slots.iter().position(|&c| c == b.colours);
                let y = b.y + my + ky;
                let mine = [
                    b.command,
                    b.offset as u16,
                    (b.offset >> 16) as u16,
                    ((x + if b.command & 0x10 != 0 { b.w - 1 } else { 0 }) & 0x3ff) as u16,
                    ((y + if b.command & 0x20 != 0 { b.h - 1 } else { 0 }) & 0x1ff) as u16,
                    b.w as u16,
                    b.h as u16,
                    slot.map_or(0xffff, |s| s as u16 * 0x101),
                ];
                for (i, g) in blits.iter().enumerate().filter(|(i, _)| info.layer[*i] == Some(l as u8) && info.block[*i] == Some(j as u32)) {
                    let theirs = [g[COMMAND], g[OFFSETLO], g[OFFSETHI], g[XSTART] & 0x3ff, g[YSTART] & 0x1ff, g[WIDTH], g[HEIGHT], g[PALETTE]];
                    eprintln!("fillcheck l{l} j{j} {} {:04X?} {:04X?} @{i}", if mine == theirs { "ok" } else { "BAD" }, mine, theirs);
                }
            }
            if drawn.contains(&(j as u32)) || x + b.w <= vl || x >= vr || b.w <= 0 || b.h <= 0 {
                continue;
            }
            let Some(slot) = slots.iter().position(|&c| c == b.colours) else { continue };
            let y = b.y + my + kyt;
            if y + b.h <= top || y > bot {
                continue;
            }
            let mut n = template;
            n[COMMAND] = b.command;
            n[OFFSETLO] = b.offset as u16;
            n[OFFSETHI] = (b.offset >> 16) as u16;
            n[WIDTH] = b.w as u16;
            n[HEIGHT] = b.h as u16;
            n[PALETTE] = (slot as u16) * 0x101;
            // (Flipped images start from the far edge.)
            n[XSTART] = ((x + if b.command & 0x10 != 0 { b.w - 1 } else { 0 }) & 0x3ff) as u16;
            n[YSTART] = ((y + if b.command & 0x20 != 0 { b.h - 1 } else { 0 }) & 0x1ff) as u16;
            let tag = (0xE0_0000 | (l as u64) << 17 | (j as u64) << 1) << 32 | frame::TAG_SCENERY;
            v.push(((b.z, y), n, tag));
        }
        // Each before the first of the layer's own blits it sorts before or
        // equal to, as obj_insert_list puts a new object (else after the
        // last of them).
        let own: Vec<(usize, (u32, i32))> = (first..blits.len())
            .filter(|&i| info.layer[i] == Some(l as u8))
            .filter_map(|i| info.block[i].and_then(|j| blocks.get(j as usize)).map(|b| (i, (b.z, b.y + my + kyt))))
            .collect();
        let last = (first..blits.len()).filter(|&i| info.layer[i] == Some(l as u8)).last().unwrap_or(first);
        v.sort_by_key(|e| e.0);
        for (key, n, tag) in v {
            let at = own.iter().find(|(_, k)| key <= *k).map_or(last + 1, |e| e.0);
            add.push((at, vec![(n, tag)]));
        }
    }
    if add.is_empty() {
        return;
    }
    // (Stable: blocks going before one blit stay in their order.)
    add.sort_by_key(|a| a.0);
    let n = blits.len() + add.iter().map(|a| a.1.len()).sum::<usize>();
    let (mut nb, mut nt, mut nm, mut nl, mut nj) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
    let mut next = add.into_iter().peekable();
    for i in 0..=blits.len() {
        while let Some((_, v)) = next.next_if(|a| a.0 == i) {
            // (Of the layer of the blit it goes before, or after.)
            let k = if i < blits.len() && info.layer[i].is_some() { i } else { i - 1 };
            let l = info.layer[k];
            let mo = motion.get(k).copied().flatten();
            for (b, t) in v {
                nb.push(b);
                nt.push(t);
                nm.push(mo);
                nl.push(l);
                nj.push(None);
            }
        }
        if i == blits.len() {
            break;
        }
        nb.push(blits[i]);
        nt.push(tags[i]);
        nm.push(motion.get(i).copied().flatten());
        nl.push(info.layer[i]);
        nj.push(info.block[i]);
    }
    *blits = nb;
    *tags = nt;
    *motion = nm;
    info.layer = nl;
    info.block = nj;
}

/// UMK3_PANODUMP=DIR: each background layer's whole module as one picture
/// (DIR/FRAME.lN.ppm), and all of them as this frame lines them up, the
/// whole level at once (DIR/FRAME.all.ppm). Once per set of modules.
fn pano_dump(dir: &std::path::Path, frame: u64, info: &LayerInfo, out: &(Vec<frame::Blit>, Vec<u64>), gfx: &[u8], palette: &[u16]) {
    thread_local! {
        static DONE: std::cell::Cell<[u32; 8]> = const { std::cell::Cell::new([0; 8]) };
    }
    // (UMK3_PANOFRAME=N: at that frame, else on a new set's first sight.)
    let at: Option<u64> = std::env::var("UMK3_PANOFRAME").ok().and_then(|v| v.parse().ok());
    if info.module.iter().all(|&m| m == 0) || info.k.iter().all(Option::is_none) || at.map_or(DONE.with(|d| d.get()) == info.module, |a| a != frame) {
        return;
    }
    DONE.with(|d| d.set(info.module));
    let mut scratch = super::list::Scratch::default();
    // The layers in the order the frame draws them, each block's pixels at
    // its blit column and row in the page (rows from the page's top).
    let mut order: Vec<usize> = vec![];
    for l in info.layer.iter().flatten() {
        if !order.contains(&(*l as usize)) {
            order.push(*l as usize);
        }
    }
    let page_top = out.0.iter().zip(&info.layer).find(|(_, l)| l.is_some()).map_or(0, |(b, _)| (b[draw::TOPCLIP] & 0x100) as i32);
    let mut layers: Vec<(usize, Vec<(i32, i32, super::list::Sprite, Option<u32>)>)> = vec![];
    for &l in &order {
        let (Some((kx, ky)), m) = (info.k[l], info.module[l]) else { continue };
        let Some(blocks) = module_blocks_cached(m) else { continue };
        let (mx, my) = info.place[l];
        let mut v = vec![];
        for b in blocks.iter() {
            // (Its palette's slot if the game loaded it: its colours as they
            // are now; else 0 and the colours from ROM.)
            let slot = info.slots.iter().position(|&c| c == b.colours).unwrap_or(0);
            let mut n = [0u16; 18];
            n[draw::COMMAND] = b.command;
            n[draw::OFFSETLO] = b.offset as u16;
            n[draw::OFFSETHI] = (b.offset >> 16) as u16;
            n[draw::WIDTH] = b.w as u16;
            n[draw::HEIGHT] = b.h as u16;
            n[draw::PALETTE] = slot as u16 * 0x101;
            n[draw::SCALE_X] = 0x100;
            n[draw::SCALE_Y] = 0x100;
            n[draw::CONFIG] = 0x30;
            if let Some(sp) = super::list::decode(&n, gfx, &mut scratch) {
                // (decode's offsets are from where the blit starts: a
                // flipped one at its far edge.)
                let x = b.x + mx + kx + if b.command & 0x10 != 0 { b.w - 1 } else { 0 };
                let y = b.y + my + ky - page_top + if b.command & 0x20 != 0 { b.h - 1 } else { 0 };
                v.push((x + sp.dx, y + sp.dy, sp, (slot == 0).then_some(b.colours)));
            }
        }
        layers.push((l, v));
    }
    let _ = std::fs::create_dir_all(dir);
    let write = |name: String, pics: &[&(usize, Vec<(i32, i32, super::list::Sprite, Option<u32>)>)]| {
        let all = pics.iter().flat_map(|p| p.1.iter());
        let (x0, x1) = all.clone().fold((i32::MAX, i32::MIN), |(a, b), (x, _, s, _)| (a.min(*x), b.max(x + s.w as i32)));
        let (y0, y1) = all.clone().fold((i32::MAX, i32::MIN), |(a, b), (_, y, s, _)| (a.min(*y), b.max(y + s.h as i32)));
        let (w, h) = ((x1 - x0).max(1) as usize, (y1 - y0).max(1) as usize);
        let mut img = vec![0u8; w * h * 3];
        for p in pics {
            for (x, y, s, rom) in &p.1 {
                let rom = rom.and_then(|a| info.colours.get(&a));
                for j in 0..s.h as i32 {
                    let yy = y + j - y0;
                    if !(0..h as i32).contains(&yy) {
                        continue;
                    }
                    for i in 0..s.w as i32 {
                        let v = s.px[(j * s.w as i32 + i) as usize];
                        if v == super::list::NONE {
                            continue;
                        }
                        let c = match rom {
                            Some(r) => r.get((v & 0xff) as usize).copied().unwrap_or(0),
                            None => palette[(v & 0x7fff) as usize],
                        };
                        let o = (yy as usize * w + (x + i - x0) as usize) * 3;
                        img[o..o + 3].copy_from_slice(&[((c >> 10 & 31) << 3) as u8, ((c >> 5 & 31) << 3) as u8, ((c & 31) << 3) as u8]);
                    }
                }
            }
        }
        let mut f = format!("P6\n{w} {h}\n255\n").into_bytes();
        f.extend_from_slice(&img);
        let _ = std::fs::write(dir.join(&name), f);
        eprintln!("panodump {name}: {w}x{h}, columns {x0}..{x1}, rows {y0}..{y1}");
    };
    for p in &layers {
        write(format!("{frame:06}.l{}.{:08X}.ppm", p.0, info.module[p.0]), &[p]);
    }
    write(format!("{frame:06}.all.ppm"), &layers.iter().collect::<Vec<_>>());
}

/// A blit column as a signed number (the 1024 columns wrap).
/// A clip column of the wide pass's own as a blitter clip register: the
/// margins' columns too (-100h..300h, wrapped at 400h; [`Wide::widen`]
/// reads them back). Not representable: a left clip at 0 and a right clip
/// at -1 or 1FFh (those values mean "open"); `None` outside the range.
fn clip_col(c: i32, left: bool) -> Option<u16> {
    let v = (c & 0x3ff) as u16;
    ((-0x100..0x300).contains(&c) && if left { v != 0 } else { v != 0x1ff && v != 0x3ff }).then_some(v)
}

/// A clip register's column as [`clip_col`] wrote it.
fn clip_dec(v: u16) -> i32 {
    let v = (v & 0x3ff) as i32;
    if v >= 0x300 { v - 0x400 } else { v }
}

fn col(x: u16) -> i32 {
    let x = (x & 0x3ff) as i32;
    if x >= 0x200 { x - 0x400 } else { x }
}

impl Wide {
    /// The columns blit `b` draws (from x to x + w), as measured once.
    fn extent(&mut self, b: &frame::Blit, gfx: &[u8]) -> Option<(i32, i32)> {
        let key = super::list::key(b);
        if self.extents.len() > 8192 {
            self.extents.clear();
        }
        let e = *self.extents.entry(key).or_insert_with(|| super::list::decode(b, gfx, &mut self.scratch).map(|s| (s.dx, s.w as i32)));
        // Columns wrap at 1024: of x and x - 1024 (or + 1024), the one
        // that puts it on the wide screen (a flipped blit's x is its far
        // edge, past 511 at the right margin's edge).
        let (vl, vr) = (PAGE_X - self.margin as i32, PAGE_X + WIDTH as i32 + self.margin as i32);
        e.map(|(dx, w)| {
            let x0 = col(b[draw::XSTART]) + dx;
            // (Nearest the view: a blit streamed in just past the left
            // edge is there, not 1024 columns right.)
            let dist = |a: i32| if a + w <= vl { vl - (a + w) } else if a >= vr { a - vr } else { 0 };
            let x0 = [x0, x0 - 1024, x0 + 1024].into_iter().min_by_key(|&a| dist(a)).unwrap();
            (x0, x0 + w)
        })
    }
}

/// Floors (their pictures' graphics addresses, FLOOR_SRC) whose ends are
/// shadow, mended by [`floor_ends`]: Kahn's Tower's, under its end ledges;
/// Jade's Desert's, a dark wedge at its right end.
const FLOOR_ENDS: &[u32] = &[0x0531_95C0, 0x070D_1C40];
/// The floor's picture (floor_rows' FLOOR_SRC).
const FLOOR_SRC: u32 = 0x0105_F420;

/// The floor's ends: its picture (rows three screens wide) goes dark past
/// where the 4:3 screen ever looks (under the stage's end ledges), and the
/// rows widened into the margins read on into that. Per row and side,
/// where the art past the 4:3 edge falls below FLOOR_DARK of its
/// brightness just inside the edge (a line fitted down the rows), the row
/// stops and is drawn on from there mirrored about that column. Only the
/// floors in [`FLOOR_ENDS`] (`src`: the floor's picture): elsewhere dark
/// floor past the 4:3 picture is the stage's own ground (Kahn's Kave).
fn floor_ends(w: &Wide, src: u32, gfx: &[u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    if !FLOOR_ENDS.contains(&src) && super::env_flag!("UMK3_FLOORENDS").is_none() {
        return;
    }
    use draw::{COMMAND, HEIGHT, LEFTCLIP, OFFSETHI, OFFSETLO, PALETTE, RIGHTCLIP, WIDTH as W, XSTART};
    const FLOOR_DARK: f32 = 0.5;
    const REF: i32 = 48;
    const RUN: i32 = 24;
    let m = w.margin as i32;
    if m == 0 {
        return;
    }
    let (edge_l, edge_r) = (PAGE_X, PAGE_X + WIDTH as i32);
    let (blits, tags) = out;
    // Per row: its index, the row as widened, and the dark's first column
    // each side.
    let mut rows: Vec<(usize, frame::Blit, [Option<i32>; 2])> = Vec::new();
    for i in 0..blits.len() {
        let (b, t) = (blits[i], tags[i]);
        if t >> 48 != frame::TAG_FLOOR >> 48 || b[HEIGHT] != 1 || b[W] != WIDTH as u16 || b[COMMAND] & 0x10 != 0 {
            continue;
        }
        let bpp = match (b[COMMAND] >> 12) & 7 {
            0 => 8,
            n => n as u32,
        };
        let mut off = b[OFFSETLO] as u32 | (b[OFFSETHI] as u32) << 16;
        if off >= 0xf800_0000 {
            off -= 0xf800_0000;
        }
        let x0 = col(b[XSTART]);
        let bank = (b[PALETTE] & 0x7f00) as usize;
        let lum = |c: i32| -> f32 {
            let p = super::draw::extract(gfx, off.wrapping_add(((c - x0) * bpp as i32) as u32), (1 << bpp) - 1) as usize;
            if p == 0 {
                return 0.0;
            }
            let k = palette[bank | p];
            ((k >> 10 & 31) + (k >> 5 & 31) + (k & 31)) as f32
        };
        // Brightness from the left margin's outer edge to the right's
        // (prefix sums). Dark for RUN columns: a dark stone, rail or seam
        // in the art is narrower.
        let (lo, hi) = (edge_l - m, edge_r + m);
        let mut sum = vec![0f32; (hi - lo + 1) as usize];
        for c in lo..hi {
            sum[(c - lo + 1) as usize] = sum[(c - lo) as usize] + lum(c);
        }
        let mean = |a: i32, b: i32| (sum[(b - lo) as usize] - sum[(a - lo) as usize]) / (b - a).max(1) as f32;
        let (ref_l, ref_r) = (mean(edge_l, edge_l + REF), mean(edge_r - REF, edge_r));
        let d = [
            (ref_l >= 6.0).then(|| (lo + RUN..=edge_l).rev().find(|&c| mean(c - RUN, c) < FLOOR_DARK * ref_l)).flatten(),
            (ref_r >= 6.0).then(|| (edge_r..hi - RUN).find(|&c| mean(c, c + RUN) < FLOOR_DARK * ref_r)).flatten(),
        ];
        let mut wide = b;
        let o = (b[OFFSETLO] as u32 | (b[OFFSETHI] as u32) << 16).wrapping_sub(bpp * m as u32);
        (wide[OFFSETLO], wide[OFFSETHI]) = (o as u16, (o >> 16) as u16);
        wide[W] = (WIDTH as i32 + 2 * m) as u16;
        wide[XSTART] = ((x0 - m) & 0x3ff) as u16;
        rows.push((i, wide, d));
    }
    // The dark's edge is a straight line down the rows (the floor's
    // slant): each side's columns fitted with one (least squares, then again
    // without those off it by more than OFF), so the texture's own dark
    // stones do not make every row's mirror jump.
    const OFF: f32 = 12.0;
    let mut fit: [Option<(f32, f32)>; 2] = [None; 2];
    for side in 0..2 {
        let mut pts: Vec<(f32, f32)> = rows.iter().filter_map(|r| r.2[side].map(|d| ((blits[r.0][draw::YSTART] & 0x1ff) as f32, d as f32))).collect();
        // (In a third of the floor's rows at least.)
        if pts.len() * 3 < rows.len() {
            continue;
        }
        for _ in 0..2 {
            if pts.len() < 4 {
                break;
            }
            let n = pts.len() as f32;
            let (sx, sy) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
            let (mx, my) = (sx / n, sy / n);
            let (sxx, sxy) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + (p.0 - mx) * (p.0 - mx), a.1 + (p.0 - mx) * (p.1 - my)));
            let k = if sxx > 0.0 { sxy / sxx } else { 0.0 };
            let f = (my - k * mx, k);
            fit[side] = Some(f);
            pts.retain(|p| (f.0 + f.1 * p.0 - p.1).abs() <= OFF);
        }
    }
    if super::env_flag!("UMK3_FLOORDBG").is_some() {
        let n = |k: usize| rows.iter().filter(|r| r.2[k].is_some()).count();
        eprintln!("floor: {src:08X} rows {} dark {} {} fit {fit:?}", rows.len(), n(0), n(1));
    }
    let mut add: Vec<(usize, frame::Blit, u64, Option<(i16, i16)>)> = Vec::new();
    for &(i, wide, _) in &rows {
        let (t, x0) = (tags[i], col(blits[i][XSTART]));
        let y = (blits[i][draw::YSTART] & 0x1ff) as f32;
        let mo = motion.get(i).copied().flatten();
        for (side, left) in [(0, true), (1, false)] {
            // (Every row of the side: the top rows, dim all along, find
            // no dark of their own.)
            let Some((a, k)) = fit[side] else { continue };
            let d = (a + k * y).round() as i32;
            let d = if left { d.clamp(edge_l - m, edge_l) } else { d.clamp(edge_r, edge_r + m) };
            let (Some(main), Some(copy)) = (if left { clip_col(d, true) } else { clip_col(d - 1, false) }, if left { clip_col(d - 1, false) } else { clip_col(d, true) }) else {
                continue;
            };
            if left {
                blits[i][LEFTCLIP] = main;
            } else {
                blits[i][RIGHTCLIP] = main;
            }
            let mut c = wide;
            c[XSTART] = ((2 * d - 1 - (x0 - m)) & 0x3ff) as u16;
            c[COMMAND] ^= 0x10;
            (c[LEFTCLIP], c[RIGHTCLIP]) = if left { (0, copy) } else { (copy, 0x3ff) };
            add.push((i, c, t ^ if left { 0xA000_0000 } else { 0x6000_0000 }, mo.map(|(dx, dy)| (-dx, dy))));
        }
    }
    if add.is_empty() {
        return;
    }
    // Each copy right after its row.
    let n = blits.len();
    let (mut nb, mut nt, mut nm) = (Vec::with_capacity(n + add.len()), Vec::with_capacity(n + add.len()), Vec::with_capacity(n + add.len()));
    let mut k = 0;
    for i in 0..n {
        nb.push(blits[i]);
        nt.push(tags[i]);
        nm.push(motion.get(i).copied().flatten());
        while k < add.len() && add[k].0 == i {
            nb.push(add[k].1);
            nt.push(add[k].2);
            nm.push(add[k].3);
            k += 1;
        }
    }
    (*blits, *tags, *motion) = (nb, nt, nm);
}

/// The Subway's rails: two strips as wide as the 4:3 screen and fixed to
/// it, the same all along: laid again end to end over the margins.
fn subway_rails(w: &Wide, out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    const RAILS: [u32; 2] = [0x05BC_EC35, 0x05BD_2742];
    if w.margin == 0 {
        return;
    }
    let (blits, tags) = out;
    motion.resize(blits.len(), None);
    let mut i = 0;
    while i < blits.len() {
        let b = blits[i];
        let off = b[draw::OFFSETLO] as u32 | (b[draw::OFFSETHI] as u32) << 16;
        if RAILS.contains(&off) && b[draw::WIDTH] == 402 {
            for (k, dx) in [-402, 402].into_iter().enumerate() {
                let mut c = b;
                c[draw::XSTART] = ((col(b[draw::XSTART]) + dx) & 0x3ff) as u16;
                i += 1;
                blits.insert(i, c);
                tags.insert(i, tags[i - 1 - k] ^ if k == 0 { 0x8000_0000 } else { 0x4000_0000 });
                motion.insert(i, motion[i - 1 - k]);
            }
        }
        i += 1;
    }
}

/// Pictures made for the 4:3 screen's corners (the VS screen's dragon
/// spotlights): a blit, not of a background layer, whose drawn columns
/// start or end at (or within 6 of) the 4:3 picture's left or right edge
/// and whose rows start at its top is moved out to the wide picture's corner, so
/// the edge it was drawn to meet is the screen's edge again.
fn pin_corners(w: &mut Wide, layer: &[Option<u8>], gfx: &[u8], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &[Option<(i16, i16)>]) {
    use draw::{HEIGHT as H, XSTART, YSTART};
    let m = w.margin as i32;
    let (blits, tags) = out;
    // Every blit's columns and rows, measured before any is moved: a picture
    // with another laid edge to edge against its inner side is a tile of a
    // bigger one (the mode select's marble), not a corner piece.
    let ext: Vec<Option<(i32, i32, i32, i32)>> = blits
        .iter()
        .map(|b| w.extent(b, gfx).map(|(x0, x1)| (x0, x1, (b[YSTART] & 0x1ff) as i32, (b[YSTART] & 0x1ff) as i32 + (b[H] & 0x3ff) as i32)))
        .collect();
    let tiled = |i: usize, inner: i32, left: bool| {
        let (_, _, y0, y1) = ext[i].unwrap();
        ext.iter().enumerate().any(|(j, e)| {
            // (Side by side for 16 rows at least: a fighter's portrait
            // piece just touching a VS screen corner light in its last row
            // had left the light in the 4:3 corner for that frame.)
            j != i && e.is_some_and(|(a0, a1, b0, b1)| (if left { (a0 - inner).abs() <= 1 } else { (a1 - inner).abs() <= 1 }) && y1.min(b1) - y0.max(b0) >= 16)
        })
    };
    for (i, b) in blits.iter_mut().enumerate() {
        let t = tags[i];
        // (Not background layers, floor rows, shadows (D0h below the
        // count byte), or anything moving.)
        let moving = motion.get(i).copied().flatten().is_some_and(|m| m != (0, 0));
        if layer.get(i).copied().flatten().is_some() || t == 0 || t >> 48 == frame::TAG_FLOOR >> 48 || (t >> 48) & 0xff == 0xD0 || moving {
            continue;
        }
        // Rows within the page (pages are 256 rows apart).
        // (The top only: fighters at the screen's edge reach its bottom.)
        let (y0, h) = ((b[YSTART] & 0xff) as i32, (b[H] & 0x3ff) as i32);
        if y0 > 1 || h < 16 {
            continue;
        }
        let Some((x0, x1)) = w.extent(b, gfx) else { continue };
        // (Some are placed a few columns short of the edge: snapped to it.)
        let dx = if (x0 - PAGE_X).abs() <= 6 && !tiled(i, x1, true) {
            PAGE_X - m - x0
        } else if (x1 - (PAGE_X + WIDTH as i32)).abs() <= 6 && !tiled(i, x0, false) {
            PAGE_X + WIDTH as i32 + m - x1
        } else {
            continue;
        };
        if super::env_flag!("UMK3_MIRRORDBG").is_some() {
            eprintln!("pin: {t:016X} columns {x0}..{x1} rows {y0}+{h} by {dx}");
        }
        b[XSTART] = ((col(b[XSTART]) + dx) & 0x3ff) as u16;
    }
}

/// A layer end's mirror axis, whether it moves with the layer, and how far
/// the copy may reach in (None: to the axis).
type Axis = (Option<i32>, bool, Option<i32>);

fn mirror_apply(
    w: &mut Wide, info: &LayerInfo, rom: &[u16], gfx: &mut [u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>,
) {
    use draw::{COMMAND, LEFTCLIP, RIGHTCLIP, XSTART};
    let layer = &info.layer[..];
    if layer.iter().all(Option::is_none) {
        return;
    }
    let margin = w.margin as i32;
    let (view_l, view_r) = (PAGE_X - margin, PAGE_X + WIDTH as i32 + margin);
    let (blits, tags) = out;
    let span: Vec<Option<(i32, i32)>> = blits.iter().zip(layer).map(|(b, l)| l.and_then(|_| w.extent(b, gfx))).collect();
    // Where each layer's art ends: its module's first and last columns
    // (all its blocks, streamed in or not), so the end, and the mirror
    // about it, move with the layer and nothing else. (Measured from the
    // blits drawn, the end jumped as blocks streamed in and out.) A layer
    // that draws past its module's end (wraps round) is not mirrored there;
    // one whose module is unknown keeps the drawn ends.
    let mut drawn: [Option<(i32, i32)>; 8] = [None; 8];
    for (l, s) in layer.iter().zip(&span) {
        if let (Some(l), Some((x0, x1))) = (l, s) {
            let e = &mut drawn[*l as usize];
            *e = Some(e.map_or((*x0, *x1), |(a, b)| (a.min(*x0), b.max(*x1))));
        }
    }
    let mut ends: [Option<(i32, i32)>; 8] = [None; 8];
    for l in 0..8 {
        let Some((d0, d1)) = drawn[l] else { continue };
        ends[l] = match info.blocks[l].as_ref().filter(|v| !v.is_empty()) {
            Some(v) => {
                let (a, b) = (v.iter().map(|b| b.0).min().unwrap(), v.iter().map(|b| b.1).max().unwrap());
                Some((if d0 < a - MIRROR_SLACK { i32::MIN } else { a }, if d1 > b + MIRROR_SLACK { i32::MAX } else { b }))
            }
            None => Some((d0, d1)),
        };
    }
    // A sparse layer (the lair's spaced pillars): its blocks' columns, all
    // rows together, leave gaps. Its last stretch (a pillar) is not cut:
    // the axis goes half the gap before it past the end, so the mirrored
    // pillar stands as far off as the next one would. (Gaps wider than
    // NEXT are another stretch far off, as the desert's far dunes: no.)
    const NEXT: i32 = 256;
    let gaps: Vec<(Option<i32>, Option<i32>)> = info
        .blocks
        .iter()
        .map(|v| {
            let Some(v) = v.as_ref().filter(|v| !v.is_empty()) else { return (None, None) };
            let mut iv: Vec<(i32, i32)> = v.iter().map(|b| (b.0, b.1)).collect();
            iv.sort_unstable();
            let mut runs: Vec<(i32, i32)> = vec![];
            for (x0, x1) in iv {
                match runs.last_mut() {
                    Some(r) if x0 <= r.1 + 1 => r.1 = r.1.max(x1),
                    _ => runs.push((x0, x1)),
                }
            }
            let n = runs.len();
            if n < 2 {
                return (None, None);
            }
            let ok = |g: i32| Some(g).filter(|&g| (8..=NEXT).contains(&g));
            (ok(runs[1].0 - runs[0].1), ok(runs[n - 1].0 - runs[n - 2].1))
        })
        .collect();
    if super::env_flag!("UMK3_MIRRORDBG").is_some() {
        eprintln!("mirror0: drawn {drawn:?} ends {ends:?} gaps {gaps:?}");
    }
    // The 4:3 picture's edges: never drawn over but for the few columns
    // of a gap at an end just inside (INSET). Further in, the copy stays
    // mirrored about the art's end (moving with the layer) while the gap
    // the original shows opens from the end on into the margin. (Each
    // step goes over to the next without a jump: dropping the copy at
    // once, or cutting art already on screen, had popped; mirroring about
    // the 4:3 edge, as before, slid the copy against the layer's motion.)
    let (edge_l, edge_r) = (PAGE_X, PAGE_X + WIDTH as i32);
    // Ends up to AHEAD columns off screen are followed too, so the axis
    // (cut in from the end) is known before it scrolls into view.
    const AHEAD: i32 = 64;
    // How far inside the 4:3 picture the art may end and still be mirrored
    // about its end (filling the gap there, as the desert clouds' few empty
    // columns); as far again, the axis moves over to the edge.
    const INSET: i32 = 20;
    // Each layer's first and last blits, and the rows of its page.
    let firsts: Vec<Option<usize>> = (0..8).map(|l| layer.iter().position(|&x| x == Some(l as u8))).collect();
    let lasts: Vec<Option<usize>> = (0..8).map(|l| layer.iter().rposition(|&x| x == Some(l as u8))).collect();
    // Ends grown by the texture library ([`Wide::layer_ext`]), each side:
    // drawn in place of the mirror. One made a frame at most.
    let mut exts: Vec<[Option<(LayerExt, i32, i32)>; 2]> = vec![[None, None]; 8];
    let mut made = false;
    // Only the layers' ends in [`EXT_ENDS`]: quilting grows stone, water
    // and sky well, but scenery (statues, windows, skylines) came out as
    // jumbled patches, there the mirror stays. (UMK3_EXT=1: every end,
    // UMK3_NOEXT: none.)
    let ext_all = super::env_flag!("UMK3_EXT").is_some();
    let ext_none = super::env_flag!("UMK3_NOEXT").is_some();
    let use_ext = |module: u32, left: bool| {
        !ext_none && (ext_all || EXT_ENDS.iter().any(|&(m, l)| m == module && (l == if left { 'L' } else { 'R' } || l == 'B')))
    };
    // A fight stage's layers are stills: each one's art carried on past its
    // ends at columns of its own, fixed ([`super::edges`]), so the whole of
    // it only scrolls.
    let still: Vec<Option<[Option<i32>; 2]>> = (0..8)
        .map(|l| {
            let cut = w.cut;
            let v = w.edges.get(info.module[l], rom, gfx, cut)?;
            let (kx, _) = info.k[l]?;
            if super::env_flag!("UMK3_EDGEDBG").is_some() {
                eprintln!("scroll {:08X} {}", info.module[l], PAGE_X - kx - info.place[l].0);
            }
            Some(v.map(|x| x.map(|x| x + info.place[l].0 + kx)))
        })
        .collect();
    let axes: Vec<(Axis, Axis)> = ends
        .iter()
        .enumerate()
        .map(|(li, e)| {
            let Some((a, b)) = *e else { return ((None, false, None), (None, false, None)) };
            let module = info.module[li];
            let (d0, d1) = drawn[li].unwrap();
            let mut side = |e: i32, left: bool| -> Axis {
                let out = if left { e <= view_l - AHEAD } else { e >= view_r + AHEAD };
                if still[li].is_none() && (out || e == i32::MIN || e == i32::MAX) {
                    return (None, false, None);
                }
                if no_mirror(module, left).is_some() {
                    return (None, false, None);
                }
                let g = if left { gaps[li].0 } else { gaps[li].1 };
                if let (true, None, true, Some(f), Some((_, ky))) = (use_ext(module, left), g, module != 0, firsts[li], info.k[li]) {
                    let page_top = (blits[f][draw::TOPCLIP] & 0x1ff) as i32;
                    let kyp = (ky - page_top + 256).rem_euclid(512) - 256;
                    let whole = if left { e > view_l || d0 <= e + PICK_TRIM } else { e < view_r || d1 >= e - PICK_TRIM };
                    if let Some(x) = w.layer_ext(li as u8, module, left, e, blits, layer, &span, gfx, palette, whole && !made, page_top, kyp) {
                        made |= !w.ext_seen.contains(&(module, left));
                        w.ext_seen.insert((module, left));
                        exts[li][left as usize] = Some((x, e, kyp));
                        return (None, false, None);
                    }
                }
                if let Some(x) = still[li] {
                    let x = x[!left as usize].filter(|&x| if left { x > view_l } else { x < view_r });
                    return (x, true, None);
                }
                // (Past this the copy is clipped away wholly: see below.)
                let inside = if left { e >= edge_l + 2 * INSET + margin } else { e <= edge_r - 2 * INSET - margin };
                if inside {
                    return (None, false, None);
                }
                // Columns as distances outward from the 4:3 edge (negative:
                // inside it), so one rule serves both sides.
                let edge = if left { edge_l } else { edge_r };
                let o = |x: i32| if left { edge - x } else { x - edge };
                let back = |d: i32| if left { edge - d } else { edge + d };
                // The copy's inner limit (a distance as `o`), None: the axis.
                let mut lim = None;
                let ax = if let Some(g) = g {
                    // A sparse layer's axis past its end, never inside.
                    let x = o(e) + g / 2;
                    (x.max(0), x > 0)
                } else {
                    // (Picked off screen only once the layer is drawn out
                    // to the end, the art at it there to look at: or as
                    // near as the empty columns trimmed off an end.)
                    let near = PICK_TRIM;
                    let whole = if left { e > view_l || d0 <= e + near } else { e < view_r || d1 >= e - near };
                    // The axis cut in from the end, and the art's last
                    // column (empty ones at the end trimmed).
                    let (x, t) = match w.pick_axis(li as u8, module, left, e, blits, layer, &span, gfx, palette, whole) {
                        Some((x, t)) => (o(x), o(t)),
                        None if o(e) < 0 => (0, o(e)),
                        None => return (None, false, None),
                    };
                    if t >= 0 {
                        // The cut eases off as the end scrolls in: the axis
                        // goes from the cut (t - c) at t = EASE * c to the
                        // end itself at the 4:3 edge, never inside, always
                        // moving the layer's way (its copy at half the
                        // layer's pace while easing). (Held at the 4:3 edge
                        // as it was, the copy slid against the layer: Kahn's
                        // Kave's cave wall.)
                        const EASE: i32 = 4;
                        let c = t - x;
                        let a = if c <= 0 || t >= EASE * c || super::env_flag!("UMK3_NOEASE").is_some() { x } else { t - (c * t + EASE * c / 2) / (EASE * c) };
                        (a.max(0), a > 0)
                    } else {
                        // Art ending inside the 4:3 picture: mirrored about
                        // its end, so the copy moves as the layer does (about
                        // the 4:3 edge it had slid the other way). Up to
                        // INSET columns in, the copy fills the gap to the
                        // end; further in, the gap the original shows opens
                        // from the end at the layer's pace, on into the
                        // margin, the copy going with it.
                        let d = -t;
                        let l = if d <= INSET { t } else { d - 2 * INSET };
                        if l >= margin {
                            return (None, false, None);
                        }
                        lim = Some(back(l));
                        (t, true)
                    }
                };
                let x = back(ax.0);
                // On screen only; off the columns a clip cannot end at
                // (see [`clip_col`]).
                let on = if left { x > view_l } else { x < view_r };
                (on.then_some(if x == 0 || x == 0x200 { x + 1 } else { x }), ax.1, lim)
            };
            // (A still's ends are its blocks', however the frame drew it.)
            let (a, b) = match (still[li], info.blocks[li].as_ref()) {
                (Some(_), Some(v)) => (v.iter().map(|b| b.0).min().unwrap_or(a), v.iter().map(|b| b.1).max().unwrap_or(b)),
                _ => (a, b),
            };
            (side(a, true), side(b, false))
        })
        .collect();
    if super::env_flag!("UMK3_MIRRORDBG").is_some() {
        let ends: Vec<_> = ends.iter().map(|e| e.map(|(a, b)| (a.max(-9999), b.min(9999)))).collect();
        let axes: Vec<_> = axes.iter().map(|&((a, _, la), (b, _, lb))| (a, b, la, lb)).collect();
        eprintln!("mirror: ends {ends:?} axes {axes:?}");
    }
    let mut nb = Vec::with_capacity(blits.len());
    let mut nt = Vec::with_capacity(blits.len());
    let mut nm = Vec::with_capacity(blits.len());
    // First, behind everything: the background layers mirrored about the
    // 4:3 edges into the margins, as the screen itself would be. Seen only
    // where nothing else draws: holes in a layer's art the original never
    // shows (Pit 3's back wall, open in its upper rows just past the 4:3
    // picture) had shown the backdrop as bars.
    if super::env_flag!("UMK3_NOUNDERLAY").is_none() {
        let (mut hb, mut ht, mut hm) = (Vec::new(), Vec::new(), Vec::new());
        for (i, (b, &t)) in blits.iter().zip(tags.iter()).enumerate() {
            let (Some(l), Some((x0, x1))) = (layer[i], span[i]) else { continue };
            let mo = motion.get(i).copied().flatten();
            for left in [true, false] {
                // (Not the fights' stills: about the screen's edge it slides
                // against them.)
                if still[l as usize].is_some() {
                    continue;
                }
                // (Not sparse layers: the dark between the lair's pillars is
                // its backdrop, and a pillar mirrored there a butterfly.)
                let g = if left { gaps[l as usize].0 } else { gaps[l as usize].1 };
                if g.is_some() {
                    continue;
                }
                // (Not an end piece left unmirrored: in front of the layer
                // carried on, it stood back to back with its twin.)
                // (By its block's place in the module: the layer's drawn
                // ends can be taken for wrapped round.)
                let piece = |n: i32| {
                    let (Some(v), Some(j)) = (info.blocks[l as usize].as_ref(), info.block.get(i).copied().flatten()) else { return false };
                    let Some(&(b0, b1, _, _)) = v.get(j as usize) else { return false };
                    if left { b0 < v.iter().map(|b| b.0).min().unwrap() + n } else { b1 > v.iter().map(|b| b.1).max().unwrap() - n }
                };
                let cut = no_mirror(info.module[l as usize], left);
                if cut.is_some_and(piece) {
                    continue;
                }
                // The piece's columns, a hole in the copy: the rest copied
                // again behind, moved as far towards the edge, fills it.
                let hole = cut.and_then(|n| {
                    let v = info.blocks[l as usize].as_ref()?;
                    let (lo, hi) = (v.iter().map(|b| b.0).min()?, v.iter().map(|b| b.1).max()?);
                    Some(if left { v.iter().filter(|b| b.0 < lo + n).map(|b| b.1).max()? - lo } else { hi - v.iter().filter(|b| b.1 > hi - n).map(|b| b.0).min()? })
                });
                let e = if left { edge_l } else { edge_r };
                for shift in [0].into_iter().chain(hole) {
                    let near = if left { x0 < edge_l + margin + shift && x1 > edge_l } else { x1 > edge_r - margin - shift && x0 < edge_r };
                    if !near {
                        continue;
                    }
                    let mut m = *b;
                    m[XSTART] = ((2 * e - 1 - col(b[XSTART]) + if left { shift } else { -shift }) & 0x3ff) as u16;
                    m[COMMAND] ^= 0x10;
                    let clip = if left { clip_col(e - 1, false) } else { clip_col(e, true) };
                    let Some(v) = clip else { continue };
                    (m[LEFTCLIP], m[RIGHTCLIP]) = if left { (0, v) } else { (v, 0x3ff) };
                    // (Its own tags: mirror copies' bits and bit 29.)
                    let (q, r, s) = if shift == 0 { (&mut nb, &mut nt, &mut nm) } else { (&mut hb, &mut ht, &mut hm) };
                    q.push(m);
                    r.push(t ^ if left { 0xA000_0000 } else { 0x6000_0000 });
                    s.push(mo.map(|(dx, dy)| (-dx, dy)));
                }
            }
        }
        // (The second copies behind the first.)
        nb.splice(0..0, hb);
        nt.splice(0..0, ht);
        nm.splice(0..0, hm);
    }
    for (i, (b, &t)) in blits.iter().zip(tags.iter()).enumerate() {
        let mo = motion.get(i).copied().flatten();
        let Some(l) = layer[i] else {
            nb.push(*b);
            nt.push(t);
            nm.push(mo);
            continue;
        };
        // A still's wall carried on behind it ([`super::edges::wall`]).
        if let (true, Some(wall), Some((kx, _))) = (firsts[l as usize] == Some(i), super::edges::wall(info.module[l as usize]), info.k[l as usize]) {
            let dx = info.place[l as usize].0 + kx;
            for (a, left) in [(wall[0] + dx, true), (wall[1] + dx, false)] {
                if if left { a <= view_l } else { a >= view_r } {
                    continue;
                }
                let clip = if left { clip_col(a - 1, false).or(clip_col(a, false)) } else { clip_col(a, true).or(clip_col(a - 1, true)) };
                let Some(v) = clip else { continue };
                for k in i..blits.len() {
                    let (true, Some((x0, x1))) = (layer[k] == Some(l), span[k]) else { continue };
                    if blits[k][draw::WIDTH] < 48 || x0 < wall[0] + dx || x1 > wall[1] + dx || if left { x0 >= 2 * a - view_l } else { x1 <= 2 * a - view_r } {
                        continue;
                    }
                    let mut m = blits[k];
                    m[XSTART] = ((2 * a - 1 - col(m[XSTART])) & 0x3ff) as u16;
                    m[COMMAND] ^= 0x10;
                    (m[LEFTCLIP], m[RIGHTCLIP]) = if left { (0, v) } else { (v, 0x3ff) };
                    nb.push(m);
                    nt.push(tags[k] ^ if left { 0xA000_0000 } else { 0x6000_0000 });
                    nm.push(motion.get(k).copied().flatten());
                }
            }
        }
        if lasts[l as usize] == Some(i) {
            // Before the layer's last blit (behind its art at the seam): its
            // grown ends, moving with it.
            // An end inside the 4:3 picture: the growth fills the gap to it
            // up to INSET columns in; further in it is cut back to the
            // edge over as many again (the gap the original shows there
            // opening up), and then slides out of the margin.
            let template = blits[firsts[l as usize].unwrap()];
            let page_top = (template[draw::TOPCLIP] & 0x1ff) as i32;
            for (side, x) in exts[l as usize].iter().enumerate() {
                let Some((x, e, kyp)) = x else { continue };
                let left = side == 1;
                let x0 = if left { e + x.start - x.cols } else { e - x.start };
                let (c0, c1) = if left {
                    let s = x0 + x.cols;
                    let end = if s <= edge_l + INSET { s } else if s <= edge_l + 2 * INSET { 2 * (edge_l + INSET) - s } else { edge_l };
                    (view_l, end - 1)
                } else {
                    let start = if x0 >= edge_r - INSET { x0 } else if x0 >= edge_r - 2 * INSET { 2 * (edge_r - INSET) - x0 } else { edge_r };
                    (start, view_r - 1)
                };
                if c1 < c0 || x0 + x.cols <= c0 || x0 > c1 {
                    continue;
                }
                let (Some(lc), Some(rc)) = (clip_col(c0, true).or(Some(0)), clip_col(c1, false).or(Some(0x3ff))) else { continue };
                for (k, &(bank, bits)) in x.banks.iter().enumerate() {
                    let mut n = template;
                    n[COMMAND] = 0x8002;
                    (n[draw::OFFSETLO], n[draw::OFFSETHI]) = (bits as u16, (bits >> 16) as u16);
                    n[XSTART] = (x0 & 0x3ff) as u16;
                    n[draw::YSTART] = ((page_top + x.row + kyp - x.kyp) & 0x1ff) as u16;
                    (n[draw::WIDTH], n[draw::HEIGHT]) = (x.cols as u16, x.rows as u16);
                    n[draw::PALETTE] = bank << 8 | bank;
                    (n[draw::SCALE_X], n[draw::SCALE_Y]) = (0x100, 0x100);
                    (n[LEFTCLIP], n[RIGHTCLIP]) = (lc, rc);
                    nb.push(n);
                    nt.push((0xE8_0000 | (l as u64) << 17 | (side as u64) << 16 | k as u64) << 32 | frame::TAG_SCENERY);
                    nm.push(motion.get(firsts[l as usize].unwrap()).copied().flatten());
                }
            }
        }
        let ((al, ml, ll), (ar, mr, lr)) = axes[l as usize];
        // The original, cut at the axes.
        let mut o = *b;
        // (A column a clip cannot name: the next one in.)
        if let Some(v) = al.and_then(|a| clip_col(a, true).or(clip_col(a + 1, true))) {
            if o[LEFTCLIP] == 0 || clip_dec(o[LEFTCLIP]) < clip_dec(v) {
                o[LEFTCLIP] = v;
            }
        }
        if let Some(v) = ar.and_then(|a| clip_col(a - 1, false).or(clip_col(a - 2, false))) {
            if o[RIGHTCLIP] & 0x3ff >= 0x1ff || clip_dec(o[RIGHTCLIP]) > clip_dec(v) {
                o[RIGHTCLIP] = v;
            }
        }
        nb.push(o);
        nt.push(t);
        nm.push(mo);
        let Some((x0, x1)) = span[i] else { continue };
        let bx = col(b[XSTART]);
        for (e, left, moves, lim) in [(al, true, ml, ll), (ar, false, mr, lr)] {
            let Some(e) = e else { continue };
            // The copy's columns end at the axis, or at its limit.
            let c = lim.map_or(e, |c| if left { c.min(e) } else { c.max(e) });
            // The gap past the axis, and the blits within as much of it.
            let gap = if left { e - view_l } else { view_r - e };
            let near = if left { x0 < e + gap && x1 > e } else { x1 > e - gap && x0 < e };
            if !near {
                continue;
            }
            let mut m = *b;
            m[XSTART] = ((2 * e - 1 - bx) & 0x3ff) as u16;
            m[COMMAND] ^= 0x10;
            // Clips as [`clip_col`] writes them (margins' columns too).
            if left {
                if c <= view_l {
                    continue;
                }
                let Some(v) = clip_col(c - 1, false).or(clip_col(c, false)) else { continue };
                (m[LEFTCLIP], m[RIGHTCLIP]) = (0, v);
            } else {
                if c >= view_r {
                    continue;
                }
                let Some(v) = clip_col(c, true).or(clip_col(c - 1, true)) else { continue };
                (m[LEFTCLIP], m[RIGHTCLIP]) = (v, 0x3ff);
            }
            nb.push(m);
            nt.push(t ^ if left { 0x8000_0000 } else { 0x4000_0000 });
            // (About an axis moving with the layer the copy moves as the
            // layer does; about a still one, the other way.)
            nm.push(mo.map(|(dx, dy)| (if moves { dx } else { -dx }, dy)));
        }
    }
    *blits = nb;
    *tags = nt;
    *motion = nm;
}

impl Wide {
    /// Layer `li`'s end `e` (its module's last column + 1 on the right,
    /// its first on the left, in blit columns) grown outwards by the
    /// texture library, once for its module, side and palettes: its art
    /// near the end (its blits there drawn alone, the page's rows) is the
    /// patches' source and what the growing continues, lit as the art
    /// mirrored about its end is (blurred). Made only when `may` (the art
    /// at the end is drawn); None while it cannot be.
    #[allow(clippy::too_many_arguments)]
    fn layer_ext(
        &mut self, li: u8, module: u32, left: bool, e: i32, blits: &[frame::Blit], layer: &[Option<u8>], span: &[Option<(i32, i32)>],
        gfx: &mut [u8], palette: &[u16], may: bool, page_top: i32, kyp: i32,
    ) -> Option<LayerExt> {
        use super::texlib::{quilt, Image};
        use std::hash::{Hash, Hasher};
        // Columns of art the growing continues, and takes patches from.
        const KNOWN: i32 = 64;
        const SRC: i32 = 192;
        const TRIM: i32 = PICK_TRIM;
        let near: Vec<usize> = (0..blits.len())
            .filter(|&i| {
                layer[i] == Some(li)
                    && span[i].is_some_and(|(x0, x1)| if left { x0 < e + SRC + TRIM && x1 > e } else { x1 > e - SRC - TRIM && x0 < e })
            })
            .collect();
        // (Keyed by the palettes too: the pixels name their slots.)
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let mut pals: Vec<u16> = near.iter().map(|&i| blits[i][draw::PALETTE]).collect();
        pals.sort_unstable();
        pals.dedup();
        pals.hash(&mut h);
        let k = (module, left, h.finish());
        if let Some(x) = self.ext.get(&k) {
            return x.clone();
        }
        if !may || near.is_empty() {
            return None;
        }
        let ext_cols = 2 * self.margin as i32 + 32;
        let buf = &mut self.layer_buf;
        buf.fill(super::list::NONE);
        for &i in &near {
            let mut b = blits[i];
            b[draw::COMMAND] |= 0x8000;
            (b[draw::LEFTCLIP], b[draw::RIGHTCLIP], b[draw::TOPCLIP], b[draw::BOTCLIP]) = (0, 0x3ff, 0, 0x1ff);
            draw::execute_to(&b, gfx, buf, 1024);
        }
        let rows = HEIGHT as i32;
        let px = |x: i32, y: i32| buf[(((page_top + y) & 0x1ff) as usize) * 1024 + (x & 0x3ff) as usize];
        // Outwards from the end: column i of the art is e - 1 - i (right)
        // or e + i (left); the art's last column, empty ones trimmed.
        let at = |i: i32| if left { e + i } else { e - 1 - i };
        let t = (0..TRIM).find(|&i| (0..rows).any(|y| px(at(i), y) != super::list::NONE)).unwrap_or(0);
        let mut src = Image::new(SRC as usize, rows as usize);
        for y in 0..rows {
            for i in 0..SRC {
                // (Canvas order: outwards = to the right.)
                src.px[(y * SRC + SRC - 1 - i) as usize] = px(at(t + i), y);
            }
        }
        let mut canvas = Image::new((KNOWN + ext_cols) as usize, rows as usize);
        for y in 0..rows {
            for c in 0..KNOWN {
                canvas.px[(y * canvas.w as i32 + c) as usize] = src.at((SRC - KNOWN + c) as usize, y as usize);
            }
        }
        // The light: the art mirrored about its end, blurred (+-8).
        let lum = |v: u16| -> Option<f32> {
            (v != super::list::NONE).then(|| {
                let k = palette[(v & 0x7fff) as usize];
                ((k >> 10 & 31) + (k >> 5 & 31) + (k & 31)) as f32
            })
        };
        const BLUR: i32 = 8;
        let mut guide = vec![f32::NAN; canvas.w * canvas.h];
        for y in 0..rows {
            for c in KNOWN..canvas.w as i32 {
                // (Mirrored: canvas column c shows art column 2*KNOWN-1-c,
                // in src's columns SRC-KNOWN+that.)
                let fc = SRC - KNOWN + 2 * KNOWN - 1 - c;
                let (mut sum, mut n) = (0f32, 0f32);
                for yy in (y - BLUR).max(0)..(y + BLUR + 1).min(rows) {
                    for xx in (fc - BLUR).max(0)..(fc + BLUR + 1).min(SRC) {
                        if let Some(l) = lum(src.at(xx as usize, yy as usize)) {
                            sum += l;
                            n += 1.0;
                        }
                    }
                }
                if n > 0.0 {
                    guide[(y * canvas.w as i32 + c) as usize] = sum / n;
                }
            }
        }
        let t0 = std::time::Instant::now;
        let started = (!cfg!(target_arch = "wasm32")).then(t0);
        quilt(&src, &mut canvas, KNOWN as usize, &guide, palette, module as u64 ^ (left as u64) << 40, 24, super::texlib::LIGHT);
        // Only where the art mirrored about its end would draw: its outline
        // kept (grown, rows the layer leaves empty had filled, as the
        // desert's wall's into the sky), its texture new.
        for y in 0..rows {
            for c in KNOWN..canvas.w as i32 {
                let fc = (SRC + KNOWN - 1 - c).max(0);
                if src.at(fc as usize, y as usize) == super::list::NONE {
                    canvas.px[(y * canvas.w as i32 + c) as usize] = super::list::NONE;
                }
            }
        }
        if super::env_flag!("UMK3_TEXDBG").is_some() {
            eprintln!("layer_ext {module:08X} layer {li} {} {ext_cols}x{rows}: {:?}", if left { "left" } else { "right" }, started.map(|s| s.elapsed()));
        }
        // UMK3_EXTDUMP=DIR: the art by the end, then grown (top) and
        // mirrored (bottom), outwards to the right (DIR/MODULE.SIDE.ppm).
        if let Some(d) = std::env::var_os("UMK3_EXTDUMP") {
            let (cw, ch) = (canvas.w, canvas.h);
            let mut img = vec![40u8; cw * ch * 2 * 3];
            for y in 0..ch {
                for c in 0..cw {
                    let mirrored = if c < KNOWN as usize { canvas.at(c, y) } else { src.at(((SRC + KNOWN - 1 - c as i32).max(0)) as usize, y) };
                    for (half, v) in [(0, canvas.at(c, y)), (1, if (SRC + KNOWN - 1 - c as i32) >= 0 { mirrored } else { super::list::NONE })] {
                        if v == super::list::NONE {
                            continue;
                        }
                        let k = palette[(v & 0x7fff) as usize];
                        let o = ((half * ch + y) * cw + c) * 3;
                        img[o..o + 3].copy_from_slice(&[((k >> 10 & 31) << 3) as u8, ((k >> 5 & 31) << 3) as u8, ((k & 31) << 3) as u8]);
                    }
                }
            }
            let mut f = format!("P6\n{cw} {}\n255\n", ch * 2).into_bytes();
            f.extend_from_slice(&img);
            let dir = std::path::Path::new(&d);
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(dir.join(format!("{module:08X}.{}.ppm", if left { "L" } else { "R" })), f);
        }
        // In screen order (the left side flipped back).
        let mut out = vec![super::list::NONE; (ext_cols * rows) as usize];
        for y in 0..rows {
            for i in 0..ext_cols {
                let o = if left { ext_cols - 1 - i } else { i };
                out[(y * ext_cols + o) as usize] = canvas.at((KNOWN + i) as usize, y as usize);
            }
        }
        let size = (ext_cols * rows) as usize;
        let mut banks = vec![];
        for (bank, layer) in bank_split(&out, palette) {
            if self.ext_next + size > EXT_END {
                // (Full: start over, everything made so far forgotten.)
                self.ext.clear();
                self.ext_next = EXT_BASE;
                return None;
            }
            let at = self.ext_next;
            self.ext_next += size;
            for (k, &v) in layer.iter().enumerate() {
                gfx[at + k] = if v != super::list::NONE { v as u8 } else { 0 };
            }
            banks.push((bank, (at * 8) as u32));
        }
        let x = LayerExt { banks, cols: ext_cols, rows, start: t, row: 0, kyp };
        self.ext.insert(k, Some(x.clone()));
        Some(x)
    }

    /// The mirror axis for layer `li`'s end `e` (see [`mirror_apply`]),
    /// moved in only as far as the 4:3 picture's edge:
    /// the layer's art near the end is drawn alone and each column up to
    /// `self.cut` in is scored by how much the art changes across the
    /// columns beside it (nearer ones count more), plus a little for each
    /// column cut. Picked once for the layer's module and side (`module`
    /// 0: unknown, then kept while the art near the end is the same), so it
    /// stays put as the screen shakes and blocks stream.
    #[allow(clippy::too_many_arguments)]
    fn pick_axis(
        &mut self, li: u8, module: u32, left: bool, e: i32, blits: &[frame::Blit], layer: &[Option<u8>], span: &[Option<(i32, i32)>],
        gfx: &[u8], palette: &[u16], may_pick: bool,
    ) -> Option<(i32, i32)> {
        use std::hash::{Hash, Hasher};
        const NEAR: i32 = 20;
        // Columns at the art's end it leaves empty in every row (the desert
        // sky's clouds stop a few short of their width): the axis comes in
        // over those, or the gap shows twice as wide, as a stripe.
        const TRIM: i32 = PICK_TRIM;
        if self.cut == 0 {
            return Some((e, e));
        }
        let reach = self.cut + NEAR + 2 + TRIM;
        let near: Vec<usize> = (0..blits.len())
            .filter(|&i| {
                layer[i] == Some(li)
                    && span[i].is_some_and(|(x0, x1)| if left { x0 < e + reach && x1 > e } else { x1 > e - reach && x0 < e })
            })
            .collect();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for &i in &near {
            super::list::key(&blits[i]).hash(&mut h);
            (span[i].unwrap().0 - e, blits[i][draw::YSTART]).hash(&mut h);
        }
        let k = (li, left, if module != 0 { module as u64 } else { h.finish() });
        if let Some(&(d, t)) = self.axes.get(&k) {
            return Some(if left { (e + d, e + t) } else { (e - d, e - t) });
        }
        if !may_pick {
            return None;
        }
        if self.axes.len() > 256 {
            self.axes.clear();
        }
        let buf = &mut self.layer_buf;
        buf.fill(super::list::NONE);
        for &i in &near {
            let mut b = blits[i];
            b[draw::COMMAND] |= 0x8000;
            // Unclipped: an end followed off screen (AHEAD) had its last
            // columns clipped away, read as empty and trimmed, and a hole
            // cut there (River Kombat's water).
            (b[draw::LEFTCLIP], b[draw::RIGHTCLIP]) = (0, 0x3ff);
            draw::execute_to(&b, gfx, buf, 1024);
        }
        let px = |x: i32, y: usize| {
            let v = buf[y * 1024 + (x & 0x3ff) as usize];
            (v != super::list::NONE).then(|| {
                let c = palette[(v & 0x7fff) as usize];
                [(c >> 10 & 31) as i32, (c >> 5 & 31) as i32, (c & 31) as i32]
            })
        };
        // Change between column x and the next one out from the axis,
        // summed over the rows either draws.
        let change = |x: i32, y0: usize, y1: usize| {
            let mut s = 0i64;
            for y in y0..y1 {
                s += match (px(x, y), px(x + 1, y)) {
                    (Some(p), Some(q)) => (0..3).map(|c| (p[c] - q[c]).abs() as i64).sum(),
                    (None, None) => 0,
                    _ => 30,
                };
            }
            s
        };
        // Rows the layer draws near the end.
        let rows: Vec<usize> = (0..512).filter(|&y| (0..reach).any(|j| px(if left { e + j } else { e - 1 - j }, y).is_some())).collect();
        let (y0, y1) = (rows.first().copied().unwrap_or(0), rows.last().map_or(0, |y| y + 1));
        let n = (y1 - y0).max(1) as i64;
        let empty = |x: i32| rows.iter().all(|&y| px(x, y).is_none());
        let t = (0..TRIM).take_while(|&t| empty(if left { e + t } else { e - 1 - t })).count() as i32;
        let e0 = e;
        let e = if left { e + t } else { e - t };
        // Else never into the 4:3 picture: the game's own picture stays
        // whole (the mode select's boxes end right at its edges).
        let max_d = self.cut.min(if left { (PAGE_X - e).max(0) } else { (e - (PAGE_X + WIDTH as i32)).max(0) });
        let mut best = (i64::MAX, 0);
        for d in 0..=max_d {
            // Axis between columns: art kept on one side, mirrored onto the other.
            let a = if left { e + d } else { e - d };
            let mut score = 0i64;
            for j in 0..NEAR {
                // Columns (x, x+1) j in from the axis.
                let x = if left { a + j } else { a - 2 - j };
                score += change(x, y0, y1) * (NEAR - j) as i64;
            }
            // Rows the art leaves empty at the axis come out as a hole
            // twice as wide (Kahn's Tower's ledge: its upper step starts
            // columns in from the end, a dark notch between the two steps):
            // a column the art fills is cut to, when one is near.
            let kept = if left { a } else { a - 1 };
            let inward = |j: i32| if left { kept + j } else { kept - j };
            let holes = rows.iter().filter(|&&y| px(kept, y).is_none() && (1..NEAR).any(|j| px(inward(j), y).is_some())).count() as i64;
            score = score * 16 / n + d as i64 * 12 + holes * 8000 / n;
            if super::env_flag!("UMK3_AXISDBG").is_some() {
                eprintln!("  axis layer {li} left {left} d {d} holes {holes}/{n} score {score} max_d {max_d}");
            }
            if score < best.0 {
                best = (score, d);
            }
        }
        let d = t + best.1;
        if super::env_flag!("UMK3_MIRRORDBG").is_some() {
            eprintln!("pick_axis: layer {li} module {module:08X} left {left} end {e0} trim {t} d {d} rows {y0}..{y1} near {:?}", near.iter().map(|&i| (span[i], blits[i][draw::WIDTH], blits[i][draw::HEIGHT], blits[i][draw::YSTART], blits[i][draw::COMMAND])).collect::<Vec<_>>());
        }
        self.axes.insert(k, (d, t));
        Some(if left { (e0 + d, e0 + t) } else { (e0 - d, e0 - t) })
    }
}

/// A portrait's size on the fighter select (48 x 52).
const PORTRAIT: (u16, u16) = (0x30, 0x34);

/// The fighter select's margins (rev 1.2's portrait grid on screen): the
/// marble only. The marble is cut out wherever the original covers it (its
/// portraits and the red backing pieces behind the top row's end
/// portraits), so the mirrored marble has a hole where the mirrored red
/// pieces were (they are dropped): filled, behind everything, with the
/// marble round it reflected in.
fn select_margins(gfx: &[u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    use draw::{BOTCLIP, COMMAND, HEIGHT as H, LEFTCLIP, RIGHTCLIP, TOPCLIP, WIDTH as W, XSTART, YSTART};
    let (blits, tags) = out;
    if blits.iter().filter(|b| (b[W], b[H]) == PORTRAIT).count() < 20 {
        return;
    }
    // The red backing pieces' mirrored copies (narrower than a portrait, out
    // of the 4:3 picture) go; the rows they covered, a side and page each.
    // (Only copies: a fighter's legs, say, can be as small and out there.)
    let outside = |b: &frame::Blit| {
        let x = col(b[XSTART]);
        let (x0, x1) = if b[COMMAND] & 0x10 != 0 { (x - b[W] as i32 + 1, x + 1) } else { (x, x + b[W] as i32) };
        x0 < PAGE_X || x1 > PAGE_X + WIDTH as i32
    };
    let left = |t: u64| t & 0x8000_0000 != 0;
    let mirrored = |t: u64| t & 0xC000_0000 != 0;
    let keep: Vec<bool> = blits.iter().zip(tags.iter()).map(|(b, &t)| !(mirrored(t) && outside(b) && b[W] < PORTRAIT.0 && b[H] > 16 && b[H] < 0x60)).collect();
    // (And the grid's frame columns' mirrored copies, a portrait wide and
    // the grid tall: their top edge showed as a line. Only mirror copies:
    // the fighter beside the grid reaches a column past the 4:3 picture
    // in some poses, and Kitana's left part is that narrow and tall.)
    let frame_col = |b: &frame::Blit, t: u64| mirrored(t) && outside(b) && b[W] <= PORTRAIT.1 && b[H] >= 0x60 && b[W] < 0x80;
    // The holes: side, page, rows, columns.
    let mut holes: Vec<(bool, u16, u16, u16, i32, i32)> = vec![];
    for ((b, &t), &k) in blits.iter().zip(tags.iter()).zip(&keep) {
        if !k {
            let y = b[YSTART] & 0x1ff;
            let x = col(b[XSTART]);
            let (x0, x1) = if b[COMMAND] & 0x10 != 0 { (x - b[W] as i32 + 1, x + 1) } else { (x, x + b[W] as i32) };
            holes.push((left(t), y & 0x100, y, y + b[H], x0, x1));
        }
    }
    let keep: Vec<bool> = blits.iter().zip(tags.iter()).zip(&keep).map(|((b, &t), &k)| k && !frame_col(b, t)).collect();
    let mut k = keep.iter();
    blits.retain(|_| *k.next().unwrap());
    let mut k = keep.iter();
    tags.retain(|_| *k.next().unwrap());
    let mut k = keep.iter();
    motion.retain(|_| *k.next().unwrap());
    // Each hole filled with the marble beside it (between it and the 4:3
    // picture) reflected about its inner edge, and that again about the
    // reflection's far edge, as far as the screen's edge: the same rows,
    // so the marble's shading (top to bottom) carries on. From the
    // mirrored marble piece (tagged by mirror_apply) of its side and page
    // covering its rows, clipped to its rows. (A blit's source column c
    // is drawn at XSTART + c, or XSTART - c flipped: a reflection about the
    // axis between columns a - 1 and a flips it and puts XSTART at
    // 2a - 1 - XSTART. Clips in the game's columns, 0 and 3FFh open.)
    // The hole and the mirrored strip beside it: see below. (Reflecting
    // the marble beside the hole sideways repeated that narrow strip,
    // between the 4:3 edge and the portrait, three times: a light square.
    // Reflecting the rows above and below into it showed a step where
    // they met: the marble shades from top to bottom.)
    let mut over_marble: Vec<(usize, frame::Blit, u64)> = vec![];
    // The holes filled with the strip beside them (side, page, top row).
    let mut strip_holes: Vec<(bool, u16, u16)> = vec![];
    let mut patch = (vec![], vec![]);
    for &(l, page, y0, y1, x0, x1) in &holes {
        let over = blits
            .iter()
            .zip(tags.iter())
            .position(|(b, &t)| t & 0xC000_0000 != 0 && left(t) == l && b[W] >= 0x80 && b[YSTART] & 0x100 == page && b[YSTART] & 0x1ff <= y0 && (b[YSTART] & 0x1ff) + b[H] >= y1);
        let Some(at) = over else { continue };
        let (b, t) = (blits[at], tags[at]);
        // The hole's rows, from the screen's edge to the cut-out's start in
        // the 4:3 picture (under the portrait): the marble above carried
        // down: reflected about the band's top edge (a reflection about the
        // axis between rows a - 1 and a puts YSTART at 2a - 1 - YSTART,
        // flipped upside down), then that reflected about its own end (the
        // piece moved twice the rows above, not flipped), and so on (every
        // two, the same moved down), so it runs on from above without a
        // seam. Its
        // bottom edge (darker below: the marble shades from top to bottom)
        // is the top row of portraits' bottom edge. (Reflecting the rows
        // below up into it as well showed a step where the two met.)
        let (top, bot) = ((b[YSTART] & 0x1ff) as i32, (b[YSTART] & 0x1ff) as i32 + b[H] as i32);
        let (ya, yb) = (y0 as i32, y1 as i32);
        let up = ya - top;
        // Which looks better: this, or the old fill (the strip between the
        // hole and the 4:3 edge reflected into the hole, the same rows, so
        // the same shading top to bottom)? By how much the band's top and
        // bottom rows differ in brightness from the rows above and below it,
        // over the margin's columns. (The left side's strip is lighter than
        // the margin round it; the right side's marble darkens upwards, so
        // there the rows above are much darker than those below.)
        let x = col(b[XSTART]);
        let sp = super::list::decode(&b, gfx, &mut super::list::Scratch::default());
        let lum = |row: i32| -> Option<f32> {
            let sp = sp.as_ref()?;
            let rr = row - (top + sp.dy);
            if rr < 0 || rr >= sp.h as i32 {
                return None;
            }
            let cols = if l { PAGE_X - 64..PAGE_X } else { PAGE_X + WIDTH as i32..PAGE_X + WIDTH as i32 + 64 };
            let (mut sum, mut n) = (0u32, 0u32);
            for c in cols {
                let i = (c - (x + sp.dx)).rem_euclid(1024);
                if i < sp.w as i32 {
                    let v = sp.px[(rr as u32 * sp.w + i as u32) as usize];
                    if v != super::list::NONE {
                        let k = palette[(v & 0x7fff) as usize];
                        sum += (k >> 10 & 31) as u32 + (k >> 5 & 31) as u32 + (k & 31) as u32;
                        n += 1;
                    }
                }
            }
            (n > 0).then(|| sum as f32 / n as f32)
        };
        // The fill from above: row r shows row src(r).
        let src = |r: i32| {
            let (j, m) = ((r - ya) / up.max(1), (r - ya) % up.max(1));
            if j % 2 == 0 { ya - 1 - m } else { top + m }
        };
        let score = |a: Option<f32>, b: Option<f32>| match (a, b) {
            (Some(a), Some(b)) => (a - b).abs(),
            _ => f32::MAX,
        };
        let from_above = score(lum(src(yb - 1)), lum(yb));
        let old_fill = score(lum(ya), lum(ya - 1)) + score(lum(yb - 1), lum(yb));
        if up >= 4 && bot > ya && from_above <= old_fill {
            let page = b[YSTART] & !0x1ff;
            let (c0, c1) = if l { (0, 2 * PAGE_X - 1 - x0) } else { (2 * (PAGE_X + WIDTH as i32) - 1 - x1, 0x3ff) };
            // Over the side's marble, the mirrored piece and the 4:3 one.
            let base = t & !0xC000_0000;
            let at = tags.iter().rposition(|&u| u & !0xC000_0000 == base && u & 0x2000_0000 == 0).unwrap_or(at).max(at);
            let mut j = 0;
            while ya + j * up < yb {
                let (r0, r1) = (ya + j * up, (ya + (j + 1) * up).min(yb));
                let mut c = b;
                if j % 2 == 0 {
                    c[COMMAND] ^= 0x20;
                    c[YSTART] = ((2 * ya - 1 - top + j * up) & 0x1ff) as u16 | page;
                } else {
                    c[YSTART] = ((top + (j + 1) * up) & 0x1ff) as u16 | page;
                }
                (c[TOPCLIP], c[BOTCLIP]) = (r0 as u16 | page, (r1 - 1) as u16 | page);
                (c[LEFTCLIP], c[RIGHTCLIP]) = (c0.max(0) as u16, c1.min(0x3ff) as u16);
                over_marble.push((at, c, t ^ 0x2000_0000 ^ (j as u64) << 8 ^ (y0 as u64) << 12));
                j += 1;
            }
            continue;
        }
        // (Otherwise, as before: the marble beside it reflected sideways.)
        let (inner, edge) = if l { (x1, PAGE_X) } else { (x0, PAGE_X + WIDTH as i32) };
        let len = (edge - inner).abs();
        if len < 4 {
            continue;
        }
        strip_holes.push((l, page, y0));
        let x = col(b[XSTART]);
        let a = if l { inner - len } else { inner + len };
        let copies = [(if l { x - 2 * len } else { x + 2 * len }, false, if l { (0, inner - 1) } else { (inner, 0x3ff) }), (2 * inner - 1 - x, true, if l { (a, inner - 1) } else { (inner, a - 1) })];
        for (k, (xs, flip, (c0, c1))) in copies.into_iter().enumerate() {
            let mut c = b;
            c[XSTART] = (xs & 0x3ff) as u16;
            if flip {
                c[COMMAND] ^= 0x10;
            }
            (c[TOPCLIP], c[BOTCLIP]) = (y0, y1 - 1);
            (c[LEFTCLIP], c[RIGHTCLIP]) = (c0.max(0) as u16, c1.min(0x3ff) as u16);
            patch.0.push(c);
            patch.1.push(t ^ 0x2000_0000 ^ (k as u64) << 8 ^ (y0 as u64) << 12);
        }
        // The cut-out's edge has a light bevel column (beside the portrait
        // in the 4:3 picture): over it, the strip reflected about it, so the
        // margin shows no line where the hole starts.
        let mid = (ya + yb) / 2;
        let bevel = sp.as_ref().and_then(|sp| {
            let rr = mid - (top + sp.dy);
            if rr < 0 || rr >= sp.h as i32 {
                return None;
            }
            let opaque = |c: i32| {
                let i = (c - (x + sp.dx)).rem_euclid(1024);
                i < sp.w as i32 && sp.px[(rr as u32 * sp.w + i as u32) as usize] != super::list::NONE
            };
            // From inside the hole towards the 4:3 picture: the first column drawn.
            let step = if l { 1 } else { -1 };
            let mut c = (x0 + x1) / 2;
            for _ in 0..128 {
                if opaque(c) {
                    return Some(c);
                }
                c += step;
            }
            None
        });
        if let Some(e) = bevel {
            // Reflected about the axis just past the bevel, towards the 4:3
            // picture: the bevel shows its neighbour, the hole the strip.
            let a = if l { e + 1 } else { e };
            let mut c = b;
            c[XSTART] = ((2 * a - 1 - x) & 0x3ff) as u16;
            c[COMMAND] ^= 0x10;
            (c[TOPCLIP], c[BOTCLIP]) = (y0, y1 - 1);
            let (c0, c1) = if l { (a - len, a - 1) } else { (a, a + len - 1) };
            (c[LEFTCLIP], c[RIGHTCLIP]) = (c0.max(0) as u16, c1.min(0x3ff) as u16);
            over_marble.push((at, c, t ^ 0x2000_0000 ^ 0x300 ^ (y0 as u64) << 12));
        }
    }
    // Margins wider than the marble's art (21:9): past the grid's 4:3
    // columns the art behind the portraits is empty, so the mirrored marble
    // runs out partway across the margin. Each band of rows where it does
    // (from the 4:3 edge outwards, its drawn columns end at the same column)
    // is filled from that end to past the screen's edge with the marble it
    // has there, reflected about the end, that again (moved, not flipped),
    // and so on: the same rows, so the same shading, without seams. (Not the
    // rows of the holes above, filled their own way.)
    const REACH: i32 = 360;
    // Every marble piece's drawn pixels (column, row), to leave alone what
    // another piece draws past where this one ends.
    // (Mirror_apply's corner copies too, flipped or not: decode gives the
    // pixels as drawn; within their clips.)
    let pieces: Vec<(i32, i32, super::list::Sprite, frame::Blit)> = blits
        .iter()
        .filter(|b| b[W] >= 0x80)
        .filter_map(|b| {
            let sp = super::list::decode(b, gfx, &mut super::list::Scratch::default())?;
            Some((col(b[XSTART]) + sp.dx, (b[YSTART] & 0x1ff) as i32 + sp.dy, sp, *b))
        })
        .collect();
    let drawn = |c: i32, y: i32| {
        pieces.iter().any(|(x, top, sp, b)| {
            let rr = y - top;
            let lc = if b[LEFTCLIP] & 0x3ff == 0 { i32::MIN } else { clip_dec(b[LEFTCLIP]) };
            let rc = if b[RIGHTCLIP] & 0x3ff == 0x3ff { i32::MAX } else { clip_dec(b[RIGHTCLIP]) };
            (0..sp.h as i32).contains(&rr)
                && ((b[TOPCLIP] & 0x1ff) as i32..=(b[BOTCLIP] & 0x1ff) as i32).contains(&y)
                && (lc..=rc).contains(&c)
                && [c - x, c + 0x400 - x, c - 0x400 - x].into_iter().any(|i| (0..sp.w as i32).contains(&i) && sp.px[(rr as u32 * sp.w + i as u32) as usize] != super::list::NONE)
        })
    };
    for at in 0..blits.len() {
        let (b, t) = (blits[at], tags[at]);
        if t & 0xC000_0000 == 0 || t & 0x2000_0000 != 0 || b[W] < 0x80 {
            continue;
        }
        let l = left(t);
        let Some(sp) = super::list::decode(&b, gfx, &mut super::list::Scratch::default()) else { continue };
        let edge = if l { PAGE_X } else { PAGE_X + WIDTH as i32 };
        // (XSTART wraps at 400h: the right side's pieces can start past 200h.)
        let at_edge = if l { edge - 1 } else { edge };
        let Some(x) = [col(b[XSTART]), col(b[XSTART]) + 0x400].into_iter().find(|&x| (0..sp.w as i32).contains(&(at_edge - x - sp.dx))) else { continue };
        let start = x + sp.dx;
        let page = b[YSTART] & 0x100;
        let opaque = |rr: u32, c: i32| {
            let i = c - start;
            (0..sp.w as i32).contains(&i) && sp.px[(rr * sp.w + i as u32) as usize] != super::list::NONE
        };
        // Each row's end: the first column (outwards from the 4:3 edge) not drawn.
        let mut bands: Vec<(i32, i32, i32, i32, i32)> = vec![];
        for rr in 0..sp.h {
            let y = (b[YSTART] & 0x1ff) as i32 + sp.dy + rr as i32;
            if y < (b[TOPCLIP] & 0x1ff) as i32 || y > (b[BOTCLIP] & 0x1ff) as i32 {
                continue;
            }
            // In a hole's rows: filled with the strip beside it, that strip's
            // copies carried on past the two the fill drew (the strip ends at
            // the hole); filled from above, as far as the screen's edge
            // already: nothing.
            // (Its strip ends at the hole's inner edge, as the fill took it.)
            let (s, k0, end) = match holes.iter().find(|h| h.0 == l && h.1 == page && (h.2 as i32..h.3 as i32).contains(&y)) {
                Some(h) if strip_holes.contains(&(l, page, h.2)) => (edge, 2, Some(if l { h.5 - 1 } else { h.4 })),
                Some(_) => continue,
                None => (edge, 0, None),
            };
            let mut c = if l { s - 1 } else { s };
            let mut n = 0;
            while n < REACH && opaque(rr, c) {
                c += if l { -1 } else { 1 };
                n += 1;
            }
            // (An end past REACH, or too near the edge to take from: none.)
            let e = if let Some(end) = end { end } else if n >= REACH || n < 8 || drawn(c, y) { i32::MIN } else { c };
            match bands.last_mut() {
                Some(bd) if bd.0 == e && bd.1 == s && bd.3 == y && bd.4 == k0 => bd.3 = y + 1,
                _ => bands.push((e, s, y, y + 1, k0)),
            }
        }
        // A few rows reaching further than the band beside them (the art
        // below the grid, mirrored: lighter): that band's end, so its fill
        // covers them alike.
        for i in 0..bands.len() {
            let (e, s, r0, r1, k0) = bands[i];
            if k0 != 0 || r1 - r0 >= 16 || e == i32::MIN {
                continue;
            }
            let near = [i.checked_sub(1), Some(i + 1)].into_iter().flatten().filter_map(|j| bands.get(j)).find(|n| n.0 != i32::MIN && n.1 == s && n.3 - n.2 >= 16 && (n.3 == r0 || n.2 == r1));
            if let Some(n) = near {
                if if l { n.0 > e } else { n.0 < e } {
                    bands[i].0 = n.0;
                }
            }
        }
        for (e, s, r0, r1, k0) in bands {
            if e == i32::MIN {
                continue;
            }
            // The marble there: from the end to the 4:3 edge (or the hole).
            let len = if l { s - 1 - e } else { e - s };
            let mut k = k0;
            while k * len < REACH {
                // Columns of this copy: outwards from the end.
                let (c0, c1) = if l { (e - (k + 1) * len + 1, e - k * len) } else { (e + k * len, e + (k + 1) * len - 1) };
                let mut c = b;
                if k % 2 == 0 {
                    // Reflected about the axis at the end, moved out k / 2
                    // periods (2 len): its axis k / 2 lengths.
                    let a = if l { e + 1 - (k / 2) * len } else { e + (k / 2) * len };
                    c[XSTART] = ((2 * a - 1 - x) & 0x3ff) as u16;
                    c[COMMAND] ^= 0x10;
                } else {
                    let d = (k + 1) * len;
                    c[XSTART] = ((if l { x - d } else { x + d }) & 0x3ff) as u16;
                }
                (c[TOPCLIP], c[BOTCLIP]) = (r0 as u16, (r1 - 1) as u16);
                // (A column the clip cannot name: one more, overlapping the
                // copy drawn before it; past the reach, open.)
                // (Starting past the columns a clip can name: off the
                // screen, and an open clip would draw it over everything.)
                let (inner, outer) = if l { (c1, c0) } else { (c0, c1) };
                let Some(ic) = clip_col(inner, !l).or_else(|| clip_col(inner + 1, !l)) else { break };
                let oc = clip_col(outer, l).or_else(|| clip_col(outer + 1, l)).unwrap_or(if l { 0 } else { 0x3ff });
                let (lc, rc) = if l { (oc, ic) } else { (ic, oc) };
                (c[LEFTCLIP], c[RIGHTCLIP]) = (lc, rc);
                over_marble.push((at, c, t ^ 0x2000_0000 ^ 0x1000_0000 ^ (k as u64) << 8 ^ (r0 as u64) << 12));
                k += 1;
            }
        }
    }
    // Over their pieces (later ones first, so the earlier indexes hold).
    // (Each piece's copies in order after it.)
    over_marble.reverse();
    over_marble.sort_by_key(|o| std::cmp::Reverse(o.0));
    for (at, c, t) in over_marble {
        blits.insert(at + 1, c);
        tags.insert(at + 1, t);
        motion.insert(at + 1, None);
    }
    let n = patch.0.len();
    blits.splice(0..0, patch.0);
    tags.splice(0..0, patch.1);
    motion.splice(0..0, std::iter::repeat(None).take(n));
    // The margins' top half: their bottom half (the marble pieces and
    // their fills in rows MID.., below the holes) reflected about the
    // screen's middle (between rows MID - 1 and MID: YSTART at 2 MID - 1 -
    // YSTART, flipped upside down), so the margins show no hole, strip or
    // band, and no seam where the two halves meet. Over the top half's
    // pieces and fills, before the portraits; in the margins' columns only.
    const MID: i32 = 127;
    let mut flipped = (vec![], vec![]);
    let mut last = None;
    for (i, (b, &t)) in blits.iter().zip(tags.iter()).enumerate() {
        if t & 0xC000_0000 == 0 || b[W] < 0x80 {
            continue;
        }
        let page = (b[YSTART] & 0x100) as i32;
        let y = (b[YSTART] & 0xff) as i32;
        // Its rows (in its page), as drawn: within its clips.
        let (r0, r1) = if b[COMMAND] & 0x20 != 0 { (y - b[H] as i32 + 1, y + 1) } else { (y, y + b[H] as i32) };
        let r0 = r0.max((b[TOPCLIP] & 0x1ff) as i32 - page).max(MID);
        let r1 = r1.min((b[BOTCLIP] & 0x1ff) as i32 - page + 1).min(2 * MID);
        if r0 >= r1 {
            continue;
        }
        last = Some(i);
        let mut c = *b;
        c[COMMAND] ^= 0x20;
        c[YSTART] = ((2 * MID - 1 - y + page) & 0x1ff) as u16 | (b[YSTART] & !0x1ff);
        (c[TOPCLIP], c[BOTCLIP]) = ((2 * MID - r1 + page) as u16, (2 * MID - 1 - r0 + page) as u16);
        if left(t) {
            let rc = if b[RIGHTCLIP] & 0x3ff == 0x3ff { PAGE_X - 1 } else { clip_dec(b[RIGHTCLIP]).min(PAGE_X - 1) };
            c[RIGHTCLIP] = clip_col(rc, false).unwrap_or((PAGE_X - 1) as u16);
        } else {
            let lc = if b[LEFTCLIP] & 0x3ff == 0 { PAGE_X + WIDTH as i32 } else { clip_dec(b[LEFTCLIP]).max(PAGE_X + WIDTH as i32) };
            c[LEFTCLIP] = clip_col(lc, true).unwrap_or((PAGE_X + WIDTH as i32) as u16);
        }
        flipped.0.push(c);
        flipped.1.push(t ^ 0x2000_0000 ^ 0x0800_0000);
    }
    if let Some(i) = last {
        let n = flipped.0.len();
        blits.splice(i + 1..i + 1, flipped.0);
        tags.splice(i + 1..i + 1, flipped.1);
        motion.splice(i + 1..i + 1, std::iter::repeat(None).take(n));
    }
}

/// The graphics ROM's empty end (its last 4 MB: no ROM there), where the
/// texture library's pictures go, as 8-bit pixels (byte addresses).
const TEX_BASE: usize = 0x1C0_0000;
const TEX_END: usize = 0x200_0000;

/// The picture is mostly there and not faded out (the texture library
/// matches by colour).
fn lit(src: &super::texlib::Image, palette: &[u16]) -> bool {
    let (mut sum, mut n) = (0u64, 0u64);
    for &v in src.px.iter().filter(|&&v| v != super::list::NONE) {
        let k = palette[(v & 0x7fff) as usize];
        sum += (k >> 10 & 31) as u64 + (k >> 5 & 31) as u64 + (k & 31) as u64;
        n += 1;
    }
    // (The mode select's stone: 23 a pixel; faded to black: 0.)
    n >= (WIDTH * HEIGHT / 4) as u64 && sum >= n * 10
}

/// Keeps a texture's blits ([`Wide::tex`]): the last four.
fn tex_keep(w: &mut Wide, key: u64, made: Vec<frame::Blit>) {
    w.tex.retain(|t| t.0 != key);
    if w.tex.len() >= 4 {
        w.tex.remove(0);
    }
    w.tex.push((key, made));
}

/// How much the light counts in picking patches where it is evened out
/// ([`relight_canvas`]).
const RELIGHT_W: f32 = 4.0;

/// A grown margin brought to the light it should have: where its patches
/// are, blurred (+-`blur`), darker or brighter than `guide` (the light by
/// the edge reflected, blurred), each pixel scaled by the difference, as
/// its nearest colour in its own palette bank. (Patches only come as
/// bright as the art's stone is somewhere: where a bright part ran out,
/// the margin's light stepped down at once, the picture's fading.) From
/// nothing at the edge (column `from`) to all of it 16 columns out.
fn relight_canvas(canvas: &mut super::texlib::Image, guide: &[f32], palette: &[u16], from: usize, blur: i32) {
    let (cw, ch) = (canvas.w, canvas.h);
    let rgb = |v: u16| {
        let k = palette[(v & 0x7fff) as usize];
        [(k >> 10 & 31) as f32, (k >> 5 & 31) as f32, (k & 31) as f32]
    };
    let (fw, fh) = (cw + 1, ch + 1);
    let (mut ls, mut ln) = (vec![0f32; fw * fh], vec![0f32; fw * fh]);
    for y in 0..ch {
        let (mut rs, mut rn) = (0f32, 0f32);
        for x in 0..cw {
            let v = canvas.at(x, y);
            if v != super::list::NONE {
                rs += rgb(v).iter().sum::<f32>();
                rn += 1.0;
            }
            ls[(y + 1) * fw + x + 1] = ls[y * fw + x + 1] + rs;
            ln[(y + 1) * fw + x + 1] = ln[y * fw + x + 1] + rn;
        }
    }
    let boxed = |v: &[f32], x0: usize, y0: usize, x1: usize, y1: usize| v[y1 * fw + x1] + v[y0 * fw + x0] - v[y0 * fw + x1] - v[y1 * fw + x0];
    let mut near: std::collections::HashMap<(u16, i32), u16> = Default::default();
    let mut out = canvas.px.clone();
    for y in 0..ch as i32 {
        let (y0, y1) = ((y - blur).max(0) as usize, (y + blur + 1).min(ch as i32) as usize);
        for c in from..cw {
            let i = y as usize * cw + c;
            let v = canvas.px[i];
            let g = guide[i];
            if v == super::list::NONE || g.is_nan() {
                continue;
            }
            let (x0, x1) = ((c as i32 - blur).max(0) as usize, (c as i32 + blur + 1).min(cw as i32) as usize);
            let n = boxed(&ln, x0, y0, x1, y1);
            if n <= 0.0 {
                continue;
            }
            let have = boxed(&ls, x0, y0, x1, y1) / n;
            let ramp = ((c - from) as f32 / 16.0).min(1.0);
            let f = 1.0 + ((g / have.max(1.0)).clamp(0.7, 1.45) - 1.0) * ramp;
            // (Scales in 32nds: one colour lookup each.)
            let q = (f * 32.0).round() as i32;
            if q == 32 {
                continue;
            }
            out[i] = *near.entry((v, q)).or_insert_with(|| {
                let want = rgb(v).map(|k| (k * q as f32 / 32.0).min(31.0));
                let bank = v & 0x7f00;
                (1..256u16)
                    .map(|j| bank | j)
                    .min_by(|&a, &b| {
                        let d = |c: u16| rgb(c).iter().zip(&want).map(|(p, q)| (p - q) * (p - q)).sum::<f32>();
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap_or(v)
            });
        }
    }
    canvas.px = out;
}

/// A picture's palette banks, each a picture of the same size: the bank
/// most of it is in first, as an underlay of all of it (the others'
/// colours as their nearest in it), then each other bank's own pixels.
/// (A blit for each bank alone left holes between them, which vector
/// mode's smoothed edges opened onto the erase colour; the underlay alone
/// lost shades its bank does not have.)
fn bank_split(px: &[u16], palette: &[u16]) -> Vec<(u16, Vec<u16>)> {
    let mut count = [0usize; 128];
    for &v in px.iter().filter(|&&v| v != super::list::NONE) {
        count[(v >> 8 & 0x7f) as usize] += 1;
    }
    let main = (0..128).max_by_key(|&k| count[k]).unwrap_or(0) as u16;
    let rgb = |v: u16| {
        let k = palette[(v & 0x7fff) as usize];
        [(k >> 10 & 31) as i32, (k >> 5 & 31) as i32, (k & 31) as i32]
    };
    let mut near: std::collections::HashMap<u16, u16> = Default::default();
    let under: Vec<u16> = px
        .iter()
        .map(|&v| {
            if v == super::list::NONE || v >> 8 & 0x7f == main {
                return v;
            }
            let want = rgb(v);
            *near.entry(v).or_insert_with(|| {
                (1..256u16).map(|i| main << 8 | i).min_by_key(|&c| (0..3).map(|k| (rgb(c)[k] - want[k]).pow(2)).sum::<i32>()).unwrap_or(main << 8)
            })
        })
        .collect();
    let mut layers = vec![(main, under)];
    for k in (0..128u16).filter(|&k| k != main && count[k as usize] > 0) {
        layers.push((k, px.iter().map(|&v| if v != super::list::NONE && v >> 8 & 0x7f == k { v } else { super::list::NONE }).collect()));
    }
    layers
}

/// Each margin of a 4:3 picture `src` grown outwards from its edge by
/// the texture library ([`super::texlib::quilt`]), out of `cand` (the
/// parts of the picture fit to take patches from: [`super::list::NONE`]
/// elsewhere), lit as `light` (the parts showing the art's lighting) is
/// beside the edge (blurred, +-`blur`); `patch`: the patches' size;
/// `below`: lower down, grown out of other stone (its candidates) instead,
/// faded into from the first row given to the second (stone that only
/// shows by the picture's top);
/// `relight`: then brought to the light it should have
/// ([`relight_canvas`]); `keep`: the picture's pixels left as they are (not matched, not drawn
/// over: a logo cut by the edge; [`super::list::NONE`] elsewhere); its pixels written into
/// the graphics ROM's empty end; `band`: rows (first, last + 1) that repeat
/// every so many columns (a trim's run of shapes), carried on so, over the
/// grown stone, faded into over `BAND_FADE` rows each end. Its blits (page 0's rows; each side an
/// underlay and its other banks' pixels).
fn grow_margins(w: &mut Wide, gfx: &mut [u8], palette: &[u16], src: &super::texlib::Image, keep: Option<&super::texlib::Image>, cand: &super::texlib::Image, light: &super::texlib::Image, key: u64, patch: usize, blur: i32, relight: bool, below: Option<(&super::texlib::Image, usize, usize)>, band: Option<(usize, usize, usize)>) -> Vec<frame::Blit> {
    use super::texlib::{quilt, Image};
    // Each side: the picture's KNOWN columns by the edge, then the
    // margin grown from them (and taken from the seam on, inside the
    // picture by up to OVER columns).
    const KNOWN: usize = 64;
    const OVER: usize = 10;
    let mw = w.margin;
    let mut made = vec![];
    for left in [true, false] {
        // (A patch wider than the margin: its edge inside a patch.)
        let mut canvas = Image::new(KNOWN + mw + 32, HEIGHT);
        for y in 0..HEIGHT {
            for i in 0..KNOWN {
                // (Outwards from the edge, left to right: the left side flipped.)
                let x = if left { i } else { WIDTH - KNOWN + i };
                let c = if left { KNOWN - 1 - i } else { i };
                let kept = keep.is_some_and(|k| k.at(x, y) != super::list::NONE);
                canvas.px[y * canvas.w + c] = if kept { super::list::NONE } else { src.at(x, y) };
            }
        }
        let from = if left { cand.flipped() } else { cand.clone() };
        let lit_from = if left { light.flipped() } else { light.clone() };
        // The light it should have: the picture reflected about the
        // edge (as the mirror showed it), blurred (+-blur), over its
        // holes too. (Canvas column c < KNOWN is `from`'s column
        // WIDTH - KNOWN + c; reflected, c is WIDTH + KNOWN - 1 - c.)
        let lum = |v: u16| -> Option<f32> {
            (v != super::list::NONE).then(|| {
                let k = palette[(v & 0x7fff) as usize];
                ((k >> 10 & 31) + (k >> 5 & 31) + (k & 31)) as f32
            })
        };
        // (Sums and counts of `from`'s light, as integral images.)
        let (fw, fh) = (WIDTH + 1, HEIGHT + 1);
        let (mut ls, mut ln) = (vec![0f32; fw * fh], vec![0f32; fw * fh]);
        for y in 0..HEIGHT {
            let (mut rs, mut rn) = (0f32, 0f32);
            for x in 0..WIDTH {
                if let Some(l) = lum(lit_from.at(x, y)) {
                    rs += l;
                    rn += 1.0;
                }
                ls[(y + 1) * fw + x + 1] = ls[y * fw + x + 1] + rs;
                ln[(y + 1) * fw + x + 1] = ln[y * fw + x + 1] + rn;
            }
        }
        let boxed = |v: &[f32], x0: usize, y0: usize, x1: usize, y1: usize| v[y1 * fw + x1] + v[y0 * fw + x0] - v[y0 * fw + x1] - v[y1 * fw + x0];
        let mut guide = vec![f32::NAN; canvas.w * HEIGHT];
        for y in 0..HEIGHT as i32 {
            let (y0, y1) = ((y - blur).max(0) as usize, (y + blur + 1).min(HEIGHT as i32) as usize);
            for c in KNOWN..canvas.w {
                let fc = WIDTH as i32 + KNOWN as i32 - 1 - c as i32;
                let (x0, x1) = ((fc - blur).max(0) as usize, (fc + blur + 1).clamp(0, WIDTH as i32) as usize);
                if x0 >= x1 {
                    continue;
                }
                let n = boxed(&ln, x0, y0, x1, y1);
                if n > 0.0 {
                    guide[y as usize * canvas.w + c] = boxed(&ls, x0, y0, x1, y1) / n;
                }
            }
        }
        if relight {
            // (Where a logo hides all the stone it is taken from: the light
            // from above it to below it, evenly, not left to chance.)
            for c in KNOWN..canvas.w {
                let cw = canvas.w;
                let known: Vec<usize> = (0..HEIGHT).filter(|&y| !guide[y * cw + c].is_nan()).collect();
                for pair in known.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    let (ga, gb) = (guide[a * cw + c], guide[b * cw + c]);
                    for y in a + 1..b {
                        guide[y * canvas.w + c] = ga + (gb - ga) * (y - a) as f32 / (b - a) as f32;
                    }
                }
            }
        }
        let light_w = if relight { RELIGHT_W } else { super::texlib::LIGHT };
        let before = canvas.clone();
        let art = canvas.clone();
        quilt(&from, &mut canvas, KNOWN, &guide, palette, key ^ left as u64, patch, light_w);
        if let Some((other, y0, y1)) = below {
            let other = if left { other.flipped() } else { other.clone() };
            let mut low = before;
            quilt(&other, &mut low, KNOWN, &guide, palette, key ^ left as u64 ^ 0x5bd1_e995, patch, light_w);
            // The fade: each pixel's colour between the two, as its nearest
            // in its palette bank. (A dither showed its dots.)
            let rgb = |v: u16| {
                let k = palette[(v & 0x7fff) as usize];
                [(k >> 10 & 31) as f32, (k >> 5 & 31) as f32, (k & 31) as f32]
            };
            let mut near: std::collections::HashMap<(u16, u16, u8), u16> = Default::default();
            for y in 0..HEIGHT {
                let t = if y <= y0 { 0.0 } else if y >= y1 { 1.0 } else { (y - y0) as f32 / (y1 - y0) as f32 };
                for c in 0..canvas.w {
                    let i = y * canvas.w + c;
                    let (a, b) = (canvas.px[i], low.px[i]);
                    if t == 0.0 || a == b || b == super::list::NONE {
                        continue;
                    }
                    if t == 1.0 || a == super::list::NONE {
                        canvas.px[i] = b;
                        continue;
                    }
                    let q = (t * 16.0).round() as u8;
                    canvas.px[i] = *near.entry((a, b, q)).or_insert_with(|| {
                        let (ca, cb) = (rgb(a), rgb(b));
                        let want: Vec<f32> = (0..3).map(|k| ca[k] + (cb[k] - ca[k]) * q as f32 / 16.0).collect();
                        let bank = if q < 8 { a & 0x7f00 } else { b & 0x7f00 };
                        (1..256u16)
                            .map(|j| bank | j)
                            .min_by(|&x, &z| {
                                let d = |c: u16| rgb(c).iter().zip(&want).map(|(p, q)| (p - q) * (p - q)).sum::<f32>();
                                d(x).total_cmp(&d(z))
                            })
                            .unwrap_or(a)
                    });
                }
            }
        }
        if relight {
            relight_canvas(&mut canvas, &guide, palette, KNOWN, 8);
        }
        if let Some((y0, y1, period)) = band {
            band_repeat(&mut canvas, src, palette, KNOWN, left, y0, y1, period);
        }
        if super::env_flag!("UMK3_NOSEAMMATCH").is_none() {
            seam_match(&mut canvas, &art, palette, KNOWN);
        }
        // The part to draw, in screen order, and its first game column.
        let cols = OVER + mw;
        let mut px = vec![super::list::NONE; cols * HEIGHT];
        for y in 0..HEIGHT {
            for i in 0..cols {
                let c = KNOWN - OVER + i;
                let o = if left { cols - 1 - i } else { i };
                // (Inside the picture: its kept pixels show through.)
                let x = if left { KNOWN - 1 - c } else { WIDTH - KNOWN + c };
                let kept = c < KNOWN && keep.is_some_and(|k| k.at(x, y) != super::list::NONE);
                px[y * cols + o] = if kept { super::list::NONE } else { canvas.at(c, y) };
            }
        }
        made.extend(margin_blits(w, gfx, palette, &px, cols, OVER, left));
    }
    made
}

/// A margin's pixels (`cols` wide, HEIGHT rows, screen order; reaching
/// `over` columns into the picture) as blits of texture written into the
/// graphics ROM's empty end.
fn margin_blits(w: &mut Wide, gfx: &mut [u8], palette: &[u16], px: &[u16], cols: usize, over: usize, left: bool) -> Vec<frame::Blit> {
    use draw::{BOTCLIP, COMMAND, HEIGHT as H, LEFTCLIP, OFFSETHI, OFFSETLO, PALETTE, RIGHTCLIP, TOPCLIP, WIDTH as W, XSTART};
    let mw = w.margin;
    let mut made = vec![];
    let x0 = if left { PAGE_X - mw as i32 } else { PAGE_X + WIDTH as i32 - over as i32 };
    // Its palette banks: the one most of it is in first, as an
    // underlay of the whole picture (the others' colours as their
    // nearest in it), then each other bank's own pixels over it.
    // (A blit for each bank alone left holes between them, which
    // vector mode's smoothed edges opened onto the erase colour;
    // the underlay alone lost shades its bank does not have.)
    let mut count = [0usize; 128];
    for &v in px.iter().filter(|&&v| v != super::list::NONE) {
        count[(v >> 8 & 0x7f) as usize] += 1;
    }
    let main = (0..128).max_by_key(|&k| count[k]).unwrap_or(0) as u16;
    let rgb = |v: u16| {
        let k = palette[(v & 0x7fff) as usize];
        [(k >> 10 & 31) as i32, (k >> 5 & 31) as i32, (k & 31) as i32]
    };
    let mut near: std::collections::HashMap<u16, u16> = Default::default();
    let under: Vec<u16> = px
        .iter()
        .map(|&v| {
            if v == super::list::NONE || v >> 8 & 0x7f == main {
                return v;
            }
            let want = rgb(v);
            *near.entry(v).or_insert_with(|| {
                (1..256u16).map(|i| main << 8 | i).min_by_key(|&c| (0..3).map(|k| (rgb(c)[k] - want[k]).pow(2)).sum::<i32>()).unwrap_or(main << 8)
            })
        })
        .collect();
    let mut layers = vec![(main, under)];
    for k in (0..128u16).filter(|&k| k != main && count[k as usize] > 0) {
        layers.push((k, px.iter().map(|&v| if v != super::list::NONE && v >> 8 & 0x7f == k { v } else { super::list::NONE }).collect()));
    }
    for (bank, layer) in layers {
        let size = cols * HEIGHT;
        if w.tex_next + size > TEX_END {
            w.tex_next = TEX_BASE;
        }
        let at = w.tex_next;
        w.tex_next += size;
        for (k, &v) in layer.iter().enumerate() {
            gfx[at + k] = if v != super::list::NONE { v as u8 } else { 0 };
        }
        let mut b: frame::Blit = [0; 18];
        let bits = (at * 8) as u32;
        b[COMMAND] = 0x8002;
        (b[OFFSETLO], b[OFFSETHI]) = (bits as u16, (bits >> 16) as u16);
        b[XSTART] = (x0 & 0x3ff) as u16;
        (b[W], b[H]) = (cols as u16, HEIGHT as u16);
        b[PALETTE] = bank << 8 | bank;
        (b[10], b[11]) = (0x100, 0x100);
        (b[TOPCLIP], b[BOTCLIP]) = (0, HEIGHT as u16 - 1);
        let (c0, c1) = if left { (x0, PAGE_X - 1 + over as i32) } else { (x0, x0 + cols as i32 - 1) };
        (b[LEFTCLIP], b[RIGHTCLIP]) = (clip_col(c0, true).unwrap_or(0), clip_col(c1, false).unwrap_or(0x3ff));
        made.push(b);
    }
    made
}

/// How many rows a [`band_repeat`] fades in over, each end.
const BAND_FADE: usize = 4;

/// `canvas`'s margin (as [`grow_margins`] lays it) in rows `y0..y1` made
/// the art's same rows `period` columns (or a multiple) back in from the
/// edge: a trim's shapes carried on in step. Each end faded into from the
/// grown stone over [`BAND_FADE`] rows (each colour the nearest in its
/// bank); the art's holes left grown.
fn band_repeat(canvas: &mut super::texlib::Image, src: &super::texlib::Image, palette: &[u16], known: usize, left: bool, y0: usize, y1: usize, period: usize) {
    let none = super::list::NONE;
    let rgb = |v: u16| {
        let k = palette[(v & 0x7fff) as usize];
        [(k >> 10 & 31) as f32, (k >> 5 & 31) as f32, (k & 31) as f32]
    };
    let mut near: std::collections::HashMap<(u16, u16, u8), u16> = Default::default();
    for y in y0..y1.min(HEIGHT) {
        let into = (y - y0 + 1).min(y1 - y) as f32 / (BAND_FADE + 1) as f32;
        let t = into.min(1.0);
        for c in known..canvas.w {
            let mut x = if left { known as i32 - 1 - c as i32 } else { (WIDTH - known + c) as i32 };
            while x < 0 {
                x += period as i32;
            }
            while x >= WIDTH as i32 {
                x -= period as i32;
            }
            let b = src.at(x as usize, y);
            let i = y * canvas.w + c;
            let a = canvas.px[i];
            if b == none {
                continue;
            }
            if t >= 1.0 || a == none {
                canvas.px[i] = b;
                continue;
            }
            let q = (t * 16.0).round() as u8;
            canvas.px[i] = *near.entry((a, b, q)).or_insert_with(|| {
                let (ca, cb) = (rgb(a), rgb(b));
                let want: Vec<f32> = (0..3).map(|k| ca[k] + (cb[k] - ca[k]) * q as f32 / 16.0).collect();
                let bank = if q < 8 { a & 0x7f00 } else { b & 0x7f00 };
                (1..256u16)
                    .map(|j| bank | j)
                    .min_by(|&x, &z| {
                        let d = |c: u16| rgb(c).iter().zip(&want).map(|(p, q)| (p - q) * (p - q)).sum::<f32>();
                        d(x).total_cmp(&d(z))
                    })
                    .unwrap_or(a)
            });
        }
    }
}

/// A grown margin's colour matched to the art's where they meet: each
/// row's mean colour (per channel, over `SEAM_ROWS` rows round it) in the
/// art's last `SEAM_COLS` columns before the edge against the margin's
/// first, and the margin's pixels (and the quilt's over the art) scaled
/// by their ratio, fully at the edge and less out to `SEAM_RAMP` columns,
/// each colour the nearest in its bank. (The quilt matches the art's
/// texture at the seam, not its light: a line showed down the edge.)
/// `canvas` and `art` as [`grow_margins`] lays them: the art's columns to
/// `known`, then the margin's.
fn seam_match(canvas: &mut super::texlib::Image, art: &super::texlib::Image, palette: &[u16], known: usize) {
    const SEAM_COLS: usize = 6;
    const SEAM_ROWS: i32 = 6;
    const SEAM_RAMP: usize = 24;
    let none = super::list::NONE;
    let rgb = |v: u16| {
        let k = palette[(v & 0x7fff) as usize];
        [(k >> 10 & 31) as f32, (k >> 5 & 31) as f32, (k & 31) as f32]
    };
    let w = canvas.w;
    let mean = |img: &super::texlib::Image, cols: std::ops::Range<usize>, y: i32| {
        let (mut s, mut n) = ([0f32; 3], 0f32);
        for yy in (y - SEAM_ROWS).max(0)..(y + SEAM_ROWS + 1).min(HEIGHT as i32) {
            for c in cols.clone() {
                let v = img.at(c, yy as usize);
                if v != none {
                    let k = rgb(v);
                    (0..3).for_each(|i| s[i] += k[i]);
                    n += 1.0;
                }
            }
        }
        (n >= 4.0).then(|| s.map(|v| v / n))
    };
    let ratios: Vec<Option<[f32; 3]>> = (0..HEIGHT as i32)
        .map(|y| {
            let (a, m) = (mean(art, known - SEAM_COLS..known, y)?, mean(canvas, known..known + SEAM_COLS, y)?);
            Some([0, 1, 2].map(|i| if m[i] > 0.5 { (a[i] / m[i]).clamp(0.5, 2.0) } else { 1.0 }))
        })
        .collect();
    let mut near: std::collections::HashMap<(u16, [u16; 3]), u16> = Default::default();
    for y in 0..HEIGHT {
        let Some(r) = ratios[y] else { continue };
        for c in 0..w.min(known + SEAM_RAMP) {
            let i = y * w + c;
            let v = canvas.px[i];
            // (The art's own pixels stay.)
            if v == none || (c < known && v == art.px[i]) {
                continue;
            }
            let t = if c < known { 1.0 } else { 1.0 - (c - known) as f32 / SEAM_RAMP as f32 };
            let f = r.map(|x| 1.0 + (x - 1.0) * t);
            let q = f.map(|x| (x * 64.0).round() as u16);
            if q == [64; 3] {
                continue;
            }
            canvas.px[i] = *near.entry((v, q)).or_insert_with(|| {
                let k = rgb(v);
                let want = [0, 1, 2].map(|j| (k[j] * q[j] as f32 / 64.0).min(31.0));
                let bank = v & 0x7f00;
                (1..256u16)
                    .map(|j| bank | j)
                    .min_by(|&a, &b| {
                        let d = |c: u16| rgb(c).iter().zip(&want).map(|(x, y)| (x - y) * (x - y)).sum::<f32>();
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap_or(v)
            });
        }
    }
}

/// The fighter select's margins from the texture library
/// ([`super::texlib`]): marble grown outwards from each edge of the 4:3
/// picture out of the picture's own marble, in place of the mirrored
/// marble and its fills (the art has nothing behind the portraits, and
/// it is lit from the top, so any mirror showed a hole, a repeat or an
/// edge somewhere). Made once for each art (and margin) and kept: its
/// pixels written into the graphics ROM's empty end, drawn by blits like
/// any other (one for each palette bank the marble uses: its pieces
/// use three), after the marble and before the portraits.
fn select_texture(w: &mut Wide, gfx: &mut [u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    use draw::{BOTCLIP, COMMAND, HEIGHT as H, LEFTCLIP, OFFSETHI, OFFSETLO, PALETTE, RIGHTCLIP, TOPCLIP, WIDTH as W, XSTART, YSTART};
    use super::texlib::Image;
    let (blits, tags) = out;
    if blits.iter().filter(|b| (b[W], b[H]) == PORTRAIT).count() < 20 || w.margin == 0 {
        return;
    }
    // (Not an object's part: a fighter beside the grid is that wide in some
    // poses, an arm out as he is picked; taken for marble, the texture went
    // over the fighters' parts in the margins drawn before it, and was made
    // again with him in it.)
    let marble = |b: &frame::Blit, t: u64| t as u32 == 0 && b[W] >= 0x80 && b[COMMAND] & 0x0f != 0x0c;
    // The art: its pieces on the first page drawn.
    let Some(page0) = blits.iter().zip(tags.iter()).find(|(b, &t)| marble(b, t)).map(|(b, _)| b[YSTART] & 0x100) else { return };
    let pieces: Vec<frame::Blit> = blits.iter().zip(tags.iter()).filter(|(b, &t)| marble(b, t) && b[YSTART] & 0x100 == page0).map(|(b, _)| *b).collect();
    let mut key: u64 = 0xcbf2_9ce4_8422_2325 ^ w.margin as u64;
    for b in &pieces {
        for v in [b[OFFSETLO], b[OFFSETHI], b[XSTART], b[YSTART] & 0xff, b[W], b[H], b[COMMAND], b[PALETTE]] {
            key = (key ^ v as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    if !w.tex.iter().any(|t| t.0 == key) {
        // (No clock in the browser: only when asked for.)
        let t0 = std::env::var_os("UMK3_TEXDBG").map(|_| std::time::Instant::now());
        // The 4:3 picture's marble, drawn as the game draws it.
        let mut buf = vec![super::list::NONE; 1024 * 512];
        for b in &pieces {
            let mut r = *b;
            r[YSTART] &= 0xff | 0xfe00;
            (r[TOPCLIP], r[BOTCLIP]) = (0, HEIGHT as u16 - 1);
            (r[LEFTCLIP], r[RIGHTCLIP]) = (PAGE_X as u16, (PAGE_X + WIDTH as i32 - 1) as u16);
            r[COMMAND] |= 0x8000;
            draw::execute_to(&r, gfx, &mut buf, 1024);
        }
        let mut src = Image::new(WIDTH, HEIGHT);
        for y in 0..HEIGHT {
            src.px[y * WIDTH..][..WIDTH].copy_from_slice(&buf[y * 1024 + PAGE_X as usize..][..WIDTH]);
        }
        // Not while it is faded out (nothing to match by): the mirror's
        // margins until then.
        if !lit(&src, palette) {
            return;
        }
        let made = grow_margins(w, gfx, palette, &src, None, &src, &src, key, 20, 20, false, None, None);
        // UMK3_TEXDBG=1: how long it took (stderr).
        if let Some(t0) = t0 {
            eprintln!("texture made: {} blits, {:?}", made.len(), t0.elapsed());
        }
        tex_keep(w, key, made);
    }
    let Some((_, made)) = w.tex.iter().find(|t| t.0 == key) else { return };
    // The mirrored marble and its fills go; the texture after each page's
    // last marble piece.
    let keep: Vec<bool> = tags.iter().map(|&t| t & 0xC000_0000 == 0).collect();
    let mut k = keep.iter();
    blits.retain(|_| *k.next().unwrap());
    let mut k = keep.iter();
    tags.retain(|_| *k.next().unwrap());
    let mut k = keep.iter();
    motion.retain(|_| *k.next().unwrap());
    for page in [0x100u16, 0] {
        let Some(at) = blits.iter().zip(tags.iter()).rposition(|(b, &t)| marble(b, t) && b[YSTART] & 0x100 == page) else { continue };
        for (n, m) in made.iter().enumerate() {
            let mut b = *m;
            b[YSTART] |= page;
            b[TOPCLIP] |= page;
            b[BOTCLIP] |= page;
            blits.insert(at + 1 + n, b);
            tags.insert(at + 1 + n, 0x2400_0000 | (page as u64) << 12 | n as u64);
            motion.insert(at + 1 + n, None);
        }
    }
}

/// The mode select's margins from the texture library: stone grown from
/// each edge of the wall out of its plain stone (not its boxes), in place
/// of [`mode_margins`]' strips.
fn mode_texture(w: &mut Wide, gfx: &mut [u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    let wall = WallArt { pieces: &MODE_ROWS, boxes: &MODE_BOXES, solid: &[], unlike: &[], unlike_fade: None, ground: &[], seed: 0x9e37_79b9_7f4a_7c15, tag: 0x2500_0000, patch: 16, blur: 24, relight: false, grid: None, round: false, spot: false, band: None, name: "mode" };
    wall_texture(w, gfx, palette, out, motion, &wall);
}

/// The continue screen's margins from the texture library: stone grown
/// from each edge of its wall out of its plain stone (not its logo nor
/// its boxes), in place of the mirror's (which showed the logo's letters
/// backwards).
fn cont_texture(w: &mut Wide, gfx: &mut [u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    let wall = WallArt { pieces: &CONT_WALL, boxes: &CONT_BOXES, solid: &CONT_LOGO, unlike: &CONT_PALE, unlike_fade: Some((16, 64)), ground: &[], seed: 0x6a09_e667_f3bc_c908, tag: 0x2600_0000, patch: 16, blur: 24, relight: true, grid: None, round: false, spot: false, band: Some(CONT_RIDGE), name: "cont" };
    wall_texture(w, gfx, palette, out, motion, &wall);
}

/// The bios' backdrop's margins from the texture library: fire and ground
/// grown from each edge out of the art's plain fire and ground (not its
/// portal nor its bridge), in place of the mirror's (which showed a second
/// bridge and portal, back to back with the first).
fn bio_texture(w: &mut Wide, gfx: &mut [u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    let wall = WallArt { pieces: &BIO_ART, boxes: &[], solid: &BIO_SOLID, unlike: &[], unlike_fade: None, ground: &[BIO_ART[4].0], seed: 0xbb67_ae85_84ca_a73b, tag: 0x2700_0000, patch: 16, blur: 24, relight: false, grid: Some(BIO_GRID), round: false, spot: false, band: None, name: "bio" };
    wall_texture(w, gfx, palette, out, motion, &wall);
}

/// The Portal stage's sky (stage 10h, its layer that does not scroll):
/// the bios' backdrop's sky in its own colours, and its swirl. Margins
/// from its clouds round the swirl, in place of the mirror's halves of
/// a second swirl. (Not while the bios' backdrop is up: it is that, with
/// its ground.)
fn portal_texture(w: &mut Wide, gfx: &mut [u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    let bio = out.0.iter().any(|b| (b[draw::OFFSETLO] as u32 | (b[draw::OFFSETHI] as u32) << 16) == BIO_ART[4].0);
    if bio {
        return;
    }
    let wall = WallArt { pieces: &BIO_ART[..4], boxes: &[], solid: &PORTAL_SOLID, unlike: &[], unlike_fade: None, ground: &[], seed: 0x3c6e_f372_fe94_f82b, tag: 0x2800_0000, patch: 16, blur: 24, relight: false, grid: Some(PORTAL_GRID), round: false, spot: false, band: None, name: "portal" };
    wall_texture(w, gfx, palette, out, motion, &wall);
}

/// The Portal's swirl's dark middle (columns and rows of the sky; its
/// arms are taken for clouds).
const PORTAL_SOLID: [(i32, i32, i32, i32); 1] = [(90, 0, 310, 215)];
/// Its blocks: from any of its rows, lit as the mirror had them (its
/// clouds are pale, its swirl's arms dark; by match alone the margins
/// were all pale).
const PORTAL_GRID: (i32, i32, i32, i32, i64) = (28, 28, 10, 256, 16);

/// The VS screen's and the winning streaks' backdrop (brushed metal, a
/// spotlight in its middle; one picture drawn twice, its right half
/// flipped): margins from its dark sides, lit as its edges are, in place
/// of the mirror's (a spotlight each side again).
fn vs_texture(w: &mut Wide, gfx: &mut [u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    let wall = WallArt { pieces: &VS_ART, boxes: &[], solid: &[], unlike: &[], unlike_fade: None, ground: &[], seed: 0xa54f_f53a_5f1d_36f1, tag: 0x2900_0000, patch: 16, blur: 24, relight: false, grid: None, round: false, spot: true, band: None, name: "vs" };
    wall_texture(w, gfx, palette, out, motion, &wall);
}

/// How far out [`outline`]'s quarter ellipse ends, of the margin (the
/// spotlight's pool: 0.85 seemed too wide, 0.15 too tight).
const ROUND_END: f32 = 0.45;

/// The art's outline (where its holes end going down) carried on into a
/// margin as a quarter ellipse: from where it meets the page's edge, at
/// its slope there, down to the bottom row, upright there, `ROUND_END` of
/// the margin out. Its top row at `d` columns out from the page's edge
/// (infinite past its end).
fn outline(src: &super::texlib::Image, left: bool, margin: usize) -> impl Fn(f32) -> f32 {
    const SLOPE_COLS: usize = 16;
    let none = super::list::NONE;
    let top = |x: usize| (0..HEIGHT).find(|&y| src.at(x, y) != none).unwrap_or(0) as f32;
    let (edge, inner) = if left { (0, SLOPE_COLS) } else { (WIDTH - 1, WIDTH - 1 - SLOPE_COLS) };
    let (y0, bottom) = (top(edge), HEIGHT as f32);
    let want = ((y0 - top(inner)) / SLOPE_COLS as f32).max(0.0);
    let end = (margin as f32 * ROUND_END).max(1.0);
    // The ellipse: centre (c, bottom) with c <= 0 (in the page), radii
    // (end - c, ry) through (0, y0); its slope at 0 grows as c goes in:
    // c picked (halving) for the outline's slope.
    let shape = |c: f32| {
        let rx = end - c;
        let ry = (bottom - y0) / (1.0 - (c / rx) * (c / rx)).max(1e-6).sqrt();
        let slope = -c * ry * ry / (rx * rx * (bottom - y0).max(1e-3));
        (rx, ry, slope)
    };
    let (mut lo, mut hi) = (-4.0 * HEIGHT as f32, 0.0f32);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if shape(mid).1.is_finite() && shape(mid).2 > want {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let c = (lo + hi) / 2.0;
    let (rx, ry, _) = shape(c);
    move |d: f32| {
        let u = (d - c) / rx;
        if u >= 1.0 { f32::INFINITY } else { bottom - ry * (1.0 - u * u).sqrt() }
    }
}

/// [`outline`]'s margin cleared outside it (`px` as [`grid_made`] lays a
/// margin: `sw` columns, `o` of them over the page, its holes kept).
fn round_off(px: &mut [u16], sw: usize, o: usize, left: bool, src: &super::texlib::Image, margin: usize) {
    let none = super::list::NONE;
    let top = outline(src, left, margin);
    for i in 0..sw {
        // Columns out from the page's edge (1: the first outside it).
        let d = if left { sw as i32 - o as i32 - i as i32 } else { i as i32 - o as i32 + 1 };
        if d < 1 {
            // (Over the page: its own holes kept.)
            let x = if left { i - (sw - o) } else { WIDTH - o + i };
            for y in 0..HEIGHT {
                if src.at(x, y) == none {
                    px[y * sw + i] = none;
                }
            }
            continue;
        }
        let y_top = top(d as f32);
        for y in 0..HEIGHT {
            if (y as f32) < y_top {
                px[y * sw + i] = none;
            }
        }
    }
}

/// Its pictures and the rows they start at.
const VS_ART: [(u32, u16); 2] = [(0x07DF_F5F0, 7), (0x07DE_5790, 124)];

/// A wall's margins as a spotlight's pool carried on: the art mirrored
/// about an axis `SPOT_CUT` columns in from the page's edge (its edge
/// columns covered: no fold at the seam), each pixel's light made the
/// spotlight's (the art's light by the axis on its row, falling off as a
/// pool does, to nothing where [`outline`] ends, over `FEATHER` rows
/// below it) by its colour scaled to the nearest in its bank. Its texture
/// stays (brushed streaks, mirrored, look the same), its light does not
/// come back up as the mirror's did (a second spotlight).
fn spot_made(w: &mut Wide, gfx: &mut [u8], palette: &[u16], src: &super::texlib::Image) -> Vec<frame::Blit> {
    const SPOT_CUT: usize = 6;
    const FEATHER: f32 = 16.0;
    const BLUR: i32 = 6;
    let none = super::list::NONE;
    let m = w.margin;
    let sw = m + SPOT_CUT;
    let rgb = |v: u16| {
        let k = palette[(v & 0x7fff) as usize];
        [(k >> 10 & 31) as f32, (k >> 5 & 31) as f32, (k & 31) as f32]
    };
    let lum = |v: u16| rgb(v).iter().sum::<f32>();
    // The art's light (blurred) round a point.
    let light = |x: i32, y: i32| {
        let (mut sum, mut n) = (0.0, 0.0);
        for yy in (y - 2).max(0)..(y + 3).min(HEIGHT as i32) {
            for xx in (x - BLUR).max(0)..(x + BLUR + 1).min(WIDTH as i32) {
                let v = src.at(xx as usize, yy as usize);
                if v != none {
                    sum += lum(v);
                    n += 1.0;
                }
            }
        }
        if n > 0.0 { sum / n } else { 0.0 }
    };
    let mut near: std::collections::HashMap<(u16, u32), u16> = Default::default();
    let mut scaled = |v: u16, q: u32| {
        *near.entry((v, q)).or_insert_with(|| {
            let want = rgb(v).map(|c| c * q as f32 / 32.0);
            let bank = v & 0x7f00;
            (1..256u16)
                .map(|i| bank | i)
                .min_by(|&a, &b| {
                    let d = |c: u16| rgb(c).iter().zip(&want).map(|(x, y)| (x - y) * (x - y)).sum::<f32>();
                    d(a).total_cmp(&d(b))
                })
                .unwrap_or(v)
        })
    };
    let mut made = vec![];
    for left in [true, false] {
        let top = outline(src, left, m);
        let end = (m as f32 * ROUND_END).max(1.0);
        let col = |c: usize| if left { c } else { WIDTH - 1 - c };
        let mut px = vec![none; sw * HEIGHT];
        for y in 0..HEIGHT {
            let at_axis = light(col(SPOT_CUT) as i32, y as i32);
            for i in 0..sw {
                // Out from the axis (1: its first column), and from the page's edge.
                let p = if left { sw - i } else { i + 1 };
                let d = p as f32 - SPOT_CUT as f32;
                let sx = (SPOT_CUT + p - 1).min(WIDTH - 1);
                let v = src.at(col(sx), y);
                let y_top = if d >= 1.0 { top(d) } else { 0.0 };
                // (Over the page: where it has holes, none.)
                let hole = d < 1.0 && src.at(col(SPOT_CUT - p), y) == none;
                if v == none || hole || (y as f32) < y_top {
                    continue;
                }
                // The pool: full at the axis, nothing at the outline's end,
                // and nothing at the outline, full FEATHER rows below.
                let t = (p as f32 / (end + SPOT_CUT as f32)).min(1.0);
                let fall = 1.0 - t * t * (3.0 - 2.0 * t);
                let feather = if d >= 1.0 { ((y as f32 - y_top) / FEATHER).clamp(0.0, 1.0) } else { 1.0 };
                let here = light(col(sx) as i32, y as i32);
                let ratio = if here > 0.0 { (at_axis * fall * feather / here).min(1.0) } else { 0.0 };
                let q = (ratio * 32.0).round() as u32;
                px[y * sw + i] = if q >= 32 { v } else if q == 0 { none } else { scaled(v, q) };
            }
        }
        made.extend(margin_blits(w, gfx, palette, &px, sw, SPOT_CUT, left));
    }
    made
}

/// The bios' blocks: across, down, overlap.
const BIO_GRID: (i32, i32, i32, i32, i64) = (28, 28, 10, 60, 16);
/// Of how many best-matching sources each block is picked.
const BIO_CHOOSE: usize = 4;

/// A backdrop's margins laid as the title's ([`super::still::grid_margins`]),
/// its scene kept: sky above, a bridge's ground (`ground`: where its
/// pictures are) below an edge that runs on outwards at its slope. The
/// edge: the ground's top row in each of the art's outer `EDGE_COLS`
/// columns, a line fitted to it each side. Blocks across the edge are cut
/// from by it there, moved up or down so its edge lies on the line's; the
/// sky's from sky, the ground's from ground, anywhere clear of `solid` and
/// holes within the grid's rows of their own (no ground: all sky). Each
/// picked of the best matching (by `key`), the way round its side's art
/// is (none mirrors another).
fn grid_made(w: &mut Wide, gfx: &mut [u8], palette: &[u16], src: &super::texlib::Image, ground: &[bool], solid: &[(i32, i32, i32, i32)], key: u64, (cw, ch, o, sky_rows, light): (i32, i32, i32, i32, i64), round: bool) -> Vec<frame::Blit> {
    const EDGE_COLS: i32 = 64;
    const CANDS: usize = 300;
    let (pw, ph) = (cw + o, ch + o);
    let (wd, ht) = (WIDTH as i32, HEIGHT as i32);
    let none = super::list::NONE;
    // Each column's ground's top row.
    let tops: Vec<Option<i32>> = (0..wd).map(|x| (0..ht).find(|&y| ground[(y * wd + x) as usize])).collect();
    let edge_at = |x: i32| tops[x as usize];
    // Least squares, again without points more than 8 rows off.
    let fit = |cols: std::ops::Range<i32>| -> Option<(f32, f32)> {
        let pts: Vec<(f32, f32)> = cols.filter_map(|x| edge_at(x).map(|y| (x as f32, y as f32))).collect();
        let lsq = |p: &[(f32, f32)]| {
            let n = p.len() as f32;
            let (sx, sy) = p.iter().fold((0.0, 0.0), |a, q| (a.0 + q.0, a.1 + q.1));
            let (mx, my) = (sx / n, sy / n);
            let (sxy, sxx) = p.iter().fold((0.0, 0.0), |a, q| (a.0 + (q.0 - mx) * (q.1 - my), a.1 + (q.0 - mx) * (q.0 - mx)));
            let k = if sxx > 0.0 { sxy / sxx } else { 0.0 };
            (k, my - k * mx)
        };
        if pts.len() < EDGE_COLS as usize / 3 {
            return None;
        }
        let (k, c) = lsq(&pts);
        let near: Vec<(f32, f32)> = pts.iter().copied().filter(|q| (q.1 - (k * q.0 + c)).abs() <= 8.0).collect();
        Some(if near.len() >= pts.len() / 2 { lsq(&near) } else { (k, c) })
    };
    let lines = [fit(0..EDGE_COLS), fit(wd - EDGE_COLS..wd)];
    // The edge's row at a column (of the page; outside it too), by its side's line.
    let edge = |x: i32| -> Option<i32> {
        let l = lines[if 2 * x < wd { 0 } else { 1 }]?;
        Some((l.0 * x as f32 + l.1).round() as i32)
    };
    let m = w.margin as i32;
    // Its holes, as an integral image (a block's checked at once).
    let iw = WIDTH + 1;
    let mut holes = vec![0u32; iw * (HEIGHT + 1)];
    for y in 0..HEIGHT {
        let mut run = 0;
        for x in 0..WIDTH {
            run += (src.at(x, y) == none) as u32;
            holes[(y + 1) * iw + x + 1] = holes[y * iw + x + 1] + run;
        }
    }
    let mix = |k: i32| {
        let mut h = key ^ (k as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h ^= h >> 29;
        h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h ^ h >> 32
    };
    let pick = |k: i32, side: usize, _col: i32, _row: i32, x0: i32, y0: i32| {
        let (ya, yb) = (y0.max(0), (y0 + ph).min(ht));
        // Source rows sy + (ya - y0) .. sy + (yb - y0), all clear.
        let clear = |sx: i32, sy: i32| {
            let (ra, rb) = (sy + ya - y0, sy + yb - y0);
            ra >= 0
                && rb <= ht
                && solid.iter().all(|&(x0, y0, x1, y1)| sx + pw <= x0 || sx > x1 || rb <= y0 || ra > y1)
                && {
                    let (x0, x1, y0, y1) = (sx as usize, (sx + pw) as usize, ra as usize, rb as usize);
                    holes[y1 * iw + x1] + holes[y0 * iw + x0] - holes[y0 * iw + x1] - holes[y1 * iw + x0] == 0
                }
        };
        // (Way round: flipped when from the art's right half, as the right
        // margin is laid mirrored.)
        let way = |sx: i32| 2 * sx + pw > wd;
        // The block's middle column in the page's columns, and the edge's row there.
        let out = m - (x0 + pw / 2);
        let px = if side == 0 { -out } else { wd - 1 + out };
        let mut cands = vec![];
        match edge(px) {
            Some(tb) if y0 + ph > tb - 2 * ch && y0 < tb + ch => {
                // Across the edge (or near it): from the outer columns, moved
                // so the edge lies on the line.
                for sx in (0..=EDGE_COLS - pw).chain(wd - EDGE_COLS..=wd - pw).step_by(2) {
                    let Some(sb) = edge(sx + pw / 2) else { continue };
                    let sy = y0 - (tb - sb);
                    if clear(sx, sy) {
                        cands.push((sx, sy, way(sx)));
                    }
                }
            }
            tb => {
                // Sky (above the edge) from fire above its edge; ground below
                // from ground below it.
                let sky = tb.is_none_or(|tb| y0 < tb);
                for sx in (0..=wd - pw).step_by(4) {
                    for sy in (y0 - sky_rows..=y0 + sky_rows).step_by(6) {
                        let (ra, rb) = (sy + ya - y0, sy + yb - y0);
                        let ok = match (edge_at(sx), edge_at(sx + pw - 1)) {
                            (Some(e0), Some(e1)) => if sky { rb <= e0.min(e1) - 4 } else { ra >= e0.max(e1) + 4 },
                            _ => sky,
                        };
                        if ok && clear(sx, sy) {
                            cands.push((sx, sy, way(sx)));
                        }
                    }
                }
            }
        }
        if cands.is_empty() {
            return vec![(0, y0.clamp(0, ht - ph), mix(k) & 1 == 1)];
        }
        // (At most CANDS of them, evenly through, for the time.)
        if cands.len() > CANDS {
            let step = cands.len() as f32 / CANDS as f32;
            let at = (mix(k) % 1000) as f32 / 1000.0 * step;
            cands = (0..CANDS).map(|i| cands[((at + i as f32 * step) as usize).min(cands.len() - 1)]).collect();
        }
        cands
    };
    let mut made = vec![];
    let grid = super::still::Grid { cw, ch, o, pick: &pick, choose: BIO_CHOOSE, light };
    let sides = super::still::grid_margins(&src.px, palette, w.margin, &grid);
    for (n, (_, _, mut s)) in sides.into_iter().enumerate() {
        // Solid through its columns over the page (the page's own pixels
        // where it won), so it ends in a straight line over the same
        // pixels: vector mode traced its ragged seam as an outline.
        let sw = s.w as usize;
        if round {
            round_off(&mut s.px, sw, o as usize, n == 0, src, w.margin);
        }
        for y in 0..HEIGHT {
            for i in 0..o as usize {
                let (c, px) = if n == 0 { (sw - o as usize + i, i) } else { (i, WIDTH - o as usize + i) };
                if s.px[y * sw + c] == none {
                    s.px[y * sw + c] = src.at(px, y);
                }
            }
        }
        // Each pixel in the bank most of its row's pixels about it are in
        // (its colour the nearest in it): solid runs, not specks of other
        // banks drawn over the main one, which left shapes with holes that
        // vector mode traced as outlined blobs.
        const RUN: usize = 12;
        let rgb = |v: u16| {
            let k = palette[(v & 0x7fff) as usize];
            [(k >> 10 & 31) as i32, (k >> 5 & 31) as i32, (k & 31) as i32]
        };
        let mut near: std::collections::HashMap<(u16, u16), u16> = Default::default();
        for y in 0..HEIGHT {
            let row: Vec<u16> = s.px[y * sw..][..sw].to_vec();
            // The row's banks, and their counts as prefix sums.
            let mut banks: Vec<u16> = vec![];
            for &v in row.iter().filter(|&&v| v != none) {
                if !banks.contains(&(v >> 8 & 0x7f)) {
                    banks.push(v >> 8 & 0x7f);
                }
            }
            if banks.len() < 2 {
                continue;
            }
            let sums: Vec<Vec<u32>> = banks
                .iter()
                .map(|&k| {
                    let mut p = vec![0u32; sw + 1];
                    for x in 0..sw {
                        p[x + 1] = p[x] + (row[x] != none && row[x] >> 8 & 0x7f == k) as u32;
                    }
                    p
                })
                .collect();
            for x in 0..sw {
                let v = row[x];
                if v == none {
                    continue;
                }
                let (lo, hi) = (x.saturating_sub(RUN), (x + RUN + 1).min(sw));
                let own = v >> 8 & 0x7f;
                let bank = (0..banks.len()).max_by_key(|&i| (sums[i][hi] - sums[i][lo], banks[i] == own)).map_or(own, |i| banks[i]);
                if own == bank {
                    continue;
                }
                let want = rgb(v);
                s.px[y * sw + x] = *near.entry((v, bank)).or_insert_with(|| {
                    (1..256u16).map(|i| bank << 8 | i).min_by_key(|&c| (0..3).map(|k| (rgb(c)[k] - want[k]).pow(2)).sum::<i32>()).unwrap_or(bank << 8)
                });
            }
        }
        made.extend(margin_blits(w, gfx, palette, &s.px, sw, o as usize, n == 0));
    }
    made
}

/// The bios' backdrop: its pictures (graphics ROM addresses) and the rows
/// they start at; the ground (row 155) is drawn twice, once flipped.
const BIO_ART: [(u32, u16); 10] = [
    (0x07F0_EEF4, 0),
    (0x07F8_6568, 0),
    (0x07F3_345C, 128),
    (0x07FA_80E8, 128),
    (0x07FC_B7F8, 155),
    (0x07FE_3040, 128),
    (0x07FE_598C, 135),
    (0x07FE_6656, 143),
    (0x07FE_799E, 131),
    (0x07FE_8AD0, 128),
];
/// Its portal and its bridge (columns and rows of the 4:3 picture).
const BIO_SOLID: [(i32, i32, i32, i32); 6] = [
    (75, 0, 330, 185),
    (100, 125, 150, 220),
    (148, 130, 178, 190),
    (170, 138, 232, 175),
    (236, 126, 268, 198),
    (290, 124, 348, 244),
];

/// A wall of stone the texture library grows margins for ([`wall_texture`]).
struct WallArt<'a> {
    /// Its pictures, by their graphics ROM addresses (all of them on
    /// screen: it), and the row of the wall each starts at (its rows move
    /// apart as it slides in).
    pieces: &'a [(u32, u16)],
    /// Its recessed boxes (columns and rows within the wall, inclusive,
    /// bevels and all): their plain middles used, not their edges, nor
    /// for its light (shaded darker).
    boxes: &'a [(i32, i32, i32, i32)],
    /// Parts not stone at all (a logo).
    solid: &'a [(i32, i32, i32, i32)],
    /// Stone unlike the rest, copied only by the margins' top, faded out
    /// from the first row given to the second (where it ended at once,
    /// the margins showed a line).
    unlike: &'a [(i32, i32, i32, i32)],
    unlike_fade: Option<(usize, usize)>,
    /// Its ground's pictures (by address): where they are is ground.
    ground: &'a [u32],
    seed: u64,
    /// Its blits' tags (with the page and their number).
    tag: u64,
    patch: usize,
    blur: i32,
    /// Its margins brought to the light they should have after (where
    /// its bright stone is only in a corner).
    relight: bool,
    /// Its margins laid as the title's are ([`super::still::grid_margins`]:
    /// blocks across, down, their overlap, how many rows up or down from
    /// their own their sources may be, and the weight of the mirror's light), from the art clear of
    /// `solid` ([`grid_made`]), in place of grown.
    grid: Option<(i32, i32, i32, i32, i64)>,
    /// Its outline (where its holes start, going down its edge columns)
    /// rounded off in the margins ([`round_off`]): a spotlight's pool.
    round: bool,
    /// Its margins a spotlight's pool carried on ([`spot_made`]).
    spot: bool,
    /// Rows repeating every so many columns, carried on so ([`grow_margins`]'s `band`).
    band: Option<(usize, usize, usize)>,
    name: &'static str,
}

/// A wall's margins from the texture library: grown from each edge of
/// the wall out of its plain stone, made once (for where it is within
/// itself) and kept, drawn after the wall in place of the wide pass's
/// copies of it.
fn wall_texture(w: &mut Wide, gfx: &mut [u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>, art: &WallArt) {
    use draw::{BOTCLIP, COMMAND, OFFSETHI, OFFSETLO, PALETTE, TOPCLIP, YSTART};
    use super::texlib::Image;
    let (blits, tags) = out;
    let addr = |b: &frame::Blit| b[OFFSETLO] as u32 | (b[OFFSETHI] as u32) << 16;
    let wall = |b: &frame::Blit| art.pieces.iter().any(|p| p.0 == addr(b));
    let game = |b: &frame::Blit, t: u64| t & 0xF000_0000 == 0 && wall(b);
    if w.margin == 0 {
        return;
    }
    // Each piece once (the first drawn).
    // (By flips too: the bio's ground is one picture drawn twice, the
    // second flipped.)
    let same = |m: &frame::Blit, b: &frame::Blit| addr(m) == addr(b) && m[COMMAND] & 0x30 == b[COMMAND] & 0x30;
    let mut mine: Vec<frame::Blit> = vec![];
    for (b, &t) in blits.iter().zip(tags.iter()) {
        if game(b, t) && !mine.iter().any(|m| same(m, b)) {
            mine.push(*b);
        }
    }
    let Some(first) = mine.first() else { return };
    let rel = |b: &frame::Blit| art.pieces.iter().find(|p| p.0 == addr(b)).map_or(0, |p| p.1);
    // (Made once for the art, its palette and the margin; then drawn
    // even while some of its pieces are off screen, as it slides in.)
    let key: u64 = (art.seed ^ w.margin as u64 ^ (first[PALETTE] as u64) << 32).wrapping_mul(0x0100_0000_01b3);
    if !w.tex.iter().any(|t| t.0 == key) {
        if mine.len() < art.pieces.len() {
            return;
        }
        let mut buf = vec![super::list::NONE; 1024 * 512];
        for b in &mine {
            let mut r = *b;
            r[COMMAND] |= 0x8000;
            r[YSTART] = rel(b);
            (r[TOPCLIP], r[BOTCLIP]) = (0, 0x1ff);
            (r[draw::LEFTCLIP], r[draw::RIGHTCLIP]) = (0, 0x3ff);
            draw::execute_to(&r, gfx, &mut buf, 1024);
        }
        let mut src = Image::new(WIDTH, HEIGHT);
        for y in 0..HEIGHT {
            src.px[y * WIDTH..][..WIDTH].copy_from_slice(&buf[y * 1024 + PAGE_X as usize..][..WIDTH]);
        }
        if !lit(&src, palette) {
            return;
        }
        // Where its ground pieces are (as drawn alone).
        let mut ground = vec![false; WIDTH * HEIGHT];
        for b in mine.iter().filter(|b| art.ground.contains(&addr(b))) {
            let mut one = vec![super::list::NONE; 1024 * 512];
            let mut r = *b;
            r[COMMAND] |= 0x8000;
            r[YSTART] = rel(b);
            (r[TOPCLIP], r[BOTCLIP]) = (0, 0x1ff);
            (r[draw::LEFTCLIP], r[draw::RIGHTCLIP]) = (0, 0x3ff);
            draw::execute_to(&r, gfx, &mut one, 1024);
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    ground[y * WIDTH + x] |= one[y * 1024 + PAGE_X as usize + x] != super::list::NONE;
                }
            }
        }
        // UMK3_WALLDUMP=DIR: the art as composed (DIR/NAME.ppm, magenta
        // where nothing is).
        if let Some(d) = std::env::var_os("UMK3_WALLDUMP") {
            let mut o = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
            for &v in &src.px {
                let k = if v == super::list::NONE { 0x7c1f } else { palette[(v & 0x7fff) as usize] };
                o.extend([(k >> 10 & 31) as u8 * 8, (k >> 5 & 31) as u8 * 8, (k & 31) as u8 * 8]);
            }
            let _ = std::fs::write(std::path::Path::new(&d).join(format!("{}.ppm", art.name)), o);
        }
        // (A dark line down an edge of the art, as the continue screen's
        // left has: not continued; the texture covers it.)
        let lum = |v: u16| {
            let k = palette[(v & 0x7fff) as usize];
            ((k >> 10 & 31) + (k >> 5 & 31) + (k & 31)) as f32
        };
        let col_mean = |src: &Image, x: usize| {
            let v: Vec<f32> = (0..HEIGHT).map(|y| src.at(x, y)).filter(|&v| v != super::list::NONE).map(lum).collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        // (Grown, the art's outermost column is the next one's again: it
        // is lighter or darker on some walls, unseen at the arcade's
        // screen edge but a line beside a margin.)
        let grown = art.grid.is_none() && !art.spot;
        for (edge, next) in [(0, 1), (WIDTH - 1, WIDTH - 2)] {
            let dark = col_mean(&src, edge) < col_mean(&src, next) * 0.6;
            for y in 0..HEIGHT {
                if grown {
                    src.px[y * WIDTH + edge] = src.px[y * WIDTH + next];
                } else if dark {
                    src.px[y * WIDTH + edge] = super::list::NONE;
                }
            }
        }
        // Its plain stone: round the boxes (2 columns clear of them) and
        // inside them (14 in, clear of their bevels and shadows); the
        // light: the stone round them only.
        let (mut cand, mut light, mut keep) = (src.clone(), src.clone(), Image::new(WIDTH, HEIGHT));
        let mut low = src.clone();
        for y in 0..HEIGHT as i32 {
            for x in 0..WIDTH as i32 {
                let outside = art.boxes.iter().all(|&(x0, y0, x1, y1)| x < x0 - 2 || x > x1 + 2 || y < y0 - 2 || y > y1 + 2);
                let inside = art.boxes.iter().any(|&(x0, y0, x1, y1)| x >= x0 + 14 && x <= x1 - 14 && y >= y0 + 14 && y <= y1 - 14);
                let solid = art.solid.iter().any(|&(x0, y0, x1, y1)| x >= x0 && x <= x1 && y >= y0 && y <= y1);
                let i = y as usize * WIDTH + x as usize;
                let unlike = art.unlike.iter().any(|&(x0, y0, x1, y1)| x >= x0 && x <= x1 && y >= y0 && y <= y1);
                if solid || (!outside && !inside) {
                    cand.px[i] = super::list::NONE;
                }
                if solid || unlike || (!outside && !inside) {
                    low.px[i] = super::list::NONE;
                }
                if solid || !outside {
                    light.px[i] = super::list::NONE;
                }
                if solid {
                    keep.px[i] = src.px[i];
                }
            }
        }
        // (No clock in the browser: only when asked for.)
        let t0 = std::env::var_os("UMK3_TEXDBG").map(|_| std::time::Instant::now());
        let below = art.unlike_fade.map(|(a, b)| (&low, a, b));
        let made = match art.grid {
            _ if art.spot => spot_made(w, gfx, palette, &src),
            Some(g) => grid_made(w, gfx, palette, &src, &ground, art.solid, key, g, art.round),
            None => grow_margins(w, gfx, palette, &src, Some(&keep), &cand, &light, key, art.patch, art.blur, art.relight, below, art.band),
        };
        if let Some(t0) = t0 {
            eprintln!("{} texture made: {} blits, {:?}", art.name, made.len(), t0.elapsed());
        }
        tex_keep(w, key, made);
    }
    let Some((_, made)) = w.tex.iter().find(|t| t.0 == key) else { return };
    let made = made.clone();
    // The wide pass's copies of the wall go.
    let keep: Vec<bool> = blits.iter().zip(tags.iter()).map(|(b, &t)| !(wall(b) && t & 0xF000_0000 != 0)).collect();
    let mut k = keep.iter();
    blits.retain(|_| *k.next().unwrap());
    let mut k = keep.iter();
    tags.retain(|_| *k.next().unwrap());
    let mut k = keep.iter();
    motion.retain(|_| *k.next().unwrap());
    // The texture in bands as the wall is drawn: for each row of its
    // pieces (where it is drawn, its clips, its rows of the wall), those
    // rows of the texture, after the band's last piece.
    let mut bands: Vec<([u16; 4], usize)> = vec![];
    for (i, (b, &t)) in blits.iter().zip(tags.iter()).enumerate() {
        if !game(b, t) {
            continue;
        }
        let band = [b[YSTART], b[TOPCLIP], b[BOTCLIP], rel(b)];
        match bands.iter_mut().find(|(k, _)| *k == band) {
            Some(e) => e.1 = i,
            None => bands.push((band, i)),
        }
    }
    let heights: Vec<u16> = bands
        .iter()
        .map(|(k, _)| blits.iter().zip(tags.iter()).filter(|(b, &t)| game(b, t) && [b[YSTART], b[TOPCLIP], b[BOTCLIP]] == k[..3]).map(|(b, _)| b[draw::HEIGHT]).max().unwrap_or(0))
        .collect();
    let mut order: Vec<usize> = (0..bands.len()).collect();
    order.sort_by_key(|&n| std::cmp::Reverse(bands[n].1));
    for n in order {
        let ([y, top, bot, r], at) = bands[n];
        let h = heights[n].min((HEIGHT as u16).saturating_sub(r));
        if h == 0 {
            continue;
        }
        for (j, m) in made.iter().enumerate().rev() {
            let mut b = *m;
            let bits = (b[OFFSETLO] as u32 | (b[OFFSETHI] as u32) << 16) + r as u32 * b[draw::WIDTH] as u32 * 8;
            (b[OFFSETLO], b[OFFSETHI]) = (bits as u16, (bits >> 16) as u16);
            b[YSTART] = y;
            b[draw::HEIGHT] = h;
            (b[TOPCLIP], b[BOTCLIP]) = (top, bot);
            blits.insert(at + 1, b);
            tags.insert(at + 1, art.tag | (n as u64) << 8 | j as u64);
            motion.insert(at + 1, None);
        }
    }
}

/// The continue screen's wall: nine pictures in two rows and a strip, by
/// their graphics ROM addresses, and the rows of it they start at.
const CONT_WALL: [(u32, u16); 10] = [
    (0x07D6_E661, 0),
    (0x07D7_7B29, 0),
    (0x07D9_9607, 0),
    (0x07DB_A455, 0),
    (0x07DD_D0E7, 0),
    (0x07D5_E5DD, 116),
    (0x07D8_8BE5, 116),
    (0x07DA_8ECF, 116),
    (0x07DC_C82F, 116),
    (0x07DE_563C, 136),
];
/// Its boxes and its logo (within the wall: it starts 3 rows down).
const CONT_BOXES: [(i32, i32, i32, i32); 2] = [(13, 152, 188, 247), (210, 152, 386, 247)];
/// The continue screen's trim (its ridge of humps under the logo, and
/// the ledge below them): rows, and its humps' spacing.
const CONT_RIDGE: (usize, usize, usize) = (110, 151, 100);
const CONT_LOGO: [(i32, i32, i32, i32); 1] = [(6, 25, 399, 101)];
/// Its light's pale smooth patch in the top left corner (above the logo,
/// which hides where it turns to the grainy stone).
const CONT_PALE: [(i32, i32, i32, i32); 1] = [(0, 0, 120, 30)];

/// The mode select wall's boxes (columns and rows of the 4:3 picture,
/// inclusive), bevels and all.
const MODE_BOXES: [(i32, i32, i32, i32); 4] = [(12, 32, 127, 135), (141, 32, 256, 135), (272, 32, 387, 135), (12, 147, 388, 242)];

/// The mode select's wall: four 200 x 128 pictures (top left, top right,
/// bottom left, bottom right), by their graphics ROM addresses.
const MODE_WALL: [u32; 4] = [0x07E1_1DFC, 0x07E5_CDFC, 0x07E3_75FC, 0x07E8_25FC];
/// And the rows of it they start at.
const MODE_ROWS: [(u32, u16); 4] = [(MODE_WALL[0], 0), (MODE_WALL[1], 0), (MODE_WALL[2], 128), (MODE_WALL[3], 128)];
/// Rows of plain stone at the wall's top, above its boxes, used for the
/// margins: from MODE_TOP, MODE_BAND of them (the boxes start at 33).
const MODE_TOP: u16 = 2;
const MODE_BAND: u16 = 30;

/// The mode select's margins: plain stone wall, not the mirrored boxes.
/// The wall's mirrored copies go; each margin is filled with strips of
/// the stone band along the wall's top (above the boxes), mirrored like
/// the wall would be, every other one upside down, each taken from where along the band its shade
/// best matches the 4:3 picture's edge beside it (the wall is lit from
/// the top left: light down the left edge, dark at the top right) and
/// not where the strip above it came from. Drawn behind everything.
fn mode_margins(w: &mut Wide, gfx: &[u8], palette: &[u16], out: &mut (Vec<frame::Blit>, Vec<u64>), motion: &mut Vec<Option<(i16, i16)>>) {
    use draw::{BOTCLIP, COMMAND, LEFTCLIP, OFFSETHI, OFFSETLO, RIGHTCLIP, TOPCLIP, XSTART, YSTART};
    let (blits, tags) = out;
    let addr = |b: &frame::Blit| b[OFFSETLO] as u32 | (b[OFFSETHI] as u32) << 16;
    let wall = |b: &frame::Blit| MODE_WALL.contains(&addr(b));
    // The wall's four pictures as the game drew them (one page's).
    let quads: Vec<(frame::Blit, u64)> = blits.iter().zip(tags.iter()).filter(|(b, &t)| t & 0xC000_0000 == 0 && wall(b)).map(|(b, &t)| (*b, t)).collect();
    if quads.len() < 4 {
        return;
    }
    let keep: Vec<bool> = blits.iter().zip(tags.iter()).map(|(b, &t)| !(wall(b) && t & 0xC000_0000 != 0)).collect();
    let mut k = keep.iter();
    blits.retain(|_| *k.next().unwrap());
    let mut k = keep.iter();
    tags.retain(|_| *k.next().unwrap());
    let mut k = keep.iter();
    motion.retain(|_| *k.next().unwrap());
    let m = w.margin as i32;
    if m == 0 || m >= WIDTH as i32 {
        return;
    }
    // The wall's first column is dark (at the 4:3 screen's very edge, where
    // it does not show): the left margin's stone covers it.
    for b in blits.iter_mut().filter(|b| wall(b)) {
        if b[LEFTCLIP] == PAGE_X as u16 {
            b[LEFTCLIP] = PAGE_X as u16 + 1;
        }
    }
    let (right_edge, rows) = (PAGE_X + WIDTH as i32, 254u16);
    // Each side's strips' sources (the band's column put against the 4:3
    // edge), worked out once a margin width.
    if w.mode_from.as_ref().map(|(mm, _)| *mm) != Some(m) {
        let buf = &mut w.layer_buf;
        buf.fill(super::list::NONE);
        let page = quads[0].0[YSTART] & 0x100;
        for (b, _) in quads.iter().filter(|(b, _)| b[YSTART] & 0x100 == page) {
            let mut b = *b;
            b[COMMAND] |= 0x8000;
            b[YSTART] &= !0x100;
            (b[TOPCLIP], b[BOTCLIP]) = (0, 0x1ff);
            draw::execute_to(&b, gfx, buf, 1024);
        }
        let lum = |x: i32, y: u16| {
            let v = buf[y as usize * 1024 + (x & 0x3ff) as usize];
            if v == super::list::NONE {
                return 0;
            }
            let c = palette[(v & 0x7fff) as usize];
            (c >> 10 & 31) as i32 * 3 + (c >> 5 & 31) as i32 * 6 + (c & 31) as i32
        };
        let mean = |x0: i32, x1: i32, y0: u16, y1: u16| {
            let (mut s, mut n) = (0i64, 0i64);
            for y in y0..y1 {
                for x in x0..x1 {
                    s += lum(x, y) as i64;
                    n += 1;
                }
            }
            s / n.max(1)
        };
        let mut froms: [Vec<i32>; 2] = [vec![], vec![]];
        for side in 0..2 {
            let mut prev: Option<i32> = None;
            for r0 in (0..rows).step_by(MODE_BAND as usize) {
                let r1 = (r0 + MODE_BAND).min(rows);
                // The 4:3 picture's shade beside the strip.
                let edge = if side == 0 { mean(PAGE_X, PAGE_X + 8, r0, r1) } else { mean(right_edge - 8, right_edge, r0, r1) };
                // Candidates: the band column against the edge, with the
                // strip's width of band outwards of it.
                let cands: Vec<i32> = if side == 0 { (PAGE_X..=right_edge - m).step_by(4).collect() } else { (PAGE_X + m - 1..right_edge).step_by(4).collect() };
                let best = cands
                    .iter()
                    .map(|&f| {
                        let band = if side == 0 { mean(f, f + 8, MODE_TOP, MODE_TOP + MODE_BAND) } else { mean(f - 7, f + 1, MODE_TOP, MODE_TOP + MODE_BAND) };
                        let near = prev.is_some_and(|p| (p - f).abs() < 48);
                        ((band - edge).abs() + if near { 1000 } else { 0 }, f)
                    })
                    .min();
                let f = best.map_or(PAGE_X, |b| b.1);
                froms[side].push(f);
                prev = Some(f);
            }
        }
        w.mode_from = Some((m, froms));
    }
    let Some((_, froms)) = &w.mode_from else { return };
    let mut patch = (vec![], vec![]);
    for side in 0..2usize {
        let (c0, c1) = if side == 0 { (PAGE_X - m, PAGE_X) } else { (right_edge, right_edge + m - 1) };
        let lc = clip_col(c0, true).unwrap_or(0);
        let rc = clip_col(c1, false).unwrap_or(0x3ff);
        for (k, r0) in (0..rows).step_by(MODE_BAND as usize).enumerate() {
            let from = froms[side][k];
            for (b, t) in quads.iter().filter(|(b, _)| matches!(addr(b), a if a == MODE_WALL[0] || a == MODE_WALL[1])) {
                let page = b[YSTART] & 0x100;
                let bx = col(b[XSTART]);
                let mut c = *b;
                // Mirrored: band column P drawn at (left) c1 + from - P or
                // (right) c0 + from - P; a flipped blit draws its source
                // column s at XSTART - s, and P = bx + s.
                c[XSTART] = ((if side == 0 { c1 } else { c0 } + from - bx) & 0x3ff) as u16;
                c[COMMAND] ^= 0x10;
                // Every other strip upside down (a flipped blit draws its
                // rows upwards): strips meet at rows of the band alike in
                // shade (it shades top to bottom), no step between them.
                let flip = k % 2 == 1;
                if flip {
                    c[COMMAND] ^= 0x20;
                }
                // (Source row MODE_TOP at the strip's top, or bottom.)
                let y = if flip { r0 + MODE_TOP + MODE_BAND - 1 } else { (r0 + 0x200 - MODE_TOP) & 0x1ff };
                c[YSTART] = (b[YSTART] & !0x1ff) | ((page + y) & 0x1ff);
                (c[TOPCLIP], c[BOTCLIP]) = (page | r0, page | (r0 + MODE_BAND - 1).min(0xff));
                (c[LEFTCLIP], c[RIGHTCLIP]) = (lc, rc);
                patch.0.push(c);
                patch.1.push(t ^ 0x1000_0000 ^ (k as u64) << 8 ^ (side as u64) << 12);
            }
        }
    }
    let n = patch.0.len();
    blits.splice(0..0, patch.0);
    tags.splice(0..0, patch.1);
    motion.splice(0..0, std::iter::repeat(None).take(n));
}

/// The page a blit draws into: its clip window's (a blit can start above
/// its page, in the other's rows).
fn blit_page(b: &frame::Blit) -> usize {
    (b[draw::BOTCLIP] as usize >> 8) & 1
}

/// Interrupts in a row that draw a whole page before the pages they draw
/// are shown ahead of their flip ([`Board::early`]).
const WHOLE_PAGES: u32 = 4;

/// Frames a page's list goes unchanged before its picture is worth
/// making smooth (not a page still being drawn).
const SETTLE: u32 = 8;

/// A page's display list ([`Board::held_update`]): the list so far, the
/// blits added last, and frames since it was started.
struct Held {
    list: super::list::DisplayList,
    last: Vec<frame::Blit>,
    age: u32,
    /// Its picture (if any) a layer a palette, once settled.
    layers: Option<Vec<super::list::Pic>>,
}

/// Stack for the wide pass's calls (outside the board; kept in the overlay).
const OVERLAY_STACK: u32 = 0x0D00_0000;

/// Copy-on-write view of the board for [`Board::wide_pass`].
struct Overlay<'a> {
    board: &'a mut Board,
    writes: super::FastMap<u32, u16>,
    /// Accesses so far; past OVERLAY_MAX the pass is given up.
    n: u64,
    /// VIDEO_CONTROL as the pass set it: it banks the graphics ROM's CPU
    /// reads (the shadows' row skips read the images through it).
    control: Option<u16>,
}

/// Accesses after which the wide pass is taken to have run away.
const OVERLAY_MAX: u64 = 2_000_000;

/// The game's palette slots (40h bits each: the ROM palette, its users).
const PAL_SLOTS: u32 = 0x0105_BB30;

/// A colour's three channels.
fn rgb5(k: u16) -> [u32; 3] {
    [(k >> 10 & 31) as u32, (k >> 5 & 31) as u32, (k & 31) as u32]
}

/// Palettes the wide pass loaded: background blocks streamed in only for
/// the margins, whose palettes the game has not loaded (their slot's
/// colours are zeros, or another palette's). Each goes to a bank of its
/// own past the game's slots, its ROM colours written there every frame,
/// faded as the game's own background palettes are now; the blits using
/// it are moved there. (The slot the pass took is free in the game, which
/// may load something else into it any time.)
fn wide_palettes(ov: &mut Overlay, blits: &mut [frame::Blit], frame: u64) {
    let board = &*ov.board;
    let long = |m: &dyn Fn(u32) -> u16, a: u32| m(a) as u32 | (m(a + 16) as u32) << 16;
    let mut moved: Vec<(u16, u32)> = Vec::new();
    for s in 0..WIDE_BANK as u32 {
        let a = PAL_SLOTS + s * 0x40;
        let new = long(&|a| ov.writes.get(&a).copied().unwrap_or_else(|| board.ram_w(a)), a);
        // (Or a background's the game has let go of, its last block being
        // only in the margins now: its fades leave that slot out.)
        let dropped = || s >= 0x23 && board.ram_w(a + 0x20) == 0 && ov.writes.get(&(a + 0x20)).is_some_and(|&n| n != 0);
        if new >= 0xFF80_0000 && (new != long(&|a| board.ram_w(a), a) || dropped()) {
            moved.push((s as u16, new));
        }
    }
    if moved.is_empty() {
        return;
    }
    // (No palette of the game's to go by: a stage just being set up,
    // which is faded in from black.)
    let fade = board.bg_fade().unwrap_or([0.0; 3]);
    let faded: Vec<Vec<u16>> = moved.iter().map(|&(_, p)| board.faded(p, fade)).collect();
    let Some(w) = ov.board.wide.as_mut() else { return };
    let mut to: Vec<(u16, u16)> = Vec::new();
    let mut colours: Vec<(u16, Vec<u16>)> = Vec::new();
    for (&(s, p), c) in moved.iter().zip(faded) {
        let i = match w.pal_banks.iter().position(|b| b.0 == p) {
            Some(i) => i,
            None => (0..w.pal_banks.len()).min_by_key(|&i| (w.pal_banks[i].0 != 0, w.pal_banks[i].1)).unwrap(),
        };
        w.pal_banks[i] = (p, frame);
        let bank = WIDE_BANK + i as u16;
        to.push((s, bank));
        colours.push((bank, c));
    }
    for (bank, c) in colours {
        let at = (bank as usize) << 8;
        ov.board.palette[at..at + c.len()].copy_from_slice(&c);
    }
    for b in blits.iter_mut() {
        let s = b[draw::PALETTE] >> 8 & 0x7f;
        if let Some(&(_, bank)) = to.iter().find(|t| t.0 == s) {
            b[draw::PALETTE] = bank << 8 | bank;
        }
    }
}

impl Mem for Overlay<'_> {
    fn rd(&mut self, a: u32) -> u16 {
        self.n += 1;
        if self.n > OVERLAY_MAX {
            panic!("wide pass: runaway reading {a:08X}");
        }
        if let (Some(ctl), 0x0200_0000..=0x06FF_FFFF) = (self.control, a) {
            return self.board.gfx_word(a, ctl);
        }
        match self.writes.get(&a) {
            Some(&v) => v,
            None => self.board.rd(a),
        }
    }
    fn wr(&mut self, a: u32, d: u16) {
        if let 0x01B0_0000..=0x01B0_001F = a {
            self.control = Some(d);
        }
        self.writes.insert(a, d);
    }
}

/// MAME's midway_serial_pic_device simulation: clocks out 16 bytes
/// encoding a serial number, game number and date.
pub struct SerialPic {
    data: [u8; 16],
    buff: u8,
    idx: usize,
    status: u8,
}

impl SerialPic {
    /// `upper`: the game number (MAME uses 528 for the W-unit games).
    pub fn new(upper: u32) -> Self {
        let mut p = SerialPic { data: [0; 16], buff: 0, idx: 0, status: 0 };
        let (year, month, day, low_digit) = (1994, 12, 11, 6);
        let serial = 123_450 + upper * 1_000_000 + low_digit;
        let digit = |n: u32| (serial / 10u32.pow(8 - n)) % 10;
        let d = &mut p.data;
        let t = 0x174 * (year - 1980) + 0x1f * (month - 1) + day;
        d[10] = (t >> 8) as u8;
        d[11] = t as u8;
        let t = (digit(4) + digit(7) * 10 + digit(1) * 100) * 0x1bcd + 0x1f3f0;
        d[7..10].copy_from_slice(&t.to_le_bytes()[..3]);
        let t = (digit(6) + digit(8) * 10 + digit(0) * 100 + digit(2) * 10000) * 0x107f + 0x71e259;
        d[3..7].copy_from_slice(&t.to_le_bytes());
        let t = (digit(5) * 10 + digit(3) * 100) * 0x245 + 0x3d74;
        d[0..3].copy_from_slice(&t.to_le_bytes()[..3]);
        p
    }
    fn reset(&mut self) {
        self.idx = 0;
        self.status = 0;
        self.buff = 0;
    }
    fn read(&mut self) -> u16 {
        self.status = 1;
        self.buff as u16
    }
    fn write(&mut self, data: u16) {
        self.status = (data >> 4) as u8 & 1;
        if self.status == 0 {
            self.buff = if data & 0x0f != 0 {
                data as u8 & 0x0f
            } else {
                let b = self.data[self.idx % 16];
                self.idx += 1;
                b
            };
        }
    }
}

/// The DCS sound board's latches as the main CPU sees them. With the sound
/// ROM loaded ([`SoundLatch::dcs`]) the native board ([`dcs::Dcs`]) takes
/// the bytes, answers, and makes the samples; without it, commands are only
/// recorded and 03E7h (the version query) answers 0002h.
#[derive(Default)]
pub struct SoundLatch {
    output: Option<u16>,
    pending_hi: Option<u8>,
    /// Commands received since the last `take_commands`.
    pub commands: Vec<u16>,
    /// The sound board, if the sound ROM was loaded.
    pub dcs: Option<Box<dcs::Dcs>>,
    /// Samples owed to the frame clock (fractional).
    owed: f64,
    /// Samples made so far and not yet taken (see `frame`).
    pub samples: Vec<i16>,
    /// Every byte written, with the frame count then.
    pub log: Vec<(u64, u8)>,
}

impl SoundLatch {
    /// Bit 11: input latch empty (always), bit 10: output latch empty.
    fn control(&mut self) -> u16 {
        if let Some(d) = self.dcs.as_mut() {
            return d.status();
        }
        0x0800 | if self.output.is_none() { 0x0400 } else { 0 }
    }
    fn read(&mut self) -> u16 {
        if let Some(d) = self.dcs.as_mut() {
            return d.read_latch() & 0xff;
        }
        self.output.take().unwrap_or(0) & 0xff
    }
    fn write(&mut self, d: u16) {
        let b = d as u8;
        if let Some(dcs) = self.dcs.as_mut() {
            dcs.write_latch(b);
        }
        let Some(hi) = self.pending_hi.take() else {
            self.pending_hi = Some(b);
            return;
        };
        let cmd = (hi as u16) << 8 | b as u16;
        self.commands.push(cmd);
        if cmd == 0x03e7 && self.dcs.is_none() {
            self.output = Some(0x0002);
        }
    }
    fn reset(&mut self) {
        self.output = None;
        self.pending_hi = None;
        if let Some(d) = self.dcs.as_mut() {
            d.reset();
        }
    }
    /// One frame's worth of samples (31250 Hz on the 54.7 Hz frame clock)
    /// into `samples`.
    pub fn frame(&mut self) {
        let Some(d) = self.dcs.as_mut() else { return };
        self.owed += dcs::SAMPLE_RATE as f64 * FRAME_SECONDS;
        let n = self.owed as usize;
        self.owed -= n as f64;
        d.render(&mut self.samples, n);
    }
}

/// Memory as the game addresses it (TMS34010 bit addresses, word access).
pub struct Board {
    pub ram: Vec<u16>,
    pub cmos: Vec<u16>,
    cmos_write_enable: bool,
    /// 512 x 1024 pixels: colour index (low byte) and palette (high byte).
    vram: Vec<u16>,
    /// Drawing into VRAM waits in `vram_pending` until something looks at
    /// VRAM ([`Board::set_lazy`]).
    vram_lazy: bool,
    vram_pending: Vec<WideOp>,
    /// Changes to VRAM so far (blits, writes, erases), and as of the last
    /// frame that showed the title's still, with that page's first row.
    vram_ops: u64,
    still_ops: Option<(u64, u32, u32)>,
    /// The main menu and practice mode.
    pub menu: crate::funcs::mainmenu::Menu,
    /// The wide-screen picture, if wanted.
    pub wide: Option<Wide>,
    /// Keep display lists ([`Board::shown`]) for a renderer of its own.
    pub lists: bool,
    /// The picture as soon as it is drawn ([`Machine::run_frame`]): the
    /// display interrupt's drawing straight after the game code whose
    /// work it shows, and, where a page is whole once the interrupt has
    /// drawn it (fights), that page at once, not at the next flip. The
    /// game runs as ever; what is shown is one or two frames sooner.
    pub early: bool,
    /// (early) The interrupt has run but for its input reading, left for
    /// the start of the next frame.
    input_due: bool,
    /// The display interrupt draws nothing (frames run again after a wrong
    /// guess in online play): the game's state alone moves on.
    pub mute: bool,
    /// Blits and CPU writes to VRAM outside the interrupt since it last
    /// ran: the page it drew was not whole.
    drawn_late: bool,
    /// Interrupts in a row that erased and drew a page nothing else drew into.
    whole_pages: u32,
    /// The blits drawn since the last display interrupt (with `lists`),
    /// and the page they were started for (0: rows 0-255, 1: 256-511).
    building: super::list::DisplayList,
    build_page: usize,
    /// The title's still picture ([`super::still`]), with `lists` or `wide`.
    pub still: super::still::Still,
    /// Each page's display list up to the last display interrupt
    /// ([`Board::held_update`]).
    held: [Option<Held>; 2],
    /// The CPU wrote into the page since its list was made.
    cpu_dirty: [bool; 2],
    /// VRAM words the CPU wrote into each page since it was last taken.
    cpu_writes: [u32; 2],
    /// The title's still is on screen, on this page ([`Board::still_frame`]).
    still_on: Option<usize>,
    /// The CPU's writes into VRAM so far, and as last seen by the still.
    vram_writes: u64,
    still_writes: u64,
    /// xRGB-555.
    pub palette: Vec<u16>,
    pub rom: Vec<u16>,
    pub gfx: Vec<u8>,
    /// Blitter registers (MAME's numbering).
    pub dma: [u16; 18],
    /// Video control (01B00000): bits 8-9 graphics ROM bank, bit 11 VRAM mode.
    pub control: u16,
    /// The TMS34010's I/O registers.
    pub io: [u16; 32],
    /// IN0, IN1, DSW, IN2 (active low).
    pub ports: [u16; 4],
    pub security: SerialPic,
    pub sound: SoundLatch,
    irq_stack: Vec<u16>,
    /// Display interrupts run so far (shared, so that the trampoline sees
    /// it while a Ctx holds the board).
    pub irqs: std::rc::Rc<std::cell::Cell<u64>>,
    in_irq: bool,
    /// Accesses by the game's code outside the interrupt (the beam
    /// position, random numbers, comes from it); the interrupt's work
    /// (drawing, palette transfers) is not counted, so how the picture is
    /// made (wide screen, say) does not change the game.
    accesses: u64,
    /// Mem::uncounted: game code whose work depends on the display.
    quiet: bool,
    since_irq: u64,
    /// Accesses since the frame began; past STUCK_ACCESSES the code is
    /// taken to be waiting for something that will not come.
    pub frame_accesses: u64,
    /// Frames gone by: one per run_frame, and one more for every
    /// INLINE_IRQ_ACCESSES accesses a run_frame takes past the first
    /// (code that polls inside one rewrite, as the test menu does with
    /// interrupts off).
    pub frames: u64,
    /// ST's interrupt enable as the code last set it (DINT / EINT /
    /// POPST); the display interrupt runs inside a rewrite only while set.
    ie: bool,
    /// Called for each frame that goes by inside a run_frame (`frames`
    /// already counts it), with the board: sets the inputs, may show the
    /// picture or take the samples; false stops the run (run_frame
    /// reports a Stop::Panic "stopped").
    pub on_inner_frame: Option<Box<dyn FnMut(&mut Board) -> bool>>,
    /// frame_task reached code without a rewrite (address, times).
    pub frame_missing: Vec<(u32, u64)>,
    /// Blits drawn last frame.
    pub blits: usize,
    /// The free list head before the low word of a new value was written.
    free_head_before: u32,
    /// Process words cleared from non-zero by proc_alloc and not written
    /// since (bit per RAM word), with what they held.
    stale: Vec<u64>,
    stale_was: super::FastMap<u32, u16>,
    /// Process offsets read while stale (the original would have read
    /// what the block's last user left there), reported once each.
    pub stale_reads: Vec<(u32, u32, u16)>,
}

impl Board {
    /// `prog`: the program ROM image (u54/u63 interleaved, 1 MiB);
    /// `gfx`: the 32 MiB graphics ROM region.
    pub fn new(prog: &[u8], gfx: Vec<u8>) -> Self {
        Board {
            ram: vec![0; 0x40_0000 / 16],
            cmos: vec![0xffff; 0x6_0000 / 16],
            cmos_write_enable: false,
            vram: vec![0; 512 * 1024],
            vram_lazy: false,
            vram_pending: Vec::new(),
            vram_ops: 0,
            still_ops: None,
            menu: Default::default(),
            wide: None,
            lists: false,
            early: false,
            input_due: false,
            mute: false,
            drawn_late: false,
            whole_pages: 0,
            building: Default::default(),
            build_page: 0,
            still: Default::default(),
            held: [None, None],
            cpu_dirty: [false; 2],
            cpu_writes: [0; 2],
            still_on: None,
            vram_writes: 0,
            still_writes: 0,
            palette: vec![0; 0x8_0000 / 16],
            rom: prog.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(),
            gfx,
            dma: [0; 18],
            control: 0,
            io: [0; 32],
            // DSW: MAME's defaults.
            ports: [0xffff, 0xffff, 0xfd7d, 0xffff],
            security: SerialPic::new(528),
            sound: SoundLatch::default(),
            irq_stack: vec![0; IRQ_STACK_WORDS],
            irqs: Default::default(),
            in_irq: false,
            accesses: 0,
            quiet: false,
            since_irq: 0,
            frame_accesses: 0,
            frames: 0,
            ie: true,
            on_inner_frame: None,
            frame_missing: Vec::new(),
            blits: 0,
            free_head_before: 0,
            stale: vec![0; 0x40_0000 / 16 / 64],
            stale_was: Default::default(),
            stale_reads: Vec::new(),
        }
    }

    fn ram_w(&self, a: u32) -> u16 {
        self.ram[((a - 0x0100_0000) >> 4) as usize]
    }
    fn set_ram_w(&mut self, a: u32, v: u16) {
        self.ram[((a - 0x0100_0000) >> 4) as usize] = v;
    }
    fn ram_l(&self, a: u32) -> u32 {
        self.ram_w(a) as u32 | (self.ram_w(a + 0x10) as u32) << 16
    }
    fn set_ram_l(&mut self, a: u32, v: u32) {
        self.set_ram_w(a, v as u16);
        self.set_ram_w(a + 0x10, (v >> 16) as u16);
    }

    fn irq_enabled(&self) -> bool {
        self.io[io::INTENB] & io::DI != 0 && self.io[io::DPYCTL] & 0x8000 != 0
    }

    /// Counts an access by the main code; runs the display interrupt in
    /// between when the code has gone a frame's worth without one.
    fn tick(&mut self) {
        // Work whose amount depends on the display (Mem::uncounted)
        // neither moves the beam nor brings the next interrupt nearer.
        if self.quiet {
            return;
        }
        if self.in_irq {
            return;
        }
        self.accesses += 1;
        self.frame_accesses += 1;
        if self.frame_accesses == STUCK_ACCESSES && self.on_inner_frame.is_none() {
            // Unwinds to run_frame, which reports where.
            panic!("stuck: {STUCK_ACCESSES} memory accesses in one frame (a wait for input or hardware?)");
        }
        if self.frame_accesses % INLINE_IRQ_ACCESSES == 0 {
            self.frames += 1;
            if let Some(mut f) = self.on_inner_frame.take() {
                let go = f(self);
                self.on_inner_frame = Some(f);
                if !go {
                    panic!("stopped");
                }
            }
        }
        self.since_irq += 1;
        if self.since_irq >= INLINE_IRQ_ACCESSES && self.ie && self.irq_enabled() {
            self.display_irq();
        }
    }

    /// With a display list to show ([`Board::display_list`]), the picture
    /// itself is only wanted now and then (screens without a list, the
    /// game reading VRAM): `on`, drawing it waits until it is.
    pub fn set_lazy(&mut self, on: bool) {
        if on == self.vram_lazy {
            return;
        }
        if !on {
            self.vram_flush();
            self.wide_flush();
        }
        self.vram_lazy = on;
        if let Some(w) = self.wide.as_mut() {
            w.lazy = on;
        }
    }

    /// VRAM's waiting drawing done.
    fn vram_flush(&mut self) {
        for op in self.vram_pending.drain(..) {
            op.run(&mut self.vram, 512, &self.gfx);
        }
    }

    fn vram_blit(&mut self, regs: &[u16; 18]) {
        self.vram_ops += 1;
        if !self.vram_lazy {
            draw::execute(regs, &self.gfx, &mut self.vram);
            return;
        }
        self.vram_pending.push(WideOp::Blit(*regs));
        if self.vram_pending.len() > PENDING_MAX {
            self.vram_flush();
        }
    }

    /// The page's rows from `y0` filled with VRAM's row 510, which is returned.
    fn vram_erase(&mut self, y0: usize) -> Vec<u16> {
        self.vram_ops += 1;
        // (What waits to be drawn over row 510 is needed first.)
        let covers = |op: &WideOp| match op {
            WideOp::Blit(b) => (b[draw::TOPCLIP] & 0x1ff) <= 510 && (b[draw::BOTCLIP] & 0x1ff) >= 510,
            WideOp::Erase(y, _) => *y <= 510 && y + ERASE_ROWS > 510,
            WideOp::Write(..) | WideOp::Row(..) => true,
        };
        if self.vram_pending.iter().any(covers) {
            self.vram_flush();
        }
        let blank = self.vram[510 * 512..511 * 512].to_vec();
        if self.vram_lazy {
            self.vram_pending.retain(|op| !op.inside(y0, 512));
            self.vram_pending.push(WideOp::Erase(y0, blank.clone()));
        } else {
            erase_rows(&mut self.vram, 512, y0, &blank);
        }
        blank
    }

    fn vram_read(&mut self, a: u32) -> u16 {
        self.vram_flush();
        let o = ((a >> 4) as usize & 0x3_ffff) * 2;
        let (p0, p1) = (self.vram[o], self.vram[o + 1]);
        if self.control & 0x0800 != 0 {
            (p0 & 0x00ff) | (p1 << 8)
        } else {
            (p0 >> 8) | (p1 & 0xff00)
        }
    }

    fn vram_write(&mut self, a: u32, d: u16) {
        self.vram_flush();
        let o = ((a >> 4) as usize & 0x3_ffff) * 2;
        if self.control & 0x0800 != 0 {
            let pal = self.dma[DMA_PALETTE];
            self.vram[o] = (d & 0xff) | (pal & 0xff) << 8;
            self.vram[o + 1] = (d >> 8) | (pal & 0xff00);
        } else {
            self.vram[o] = (self.vram[o] & 0xff) | (d & 0xff) << 8;
            self.vram[o + 1] = (self.vram[o + 1] & 0xff) | (d & 0xff00);
        }
        self.building.pure = false;
        self.drawn_late |= !self.in_irq;
        self.vram_writes += 1;
        self.vram_ops += 1;
        if o / 512 < 512 {
            self.cpu_dirty[(o / 512 >> 8) & 1] = true;
            self.cpu_writes[(o / 512 >> 8) & 1] += 1;
        }
        if let (Some(w), true) = (self.wide.as_mut(), o / 512 < 512) {
            let at = o / 512 * Wide::STRIDE + o % 512 + w.margin;
            w.write(at, [self.vram[o], self.vram[o + 1]], &self.gfx);
            // A whole row cleared (the game clearing VRAM between screens):
            // the wide row's columns past VRAM's 512 too, or the last
            // screen's edges stay, and show once the next one's palettes load.
            if o % 512 == 510 && self.vram[o] & 0xff == 0 {
                let row = &self.vram[o - 510..o + 2];
                if row.iter().all(|&v| v == row[0]) {
                    w.fill_row(o / 512, row[0], &self.gfx);
                }
            }
        }
    }

    fn dma_reg(&self, a: u32) -> usize {
        const MAP: [[usize; 16]; 2] =
            [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 16, 17, 14, 15], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]];
        let bank = (self.dma[DMA_CONFIG] >> 5) as usize & 1;
        MAP[bank][((a & !0x0008_0000) - 0x01A0_0000) as usize >> 4 & 15]
    }

    /// The graphics ROM as the CPU reads it (0200_0000-06FF_FFFF), banked
    /// by VIDEO_CONTROL bits 8-9.
    fn gfx_word(&self, a: u32, control: u16) -> u16 {
        let o = 0x80_0000 * ((control as usize >> 8) & 3) + ((a - 0x0200_0000) >> 4) as usize * 2;
        self.gfx.get(o..o + 2).map_or(0xffff, |b| u16::from_le_bytes([b[0], b[1]]))
    }

    /// A blitter register write; a COMMAND with bit 15 draws at once.
    fn dma_write(&mut self, a: u32, d: u16) {
        let r = self.dma_reg(a);
        self.dma[r] = d;
        if r == DMA_COMMAND && d & 0x8000 != 0 {
            self.drawn_late |= !self.in_irq;
            let regs = self.dma;
            self.vram_blit(&regs);
            if let Some(w) = self.wide.as_mut() {
                w.blit(&self.dma, &self.gfx);
            }
            if self.lists {
                let b = self.wide.as_ref().map_or(self.dma, |w| w.widen(&self.dma));
                self.building.push(b, 0);
            }
            self.dma[DMA_COMMAND] &= 0x7fff;
            self.blits += 1;
        }
    }

    fn io_index(a: u32) -> usize {
        ((a - 0xC000_0000) >> 4) as usize & 31
    }

    /// A Ctx on this board for a rewrite run from the interrupt, on the
    /// interrupt's own stack, fields as the handler sets them.
    fn irq_call(&mut self, addr: u32) -> Option<u32> {
        let f = crate::funcs::find(addr)?;
        let mut c = Ctx::new([0; 15], [0; 15], IRQ_STACK_TOP, 0, self);
        c.setf(16, true, 0);
        c.setf(32, true, 1);
        c.call(f, 0);
        c.jump.filter(|&pc| pc != 0)
    }

    /// The page flip to come: the display start address (None: left
    /// alone), PAGE_Y and the clip window's rows for the page drawn next.
    fn next_page(&self) -> (Option<u16>, u32, u32) {
        let mode = self.ram_w(PAGE_MODE) as i16;
        let (mut a0, mut b2, mut b3) = (0xFFFCu16, 0x38u32, 0x00FD_0000u32);
        if mode == 0 {
            if self.ram_l(PAGE_Y) == 0x38 {
                b2 = 0x0100_0038;
                b3 = 0x01FD_0100;
            } else {
                a0 = 0xEFFC;
            }
        }
        ((mode >= 0).then_some(a0), b2, b3)
    }

    /// The page shown is the one just drawn, before its flip ([`Board::early`]).
    pub fn ahead(&self) -> bool {
        self.early && self.input_due && self.whole_pages >= WHOLE_PAGES
    }

    /// The display start address of the page shown.
    fn shown_start(&self) -> u16 {
        self.ahead().then(|| self.next_page().0).flatten().unwrap_or(self.io[io::DPYSTRT])
    }

    /// The display interrupt (display_irq, FF81DDB0), natively.
    pub fn display_irq(&mut self) {
        // (The input the last one left unread comes first.)
        self.read_input();
        self.display_irq_draw();
        self.read_input();
    }

    /// What the display interrupt does with the inputs: the switches'
    /// events and the coins.
    fn read_input(&mut self) {
        if !std::mem::take(&mut self.input_due) {
            return;
        }
        self.in_irq = true;
        self.switch_events();
        if let Some(pc) = self.irq_call(COIN_DEBOUNCE) {
            self.note_missing(pc);
        }
        self.in_irq = false;
    }

    /// The display interrupt but for the inputs ([`Board::read_input`]).
    fn display_irq_draw(&mut self) {
        self.in_irq = true;
        self.input_due = true;
        let whole = !std::mem::take(&mut self.drawn_late) && self.ram_w(frame::ERASE_ON) != 0 && self.ram_w(FRAME_TASK_ON) != 0;
        self.whole_pages = if whole { self.whole_pages.saturating_add(1) } else { 0 };
        self.since_irq = 0;
        // What was drawn since the last interrupt goes into the pages' lists.
        if self.lists && !self.mute {
            let done = std::mem::take(&mut self.building);
            self.held_update(done);
        }
        self.building.pure = true;
        // A frame of sound goes with each frame of picture.
        if !self.mute {
            self.sound.frame();
        }
        // Palette entry 3Fh of palette 0 from 105D7E0.
        self.palette[0x3f] = self.ram_w(0x0105_D7E0);
        // Page flip: show the page drawn last frame, draw into the other.
        let (a0, b2, b3) = self.next_page();
        if let Some(a0) = a0 {
            self.io[io::DPYADR] = a0;
            self.io[io::DPYSTRT] = a0;
            self.set_ram_l(PAGE_Y, b2);
        }
        self.dma_write(0x01A0_00C0, b3 as u16);
        self.dma_write(0x01A0_00D0, (b3 >> 16) as u16);
        self.building.erased = self.ram_w(frame::ERASE_ON) != 0;
        self.build_page = (self.ram_l(PAGE_Y) >> 24) as usize & 1;
        if !self.mute && self.ram_w(frame::ERASE_ON) != 0 {
            let y = self.ram_l(PAGE_Y);
            let y0 = (y >> 16) as usize & 0x1ff;
            let blank = self.vram_erase(y0);
            self.building.blank = blank[0];
            if let Some(w) = self.wide.as_mut() {
                // The page's 400 columns start at its x (PAGE_Y's low word).
                // The margins get the erase colour too (a stage's backdrop
                // colour shows through its sky's gaps); the page's columns
                // start `margin` past its x.
                let x0 = (y & 0x1ff) as usize;
                let mut row = vec![blank[x0 & 0x1ff]; Wide::STRIDE];
                for x in 0..WIDTH {
                    row[(x0 + w.margin + x) % Wide::STRIDE] = blank[(x0 + x) & 0x1ff];
                }
                w.erase(y0, row);
            }
        }
        if let Some(pc) = self.irq_call(PAL_QUEUE_FLUSH) {
            self.note_missing(pc);
        }
        let n = self.ram_w(FRAMES_PENDING).wrapping_add(1);
        self.set_ram_w(FRAMES_PENDING, n);
        let n = self.ram_w(FRAME_COUNT).wrapping_add(1);
        self.set_ram_w(FRAME_COUNT, n);
        let mut frozen = true;
        if self.ram_w(FRAME_TASK_ON) != 0 {
            let ((wide, wide_tags), wide_motion) = if self.wide.is_some() && !self.mute { self.wide_pass() } else { Default::default() };
            frozen = wide.is_empty();
            let mut regs = self.dma;
            let r = frame::frame(self, &mut regs, 0);
            let motion = frame::motion();
            // Every blit is done at once: the blitter is idle.
            regs[DMA_COMMAND] &= 0x7fff;
            match r {
                Ok(_) if self.mute => self.dma = regs,
                Ok((blits, tags)) => {
                    self.dma = regs;
                    for b in &blits {
                        self.vram_blit(b);
                    }
                    if let Some(w) = self.wide.as_mut() {
                        for b in &wide {
                            w.blit(b, &self.gfx);
                        }
                    }
                    if self.lists {
                        if let Some(w) = &self.wide {
                            for ((b, &t), &m) in wide.iter().zip(&wide_tags).zip(&wide_motion) {
                                self.building.push_moving(w.widen(b), t, m);
                            }
                        } else {
                            for ((b, &t), &m) in blits.iter().zip(&tags).zip(&motion) {
                                self.building.push_moving(*b, t, m);
                            }
                        }
                    }
                    self.blits = blits.len();
                }
                Err(pc) => {
                    self.dma = regs;
                    self.note_missing(pc);
                }
            }
        }
        if frozen && !self.mute {
            self.fade_wide_banks();
        }
        // Every 8 frames: video control bit 2 toggled (the LED).
        let n = self.ram_w(0x0105_D7B0).wrapping_add(1);
        if (n as i16) < 8 {
            self.set_ram_w(0x0105_D7B0, n);
        } else {
            self.set_ram_w(0x0105_D7B0, 0);
            let v = self.ram_w(0x0105_BB10) ^ 4;
            self.set_ram_w(0x0105_BB10, v);
            self.control = v;
        }
        if !self.mute {
            self.still_frame();
        }
        self.irqs.set(self.irqs.get() + 1);
        self.in_irq = false;
    }

    /// Each page's display list, from what was drawn since the last
    /// display interrupt (`done`; blits go to the page their clip window is on).
    /// A page erased before it was drawn: its blits. A page not erased
    /// keeps what it had: screens drawn once and then held (the AAMA
    /// advisory, the winning streaks, the biographies, a fight's last
    /// frames); its list goes on from its last one, the new blits added
    /// (unless they are exactly the last ones: a blit never reads what is
    /// under it, so drawing the same ones again changes nothing). Where
    /// that cannot say what the page holds (the CPU wrote into it, it was
    /// never seen erased, or the list grew past HELD_MAX), the page as it
    /// is becomes a picture under the blits that follow.
    fn held_update(&mut self, done: super::list::DisplayList) {
        const HELD_MAX: usize = 2048;
        let page_of = blit_page;
        for p in 0..2 {
            let mut list = super::list::DisplayList::default();
            for (i, b) in done.blits.iter().enumerate() {
                if page_of(b) == p {
                    list.push_moving(*b, done.tags[i], done.motion[i]);
                }
            }
            if self.cpu_dirty[p] {
                // (A few rows written, as between two attract demos: still
                // the page as blits left it; a bitmap writes thousands.)
                const FEW: u32 = 2048;
                self.held_snapshot(p, self.cpu_writes[p] <= FEW);
            } else if p == self.build_page && done.erased {
                list.erased = true;
                list.pure = true;
                list.blank = done.blank;
                let last = list.blits.clone();
                self.held[p] = Some(Held { list, last, age: 0, layers: None });
            } else if !list.blits.is_empty() {
                match &mut self.held[p] {
                    Some(h) if h.list.blits.len() + list.blits.len() <= HELD_MAX => {
                        if list.blits != h.last {
                            // (Nothing held moves.)
                            h.list.blits.extend_from_slice(&list.blits);
                            h.list.tags.extend_from_slice(&list.tags);
                            h.list.motion.extend(list.blits.iter().map(|_| None));
                            h.last = list.blits;
                        }
                    }
                    _ => self.held_snapshot(p, true),
                }
            }
            if let Some(h) = &mut self.held[p] {
                h.age = h.age.saturating_add(1);
                // Settled: its picture a layer a palette, to be made smooth.
                if h.age >= SETTLE && h.layers.is_none() {
                    h.layers = Some(h.list.pics.iter().flat_map(super::still::layers).collect());
                }
            }
        }
    }

    /// Page `p` as it is now becomes its list: one picture (the wide
    /// picture's columns, or VRAM's).
    fn held_snapshot(&mut self, p: usize, blitted: bool) {
        self.wide_flush();
        self.vram_flush();
        let (c0, row0) = self.list_origin();
        let row0 = (row0 & 0xff) | (p as u32) << 8;
        let width = self.picture_width();
        let mut px = Vec::with_capacity(width * HEIGHT);
        for j in 0..HEIGHT {
            let row = (row0 as usize + j) & 0x1ff;
            match &self.wide {
                Some(w) => px.extend((0..width).map(|i| w.buf[row * Wide::STRIDE + ((c0 as usize + i) & 0x3ff)])),
                None => px.extend((0..width).map(|i| self.vram[row * 512 + ((c0 as usize + i) & 0x1ff)])),
            }
        }
        let sprite = super::list::Sprite { w: width as u32, h: HEIGHT as u32, dx: 0, dy: 0, px };
        let hash = super::still::hash(&sprite);
        let blank = sprite.px[0];
        let pic = super::list::Pic { x: c0 as u16, y: row0 as u16, sprite: std::sync::Arc::new(sprite), hash, settled: false };
        let list = super::list::DisplayList { erased: true, pure: true, blank, pics: vec![pic], blitted, ..Default::default() };
        self.held[p] = Some(Held { list, last: Vec::new(), age: 0, layers: None });
        self.cpu_dirty[p] = false;
        self.cpu_writes[p] = 0;
    }

    /// Whether the title's still picture is on screen.
    pub fn title_shown(&self) -> bool {
        self.still_on.is_some()
    }

    /// The display list of the page on screen now: its list at the last
    /// display interrupt and what has been blitted into it since. None when
    /// the CPU wrote into it since (or it was never seen): then the CPU's
    /// picture is to be shown.
    pub fn display_list(&self) -> Option<super::list::DisplayList> {
        let (c0, row0) = self.list_origin();
        let p = (row0 as usize >> 8) & 1;
        if self.cpu_dirty[p] {
            return None;
        }
        if self.still_on == Some(p) {
            // (The page is exactly the title's still: anything blitted is in it.)
            let blank = self.still.page[(HEIGHT - 1) * WIDTH];
            return Some(super::list::DisplayList { erased: true, pure: true, blank, pics: self.still.pics(c0, row0), ..Default::default() });
        }
        let b = &self.building;
        let mut list = if self.build_page == p && b.erased {
            super::list::DisplayList { erased: true, pure: true, blank: b.blank, ..Default::default() }
        } else {
            let h = self.held[p].as_ref()?;
            let mut l = h.list.clone();
            // Its picture plain (under them: any gap their smooth edges
            // leave shows the same pixels), then its layers.
            if let Some(layers) = &h.layers {
                l.pics.extend(layers.iter().map(|q| super::list::Pic { settled: true, ..q.clone() }));
            }
            l
        };
        for (i, bl) in b.blits.iter().enumerate() {
            if blit_page(bl) == p {
                list.push_moving(*bl, b.tags[i], b.motion[i]);
            }
        }
        Some(list)
    }

    /// The title's still picture ([`super::still`]): taken once its page
    /// is drawn; while the shown page is exactly it, the display list is
    /// the still and its margins' patches, and the wide picture's margins
    /// get the patches too.
    fn still_frame(&mut self) {
        if self.wide.is_none() && !self.lists {
            return;
        }
        let wrote = self.vram_writes != self.still_writes;
        self.still_writes = self.vram_writes;
        // bitmap_skipped: a coin cut the picture short.
        // (And the title is attract's: a coin's mode select, drawn where
        // the picture would have been, stays as still as it.)
        let skipped = self.ram_w(0x0106_32F0) != 0 || self.ram_w(0x0106_0960) != 1;
        let (c0, row0) = self.origin_from(self.io[io::DPYSTRT]);
        let margin = self.wide.as_ref().map_or(0, |w| w.margin);
        // (The same page, nothing drawn since it was the still: it is.)
        let now = (self.vram_ops, c0, row0);
        if self.still_on.is_some() && self.still_ops == Some(now) && !skipped && self.still.same(super::bitmaps()) {
            return;
        }
        self.still_ops = None;
        if self.still.looks(super::bitmaps(), wrote, skipped) {
            self.vram_flush();
        }
        let vram = &self.vram;
        let page = || {
            let mut px = Vec::with_capacity(WIDTH * HEIGHT);
            for j in 0..HEIGHT {
                let row = (row0 as usize + j) & 0x1ff;
                px.extend((0..WIDTH).map(|i| vram[row * 512 + ((c0 as usize + i) & 0x1ff)]));
            }
            px
        };
        self.still_on = None;
        if !self.still.frame(super::bitmaps(), wrote, skipped, margin, &self.palette, page) {
            return;
        }
        let blank = self.still.page[(HEIGHT - 1) * WIDTH];
        self.wide_flush();
        if let Some(w) = self.wide.as_mut() {
            // The margins: the erase colour, then the patches.
            for j in 0..HEIGHT {
                let row = ((row0 as usize + j) & 0x1ff) * Wide::STRIDE;
                for x in (0..w.margin).chain(w.margin + WIDTH..w.width()) {
                    w.buf[row + ((c0 as usize + x) & 0x3ff)] = blank;
                }
            }
            for (x, y, s, _) in &self.still.parts[1..] {
                for j in 0..s.h as i32 {
                    let row = ((row0 as i32 + y + j) & 0x1ff) as usize * Wide::STRIDE;
                    for i in 0..s.w as i32 {
                        let v = s.px[(j * s.w as i32 + i) as usize];
                        if v != super::list::NONE {
                            w.buf[row + ((c0 as i32 + x + i) & 0x3ff) as usize] = v;
                        }
                    }
                }
            }
        }
        self.still_on = Some((row0 as usize >> 8) & 1);
        self.still_ops = Some(now);
    }

    /// The wide picture's waiting drawing done ([`Wide::lazy`]).
    pub fn wide_flush(&mut self) {
        if let Some(w) = self.wide.as_mut() {
            w.flush(&self.gfx);
        }
    }

    fn note_missing(&mut self, pc: u32) {
        match self.frame_missing.iter_mut().find(|e| e.0 == pc) {
            Some(e) => e.1 += 1,
            None => self.frame_missing.push((pc, 1)),
        }
    }

    /// display_irq_regs (FF81EBF0): the input ports compared with the last
    /// two samples; switches newly pressed (released for two samples
    /// before) and newly released go on the event queue at 105B970 as
    /// their bit numbers (IN0/IN1 0-31, DSW/IN2 40h-5Fh; releases + 20h).
    fn switch_events(&mut self) {
        for (port, last, before, base) in [(0usize, 0x0105_B990u32, 0x0105_B9B0u32, 0x1Fu32), (2, 0x0105_B9D0, 0x0105_B9F0, 0x5F)] {
            let now = self.ports[port] as u32 | (self.ports[port + 1] as u32) << 16;
            let prev = self.ram_l(last);
            let prev2 = self.ram_l(before);
            self.set_ram_l(before, prev);
            self.set_ram_l(last, now);
            let changed = prev ^ now;
            if changed == 0 {
                continue;
            }
            let pressed = changed & !now & (prev & prev2);
            if changed & !now != 0 {
                self.push_events(pressed, base);
            }
            let released = changed & now;
            if released != 0 {
                self.push_events(released, base + 0x20);
            }
        }
    }

    fn push_events(&mut self, mut bits: u32, base: u32) {
        if bits == 0 {
            return;
        }
        let mut q = self.ram_l(0x0105_B970);
        while bits != 0 {
            if q == 0x0105_BA10 {
                return;
            }
            let n = 31 - bits.leading_zeros();
            bits &= !(1 << n);
            q = q.wrapping_sub(0x10);
            let code = base.wrapping_sub(31 - n);
            self.wr_word_raw(q, code as u16);
        }
        self.set_ram_l(0x0105_B970, q);
    }

    /// Native only: a process block taken from the free list gets its
    /// variables and stack (+100h..+6F0h) zeroed. The original leaves what
    /// the block's last process wrote there, and some code reads fields it
    /// never set (a fighter's attached_obj, +190h): on the board the block
    /// it gets happens to hold 0 there; natively, with other frame pacing,
    /// another block can come up. Reads of such words are reported.
    fn proc_alloc(&mut self, p: u32) {
        for a in (p + PROC_VARS.0..p + PROC_VARS.1).step_by(16) {
            let i = ((a - 0x0100_0000) >> 4) as usize;
            if self.ram[i] != 0 {
                self.stale_was.insert(a, self.ram[i]);
                self.stale[i / 64] |= 1 << (i % 64);
                self.ram[i] = 0;
            }
        }
    }

    fn stale_read(&mut self, a: u32, i: usize) {
        self.stale[i / 64] &= !(1 << (i % 64));
        let was = self.stale_was.remove(&a).unwrap_or(0);
        let off = (a - POOL) % 0x6F0;
        let p = a - off;
        if !self.stale_reads.iter().any(|r| r.1 == off) {
            eprintln!("native: process {p:08X} +{off:X}h read before set (cleared; the block held {was:04X})");
            self.stale_reads.push((p, off, was));
        }
    }

    fn wr_word_raw(&mut self, a: u32, d: u16) {
        if (0x0100_0000..0x0140_0000).contains(&a) {
            self.set_ram_w(a, d);
        }
    }

    /// The wide picture's blits for this frame (see [`Wide`]): background
    /// blocks streamed with a window `margin` wider each side, then the
    /// object walk with its clip window as much wider, all on a
    /// copy-on-write view of memory whose writes are then dropped. Runs
    /// before the real frame, so the walk moves objects as that will.
    fn wide_pass(&mut self) -> ((Vec<frame::Blit>, Vec<u64>), Vec<Option<(i16, i16)>>) {
        let frames = self.frames;
        let erased = self.ram_w(frame::ERASE_ON) != 0;
        let Some(w) = self.wide.as_mut() else { return Default::default() };
        let margin = w.margin;
        // Stream only while the game streams too (its process runs every
        // 8 frames while a stage is up; between stages the layer tables
        // are not to be trusted).
        let n = super::streams();
        if n != w.streams {
            (w.streams, w.streamed_at) = (n, frames);
        }
        // (And only on a screen erased each frame: streaming puts the
        // layers' objects where the layers say, and the continue screen
        // slides its backdrop in with erasing off; drawn where it will end
        // up, it stayed under the slide.)
        let stream = frames.saturating_sub(w.streamed_at) <= 16 && erased;
        let mut regs = self.dma;
        let no_mirror = super::env_flag!("UMK3_NOMIRROR").is_some();
        // No beam, interrupt or stale-word accounting for the pass.
        self.quiet = true;
        let blits = {
            let mut ov = Overlay { board: self, writes: super::FastMap::with_capacity_and_hasher(4096, Default::default()), n: 0, control: None };
            super::set_stream_extra(margin as u32);
            // Any panic (the access limit) gives the pass up: this frame then
            // has no extra scenery. The object walk too: it shares the limit.
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if stream {
                    let mut c = Ctx::new([0; 15], [0; 15], OVERLAY_STACK, 0, &mut ov);
                    // The game's field sizes: 0 = 16 bits sign-extended, 1 = 32.
                    c.setf(16, true, 0);
                    c.setf(32, false, 1);
                    crate::funcs::bg::bg_stream(&mut c);
                }
                super::set_stream_extra(0);
                let (mut b, mut mo) = frame::frame(&mut ov, &mut regs, margin as u16).map(|b| (b, frame::motion())).unwrap_or_default();
                if super::env_flag!("UMK3_NOWIDEPAL").is_none() {
                    wide_palettes(&mut ov, &mut b.0, frames);
                }
                let mut info = if no_mirror { LayerInfo::default() } else { mirror_layers(&mut ov, &b.0, &b.1, margin as i32) };
                if !no_mirror && super::env_flag!("UMK3_NOFILL").is_none() {
                    layer_fill(&mut ov, &mut info, &mut b, &mut mo, margin as i32);
                }
                (b, mo, info)
            }));
            super::set_stream_extra(0);
            match r {
                Ok(b) => b,
                Err(e) => {
                    if super::env_flag!("UMK3_WIDEDBG").is_some() {
                        eprintln!("wide pass: {:?}", e.downcast_ref::<String>());
                    }
                    Default::default()
                }
            }
        };
        self.quiet = false;
        let (mut out, mut motion, info) = blits;
        if let Some(d) = super::env_flag!("UMK3_PANODUMP") {
            pano_dump(std::path::Path::new(&d), self.frames, &info, &out, &self.gfx, &self.palette);
        }
        let floor_src = self.ram_w(FLOOR_SRC) as u32 | (self.ram_w(FLOOR_SRC + 16) as u32) << 16;
        if let Some(w) = self.wide.as_mut() {
            pin_corners(w, &info.layer, &self.gfx, &mut out, &motion);
            mirror_apply(w, &info, &self.rom, &mut self.gfx, &self.palette, &mut out, &mut motion);
            if super::env_flag!("UMK3_NOFLOOREND").is_none() {
                floor_ends(w, floor_src, &self.gfx, &self.palette, &mut out, &mut motion);
            }
            subway_rails(w, &mut out, &mut motion);
            select_margins(&self.gfx, &self.palette, &mut out, &mut motion);
            if super::env_flag!("UMK3_NOTEX").is_none() {
                select_texture(w, &mut self.gfx, &self.palette, &mut out, &mut motion);
            }
            mode_margins(w, &self.gfx, &self.palette, &mut out, &mut motion);
            if super::env_flag!("UMK3_NOTEX").is_none() {
                mode_texture(w, &mut self.gfx, &self.palette, &mut out, &mut motion);
                cont_texture(w, &mut self.gfx, &self.palette, &mut out, &mut motion);
                bio_texture(w, &mut self.gfx, &self.palette, &mut out, &mut motion);
                portal_texture(w, &mut self.gfx, &self.palette, &mut out, &mut motion);
                vs_texture(w, &mut self.gfx, &self.palette, &mut out, &mut motion);
            }
            // UMK3_WIDEDUMP=1: the wide pass's blits each frame (stderr).
            if super::env_flag!("UMK3_WIDEDUMP").is_some() {
                for (b, t) in out.0.iter().zip(&out.1) {
                    eprintln!("wd {} {t:016X} x {} y {} w {} h {} cmd {:04X} off {:04X}{:04X} pal {:04X} clip {} {}", self.frames, col(b[draw::XSTART]), b[draw::YSTART] & 0x1ff, b[draw::WIDTH], b[draw::HEIGHT], b[draw::COMMAND], b[draw::OFFSETHI], b[draw::OFFSETLO], b[draw::PALETTE], b[draw::LEFTCLIP], b[draw::RIGHTCLIP]);
                }
            }
        }
        (out, motion)
    }

    /// How far the game's background palettes are faded: per channel, the
    /// median over its background slots in use of their colours now
    /// against their ROM colours. None: no slot to go by.
    fn bg_fade(&self) -> Option<[f32; 3]> {
        let rom = |a: u32| self.rom[((a - 0xFF80_0000) >> 4) as usize];
        let mut ratios: [Vec<f32>; 3] = Default::default();
        for s in 0x23..WIDE_BANK as u32 {
            let a = PAL_SLOTS + s * 0x40;
            let p = self.ram_l(a);
            if self.ram_w(a + 0x20) == 0 || p < 0xFF80_0000 {
                continue;
            }
            let n = (rom(p) as u32).min(256);
            let (mut have, mut want) = ([0u32; 3], [0u32; 3]);
            for i in 0..n {
                let (h, w) = (rgb5(self.palette[(s << 8 | i) as usize]), rgb5(rom(p + 16 + i * 16)));
                for k in 0..3 {
                    (have[k], want[k]) = (have[k] + h[k], want[k] + w[k]);
                }
            }
            for k in 0..3 {
                if want[k] >= 64 {
                    ratios[k].push(have[k] as f32 / want[k] as f32);
                }
            }
        }
        if ratios.iter().all(|r| r.is_empty()) {
            return None;
        }
        Some(ratios.map(|mut r| {
            r.sort_by(f32::total_cmp);
            r.get(r.len() / 2).copied().map_or(1.0, |v| if (v - 1.0).abs() < 0.04 { 1.0 } else { v })
        }))
    }

    /// The ROM palette at `p`'s colours, faded.
    fn faded(&self, p: u32, fade: [f32; 3]) -> Vec<u16> {
        let rom = |a: u32| self.rom[((a - 0xFF80_0000) >> 4) as usize];
        (0..(rom(p) as u32).min(256))
            .map(|j| {
                let k = rom(p + 16 + j * 16);
                let c = rgb5(k);
                let f = |i: usize| ((c[i] as f32 * fade[i]).round() as u16).min(31);
                k & 0x8000 | f(0) << 10 | f(1) << 5 | f(2)
            })
            .collect()
    }

    /// While the picture is frozen (the wide pass draws nothing: a round's end
    /// fading out), the margins' own palettes go on fading with the game's.
    fn fade_wide_banks(&mut self) {
        let Some(w) = &self.wide else { return };
        let banks: Vec<(usize, u32)> = w.pal_banks.iter().enumerate().filter(|(_, b)| b.0 != 0).map(|(i, b)| (WIDE_BANK as usize + i, b.0)).collect();
        if banks.is_empty() {
            return;
        }
        let Some(fade) = self.bg_fade() else { return };
        for (bank, p) in banks {
            let c = self.faded(p, fade);
            self.palette[bank << 8..][..c.len()].copy_from_slice(&c);
        }
    }

    /// Where the picture's top left is in the display list's coordinates
    /// (VRAM's, or the wide buffer's, columns and rows), from the display
    /// registers as [`Board::scanout`] reads them.
    pub fn list_origin(&self) -> (u32, u32) {
        self.origin_from(self.shown_start())
    }

    fn origin_from(&self, start: u16) -> (u32, u32) {
        let io = &self.io;
        let mut adr = start;
        for vcount in io[io::VEBLNK] as usize..io[io::VSBLNK] as usize {
            let mut dpyadr = adr;
            if io[io::DPYCTL] & 0x0400 == 0 {
                dpyadr ^= 0xfffc;
            }
            if vcount == VIS_Y.0 {
                let row = (dpyadr >> 4) as u32 & 0x1ff;
                let col = ((((dpyadr & 0x007c) << 4) | (io[io::DPYTAP] & 0x3fff)) as usize) << 1;
                let c0 = (col + VIS_X.0).wrapping_sub(io[io::HEBLNK] as usize) & 0x1ff;
                return (c0 as u32, row);
            }
            adr = if adr & 3 == 0 {
                ((adr & 0xfffc).wrapping_sub(io[io::DPYCTL] & 0x03fc)) | (io[io::DPYSTRT] & 3)
            } else {
                (adr & 0xfffc) | (adr.wrapping_sub(1) & 3)
            };
        }
        (0, 0)
    }

    /// The picture's width: WIDTH, or the wide picture's.
    pub fn picture_width(&self) -> usize {
        self.wide.as_ref().map_or(WIDTH, |w| w.width())
    }

    /// The displayed picture ([`Board::picture_width`] x HEIGHT) as RGBA8,
    /// from the TMS34010's display registers as MAME's scanline update
    /// reads them. With [`Board::wide`], from the wide picture: the same
    /// rows, `margin` more columns each side.
    pub fn scanout(&mut self, out: &mut [u8]) {
        self.wide_flush();
        self.vram_flush();
        out.fill(0);
        let io = &self.io;
        if io[io::DPYCTL] & 0x8000 == 0 {
            return;
        }
        let width = self.picture_width();
        let c8 = |v: u16| ((v & 31) << 3 | (v & 31) >> 2) as u8;
        let put = |p: &mut [u8], v: u16| {
            if v == Wide::NONE {
                p.copy_from_slice(&[0, 0, 0, 255]);
                return;
            }
            let c = self.palette[(v & 0x7fff) as usize];
            p.copy_from_slice(&[c8(c >> 10), c8(c >> 5), c8(c), 255]);
        };
        let mut adr = self.shown_start();
        for vcount in io[io::VEBLNK] as usize..io[io::VSBLNK] as usize {
            let mut dpyadr = adr;
            if io[io::DPYCTL] & 0x0400 == 0 {
                dpyadr ^= 0xfffc;
            }
            if (VIS_Y.0..VIS_Y.1).contains(&vcount) {
                let rown = (dpyadr >> 4) as usize & 0x1ff;
                let row = rown << 9;
                let mut col = ((((dpyadr & 0x007c) << 4) | (io[io::DPYTAP] & 0x3fff)) as usize) << 1;
                let line = &mut out[(vcount - VIS_Y.0) * width * 4..][..width * 4];
                if let Some(w) = &self.wide {
                    // The column at the screen's left edge, then the
                    // wide row from `margin` before it.
                    let (heb, hsb) = (io[io::HEBLNK] as usize, io[io::HSBLNK] as usize);
                    if heb <= VIS_X.0 && hsb >= VIS_X.1 {
                        let c0 = (col + VIS_X.0 - heb) & 0x1ff;
                        let wrow = &w.buf[rown * Wide::STRIDE..][..Wide::STRIDE];
                        for (i, p) in line.chunks_mut(4).enumerate() {
                            put(p, wrow[(c0 + i) & 0x3ff]);
                        }
                    }
                } else {
                    for x in io[io::HEBLNK] as usize..io[io::HSBLNK] as usize {
                        if (VIS_X.0..VIS_X.1).contains(&x) {
                            put(&mut line[(x - VIS_X.0) * 4..][..4], self.vram[row + (col & 0x1ff)]);
                        }
                        col += 1;
                    }
                }
            }
            adr = if adr & 3 == 0 {
                ((adr & 0xfffc).wrapping_sub(io[io::DPYCTL] & 0x03fc)) | (io[io::DPYSTRT] & 3)
            } else {
                (adr & 0xfffc) | (adr.wrapping_sub(1) & 3)
            };
        }
    }
}

impl Mem for Board {
    fn set_ie(&mut self, on: bool) {
        self.ie = on;
    }
    fn uncounted(&mut self, on: bool) {
        self.quiet = on;
    }
    fn beam_count(&self) -> u64 {
        self.accesses
    }
    fn irq_count(&self) -> u64 {
        self.irqs.get() as u64
    }
    fn mend(&self) -> bool {
        true
    }
    fn menu(&mut self) -> Option<&mut crate::funcs::mainmenu::Menu> {
        Some(&mut self.menu)
    }
    fn frame_end(&self, pc: u32) -> bool {
        pc == MAIN_IDLE
    }
    fn rd(&mut self, a: u32) -> u16 {
        self.tick();
        match a {
            0x0100_0000..=0x013F_FFFF => {
                let i = ((a - 0x0100_0000) >> 4) as usize;
                if !self.quiet && (POOL..POOL_END).contains(&a) && self.stale[i / 64] & 1 << (i % 64) != 0 {
                    self.stale_read(a, i);
                }
                self.ram[i]
            }
            0xFF80_0000..=0xFFFF_FFFF => self.rom[((a - 0xFF80_0000) >> 4) as usize],
            0x0000_0000..=0x003F_FFFF => self.vram_read(a),
            0x0140_0000..=0x0145_FFFF => self.cmos[((a - 0x0140_0000) >> 4) as usize],
            0x0188_0000..=0x018F_FFFF => self.palette[((a - 0x0188_0000) >> 4) as usize],
            // Register 0 reads as 1; COMMAND bit 15 (busy) is never set.
            0x01A0_0000..=0x01A0_00FF | 0x01A8_0000..=0x01A8_00FF => self.dma[((((a & !0x0008_0000) - 0x01A0_0000) >> 4) as usize & 15).max(1)],
            0x01B0_0000..=0x01B0_001F => self.control,
            0x0160_0000..=0x0160_001F => self.security.read(),
            0x0168_0000..=0x0168_001F => self.sound.read(),
            0x0200_0000..=0x06FF_FFFF => self.gfx_word(a, self.control),
            0x0180_0000..=0x0187_FFFF => match ((a - 0x0180_0000) >> 4) % 8 {
                n @ 0..=3 => self.ports[n as usize],
                4 => (self.security.status as u16) << 12 | self.sound.control(),
                _ => 0xffff,
            },
            IRQ_STACK_BASE..IRQ_STACK_TOP => self.irq_stack[((a - IRQ_STACK_BASE) >> 4) as usize],
            0xC000_0000..=0xC000_01FF => {
                let i = Self::io_index(a);
                match i {
                    // The beam position (read as entropy): anything moving.
                    io::HCOUNT => (self.accesses % 506) as u16,
                    io::VCOUNT => (self.accesses / 506 % 289) as u16,
                    _ => self.io[i],
                }
            }
            _ => 0,
        }
    }

    fn wr(&mut self, a: u32, d: u16) {
        self.tick();
        if let Some(w) = watch() {
            if a & !0x1f == w & !0x1f {
                eprintln!("watch {a:08X} <- {d:04X} (irq {}, irqs {})", self.in_irq, self.irqs.get());
            }
        }
        match a {
            0x0100_0000..=0x013F_FFFF => {
                let i = ((a - 0x0100_0000) >> 4) as usize;
                if (POOL..POOL_END).contains(&a) {
                    self.stale[i / 64] &= !(1 << (i % 64));
                } else if a == PROC_FREE {
                    self.free_head_before = self.ram_l(PROC_FREE);
                } else if a == PROC_FREE + 0x10 {
                    // The free list's head replaced: if by its own next, that block was taken.
                    let (old, new) = (self.free_head_before, self.ram_w(PROC_FREE) as u32 | (d as u32) << 16);
                    if (POOL..POOL_END).contains(&old) && self.ram_l(old) == new {
                        self.proc_alloc(old);
                    }
                }
                self.ram[i] = d;
            }
            0x0000_0000..=0x003F_FFFF => self.vram_write(a, d),
            0x01A0_0000..=0x01A0_00FF | 0x01A8_0000..=0x01A8_00FF => self.dma_write(a, d),
            0x01B0_0000..=0x01B0_001F => self.control = d,
            0x0140_0000..=0x0145_FFFF => {
                if self.cmos_write_enable {
                    self.cmos[((a - 0x0140_0000) >> 4) as usize] = d;
                    self.cmos_write_enable = false;
                }
            }
            0x0148_0000..=0x014F_FFFF => self.cmos_write_enable = true,
            0x0188_0000..=0x018F_FFFF => self.palette[((a - 0x0188_0000) >> 4) as usize] = d,
            0x0180_0000..=0x0187_FFFF => {
                if ((a - 0x0180_0000) >> 4) % 8 == 1 {
                    // bit 4: sound CPU reset, bit 5: security PIC reset
                    if d & 0x10 != 0 {
                        self.sound.reset();
                    }
                    if d & 0x20 != 0 {
                        self.security.reset();
                    }
                }
            }
            0x0160_0000..=0x0160_001F => self.security.write(d & 0xff),
            0x0168_0000..=0x0168_001F => {
                self.sound.log.push((self.frames, d as u8));

                self.sound.write(d & 0xff)
            }
            IRQ_STACK_BASE..IRQ_STACK_TOP => self.irq_stack[((a - IRQ_STACK_BASE) >> 4) as usize] = d,
            0xC000_0000..=0xC000_01FF => self.io[Self::io_index(a)] = d,
            _ => {}
        }
    }
}

const IRQ_STACK_BASE: u32 = IRQ_STACK_TOP - IRQ_STACK_WORDS as u32 * 16;

/// Why `run_frame` stopped.
#[derive(Debug)]
pub enum Stop {
    /// Execution reached an address with no rewrite.
    NoRewrite { pc: u32, from: Vec<u32> },
    /// A rewrite panicked (an untranslated instruction, say).
    Panic { pc: u32, msg: String, from: Vec<u32> },
    /// Too many rewrites ran without reaching the idle pass.
    Runaway { pc: u32, from: Vec<u32> },
}

/// The CPU's registers between rewrites, and the board.
pub struct Machine {
    pub board: Board,
    pub a: [u32; 15],
    pub b: [u32; 15],
    pub sp: u32,
    pub st: u32,
    pub pc: u32,
    /// The last addresses run (newest last).
    history: Vec<u32>,
    /// Rewrites run in total.
    pub steps: u64,
}

/// Rewrites run within one frame before giving up.
const MAX_STEPS_PER_FRAME: u64 = 50_000_000;

impl Machine {
    pub fn new(board: Board) -> Self {
        Machine { board, a: [0; 15], b: [0; 15], sp: 0, st: 0, pc: RESET, history: Vec::new(), steps: 0 }
    }

    /// One frame: the display interrupt (when enabled), then the game code
    /// until the main loop idles with no frame pending (or until another
    /// interrupt came in between, when the code waits inside one rewrite).
    pub fn run_frame(&mut self) -> Result<(), Stop> {
        if !self.board.menu.practice {
            return self.run_frame_inner();
        }
        // Practice: the inputs as the menu deals them out, for this frame.
        let real = self.board.ports;
        let mut ports = real;
        let mut m = std::mem::take(&mut self.board.menu);
        let pokes = m.frame(|a| self.board.ram_w(a), &mut ports);
        self.board.menu = m;
        for (a, v) in pokes {
            self.board.set_ram_w(a, v);
        }
        self.board.ports = ports;
        let r = self.run_frame_inner();
        self.board.ports = real;
        r
    }

    fn run_frame_inner(&mut self) -> Result<(), Stop> {
        // Shown early: the interrupt ran at the end of the last frame, all
        // but its reading the inputs, as they are now.
        if self.board.input_due {
            self.board.read_input();
        } else if self.board.irq_enabled() {
            self.board.display_irq();
        }
        self.board.frame_accesses = 0;
        self.board.frames += 1;
        // The main loop runs with interrupts on.
        self.board.ie = true;
        self.st |= crate::ctx::ST_IE;
        let counter = self.board.irqs.clone();
        let irqs = counter.get();
        let mut c = Ctx::new(self.a, self.b, self.sp, self.st, &mut self.board);
        let mut pc = self.pc;
        let mut n = 0u64;
        let r = loop {
            if pc == MAIN_IDLE && c.rl(FRAMES_PENDING) & 0xffff == 0 {
                break Ok(());
            }
            n += 1;
            if n > MAX_STEPS_PER_FRAME {
                break Err(Stop::Runaway { pc, from: self.history.clone() });
            }
            let Some(f) = crate::funcs::find(pc) else {
                break Err(Stop::NoRewrite { pc, from: self.history.clone() });
            };
            if self.history.len() == 32 {
                self.history.remove(0);
            }
            self.history.push(pc);
            if super::env_flag!("UMK3_TRACE").is_some() {
                let sp = c.sp;
                c.mem.uncounted(true);
                let top = c.rl(sp);
                c.mem.uncounted(false);
                eprintln!("trace {pc:08X} a8 {:08X} a13 {:08X} sp {sp:08X} [{top:08X}] n {}", c.a[8], c.a[13], c.mem.beam_count());
            }
            c.jump = None;
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&mut c)));
            if let Err(e) = res {
                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                break Err(Stop::Panic { pc, msg, from: self.history.clone() });
            }
            pc = match c.jump.take() {
                Some(p) => p,
                None => c.pop(),
            };
            // The interrupt came while the code waited: a frame went by.
            if counter.get() != irqs {
                break Ok(());
            }
        };
        self.steps += n;
        self.a = c.a;
        self.b = c.b;
        self.sp = c.sp;
        self.st = c.st;
        self.pc = pc;
        if self.board.early && r.is_ok() && self.board.irq_enabled() {
            self.board.display_irq_draw();
        }
        r
    }
}

/// UMK3_WATCH=ADDR (hex): report writes to the long at ADDR.
fn watch() -> Option<u32> {
    use std::sync::OnceLock;
    static W: OnceLock<Option<u32>> = OnceLock::new();
    *W.get_or_init(|| std::env::var("UMK3_WATCH").ok().and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok()))
}
