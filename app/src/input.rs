//! The cabinet controls as the Wolf-unit input ports see them (MAME's mk3
//! layout; active low). IN0: P1 stick + HP/BL/HK (bits 0-6), P2 the same in
//! bits 8-14. IN1: P1 LP/LK/RN (bits 0-2), P2 (bits 4-6). IN2: coins,
//! starts, test, service.


pub const UP: u16 = 1 << 0;
pub const DOWN: u16 = 1 << 1;
pub const LEFT: u16 = 1 << 2;
pub const RIGHT: u16 = 1 << 3;
pub const HP: u16 = 1 << 4;
pub const BLOCK: u16 = 1 << 5;
pub const HK: u16 = 1 << 6;
pub const LP: u16 = 1 << 7;
pub const LK: u16 = 1 << 8;
pub const RUN: u16 = 1 << 9;
pub const COIN: u16 = 1 << 10;
pub const START: u16 = 1 << 11;

/// Keys by their code (the DOM's KeyboardEvent.code, winit's KeyCode names).
pub const P1: [(&str, u16); 12] = [
    ("ArrowUp", UP),
    ("ArrowDown", DOWN),
    ("ArrowLeft", LEFT),
    ("ArrowRight", RIGHT),
    ("KeyQ", HP),
    ("KeyW", BLOCK),
    ("KeyE", HK),
    ("KeyA", LP),
    ("KeyS", RUN),
    ("KeyD", LK),
    ("Digit5", COIN),
    ("Digit1", START),
];

pub const P2: [(&str, u16); 12] = [
    ("KeyI", UP),
    ("KeyK", DOWN),
    ("KeyJ", LEFT),
    ("KeyL", RIGHT),
    ("KeyU", HP),
    ("KeyO", BLOCK),
    ("KeyP", HK),
    ("Digit7", LP),
    ("Digit8", RUN),
    ("Digit9", LK),
    ("Digit6", COIN),
    ("Digit2", START),
];

/// IN0, IN1, IN2 for the two pads and the test / service switches.
pub fn ports(p1: u16, p2: u16, test: bool, service: bool) -> [u16; 3] {
    let low = |p: u16| (p & 0x7f) as u32;
    let high = |p: u16| ((p >> 7) & 7) as u32;
    let in0 = low(p1) | low(p2) << 8;
    let in1 = high(p1) | high(p2) << 4;
    let bit = |b: bool, n: u32| (b as u32) << n;
    let in2 = bit(p1 & COIN != 0, 0) | bit(p2 & COIN != 0, 1) | bit(p1 & START != 0, 2) | bit(test, 4) | bit(p2 & START != 0, 5) | bit(service, 6);
    [!in0 as u16, !in1 as u16, !in2 as u16]
}

/// The input ports between their changes (key and pad events, any time)
/// and their reading (once a game frame): a press shorter than a frame,
/// down and up between two readings, is still read once.
pub struct Latch {
    now: [u16; 3],
    /// Low: pressed since the last reading.
    seen: [u16; 3],
}

impl Default for Latch {
    fn default() -> Self {
        Latch { now: [0xffff; 3], seen: [0xffff; 3] }
    }
}

impl Latch {
    /// The ports are now `p` (as [`ports`] makes them).
    pub fn set(&mut self, p: [u16; 3]) {
        for (n, v) in p.into_iter().enumerate() {
            self.seen[n] &= !(self.now[n] & !v);
        }
        self.now = p;
    }

