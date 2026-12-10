//! The stages' backgrounds read straight from the ROMs, for the level
//! viewer: each stage's layers (stage_bg_table's headers, as
//! stage_bg_setup reads them), each layer's module whole, every block
//! drawn as the game would draw it, in the colours the module names (from
//! ROM: no game running). Nothing here is kept: the pictures are made
//! from the player's own ROM set when asked for.

use super::draw;
use super::list::{self, Scratch};
use crate::ctx::Mem;

const ROM_BASE: u32 = 0xFF80_0000;
/// stage_bg_table: a header's address per stage id.
const STAGE_TABLE: u32 = 0xFF95_01F0;
/// Stage ids past the last one the table holds (some are not fight
/// stages: select backdrops, portal paths, Noob's hall).
const STAGES: u32 = 0x19;

/// The stages' names by id ("KOMBAT ZONE" kodes; others from what loads
/// them).
pub fn stage_name(id: u32) -> &'static str {
    match id {
        0 => "Subway",
        1 => "Street",
        2 => "Jade's Desert (2)",
        3 => "Rooftop",
        4 => "Kahn's Tower",
        5 => "Bridge",
        6 => "Soul Chamber",
        7 => "Bell Tower",
        8 => "Kombat Temple",
        9 => "Graveyard",
        0xA => "Pit 3",
        0xB => "River Kombat",
        0xC => "Scorpion's Lair",
        0xD => "Kahn's Kave",
        0xE => "Jade's Desert",
        0xF | 0x11 => "Select backdrop",
        0x13 => "Portal path (posts)",
        0x14 => "Grey spotlight",
        0x15 => "Mode select",
        0x17 => "Red portal path",
        0x18 => "Noob's hall",
        _ => "",
    }
}

/// The program ROM as the board's memory, read only.
struct Rom<'a>(&'a [u8]);

impl Mem for Rom<'_> {
    fn rd(&mut self, a: u32) -> u16 {
        let o = (a.wrapping_sub(ROM_BASE) >> 3) as usize;
        match self.0.get(o..o + 2) {
            Some(b) if a >= ROM_BASE => u16::from_le_bytes([b[0], b[1]]),
            _ => 0,
        }
    }
    fn wr(&mut self, _a: u32, _d: u16) {}
}

impl Rom<'_> {
    fn rl(&mut self, a: u32) -> u32 {
        self.rd(a) as u32 | (self.rd(a + 16) as u32) << 16
    }
    fn ok(&self, a: u32) -> bool {
        a >= ROM_BASE && (((a - ROM_BASE) >> 3) as usize) < self.0.len()
    }
}

/// A stage's layer: its slot in the layer table (higher ones further
/// back, drawn first), its module, and where the stage puts the module
/// (its first column and row).
#[derive(Clone, Debug)]
pub struct Layer {
    /// Its entry in the stage's header (the module's address there).
    pub entry: u32,
    pub slot: u32,
    pub module: u32,
    pub x: i32,
    pub y: i32,
    /// Its x scroll when the stage starts (whole pixels), and its scroll
    /// speed (16.16) per unit of the camera's factor: see [`Stage`].
    pub scroll: i32,
    pub ratio: u32,
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub id: u32,
    pub header: u32,
    pub layers: Vec<Layer>,
    /// The camera: its scroll when the stage starts and the world's left
    /// and right ends it stays within (header +30h, +40h, +50h), and the
    /// fighters' plane's ratio (stage_layer_ratios' last). A layer's
    /// scroll is its own start plus (camera - start) * its ratio / this;
    /// a block at module column x is on screen at x - that scroll (from
    /// the 4:3 picture's left edge).
    pub camera: i32,
    /// The camera's y at rest (header +10h; shake_y's start): every layer
    /// is drawn at its rows less the one y scroll (scroll_y, 105D8A0),
    /// which only the camera's tilt after high jumps (a little up) and
    /// stage fatalities (Pit 3's: down the module to row 2329) move.
    pub camera_y: i32,
    pub world: (i32, i32),
    pub world_ratio: u32,
}

