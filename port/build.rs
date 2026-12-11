//! UMK3_GAME: a digest of the game's code (this crate's sources, and the
//! online play's that go with it), the same on every system: two players
//! must have the same, browser or window.
use std::path::{Path, PathBuf};

fn files(d: &Path, to: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, to);
        } else if p.extension().is_some_and(|x| x == "rs") {
            to.push(p);
        }
    }
}

fn main() {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let (src, net) = (root.join("src"), root.join("../app/src/net.rs"));
    println!("cargo::rerun-if-changed={}", src.display());
    let mut all = vec![];
    files(&src, &mut all);
    if net.exists() {
        println!("cargo::rerun-if-changed={}", net.display());
        all.push(net);
    }
    // (By name, with / between its parts.)
    let mut all: Vec<(String, PathBuf)> = all
        .into_iter()
        .map(|p| (p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().replace('\\', "/"), p))
        .collect();
    all.sort();
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for (name, p) in &all {
        // (Windows' line ends are no difference.)
        let text: Vec<u8> = std::fs::read(p).unwrap().into_iter().filter(|b| *b != b'\r').collect();
        // (The length between, so that nothing moves from one to the next.)
        let len = text.len().to_string();
        for b in name.bytes().chain([0]).chain(len.bytes()).chain([0]).chain(text) {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    println!("cargo::rustc-env=UMK3_GAME={:012x}", h >> 16);
}
