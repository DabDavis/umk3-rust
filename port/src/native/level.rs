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
    pub slot: u32,
    pub module: u32,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub id: u32,
    pub header: u32,
    pub layers: Vec<Layer>,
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
        while slot < 8 {
            let m = rom.rl(a);
            if m == 0xFFFF_FFFF || m == 0xFFFF_FFFE {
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
            layers.push(Layer { slot, module: m, x: rom.rd(a + 0x20) as i16 as i32, y: rom.rd(a + 0x30) as i16 as i32 });
            a += 0x40;
            slot += 1;
        }
        if !layers.is_empty() {
            v.push(Stage { id, header, layers });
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
