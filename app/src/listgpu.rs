//! The picture drawn from the display list on the GPU: at the window's
//! resolution, and at the display's refresh rate with the sprites moved
//! smoothly between the game's frames.
//!
//! The game thread ([`Prep`]) turns the shown page's blits
//! ([`umk3_port::native::list`]) into sprites in an atlas texture (each
//! decoded once, with the blitter's own code, as palette indexes) and a
//! list of quads, cut where the blitter's clip window and its wrap-around
//! cut them. The window thread ([`ListGpu`]) draws the quads; the palette
//! is looked up per pixel, so fades cost nothing. Quads keep their blit's
//! tag (what it draws: an object's part, a floor row), and the window
//! draws each one between where it was in the previous game frame and
//! where it is now, by how far the display is between the two.
//!
//! Only pages that were erased and then only blitted ([`DisplayList::complete`]):
//! otherwise the window shows the CPU's picture.
//!
//! [`DisplayList::complete`]: umk3_port::native::list::DisplayList::complete

use std::collections::HashMap;
use umk3_port::native::draw::{BOTCLIP, LEFTCLIP, RIGHTCLIP, TOPCLIP, XSTART, YSTART};
use umk3_port::native::list::{self, Scratch};
use umk3_port::native::machine::{Board, HEIGHT};

/// The atlas: ATLAS x ATLAS texels (R32Uint): a plain sprite's palette
/// indexes (palette << 8 | index, or [`list::NONE`]); a vector-mode
/// sprite's HD texels ([`umk3_vector::HdTexels`]).
pub const ATLAS: u32 = 4096;

/// One quad: where in the picture (pixels), its size, where in the atlas.
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub tag: u64,
    /// How far it moved on screen this game frame, when known.
    pub motion: Option<(f32, f32)>,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub ax: f32,
    pub ay: f32,
    /// Its size in the atlas: `w` x `h`, or more for a vector picture.
    pub sw: f32,
    pub sh: f32,
    /// Vector mode: the sprite's palette (its atlas texels are HD texels).
    pub vpal: Option<u16>,
}

/// A game frame for the window.
pub struct FrameData {
    pub n: u64,
    pub quads: Vec<Quad>,
    /// Palette RAM (32768 entries, xRRRRRGGGGGBBBBB).
    pub palette: Vec<u16>,
    /// The erase colour (a palette index) and the columns it covers.
    pub blank: u16,
    pub blank_x: (f32, f32),
    /// The picture's size.
    pub width: u32,
    /// Whether it glows in full (CRT filter): the title.
    pub glow: bool,
    /// Nothing moves here (the mode select, with the menu): its letters are
    /// made anew as the cursor moves, in objects that were other letters.
    pub still: bool,
}

impl FrameData {
    /// [`offsets`] from the frame before.
    pub fn offsets(&self, prev: &[Quad]) -> HashMap<u64, (f32, f32)> {
        if self.still { HashMap::new() } else { offsets(&self.quads, prev) }
    }
}

/// Changes to the atlas, in order.
pub enum Upload {
    /// Start over (the atlas was full).
    Reset,
    Rect { x: u32, y: u32, w: u32, h: u32, px: Vec<u32> },
}

#[derive(Clone, Copy)]
struct Entry {
    ax: u32,
    ay: u32,
    /// The sprite's size on screen.
    w: u32,
    h: u32,
    dx: i32,
    dy: i32,
    /// Its size in the atlas (a vector picture: larger).
    aw: u32,
    ah: u32,
    vpal: Option<u16>,
    /// Its space in the atlas.
    id: etagere::AllocId,
}

/// A cached sprite: its atlas entry (None: it draws nothing, or did not
/// fit) and the game frame it was last drawn in.
#[derive(Clone, Copy)]
struct Slot {
    e: Option<Entry>,
    used: u64,
}

/// The game thread's side: sprite cache and atlas packing.
#[derive(Default)]
pub struct Prep {
    cache: HashMap<[u16; 13], Slot>,
    scratch: Scratch,
    /// The atlas's free space (made on first use).
    alloc: Option<etagere::AtlasAllocator>,
    /// The game frame being prepared.
    frame: u64,
    /// Sprites dropped from the atlas to make room for new ones.
    pub evicted: u64,
    /// Texels sent to the atlas so far.
    pub uploaded: u64,
    /// Vector mode's results (kept while switched off).
    pub vector: Option<crate::vecmode::VecMode>,
    /// Vector mode on.
    pub vector_on: bool,
    /// Sprites drawn plain while their vector result is made: by hash.
    vec_wait: HashMap<u64, Vec<[u16; 13]>>,
    /// Times the atlas filled up and started over.
    pub resets: u64,
    /// Objects drawn in parts, by their parts' keys and places: their
    /// picture's place, or None (not one picture).
    groups: HashMap<u64, Option<GroupEntry>>,
    /// The last frame's palette slots' sources and palette RAM.
    slots_prev: Vec<u32>,
    palette_prev: Vec<u16>,
    /// At the last change of a slot's source: the frame, and the slots'
    /// sources and palette RAM before it.
    before: Option<(u64, Vec<u32>, Vec<u16>)>,
}

impl Prep {
    /// Room for a `w` x `h` picture in the atlas: when full, the sprites
    /// drawn longest ago go first, at first not those of this frame or the
    /// last (smooth motion matches a quad to the previous frame's by its
    /// atlas place), then (rather than the whole atlas starting over) not
    /// this frame's. None: no room even so.
    fn place(&mut self, w: u32, h: u32) -> Option<(u32, u32, etagere::AllocId)> {
        if w > ATLAS || h > ATLAS || w == 0 || h == 0 {
            return None;
        }
        let size = etagere::size2(w as i32, h as i32);
        let alloc = self.alloc.get_or_insert_with(|| etagere::AtlasAllocator::new(etagere::size2(ATLAS as i32, ATLAS as i32)));
        if let Some(a) = alloc.allocate(size) {
            return Some((a.rectangle.min.x as u32, a.rectangle.min.y as u32, a.id));
        }
        for recent in [self.frame.saturating_sub(1), self.frame] {
            let mut old: Vec<([u16; 13], u64, u64)> = self
                .cache
                .iter()
                .filter(|(_, s)| s.used < recent)
                .filter_map(|(k, s)| s.e.map(|e| (*k, s.used, e.aw as u64 * e.ah as u64)))
                .collect();
            old.sort_unstable_by_key(|&(k, used, _)| (used, k));
            // Freed in batches of at least the picture's area (and a
            // sixteenth of the atlas: each pass collects and sorts the
            // whole cache, so not one for every new sprite while it is
            // full), then tried again.
            let need = (w as u64 * h as u64).max(ATLAS as u64 * ATLAS as u64 / 16);
            let mut freed = 0;
            for (n, (k, _, area)) in old.iter().enumerate() {
                self.drop_slot(k);
                self.evicted += 1;
                freed += area;
                if freed >= need || n + 1 == old.len() {
                    freed = 0;
                    if let Some(a) = self.alloc.as_mut().unwrap().allocate(size) {
                        return Some((a.rectangle.min.x as u32, a.rectangle.min.y as u32, a.id));
                    }
                }
            }
        }
        None
    }

