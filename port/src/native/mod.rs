//! The game without the board: pieces that do natively what the original
//! leaves to interrupts and hardware.
//!
//! - [`frame`]: one frame's drawing (the display and DMA interrupts' work),
//!   giving the list of blits;
//! - [`draw`]: the blits rasterized into a framebuffer (the T/W-unit DMA
//!   blitter's drawing, from MAME);
//! - [`dcs`]: the DCS sound board, its program translated ([`dcs_prog`]);
//! - [`machine`]: the board's memory map, the display interrupt and the
//!   trampoline that runs the rewrites frame by frame.

pub mod draw;
pub mod frame;
pub mod machine;
pub mod dcs;
pub mod dcs_prog;
