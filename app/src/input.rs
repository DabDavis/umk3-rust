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
/// A pad's right stick, as the stick's bits this far up in a pad's stick
/// value (not a control: practice gives it to the other side).
pub const RIGHT_STICK: u32 = 12;
/// The left stick's bits of a pad's stick value.
pub const STICK: u16 = UP | DOWN | LEFT | RIGHT;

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

/// What [`Controls`] gives a key or a button to, in the order of the
/// port's `mainmenu::ACTIONS`; a pad's buttons from HP on.
const ACTIONS: [u16; 12] = [UP, DOWN, LEFT, RIGHT, HP, BLOCK, HK, LP, RUN, LK, START, COIN];
const PAD_FROM: usize = 4;
const KEYS: usize = ACTIONS.len();
const BUTTONS: usize = KEYS - PAD_FROM;

/// A pad's buttons by the browser's standard layout (bit n: button n; 12
/// to 15, the d-pad, are the stick's; from 16 on, what else a pad has).
pub const PAD_NAMES: [&str; 12] = ["A", "B", "X", "Y", "LB", "RB", "LT", "RT", "BACK", "START", "L STICK", "R STICK"];
pub const DPAD: u32 = 0xF000;

/// The players' keys and pad buttons. Slots: for each player the keys of
/// the 12 actions, then the pad's of the last 8 (`mainmenu::SLOTS`).
#[derive(Clone, PartialEq, Debug)]
pub struct Controls {
    keys: [[String; KEYS]; 2],
    /// Buttons, as bits.
    pads: [[u32; BUTTONS]; 2],
}

impl Default for Controls {
    fn default() -> Self {
        let keys = [&P1, &P2].map(|map| ACTIONS.map(|a| map.iter().find(|k| k.1 == a).map_or(String::new(), |k| k.0.to_string())));
        // Xbox layout: X high punch, A low punch, Y high kick, B low
        // kick; LB/LT run, RB/RT block.
        let pad = ACTIONS[PAD_FROM..].iter().map(|&a| match a {
            HP => 1 << 2,
            BLOCK => 1 << 5 | 1 << 7,
            HK => 1 << 3,
            LP => 1 << 0,
            RUN => 1 << 4 | 1 << 6,
            LK => 1 << 1,
            START => 1 << 9,
            _ => 1 << 8,
        });
        let pad: Vec<u32> = pad.collect();
        Controls { keys, pads: [pad.clone().try_into().unwrap(), pad.try_into().unwrap()] }
    }
}

impl Controls {
    /// Player `p`'s control bits by the keys held.
    pub fn key_bits(&self, p: usize, held: impl Fn(&str) -> bool) -> u16 {
        self.keys[p].iter().zip(ACTIONS).filter(|(k, _)| held(k)).fold(0, |b, (_, a)| b | a)
    }

    /// Player `p`'s by the pad's buttons (not its stick).
    pub fn pad_bits(&self, p: usize, buttons: u32) -> u16 {
        self.pads[p].iter().zip(&ACTIONS[PAD_FROM..]).filter(|(m, _)| buttons & **m != 0).fold(0, |b, (_, a)| b | a)
    }

    /// Whether a slot is a pad's.
    pub fn is_pad(slot: usize) -> bool {
        slot % (KEYS + BUTTONS) >= KEYS
    }

