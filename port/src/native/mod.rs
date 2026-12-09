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
pub mod list;
pub mod machine;
pub mod dcs;
pub mod dcs_prog;
pub mod still;

thread_local! {
    static STREAM_EXTRA: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static STREAMS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static BITMAPS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many times the game has started drawing its compressed full-screen
/// picture (bitmap_show, the title screen; on this thread).
pub fn bitmaps() -> u64 {
    BITMAPS.with(|c| c.get())
}

pub(crate) fn note_bitmap() {
    BITMAPS.with(|c| c.set(c.get() + 1));
}

/// How many times the game itself has run bg_stream (on this thread).
pub fn streams() -> u64 {
    STREAMS.with(|c| c.get())
}

pub(crate) fn note_stream() {
    if stream_extra() == 0 {
        STREAMS.with(|c| c.set(c.get() + 1));
    }
}

/// Pixels background layers stream beyond their usual window (each
/// side): 0 for the game itself; the wide-screen pass
/// (machine::Board's) sets it while it streams on a throwaway copy.
pub fn stream_extra() -> u32 {
    STREAM_EXTRA.with(|c| c.get())
}

pub(crate) fn set_stream_extra(n: u32) {
    STREAM_EXTRA.with(|c| c.set(n));
}