    /// A sprite out of the cache, its atlas space freed.
    fn drop_slot(&mut self, k: &[u16; 13]) {
        if let Some(Slot { e: Some(e), .. }) = self.cache.remove(k) {
            if let Some(a) = self.alloc.as_mut() {
                a.deallocate(e.id);
            }
        }
    }

    fn reset(&mut self, ups: &mut Vec<Upload>) {
        self.resets += 1;
        if self.groups.len() > 4096 {
            self.groups.clear();
        }
        self.cache.clear();
        if let Some(a) = self.alloc.as_mut() {
            a.clear();
        }
        ups.clear();
        ups.push(Upload::Reset);
    }

    /// The atlas starts over (a new drawing thread's is empty).
    pub fn start_over(&mut self, ups: &mut Vec<Upload>) {
        self.reset(ups);
    }

    /// Switches vector mode (the atlas starts over).
    pub fn set_vector(&mut self, on: bool, ups: &mut Vec<Upload>) {
        if on != self.vector_on {
            self.vector_on = on;
            if on && self.vector.is_none() {
                self.vector = Some(crate::vecmode::VecMode::new(None));
            }
            self.vec_wait.clear();
            self.reset(ups);
        }
    }

    /// What goes in the atlas for sprite `s` of `blit` (tag `tag`): in
    /// vector mode its HD texels once made (and its palette), else the
    /// sprite's palette indexes.
    fn picture(&mut self, b: &Board, key: [u16; 13], blit: &[u16; 18], tag: u64, s: list::Sprite) -> (u32, u32, Vec<u32>, Option<u16>) {
        let plain = |s: list::Sprite| (s.w, s.h, s.px.iter().map(|&v| v as u32).collect(), None);
        // Shadows and floor rows are made from other sprites, a row at a time.
        // (And pictures of pages still being drawn: see list::Pic::settled.)
        if !self.vector_on || is_shadow(tag) || tag >> 48 == 0xF100 || (key[..2] == [0xffff, 0xffff] && key[8] == 0) {
            return plain(s);
        }
        let Some(vm) = self.vector.as_mut() else { return plain(s) };
        use umk3_port::native::draw::COMMAND;
        let (xflip, yflip) = (blit[COMMAND] & 0x10 != 0, blit[COMMAND] & 0x20 != 0);
        let c = crate::sprite::Canon::new(&s, xflip, yflip);
        let job = || {
            let pal = crate::sprite::source_palette(b, c.palette).0;
            crate::vecmode::Job { hash: c.hash, w: c.w, h: c.h, idx: c.px.clone(), pal: pal.iter().map(|&v| crate::sprite::rgb(v)).collect() }
        };
        match vm.lookup(c.hash, job) {
            crate::vecmode::Lookup::Ready(t) => {
                let (w, h) = (t.w, t.h);
                let mut px = Vec::with_capacity(t.px.len());
                for j in 0..h {
                    let sj = if yflip { h - 1 - j } else { j };
                    for i in 0..w {
                        let si = if xflip { w - 1 - i } else { i };
                        px.push(t.px[(sj * w + si) as usize]);
                    }
                }
                (w, h, px, Some(c.palette >> 8))
            }
            crate::vecmode::Lookup::Pending => {
                self.vec_wait.entry(c.hash).or_default().push(key);
                plain(s)
            }
            crate::vecmode::Lookup::No => plain(s),
        }
    }

