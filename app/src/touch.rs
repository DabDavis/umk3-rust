//! The touch screen's controls (the Android app): a stick on the left, the
//! cabinet's six buttons on the right in its two rows (HP BL HK over LP RN
//! LK), COIN and START at the foot. Each finger is held by what it first
//! touched: the stick follows it anywhere, a button's finger may slide onto
//! the next button (a run of presses without lifting). They are drawn as
//! a translucent picture over the whole window ([`Touch::picture`], laid on
//! by `Gpu::screen_overlay`), at half the window's resolution.

use crate::input::{BLOCK, COIN, DOWN, HK, HP, LEFT, LK, LP, RIGHT, RUN, START, UP};
use std::collections::HashMap;

/// What a finger holds.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold {
    Stick,
    Button(usize),
    Nothing,
}

struct Button {
    bit: u16,
    label: &'static str,
    /// Centre and radius, in window pixels.
    at: [f32; 2],
    r: f32,
}

#[derive(Default)]
pub struct Touch {
    size: [f32; 2],
    stick: [f32; 3],
    buttons: Vec<Button>,
    fingers: HashMap<u64, (Hold, [f32; 2])>,
    /// The bits held, as last drawn.
    drawn: Option<u16>,
}

/// The picture's scale against the window (half: smaller to upload).
const SCALE: f32 = 0.5;

impl Touch {
    /// For a window of `w` x `h` pixels.
    pub fn resize(&mut self, w: u32, h: u32) {
        let (w, h) = (w as f32, h as f32);
        if self.size == [w, h] {
            return;
        }
        self.size = [w, h];
        // (A unit: a hundredth of the shorter side.)
        let u = w.min(h) / 100.0;
        self.stick = [24.0 * u, h - 30.0 * u, 19.0 * u];
        let r = 8.5 * u;
        let gap = 20.0 * u;
        let rows = [(h - 48.0 * u, [(HP, "HP"), (BLOCK, "BL"), (HK, "HK")]), (h - 26.0 * u, [(LP, "LP"), (RUN, "RN"), (LK, "LK")])];
        self.buttons.clear();
        for (y, row) in rows {
            for (i, (bit, label)) in row.into_iter().enumerate() {
                self.buttons.push(Button { bit, label, at: [w - 14.0 * u - (2 - i) as f32 * gap, y], r });
            }
        }
        for (dx, bit, label) in [(-13.0, COIN, "COIN"), (13.0, START, "START")] {
            self.buttons.push(Button { bit, label, at: [w / 2.0 + dx * u, h - 7.0 * u], r: 5.5 * u });
        }
        self.fingers.clear();
        self.drawn = None;
    }

    /// What is under a new finger at `p`.
    fn hit(&self, p: [f32; 2]) -> Hold {
        // (A little past each button's edge counts.)
        let near = self
            .buttons
            .iter()
            .enumerate()
            .map(|(i, b)| (i, dist(p, b.at) / b.r))
            .filter(|&(_, d)| d < 1.35)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = near {
            return Hold::Button(i);
        }
        // The stick: the left side of the window's lower part.
        if p[0] < self.size[0] * 0.42 && p[1] > self.size[1] * 0.25 {
            return Hold::Stick;
        }
        Hold::Nothing
    }

    /// A finger: `phase` 0 down, 1 moved, 2 up, 3 cancelled.
    pub fn finger(&mut self, id: u64, phase: u8, p: [f32; 2]) {
        match phase {
            0 => {
                let h = self.hit(p);
                self.fingers.insert(id, (h, p));
            }
            1 => {
                let mut h = self.fingers.get(&id).map_or(Hold::Nothing, |f| f.0);
                // A button's finger slides onto the next one.
                if let Hold::Button(_) = h {
                    if let Hold::Button(j) = self.hit(p) {
                        h = Hold::Button(j);
                    }
                }
                self.fingers.insert(id, (h, p));
            }
            _ => {
                self.fingers.remove(&id);
            }
        }
    }

