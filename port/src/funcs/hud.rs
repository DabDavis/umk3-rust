//! HUD pieces (FF9A3250-).

use crate::ctx::Ctx;
use crate::Func;

macro_rules! f {
    ($addr:expr, $name:ident) => {
        Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 }
    };
}

pub static FUNCS: &[Func] = &[
    f!(0xFF9A_3250, hud_pos_init),
];

/// Two HUD positions from two widths: 105EBB0 = A6h - [105EBD0] + D4h,
/// 105E430 = 30h - [105E450] + 14Ah.
pub fn hud_pos_init(c: &mut Ctx) {
    for (w, a, k, dst) in [
        (0x0105_EBD0, 0xA6, 0xD4, 0x0105_EBB0),
        (0x0105_E450, 0x30, 0x14A, 0x0105_E430),
    ] {
        c.a[1] = c.ld(w, 0);
        c.a[0] = c.movi(a);
        c.a[0] = c.sub(c.a[0], c.a[1]);
        c.a[0] = c.add(c.a[0], k);
        c.st_(dst, 0, c.a[0]);
    }
}