    /// The shown page as quads, or None when the list is not the whole
    /// picture (then the CPU's picture is to be shown). New sprites are
    /// added to `ups`.
    pub fn prepare(&mut self, b: &Board, ups: &mut Vec<Upload>) -> Option<FrameData> {
        let list = b.display_list()?;
        let l = &list;
        let (c0, row0) = b.list_origin();
        self.frame = b.frames;
        // Vector results made since last frame: their sprites again.
        if let Some(v) = self.vector.as_mut() {
            for h in v.poll() {
                for k in self.vec_wait.remove(&h).unwrap_or_default() {
                    self.drop_slot(&k);
                }
            }
        }
        let mut quads = Vec::with_capacity(l.blits.len() + l.pics.len() + 8);
        let mut tries = 0;
        let mut i = 0;
        // The pictures (under the blits), then the blits.
        let np = l.pics.len();
        let pic_blits: Vec<[u16; 18]> = l.pics.iter().map(pic_blit).collect();
        while i < np + l.blits.len() {
            // Vector mode: an object drawn in parts as one picture.
            if i >= np && self.vector_on {
                if let Some((end, e, blit)) = self.group(b, l, i - np, ups) {
                    if let Some(e) = e {
                        let m = l.motion.get(i - np).copied().flatten().map(|(x, y)| (x as f32, y as f32));
                        cut(&blit, l.tags[i - np], m, e, c0 as i32, row0 as i32, b.picture_width() as i32, &mut quads);
                    }
                    i = np + end;
                    continue;
                }
            }
            let (blit, tag, pic) = if i < np { (&pic_blits[i], 0, Some(&l.pics[i])) } else { (&l.blits[i - np], l.tags[i - np], None) };
            let key = match pic {
                // (No blit has COMMAND FFFFh: key()'s is masked to 7FFFh.)
                Some(p) => [0xffff, 0xffff, p.hash as u16, (p.hash >> 16) as u16, (p.hash >> 32) as u16, (p.hash >> 48) as u16, p.sprite.w as u16, p.sprite.h as u16, p.settled as u16, 0, 0, 0, 0],
                None => list::key(blit),
            };
            let e = match self.cache.get_mut(&key) {
                Some(s) => {
                    s.used = self.frame;
                    s.e
                }
                None => {
                    let s = match pic {
                        Some(p) => Some(p.sprite.as_ref().clone()),
                        None => list::decode(blit, &b.gfx, &mut self.scratch),
                    };
                    let e = match s {
                        None => None,
                        Some(s) => {
                            let (w, h, dx, dy) = (s.w, s.h, s.dx, s.dy);
                            let (aw, ah, px, vpal) = self.picture(b, key, blit, tag, s);
                            match self.place(aw, ah) {
                            Some((ax, ay, id)) => {
                                self.uploaded += aw as u64 * ah as u64;
                ups.push(Upload::Rect { x: ax, y: ay, w: aw, h: ah, px });
                                Some(Entry { ax, ay, w, h, dx, dy, aw, ah, vpal, id })
                            }
                            None if tries == 0 => {
                                // Full: start over with only this frame's sprites.
                                tries += 1;
                                self.reset(ups);
                                quads.clear();
                                i = 0;
                                continue;
                            }
                            None => None,
                            }
                        }
                    };
                    self.cache.insert(key, Slot { e, used: self.frame });
                    e
                }
            };
            if let Some(e) = e {
                let m = if pic.is_some() { None } else { l.motion.get(i - np).copied().flatten().map(|(x, y)| (x as f32, y as f32)) };
                cut(blit, tag, m, e, c0 as i32, row0 as i32, b.picture_width() as i32, &mut quads);
            }
            i += 1;
        }
        // A page drawn last frame, shown now, with the next screen's
        // palettes already loaded into its slots (the game drew it whole at
        // the interrupt; the board's blitter had mostly not got to it): its
        // colours would be garbage for this frame. Shown with last frame's.
        // A held page's picture the frame after (between two attract demos,
        // the old fight's page, taken whole as blits left it; not a bitmap
        // the CPU just wrote, as the title's): with the palette from
        // before the change.
        let slots = crate::sprite::slot_sources(b);
        let differ = |old: &[u32]| -> Vec<bool> {
            slots.iter().enumerate().map(|(r, &s)| old.get(r).is_some_and(|&p| s != 0 && p != 0 && s != p)).collect()
        };
        let changed = differ(&self.slots_prev);
        // (A page shown ahead of its flip was drawn with these palettes.)
        let stale = !b.ahead()
            && changed.iter().any(|&c| c)
            && l.blits.iter().any(|bl| changed.get((bl[umk3_port::native::draw::PALETTE] >> 8 & 0x7f) as usize) == Some(&true));
        if changed.iter().any(|&c| c) && self.palette_prev.len() == b.palette.len() {
            self.before = Some((b.frames, std::mem::take(&mut self.slots_prev), self.palette_prev.clone()));
        }
        // (Pixels looked at only for a couple of frames after a change.)
        const HOLD: u64 = 2;
        let held_stale = match &self.before {
            Some((f, old, _)) if b.frames - f <= HOLD && !stale && l.blitted && !l.pics.is_empty() => {
                let changed = differ(old);
                changed.iter().any(|&c| c)
                    && l.pics.iter().any(|p| {
                        let mut seen = [false; 128];
                        p.sprite.px.iter().filter(|&&v| v != umk3_port::native::list::NONE).any(|&v| {
                            let r = (v >> 8 & 0x7f) as usize;
                            !std::mem::replace(&mut seen[r], true) && changed.get(r) == Some(&true)
                        })
                    })
            }
            _ => false,
        };
        if std::env::var_os("UMK3_STALEDBG").is_some() && (stale || held_stale) {
            eprintln!("stale palette: frame {} blits {} pics {} ({})", b.frames, l.blits.len(), l.pics.len(), if stale { "list" } else { "held page" });
        }
        self.slots_prev = slots;
        let palette = if held_stale {
            self.palette_prev.clone_from(&b.palette);
            self.before.as_ref().unwrap().2.clone()
        } else if stale && self.palette_prev.len() == b.palette.len() {
            std::mem::replace(&mut self.palette_prev, b.palette.clone())
        } else {
            self.palette_prev.clone_from(&b.palette);
            b.palette.clone()
        };
        Some(FrameData {
            still: b.game_state() == 0x14,
            n: b.frames,
            quads,
            palette,
            blank: l.blank,
            // The erase colour over the margins too (see Board::display_irq).
            blank_x: (0.0, b.picture_width() as f32),
            width: b.picture_width() as u32,
            glow: b.title_shown(),
        })
    }
}

/// An object's part: a tag with the object in its high half and the part
/// in its low half (a single-part object has 0 there; wide-screen mirror
/// copies have bit 31 or 30 of it set: not parts).
fn part_of(tag: u64) -> Option<u64> {
    let (obj, part) = (tag >> 32, tag & 0xFFFF_FFFF);
    (obj != 0 && part != 0 && part & 0xC000_0000 == 0 && !is_shadow(tag) && tag >> 48 != 0xF100).then_some(obj)
}

