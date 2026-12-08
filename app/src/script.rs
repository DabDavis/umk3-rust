//! Headless inputs: the decomp's input scripts (tools/inputs/*.txt, lines
//! `FRAME IN0 IN1 IN2`, hex, taking effect once FRAME has gone by) and pokes
//! (`A=V@F,...`, hex address and word, decimal frame; `[P]+OFF` addresses the
//! word OFF past the long at P).

pub struct Script {
    lines: Vec<(u64, [u16; 3])>,
    next: usize,
}

impl Script {
    pub fn load(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let mut lines = vec![];
        for (i, l) in text.lines().enumerate() {
            let l = l.split('#').next().unwrap().trim();
            if l.is_empty() {
                continue;
            }
            let bad = || format!("{path}:{}: want FRAME IN0 IN1 IN2", i + 1);
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() != 4 {
                return Err(bad());
            }
            let frame: u64 = f[0].parse().map_err(|_| bad())?;
            let w = |s: &str| u16::from_str_radix(s, 16).map_err(|_| bad());
            lines.push((frame, [w(f[1])?, w(f[2])?, w(f[3])?]));
        }
        Ok(Script { lines, next: 0 })
    }

    /// The values that take effect once frame `done` has gone by, if any.
    pub fn at(&mut self, done: u64) -> Option<[u16; 3]> {
        let mut v = None;
        while self.next < self.lines.len() && self.lines[self.next].0 <= done {
            v = Some(self.lines[self.next].1);
            self.next += 1;
        }
        v
    }
}

pub struct Poke {
    frame: u64,
    ptr: u32,
    addr: u32,
    value: u16,
}

pub fn parse_pokes(s: &str) -> Result<Vec<Poke>, String> {
    let mut v = vec![];
    for p in s.split(',').filter(|p| !p.is_empty()) {
        let bad = || format!("--poke {p}: want A=V@F");
        let (av, f) = p.split_once('@').ok_or_else(bad)?;
        let (a, val) = av.split_once('=').ok_or_else(bad)?;
        let hex = |x: &str| u32::from_str_radix(x.trim_start_matches("0x"), 16).map_err(|_| bad());
        let (ptr, addr) = match a.strip_prefix('[').and_then(|r| r.split_once("]+")) {
            Some((ptr, off)) => (hex(ptr)? & !15, hex(off)?),
            None => (0, hex(a)?),
        };
        v.push(Poke { frame: f.parse().map_err(|_| bad())?, ptr, addr, value: hex(val)? as u16 });
    }
    v.sort_unstable_by(|a, b| b.frame.cmp(&a.frame));
    Ok(v)
}

/// Apply the pokes (parse_pokes order) whose frame has come.
pub fn apply_pokes(b: &mut umk3_port::native::machine::Board, pokes: &mut Vec<Poke>, frame: u64) {
    while pokes.last().is_some_and(|p| frame >= p.frame) {
        let p = pokes.pop().unwrap();
        let ram = |b: &umk3_port::native::machine::Board, a: u32| b.ram[((a - 0x0100_0000) >> 4) as usize] as u32;
        let a = if p.ptr == 0 { p.addr } else { (ram(b, p.ptr) | ram(b, p.ptr + 16) << 16).wrapping_add(p.addr) } & !15;
        match a {
            0x0140_0000..=0x0145_ffff => b.cmos[((a - 0x0140_0000) >> 4) as usize] = p.value,
            _ => b.ram[((a - 0x0100_0000) >> 4) as usize] = p.value,
        }
    }
}
