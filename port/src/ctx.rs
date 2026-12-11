//! The machine state a rewritten function sees: TMS34010 registers and
//! status, memory as 16-bit words at bit addresses, and the CPU's I/O
//! registers.

/// Memory as the TMS34010 sees it, I/O registers (C0000000h-C00001FFh)
/// included. Addresses are bit addresses; `rd` and `wr` are given
/// word-aligned ones.
pub trait Mem {
    fn rd(&mut self, a: u32) -> u16;
    fn wr(&mut self, a: u32, d: u16);
    /// ST's interrupt enable changed (DINT, EINT, POPST).
    fn set_ie(&mut self, _on: bool) {}
    /// Accesses from here until `uncounted(false)` do not move the native
    /// machine's beam (its random numbers): work whose amount depends on
    /// the display (background streaming in wide screen).
    fn uncounted(&mut self, _on: bool) {}
    /// The native machine's beam counter (debugging).
    fn beam_count(&self) -> u64 {
        0
    }
    /// Display interrupts taken so far (the native machine: a frame boundary).
    fn irq_count(&self) -> u64 {
        0
    }
    /// `pc` is where the host's trampoline ends a frame (the main loop's idle
    /// wait): code there must run under the trampoline, not inside a call.
    fn frame_end(&self, pc: u32) -> bool {
        pc == MAIN_IDLE
    }
    /// Whether to mend the original's bugs (the native machine; not when
    /// checked against the original).
    fn mend(&self) -> bool {
        false
    }
    /// The main menu's state (the native machine's own menu; not when
    /// checked against the original).
    fn menu(&mut self) -> Option<&mut crate::funcs::mainmenu::Menu> {
        None
    }
}

/// process_main_idle: the main loop's wait for the next frame.
pub const MAIN_IDLE: u32 = 0xFF96_9640;

/// ST interrupt enable.
pub const ST_IE: u32 = 1 << 21;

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
    /// Set by a body that ends by jumping into ROM code (a part not
    /// rewritten yet) instead of returning: execution continues there with
    /// these registers, SP as it is (no return address popped).
    pub jump: Option<u32>,
}

fn sext(v: u32, w: u32) -> u32 {
    if w == 0 || w >= 32 {
        v
    } else {
        ((v << (32 - w)) as i32 >> (32 - w)) as u32
    }
}

impl<'m> Ctx<'m> {
    pub fn new(a: [u32; 15], b: [u32; 15], sp: u32, st: u32, mem: &'m mut dyn Mem) -> Self {
        Ctx { a, b, sp, st, mem, jump: None }
    }

    // ------------------------------------------------------------- memory

    fn rdw(&mut self, a: u32) -> u32 {
        self.mem.rd(a) as u32
    }
    fn rdd(&mut self, a: u32) -> u32 {
        self.rdw(a) | self.rdw(a.wrapping_add(16)) << 16
    }
    fn wrw(&mut self, a: u32, v: u32) {
        self.mem.wr(a, v as u16)
    }
    fn wrd(&mut self, a: u32, v: u32) {
        self.wrw(a, v);
        self.wrw(a.wrapping_add(16), v >> 16);
    }

    /// A field of `w` bits (1-32) at bit address `a`, zero-extended. The
    /// words are read as the TMS34010 (MAME's core) reads them, so an
    /// access to hardware sees the same reads.
    pub fn rf(&mut self, a: u32, w: u32) -> u32 {
        let shift = a & 15;
        let off = a & !15;
        if w >= 32 {
            return if shift != 0 {
                (self.rdd(off) >> shift) | (self.rdd(off.wrapping_add(0x20)) << (32 - shift))
            } else {
                self.rdd(a)
            };
        }
        let mask = (1u32 << w) - 1;
        if w <= 17 {
            if shift >= 17 - w {
                (self.rdd(off) >> shift) & mask
            } else {
                (self.rdw(off) >> shift) & mask
            }
        } else {
            let mut v = self.rdd(off) >> shift;
            if shift >= 33 - w {
                v |= self.rdw(off.wrapping_add(0x20)) << (32 - shift);
            }
            v & mask
        }
    }