impl Prep {
    /// Vector mode: if blit `i` starts an object drawn in parts (its
    /// consecutive blits with the same object, one palette, one clip
    /// window), the parts as one picture, so it is traced and smoothed
    /// whole (no seam where the parts meet): the end of its blits, its
    /// entry (None: none to draw) and a blit placing it. None: draw the
    /// blits one by one.
    fn group(&mut self, b: &Board, l: &list::DisplayList, i: usize, ups: &mut Vec<Upload>) -> Option<(usize, Option<Entry>, [u16; 18])> {
        use std::hash::{Hash, Hasher};
        use umk3_port::native::draw::COMMAND;
        let obj = part_of(l.tags[i])?;
        let mut end = i + 1;
        while end < l.blits.len() && part_of(l.tags[end]) == Some(obj) && end - i < 32 {
            end += 1;
        }
        if end - i < 2 {
            return None;
        }
        let clips = |b: &[u16; 18]| [b[LEFTCLIP], b[RIGHTCLIP], b[TOPCLIP], b[BOTCLIP]];
        let first = &l.blits[i];
        if l.blits[i + 1..end].iter().any(|b| clips(b) != clips(first)) {
            return None;
        }
        // The group as it lies: each part's key and where it starts from
        // the first part (across the wrap).
        let (bx, by) = (first[XSTART] as i32 & 0x3ff, first[YSTART] as i32 & 0x1ff);
        let rel = |b: &[u16; 18]| (((b[XSTART] as i32 & 0x3ff) - bx + 512).rem_euclid(1024) - 512, ((b[YSTART] as i32 & 0x1ff) - by + 256).rem_euclid(512) - 256);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for k in i..end {
            list::key(&l.blits[k]).hash(&mut h);
            rel(&l.blits[k]).hash(&mut h);
        }
        let id = h.finish();
        let key = [0xfffe, 0xffff, id as u16, (id >> 16) as u16, (id >> 32) as u16, (id >> 48) as u16, 0, 0, 0, 0, 0, 0, 0];
        // Its place: the picture's top left from the first part's start.
        let place = |e: &GroupEntry| {
            let mut p = *first;
            p[XSTART] = ((bx + e.x) & 0x3ff) as u16;
            p[YSTART] = ((by + e.y) & 0x1ff) as u16;
            p[COMMAND] = (p[COMMAND] & !0x30) | e.flips;
            p
        };
        if let Some(g) = self.groups.get(&id) {
            let g = (*g)?;
            if let Some(s) = self.cache.get_mut(&key) {
                s.used = self.frame;
                return Some((end, s.e, place(&g)));
            }
        }
        // Made: the parts drawn into one picture in their order.
        let mut parts = Vec::with_capacity(end - i);
        for k in i..end {
            let s = list::decode(&l.blits[k], &b.gfx, &mut self.scratch);
            let (rx, ry) = rel(&l.blits[k]);
            parts.push(s.map(|s| (rx + s.dx, ry + s.dy, s, l.blits[k][COMMAND])));
        }
        let parts: Vec<_> = parts.into_iter().flatten().collect();
        let made = (|| {
            let x0 = parts.iter().map(|p| p.0).min()?;
            let y0 = parts.iter().map(|p| p.1).min()?;
            let w = parts.iter().map(|p| p.0 + p.2.w as i32).max()? - x0;
            let h = parts.iter().map(|p| p.1 + p.2.h as i32).max()? - y0;
            if parts.len() < 2 || w > 1024 || h > 512 {
                return None;
            }
            let mut px = vec![list::NONE; (w * h) as usize];
            let mut pal = None;
            for (x, y, s, _) in &parts {
                for j in 0..s.h as i32 {
                    for ii in 0..s.w as i32 {
                        let v = s.px[(j * s.w as i32 + ii) as usize];
                        if v != list::NONE {
                            // One palette only (a pixel's texels mix two indexes of it).
                            if *pal.get_or_insert(v & 0x7f00) != v & 0x7f00 {
                                return None;
                            }
                            px[((y - y0 + j) * w + x - x0 + ii) as usize] = v;
                        }
                    }
                }
            }
            // Facing: as its parts do when they all agree (both ways share one result).
            let fx = if parts.iter().all(|p| p.3 & 0x10 != 0) { 0x10 } else { 0 };
            let fy = if parts.iter().all(|p| p.3 & 0x20 != 0) { 0x20 } else { 0 };
            Some((GroupEntry { x: x0, y: y0, flips: fx | fy }, list::Sprite { w: w as u32, h: h as u32, dx: 0, dy: 0, px }))
        })();
        let Some((g, s)) = made else {
            self.groups.insert(id, None);
            return None;
        };
        self.groups.insert(id, Some(g));
        let blit = place(&g);
        let (w, h) = (s.w, s.h);
        let (aw, ah, px, vpal) = self.picture(b, key, &blit, l.tags[i], s);
        let e = match self.place(aw, ah) {
            Some((ax, ay, id)) => {
                self.uploaded += aw as u64 * ah as u64;
                ups.push(Upload::Rect { x: ax, y: ay, w: aw, h: ah, px });
                Some(Entry { ax, ay, w, h, dx: 0, dy: 0, aw, ah, vpal, id })
            }
            // (Full: drawn part by part this frame; the atlas starts over
            // in the blits' own loop when it must.)
            None => return None,
        };
        self.cache.insert(key, Slot { e, used: self.frame });
        Some((end, e, blit))
    }
}

/// An object's parts as one picture: its top left from the first part's
/// start, and its blit's flips.
#[derive(Clone, Copy)]
struct GroupEntry {
    x: i32,
    y: i32,
    flips: u16,
}

/// A blit's registers placing a display list picture ([`list::Pic`]):
/// its position, no flips, the clip window wide open.
fn pic_blit(p: &list::Pic) -> [u16; 18] {
    let mut b = [0u16; 18];
    b[XSTART] = p.x;
    b[YSTART] = p.y;
    b[RIGHTCLIP] = 0x3ff;
    b[BOTCLIP] = 0x1ff;
    b
}

/// Where quad `q` (the first of its tag) was in the previous frame,
/// relative to now: the same image (same atlas place) where the tag's
/// first quad `prev` was; a new image moved back by its object's motion
/// (an animation frame's own offset is not motion); without a motion
/// (floor rows, shadows) where a quad of the same size was; none for
/// jumps of more than 64 pixels.
pub fn back(q: &Quad, prev: Option<&Quad>) -> (f32, f32) {
    let d = match (prev, q.motion) {
        (Some(p), _) if (p.w, p.h, p.ax, p.ay) == (q.w, q.h, q.ax, q.ay) => (p.x - q.x, p.y - q.y),
        (_, Some((mx, my))) => (-mx, -my),
        // No motion known (floor rows, shadows): the same size will do.
        (Some(p), None) if (p.w, p.h) == (q.w, q.h) => (p.x - q.x, p.y - q.y),
        _ => (0.0, 0.0),
    };
    if d.0.abs() <= 64.0 && d.1.abs() <= 64.0 {
        d
    } else {
        (0.0, 0.0)
    }
}

/// The quads to draw `s` (0..1) of the way back by their offsets `back`:
/// first the scenery (background blocks, floor rows) where it is now,
/// then every quad moved. Between two game frames, blocks and layers
/// moving differently (and the edges of the picture, when the camera
/// follows a jump) would otherwise open seams of the erase colour.
pub fn between(quads: &[Quad], back: &HashMap<u64, (f32, f32)>, s: f32) -> Vec<Quad> {
    let mut v: Vec<Quad> = Vec::with_capacity(quads.len() * 2);
    if s > 0.0 {
        v.extend(quads.iter().filter(|q| umk3_port::native::frame::is_scenery(q.tag) && back.get(&q.tag).is_some_and(|d| *d != (0.0, 0.0))));
    }
    v.extend(quads.iter().map(|q| {
        let d = back.get(&q.tag).copied().unwrap_or((0.0, 0.0));
        Quad { x: q.x + d.0 * s, y: q.y + d.1 * s, ..*q }
    }));
    v
}

/// Shadow rows (frame.rs TAG_SHADOW, occurrence count in the top byte).
fn is_shadow(tag: u64) -> bool {
    (tag >> 32) & 0xFF_FFFF == 0xD0_0000
}

