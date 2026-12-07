//! The background layer scrolls: each of the stage's nine layers moves
//! by its ratio (stage_layer_ratios) times a factor, left (negated) or
//! right, into layer_x. The camera picks the routine by the fighters'
//! speed.

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF94_9A70, layers_left_1),
    f!(0xFF94_9B00, layers_right_1),
    f!(0xFF94_9C20, layers_left_2),
    f!(0xFF94_9C90, layers_right_2),
    f!(0xFF94_9D00, layers_left_2_5),
    f!(0xFF94_9D90, layers_right_2_5),
    f!(0xFF94_9FD0, layers_left_3),
    f!(0xFF94_A060, layers_right_3),
    f!(0xFF94_A2A0, layers_left_8),
    f!(0xFF94_A330, layers_right_8),
    f!(0xFF94_A450, layers_left_4),
    f!(0xFF94_A4E0, layers_right_4),
    f!(0xFF94_A600, layers_left_6),
    f!(0xFF94_A690, layers_right_6),
    f!(0xFF94_A8D0, layers_left_7),
    f!(0xFF94_A960, layers_right_7),
    f!(0xFF94_AD50, layers_left_10),
    f!(0xFF94_ADE0, layers_right_10),
    f!(0xFF94_B020, layers_neg),
    f!(0xFF94_B0B0, layers_set),
];

const STAGE_LAYER_RATIOS: u32 = 0x0105_F4A0;
const LAYER_X: u32 = 0x0105_D9D0;
const LAYERS_NEG: u32 = 0xFF94_B020;
const LAYERS_SET: u32 = 0xFF94_B0B0;

/// The factor applied to each ratio.
#[derive(Clone, Copy)]
enum K {
    /// ×1/2
    Half,
    /// ×1
    One,
    /// ×5/4
    OneQuarter,
    /// ×3/2
    OneHalf,
    /// ×2
    Two,
    /// ×3
    Three,
    /// ×7/2
    ThreeHalf,
    /// ×4
    Four,
    /// ×5
    Five,
}

/// MOVE @stage_layer_ratios,A0,1; MMFM A0,A1-A9 (A9 from the lowest
/// address).
fn load(c: &mut Ctx) {
    c.a[0] = c.ld(STAGE_LAYER_RATIOS, 1);
    for r in (1..=9).rev() {
        let a = c.a[0];
        c.a[r] = c.rl(a);
        c.a[0] = a.wrapping_add(0x20);
    }
}

fn layers(c: &mut Ctx, k: K, left: bool) {
    load(c);
    if let K::One = k {
        return if left { layers_neg(c) } else { layers_set(c) };
    }
    c.b[0] = c.movi(if left { LAYERS_NEG } else { LAYERS_SET });
    for r in 1..=9 {
        match k {
            K::Half => c.a[r] = c.sra(c.a[r], 1),
            K::Two => c.a[r] = c.sll(c.a[r], 1),
            K::Four => c.a[r] = c.sll(c.a[r], 2),
            K::OneQuarter | K::OneHalf | K::Three | K::Five => {
                c.a[10] = c.mov(c.a[r]);
                c.a[10] = match k {
                    K::OneQuarter => c.sra(c.a[10], 2),
                    K::OneHalf => c.sra(c.a[10], 1),
                    K::Three => c.sll(c.a[10], 1),
                    _ => c.sll(c.a[10], 2),
                };
                c.a[r] = c.add(c.a[r], c.a[10]);
            }
            K::ThreeHalf => {
                c.a[10] = c.mov(c.a[r]);
                c.a[11] = c.mov(c.a[r]);
                c.a[10] = c.sll(c.a[10], 1);
                c.a[11] = c.sra(c.a[11], 1);
                c.a[r] = c.add(c.a[r], c.a[10]);
                c.a[r] = c.add(c.a[r], c.a[11]);
            }
            K::One => unreachable!(),
        }
    }
    if left {
        layers_neg(c)
    } else {
        layers_set(c)
    }
}

/// A1-A9 negated, then layers_set.
pub fn layers_neg(c: &mut Ctx) {
    for r in 1..=9 {
        c.a[r] = c.neg(c.a[r]);
    }
    layers_set(c);
}

/// layer_x = A1-A9 (MMTM: A9 at the lowest address).
pub fn layers_set(c: &mut Ctx) {
    c.a[0] = c.movi(LAYER_X);
    for r in 1..=9 {
        c.a[0] = c.a[0].wrapping_sub(0x20);
        let (a, v) = (c.a[0], c.a[r]);
        c.wl(a, v);
    }
}

pub fn layers_left_1(c: &mut Ctx) {
    layers(c, K::Half, true);
}
pub fn layers_right_1(c: &mut Ctx) {
    layers(c, K::Half, false);
}
pub fn layers_left_2(c: &mut Ctx) {
    layers(c, K::One, true);
}
pub fn layers_right_2(c: &mut Ctx) {
    layers(c, K::One, false);
}
pub fn layers_left_2_5(c: &mut Ctx) {
    layers(c, K::OneQuarter, true);
}
pub fn layers_right_2_5(c: &mut Ctx) {
    layers(c, K::OneQuarter, false);
}
pub fn layers_left_3(c: &mut Ctx) {
    layers(c, K::OneHalf, true);
}
pub fn layers_right_3(c: &mut Ctx) {
    layers(c, K::OneHalf, false);
}
pub fn layers_left_4(c: &mut Ctx) {
    layers(c, K::Two, true);
}
pub fn layers_right_4(c: &mut Ctx) {
    layers(c, K::Two, false);
}
pub fn layers_left_6(c: &mut Ctx) {
    layers(c, K::Three, true);
}
pub fn layers_right_6(c: &mut Ctx) {
    layers(c, K::Three, false);
}
pub fn layers_left_7(c: &mut Ctx) {
    layers(c, K::ThreeHalf, true);
}
pub fn layers_right_7(c: &mut Ctx) {
    layers(c, K::ThreeHalf, false);
}
pub fn layers_left_8(c: &mut Ctx) {
    layers(c, K::Four, true);
}
pub fn layers_right_8(c: &mut Ctx) {
    layers(c, K::Four, false);
}
pub fn layers_left_10(c: &mut Ctx) {
    layers(c, K::Five, true);
}
pub fn layers_right_10(c: &mut Ctx) {
    layers(c, K::Five, false);
}