    /// The ports for a game frame.
    pub fn take(&mut self) -> [u16; 3] {
        let seen = std::mem::replace(&mut self.seen, [0xffff; 3]);
        let mut p = [0, 1, 2].map(|n| self.now[n] & seen[n]);
        // A stick that went from one way to the other: where it is now.
        for pair in [UP | DOWN, LEFT | RIGHT] {
            for pair in [pair, pair << 8] {
                if p[0] & pair == 0 && self.now[0] & pair != pair {
                    p[0] |= self.now[0] & pair;
                }
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latch() {
        let at = |b| ports(b, 0, false, false);
        let mut l = Latch::default();
        l.set(at(HP));
        l.set(at(0));
        assert_eq!(l.take(), at(HP)); // a tap between two frames
        assert_eq!(l.take(), at(0));
        l.set(at(LEFT));
        l.set(at(RIGHT | LP));
        assert_eq!(l.take(), at(RIGHT | LP)); // never both ways
        assert_eq!(l.take(), at(RIGHT | LP));
        l.set(at(0));
        assert_eq!(l.take(), at(0));
    }
}

/// Game controllers (gilrs): the first one connected plays P1, the second P2.
/// D-pad or left stick moves; face buttons are the four attacks (Y/△ HP,
/// X/□ LP, B/○ HK, A/✕ LK), shoulders and triggers block (right) and run
/// (left), Start is start and Select/Back drops a coin.
pub struct Pads {
    gilrs: Option<gilrs::Gilrs>,
    /// Gamepad of each player.
    slot: [Option<gilrs::GamepadId>; 2],
}

impl Pads {
    pub fn new() -> Pads {
        let gilrs = match gilrs::Gilrs::new() {
            Ok(g) => Some(g),
            Err(e) => {
                eprintln!("gamepads: {e}");
                None
            }
        };
        let mut p = Pads { gilrs, slot: [None; 2] };
        if let Some(g) = &p.gilrs {
            let ids: Vec<_> = g.gamepads().map(|(id, _)| id).collect();
            for id in ids {
                p.assign(id);
            }
        }
        p
    }

    fn assign(&mut self, id: gilrs::GamepadId) {
        if self.slot.contains(&Some(id)) {
            return;
        }
        if let Some(s) = self.slot.iter_mut().find(|s| s.is_none()) {
            *s = Some(id);
            if let Some(g) = &self.gilrs {
                eprintln!("gamepad {} plays P{}", g.gamepad(id).name(), if self.slot[0] == Some(id) { 1 } else { 2 });
            }
        }
    }

    /// Whether a pad is connected.
    pub fn any(&self) -> bool {
        self.slot.iter().any(|s| s.is_some())
    }

    /// Takes the pending events; true when anything changed.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        let mut events = Vec::new();
        if let Some(g) = &mut self.gilrs {
            while let Some(e) = g.next_event() {
                events.push(e);
            }
        }
        for e in events {
            changed = true;
            match e.event {
                gilrs::EventType::Connected => self.assign(e.id),
                gilrs::EventType::Disconnected => {
                    for s in &mut self.slot {
                        if *s == Some(e.id) {
                            *s = None;
                        }
                    }
                }
                _ => {}
            }
        }
        changed
    }

    /// The control bits of player `n` (0 or 1).
    pub fn bits(&self, n: usize) -> u16 {
        use gilrs::{Axis, Button};
        let (Some(g), Some(id)) = (&self.gilrs, self.slot[n]) else { return 0 };
        let Some(pad) = g.connected_gamepad(id) else { return 0 };
        let mut b = 0;
        for (btn, bit) in [
            (Button::DPadUp, UP),
            (Button::DPadDown, DOWN),
            (Button::DPadLeft, LEFT),
            (Button::DPadRight, RIGHT),
            // Xbox layout: X high punch, A low punch, Y high kick, B low
            // kick; LT/RT block, LB/RB run.
            (Button::West, HP),
            (Button::South, LP),
            (Button::North, HK),
            (Button::East, LK),
            (Button::LeftTrigger2, BLOCK),
            (Button::RightTrigger2, BLOCK),
            (Button::LeftTrigger, RUN),
            (Button::RightTrigger, RUN),
            (Button::Start, START),
            (Button::Select, COIN),
        ] {
            if pad.is_pressed(btn) {
                b |= bit;
            }
        }
        let (x, y) = (pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY));
        if x < -0.5 {
            b |= LEFT;
        }
        if x > 0.5 {
            b |= RIGHT;
        }
        if y > 0.5 {
            b |= UP;
        }
        if y < -0.5 {
            b |= DOWN;
        }
        b
    }
}