/// A fighter's shadow: a run of one-row quads on consecutive rows. Its
/// first quad's index, its quads' count, and its centre.
fn shadow_groups(quads: &[Quad]) -> Vec<(usize, usize, f32, f32)> {
    let mut v: Vec<(usize, usize, f32, f32)> = Vec::new();
    let mut last_y = f32::MIN;
    for (i, q) in quads.iter().enumerate() {
        if !is_shadow(q.tag) {
            continue;
        }
        match v.last_mut() {
            Some(g) if g.0 + g.1 == i && (q.y - last_y).abs() <= 1.0 => g.1 += 1,
            _ => v.push((i, 1, 0.0, 0.0)),
        }
        last_y = q.y;
    }
    for g in &mut v {
        let qs = &quads[g.0..g.0 + g.1];
        let w: f32 = qs.iter().map(|q| q.w).sum();
        g.2 = qs.iter().map(|q| (q.x + q.w / 2.0) * q.w).sum::<f32>() / w.max(1.0);
        g.3 = qs.iter().map(|q| q.y).sum::<f32>() / g.1 as f32;
    }
    v
}

/// For each tag of `cur`: where its quads were in `prev` relative to now
/// ([`back`]); a shadow's rows all move as the nearest shadow did.
pub fn offsets(cur: &[Quad], prev: &[Quad]) -> HashMap<u64, (f32, f32)> {
    let mut first: HashMap<u64, &Quad> = HashMap::new();
    for q in prev {
        if q.tag != 0 && !is_shadow(q.tag) {
            first.entry(q.tag).or_insert(q);
        }
    }
    let mut off = HashMap::new();
    for q in cur {
        if q.tag != 0 && !is_shadow(q.tag) && !off.contains_key(&q.tag) {
            off.insert(q.tag, back(q, first.get(&q.tag).copied()));
        }
    }
    // An object's parts move as one. (A walking fighter's torso often keeps
    // its image while the legs change: the torso would move by its
    // animation's bob too, the legs not, and the waist come apart.)
    let mut objs: HashMap<u64, (&Quad, bool)> = HashMap::new();
    for q in cur {
        let Some(obj) = part_of(q.tag) else { continue };
        let o = objs.entry(obj).or_insert((q, false));
        o.1 |= off.get(&q.tag) != off.get(&o.0.tag);
    }
    for q in cur {
        let Some(&(first, true)) = part_of(q.tag).and_then(|obj| objs.get(&obj)) else { continue };
        // (As for a new image: by the object's own motion.)
        let d = if first.motion.is_some() { back(first, None) } else { off.get(&first.tag).copied().unwrap_or_default() };
        off.insert(q.tag, d);
    }
    // A shadow moves across as its fighter (the object its tag names)
    // does, and up and down as the scenery under it (the floor) does; the
    // shadow's own shape changes with the pose, so its centre would wobble.
    let ground_dy = |off: &HashMap<u64, (f32, f32)>, i: usize, q: &Quad| {
        let (x, y) = (q.x + q.w / 2.0, q.y + 0.5);
        cur[..i].iter().rev().find(|g| umk3_port::native::frame::is_scenery(g.tag) && x >= g.x && x < g.x + g.w && y >= g.y && y < g.y + g.h).and_then(|g| off.get(&g.tag)).map(|d| d.1)
    };
    let mut owner_dx: HashMap<u32, Option<f32>> = HashMap::new();
    let mut left: Vec<bool> = cur.iter().map(|q| is_shadow(q.tag)).collect();
    for (i, q) in cur.iter().enumerate() {
        let obj = q.tag as u32 & 0x00FF_FFFE;
        if !left[i] || obj == 0 {
            continue;
        }
        let dx = *owner_dx.entry(obj).or_insert_with(|| {
            cur.iter().find(|f| f.tag != 0 && !is_shadow(f.tag) && (f.tag >> 32) as u32 & 0x00FF_FFFE == obj).and_then(|f| off.get(&f.tag)).map(|d| d.0)
        });
        if let (Some(dx), Some(dy)) = (dx, ground_dy(&off, i, q)) {
            off.insert(q.tag, (dx, dy));
            left[i] = false;
        }
    }
    // Otherwise as the nearest shadow did.
    let before = shadow_groups(prev);
    for g in shadow_groups(cur) {
        if !left[g.0] {
            continue;
        }
        let near = before.iter().map(|b| (b.2 - g.2, b.3 - g.3)).filter(|d| d.0.abs() <= 64.0 && d.1.abs() <= 64.0).min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()));
        let d = near.unwrap_or((0.0, 0.0));
        // Whole pixels: the rows' widths change with the pose.
        let d = (d.0.round(), d.1.round());
        for q in &cur[g.0..g.0 + g.1] {
            off.insert(q.tag, d);
        }
    }
    off
}

/// The parts of `blit`'s sprite the blitter draws: its columns wrap at
/// 1024 and rows at 512, then the clip window (inclusive) applies.
#[allow(clippy::too_many_arguments)]
fn cut(blit: &[u16; 18], tag: u64, motion: Option<(f32, f32)>, e: Entry, c0: i32, row0: i32, width: i32, out: &mut Vec<Quad>) {
    let slack = (1024 - width).max(0) / 2;
    let x = (blit[XSTART] as i32 & 0x3ff) + e.dx;
    let y = (blit[YSTART] as i32 & 0x1ff) + e.dy;
    let (l, r) = (blit[LEFTCLIP] as i32 & 0x3ff, blit[RIGHTCLIP] as i32 & 0x3ff);
    let (t, bt) = (blit[TOPCLIP] as i32 & 0x1ff, blit[BOTCLIP] as i32 & 0x1ff);
    // Runs of the sprite's columns (offset in the sprite, start, length)
    // in wrapped coordinates, cut by the clip.
    let runs = |start: i32, len: i32, size: i32, lo: i32, hi: i32| {
        let mut v = Vec::with_capacity(2);
        let s = start.rem_euclid(size);
        let first = len.min(size - s);
        for (off, a, n) in [(0, s, first), (first, 0, len - first)] {
            if n <= 0 {
                continue;
            }
            let (a0, a1) = (a.max(lo), (a + n).min(hi + 1));
            if a1 > a0 {
                v.push((off + a0 - a, a0, a1 - a0));
            }
        }
        v
    };
    // Atlas pixels per screen pixel (a vector picture: more than 1).
    let (fx, fy) = (e.aw as f32 / e.w as f32, e.ah as f32 / e.h as f32);
    for (ox, ax, nx) in runs(x, e.w as i32, 1024, l, r) {
        for (oy, ay, ny) in runs(y, e.h as i32, 512, t, bt) {
            // Columns wrap at 1024: the picture's own (up to `width`)
            // and the rest split between its sides.
            let px = (ax - c0 + slack).rem_euclid(1024) - slack;
            let py = (ay - row0 + 256).rem_euclid(512) - 256;
            out.push(Quad {
                tag,
                motion,
                x: px as f32,
                y: py as f32,
                w: nx as f32,
                h: ny as f32,
                ax: e.ax as f32 + ox as f32 * fx,
                ay: e.ay as f32 + oy as f32 * fy,
                sw: nx as f32 * fx,
                sh: ny as f32 * fy,
                vpal: e.vpal,
            });
        }
    }
}

