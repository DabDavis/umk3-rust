//! The ROM images from the player's own MAME ROM set (umk3.zip, or the
//! umk3 + mk3 zips of a split set): the same images the decomp's
//! tools/prep_rom.py, prep_gfx.py and prep_snd.py build, made here so the
//! browser page (and `umk3 --zip F`) can start from the zip alone.
//!
//! Chips are found by their CRC-32 and size (the central directory's,
//! checked again on the inflated bytes), not by file name: ROM sets name
//! them differently. No ROM data is in this file, only the chips' CRCs.

/// What a chip is: where its bytes go.
#[derive(Clone, Copy)]
enum Part {
    /// Program, even (0) or odd (1) bytes (MAME ROM_LOAD16_BYTE).
    Prog(usize),
    /// Graphics, region offset (four chips a bank, byte-interleaved: ROM_LOAD32_BYTE).
    Gfx(usize),
    /// Sound, 1 MiB slot n of the 4 MiB image.
    Snd(usize),
}

const PROG_CHIP: usize = 0x8_0000;
const CHIP: usize = 0x10_0000;
const GFX_SIZE: usize = 0x200_0000;

/// (CRC-32, part, file name in MAME's umk3 set).
const CHIPS: [(u32, Part, &str); 26] = [
    (0x712b4db6, Part::Prog(0), "u54"),
    (0x6d301faf, Part::Prog(1), "u63"),
    (0x79b94667, Part::Gfx(0x0000000), "u133"),
    (0x13e95228, Part::Gfx(0x0000001), "u132"),
    (0x41001e30, Part::Gfx(0x0000002), "u131"),
    (0x49379dd7, Part::Gfx(0x0000003), "u130"),
    (0xa8b41803, Part::Gfx(0x0400000), "u129"),
    (0xb410d72f, Part::Gfx(0x0400001), "u128"),
    (0xbd985be7, Part::Gfx(0x0400002), "u127"),
    (0xe7c32cf4, Part::Gfx(0x0400003), "u126"),
    (0x9a52227e, Part::Gfx(0x0800000), "u125"),
    (0x5c750ebc, Part::Gfx(0x0800001), "u124"),
    (0xf0ab88a8, Part::Gfx(0x0800002), "u123"),
    (0x9b87cdac, Part::Gfx(0x0800003), "u122"),
    (0xcc4b95db, Part::Gfx(0x0c00000), "u121"),
    (0x1c8144cd, Part::Gfx(0x0c00001), "u120"),
    (0x5f10c543, Part::Gfx(0x0c00002), "u119"),
    (0xde0c4488, Part::Gfx(0x0c00003), "u118"),
    (0x99d74a1e, Part::Gfx(0x1400000), "u113"),
    (0xb5a46488, Part::Gfx(0x1400001), "u112"),
    (0xa87523c8, Part::Gfx(0x1400002), "u111"),
    (0x0038f205, Part::Gfx(0x1400003), "u110"),
    (0x3838cfe5, Part::Snd(0), "u2"),
    (0x856fe411, Part::Snd(1), "u3"),
    (0x428a406f, Part::Snd(2), "u4"),
    (0x3b98a09f, Part::Snd(3), "u5"),
];

pub struct Roms {
    pub prog: Vec<u8>,
    pub gfx: Vec<u8>,
    /// The sound ROM (None: a set without the sound chips; the game runs silent).
    pub snd: Option<Vec<u8>>,
}

fn crc32(d: &[u8]) -> u32 {
    let mut t = [0u32; 256];
    for (i, e) in t.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb88320 ^ (c >> 1) } else { c >> 1 };
        }
        *e = c;
    }
    !d.iter().fold(!0u32, |c, &b| t[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8))
}

fn u16_at(d: &[u8], i: usize) -> Option<usize> {
    d.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
}
fn u32_at(d: &[u8], i: usize) -> Option<usize> {
    d.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
}