/// The stages with a background (stage_bg_setup's layer list: a module
/// and its place a layer, 1 a slot kept, FFFFFFFFh or FFFFFFFEh the end).
pub fn stages(prog: &[u8]) -> Vec<Stage> {
    let mut rom = Rom(prog);
    let mut v = vec![];
    for id in 0..STAGES {
        let header = rom.rl(STAGE_TABLE + id * 0x20);
        if !rom.ok(header) {
            continue;
        }
        let mut layers = vec![];
        let (mut a, mut slot) = (header + 0xE0, 0);
        let camera = rom.rd(header + 0x30) as i16 as i32;
        // stage_layer_ratios: nine longs; layer slot s scrolls by the
        // (7 - s)th (its layer_x, bg_layer_table +40h, is that one of
        // the nine), the fighters' plane by the last.
        let table = rom.rl(header + 0x80);
        let ratios: Vec<u32> = (0..9).map(|k| rom.rl(table + k * 0x20)).collect();
        let mut end = 0;
        while slot < 8 {
            let m = rom.rl(a);
            if m == 0xFFFF_FFFF || m == 0xFFFF_FFFE {
                end = m;
                break;
            }
            if m == 1 {
                a += 0x20;
                slot += 1;
                continue;
            }
            if !rom.ok(m) {
                break;
            }
            layers.push(Layer {
                entry: a,
                slot,
                module: m,
                x: rom.rd(a + 0x20) as i16 as i32,
                y: rom.rd(a + 0x30) as i16 as i32,
                scroll: camera,
                ratio: ratios[7 - slot as usize],
            });
            a += 0x40;
            slot += 1;
        }
        // FFFFFFFEh: then pairs (a width word's address, a layer_x) until
        // 0: that layer starts centred, at width / 2 - C7h.
        if end == 0xFFFF_FFFE {
            let mut f = a + 0x20;
            for _ in 0..16 {
                let w = rom.rl(f);
                if w == 0 || !rom.ok(w) {
                    break;
                }
                let dest = rom.rl(f + 0x20);
                let start = (rom.rd(w) as i32 >> 1) - 0xC7;
                if let Some(l) = layers.iter_mut().find(|l| 0x0105_DAB0u32.wrapping_sub(l.slot * 0x20) == dest) {
                    l.scroll = start;
                }
                f += 0x40;
            }
        }
        if !layers.is_empty() {
            let world = (rom.rd(header + 0x40) as i16 as i32, rom.rd(header + 0x50) as i16 as i32);
            let camera_y = rom.rd(header + 0x10) as i16 as i32;
            v.push(Stage { id, header, layers, camera, camera_y, world, world_ratio: ratios[8] });
        }
    }
    v
}

/// A layer's module drawn whole: `w` x `h` RGBA (transparent where no
/// block draws), its top left at column `x0`, row `y0` of the module.
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub x0: i32,
    pub y0: i32,
    pub rgba: Vec<u8>,
    pub blocks: usize,
    /// Which block drew each pixel last (its index in the module + 1; 0:
    /// none): what a click picks.
    pub owner: Vec<u16>,
    /// The module's blocks, in its own order.
    pub list: Vec<BlockInfo>,
}

/// A module's block as the editor shows it: its place and size in the
/// module (and where its pixels are drawn: `drawn`, x y w h; None if it
/// draws nothing), depth, flips, its image's entry in the module's
/// sizes and its palette's in the colour table, and their addresses.
#[derive(Clone, Debug)]
pub struct BlockInfo {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub z: u32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub image: u32,
    pub palette: u32,
    pub address: u32,
    pub gfx: u32,
    pub colours: u32,
    pub drawn: Option<(i32, i32, i32, i32)>,
}

