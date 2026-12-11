//! UMK3 game code rewritten in Rust.
//!
//! Each rewritten ROM function is a [`Func`]: its entry address in the
//! program ROM and a Rust body that does what the TMS34010 code does from
//! that entry up to (not including) its final RETS. The body works on a
//! [`Ctx`]: the CPU's registers and status, and memory through [`Mem`].
//!
//! The emulator in the decomp repo (UMK3-Arcade-Decomp, `umk3 natcheck`)
//! runs every rewrite next to the original code and compares registers,
//! status flags and memory after each call; `umk3 run --native` lets the
//! rewrites replace the ROM code.
//!
//! Nothing here contains ROM data: tables are read from ROM through `Mem`.

pub mod ctx;
pub mod gsp;
pub mod funcs;
pub mod native;

pub use ctx::{Ctx, Mem};

/// The game's code, as a digest (build.rs).
pub const GAME: &str = env!("UMK3_GAME");

/// A rewritten function.
pub struct Func {
    /// Entry address (TMS34010 bit address in the program ROM).
    pub addr: u32,
    /// The decomp's name (symbols.txt / flow.funcs).
    pub name: &'static str,
    /// Everything up to the final RETS; the caller of `run` pops the
    /// return address.
    pub run: fn(&mut Ctx),
    /// Main-CPU cycles the original takes on average (from `natcheck`),
    /// charged when a rewrite replaces it.
    pub cycles: u32,
}

/// All rewritten functions.
pub fn all() -> Vec<&'static Func> {
    funcs::ALL.iter().flat_map(|m| m.iter()).collect()
}
