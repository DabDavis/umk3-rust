//! The machine state a rewritten function sees: TMS34010 registers and
//! status, memory as 16-bit words at bit addresses, and the CPU's I/O
//! registers.

/// Memory as the TMS34010 sees it, I/O registers (C0000000h-C00001FFh)
/// included. Addresses are bit addresses; `rd` and `wr` are given
/// word-aligned ones.
pub trait Mem {
    fn rd(&mut self, a: u32) -> u16;
    fn wr(&mut self, a: u32, d: u16);
}

pub const ST_N: u32 = 1 << 31;
pub const ST_C: u32 = 1 << 30;
pub const ST_Z: u32 = 1 << 29;
pub const ST_V: u32 = 1 << 28;

pub struct Ctx<'m> {
    /// A0-A14.
    pub a: [u32; 15],
    /// B0-B14.
    pub b: [u32; 15],
    pub sp: u32,
    pub st: u32,
    pub mem: &'m mut dyn Mem,
}

fn sext(v: u32, w: u32) -> u32 {
    if w == 0 || w >= 32 {
        v
    } else {
        ((v << (32 - w)) as i32 >> (32 - w)) as u32
    }
}

impl<'m> Ctx<'m> {
    // ------------------------------------------------------------- memory

    /// A field of `w` bits (1-32) at bit address `a`, zero-extended.
    pub fn rf(&mut self, a: u32, w: u32) -> u32 {
        let shift = a & 15;
        let base = a & !15;
        let n = (shift + w + 15) / 16;
        let mut v: u64 = 0;
        for i in 0..n {
            v |= (self.mem.rd(base.wrapping_add(16 * i)) as u64) << (16 * i);
        }
        let v = (v >> shift) as u32;
        if w >= 32 {
            v
        } else {
            v & ((1 << w) - 1)
        }
    }

    /// The same, sign-extended.
    pub fn rfs(&mut self, a: u32, w: u32) -> u32 {
        sext(self.rf(a, w), w)
    }

    /// Write a field of `w` bits (1-32) at bit address `a`.
    pub fn wf(&mut self, a: u32, w: u32, v: u32) {
        let shift = a & 15;
        let base = a & !15;
        if shift == 0 && w == 16 {
            self.mem.wr(base, v as u16);
            return;
        }
        let n = (shift + w + 15) / 16;
        let mask: u64 = if w >= 32 { 0xffff_ffff } else { (1 << w) - 1 };
        let mut old: u64 = 0;
        for i in 0..n {
            old |= (self.mem.rd(base.wrapping_add(16 * i)) as u64) << (16 * i);
        }
        let new = (old & !(mask << shift)) | ((v as u64 & mask) << shift);
        for i in 0..n {
            self.mem.wr(base.wrapping_add(16 * i), (new >> (16 * i)) as u16);
        }
    }

    pub fn rl(&mut self, a: u32) -> u32 {
        self.rf(a, 32)
    }
    pub fn wl(&mut self, a: u32, v: u32) {
        self.wf(a, 32, v)
    }
    /// Word, sign-extended / zero-extended.
    pub fn rws(&mut self, a: u32) -> u32 {
        self.rfs(a, 16)
    }
    pub fn rw(&mut self, a: u32) -> u32 {
        self.rf(a, 16)
    }
    pub fn ww(&mut self, a: u32, v: u32) {
        self.wf(a, 16, v)
    }

    /// Field size and sign-extend bit of field 0 or 1, from ST.
    pub fn field(&self, f: u32) -> (u32, bool) {
        let s = if f == 0 { self.st } else { self.st >> 6 };
        let w = s & 0x1f;
        (if w == 0 { 32 } else { w }, s & 0x20 != 0)
    }

    /// MOVE *addr,Rd,F: the value (extended per FE), and N Z V like the CPU.
    pub fn ld(&mut self, a: u32, f: u32) -> u32 {
        let (w, se) = self.field(f);
        let v = if se { self.rfs(a, w) } else { self.rf(a, w) };
        self.flags_move(v);
        v
    }

    /// MOVE Rs,*addr,F.
    pub fn st_(&mut self, a: u32, f: u32, v: u32) {
        let (w, _) = self.field(f);
        self.wf(a, w, v)
    }

    // -------------------------------------------------------------- stack

    pub fn push(&mut self, v: u32) {
        self.sp = self.sp.wrapping_sub(0x20);
        let sp = self.sp;
        self.wl(sp, v);
    }
    pub fn pop(&mut self) -> u32 {
        let v = self.rl(self.sp);
        self.sp = self.sp.wrapping_add(0x20);
        v
    }

    // -------------------------------------------------------------- flags

