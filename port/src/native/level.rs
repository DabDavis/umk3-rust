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
    /// The header's long that names the floor's colours (stage_bg_finish
    /// reads it), if the stage has a floor.
    pub floor_colours: Option<u32>,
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
        // After the list (and the fixups' 0): the floor's picture, colours,
        // rows, scroll and hook; a 0 picture: no floor.
        let mut floor = a + 0x20;
        if end == 0xFFFF_FFFE {
            let mut f = a + 0x20;
            for _ in 0..16 {
                let w = rom.rl(f);
                if w == 0 {
                    floor = f + 0x20;
                }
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
            let fc = rom.rl(floor + 0x20);
            let floor_colours = (end != 0 && rom.rl(floor) != 0 && rom.ok(fc)).then_some(floor + 0x20);
            v.push(Stage { id, header, layers, camera, camera_y, world, world_ratio: ratios[8], floor_colours });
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
        if let Some(name) = line.strip_prefix("preset ") {
            n += preset(prog, name.trim()).map_err(|e| format!("line {}: {e}", i + 1))?;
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

/// Room for one more `unit`-byte entry after the `count` at byte `at` (a
/// module's records or one of its tables): in place when the bytes after
/// are unused room of the free stretch (FFh: a move's spare entries or a
/// deleted block's) or its end; else the whole moved there, with room for
/// [`SPARE`] more. Its byte offset after.
fn room(prog: &mut [u8], at: usize, count: usize, unit: usize) -> Result<usize, String> {
    let next = free_next(prog);
    let (slot, end) = (at + count * unit, at + (count + 1) * unit);
    if (FREE_START..FREE_END).contains(&at) && slot >= FREE_START + 8 && end <= FREE_END && prog[slot..end].iter().all(|&b| b == 0xFF) {
        if end > next {
            if slot > next {
                // (Past the free stretch's next byte: not this one's.)
                return relocate(prog, at, count, unit);
            }
            set_free_next(prog, end.div_ceil(8) * 8);
        }
        return Ok(at);
    }
    relocate(prog, at, count, unit)
}

/// A move's spare entries (left FFh).
const SPARE: usize = 16;

fn relocate(prog: &mut [u8], at: usize, count: usize, unit: usize) -> Result<usize, String> {
    let to = alloc(prog, (count + 1 + SPARE) * unit).or_else(|_| alloc(prog, (count + 1) * unit))?;
    prog.copy_within(at..at + count * unit, to);
    Ok(to)
}

fn put_long(p: &mut [u8], o: usize, v: u32) {
    p[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

fn get_long(p: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(p[o..o + 4].try_into().unwrap())
}

/// Byte offset of ROM address `a`.
fn byte(a: u32) -> usize {
    ((a - ROM_BASE) >> 3) as usize
}

/// Room for one more record after `module`'s (its pointer, +30h, changed
/// if they moved). The records' byte offset after.
fn grow(prog: &mut [u8], module: u32) -> Result<usize, String> {
    let (_, at, n) = module_records(prog, module).ok_or("not a module")?;
    let to = room(prog, at, n, 8)?;
    if to != at {
        put_long(prog, byte(module) + 0x30 / 8, ROM_BASE + (to as u32) * 8);
    }
    Ok(to)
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

// ---- bringing blocks and layers in from other stages. A block's record
// names its image and colours by entries in its own module's tables (the
// sizes at +50h, 10 bytes each; the colours' addresses at +70h, a long
// each), so a block taken from another module brings those entries with
// it: found in the custom module's tables, or added to its own copies of
// them (made in the free stretch the first time). The pictures themselves
// are the graphics ROM's, the colours the program ROM's: only the
// entries are copied.

/// A block as the editor's clipboard keeps it: its record, its image's
/// entry (width, height, picture's address, flags), its colours' address.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub rec: [u8; 8],
    pub size: [u8; 10],
    pub colours: u32,
}

impl Clip {
    /// As hex (44 digits), and back.
    pub fn to_hex(&self) -> String {
        self.rec.iter().chain(&self.size).chain(&self.colours.to_le_bytes()).map(|b| format!("{b:02X}")).collect()
    }
    pub fn from_hex(s: &str) -> Option<Clip> {
        let b: Vec<u8> = (0..s.len() / 2).map(|i| u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()).collect::<Option<_>>()?;
        (b.len() == 22).then(|| Clip { rec: b[0..8].try_into().unwrap(), size: b[8..18].try_into().unwrap(), colours: get_long(&b, 18) })
    }
}

/// Block `index` of `module` (any module: the real stages' too) for the
/// clipboard.
pub fn clip_block(prog: &[u8], module: u32, index: usize) -> Option<Clip> {
    let (_, at, n) = module_records(prog, module)?;
    if index >= n {
        return None;
    }
    let rec: [u8; 8] = prog[at + index * 8..at + index * 8 + 8].try_into().unwrap();
    let (image, palette) = rec_entries(&rec);
    let m = byte(module);
    let sizes = byte(get_long(prog, m + 0x50 / 8)) + image * 10;
    let colours = byte(get_long(prog, m + 0x70 / 8)) + palette * 4;
    let size = prog.get(sizes..sizes + 10)?.try_into().unwrap();
    Some(Clip { rec, size, colours: get_long(prog.get(colours..colours + 4)?, 0) })
}

/// A record's image and palette entries.
fn rec_entries(rec: &[u8]) -> (usize, usize) {
    let (w0, w30) = (u16::from_le_bytes([rec[0], rec[1]]) as usize, u16::from_le_bytes([rec[6], rec[7]]) as usize);
    (w30 & 0xfff, (w0 & 0xf) + (w30 >> 12 << 4))
}

/// `entry`'s index in the table at `module` + `field` (entries `unit`
/// bytes; those its blocks use are its own): one already there, or added
/// after them (no more than `limit`).
fn table_entry(prog: &mut [u8], module: u32, field: usize, unit: usize, entry: &[u8], used: usize, limit: usize) -> Result<usize, String> {
    let ptr = byte(module) + field / 8;
    let at = byte(get_long(prog, ptr));
    if let Some(i) = (0..used).find(|i| prog.get(at + i * unit..at + (i + 1) * unit) == Some(entry)) {
        return Ok(i);
    }
    if used > limit {
        return Err("the layer uses as many different pictures or colours as a block can name".into());
    }
    let to = room(prog, at, used, unit)?;
    prog[to + used * unit..to + (used + 1) * unit].copy_from_slice(entry);
    if to != at {
        put_long(prog, ptr, ROM_BASE + (to as u32) * 8);
    }
    Ok(used)
}

/// Adds the clipboard's block to `module` (a custom level's) at column
/// `x`, row `y`, with its image and colours: its index after.
pub fn paste_block(prog: &mut [u8], module: u32, clip: &Clip, x: i32, y: i32) -> Result<usize, String> {
    if !is_custom(module) {
        return Err("the real stages are only looked at: make a custom level from one to change it".into());
    }
    let (_, at, n) = module_records(prog, module).ok_or("not a module")?;
    if n as u32 >= BG_LIMIT {
        return Err("the module has as many blocks as the game allows".into());
    }
    // (The tables' entries the module's blocks use.)
    let (images, palettes) = (0..n).map(|i| rec_entries(&prog[at + i * 8..at + i * 8 + 8])).fold((0, 0), |(a, b), (i, p)| (a.max(i + 1), b.max(p + 1)));
    let image = table_entry(prog, module, 0x50, 10, &clip.size, images, 0xfff)?;
    let palette = table_entry(prog, module, 0x70, 4, &clip.colours.to_le_bytes(), palettes, 0xff)?;
    let mut rec = clip.rec;
    let w0 = (u16::from_le_bytes([rec[0], rec[1]]) & !0xf) | (palette & 0xf) as u16;
    let w30 = image as u16 | ((palette >> 4) as u16) << 12;
    rec[0..2].copy_from_slice(&w0.to_le_bytes());
    rec[6..8].copy_from_slice(&w30.to_le_bytes());
    let at = grow(prog, module)?;
    prog[at + n * 8..at + n * 8 + 8].copy_from_slice(&rec);
    set_count(prog, module, n + 1);
    let (z, fx, fy) = ((w0 >> 8) as u32, rec[0] & 0x10 != 0, rec[0] & 0x20 != 0);
    set_block(prog, module, n, x, y, z, fx, fy).ok_or_else(|| "could not place it".into())
}

/// Makes custom module `module`'s layer (each layer of a custom level has
/// its own) show `source` (any stage's module) instead: a copy of it, as
/// [`make_custom`] makes. The copy's address.
pub fn replace_layer(prog: &mut [u8], module: u32, source: u32) -> Result<u32, String> {
    if !is_custom(module) {
        return Err("the real stages are only looked at: make a custom level from one to change it".into());
    }
    let entry = stages(prog).iter().flat_map(|s| s.layers.iter()).find(|l| l.module == module).map(|l| l.entry).ok_or("not a layer's module")?;
    let (_, at, n) = module_records(prog, source).ok_or("that layer has no blocks")?;
    let header = alloc(prog, MODULE_HEADER)?;
    let m = byte(source);
    prog.copy_within(m..m + MODULE_HEADER, header);
    let recs = alloc(prog, n * 8)?;
    prog.copy_within(at..at + n * 8, recs);
    put_long(prog, header + 0x30 / 8, ROM_BASE + recs as u32 * 8);
    let copy = ROM_BASE + header as u32 * 8;
    put_long(prog, byte(entry), copy);
    super::machine::modules_forget();
    Ok(copy)
}

/// The byte ranges [`paste_block`] or [`replace_layer`] may change (for
/// undo): the free stretch whole, and the stages' layer entries.
pub fn import_ranges(prog: &[u8]) -> Vec<(usize, usize)> {
    let mut v = vec![(FREE_START, FREE_END - FREE_START)];
    for s in stages(prog) {
        for l in s.layers {
            v.push((byte(l.entry), 4));
        }
    }
    v
}

// ---- colours: a custom level's blocks and floor may take other colours.
// Each module's colour table and each palette it names are copied into
// the free stretch, passed through a colour function (the game finds a
// palette by its address: a copy is a palette of its own).

/// Gives custom level `id` (made with [`make_custom`]) new colours: every
/// colour its layers' blocks and its floor use, through `f` (15-bit
/// colours, 0RRRRRGGGGGBBBBB). The palettes copied.
pub fn recolour(prog: &mut [u8], id: u32, f: &dyn Fn(u16) -> u16) -> Result<usize, String> {
    let st = stages(prog).into_iter().find(|s| s.id == id).ok_or("no such stage")?;
    if st.layers.iter().any(|l| !is_custom(l.module)) {
        return Err("the real stages are only looked at: make a custom level from one to change it".into());
    }
    let mut done = std::collections::HashMap::new();
    for l in &st.layers {
        let (_, at, n) = module_records(prog, l.module).ok_or("a layer without blocks")?;
        let used = (0..n).map(|i| rec_entries(&prog[at + i * 8..at + i * 8 + 8]).1 + 1).max().unwrap_or(0);
        let ptr = byte(l.module) + 0x70 / 8;
        let table = byte(get_long(prog, ptr));
        if table + used * 4 > prog.len() {
            return Err("a layer's colour table is outside the ROM".into());
        }
        let copy = alloc(prog, used * 4)?;
        for i in 0..used {
            let p = get_long(prog, table + i * 4);
            let q = recoloured(prog, p, f, &mut done)?;
            put_long(prog, copy + i * 4, q);
        }
        put_long(prog, ptr, ROM_BASE + copy as u32 * 8);
    }
    if let Some(e) = st.floor_colours {
        let p = get_long(prog, byte(e));
        let q = recoloured(prog, p, f, &mut done)?;
        put_long(prog, byte(e), q);
    }
    super::machine::modules_forget();
    Ok(done.len())
}

/// Palette `p` (a count, then the colours, words) copied through `f`
/// (once per palette): the copy's address.
fn recoloured(prog: &mut [u8], p: u32, f: &dyn Fn(u16) -> u16, done: &mut std::collections::HashMap<u32, u32>) -> Result<u32, String> {
    if let Some(&q) = done.get(&p) {
        return Ok(q);
    }
    if p < ROM_BASE || p & 0xf != 0 {
        return Ok(p);
    }
    let o = byte(p);
    let word = |prog: &[u8], o: usize| prog.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let count = word(prog, o).ok_or("a palette outside the ROM")? as usize;
    if count > 256 || o + 2 + count * 2 > prog.len() {
        return Ok(p);
    }
    let to = alloc(prog, 2 + count * 2)?;
    prog.copy_within(o..o + 2, to);
    for k in 0..count {
        let c = word(prog, o + 2 + k * 2).unwrap();
        let d = (c & 0x8000) | (f(c & 0x7fff) & 0x7fff);
        prog[to + 2 + k * 2..to + 4 + k * 2].copy_from_slice(&d.to_le_bytes());
    }
    let q = ROM_BASE + to as u32 * 8;
    done.insert(p, q);
    Ok(q)
}

/// A 15-bit colour's hue turned by `degrees` (saturation and brightness
/// kept), and its saturation times `sat`.
pub fn hue_turn(c: u16, degrees: f32, sat: f32) -> u16 {
    hue_map(c, &|h| h + degrees, sat)
}

/// Warm colours (reds, oranges, browns: hue within `width` of red) turned
/// by `degrees`, fading out to the band's edge; the rest kept.
pub fn warm_turn(c: u16, degrees: f32, width: f32) -> u16 {
    hue_map(
        c,
        &|h| {
            let off = if h > 180.0 { h - 360.0 } else { h };
            let t = (1.0 - (off.abs() - width * 0.75).max(0.0) / (width * 0.25)).clamp(0.0, 1.0);
            h + degrees * t
        },
        1.0,
    )
}

fn hue_map(c: u16, turn: &dyn Fn(f32) -> f32, sat: f32) -> u16 {
    let (r, g, b) = ((c >> 10 & 31) as f32 / 31.0, (c >> 5 & 31) as f32 / 31.0, (c & 31) as f32 / 31.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    if d <= 0.0 {
        return c;
    }
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } * 60.0;
    let (h, s, v) = (turn(h).rem_euclid(360.0), (d / max * sat).min(1.0), max);
    let k = |n: f32| {
        let k = (n + h / 60.0) % 6.0;
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    let q = |x: f32| (x * 31.0).round().clamp(0.0, 31.0) as u16;
    q(k(5.0)) << 10 | q(k(3.0)) << 5 | q(k(1.0))
}

/// The ready-made custom levels, by name (a patch's `preset NAME` line):
/// made from the player's own ROM when the game starts.
pub const PRESETS: &[(&str, &str, u32)] = &[("blue-subway", "Blue Subway", 0)];

/// Makes ready-made custom level `name` in `prog`: the words it changed.
pub fn preset(prog: &mut [u8], name: &str) -> Result<usize, String> {
    let orig = prog.to_vec();
    match name {
        // The Subway in the blue of MK2's portal: its reds and browns
        // turned to blue (a player's request).
        "blue-subway" => {
            let f = |c| warm_turn(c, BLUE_TURN, 70.0);
            make_custom(prog, 0)?;
            recolour(prog, 0, &f)?;
            recolour_in_place(prog, SUBWAY_OBJECT_COLOURS, &f)?;
        }
        _ => return Err(format!("no ready-made level called {name}")),
    }
    Ok(orig.chunks(2).zip(prog.chunks(2)).filter(|(a, b)| a != b).count())
}

/// The palettes of the Subway's own objects (stage_init_subway's and
/// subway_obj's: the platform's edge, rails, lights, pillars, trains; named
/// by their pictures' headers FFCE3F70-FFCE4510 and the object tables
/// FF960AB0-FF961F50). Nothing but the Subway uses them (checked: every
/// stage's fight loads them only there, and no other ROM long names them).
const SUBWAY_OBJECT_COLOURS: &[u32] = &[
    0xFFD1_9640, 0xFFD1_9A50, 0xFFD1_A380, 0xFFD1_A790, 0xFFD1_A8A0, 0xFFDA_EA90, 0xFFDA_EBA0,
    0xFFDA_EDB0, 0xFFDA_F1C0, 0xFFDA_F2D0, 0xFFDA_F6E0, 0xFFDA_FAF0, 0xFFDA_FF00, 0xFFDB_0310,
];

/// Palettes `list` (only the stage's own) given new colours where they
/// are, through `f`.
fn recolour_in_place(prog: &mut [u8], list: &[u32], f: &dyn Fn(u16) -> u16) -> Result<(), String> {
    for &p in list {
        let o = byte(p);
        let count = prog.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or("a palette outside the ROM")?;
        if count > 256 || o + 2 + count * 2 > prog.len() {
            return Err(format!("{p:08X} is not a palette"));
        }
        for k in 0..count {
            let at = o + 2 + k * 2;
            let c = u16::from_le_bytes([prog[at], prog[at + 1]]);
            let d = (c & 0x8000) | (f(c & 0x7fff) & 0x7fff);
            prog[at..at + 2].copy_from_slice(&d.to_le_bytes());
        }
    }
    Ok(())
}

/// The Subway's reds and browns (hue about 10) to blue (about 225).
const BLUE_TURN: f32 = 215.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// A program ROM with the free stretch and one module whose tables
    /// sit in ROM (records at 1000h, sizes at 2000h, colours at 3000h).
    fn rom() -> (Vec<u8>, u32) {
        let mut p = vec![0u8; FREE_END + 0x100];
        p[FREE_START..FREE_END].fill(0xFF);
        let module = ROM_BASE + 0x800 * 8;
        let m = 0x800;
        p[m..m + 2].copy_from_slice(&400u16.to_le_bytes());
        p[m + 2..m + 4].copy_from_slice(&254u16.to_le_bytes());
        p[m + 4..m + 6].copy_from_slice(&2u16.to_le_bytes());
        put_long(&mut p, m + 6, ROM_BASE + 0x1000 * 8);
        put_long(&mut p, m + 10, ROM_BASE + 0x2000 * 8);
        put_long(&mut p, m + 14, ROM_BASE + 0x3000 * 8);
        // Two blocks: image 0 palette 0 at x 0, image 1 palette 1 at x 50.
        p[0x1000..0x1008].copy_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
        p[0x1008..0x1010].copy_from_slice(&[1, 0, 50, 0, 0, 0, 1, 0]);
        for i in 0..2 {
            p[0x2000 + i * 10..0x2000 + i * 10 + 2].copy_from_slice(&16u16.to_le_bytes());
            p[0x2000 + i * 10 + 4] = i as u8 + 1;
            put_long(&mut p, 0x3000 + i * 4, 0xFF90_0000 + i as u32 * 0x100);
        }
        (p, module)
    }

    /// The module copied into the free stretch, as make_custom does.
    fn custom(p: &mut Vec<u8>, module: u32) -> u32 {
        let header = alloc(p, MODULE_HEADER).unwrap();
        let m = byte(module);
        p.copy_within(m..m + MODULE_HEADER, header);
        let recs = alloc(p, 16).unwrap();
        p.copy_within(0x1000..0x1010, recs);
        put_long(p, header + 6, ROM_BASE + recs as u32 * 8);
        ROM_BASE + header as u32 * 8
    }

    #[test]
    fn paste_reuses_or_adds_entries() {
        let (mut p, real) = rom();
        let c = custom(&mut p, real);
        // Its own block: the entries found, none added.
        let clip = clip_block(&p, c, 1).unwrap();
        assert_eq!(Clip::from_hex(&clip.to_hex()), Some(clip.clone()));
        let tables = (get_long(&p, byte(c) + 10), get_long(&p, byte(c) + 14));
        paste_block(&mut p, c, &clip, 100, 0).unwrap();
        assert_eq!((get_long(&p, byte(c) + 10), get_long(&p, byte(c) + 14)), tables);
        // A foreign one: both tables copied with a third entry; the ROM's
        // tables unchanged.
        let mut other = clip.clone();
        other.size[4] = 9;
        other.colours = 0xFF91_0000;
        let rom_tables = p[0x2000..0x3010].to_vec();
        let i = paste_block(&mut p, c, &other, 20, 0).unwrap();
        assert_eq!(p[0x2000..0x3010], rom_tables[..]);
        let (_, at, n) = module_records(&p, c).unwrap();
        assert_eq!(n, 4);
        assert_eq!(rec_entries(&p[at + i * 8..at + i * 8 + 8]), (2, 2));
        assert_eq!(clip_block(&p, c, i).unwrap().size, other.size);
        assert_eq!(clip_block(&p, c, i).unwrap().colours, other.colours);
        // (Sorted by x: 0, 20, 50, 100.)
        let xs: Vec<i16> = (0..n).map(|k| i16::from_le_bytes([p[at + k * 8 + 2], p[at + k * 8 + 3]])).collect();
        assert_eq!(xs, [0, 20, 50, 100]);
        // A second foreign one: added in place, in the copies' spare room.
        let next = free_next(&p);
        let tables = (get_long(&p, byte(c) + 10), get_long(&p, byte(c) + 14));
        other.size[4] = 10;
        paste_block(&mut p, c, &other, 30, 0).unwrap();
        assert_eq!((get_long(&p, byte(c) + 10), get_long(&p, byte(c) + 14)), tables);
        assert_eq!(free_next(&p), next);
        // The real module is refused.
        assert!(paste_block(&mut p, real, &other, 0, 0).is_err());
    }

    #[test]
    fn warm_colours_turn_blue_and_palettes_are_copied() {
        let hue = |c: u16| {
            let (r, g, b) = ((c >> 10 & 31) as i32, (c >> 5 & 31) as i32, (c & 31) as i32);
            (r, g, b)
        };
        // Red and a brown go blue; green, blue and greys stay.
        let (r, g, b) = hue(warm_turn(0x7C00, BLUE_TURN, 70.0));
        assert!(b > r && b > g, "{r} {g} {b}");
        let (r, g, b) = hue(warm_turn(0x2CE7, BLUE_TURN, 70.0));
        assert!(b > r, "{r} {g} {b}");
        for c in [0x03E0, 0x001F, 0x4210, 0] {
            assert_eq!(warm_turn(c, BLUE_TURN, 70.0), c);
        }
        // A palette: copied once, through f, the ROM's left as it was.
        let (mut p, _) = rom();
        let at = 0x4000;
        p[at..at + 2].copy_from_slice(&2u16.to_le_bytes());
        p[at + 2..at + 4].copy_from_slice(&0x7C00u16.to_le_bytes());
        p[at + 4..at + 6].copy_from_slice(&0x8001u16.to_le_bytes());
        let pal = ROM_BASE + at as u32 * 8;
        let mut done = std::collections::HashMap::new();
        let f = |c: u16| c ^ 1;
        let q = recoloured(&mut p, pal, &f, &mut done).unwrap();
        assert_ne!(q, pal);
        assert!(is_custom(q));
        assert_eq!(recoloured(&mut p, pal, &f, &mut done).unwrap(), q);
        let o = byte(q);
        assert_eq!(p[o..o + 6], [2, 0, 0x01, 0x7C, 0x00, 0x80]);
        assert_eq!(p[at + 2..at + 6], [0x00, 0x7C, 0x01, 0x80]);
    }
}