const SHADER: &str = r#"
// snap: target pixels per picture pixel, whole numbers (0: not whole).
// crop.x: the picture's columns left out on the left (its width is pic.x).
struct U { pic: vec2<f32>, blank: u32, srgb: u32, snap: vec2<f32>, crop: vec2<f32> };
@group(0) @binding(0) var atlas: texture_2d<u32>;
@group(0) @binding(1) var pal: texture_2d<u32>;
@group(0) @binding(2) var<uniform> u: U;
// The palette again as colours, as the target's are stored (an sRGB
// texture for an sRGB target): no conversion for each pixel.
@group(0) @binding(3) var rgb: texture_2d<f32>;

struct VIn {
    @location(0) pos: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) src: vec2<f32>,
    @location(3) srcsize: vec2<f32>,
    @location(4) vpal: vec2<f32>,
};
struct VOut {
    @builtin(position) p: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) @interpolate(flat) src: vec2<f32>,
    @location(2) @interpolate(flat) size: vec2<f32>,
    @location(3) @interpolate(flat) srcsize: vec2<f32>,
    // x: the palette row, y: 1 for a vector-mode sprite.
    @location(4) @interpolate(flat) vpal: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i: u32, v: VIn) -> VOut {
    let c = vec2<f32>(f32(i & 1u), f32((i >> 1u) & 1u));
    // On the target's pixels, so each of the sprite's is as large.
    let pos = select(v.pos, floor(v.pos * u.snap + 0.51) / max(u.snap, vec2<f32>(1.0)), u.snap > vec2<f32>(0.0));
    let pic = pos + c * v.size;
    var o: VOut;
    o.p = vec4<f32>((pic.x - u.crop.x) / u.pic.x * 2.0 - 1.0, 1.0 - pic.y / u.pic.y * 2.0, 0.0, 1.0);
    o.local = c * v.size;
    o.src = v.src;
    o.size = v.size;
    o.srcsize = v.srcsize;
    o.vpal = v.vpal;
    return o;
}