    pub fn flag(&self, bit: u32) -> bool {
        self.st & bit != 0
    }
    pub fn put(&mut self, bit: u32, on: bool) {
        if on {
            self.st |= bit
        } else {
            self.st &= !bit
        }
    }
    /// MOVE: N Z from the value, V cleared, C kept.
    pub fn flags_move(&mut self, v: u32) {
        self.put(ST_N, v & 0x8000_0000 != 0);
        self.put(ST_Z, v == 0);
        self.put(ST_V, false);
    }
    /// AND / OR / XOR / ZEXT: Z only.
    pub fn flags_z(&mut self, v: u32) {
        self.put(ST_Z, v == 0);
    }
    /// ADD a+b=r.
    pub fn flags_add(&mut self, a: u32, b: u32, r: u32) {
        self.put(ST_N, r & 0x8000_0000 != 0);
        self.put(ST_Z, r == 0);
        self.put(ST_V, (!(a ^ b) & (a ^ r)) & 0x8000_0000 != 0);
        self.put(ST_C, !a < b);
    }
    /// SUB / CMP d-t=r.
    pub fn flags_sub(&mut self, d: u32, t: u32, r: u32) {
        self.put(ST_N, r & 0x8000_0000 != 0);
        self.put(ST_Z, r == 0);
        self.put(ST_V, ((d ^ t) & (d ^ r)) & 0x8000_0000 != 0);
        self.put(ST_C, t > d);
    }

    // ------------------------------------------------------- instructions
    // Register-only instructions with their exact flags, for bodies that
    // mirror the original closely.

    pub fn add(&mut self, d: u32, s: u32) -> u32 {
        let r = d.wrapping_add(s);
        self.flags_add(s, d, r);
        r
    }
    pub fn sub(&mut self, d: u32, s: u32) -> u32 {
        let r = d.wrapping_sub(s);
        self.flags_sub(d, s, r);
        r
    }
    pub fn cmp(&mut self, d: u32, s: u32) {
        let r = d.wrapping_sub(s);
        self.flags_sub(d, s, r);
    }
    /// ADDK / INC (k 1-32).
    pub fn inc(&mut self, d: u32, k: u32) -> u32 {
        self.add(d, k)
    }
    /// SUBK / DEC.
    pub fn dec(&mut self, d: u32, k: u32) -> u32 {
        self.sub(d, k)
    }
    /// NEG.
    pub fn neg(&mut self, d: u32) -> u32 {
        self.sub(0, d)
    }
    /// MOVE Rs,Rd (and MOVE Rd,Rd as a test).
    pub fn mov(&mut self, v: u32) -> u32 {
        self.flags_move(v);
        v
    }
    /// MOVI: N Z, V cleared.
    pub fn movi(&mut self, v: u32) -> u32 {
        self.flags_move(v);
        v
    }
    /// MOVK: no flags.
    pub fn movk(&mut self, v: u32) -> u32 {
        v
    }
    /// CLR Rd (XOR Rd,Rd): Z set.
    pub fn clr(&mut self) -> u32 {
        self.put(ST_Z, true);
        0
    }
    pub fn and(&mut self, d: u32, s: u32) -> u32 {
        let r = d & s;
        self.flags_z(r);
        r
    }
    pub fn or(&mut self, d: u32, s: u32) -> u32 {
        let r = d | s;
        self.flags_z(r);
        r
    }
    pub fn xor(&mut self, d: u32, s: u32) -> u32 {
        let r = d ^ s;
        self.flags_z(r);
        r
    }
    /// SLL k: C = last bit out, Z.
    pub fn sll(&mut self, d: u32, k: u32) -> u32 {
        let k = k & 31;
        if k == 0 {
            self.put(ST_C, false);
            self.flags_z(d);
            return d;
        }
        self.put(ST_C, (d << (k - 1)) & 0x8000_0000 != 0);
        let r = d << k;
        self.flags_z(r);
        r
    }
    /// SRL k.
    pub fn srl(&mut self, d: u32, k: u32) -> u32 {
        let k = k & 31;
        if k == 0 {
            self.put(ST_C, false);
            self.flags_z(d);
            return d;
        }
        self.put(ST_C, (d >> (k - 1)) & 1 != 0);
        let r = d >> k;
        self.flags_z(r);
        r
    }
    /// SRA k: N Z C.
    pub fn sra(&mut self, d: u32, k: u32) -> u32 {
        let k = k & 31;
        let r = if k == 0 {
            self.put(ST_C, false);
            d
        } else {
            self.put(ST_C, ((d as i32) >> (k - 1)) & 1 != 0);
            ((d as i32) >> k) as u32
        };
        self.put(ST_N, r & 0x8000_0000 != 0);
        self.put(ST_Z, r == 0);
        r
    }
    /// SLA k: N Z C V (V: a bit different from the sign was shifted through it).
    pub fn sla(&mut self, d: u32, k: u32) -> u32 {
        let k = k & 31;
        let mut r = d;
        self.put(ST_C, false);
        self.put(ST_V, false);
        if k != 0 {
            let mask = (0xffff_ffffu32 << (31 - k)) & 0x7fff_ffff;
            let t = if d & 0x8000_0000 != 0 { d ^ mask } else { d };
            self.put(ST_V, t & mask != 0);
            self.put(ST_C, (d << (k - 1)) & 0x8000_0000 != 0);
            r = d << k;
        }
        self.put(ST_N, r & 0x8000_0000 != 0);
        self.put(ST_Z, r == 0);
        r
    }
    /// RL k: C Z.
    pub fn rl_(&mut self, d: u32, k: u32) -> u32 {
        let k = k & 31;
        self.put(ST_C, false);
        let r = if k == 0 {
            d
        } else {
            self.put(ST_C, (d << (k - 1)) & 0x8000_0000 != 0);
            d.rotate_left(k)
        };
        self.flags_z(r);
        r
    }
    /// SEXT Rd,F: N Z, V cleared.
    pub fn sext(&mut self, d: u32, f: u32) -> u32 {
        let (w, _) = self.field(f);
        let r = sext(d, w);
        self.flags_move(r);
        r
    }
    /// ZEXT Rd,F: Z.
    pub fn zext(&mut self, d: u32, f: u32) -> u32 {
        let (w, _) = self.field(f);
        let r = if w >= 32 { d } else { d & ((1 << w) - 1) };
        self.flags_z(r);
        r
    }
    /// ABS Rd: the result only replaces Rd if it is positive... (the CPU
    /// writes |Rd|); N from -Rd, Z, V.
    pub fn abs(&mut self, d: u32) -> u32 {
        let r = 0i32.wrapping_sub(d as i32);
        self.put(ST_N, r < 0);
        self.put(ST_Z, r == 0);
        self.put(ST_V, r == i32::MIN);
        if r > 0 {
            r as u32
        } else {
            d
        }
    }
    /// BTST k,Rd: Z = !bit.
    pub fn btst(&mut self, d: u32, k: u32) -> bool {
        let on = d >> k & 1 != 0;
        self.put(ST_Z, !on);
        on
    }
    /// MPYU Rs,Rd (Rd even: Rd:Rd+1 = 64-bit product; Rs is field-1
    /// zero-extended).
    pub fn mpyu(&mut self, s: u32, d: u32) -> u64 {
        let (w, _) = self.field(1);
        let m = if w >= 32 { s } else { s & ((1 << w) - 1) };
        let p = m as u64 * d as u64;
        self.put(ST_Z, p == 0);
        p
    }
    /// MPYS.
    pub fn mpys(&mut self, s: u32, d: u32) -> i64 {
        let (w, _) = self.field(1);
        let m = sext(s, w) as i32;
        let p = m as i64 * d as i32 as i64;
        self.put(ST_Z, p == 0);
        self.put(ST_N, p < 0);
        p
    }