/// Draws module `module`'s blocks in the order the game's object list
/// keeps them (depth, then row; of equal ones the later-spawned first).
pub fn draw_module(prog: &[u8], gfx: &[u8], module: u32) -> Option<Picture> {
    let mut rom = Rom(prog);
    if !rom.ok(module) {
        return None;
    }
    let blocks = super::machine::module_blocks(&mut rom, module);
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by_key(|&i| (blocks[i].z, blocks[i].y, std::cmp::Reverse(i)));
    let base = rom.rl(module + 0x30);
    let mut list: Vec<BlockInfo> = blocks
        .iter()
        .enumerate()
        .map(|(j, b)| {
            let a = base + j as u32 * 0x40;
            let (w0, w30) = (rom.rd(a) as u32, rom.rd(a + 0x30) as u32);
            BlockInfo {
                x: b.x,
                y: b.y,
                w: b.w,
                h: b.h,
                z: b.z,
                flip_x: b.command & 0x10 != 0,
                flip_y: b.command & 0x20 != 0,
                image: w30 & 0xfff,
                palette: (w0 & 0xf) + (w30 >> 12 << 4),
                address: a,
                gfx: b.offset,
                colours: b.colours,
                drawn: None,
            }
        })
        .collect();
    let mut scratch = Scratch::default();
    let mut sprites = vec![];
    for &i in &order {
        let b = &blocks[i];
        let mut n = [0u16; 18];
        n[draw::COMMAND] = b.command;
        n[draw::OFFSETLO] = b.offset as u16;
        n[draw::OFFSETHI] = (b.offset >> 16) as u16;
        n[draw::WIDTH] = b.w as u16;
        n[draw::HEIGHT] = b.h as u16;
        n[draw::SCALE_X] = 0x100;
        n[draw::SCALE_Y] = 0x100;
        n[draw::CONFIG] = 0x30;
        let Some(sp) = list::decode(&n, gfx, &mut scratch) else { continue };
        // (decode's offsets are from where the blit starts: a flipped one
        // at its far edge.)
        let x = b.x + if b.command & 0x10 != 0 { b.w - 1 } else { 0 } + sp.dx;
        let y = b.y + if b.command & 0x20 != 0 { b.h - 1 } else { 0 } + sp.dy;
        // Colours: a count, then each a word.
        let count = (rom.rd(b.colours) as usize).min(256);
        let colours: Vec<u16> = (0..count as u32).map(|k| rom.rd(b.colours + 0x10 + k * 0x10)).collect();
        list[i].drawn = Some((x, y, sp.w as i32, sp.h as i32));
        sprites.push((x, y, sp, colours, i));
    }
    if sprites.is_empty() {
        return None;
    }
    let (x0, x1) = sprites.iter().fold((i32::MAX, i32::MIN), |(a, c), (x, _, s, _, _)| (a.min(*x), c.max(x + s.w as i32)));
    let (y0, y1) = sprites.iter().fold((i32::MAX, i32::MIN), |(a, c), (_, y, s, _, _)| (a.min(*y), c.max(y + s.h as i32)));
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut rgba = vec![0u8; w * h * 4];
    let mut owner = vec![0u16; w * h];
    for (x, y, s, colours, bi) in &sprites {
        for j in 0..s.h as usize {
            let row = (y - y0) as usize + j;
            for i in 0..s.w as usize {
                let v = s.px[j * s.w as usize + i];
                if v == list::NONE {
                    continue;
                }
                let c = colours.get((v & 0xff) as usize).copied().unwrap_or(0);
                let p = row * w + (x - x0) as usize + i;
                owner[p] = *bi as u16 + 1;
                let o = p * 4;
                rgba[o..o + 4].copy_from_slice(&[((c >> 10 & 31) << 3) as u8, ((c >> 5 & 31) << 3) as u8, ((c & 31) << 3) as u8, 255]);
            }
        }
    }
    Some(Picture { w, h, x0, y0, rgba, blocks: sprites.len(), owner, list })
}

// ---- editing: the level editor changes its own copy of the program ROM
// (never the player's file); a patch is the words that differ.

/// A module's size (width, height) and its block records' place in
/// `prog` (byte offset, count; each record 8 bytes: flags word w0, x, y,
/// w30).
pub fn module_records(prog: &[u8], module: u32) -> Option<((i32, i32), usize, usize)> {
    let mut rom = Rom(prog);
    if !rom.ok(module) {
        return None;
    }
    let (w, h, n, blocks) = (rom.rd(module) as i16 as i32, rom.rd(module + 0x10) as i16 as i32, rom.rd(module + 0x20) as usize, rom.rl(module + 0x30));
    if !rom.ok(blocks) || n == 0 {
        return None;
    }
    let at = ((blocks - ROM_BASE) >> 3) as usize;
    (at + n * 8 <= prog.len()).then_some(((w, h), at, n))
}