fn lin(c: f32) -> f32 {
    if c <= 0.04045 { return c / 12.92; }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn colour(v: u32) -> vec3<f32> {
    let c = textureLoad(pal, vec2<i32>(i32(v & 255u), i32((v >> 8u) & 127u)), 0).r;
    let f = vec3<u32>((c >> 10u) & 31u, (c >> 5u) & 31u, c & 31u);
    return vec3<f32>(f32((f.x << 3u) | (f.x >> 2u)), f32((f.y << 3u) | (f.y >> 2u)), f32((f.z << 3u) | (f.z >> 2u))) / 255.0;
}

const RANGE: f32 = 4.0;

// Without vector mode: the sprite's own pixels.
@fragment
fn fs_plain(i: VOut) -> @location(0) vec4<f32> {
    var v = u.blank;
    if i.src.x >= 0.0 {
        v = textureLoad(atlas, vec2<i32>(i.src + clamp(floor(i.local), vec2<f32>(0.0), i.srcsize - 1.0)), 0).r;
        if v == 0xffffu { discard; }
    }
    return textureLoad(rgb, vec2<i32>(i32(v & 255u), i32((v >> 8u) & 127u)), 0);
}

@fragment
fn fs(i: VOut) -> @location(0) vec4<f32> {
    // Atlas texels per picture pixel: 1, or more for a vector picture.
    let k = i.srcsize / i.size;
    // Texel coordinate (centres at integers) and texels per screen pixel,
    // taken before any branch.
    let tc = i.local * k - 0.5;
    let fwv = fwidth(tc);
    var e: vec3<f32>;
    var a = 1.0;
    if i.src.x < 0.0 {
        e = colour(u.blank);
    } else if i.vpal.y > 0.5 {
        // Vector mode: two palette colours mixed per texel, bilinear
        // between texels; the outline cut from the distance at this size.
        let row = u32(i.vpal.x) << 8u;
        let base = floor(tc);
        let fr = tc - base;
        var col = vec3<f32>(0.0);
        var ws = 0.0;
        var d = 0.0;
        for (var n = 0u; n < 4u; n++) {
            let o = vec2<f32>(f32(n & 1u), f32(n >> 1u));
            let wt = mix(1.0 - fr.x, fr.x, o.x) * mix(1.0 - fr.y, fr.y, o.y);
            let p = clamp(base + o, vec2<f32>(0.0), i.srcsize - 1.0);
            let v = textureLoad(atlas, vec2<i32>(i.src + p), 0).r;
            let dq = v >> 22u;
            d += wt * (f32(dq) / 1023.0 - 0.5) * 2.0 * RANGE;
            if dq > 0u {
                let m = f32((v >> 16u) & 63u) / 63.0;
                col += wt * mix(colour(row | (v & 255u)), colour(row | ((v >> 8u) & 255u)), m);
                ws += wt;
            }
        }
        a = clamp(d / max(max(fwv.x, fwv.y), 0.001) + 0.5, 0.0, 1.0);
        if a <= 0.0 || ws <= 0.0 { discard; }
        e = col / ws;
    } else {
        let t = vec2<i32>(i.src + clamp(floor(i.local * k), vec2<f32>(0.0), i.srcsize - 1.0));
        let v = textureLoad(atlas, t, 0).r;
        if v == 0xffffu { discard; }
        e = colour(v);
    }
    if u.srgb == 0u { return vec4<f32>(e, a); }
    return vec4<f32>(lin(e.x), lin(e.y), lin(e.z), a);
}
"#;

/// Quads in the instance buffer at most.
const MAX_QUADS: u64 = 8192;
/// Floats per quad in the instance buffer.
const STRIDE: usize = 10;

/// The window thread's side.
pub struct ListGpu {
    atlas: wgpu::Texture,
    pal: wgpu::Texture,
    rgb: wgpu::Texture,
    /// The palette in both, as last sent.
    sent: Vec<u16>,
    uniform: wgpu::Buffer,
    inst: wgpu::Buffer,
    bind: wgpu::BindGroup,
    /// Vector mode's sprites, and (faster) a list without any.
    pipeline: wgpu::RenderPipeline,
    plain: wgpu::RenderPipeline,
    /// The last two game frames (previous, current).
    prev: Option<FrameData>,
    cur: Option<FrameData>,
    /// Whether the last list glows in full.
    glow: bool,
    /// Each tag's offset to where it was in the previous frame ([`offsets`]).
    back: HashMap<u64, (f32, f32)>,
    /// The target is sRGB: colours are converted to linear.
    srgb: bool,
    /// Columns of the picture left out on each side (a direct draw only).
    pub crop: f32,
}

impl ListGpu {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let tex = |label, w, h, format| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let atlas = tex("atlas", ATLAS, ATLAS, wgpu::TextureFormat::R32Uint);
        let pal = tex("palette", 256, 128, wgpu::TextureFormat::R16Uint);
        let srgb = format.remove_srgb_suffix() != format;
        let rgb = tex("palette colours", 256, 128, if srgb { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("list uniform"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let inst = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("quads"),
            size: MAX_QUADS * STRIDE as u64 * 4,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let itex = |binding, sample_type| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                itex(0, wgpu::TextureSampleType::Uint),
                itex(1, wgpu::TextureSampleType::Uint),
                itex(3, wgpu::TextureSampleType::Float { filterable: false }),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
            ],
        });
        let av = atlas.create_view(&wgpu::TextureViewDescriptor::default());
        let pv = pal.create_view(&wgpu::TextureViewDescriptor::default());
        let cv = rgb.create_view(&wgpu::TextureViewDescriptor::default());
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&av) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&pv) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&cv) },
                wgpu::BindGroupEntry { binding: 2, resource: uniform.as_entire_binding() },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], ..Default::default() });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x2, 4 => Float32x2];
        // (Vector-mode outlines are partly covered pixels.)
        let make = |fs, blend| device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("list"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[Some(wgpu::VertexBufferLayout { array_stride: STRIDE as u64 * 4, step_mode: wgpu::VertexStepMode::Instance, attributes: &attrs })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(fs),
                targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let (pipeline, plain) = (make("fs", Some(wgpu::BlendState::ALPHA_BLENDING)), make("fs_plain", None));
        ListGpu { atlas, pal, rgb, sent: Vec::new(), uniform, inst, bind, pipeline, plain, prev: None, cur: None, glow: false, back: HashMap::new(), srgb, crop: 0.0 }
    }

    /// Atlas changes from the game thread, in order.
    pub fn upload(&mut self, queue: &wgpu::Queue, ups: Vec<Upload>) {
        for u in ups {
            if let Upload::Rect { x, y, w, h, px } = u {
                let bytes: Vec<u8> = px.iter().flat_map(|v| v.to_le_bytes()).collect();
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: &self.atlas, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
                    &bytes,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
                    wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                );
            }
        }
    }

    /// A new game frame (None: the list was not the whole picture).
    pub fn frame(&mut self, f: Option<FrameData>) {
        match f {
            Some(f) => {
                self.glow = f.glow;
                self.back = f.offsets(self.cur.as_ref().map_or(&[][..], |c| &c.quads));
                self.prev = self.cur.take();
                self.cur = Some(f);
            }
            None => {
                self.prev = None;
                self.cur = None;
            }
        }
    }

    /// Whether there is a frame to draw.
    pub fn ready(&self) -> bool {
        self.cur.is_some()
    }

    /// Whether the frame has vector-mode sprites.
    pub fn vector(&self) -> bool {
        self.cur.as_ref().is_some_and(|f| f.quads.iter().any(|q| q.vpal.is_some()))
    }

    /// Whether the picture glows in full (as of the last list).
    pub fn glow(&self) -> bool {
        self.glow
    }

    /// The game frame drawn now.
    pub fn n(&self) -> Option<u64> {
        self.cur.as_ref().map(|f| f.n)
    }

    /// The palette's rows that changed since it was last sent.
    fn send_palette(&mut self, queue: &wgpu::Queue) {
        let Some(f) = &self.cur else { return };
        if f.palette == self.sent || f.palette.len() != 256 * 128 {
            return;
        }
        let changed = |r: &usize| self.sent.get(r * 256..r * 256 + 256) != Some(&f.palette[r * 256..r * 256 + 256]);
        let (first, last) = ((0..128).find(&changed).unwrap_or(0), (0..128).rev().find(&changed).unwrap_or(127));
        let rows = &f.palette[first * 256..(last + 1) * 256];
        let c8 = |v: u16| ((v & 31) << 3 | (v & 31) >> 2) as u8;
        let bytes: Vec<u8> = rows.iter().flat_map(|v| v.to_le_bytes()).collect();
        let rgba: Vec<u8> = rows.iter().flat_map(|&v| [c8(v >> 10), c8(v >> 5), c8(v), 255]).collect();
        for (texture, d, n) in [(&self.pal, &bytes, 2), (&self.rgb, &rgba, 4)] {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: first as u32, z: 0 }, aspect: wgpu::TextureAspect::All },
                d,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256 * n), rows_per_image: None },
                wgpu::Extent3d { width: 256, height: (last + 1 - first) as u32, depth_or_array_layers: 1 },
            );
        }
        self.sent.clone_from(&f.palette);
    }

    /// Draws the current frame, each tagged quad `t` (0..1) of the way
    /// from where it was in the previous frame (jumps of more than 64
    /// pixels are not smoothed). `snap`: the target is this whole number
    /// of times the picture, and quads are put on its pixels.
    pub fn draw(&mut self, queue: &wgpu::Queue, pass: &mut wgpu::RenderPass, t: f32, snap: Option<[u32; 2]>) {
        self.send_palette(queue);
        let vector = self.vector();
        let Some(f) = &self.cur else { return };
        let mut u = Vec::with_capacity(16);
        for v in [f.width as f32 - 2.0 * self.crop, HEIGHT as f32] {
            u.extend_from_slice(&v.to_le_bytes());
        }
        u.extend_from_slice(&(f.blank as u32).to_le_bytes());
        u.extend_from_slice(&(self.srgb as u32).to_le_bytes());
        let snap = snap.unwrap_or([0, 0]);
        for v in [snap[0] as f32, snap[1] as f32, self.crop, 0.0] {
            u.extend_from_slice(&v.to_le_bytes());
        }
        queue.write_buffer(&self.uniform, 0, &u);
        // The erase colour first, then the quads.
        let mut data: Vec<f32> = vec![f.blank_x.0, 0.0, f.blank_x.1 - f.blank_x.0, HEIGHT as f32, -1.0, -1.0, 1.0, 1.0, 0.0, 0.0];
        // Each tag's offset (first quad of the tag decides it).
        for q in between(&f.quads, &self.back, 1.0 - t) {
            let (vp, vk) = q.vpal.map_or((0.0, 0.0), |p| (p as f32, 1.0));
            data.extend_from_slice(&[q.x, q.y, q.w, q.h, q.ax, q.ay, q.sw, q.sh, vp, vk]);
            if data.len() as u64 >= MAX_QUADS * STRIDE as u64 {
                break;
            }
        }
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        queue.write_buffer(&self.inst, 0, &bytes);
        pass.set_pipeline(if vector { &self.pipeline } else { &self.plain });
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.inst.slice(..));
        pass.draw(0..4, 0..(data.len() / STRIDE) as u32);
    }
}

