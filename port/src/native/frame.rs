//! The frame's drawing, done natively: what the display interrupt's
//! `frame_task` (FF8049B0), the object walk (FF804000-FF8045C0) and the DMA
//! interrupt (FF8045D0) do together, without the interrupts.
//!
//! On the board, `frame_task` pushes one 6-long entry per visible object
//! onto a queue below 101F700 and kicks the blitter (TRAP 1); the DMA
//! interrupt copies each entry into the blitter's registers as the
//! previous blit finishes. Blits the processes queued at 102D6F0 are
//! written straight into the registers whenever the blitter is idle, the
//! HUD's fixed blits go on the queue last, and when the queue runs dry the
//! DMA interrupt redraws the fighters' shadows (`video_init_regs`).
//!
//! Here the queue pushes still go to RAM (the floor's hook pushes its rows
//! the same way), and the queue is drained at once into a [`Capture`],
//! which records every blit started (the 18 blitter registers at the
//! COMMAND write). Order: world layers (the shadows right after the floor,
//! or else before the fighters' layer), the processes' blits, the HUD:
//! what an infinitely fast blitter would do. (The board's shadows land
//! wherever its queue first runs dry; often the floor's rows then cover
//! them.)

use crate::ctx::{Cc, Ctx, Mem};

/// Blitter registers 01A00000-01A000FF (and the mirror 01A80000).
const DMA: u32 = 0x01A0_0000;
const DMA_STATUS: u32 = 0x01A0_0010;
const DMA_COMMAND: usize = 1;
const DMA_CONFIG: usize = 15;
/// Blits queued by processes: 5 longs each, pushed downward from 102D6F0;
/// the pointer (also where the DMA queue starts, see blit_regs_init).
const BLIT_QUEUE_PTR: u32 = 0x0101_F700;
const BLIT_QUEUE_LOCK: u32 = 0x0101_F720;
const BLIT_QUEUE_BASE: u32 = 0x0102_D6F0;
const FRAME_HOOK: u32 = 0x0105_D850;
const PAGE_Y: u32 = 0x0105_D7C0;
const WORLD_LAYERS: u32 = 0x0105_D830;
const CLIP_UL: u32 = 0x0106_08E0;
const CLIP_LR: u32 = 0x0106_0900;
const FREEZE: u32 = 0x0106_2170;
const HUD_ON: u32 = 0x0106_2120;
const HUD_BLITS: u32 = 0x0105_F2F0;
const SHADOWS_ON: u32 = 0x0105_F350;
/// Private stack for the frame's calls (kept out of game RAM).
const STACK_TOP: u32 = 0x0F00_0000;
const STACK_WORDS: usize = 0x400;