/// Sets block `index` of `module`: its place, depth and flips; then the
/// module's blocks sorted by x again (bg_block_search looks for them by
/// x: out of order, some would never be spawned). Its index after.
#[allow(clippy::too_many_arguments)]
pub fn set_block(prog: &mut [u8], module: u32, index: usize, x: i32, y: i32, z: u32, flip_x: bool, flip_y: bool) -> Option<usize> {
    // (The real stages are only looked at.)
    if !is_custom(module) {
        return None;
    }
    let (_, at, n) = module_records(prog, module)?;
    if index >= n {
        return None;
    }
    let word = |p: &[u8], o: usize| u16::from_le_bytes([p[o], p[o + 1]]);
    let r = at + index * 8;
    let mut w0 = word(prog, r);
    w0 = (w0 & 0x00cf) | ((z.min(255) as u16) << 8) | (flip_x as u16) << 4 | (flip_y as u16) << 5;
    prog[r..r + 2].copy_from_slice(&w0.to_le_bytes());
    prog[r + 2..r + 4].copy_from_slice(&(x as i16 as u16).to_le_bytes());
    prog[r + 4..r + 6].copy_from_slice(&(y as i16 as u16).to_le_bytes());
    let mut recs: Vec<(usize, [u8; 8])> = (0..n).map(|i| (i, prog[at + i * 8..at + i * 8 + 8].try_into().unwrap())).collect();
    // (Stable: equal x keep their order.)
    recs.sort_by_key(|(_, b)| i16::from_le_bytes([b[2], b[3]]));
    for (k, (_, b)) in recs.iter().enumerate() {
        prog[at + k * 8..at + k * 8 + 8].copy_from_slice(b);
    }
    super::machine::modules_forget();
    recs.iter().position(|(i, _)| *i == index)
}

/// The words of `prog` that differ from `orig`, as patch text: a line
/// each, its bit address and value in hex.
pub fn patch_text(orig: &[u8], prog: &[u8]) -> String {
    let mut s = String::from("# UMK3 level patch: program ROM words (address value), umk3.zip revision 1.2\n");
    for o in (0..orig.len().min(prog.len())).step_by(2) {
        if orig[o..o + 2] != prog[o..o + 2] {
            let v = u16::from_le_bytes([prog[o], prog[o + 1]]);
            s.push_str(&format!("{:08X} {:04X}\n", ROM_BASE + (o as u32) * 8, v));
        }
    }
    s
}

/// Applies patch text to `prog` (lines `ADDRESS VALUE` in hex; # comments).
/// The number of words written.
pub fn apply_patch(prog: &mut [u8], text: &str) -> Result<usize, String> {
    let mut n = 0;
    for (i, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let bad = || format!("line {}: expected an address and a value in hex", i + 1);
        let mut it = line.split_whitespace();
        let (Some(a), Some(v)) = (it.next(), it.next()) else { return Err(bad()) };
        let a = u32::from_str_radix(a, 16).map_err(|_| bad())?;
        let v = u16::from_str_radix(v, 16).map_err(|_| bad())?;
        if a < ROM_BASE || a & 0xf != 0 || (((a - ROM_BASE) >> 3) as usize) + 2 > prog.len() {
            return Err(format!("line {}: {a:08X} is not a word of the program ROM", i + 1));
        }
        let o = ((a - ROM_BASE) >> 3) as usize;
        prog[o..o + 2].copy_from_slice(&v.to_le_bytes());
        n += 1;
    }
    super::machine::modules_forget();
    Ok(n)
}

/// Forgets the modules read (after the ROM's copy changed).
pub fn forget() {
    super::machine::modules_forget();
}

/// The stage module whose block records start at byte `at` of `prog`.
pub fn module_at_records(prog: &[u8], at: usize) -> Option<u32> {
    stages(prog).iter().flat_map(|s| s.layers.iter()).map(|l| l.module).find(|&m| module_records(prog, m).is_some_and(|(_, a, _)| a == at))
}

// ---- adding and removing blocks. A module's records are packed in ROM
// one after another: one that grows is moved, the first time, into the
// program ROM's unused stretch (all FFh in the ROM as made), its pointer
// (+30h) changed; that stretch's first word holds the next free record
// (so a patch carries where it put things). Its count is +20h.

/// The program ROM's unused stretch (bytes), and its header's mark.
const FREE_START: usize = 0xBE900;
const FREE_END: usize = 0xCF000;
const FREE_MARK: u16 = 0x4C56;