/// Picture size of the current frame.
impl ListGpu {
    pub fn width(&self) -> Option<u32> {
        self.cur.as_ref().map(|f| f.width)
    }
}

/// The quads drawn on the CPU (what the shader does, at 1:1, no
/// interpolation), with the atlas built from `ups`: RGBA like
/// Board::scanout. For checking the list against the CPU's picture.
pub fn raster(f: &FrameData, atlas: &mut Vec<u32>, ups: &[Upload], out: &mut [u8]) {
    raster_k(f, atlas, ups, 1, out)
}

/// [`raster`] at `k` times the picture's size (`out`: width*k x HEIGHT*k
/// RGBA), sampling the atlas as the shader does: vector pictures show.
pub fn raster_k(f: &FrameData, atlas: &mut Vec<u32>, ups: &[Upload], k: u32, out: &mut [u8]) {
    raster_atlas_only(atlas, ups);
    for p in out.chunks_mut(4) {
        p.copy_from_slice(&[0, 0, 0, 255]);
    }
    let c8 = |v: u16| ((v & 31) << 3 | (v & 31) >> 2) as u8;
    let k = k.max(1) as i32;
    let (w, hh) = (f.width as i32 * k, HEIGHT as i32 * k);
    let put = |out: &mut [u8], x: i32, y: i32, v: u16| {
        if x >= 0 && y >= 0 && x < w && y < hh {
            let c = f.palette[(v & 0x7fff) as usize];
            out[((y * w + x) * 4) as usize..][..4].copy_from_slice(&[c8(c >> 10), c8(c >> 5), c8(c), 255]);
        }
    };
    for y in 0..hh {
        for x in f.blank_x.0 as i32 * k..f.blank_x.1 as i32 * k {
            put(out, x, y, f.blank);
        }
    }
    let kf = k as f32;
    let rgb = |c: u16| [c8(c >> 10) as f32, c8(c >> 5) as f32, c8(c) as f32];
    for q in &f.quads {
        let (rx, ry) = (q.sw / q.w, q.sh / q.h);
        let (x0, y0) = ((q.x * kf).round() as i32, (q.y * kf).round() as i32);
        if let Some(vp) = q.vpal {
            // The shader's vector sampling (umk3_vector::sample), blended.
            let row = (vp as usize) << 8;
            let pal: Vec<[u8; 3]> = (0..256).map(|i| rgb(f.palette[row + i]).map(|v| v as u8)).collect();
            let (tw, th) = (q.sw.round() as u32, q.sh.round() as u32);
            let mut t = umk3_vector::HdTexels { w: tw, h: th, px: Vec::with_capacity((tw * th) as usize) };
            for j in 0..th {
                let a = ((q.ay as u32 + j) * ATLAS + q.ax as u32) as usize;
                t.px.extend_from_slice(&atlas[a..a + tw as usize]);
            }
            for j in 0..(q.h * kf) as i32 {
                for i in 0..(q.w * kf) as i32 {
                    let tc = ((i as f32 + 0.5) / kf * rx - 0.5, (j as f32 + 0.5) / kf * ry - 0.5);
                    let (x, y) = (x0 + i, y0 + j);
                    if x < 0 || y < 0 || x >= w || y >= hh {
                        continue;
                    }
                    if let Some((c, a)) = umk3_vector::sample(&t, &pal, tc, rx / kf) {
                        let o = &mut out[((y * w + x) * 4) as usize..][..3];
                        for n in 0..3 {
                            o[n] = (c[n] * a + o[n] as f32 * (1.0 - a)).round() as u8;
                        }
                    }
                }
            }
            continue;
        }
        for j in 0..(q.h * kf) as i32 {
            let sy = (((j as f32 + 0.5) / kf * ry).floor()).clamp(0.0, q.sh - 1.0) as i32;
            for i in 0..(q.w * kf) as i32 {
                let sx = (((i as f32 + 0.5) / kf * rx).floor()).clamp(0.0, q.sw - 1.0) as i32;
                let v = atlas[((q.ay as i32 + sy) * ATLAS as i32 + q.ax as i32 + sx) as usize];
                if v != list::NONE as u32 {
                    put(out, x0 + i, y0 + j, v as u16);
                }
            }
        }
    }
}

/// Applies `ups` to a CPU atlas (see [`raster`]).
pub fn raster_atlas_only(atlas: &mut Vec<u32>, ups: &[Upload]) {
    if atlas.len() != (ATLAS * ATLAS) as usize {
        *atlas = vec![list::NONE as u32; (ATLAS * ATLAS) as usize];
    }
    for u in ups {
        if let Upload::Rect { x, y, w, h, px } = u {
            for j in 0..*h {
                let d = ((y + j) * ATLAS + x) as usize;
                atlas[d..d + *w as usize].copy_from_slice(&px[(j * w) as usize..][..*w as usize]);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Draws `fd` with [`ListGpu`] into an offscreen RGBA8 texture at 1:1 and
/// reads it back (headless check of the GPU path).
pub fn offscreen(fd: FrameData, ups: Vec<Upload>, state: &mut Option<(wgpu::Device, wgpu::Queue, ListGpu)>) -> Result<Vec<u8>, String> {
    if state.is_none() {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("check"),
            required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let l = ListGpu::new(&device, wgpu::TextureFormat::Rgba8Unorm);
        *state = Some((device, queue, l));
    }
    let (device, queue, l) = state.as_mut().unwrap();
    let (w, h) = (fd.width, HEIGHT as u32);
    l.upload(queue, ups);
    l.frame(Some(fd));
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let row = (w * 4).div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        l.draw(queue, &mut pass, 1.0, None);
    }
    enc.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    queue.submit([enc.finish()]);
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    let data = slice.get_mapped_range().map_err(|e| format!("{e:?}"))?;
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        out.extend_from_slice(&data[(y * row) as usize..][..(w * 4) as usize]);
    }
    Ok(out)
}