thread_local! {
    /// Queue entries pushed this frame (their lowest address) and whose
    /// they are (see [`tag_entry`]).
    static TAGS: std::cell::RefCell<super::FastMap<u32, u64>> = Default::default();
    /// The tag of the blits started now.
    static CUR: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// How far the queue entries' objects moved on screen this frame
    /// (pixels, x/y), by entry address; and the blits' (see [`motion`]).
    static MOVES: std::cell::RefCell<super::FastMap<u32, (i16, i16)>> = Default::default();
    static CUR_MOVE: std::cell::Cell<Option<(i16, i16)>> = const { std::cell::Cell::new(None) };
    static MOTION: std::cell::RefCell<Vec<Option<(i16, i16)>>> = Default::default();
    /// Each object layer's scroll (y:x) when last drawn, by list head, and
    /// whether this frame keeps them (not the wide screen's throwaway pass).
    static SCROLLS: std::cell::RefCell<super::FastMap<u32, u32>> = Default::default();
    static KEEP_SCROLLS: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// For each blit of the last [`frame`] call: how far what it draws moved
/// on screen this frame (its velocity, less its layer's scrolling), when
/// known (objects; not floor rows or shadows). A renderer drawing between
/// two game frames moves it back by part of this.
pub fn motion() -> Vec<Option<(i16, i16)>> {
    MOTION.with(|m| m.borrow().clone())
}

/// Names the queue entry just pushed at `addr` (its lowest address):
/// `tag` says what it draws, the same each frame (an object and its
/// part, a floor row), so a renderer can follow it from frame to frame.
pub fn tag_entry(addr: u32, tag: u64) {
    TAGS.with(|t| t.borrow_mut().insert(addr, tag));
}

/// Tags of the fighters' shadows: `TAG_SHADOW | the fighter's object`
/// (made unique by the occurrence count in the top byte).
const TAG_SHADOW: u64 = 0x5AD0 << 48;

/// fighter_shadow is drawing `obj`'s shadow: its rows' tags name it, so a
/// renderer can move the shadow with its fighter.
pub fn shadow_owner(obj: u32) {
    CUR.with(|c| {
        if c.get() >> 48 == TAG_SHADOW >> 48 {
            c.set(TAG_SHADOW | obj as u64);
        }
    });
}
/// Floor rows: `TAG_FLOOR | rows left`.
pub const TAG_FLOOR: u64 = 0xF100 << 48;
/// Set in an object's tag (bit 0 of its address, always 0) when it is a
/// background layer's block: scenery, which a renderer drawing between
/// two game frames may draw under the picture where it is now, so that
/// seams between blocks and layers moving differently show scenery.
pub const TAG_SCENERY: u64 = 1 << 32;

/// Whether `tag` is scenery: a background block or a floor row.
pub fn is_scenery(tag: u64) -> bool {
    // A floor row's tag: F1h (made unique in the top byte), 0, rows left.
    tag & TAG_SCENERY != 0 || (tag != 0 && (tag >> 32) & 0xFF_FFFF == 0)
}

/// The background layers' table: per layer (80h bits), the address of its
/// block flag bytes + 8 (a block's object holds its flag's address at +20h).
const BG_LAYER_TABLE: u32 = 0xFF94_7CD0;
const BG_FLAGS_LEN: u32 = 0xC80;

/// One blit: the 18 blitter registers when it was started (MAME's
/// DMA_* numbering: 0 LRSKIP, 1 COMMAND, 2/3 OFFSET, 4/5 X/YSTART,
/// 6/7 WIDTH/HEIGHT, 8 PALETTE, 9 COLOR, 10/11 SCALE, 12-17 clips/CONFIG).
pub type Blit = [u16; 18];

/// Memory for the frame code: game memory, except that the blitter's
/// registers are kept here (a COMMAND write with bit 15 records a blit),
/// its status always reads idle, the CPU's interrupt registers are
/// ignored, and 0F000000+ is a private stack.
pub struct Capture<'a> {
    pub mem: &'a mut dyn Mem,
    /// Pixels added on each side of the object walk's clip window (wide
    /// screen; the game's RAM keeps its own window).
    pub widen: u16,
    pub regs: [u16; 18],
    pub blits: Vec<Blit>,
    /// Each blit's tag (0: none; see [`tag_entry`]), made unique within
    /// the frame by its occurrence count in the top byte.
    pub tags: Vec<u64>,
    seen: super::FastMap<u64, u64>,
    stack: Vec<u16>,
}

impl<'a> Capture<'a> {
    pub fn new(mem: &'a mut dyn Mem, regs: [u16; 18]) -> Self {
        Capture { mem, widen: 0, regs, blits: Vec::new(), tags: Vec::new(), seen: Default::default(), stack: vec![0; STACK_WORDS] }
    }

    fn reg(&self, a: u32) -> usize {
        const MAP: [[usize; 16]; 2] =
            [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 16, 17, 14, 15], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]];
        let bank = (self.regs[DMA_CONFIG] >> 5) as usize & 1;
        MAP[bank][((a & !0x0008_0000) - DMA) as usize >> 4 & 15]
    }
}

fn is_dma(a: u32) -> bool {
    (0x01A0_0000..0x01A0_0100).contains(&a) || (0x01A8_0000..0x01A8_0100).contains(&a)
}

