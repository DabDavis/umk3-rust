//! The game without the board: pieces that do natively what the original
//! leaves to interrupts and hardware.
//!
//! - [`frame`]: one frame's drawing (the display and DMA interrupts' work),
//!   giving the list of blits;
//! - [`draw`]: the blits rasterized into a framebuffer (the T/W-unit DMA
//!   blitter's drawing, from MAME).

pub mod draw;
pub mod frame;