    /// The same, sign-extended.
    pub fn rfs(&mut self, a: u32, w: u32) -> u32 {
        sext(self.rf(a, w), w)
    }

    /// Write a field of `w` bits (1-32) at bit address `a`, word by word as
    /// the TMS34010 (MAME's core, quirk included) does.
    pub fn wf(&mut self, a: u32, w: u32, v: u32) {
        let shift = a & 15;
        let off = a & !15;
        if w >= 32 {
            if shift != 0 {
                let old = self.rdd(off) & (0xffff_ffff >> (32 - shift));
                let hi = self.rdd(off.wrapping_add(0x20)) & (0xffff_ffff << shift);
                self.wrd(off, (v << shift) | old);
                self.wrd(off.wrapping_add(0x20), (v >> (32 - shift)) | hi);
            } else {
                self.wrd(a, v);
            }
            return;
        }
        if w == 16 && shift == 0 {
            return self.wrw(a, v & 0xffff);
        }
        let mask = (1u32 << w) - 1;
        let md = v & mask;
        if w <= 17 {
            if shift >= 17 - w {
                let old = self.rdd(off) & !(mask << shift);
                self.wrd(off, (md << shift) | old);
            } else {
                let old = self.rdw(off) & !(mask << shift);
                self.wrw(off, (md << shift) | old);
            }
        } else {
            let old = self.rdd(off) & !(mask << shift);
            self.wrd(off, (md << shift) | old);
            if shift >= 33 - w {
                let s2 = 32 - shift;
                let old = self.rdw(off.wrapping_add(0x20)) & !(mask >> s2);
                // MAME's core writes this word back to `off`, not off + 20h
                self.wrw(off, (md >> s2) | old);
            }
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
            Cc::P => !n && !z,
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
    /// JRN
    Mi,
    /// JRNN
    Pl,
    /// JRP: positive, not zero
    P,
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
    /// SETF size,fe,f: field `f`'s size (32 as 0) and sign extension in ST.
    pub fn setf(&mut self, size: u32, fe: bool, f: u32) {
        let enc = (size & 0x1F) | if fe { 0x20 } else { 0 };
        let sh = if f == 0 { 0 } else { 6 };
        self.st = (self.st & !(0x3F << sh)) | (enc << sh);
    }
    /// EXGF Rd,F: field F's FE/FS bits swapped with Rd's low six bits
    /// (Rd's other bits cleared); returns Rd's new value.
    pub fn exgf(&mut self, rd: u32, f: u32) -> u32 {
        let sh = if f == 0 { 0 } else { 6 };
        let old = (self.st >> sh) & 0x3F;
        self.st = (self.st & !(0x3F << sh)) | ((rd & 0x3F) << sh);
        old
    }
    /// DINT.
    pub fn dint(&mut self) {
        self.st &= !ST_IE;
        self.mem.set_ie(false);
    }
    /// EINT.
    pub fn eint(&mut self) {
        self.st |= ST_IE;
        self.mem.set_ie(true);
    }
    /// POPST.
    pub fn popst(&mut self) {
        self.st = self.pop();
        let on = self.st & ST_IE != 0;
        self.mem.set_ie(on);
    }
    /// PUTST.
    pub fn putst(&mut self, v: u32) {
        self.st = v;
        let on = self.st & ST_IE != 0;
        self.mem.set_ie(on);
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

impl<'m> Ctx<'m> {
    /// CALLA/CALLR of a rewritten function `f` whose RETS is at... wherever
    /// it is: `ret` is the address after the call in the original. True if
    /// `f` ended by jumping into ROM code: then the caller must return at
    /// once (its own `jump` is that one, and the return address is on the
    /// stack as the original has it).
    pub fn call(&mut self, f: fn(&mut Ctx), ret: u32) -> bool {
        let (sp, a13, irqs) = (self.sp, self.a[13], self.mem.irq_count());
        self.push(ret);
        f(self);
        if self.jump.is_none() {
            self.sp = self.sp.wrapping_add(0x20);
            return false;
        }
        // The callee left by a jump. While `ret` is still on the stack (SP below
        // where it was), follow the jumps and returns here, as the trampoline
        // would, through registered entries: control usually comes back to `ret`
        // (a tail jump to another entry that returns, or an inline-table picker
        // that pops `ret` and jumps to it), and the caller goes on as its
        // continuation at `ret` would. Anything else (the stack popped past
        // `ret`: a process went to sleep; another process running (A13 changed),
        // as under the process dispatcher's own call; a display interrupt came,
        // or the main loop's idle wait is next: the frame is over for the
        // trampoline; an address with no rewrite) is left to the trampoline.
        let mut n = 0;
        loop {
            let pc = match self.jump.take() {
                Some(pc) => pc,
                None => self.pop(),
            };
            if pc == ret && self.sp == sp && self.a[13] == a13 {
                return false;
            }
            n += 1;
            let g = if self.sp < sp && self.a[13] == a13 && self.mem.irq_count() == irqs && !self.mem.frame_end(pc) && n < 100_000 { crate::funcs::find(pc) } else { None };
            match g {
                Some(g) => g(self),
                None => {
                    self.jump = Some(pc);
                    return true;
                }
            }
        }
    }

    /// ADDXY Rs,Rd: x (low word) and y (high word) added apart; N: x = 0,
    /// C: y sign, Z: y = 0, V: x sign.
    pub fn addxy(&mut self, d: u32, s: u32) -> u32 {
        let x = (d as i16).wrapping_add(s as i16);
        let y = ((d >> 16) as i16).wrapping_add((s >> 16) as i16);
        self.put(ST_N, x == 0);
        self.put(ST_C, (y as u16) & 0x8000 != 0);
        self.put(ST_Z, y == 0);
        self.put(ST_V, (x as u16) & 0x8000 != 0);
        (y as u16 as u32) << 16 | x as u16 as u32
    }
}

impl<'m> Ctx<'m> {
    /// CMPXY Rs,Rd: d - s per half; N: x = 0, V: x sign, Z: y = 0, C: y sign.
    pub fn cmpxy(&mut self, d: u32, s: u32) {
        let x = (d as i16).wrapping_sub(s as i16);
        let y = ((d >> 16) as i16).wrapping_sub((s >> 16) as i16);
        self.put(ST_N, x == 0);
        self.put(ST_V, (x as u16) & 0x8000 != 0);
        self.put(ST_Z, y == 0);
        self.put(ST_C, (y as u16) & 0x8000 != 0);
    }
    /// MOVY Rs,Rd: Rd's y half from Rs (no flags).
    pub fn movy(&mut self, s: u32, d: u32) -> u32 {
        (s & 0xffff_0000) | (d & 0xffff)
    }
    /// MOVX Rs,Rd: Rd's x half from Rs (no flags).
    pub fn movx(&mut self, s: u32, d: u32) -> u32 {
        (d & 0xffff_0000) | (s & 0xffff)
    }
    /// MMTM SP,list: push the A registers `regs` (ascending) as the CPU
    /// does (the lowest register at the highest address).
    pub fn mmtm_sp(&mut self, regs: &[usize]) {
        for &r in regs {
            self.sp = self.sp.wrapping_sub(0x20);
            let (a, v) = (self.sp, self.a[r]);
            self.wl(a, v);
        }
    }
    /// MMFM SP,list: pop them back.
    pub fn mmfm_sp(&mut self, regs: &[usize]) {
        for &r in regs.iter().rev() {
            let a = self.sp;
            self.a[r] = self.rl(a);
            self.sp = self.sp.wrapping_add(0x20);
        }
    }
}

impl<'m> Ctx<'m> {
    /// DIVS Rs,Rd with Rd odd: Rd / Rs (32-bit, signed); V on a 0 divisor
    /// (Rd kept).
    pub fn divs_odd(&mut self, s: u32, d: u32) -> u32 {
        self.put(ST_N, false);
        self.put(ST_Z, false);
        self.put(ST_V, false);
        if s == 0 {
            self.put(ST_V, true);
            return d;
        }
        let v = (d as i32).wrapping_div(s as i32) as u32;
        self.put(ST_N, (v as i32) < 0);
        self.put(ST_Z, v == 0);
        v
    }
    /// MOVB *addr,Rd: the byte sign-extended (N, Z; V cleared).
    pub fn ldb(&mut self, a: u32) -> u32 {
        let v = self.rfs(a, 8);
        self.flags_move(v);
        v
    }
    /// MOVB Rs,*addr.
    pub fn stb(&mut self, a: u32, v: u32) {
        self.wf(a, 8, v);
    }
}

impl<'m> Ctx<'m> {
    /// SUBXY Rs,Rd: d - s per half; N: x equal, V: s.x > d.x, Z: y equal,
    /// C: s.y > d.y (signed).
    pub fn subxy(&mut self, d: u32, s: u32) -> u32 {
        let (dx, dy, sx, sy) = (d as i16, (d >> 16) as i16, s as i16, (s >> 16) as i16);
        self.put(ST_N, sx == dx);
        self.put(ST_C, sy > dy);
        self.put(ST_Z, sy == dy);
        self.put(ST_V, sx > dx);
        (dy.wrapping_sub(sy) as u16 as u32) << 16 | dx.wrapping_sub(sx) as u16 as u32
    }
}

impl<'m> Ctx<'m> {
    /// DIVU Rs,Rd with Rd even: Rd:Rd+1 (64-bit) / Rs; Rd = quotient,
    /// Rd+1 = remainder, Z from the quotient. V (and nothing written) on a
    /// 0 divisor or a quotient over 32 bits. Returns (quotient, remainder).
    pub fn divu_even(&mut self, s: u32, hi: u32, lo: u32) -> (u32, u32) {
        self.put(ST_Z, false);
        self.put(ST_V, false);
        let n = (hi as u64) << 32 | lo as u64;
        if s == 0 || n / s as u64 > 0xffff_ffff {
            self.put(ST_V, true);
            return (hi, lo);
        }
        let q = (n / s as u64) as u32;
        self.put(ST_Z, q == 0);
        (q, (n % s as u64) as u32)
    }
    /// MOVE Rs,-*SP,F: push field F's size.
    pub fn pushf(&mut self, f: u32, v: u32) {
        self.sp = self.sp.wrapping_sub(self.fsize(f));
        let (w, _) = self.field(f);
        let a = self.sp;
        self.wf(a, w, v);
    }
    /// MOVE *SP+,Rd,F (N Z, V cleared).
    pub fn popf(&mut self, f: u32) -> u32 {
        let a = self.sp;
        let v = self.ld(a, f);
        self.sp = a.wrapping_add(self.fsize(f));
        v
    }
}

impl<'m> Ctx<'m> {
    /// DIVU Rs,Rd with Rd odd: Rd / Rs (32-bit); Z from the quotient, V
    /// (Rd kept) on a 0 divisor.
    pub fn divu_odd(&mut self, s: u32, d: u32) -> u32 {
        self.put(ST_Z, false);
        self.put(ST_V, false);
        if s == 0 {
            self.put(ST_V, true);
            return d;
        }
        let v = d / s;
        self.put(ST_Z, v == 0);
        v
    }

    /// MODU Rs,Rd: Rd mod Rs (as MAME: N cleared, Z from the result, V and
    /// Rd kept on a 0 divisor).
    pub fn modu(&mut self, s: u32, d: u32) -> u32 {
        self.put(ST_N, false);
        self.put(ST_V, false);
        if s == 0 {
            self.put(ST_V, true);
            return d;
        }
        let v = d % s;
        self.put(ST_Z, v == 0);
        v
    }
}