/// The byte ranges an edit of `module` may change (for undo): its header,
/// its records with one more after them, the free stretch's header.
pub fn edit_ranges(prog: &[u8], module: u32) -> Vec<(usize, usize)> {
    let mut v = vec![];
    if let Some((_, at, n)) = module_records(prog, module) {
        let m = ((module - ROM_BASE) >> 3) as usize;
        v.push((m, 0x50 / 8));
        v.push((at, ((n + 1) * 8).min(prog.len() - at)));
        // (A move: the records' new place, from the free stretch's next.)
        let next = free_next(prog);
        v.push((next, ((n + 1) * 8).min(FREE_END.saturating_sub(next))));
    }
    v.push((FREE_START, 4));
    v
}

/// The free stretch's next free byte.
fn free_next(prog: &[u8]) -> usize {
    let w = |o: usize| u16::from_le_bytes([prog[o], prog[o + 1]]);
    if prog.len() < FREE_END || w(FREE_START) != FREE_MARK {
        return FREE_START + 8;
    }
    FREE_START + 8 + w(FREE_START + 2) as usize * 8
}

fn set_free_next(prog: &mut [u8], next: usize) {
    prog[FREE_START..FREE_START + 2].copy_from_slice(&FREE_MARK.to_le_bytes());
    prog[FREE_START + 2..FREE_START + 4].copy_from_slice(&(((next - FREE_START - 8) / 8) as u16).to_le_bytes());
}

fn set_count(prog: &mut [u8], module: u32, n: usize) {
    let m = ((module - ROM_BASE) >> 3) as usize + 0x20 / 8;
    prog[m..m + 2].copy_from_slice(&(n as u16).to_le_bytes());
}

/// Room for one more record after `module`'s: moved into the free stretch
/// unless already at its end. The records' byte offset after.
fn grow(prog: &mut [u8], module: u32) -> Result<usize, String> {
    let (_, at, n) = module_records(prog, module).ok_or("not a module")?;
    let next = free_next(prog);
    if at + n * 8 == next && (FREE_START..FREE_END).contains(&at) {
        if next + 8 > FREE_END {
            return Err("the ROM's free space is full".into());
        }
        set_free_next(prog, next + 8);
        return Ok(at);
    }
    if next + (n + 1) * 8 > FREE_END {
        return Err("the ROM's free space is full".into());
    }
    prog.copy_within(at..at + n * 8, next);
    let ptr = ROM_BASE + (next as u32) * 8;
    let m = ((module - ROM_BASE) >> 3) as usize + 0x30 / 8;
    prog[m..m + 2].copy_from_slice(&(ptr as u16).to_le_bytes());
    prog[m + 2..m + 4].copy_from_slice(&((ptr >> 16) as u16).to_le_bytes());
    set_free_next(prog, next + (n + 1) * 8);
    Ok(next)
}

/// A copy of block `index` of `module`, `dx` columns along (kept inside
/// the module): its index after (the blocks sorted by x again).
pub fn copy_block(prog: &mut [u8], module: u32, index: usize, dx: i32) -> Result<usize, String> {
    if !is_custom(module) {
        return Err("the real stages are only looked at: make a custom level from one to change it".into());
    }
    let ((w, _), _, n) = module_records(prog, module).ok_or("not a module")?;
    if index >= n {
        return Err("no such block".into());
    }
    if n as u32 >= BG_LIMIT {
        return Err("the module has as many blocks as the game allows".into());
    }
    let (_, old_at, _) = module_records(prog, module).unwrap();
    let rec: [u8; 8] = prog[old_at + index * 8..old_at + index * 8 + 8].try_into().unwrap();
    let at = grow(prog, module)?;
    prog[at + n * 8..at + n * 8 + 8].copy_from_slice(&rec);
    set_count(prog, module, n + 1);
    // Its place: dx along, inside the module.
    let x = i16::from_le_bytes([rec[2], rec[3]]) as i32;
    let bw = draw_width(prog, module, &rec);
    let nx = (x + dx).clamp(0.min(x), (w - bw).max(x));
    let (z, fx, fy) = ((u16::from_le_bytes([rec[0], rec[1]]) >> 8) as u32, rec[0] & 0x10 != 0, rec[0] & 0x20 != 0);
    set_block(prog, module, n, nx, i16::from_le_bytes([rec[4], rec[5]]) as i32, z, fx, fy).ok_or_else(|| "could not place it".into())
}