    /// The condition codes of the TMS34010 jumps.
    pub fn cc(&self, c: Cc) -> bool {
        let (n, cy, z, v) = (self.flag(ST_N), self.flag(ST_C), self.flag(ST_Z), self.flag(ST_V));
        match c {
            Cc::Eq => z,
            Cc::Ne => !z,
            Cc::Lo => cy,
            Cc::Hs => !cy,
            Cc::Lt => n != v,
            Cc::Ge => n == v,
            Cc::Le => (n != v) || z,
            Cc::Gt => (n == v) && !z,
            Cc::Ls => cy || z,
            Cc::Hi => !cy && !z,
            Cc::Mi => n,
            Cc::Pl => !n,
            Cc::Vs => v,
            Cc::Vc => !v,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Cc {
    Eq,
    Ne,
    Lo,
    Hs,
    Lt,
    Ge,
    Le,
    Gt,
    Ls,
    Hi,
    Mi,
    Pl,
    Vs,
    Vc,
}

impl<'m> Ctx<'m> {
    /// ADDC Rs,Rd.
    pub fn addc(&mut self, d: u32, s: u32) -> u32 {
        let r = s.wrapping_add(d).wrapping_add(self.flag(ST_C) as u32);
        self.flags_add(s, d, r);
        r
    }
}

impl<'m> Ctx<'m> {
    /// NOT Rd: Z.
    pub fn not(&mut self, d: u32) -> u32 {
        let r = !d;
        self.flags_z(r);
        r
    }
    /// MOVE *src,*dst,F (memory to memory): no flags.
    pub fn mvm(&mut self, src: u32, dst: u32, f: u32) {
        let (w, se) = self.field(f);
        let v = if se { self.rfs(src, w) } else { self.rf(src, w) };
        self.wf(dst, w, v);
    }
    /// Size in bits of field `f` (1-32).
    pub fn fsize(&self, f: u32) -> u32 {
        self.field(f).0
    }
    /// SETC / CLRC.
    pub fn setc(&mut self, on: bool) {
        self.put(ST_C, on);
    }
    pub fn z(&self) -> bool {
        self.flag(ST_Z)
    }
    pub fn c(&self) -> bool {
        self.flag(ST_C)
    }
}
