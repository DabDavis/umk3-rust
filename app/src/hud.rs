//! Practice's strip at the foot of the picture: the controls, lit while
//! they are held, and under them the last ones pressed (newest on the
//! right). What was pressed is the menu's to say ([`Menu::pads`]); the
//! strip is drawn here, laid over the game's picture by the host
//! ([`crate::gpu::Gpu::overlay`]).

use crate::input::{BLOCK, DOWN, HK, HP, LEFT, LK, LP, RIGHT, RUN, UP};
use crate::lobby::art::{Art, Canvas, Font, Rgb, H};
use umk3_port::funcs::mainmenu::{Menu, Pressed};

/// The strip's lines: the picture's last ones.
pub const ROWS: usize = 33;
const TOP: i32 = H - ROWS as i32;
/// A side's width: both fit in the original picture's 400.
const SIDE: i32 = 196;
/// The history's, of one side alone.
const ALONE: i32 = 320;
/// What is on the strip, left to right, and each one's place and width.
const STICK: [u16; 4] = [LEFT, DOWN, UP, RIGHT];
const BUTTONS: [(u16, &str, Rgb); 6] = [
    (HP, "HP", [255, 208, 64]),
    (LP, "LP", [255, 208, 64]),
    (HK, "HK", [255, 112, 80]),
    (LK, "LK", [255, 112, 80]),
    (BLOCK, "BL", [112, 168, 255]),
    (RUN, "RN", [104, 232, 104]),
];
const WHITE: Rgb = [240, 240, 248];
const DIM: Rgb = [120, 124, 150];
const DARK: Rgb = [12, 12, 20];

/// Up, and up and right; the others are these turned.
const STRAIGHT: [&[u8; 9]; 9] = [b"....#....", b"...###...", b"..#####..", b".#######.", b"#########", b"...###...", b"...###...", b"...###...", b"........."];
const SLANT: [&[u8; 9]; 9] = [b"..#######", b"...######", b"....#####", b"...######", b"..#######", b".####.###", b"####...##", b".##.....#", b"........."];

#[derive(Default)]
pub struct Hud {
    art: Option<Art>,
    /// The menu's count when the strip was drawn.
    n: Option<u32>,
    /// The note on the strip instead.
    note: Option<String>,
    strip: Vec<u8>,
}

impl Hud {
    /// Draws the strip anew if it has changed: `Some` of what is to be
    /// shown from now on (`None`: nothing). `pw` is the picture's width.
    /// `note`: a line of text instead (a match's).
    pub fn update(&mut self, menu: &Menu, note: Option<&str>, rom: &[u16], gfx: &[u8], pw: usize) -> Option<Option<&[u8]>> {
        if note != self.note.as_deref() {
            self.note = note.map(Into::into);
            // (What is under it: anew.)
            self.n = None;
            let Some(note) = note else { return Some(None) };
            let a = self.art.get_or_insert_with(|| Art::new(rom, gfx));
            let mut cv = Canvas::new(pw);
            cv.px.fill(0);
            // (In the 4:3 middle: wide screen may be off.)
            let text = a.cut(Font::Small, &note.to_uppercase(), 400 - 24);
            let w = a.width(Font::Small, &text) + 12;
            let (x, y) = ((pw as i32 + 400) / 2 - w - 4, H - 17);
            solid(&mut cv, x, y, w, 14, 150, false);
            cv.small(a, x + 6, y + 3, &text, WHITE);
            solid(&mut cv, x, y, w, 14, 150, true);
            self.strip.clear();
            self.strip.extend_from_slice(&cv.px[TOP as usize * pw * 4..]);
            return Some(Some(&self.strip));
        }
        if note.is_some() {
            return None;
        }
        if menu.practice && self.art.is_none() {
            self.art = Some(Art::new(rom, gfx));
        }
        let n = (menu.practice && menu.fighting).then_some(menu.pads_n);
        if n == self.n {
            return None;
        }
        self.n = n;
        let Some(a) = self.art.as_ref().filter(|_| n.is_some()) else { return Some(None) };
        let mut cv = Canvas::new(pw);
        cv.px.fill(0);
        let mid = pw as i32 / 2;
        if menu.other {
            side(&mut cv, a, menu, 0, mid - 2 - SIDE, SIDE);
            side(&mut cv, a, menu, 1, mid + 2, SIDE);
        } else {
            side(&mut cv, a, menu, menu.side(), mid - SIDE / 2, ALONE);
        }
        self.strip.clear();
        self.strip.extend_from_slice(&cv.px[TOP as usize * pw * 4..]);
        Some(Some(&self.strip))
    }
}