/// The zip's entries: (crc, size, method, compressed data).
fn entries(z: &[u8]) -> Result<Vec<(u32, usize, usize, &[u8])>, String> {
    let bad = || "not a zip file".to_string();
    let eocd = (0..z.len().saturating_sub(21)).rev().take(0x10000 + 22).find(|&i| z[i..].starts_with(b"PK\x05\x06")).ok_or_else(bad)?;
    let n = u16_at(z, eocd + 10).ok_or_else(bad)?;
    let mut p = u32_at(z, eocd + 16).ok_or_else(bad)?;
    let mut out = Vec::new();
    for _ in 0..n {
        if !z.get(p..).is_some_and(|s| s.starts_with(b"PK\x01\x02")) {
            return Err(bad());
        }
        let method = u16_at(z, p + 10).ok_or_else(bad)?;
        let crc = u32_at(z, p + 16).ok_or_else(bad)? as u32;
        let csize = u32_at(z, p + 20).ok_or_else(bad)?;
        let size = u32_at(z, p + 24).ok_or_else(bad)?;
        let (nl, xl, cl) = (u16_at(z, p + 28).ok_or_else(bad)?, u16_at(z, p + 30).ok_or_else(bad)?, u16_at(z, p + 32).ok_or_else(bad)?);
        let local = u32_at(z, p + 42).ok_or_else(bad)?;
        let data = (|| {
            let start = local + 30 + u16_at(z, local + 26)? + u16_at(z, local + 28)?;
            z.get(start..start + csize)
        })()
        .ok_or_else(bad)?;
        out.push((crc, size, method, data));
        p += 46 + nl + xl + cl;
    }
    Ok(out)
}

/// The images from one or more zips (a split set: umk3.zip and mk3.zip).
pub fn from_zips(zips: &[&[u8]]) -> Result<Roms, String> {
    let mut found: [Option<Vec<u8>>; 26] = std::array::from_fn(|_| None);
    for z in zips {
        for (crc, size, method, data) in entries(z)? {
            let Some(k) = CHIPS.iter().position(|c| c.0 == crc) else { continue };
            let want = if matches!(CHIPS[k].1, Part::Prog(_)) { PROG_CHIP } else { CHIP };
            if found[k].is_some() || size != want {
                continue;
            }
            let bytes = match method {
                0 => data.to_vec(),
                8 => miniz_oxide::inflate::decompress_to_vec(data).map_err(|e| format!("{}: {e:?}", CHIPS[k].2))?,
                m => return Err(format!("{}: zip compression method {m} (only stored and deflate)", CHIPS[k].2)),
            };
            if bytes.len() != want || crc32(&bytes) != crc {
                return Err(format!("{}: damaged in the zip (CRC does not match)", CHIPS[k].2));
            }
            found[k] = Some(bytes);
        }
    }
    let missing: Vec<&str> = CHIPS.iter().zip(&found).filter(|(c, f)| f.is_none() && !matches!(c.1, Part::Snd(_))).map(|(c, _)| c.2).collect();
    if !missing.is_empty() {
        return Err(format!(
            "not the UMK3 rev 1.2 ROM set (MAME umk3): chips {} are not in it{}",
            missing.join(", "),
            if missing.len() > 20 { "" } else { " (a split set needs mk3.zip too)" }
        ));
    }
    let mut prog = vec![0u8; 2 * PROG_CHIP];
    let mut gfx = vec![0u8; GFX_SIZE];
    let snd_all = CHIPS.iter().zip(&found).all(|(c, f)| f.is_some() || !matches!(c.1, Part::Snd(_)));
    let mut snd = if snd_all { Some(vec![0u8; 4 * CHIP]) } else { None };
    for (c, f) in CHIPS.iter().zip(found) {
        let Some(d) = f else { continue };
        match c.1 {
            Part::Prog(o) => prog.iter_mut().skip(o).step_by(2).zip(&d).for_each(|(a, b)| *a = *b),
            Part::Gfx(o) => gfx[o..o + 4 * CHIP].iter_mut().step_by(4).zip(&d).for_each(|(a, b)| *a = *b),
            Part::Snd(n) => {
                if let Some(s) = snd.as_mut() {
                    s[n * CHIP..(n + 1) * CHIP].copy_from_slice(&d)
                }
            }
        }
    }
    Ok(Roms { prog, gfx, snd })
}