impl Mem for Capture<'_> {
    fn rd(&mut self, a: u32) -> u16 {
        if (STACK_TOP - (STACK_WORDS as u32) * 16..STACK_TOP).contains(&a) {
            return self.stack[((a - (STACK_TOP - STACK_WORDS as u32 * 16)) >> 4) as usize];
        }
        if a & !0x0008_0000 == DMA_STATUS {
            return 0;
        }
        if is_dma(a) {
            return self.regs[self.reg(a)];
        }
        if self.widen != 0 {
            // The window's x halves (signed: the walk compares with SUBXY).
            if a == CLIP_UL {
                return self.mem.rd(a).wrapping_sub(self.widen);
            }
            if a == CLIP_LR {
                return self.mem.rd(a).wrapping_add(self.widen);
            }
        }
        self.mem.rd(a)
    }

    fn wr(&mut self, a: u32, d: u16) {
        if (STACK_TOP - (STACK_WORDS as u32) * 16..STACK_TOP).contains(&a) {
            self.stack[((a - (STACK_TOP - STACK_WORDS as u32 * 16)) >> 4) as usize] = d;
            return;
        }
        if is_dma(a) {
            let r = self.reg(a);
            self.regs[r] = d;
            if r == DMA_COMMAND && d & 0x8000 != 0 {
                self.blits.push(self.regs);
                let mut t = CUR.with(|c| c.get());
                if t != 0 {
                    let n = self.seen.entry(t).or_insert(0);
                    t ^= *n << 56;
                    *n += 1;
                }
                self.tags.push(t);
                MOTION.with(|m| m.borrow_mut().push(CUR_MOVE.with(|c| c.get())));
            }
            return;
        }
        if (0xC000_0000..0xC000_0200).contains(&a) {
            // The CPU's I/O registers (interrupt enables): not used here.
            return;
        }
        self.mem.wr(a, d)
    }
}

/// One frame's drawing: runs `frame_task` natively on `mem` (object
/// positions and scrolls move as on the board) and returns the blits, with
/// the blitter registers left in `regs`. Err(pc) if it reached code that
/// has no rewrite.
/// `widen`: pixels added to each side of the window objects are culled
/// against (0: the game's own window).
pub fn frame(mem: &mut dyn Mem, regs: &mut [u16; 18], widen: u16) -> Result<(Vec<Blit>, Vec<u64>), u32> {
    TAGS.with(|t| t.borrow_mut().clear());
    MOVES.with(|t| t.borrow_mut().clear());
    MOTION.with(|t| t.borrow_mut().clear());
    KEEP_SCROLLS.with(|k| k.set(widen == 0));
    CUR.with(|c| c.set(0));
    CUR_MOVE.with(|c| c.set(None));
    let mut cap = Capture::new(mem, *regs);
    cap.widen = widen;
    let r = {
        let mut c = Ctx::new([0; 15], [0; 15], STACK_TOP - 0x40, 0, &mut cap);
        c.setf(16, true, 0);
        c.setf(32, false, 1);
        frame_task(&mut c);
        match c.jump {
            Some(pc) => Err(pc),
            None => Ok(()),
        }
    };
    *regs = cap.regs;
    CUR.with(|c| c.set(0));
    r.map(|_| (cap.blits, cap.tags))
}

/// Calls a code pointer that must have a rewrite.
fn call(c: &mut Ctx, addr: u32) -> bool {
    match crate::funcs::find(addr) {
        Some(f) => c.call(f, 0),
        None => {
            c.jump = Some(addr);
            true
        }
    }
}

