//! The machine's state saved and put back, and a second machine on the
//! same ROMs: what online play (`umk3::net`) needs.
//!
//! Saved is what the game's code can see. Not VRAM: the game does not read
//! back what it drew, and a page that is erased and drawn whole every frame
//! ([`Board::whole`]) needs nothing of the last one. Not the renderer's
//! own state (lists, the wide picture) either.

use super::*;

/// A machine's state at a frame's end ([`Machine::save`]).
#[derive(Default)]
pub struct Saved {
    ram: Vec<u16>,
    cmos: Vec<u16>,
    palette: Vec<u16>,
    irq_stack: Vec<u16>,
    a: [u32; 15],
    b: [u32; 15],
    sp: u32,
    st: u32,
    pc: u32,
    cmos_write_enable: bool,
    dma: [u16; 18],
    control: u16,
    io: [u16; 32],
    security: (u8, usize, u8),
    sound: (Option<u16>, Option<u8>),
    menu: crate::funcs::mainmenu::Menu,
    irqs: u64,
    accesses: u64,
    since_irq: u64,
    frame_accesses: u64,
    frames: u64,
    ie: bool,
    free_head_before: u32,
    input_due: bool,
    drawn_late: bool,
    whole_pages: u32,
    build_page: usize,
}

/// The palette words the game has (the banks past them are the wide
/// picture's own: [`WIDE_BANK`]).
const GAME_PALETTE: usize = WIDE_BANK as usize * 256;

fn copy(to: &mut Vec<u16>, from: &[u16]) {
    to.clear();
    to.extend_from_slice(from);
}

impl Machine {
    /// Saves the state (between two run_frames) into `s`, reusing its memory.
    pub fn save(&self, s: &mut Saved) {
        let b = &self.board;
        copy(&mut s.ram, &b.ram);
        copy(&mut s.cmos, &b.cmos);
        copy(&mut s.palette, &b.palette[..GAME_PALETTE]);
        copy(&mut s.irq_stack, &b.irq_stack);
        (s.a, s.b, s.sp, s.st, s.pc) = (self.a, self.b, self.sp, self.st, self.pc);
        s.cmos_write_enable = b.cmos_write_enable;
        (s.dma, s.control, s.io) = (b.dma, b.control, b.io);
        s.security = (b.security.buff, b.security.idx, b.security.status);
        s.sound = (b.sound.output, b.sound.pending_hi);
        s.menu.clone_from(&b.menu);
        s.irqs = b.irqs.get();
        (s.accesses, s.since_irq, s.frame_accesses, s.frames) = (b.accesses, b.since_irq, b.frame_accesses, b.frames);
        (s.ie, s.free_head_before) = (b.ie, b.free_head_before);
        (s.input_due, s.drawn_late, s.whole_pages, s.build_page) = (b.input_due, b.drawn_late, b.whole_pages, b.build_page);
    }

    /// Puts the state `s` back.
    pub fn restore(&mut self, s: &Saved) {
        let b = &mut self.board;
        b.ram.copy_from_slice(&s.ram);
        b.cmos.copy_from_slice(&s.cmos);
        b.palette[..GAME_PALETTE].copy_from_slice(&s.palette);
        b.irq_stack.copy_from_slice(&s.irq_stack);
        (self.a, self.b, self.sp, self.st, self.pc) = (s.a, s.b, s.sp, s.st, s.pc);
        b.cmos_write_enable = s.cmos_write_enable;
        (b.dma, b.control, b.io) = (s.dma, s.control, s.io);
        (b.security.buff, b.security.idx, b.security.status) = s.security;
        (b.sound.output, b.sound.pending_hi) = s.sound;
        b.menu.clone_from(&s.menu);
        b.irqs.set(s.irqs);
        (b.accesses, b.since_irq, b.frame_accesses, b.frames) = (s.accesses, s.since_irq, s.frame_accesses, s.frames);
        (b.ie, b.free_head_before) = (s.ie, s.free_head_before);
        (b.input_due, b.drawn_late, b.whole_pages, b.build_page) = (s.input_due, s.drawn_late, s.whole_pages, s.build_page);
        // (A panic in a rewrite may have left these.)
        (b.in_irq, b.quiet) = (false, false);
    }
}

impl Saved {
    /// A checksum of the game's state: the same on two machines that have
    /// run the same inputs, however each shows its picture.
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut add = |v: u64| h = (h.rotate_left(5) ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        for m in [&self.ram, &self.cmos] {
            for c in m.chunks_exact(4) {
                add(c[0] as u64 | (c[1] as u64) << 16 | (c[2] as u64) << 32 | (c[3] as u64) << 48);
            }
        }
        for &v in self.a.iter().chain(&self.b).chain([&self.sp, &self.st, &self.pc]) {
            add(v as u64);
        }
        add(self.accesses);
        add(self.irqs);
        h
    }

    /// (For the checks: where two states differ, RAM addresses.)
    pub fn differ(&self, o: &Saved) -> Vec<u32> {
        self.ram.iter().zip(&o.ram).enumerate().filter(|(_, (x, y))| x != y).map(|(i, _)| 0x0100_0000 + i as u32 * 16).collect()
    }
}

impl Board {
    /// Every frame's page is erased and drawn whole, from RAM.
    pub fn whole(&self) -> bool {
        self.whole_pages >= WHOLE_PAGES
    }

    /// game_state (what screen the game is on).
    pub fn game_state(&self) -> u16 {
        self.ram_w(0x0106_0960)
    }

    /// A new machine on this one's ROMs, with its picture's settings: the
    /// graphics ROM (32 MiB) and the wide picture move over until
    /// [`Board::take_back`]. Silent, its CMOS blank.
    pub fn lend(&mut self) -> Machine {
        let mut b = Board::new(&[], std::mem::take(&mut self.gfx));
        b.rom = self.rom.clone();
        b.wide = self.wide.take();
        (b.lists, b.early) = (self.lists, self.early);
        // (Renderers' caches go by the frame number.)
        b.frames = self.frames;
        b.wide_anew();
        Machine::new(b)
    }

    /// What [`Board::lend`] lent comes back.
    pub fn take_back(&mut self, mut b: Board) {
        self.gfx = std::mem::take(&mut b.gfx);
        self.frames = self.frames.max(b.frames);
        self.wide = b.wide.take();
        self.wide_anew();
        // (The wide picture's setting is per board: set_lazy again.)
        let lazy = self.vram_lazy;
        self.vram_lazy = !lazy;
        self.set_lazy(lazy);
    }

    /// The wide picture starts on another board.
    fn wide_anew(&mut self) {
        if let Some(w) = self.wide.as_mut() {
            w.pending.clear();
            w.lazy = self.vram_lazy;
            w.buf.fill(0);
            (w.streams, w.streamed_at) = (super::super::streams(), 0);
            w.pal_banks.fill((0, 0));
        }
    }

    /// The beam moved on by `n`: the game's random numbers come from it.
    pub fn stir(&mut self, n: u64) {
        self.accesses += n;
    }
}