    /// The picture is made again at the next [`Touch::picture`].
    pub fn redraw(&mut self) {
        self.drawn = None;
    }

    /// No fingers (the app went to the back).
    pub fn clear(&mut self) {
        self.fingers.clear();
    }

    /// The controls held (input's bits).
    pub fn bits(&self) -> u16 {
        let mut b = 0;
        for (h, p) in self.fingers.values() {
            match *h {
                Hold::Button(i) => b |= self.buttons[i].bit,
                Hold::Stick => {
                    let [cx, cy, r] = self.stick;
                    let (dx, dy) = ((p[0] - cx) / r, (p[1] - cy) / r);
                    // (Past a third of the way out on an axis: that way,
                    // both ways at once for a diagonal.)
                    let t = 0.35;
                    if dist([dx, dy], [0.0, 0.0]) > 0.3 {
                        let a = dy.atan2(dx);
                        let (c, s) = (a.cos(), a.sin());
                        if c < -t {
                            b |= LEFT;
                        }
                        if c > t {
                            b |= RIGHT;
                        }
                        if s < -t {
                            b |= UP;
                        }
                        if s > t {
                            b |= DOWN;
                        }
                    }
                }
                Hold::Nothing => {}
            }
        }
        b
    }

    /// The picture to lay over the window, when it changed: (width,
    /// height, RGBA, premultiplied by nothing).
    pub fn picture(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        let held = self.bits();
        if self.drawn == Some(held) || self.size[0] < 1.0 {
            return None;
        }
        self.drawn = Some(held);
        let (w, h) = ((self.size[0] * SCALE).ceil() as usize, (self.size[1] * SCALE).ceil() as usize);
        let mut px = vec![0u8; w * h * 4];
        let mut c = Canvas { px: &mut px, w, h };
        let s = SCALE;
        // The stick: its ring, and the knob where it points.
        let [cx, cy, r] = self.stick.map(|v| v * s);
        c.ring([cx, cy], r, r * 0.06, [255, 255, 255, 70]);
        c.disc([cx, cy], r, [255, 255, 255, 18]);
        let mut k = [0.0f32, 0.0];
        for (bit, d) in [(LEFT, [-1.0, 0.0]), (RIGHT, [1.0, 0.0]), (UP, [0.0, -1.0]), (DOWN, [0.0, 1.0])] {
            if held & bit != 0 {
                k[0] += d[0];
                k[1] += d[1];
            }
        }
        let n = dist(k, [0.0, 0.0]).max(1.0);
        let knob = [cx + k[0] / n * r * 0.55, cy + k[1] / n * r * 0.55];
        c.disc(knob, r * 0.38, [255, 255, 255, if held & (UP | DOWN | LEFT | RIGHT) != 0 { 110 } else { 55 }]);
        for b in &self.buttons {
            let on = held & b.bit != 0;
            let at = [b.at[0] * s, b.at[1] * s];
            let r = b.r * s;
            c.disc(at, r, if on { [217, 164, 65, 150] } else { [255, 255, 255, 28] });
            c.ring(at, r, (r * 0.08).max(1.0), [255, 255, 255, if on { 160 } else { 80 }]);
            let size = (r * if b.label.len() > 2 { 0.16 } else { 0.28 }).max(1.0);
            c.text(at, b.label, size, [255, 255, 255, if on { 230 } else { 150 }]);
        }
        Some((w as u32, h as u32, px))
    }
}

fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

struct Canvas<'a> {
    px: &'a mut [u8],
    w: usize,
    h: usize,
}