    /// Gives the key (by its code) to the slot. A key that did something
    /// else swaps with the slot's old one: nothing is left without. False:
    /// it cannot be had.
    pub fn set_key(&mut self, slot: usize, code: &str) -> bool {
        // (Escape, Tab, the F keys are the program's; Ctrl, Alt and the
        // system's keys the browser's.)
        let f_key = code.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok());
        let system = ["Control", "Alt", "Meta", "Super", "ContextMenu", "CapsLock"].iter().any(|s| code.starts_with(s));
        if f_key || system || matches!(code, "" | "Escape" | "Tab" | "Unidentified") || !code.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return false;
        }
        let (p, a) = (slot / (KEYS + BUTTONS), slot % (KEYS + BUTTONS));
        if p > 1 || a >= KEYS {
            return false;
        }
        let old = std::mem::replace(&mut self.keys[p][a], code.to_string());
        for (q, b) in (0..2).flat_map(|q| (0..KEYS).map(move |b| (q, b))) {
            if (q, b) != (p, a) && self.keys[q][b] == code {
                self.keys[q][b] = old.clone();
            }
        }
        true
    }

    /// Gives the pad button to the slot; what it did before gets the
    /// slot's old buttons if it has no other.
    pub fn set_button(&mut self, slot: usize, button: u32) -> bool {
        let (p, a) = (slot / (KEYS + BUTTONS), slot % (KEYS + BUTTONS));
        if p > 1 || a < KEYS || button > 31 || 1 << button & DPAD != 0 {
            return false;
        }
        let bit = 1 << button;
        let old = std::mem::replace(&mut self.pads[p][a - KEYS], bit);
        for (_, m) in self.pads[p].iter_mut().enumerate().filter(|(n, m)| *n != a - KEYS && **m & bit != 0) {
            *m &= !bit;
            if *m == 0 {
                *m = old & !bit;
            }
        }
        true
    }

    /// The slots' names for the menu.
    pub fn names(&self) -> Vec<String> {
        (0..2).flat_map(|p| self.keys[p].iter().map(|k| key_name(k)).chain(self.pads[p].iter().map(|&m| pad_name(m)))).collect()
    }

    /// As text, to keep: a line for each player's keys, and buttons.
    pub fn text(&self) -> String {
        let mut t = String::new();
        for p in 0..2 {
            t += &format!("keys{} {}\n", p + 1, self.keys[p].join(" "));
            t += &format!("pad{} {}\n", p + 1, self.pads[p].map(|m| format!("{m:x}")).join(" "));
        }
        t
    }

    /// From [`Controls::text`]; what is not right is left as it is at first.
    pub fn from_text(t: &str) -> Self {
        let mut c = Controls::default();
        for l in t.lines() {
            let mut w = l.split_whitespace();
            let name = w.next().unwrap_or("");
            let w: Vec<&str> = w.collect();
            for p in 0..2 {
                if name == ["keys1", "keys2"][p] && w.len() == KEYS && w.iter().all(|k| k.bytes().all(|b| b.is_ascii_alphanumeric())) {
                    c.keys[p] = std::array::from_fn(|n| w[n].to_string());
                } else if name == ["pad1", "pad2"][p] && w.len() == BUTTONS {
                    let m: Vec<u32> = w.iter().filter_map(|m| u32::from_str_radix(m, 16).ok()).collect();
                    if let Ok(m) = m.try_into() {
                        c.pads[p] = m;
                    }
                }
            }
        }
        c
    }
}

/// A key's name on the game's screen: KeyQ is Q, ShiftLeft SHIFT LEFT.
fn key_name(code: &str) -> String {
    let code = code.strip_prefix("Key").or(code.strip_prefix("Digit")).unwrap_or(code);
    let mut s = String::new();
    for c in code.chars() {
        if (c.is_ascii_uppercase() || c.is_ascii_digit()) && s.ends_with(|l: char| l.is_ascii_lowercase()) {
            s.push(' ');
        }
        s.push(c);
    }
    s.to_uppercase()
}