fn frame_task(c: &mut Ctx) {
    // The frame hook (world_scroll, dark_scroll, ...).
    c.a[0] = c.ld(FRAME_HOOK, 1);
    if !c.z() {
        let h = c.a[0];
        if call(c, h) {
            return;
        }
    }
    // The fighters kept inside the world.
    c.a[0] = c.ld(0x0105_F480, 0);
    c.a[0] = c.add(c.a[0], 0x3A);
    c.a[1] = c.ld(0x0105_F490, 0);
    c.a[1] = c.add(c.a[1], 0x15F);
    c.a[4] = c.clr();
    for p in [0x0106_09D0, 0x0106_1580] {
        c.a[2] = c.ld(p, 1);
        if !c.z() && c.call(crate::funcs::push::fighter_clamp_x, 0) {
            return;
        }
    }
    // Layer scrolls: 4 layers' x += xvel, then 5 more.
    for (vel, pos, n) in [(0x0105_D8B0u32, 0x0105_D9D0u32, 4u32), (0x0105_D930, 0x0105_DA50, 5)] {
        for i in 0..n {
            let v = c.rl(vel + i * 0x20);
            let x = c.rl(pos + i * 0x20).wrapping_add(v);
            c.wl(pos + i * 0x20, x);
        }
    }
    // (the ROM's MOVE A0,@scroll_xvel after ADD A0,A1: scroll_x is not
    // moved here, scroll_xvel is rewritten as it was)
    c.a[0] = c.ld(0x0105_D9B0, 1);
    c.a[1] = c.ld(0x0105_DAD0, 1);
    c.a[1] = c.add(c.a[1], c.a[0]);
    c.st_(0x0105_D9B0, 1, c.a[0]);
    c.a[7] = c.ld(0x0105_D870, 1);
    c.a[4] = c.ld(0x0105_D890, 1);
    c.a[4] = c.add(c.a[4], c.a[7]);
    c.st_(0x0105_D890, 1, c.a[4]);
    if c.call(crate::funcs::boot::blit_regs_init, 0) {
        return;
    }
    c.a[5] = c.ld(PAGE_Y, 1);
    c.b[4] = c.ld(WORLD_LAYERS, 1);
    if !c.z() {
        c.a[14] = c.ld(CLIP_UL, 1);
        c.b[0] = c.ld(FREEZE, 0);
        // The board draws the shadows whenever its DMA queue runs dry. With
        // a floor that is right after the floor's rows; without one it is
        // before the first layer, which then covers them: the arcade shows
        // no shadows on the floorless stages (0Ah, the Portal 10h).
        if !shadows_done(c) && !has_floor(c, c.b[4]) {
            shadows(c);
        }
        'layers: loop {
            c.a[3] = c.mov(c.b[4]);
            loop {
                let a = c.a[3];
                c.a[3] = a.wrapping_add(0x20);
                c.a[0] = c.ld(a, 1);
                if c.z() {
                    break 'layers;
                }
                if c.cc(Cc::Mi) {
                    // A display-list hook (floor_draw, dl_y_scroll, ...).
                    let a = c.a[3];
                    c.a[3] = a.wrapping_add(0x20);
                    c.a[2] = c.ld(a, 1);
                    let h = c.a[2];
                    if call(c, h) {
                        return;
                    }
                    if h == FLOOR_DRAW && !shadows_done(c) {
                        // The floor's rows, then the shadows on it.
                        drain(c);
                        shadows(c);
                    }
                    continue;
                }
                // A0 = the object list's head, then the layer's x.
                let a = c.a[3];
                c.a[3] = a.wrapping_add(0x20);
                c.a[13] = c.ld(a, 1);
                c.a[13] = c.ld(c.a[13], 0);
                c.a[4] = c.movx(c.a[13], c.a[4]);
                c.a[13] = c.ld(CLIP_LR, 1);
                c.b[4] = c.mov(c.a[3]);
                objects(c);
                break;
            }
        }
    }
    drain(c);
    // The processes' blits (written straight into the registers).
    c.sp = c.sp.wrapping_sub(0x20);
    c.st_(c.sp, 1, c.a[1]);
    c.a[0] = c.ld(BLIT_QUEUE_LOCK, 0);
    if c.z() {
        c.a[2] = c.ld(BLIT_QUEUE_PTR, 1);
        c.a[1] = c.movi(BLIT_QUEUE_BASE);
        c.st_(BLIT_QUEUE_PTR, 1, c.a[1]);
        c.a[1] = c.add(c.a[1], 0xA0);
        loop {
            c.a[1] = c.sub(c.a[1], 0x140);
            c.cmp(c.a[1], c.a[2]);
            if !c.cc(Cc::Hs) {
                break;
            }
            let p = c.a[1];
            c.a[12] = c.rl(p);
            c.a[11] = c.rl(p + 0x20);
            c.a[10] = c.rl(p + 0x40);
            c.a[9] = c.rl(p + 0x60);
            c.a[8] = c.rl(p + 0x80);
            c.a[1] = p + 0xA0;
            c.a[10] = c.addxy(c.a[10], c.a[5]);
            c.a[12] = c.rl_(c.a[12], 0x10);
            let entry = [0x0100_0100, c.a[8], c.a[9], c.a[10], c.a[11], c.a[12]];
            start(c, entry);
        }
    }
    c.mmfm_sp(&[1]);
    // The HUD's fixed blits.
    c.a[0] = c.ld(HUD_ON, 0);
    if !c.z() {
        c.a[9] = c.clr();
        c.a[0] = c.ld(HUD_BLITS, 1);
        loop {
            let p = c.a[0];
            c.a[8] = c.rl(p);
            c.a[7] = c.rl(p + 0x20);
            c.a[6] = c.rl(p + 0x40);
            c.a[4] = c.rl(p + 0x60);
            c.a[3] = c.rl(p + 0x80);
            c.a[2] = c.rl(p + 0xA0);
            c.a[0] = p + 0xC0;
            c.cmpxy(c.a[9], c.a[4]);
            if !c.cc(Cc::Mi) {
                c.a[6] = c.add(c.a[6], c.a[5]);
                for r in [2, 3, 4, 6, 7, 8] {
                    c.a[1] = c.a[1].wrapping_sub(0x20);
                    let (a, v) = (c.a[1], c.a[r]);
                    c.wl(a, v);
                }
                c.b[13] = c.inc(c.b[13], 1);
            }
            c.cmp(c.a[0], HUD_BLITS);
            if !c.cc(Cc::Lo) {
                break;
            }
        }
        drain(c);
    }
    if !shadows_done(c) {
        shadows(c);
    }
}