impl Canvas<'_> {
    /// `rgba` laid over the pixel at (x, y), `cover` of it (0 to 1).
    fn blend(&mut self, x: i64, y: i64, rgba: [u8; 4], cover: f32) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h || cover <= 0.0 {
            return;
        }
        let i = (y as usize * self.w + x as usize) * 4;
        let a = rgba[3] as f32 / 255.0 * cover.min(1.0);
        let d = &mut self.px[i..i + 4];
        let da = d[3] as f32 / 255.0;
        let oa = a + da * (1.0 - a);
        if oa <= 0.0 {
            return;
        }
        for k in 0..3 {
            d[k] = ((rgba[k] as f32 * a + d[k] as f32 * da * (1.0 - a)) / oa).round() as u8;
        }
        d[3] = (oa * 255.0).round() as u8;
    }

    /// Each pixel of the box round `at` (radius `r`), with its distance from `at`.
    fn each(&mut self, at: [f32; 2], r: f32, mut f: impl FnMut(&mut Self, i64, i64, f32)) {
        let (x0, x1) = ((at[0] - r - 1.0).floor() as i64, (at[0] + r + 1.0).ceil() as i64);
        let (y0, y1) = ((at[1] - r - 1.0).floor() as i64, (at[1] + r + 1.0).ceil() as i64);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = dist([x as f32 + 0.5, y as f32 + 0.5], at);
                f(self, x, y, d);
            }
        }
    }

    fn disc(&mut self, at: [f32; 2], r: f32, rgba: [u8; 4]) {
        self.each(at, r, |c, x, y, d| c.blend(x, y, rgba, r - d + 0.5));
    }

    fn ring(&mut self, at: [f32; 2], r: f32, width: f32, rgba: [u8; 4]) {
        self.each(at, r, |c, x, y, d| c.blend(x, y, rgba, (width * 0.5 - (d - (r - width * 0.5)).abs() + 0.5).clamp(0.0, 1.0)));
    }

    /// `s` centred on `at`, each font pixel `size` pixels.
    fn text(&mut self, at: [f32; 2], s: &str, size: f32, rgba: [u8; 4]) {
        let n = s.len() as f32;
        let x0 = at[0] - (n * 6.0 - 1.0) * size / 2.0;
        let y0 = at[1] - 7.0 * size / 2.0;
        for (i, ch) in s.chars().enumerate() {
            let Some(rows) = glyph(ch) else { continue };
            for (ry, row) in rows.iter().enumerate() {
                for rx in 0..5 {
                    if row >> (4 - rx) & 1 == 0 {
                        continue;
                    }
                    let (fx, fy) = (x0 + (i as f32 * 6.0 + rx as f32) * size, y0 + ry as f32 * size);
                    for y in fy.floor() as i64..(fy + size).ceil() as i64 {
                        for x in fx.floor() as i64..(fx + size).ceil() as i64 {
                            // (Coverage of the pixel by the font pixel's square.)
                            let cx = ((x + 1) as f32).min(fx + size) - (x as f32).max(fx);
                            let cy = ((y + 1) as f32).min(fy + size) - (y as f32).max(fy);
                            self.blend(x, y, rgba, cx.max(0.0) * cy.max(0.0));
                        }
                    }
                }
            }
        }
    }
}

/// The labels' letters, 5 x 7.
fn glyph(c: char) -> Option<[u8; 7]> {
    Some(match c {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stick_and_buttons() {
        let mut t = Touch::default();
        t.resize(2400, 1080);
        let [cx, cy, r] = t.stick;
        t.finger(1, 0, [cx + r * 0.9, cy]);
        assert_eq!(t.bits(), RIGHT);
        t.finger(1, 1, [cx - r * 0.7, cy - r * 0.7]);
        assert_eq!(t.bits(), LEFT | UP);
        let hp = t.buttons[0].at;
        t.finger(2, 0, hp);
        assert_eq!(t.bits(), LEFT | UP | HP);
        // sliding onto BL
        t.finger(2, 1, t.buttons[1].at);
        assert_eq!(t.bits(), LEFT | UP | BLOCK);
        t.finger(1, 2, [0.0, 0.0]);
        t.finger(2, 3, [0.0, 0.0]);
        assert_eq!(t.bits(), 0);
        assert!(t.picture().is_some());
        assert!(t.picture().is_none());
    }
}
