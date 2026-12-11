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

/// An environment variable, looked up once (some are asked for with every
/// blit): an `Option<&OsString>`.
macro_rules! env_flag {
    ($n:literal) => {{
        static V: std::sync::OnceLock<Option<std::ffi::OsString>> = std::sync::OnceLock::new();
        V.get_or_init(|| std::env::var_os($n)).as_ref()
    }};
}
pub(crate) use env_flag;

pub mod draw;
pub mod edges;
pub mod frame;
pub mod list;
pub mod machine;
pub mod dcs;
pub mod dcs_prog;
pub mod level;
pub mod still;
pub mod texlib;

/// A hash map with a fast, simple hasher (FxHash's mix) for the hot
/// per-frame tables: the default SipHash cost the wide pass about a sixth
/// of its time. Nothing reads these maps in an order that matters.
pub type FastMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<FxHasher>>;

/// FxHash: each word rotated in and multiplied.
#[derive(Default, Clone, Copy)]
pub struct FxHasher(u64);

impl FxHasher {
    #[inline]
    fn add(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x51_7cc1_b727_220a_95);
    }
}

impl std::hash::Hasher for FxHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut c = bytes.chunks_exact(8);
        for w in &mut c {
            self.add(u64::from_le_bytes(w.try_into().unwrap()));
        }
        let r = c.remainder();
        if !r.is_empty() {
            let mut b = [0u8; 8];
            b[..r.len()].copy_from_slice(r);
            self.add(u64::from_le_bytes(b));
        }
    }
    #[inline]
    fn write_u8(&mut self, v: u8) {
        self.add(v as u64);
    }
    #[inline]
    fn write_u16(&mut self, v: u16) {
        self.add(v as u64);
    }
    #[inline]
    fn write_u32(&mut self, v: u32) {
        self.add(v as u64);
    }
    #[inline]
    fn write_u64(&mut self, v: u64) {
        self.add(v);
    }
    #[inline]
    fn write_usize(&mut self, v: usize) {
        self.add(v as u64);
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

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