const FLOOR_DRAW: u32 = 0xFF80_0000;

/// Whether the world's layer table (as the walk reads it: a hook is a
/// negative long and its address, a layer its list head and x) calls the floor.
fn has_floor(c: &mut Ctx, table: u32) -> bool {
    let mut p = table;
    for _ in 0..64 {
        let v = c.rl(p);
        if v == 0 {
            break;
        }
        if v & 0x8000_0000 != 0 && c.rl(p + 0x20) == FLOOR_DRAW {
            return true;
        }
        p += 0x40;
    }
    false
}

/// Set while this frame's shadows are drawn (a private flag in the stack area).
fn shadows_done(c: &mut Ctx) -> bool {
    c.rl(STACK_TOP - 0x20) == 1
}

/// The DMA interrupt with its queue empty: the blitter's registers reset
/// and the fighters' shadows drawn (video_init_regs), once a frame.
fn shadows(c: &mut Ctx) {
    c.wl(STACK_TOP - 0x20, 1);
    // The caller's registers survive: without a floor this runs inside the
    // layer walk, whose A0 is the next object list's head.
    let save = (c.a, c.b, c.st);
    if c.rl(SHADOWS_ON) & 0xFFFF == 0 {
        return;
    }
    c.a[5] = c.ld(PAGE_Y, 1);
    c.a[4] = c.ld(0x0105_D890, 1);
    CUR.with(|c| c.set(TAG_SHADOW));
    let jumped = c.call(crate::funcs::boot::video_init_regs, 0);
    CUR.with(|c| c.set(0));
    if jumped {
        return;
    }
    (c.a, c.b, c.st) = save;
}

/// Starts a blit from a queue entry (the 6 longs as pushed: A6, A8, A9,
/// A10, A11, A12 = registers 10/11, 8/9, 6/7, 4/5, 2/3, 0/1; COMMAND last,
/// as the DMA interrupt writes them).
fn start(c: &mut Ctx, e: [u32; 6]) {
    let mut a = DMA + 0xC0;
    for v in e {
        a -= 0x20;
        c.wl(a, v);
    }
}

