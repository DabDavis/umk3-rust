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
    pub vram: Vec<u16>,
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
    accesses: u64,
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
    /// Called for each frame that goes by inside a run_frame, with the
    /// frame count and the input ports: sets the inputs; false stops
    /// the run (run_frame reports a Stop::Panic "stopped").
    pub on_inner_frame: Option<Box<dyn FnMut(u64, &mut [u16; 4]) -> bool>>,
    /// frame_task reached code without a rewrite (address, times).
    pub frame_missing: Vec<(u32, u64)>,
    /// Blits drawn last frame.
    pub blits: usize,
    /// The free list head before the low word of a new value was written.
    free_head_before: u32,
    /// Process words cleared from non-zero by proc_alloc and not written
    /// since (bit per RAM word), with what they held.
    stale: Vec<u64>,
    stale_was: std::collections::HashMap<u32, u16>,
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
        self.accesses += 1;
        if self.in_irq {
            return;
        }
        self.frame_accesses += 1;
        if self.frame_accesses == STUCK_ACCESSES && self.on_inner_frame.is_none() {
            // Unwinds to run_frame, which reports where.
            panic!("stuck: {STUCK_ACCESSES} memory accesses in one frame (a wait for input or hardware?)");
        }
        if self.frame_accesses % INLINE_IRQ_ACCESSES == 0 {
            self.frames += 1;
            let n = self.frames;
            if let Some(f) = self.on_inner_frame.as_mut() {
                if !f(n, &mut self.ports) {
                    panic!("stopped");
                }
            }
        }
        self.since_irq += 1;
        if self.since_irq >= INLINE_IRQ_ACCESSES && self.ie && self.irq_enabled() {
            self.display_irq();
        }
    }

    fn vram_read(&self, a: u32) -> u16 {
        let o = ((a >> 4) as usize & 0x3_ffff) * 2;
        let (p0, p1) = (self.vram[o], self.vram[o + 1]);
        if self.control & 0x0800 != 0 {
            (p0 & 0x00ff) | (p1 << 8)
        } else {
            (p0 >> 8) | (p1 & 0xff00)
        }
    }

    fn vram_write(&mut self, a: u32, d: u16) {
        let o = ((a >> 4) as usize & 0x3_ffff) * 2;
        if self.control & 0x0800 != 0 {
            let pal = self.dma[DMA_PALETTE];
            self.vram[o] = (d & 0xff) | (pal & 0xff) << 8;
            self.vram[o + 1] = (d >> 8) | (pal & 0xff00);
        } else {
            self.vram[o] = (self.vram[o] & 0xff) | (d & 0xff) << 8;
            self.vram[o + 1] = (self.vram[o + 1] & 0xff) | (d & 0xff00);
        }
    }

    fn dma_reg(&self, a: u32) -> usize {
        const MAP: [[usize; 16]; 2] =
            [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 16, 17, 14, 15], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]];
        let bank = (self.dma[DMA_CONFIG] >> 5) as usize & 1;
        MAP[bank][((a & !0x0008_0000) - 0x01A0_0000) as usize >> 4 & 15]
    }

    /// A blitter register write; a COMMAND with bit 15 draws at once.
    fn dma_write(&mut self, a: u32, d: u16) {
        let r = self.dma_reg(a);
        self.dma[r] = d;
        if r == DMA_COMMAND && d & 0x8000 != 0 {
            draw::execute(&self.dma, &self.gfx, &mut self.vram);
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

    /// The display interrupt (display_irq, FF81DDB0), natively.
    pub fn display_irq(&mut self) {
        self.in_irq = true;
        self.since_irq = 0;
        // A frame of sound goes with each frame of picture.
        self.sound.frame();
        // Palette entry 3Fh of palette 0 from 105D7E0.
        self.palette[0x3f] = self.ram_w(0x0105_D7E0);
        // Page flip: show the page drawn last frame, draw into the other.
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
        if mode >= 0 {
            self.io[io::DPYADR] = a0;
            self.io[io::DPYSTRT] = a0;
            self.set_ram_l(PAGE_Y, b2);
        }
        self.dma_write(0x01A0_00C0, b3 as u16);
        self.dma_write(0x01A0_00D0, (b3 >> 16) as u16);
        if self.ram_w(frame::ERASE_ON) != 0 {
            let y = self.ram_l(PAGE_Y);
            frame::erase_page(&mut self.vram, y);
        }
        if let Some(pc) = self.irq_call(PAL_QUEUE_FLUSH) {
            self.note_missing(pc);
        }
        let n = self.ram_w(FRAMES_PENDING).wrapping_add(1);
        self.set_ram_w(FRAMES_PENDING, n);
        let n = self.ram_w(FRAME_COUNT).wrapping_add(1);
        self.set_ram_w(FRAME_COUNT, n);
        self.switch_events();
        if self.ram_w(FRAME_TASK_ON) != 0 {
            let mut regs = self.dma;
            let r = frame::frame(self, &mut regs);
            // Every blit is done at once: the blitter is idle.
            regs[DMA_COMMAND] &= 0x7fff;
            match r {
                Ok(blits) => {
                    self.dma = regs;
                    for b in &blits {
                        draw::execute(b, &self.gfx, &mut self.vram);
                    }
                    self.blits = blits.len();
                }
                Err(pc) => {
                    self.dma = regs;
                    self.note_missing(pc);
                }
            }
        }
        if let Some(pc) = self.irq_call(COIN_DEBOUNCE) {
            self.note_missing(pc);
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
        self.irqs.set(self.irqs.get() + 1);
        self.in_irq = false;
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

    /// The displayed picture (WIDTH x HEIGHT) as RGBA8, from the TMS34010's
    /// display registers as MAME's scanline update reads them.
    pub fn scanout(&self, out: &mut [u8]) {
        out.fill(0);
        let io = &self.io;
        if io[io::DPYCTL] & 0x8000 == 0 {
            return;
        }
        let c8 = |v: u16| ((v & 31) << 3 | (v & 31) >> 2) as u8;
        let mut adr = io[io::DPYSTRT];
        for vcount in io[io::VEBLNK] as usize..io[io::VSBLNK] as usize {
            let mut dpyadr = adr;
            if io[io::DPYCTL] & 0x0400 == 0 {
                dpyadr ^= 0xfffc;
            }
            if (VIS_Y.0..VIS_Y.1).contains(&vcount) {
                let row = ((dpyadr >> 4) as usize) << 9 & 0x3fe00;
                let mut col = ((((dpyadr & 0x007c) << 4) | (io[io::DPYTAP] & 0x3fff)) as usize) << 1;
                let line = &mut out[(vcount - VIS_Y.0) * WIDTH * 4..][..WIDTH * 4];
                for x in io[io::HEBLNK] as usize..io[io::HSBLNK] as usize {
                    if (VIS_X.0..VIS_X.1).contains(&x) {
                        let c = self.palette[(self.vram[row + (col & 0x1ff)] & 0x7fff) as usize];
                        let p = &mut line[(x - VIS_X.0) * 4..][..4];
                        p.copy_from_slice(&[c8(c >> 10), c8(c >> 5), c8(c), 255]);
                    }
                    col += 1;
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
    fn rd(&mut self, a: u32) -> u16 {
        self.tick();
        match a {
            0x0100_0000..=0x013F_FFFF => {
                let i = ((a - 0x0100_0000) >> 4) as usize;
                if (POOL..POOL_END).contains(&a) && self.stale[i / 64] & 1 << (i % 64) != 0 {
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
            0x0200_0000..=0x06FF_FFFF => {
                let o = 0x80_0000 * ((self.control as usize >> 8) & 3) + ((a - 0x0200_0000) >> 4) as usize * 2;
                self.gfx.get(o..o + 2).map_or(0xffff, |b| u16::from_le_bytes([b[0], b[1]]))
            }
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
        if self.board.irq_enabled() {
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
            if std::env::var_os("UMK3_TRACE").is_some() {
                let sp = c.sp;
                let top = c.rl(sp);
                eprintln!("trace {pc:08X} a8 {:08X} a13 {:08X} sp {sp:08X} [{top:08X}]", c.a[8], c.a[13]);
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
        r
    }
}

/// UMK3_WATCH=ADDR (hex): report writes to the long at ADDR.
fn watch() -> Option<u32> {
    use std::sync::OnceLock;
    static W: OnceLock<Option<u32>> = OnceLock::new();
    *W.get_or_init(|| std::env::var("UMK3_WATCH").ok().and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok()))
}