fn pad_name(m: u32) -> String {
    let names: Vec<String> = (0..32).filter(|n| m & 1 << n != 0).map(|n| PAD_NAMES.get(n).map_or(format!("BUTTON {n}"), |s| s.to_string())).collect();
    names.join(" OR ")
}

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
    fn controls() {
        let mut c = Controls::default();
        for (p, map) in [&P1, &P2].into_iter().enumerate() {
            for (k, b) in map {
                assert_eq!(c.key_bits(p, |h| h == *k), *b);
            }
        }
        assert_eq!(c.pad_bits(0, 1 << 2 | 1 << 5), HP | BLOCK);
        // A key in use swaps, the other player's too.
        assert!(c.set_key(4, "KeyI"));
        assert_eq!((c.key_bits(0, |h| h == "KeyI"), c.key_bits(1, |h| h == "KeyI")), (HP, 0));
        assert_eq!(c.key_bits(1, |h| h == "KeyQ"), UP);
        assert!(!c.set_key(4, "F7") && !c.set_key(4, "Escape") && c.set_key(4, "Numpad0"));
        // Block on X: high punch gets RB and RT.
        assert!(c.set_button(13, 2));
        assert_eq!((c.pad_bits(0, 1 << 2), c.pad_bits(0, 1 << 5), c.pad_bits(0, 1 << 7)), (BLOCK, HP, HP));
        assert_eq!(c.pad_bits(1, 1 << 2), HP);
        assert!(!c.set_button(13, 12) && !c.set_button(0, 3) && !c.set_button(99, 3));
        assert_eq!(Controls::from_text(&c.text()), c);
        assert_eq!(Controls::from_text("keys1 a b\npad1 x\n<>"), Controls::default());
        assert_eq!(c.names().len(), 40);
        assert_eq!((key_name("ArrowUp"), key_name("Digit5"), key_name("Numpad0"), pad_name(0xC0)), ("ARROW UP".into(), "5".into(), "NUMPAD 0".into(), "LT OR RT".into()));
    }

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
/// X/□ LP, B/○ HK, A/✕ LK), left shoulder and trigger run, right block,
/// Start is start and Select/Back drops a coin.
pub struct Pads {
    gilrs: Option<gilrs::Gilrs>,
    /// Gamepad of each player.
    slot: [Option<gilrs::GamepadId>; 2],
}

impl Pads {
    pub fn new() -> Pads {
        // (UMK3_NOPADS=1: none, for checks.)
        let gilrs = match gilrs::Gilrs::new() {
            // (Android's come from the activity: android.rs.)
            _ if cfg!(target_os = "android") => None,
            _ if std::env::var_os("UMK3_NOPADS").is_some() => None,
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
    #[cfg_attr(target_os = "android", allow(unreachable_code, unused_variables, unused_mut))]
    pub fn any(&self) -> bool {
        #[cfg(target_os = "android")]
        return crate::android::pads_any();
        self.slot.iter().any(|s| s.is_some())
    }

    /// Takes the pending events; true when anything changed.
    #[cfg_attr(target_os = "android", allow(unreachable_code, unused_variables, unused_mut))]
    pub fn poll(&mut self) -> bool {
        #[cfg(target_os = "android")]
        return crate::android::pads_changed();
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

    /// The stick of player `n`'s pad (0 or 1) as control bits (the right
    /// stick's [`RIGHT_STICK`] above), and its buttons ([`PAD_NAMES`]).
    #[cfg_attr(target_os = "android", allow(unreachable_code, unused_variables, unused_mut))]
    pub fn raw(&self, n: usize) -> (u16, u32) {
        #[cfg(target_os = "android")]
        return crate::android::pad_raw(n);
        use gilrs::{Axis, Button};
        let (Some(g), Some(id)) = (&self.gilrs, self.slot[n]) else { return (0, 0) };
        let Some(pad) = g.connected_gamepad(id) else { return (0, 0) };
        let held = |b: &Button| pad.is_pressed(*b);
        let mut b = 0;
        for (btn, bit) in [(Button::DPadUp, UP), (Button::DPadDown, DOWN), (Button::DPadLeft, LEFT), (Button::DPadRight, RIGHT)] {
            if held(&btn) {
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
        // The right stick, above the left's bits (practice's other side).
        let (x, y) = (pad.value(Axis::RightStickX), pad.value(Axis::RightStickY));
        for (on, bit) in [(x < -0.5, LEFT), (x > 0.5, RIGHT), (y > 0.5, UP), (y < -0.5, DOWN)] {
            if on {
                b |= bit << RIGHT_STICK;
            }
        }
        let order = [
            (Button::South, 0),
            (Button::East, 1),
            (Button::West, 2),
            (Button::North, 3),
            (Button::LeftTrigger, 4),
            (Button::RightTrigger, 5),
            (Button::LeftTrigger2, 6),
            (Button::RightTrigger2, 7),
            (Button::Select, 8),
            (Button::Start, 9),
            (Button::LeftThumb, 10),
            (Button::RightThumb, 11),
            (Button::Mode, 16),
            (Button::C, 17),
            (Button::Z, 18),
        ];
        (b, order.iter().filter(|(btn, _)| held(btn)).fold(0, |m, (_, n)| m | 1 << n))
    }
}