/// The DMA interrupt's work: every entry on the queue (B14 down to A1),
/// oldest first.
fn drain(c: &mut Ctx) {
    while c.b[14] != c.a[1] {
        let mut e = [0; 6];
        for v in e.iter_mut() {
            c.b[14] = c.b[14].wrapping_sub(0x20);
            *v = c.rl(c.b[14]);
        }
        let t = TAGS.with(|t| t.borrow_mut().remove(&c.b[14])).unwrap_or(0);
        let m = MOVES.with(|t| t.borrow_mut().remove(&c.b[14]));
        CUR.with(|c| c.set(t));
        CUR_MOVE.with(|c| c.set(m));
        start(c, e);
        CUR.with(|c| c.set(0));
        CUR_MOVE.with(|c| c.set(None));
    }
    c.b[13] = 0;
}

/// The object walk (blit_list_next, FF8045A0, and its body at FF804000):
/// A0 = the list head, A4 = the layer's scroll (y:x), A5 = the page's y,
/// A13/A14 = the clip corners (y:x), B0 = frozen (no velocities), A1 =
/// the queue pointer. Each visible object (or each part of a multi-part
/// one) is pushed as a queue entry.
fn objects(c: &mut Ctx) {
    // How far this layer scrolled since it was last drawn (y:x).
    let (head, scroll) = (c.a[0], c.a[4]);
    let last = SCROLLS.with(|s| {
        let mut s = s.borrow_mut();
        let last = s.get(&head).copied();
        if KEEP_SCROLLS.with(|k| k.get()) {
            s.insert(head, scroll);
        }
        last
    });
    let flags: [u32; 8] = std::array::from_fn(|i| c.rl(BG_LAYER_TABLE + i as u32 * 0x80).wrapping_sub(8));
    let dscroll = last.map(|l| ((scroll as u16).wrapping_sub(l as u16) as i16, ((scroll >> 16) as u16).wrapping_sub((l >> 16) as u16) as i16));
    'next: loop {
        c.a[0] = c.ld(c.a[0], 1);
        if c.z() {
            return;
        }
        // Position += velocity (unless frozen).
        let o = c.a[0];
        c.a[12] = c.rl(o + 0x40);
        c.a[11] = c.rl(o + 0x60);
        c.a[9] = c.rl(o + 0x80);
        c.a[8] = c.rl(o + 0xA0);
        let (x0, y0) = (c.a[9], c.a[8]);
        c.b[0] = c.mov(c.b[0]);
        if c.z() {
            c.a[9] = c.add(c.a[9], c.a[12]);
            c.a[8] = c.add(c.a[8], c.a[11]);
            let (x, y) = (c.a[9], c.a[8]);
            c.wl(o + 0xA0, y);
            c.wl(o + 0x80, x);
        }
        // Moved on screen: by its velocity, and against the scrolling
        // unless it is fixed to the screen (flags bit 0).
        let fixed = c.rl(o + 0x160) & 1 != 0;
        let moved = match (dscroll, fixed) {
            (None, false) => None,
            (d, _) => {
                let (sx, sy) = if fixed { (0, 0) } else { d.unwrap() };
                let dx = ((c.a[9] >> 16) as i16).wrapping_sub((x0 >> 16) as i16).wrapping_sub(sx);
                let dy = ((c.a[8] >> 16) as i16).wrapping_sub((y0 >> 16) as i16).wrapping_sub(sy);
                Some((dx, dy))
            }
        };
        c.a[10] = c.mov(c.a[8]);
        c.a[9] = c.srl(c.a[9], 0x10);
        c.a[10] = c.movx(c.a[9], c.a[10]);
        c.a[12] = c.rl(o + 0xE0);
        c.a[11] = c.rl(o + 0x100);
        c.a[9] = c.rl(o + 0x120);
        c.a[8] = c.rl(o + 0x140);
        c.a[7] = c.rl(o + 0x160);
        c.a[6] = c.rl(o + 0x180);
        c.a[3] = o + 0x1A0;
        if !c.btst(c.a[7], 0) {
            c.a[10] = c.subxy(c.a[10], c.a[4]);
        }
        c.a[3] = c.clr();
        let multi = c.btst(c.a[7], 1);
        if multi {
            if c.btst(c.a[7], 5) {
                continue 'next;
            }
            c.a[3] = c.ld(o + 0x1A0, 1);
            c.b[3] = c.mov(c.a[10]);
        }
        loop {
            if multi {
                // The next part: image, size, flags (high half of A12), offset.
                c.a[10] = c.mov(c.b[3]);
                let p = c.a[3];
                c.a[11] = c.ld(p, 1);
                if c.z() {
                    continue 'next;
                }
                c.a[9] = c.ld(p + 0x20, 1);
                c.a[2] = c.ld(p + 0x40, 0);
                c.a[2] = c.sll(c.a[2], 0x10);
                c.a[12] = c.and(c.a[12], 0x803F_FFFF);
                c.a[12] = c.or(c.a[12], c.a[2]);
                c.a[2] = c.ld(p + 0x50, 1);
                c.a[3] = p + 0x70;
                c.a[10] = c.subxy(c.a[10], c.a[2]);
            }
            // Clip: wholly outside the window -> skipped.
            c.a[2] = c.mov(c.a[10]);
            c.a[2] = c.addxy(c.a[2], c.a[9]);
            c.a[2] = c.subxy(c.a[2], c.a[14]);
            let out = c.cc(Cc::Lo) || c.cc(Cc::Vs) || {
                c.b[1] = c.mov(c.a[2]);
                c.a[2] = c.mov(c.a[10]);
                c.a[2] = c.subxy(c.a[2], c.a[13]);
                c.cc(Cc::Hi) || c.cc(Cc::Ge)
            };
            if out {
                c.a[10] = c.addxy(c.a[10], c.a[5]);
                c.a[3] = c.mov(c.a[3]);
                if !c.z() {
                    continue;
                }
                continue 'next;
            }
            // Flipped images start from the far edge.
            c.a[2] = c.clr();
            if c.btst(c.a[12], 0x14) {
                c.a[2] = c.movx(c.a[9], c.a[2]);
                c.a[2] = c.sub(c.a[2], 1);
            }
            if c.btst(c.a[12], 0x15) {
                c.a[2] = c.movy(c.a[9], c.a[2]);
                c.a[2] = c.sub(c.a[2], 0x1_0000);
            }
            c.a[10] = c.addxy(c.a[10], c.a[2]);
            c.a[10] = c.addxy(c.a[10], c.a[5]);
            for r in [6, 8, 9, 10, 11, 12] {
                c.a[1] = c.a[1].wrapping_sub(0x20);
                let (a, v) = (c.a[1], c.a[r]);
                c.wl(a, v);
            }
            let f = c.rl(o + 0x20);
            let scenery = if flags.iter().any(|&b| (b..b + BG_FLAGS_LEN).contains(&f)) { TAG_SCENERY } else { 0 };
            tag_entry(c.a[1], (o as u64) << 32 | scenery | c.a[3] as u64);
            if let Some(m) = moved {
                MOVES.with(|t| t.borrow_mut().insert(c.a[1], m));
            }
            c.b[13] = c.inc(c.b[13], 1);
            if !c.btst(c.a[7], 1) {
                c.a[5] = c.ld(PAGE_Y, 1);
                continue 'next;
            }
        }
    }
}

/// Whether the display interrupt erases the back page this frame.
pub const ERASE_ON: u32 = 0x0106_2160;

/// The display interrupt's page erase (display_irq_dma, FF81E8E0): with
/// the CPU's shift-register transfers, the blank row at 1FE000 (VRAM row
/// 510) is copied over the 254 rows of the page at `page_y` (105D7C0).
/// `vram`: 512 entries a row, as the blitter draws.
pub fn erase_page(vram: &mut [u16], page_y: u32) {
    let y0 = (page_y >> 16) as usize & 0x1FF;
    let blank: Vec<u16> = vram[510 * 512..511 * 512].to_vec();
    for r in 0..254 {
        let y = (y0 + r) & 0x3FF;
        vram[y * 512..y * 512 + 512].copy_from_slice(&blank);
    }
}