/// One side's controls, from `x`, and what it pressed, `wide` and centred
/// under them.
fn side(cv: &mut Canvas, a: &Art, menu: &Menu, n: usize, x: i32, wide: i32) {
    let held = menu.pads[n];
    let mut cx = x;
    let y = TOP + 1;
    for dir in STICK {
        let on = held & dir != 0;
        key(cv, a, cx, y, 14, on, WHITE);
        arrow(cv, cx + 2, y + 3, dir, if on { DARK } else { DIM });
        cx += 16;
    }
    for (b, name, c) in BUTTONS {
        let on = held & b != 0;
        key(cv, a, cx, y, 20, on, c);
        let w = a.width(Font::Small, name);
        cv.small(a, cx + (21 - w) / 2, y + 4, name, if on { WHITE } else { DIM });
        cx += 22;
    }
    solid(cv, x, y, SIDE, 15, 255, true);
    // What was pressed: from the right, as many as there is room for.
    let (x, y) = (x - (wide - SIDE) / 2, TOP + 18);
    solid(cv, x, y, wide, 13, 168, false);
    let mut right = x + wide - 4;
    for p in menu.history[n].iter().rev() {
        let w = width(a, p);
        let before = if p.with { PLUS } else if p.later { 12 } else { 5 };
        if right - w - before < x {
            break;
        }
        let mut px = right - w;
        right = px - before;
        if p.with {
            plus(cv, px - PLUS + 1, y + 4);
        }
        let mut first = true;
        if p.bits & 15 != 0 {
            arrow(cv, px, y + 2, p.bits & 15, WHITE);
            px += ARROW;
            first = false;
        }
        for (_, name, c) in BUTTONS.iter().filter(|b| p.bits & b.0 != 0) {
            if !std::mem::take(&mut first) {
                plus(cv, px + 1, y + 4);
                px += PLUS;
            }
            cv.small(a, px, y + 3, name, *c);
            px += a.width(Font::Small, name);
        }
    }
    solid(cv, x, y, wide, 13, 168, true);
}

const ARROW: i32 = 10;
const PLUS: i32 = 7;

fn width(a: &Art, p: &Pressed) -> i32 {
    let names: Vec<i32> = BUTTONS.iter().filter(|b| p.bits & b.0 != 0).map(|b| a.width(Font::Small, b.1)).collect();
    let things = names.len() as i32 + (p.bits & 15 != 0) as i32;
    names.iter().sum::<i32>() + if p.bits & 15 != 0 { ARROW } else { 0 } + (things - 1).max(0) * PLUS
}

/// A key of the strip; lit: its own colour.
fn key(cv: &mut Canvas, a: &Art, x: i32, y: i32, w: i32, on: bool, c: Rgb) {
    cv.slab(a, x, y, w, 15, false);
    if on {
        // (White's arrow is dark on it, the others' names white.)
        let k = if c == WHITE { 1 } else { 2 };
        cv.rect(x + 1, y + 1, w - 2, 13, c.map(|v| v / k));
        cv.frame(x, y, w, 15, 1, c);
    }
}

fn plus(cv: &mut Canvas, x: i32, y: i32) {
    cv.rect(x, y + 2, 5, 1, DIM);
    cv.rect(x + 2, y, 1, 5, DIM);
}

/// An arrow, 9 x 9, for the stick's `bits`.
fn arrow(cv: &mut Canvas, x: i32, y: i32, bits: u16, c: Rgb) {
    let dx = (bits & RIGHT != 0) as i32 - (bits & LEFT != 0) as i32;
    let dy = (bits & DOWN != 0) as i32 - (bits & UP != 0) as i32;
    let shape = if dx != 0 && dy != 0 { &SLANT } else { &STRAIGHT };
    for j in 0..9i32 {
        for i in 0..9i32 {
            // (Which of the shape's points is here.)
            let (u, v) = match (dx, dy) {
                (0, -1) | (1, -1) => (i, j),
                (0, _) => (i, 8 - j),
                (1, 0) => (j, 8 - i),
                (-1, 0) => (j, i),
                (-1, -1) => (8 - i, j),
                (1, _) => (i, 8 - j),
                _ => (8 - i, 8 - j),
            };
            if shape[v as usize][u as usize] == b'#' {
                cv.rect(x + i, y + j, 1, 1, c);
            }
        }
    }
}

/// Makes a rectangle seen, at `alpha`; what has been drawn (all that is not
/// black) wholly.
fn solid(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, alpha: u8, drawn: bool) {
    for j in y..(y + h).min(H) {
        for i in x.max(0)..(x + w).min(cv.w) {
            let o = ((j * cv.w + i) * 4) as usize;
            let ink = cv.px[o..o + 3] != [0; 3];
            cv.px[o + 3] = if drawn && ink { 255 } else if drawn && alpha == 255 { 0 } else { alpha };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_is_as_wide_as_its_keys() {
        assert_eq!(STICK.len() as i32 * 16 + BUTTONS.len() as i32 * 22, SIDE);
        assert!(SIDE * 2 + 4 <= umk3_port::native::machine::WIDTH as i32);
    }
}