/// Removes block `index` of `module` (not its last one).
pub fn remove_block(prog: &mut [u8], module: u32, index: usize) -> Result<(), String> {
    if !is_custom(module) {
        return Err("the real stages are only looked at: make a custom level from one to change it".into());
    }
    let (_, at, n) = module_records(prog, module).ok_or("not a module")?;
    if index >= n {
        return Err("no such block".into());
    }
    if n == 1 {
        return Err("a module keeps at least one block".into());
    }
    prog.copy_within(at + (index + 1) * 8..at + n * 8, at + index * 8);
    // (The freed record back to the ROM's unused value.)
    prog[at + (n - 1) * 8..at + n * 8].fill(0xFF);
    set_count(prog, module, n - 1);
    super::machine::modules_forget();
    Ok(())
}

/// Sets block `index`'s image and palette (entries in its module's sizes
/// and colour tables).
pub fn set_image(prog: &mut [u8], module: u32, index: usize, image: u32, palette: u32) -> Result<(), String> {
    if !is_custom(module) {
        return Err("the real stages are only looked at: make a custom level from one to change it".into());
    }
    let (_, at, n) = module_records(prog, module).ok_or("not a module")?;
    if index >= n || image > 0xfff || palette > 0xff {
        return Err("no such block".into());
    }
    let r = at + index * 8;
    let w0 = (u16::from_le_bytes([prog[r], prog[r + 1]]) & !0xf) | (palette & 0xf) as u16;
    let w30 = (image as u16) | ((palette >> 4) as u16) << 12;
    prog[r..r + 2].copy_from_slice(&w0.to_le_bytes());
    prog[r + 6..r + 8].copy_from_slice(&w30.to_le_bytes());
    super::machine::modules_forget();
    Ok(())
}

/// The most blocks a module may have (module_blocks reads no more).
const BG_LIMIT: u32 = 0xC80;

/// A record's image's width (its module's sizes table).
fn draw_width(prog: &[u8], module: u32, rec: &[u8; 8]) -> i32 {
    let mut rom = Rom(prog);
    let sizes = rom.rl(module + 0x50);
    let idx = (u16::from_le_bytes([rec[6], rec[7]]) & 0xfff) as u32;
    rom.rd(sizes + idx * 0x50) as i16 as i32
}

// ---- custom levels: the real stages are only looked at; a custom level
// is a stage's copy, made in the free stretch (each module's header and
// records copied, the stage's layer entries pointed at the copies). As a
// patch it plays in place of that stage (and the others sharing its
// header).

/// The words a module's header holds (width, height, count, blocks,
/// sizes, colours: to +90h bits), as bytes.
const MODULE_HEADER: usize = 0x90 / 8;

/// `bytes` (whole records) taken from the free stretch: their offset.
fn alloc(prog: &mut [u8], bytes: usize) -> Result<usize, String> {
    let next = free_next(prog);
    let n = bytes.div_ceil(8) * 8;
    if next + n > FREE_END {
        return Err("the ROM's free space is full".into());
    }
    set_free_next(prog, next + n);
    Ok(next)
}

/// Makes stage `id` a custom level in `prog` (the ROM as read): its
/// modules copied into the free stretch, its layers pointed at them.
pub fn make_custom(prog: &mut [u8], id: u32) -> Result<(), String> {
    let st = stages(prog).into_iter().find(|s| s.id == id).ok_or("no such stage")?;
    for l in &st.layers {
        let (_, at, n) = module_records(prog, l.module).ok_or("a layer without blocks")?;
        let m = ((l.module - ROM_BASE) >> 3) as usize;
        let header = alloc(prog, MODULE_HEADER)?;
        prog.copy_within(m..m + MODULE_HEADER, header);
        let recs = alloc(prog, n * 8)?;
        prog.copy_within(at..at + n * 8, recs);
        let put_long = |p: &mut [u8], o: usize, v: u32| {
            p[o..o + 2].copy_from_slice(&(v as u16).to_le_bytes());
            p[o + 2..o + 4].copy_from_slice(&((v >> 16) as u16).to_le_bytes());
        };
        put_long(prog, header + 0x30 / 8, ROM_BASE + recs as u32 * 8);
        let e = ((l.entry - ROM_BASE) >> 3) as usize;
        put_long(prog, e, ROM_BASE + header as u32 * 8);
    }
    super::machine::modules_forget();
    Ok(())
}

/// Whether `module` is a custom level's (its header in the free stretch).
pub fn is_custom(module: u32) -> bool {
    module >= ROM_BASE && (FREE_START..FREE_END).contains(&(((module - ROM_BASE) >> 3) as usize))
}
