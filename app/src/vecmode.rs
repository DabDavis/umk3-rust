//! Vector mode: sprites drawn from traced outlines over smooth insides
//! ([`umk3_vector::hd_texels`]), made from the player's own ROM as they
//! are first seen. Nothing is shipped.
//!
//! A sprite's HD texels hold colour indexes, so one result serves every
//! palette and fade: results are kept by the sprite's [`Canon`] hash, in
//! memory and (if given a folder) on disk as `<hash>.vec` (deflated). They are made
//! by a [`Maker`]: natively a worker thread, in the browser a Web Worker
//! (the web crate's); the plain sprite shows until its result is in.
//!
//! [`Canon`]: crate::sprite::Canon

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
pub use umk3_vector::HdTexels;

/// Sprites larger than this (either side, HD texels) stay plain.
const MAX_SIDE: u32 = 4096;

/// A sprite to make HD.
pub struct Job {
    pub hash: u64,
    pub w: u32,
    pub h: u32,
    /// Colour indexes (low byte) or 0xffff, unflipped.
    pub idx: Vec<u16>,
    pub pal: Vec<[u8; 3]>,
}

pub enum Lookup {
    Ready(Rc<HdTexels>),
    /// Being made: ask again once [`VecMode::poll`] names it.
    Pending,
    /// Stays plain.
    No,
}

/// Whether a sprite is made HD at all (else it stays plain).
pub fn worth(j: &Job) -> bool {
    let opaque = j.idx.iter().filter(|&&v| v != 0xffff).count();
    j.w * umk3_vector::K <= MAX_SIDE && j.h * umk3_vector::K <= MAX_SIDE && opaque >= 4
}

/// Makes a job's result here and now.
pub fn make(j: &Job) -> Option<HdTexels> {
    worth(j).then(|| umk3_vector::hd_texels(j.w, j.h, &j.idx, &j.pal))
}

/// Where jobs are made: sent off, their results taken back later.
pub trait Maker {
    fn send(&mut self, j: Job);
    /// Results finished since the last call.
    fn take(&mut self) -> Vec<(u64, Option<HdTexels>)>;
}

/// One job made per [`Maker::take`], on the calling thread.
#[derive(Default)]
pub struct Inline(std::collections::VecDeque<Job>);

impl Maker for Inline {
    fn send(&mut self, j: Job) {
        self.0.push_back(j);
    }
    fn take(&mut self) -> Vec<(u64, Option<HdTexels>)> {
        self.0.pop_front().map(|j| (j.hash, make(&j))).into_iter().collect()
    }
}

/// A worker thread.
#[cfg(not(target_arch = "wasm32"))]
pub struct Thread {
    tx: std::sync::mpsc::Sender<Job>,
    rx: std::sync::mpsc::Receiver<(u64, Option<HdTexels>)>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Thread {
    pub fn new() -> Self {
        let (tx, jr) = std::sync::mpsc::channel::<Job>();
        let (rt, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("vector".into())
            .spawn(move || {
                while let Ok(j) = jr.recv() {
                    if rt.send((j.hash, make(&j))).is_err() {
                        break;
                    }
                }
            })
            .expect("vector thread");
        Thread { tx, rx }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Maker for Thread {
    fn send(&mut self, j: Job) {
        self.tx.send(j).ok();
    }
    fn take(&mut self) -> Vec<(u64, Option<HdTexels>)> {
        self.rx.try_iter().collect()
    }
}

pub struct VecMode {
    done: HashMap<u64, Option<Rc<HdTexels>>>,
    pending: HashSet<u64>,
    dir: Option<PathBuf>,
    /// Make results at once (headless runs).
    pub sync: bool,
    /// Made when first needed: a thread natively, [`Inline`] in wasm.
    maker: Option<Box<dyn Maker>>,
}

impl VecMode {
    /// `dir`: where results are kept between runs.
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self::with_maker(dir, None)
    }

    /// With jobs made by `maker` (None: the default).
    pub fn with_maker(dir: Option<PathBuf>, maker: Option<Box<dyn Maker>>) -> Self {
        if let Some(d) = &dir {
            std::fs::create_dir_all(d).ok();
        }
        VecMode {
            done: HashMap::new(),
            pending: HashSet::new(),
            dir,
            sync: false,
            maker,
        }
    }

    fn path(&self, hash: u64) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join(format!("{hash:016x}.vec")))
    }

    fn load(&self, hash: u64) -> Option<HdTexels> {
        let z = std::fs::read(self.path(hash)?).ok()?;
        if z.len() < 8 || &z[..8] != b"UMK3VEC2" {
            return None;
        }
        let b = miniz_oxide::inflate::decompress_to_vec(&z[8..]).ok()?;
        let b = [&z[..8], &b[..]].concat();
        let w = u32::from_le_bytes(b[8..12].try_into().ok()?);
        let h = u32::from_le_bytes(b[12..16].try_into().ok()?);
        if b.len() != 16 + (w * h * 4) as usize {
            return None;
        }
        let px = b[16..].chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
        Some(HdTexels { w, h, px })
    }

    fn store(&self, hash: u64, t: &HdTexels) {
        let Some(p) = self.path(hash) else { return };
        // "UMK3VEC2", then deflated: width, height, texels (little-endian).
        let mut raw = Vec::with_capacity(8 + t.px.len() * 4);
        raw.extend_from_slice(&t.w.to_le_bytes());
        raw.extend_from_slice(&t.h.to_le_bytes());
        for v in &t.px {
            raw.extend_from_slice(&v.to_le_bytes());
        }
        let mut b = b"UMK3VEC2".to_vec();
        b.extend_from_slice(&miniz_oxide::deflate::compress_to_vec(&raw, 6));
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, b).is_ok() {
            std::fs::rename(tmp, p).ok();
        }
    }

    fn finish(&mut self, hash: u64, t: Option<HdTexels>) {
        if let Some(t) = &t {
            self.store(hash, t);
        }
        self.pending.remove(&hash);
        self.done.insert(hash, t.map(Rc::new));
    }

    /// The result for `hash`; `job` makes the request when there is none yet.
    pub fn lookup(&mut self, hash: u64, job: impl FnOnce() -> Job) -> Lookup {
        if let Some(v) = self.done.get(&hash) {
            return v.clone().map_or(Lookup::No, Lookup::Ready);
        }
        if self.pending.contains(&hash) {
            return Lookup::Pending;
        }
        if let Some(t) = self.load(hash) {
            let t = Rc::new(t);
            self.done.insert(hash, Some(t.clone()));
            return Lookup::Ready(t);
        }
        let j = job();
        if !worth(&j) {
            self.finish(hash, None);
            return Lookup::No;
        }
        if self.sync {
            let t = make(&j);
            self.finish(hash, t);
            return self.done[&hash].clone().map_or(Lookup::No, Lookup::Ready);
        }
        self.pending.insert(hash);
        self.send(j);
        Lookup::Pending
    }

    fn send(&mut self, j: Job) {
        self.maker
            .get_or_insert_with(|| {
                #[cfg(not(target_arch = "wasm32"))]
                return Box::new(Thread::new());
                #[cfg(target_arch = "wasm32")]
                return Box::new(Inline::default());
            })
            .send(j);
    }

    /// Results made since the last call: their hashes.
    pub fn poll(&mut self) -> Vec<u64> {
        let got = self.maker.as_mut().map(|m| m.take()).unwrap_or_default();
        got.into_iter()
            .map(|(h, t)| {
                self.finish(h, t);
                h
            })
            .collect()
    }
}
