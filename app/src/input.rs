//! The cabinet controls as the Wolf-unit input ports see them (MAME's mk3
//! layout; active low). IN0: P1 stick + HP/BL/HK (bits 0-6), P2 the same in
//! bits 8-14. IN1: P1 LP/LK/RN (bits 0-2), P2 (bits 4-6). IN2: coins,
//! starts, test, service.

use winit::keyboard::KeyCode;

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

pub const P1: [(KeyCode, u16); 12] = [
    (KeyCode::ArrowUp, UP),
    (KeyCode::ArrowDown, DOWN),
    (KeyCode::ArrowLeft, LEFT),
    (KeyCode::ArrowRight, RIGHT),
    (KeyCode::KeyQ, HP),
    (KeyCode::KeyW, BLOCK),
    (KeyCode::KeyE, HK),
    (KeyCode::KeyA, LP),
    (KeyCode::KeyS, RUN),
    (KeyCode::KeyD, LK),
    (KeyCode::Digit5, COIN),
    (KeyCode::Digit1, START),
];

pub const P2: [(KeyCode, u16); 12] = [
    (KeyCode::KeyI, UP),
    (KeyCode::KeyK, DOWN),
    (KeyCode::KeyJ, LEFT),
    (KeyCode::KeyL, RIGHT),
    (KeyCode::KeyU, HP),
    (KeyCode::KeyO, BLOCK),
    (KeyCode::KeyP, HK),
    (KeyCode::Digit7, LP),
    (KeyCode::Digit8, RUN),
    (KeyCode::Digit9, LK),
    (KeyCode::Digit6, COIN),
    (KeyCode::Digit2, START),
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
