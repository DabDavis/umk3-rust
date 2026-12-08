//! The DCS sound board natively: the ADSP-2105 sound program translated to
//! Rust (`dcs_prog`, made by tools/adsp2rs.py), with the board around it.
//!
//! The arithmetic helpers here follow MAME's ADSP-21xx core
//! (src/devices/cpu/adsp2100, BSD-3-Clause, copyright-holders Aaron Giles)
//! as the decomp's interpreter ports it, so the translated program gives
//! the same samples.
//!
//! How the board is driven, instead of being clocked:
//! - The program decodes one half of its 480-sample DAC buffer, then spins
//!   until the DAC (SPORT1 autobuffering, which moves I7) has left the
//!   other half. Those spins are yield points: the translated code returns
//!   there, and [`Dcs::render`] plays the half the DAC is in (as MAME's
//!   half-buffer timer does), moves I7 on and resumes it.
//! - A byte from the main CPU raises IRQ2 at once: the handler runs to its
//!   RTI between two yields, where the program would be spinning anyway.
//! - The power-on program (ROM page 0) waits a quarter second for a first
//!   command, takes any bytes that come within the next millisecond or so
//!   (the game sends a 00 00 pair), and reboots into page 1 (it would run
//!   the self test without a command, which the game never lets happen).
//!   Here the first byte after a reset starts that: bytes are swallowed
//!   until time next moves on (`render`, a status poll), and page 1 boots
//!   then.

use super::dcs_prog;

/// Samples per second (SPORT1 internal clock: 10 MHz / (2 (9 + 1) 16)).
pub const SAMPLE_RATE: u32 = 31_250;

pub const SSFLAG: u16 = 0x80;
pub const MVFLAG: u16 = 0x40;
pub const QFLAG: u16 = 0x20;
pub const SFLAG: u16 = 0x10;
pub const CFLAG: u16 = 0x08;
pub const VFLAG: u16 = 0x04;
pub const NFLAG: u16 = 0x02;
pub const ZFLAG: u16 = 0x01;

const MSTAT_BANK: u16 = 0x01;
const MSTAT_REVERSE: u16 = 0x02;
const MSTAT_STICKYV: u16 = 0x04;
const MSTAT_SATURATE: u16 = 0x08;
const MSTAT_INTEGER: u16 = 0x10;

const PC_EMPTY: u16 = 0x01;
const PC_OVER: u16 = 0x02;
const COUNT_EMPTY: u16 = 0x04;
const COUNT_OVER: u16 = 0x08;
const STATUS_EMPTY: u16 = 0x10;
const STATUS_OVER: u16 = 0x20;
const LOOP_EMPTY: u16 = 0x40;
const LOOP_OVER: u16 = 0x80;

// Control registers 3FE0 + n.
const S1_AUTOBUF: usize = 15;
const SYSCONTROL: usize = 31;

/// The computational registers (MSTAT bit 0 swaps them with the
/// alternate set).
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Core {
    pub ax0: u16,
    pub ax1: u16,
    pub ay0: u16,
    pub ay1: u16,
    pub ar: u16,
    pub af: u16,
    pub mx0: u16,
    pub mx1: u16,
    pub my0: u16,
    pub my1: u16,
    /// MR0 = bits 0-15, MR1 = 16-31, MR2 = 32-47 (MAME keeps 64 bits).
    pub mr: u64,
    pub mf: u16,
    pub si: u16,
    pub se: u16,
    pub sb: u16,
    /// SR0 = bits 0-15, SR1 = 16-31.
    pub sr: u32,
}

impl Core {
    pub fn mr0(&self) -> u16 {
        self.mr as u16
    }
    pub fn mr1(&self) -> u16 {
        (self.mr >> 16) as u16
    }
    pub fn mr2(&self) -> u16 {
        (self.mr >> 32) as u16
    }
    fn set_mr(&mut self, slot: u32, v: u16) {
        let sh = 16 * slot;
        self.mr = (self.mr & !(0xffffu64 << sh)) | (v as u64) << sh;
    }
    pub fn set_mr0(&mut self, v: u16) {
        self.set_mr(0, v);
    }
    /// MR1 writes sign-extend into MR2.
    pub fn set_mr1(&mut self, v: u16) {
        self.set_mr(1, v);
        self.set_mr(2, ((v as i16) >> 15) as u16);
    }
    pub fn set_mr2(&mut self, v: u16) {
        self.set_mr(2, v as i8 as u16);
    }
    pub fn sr0(&self) -> u16 {
        self.sr as u16
    }
    pub fn sr1(&self) -> u16 {
        (self.sr >> 16) as u16
    }
    pub fn set_sr0(&mut self, v: u16) {
        self.sr = (self.sr & 0xffff_0000) | v as u32;
    }
    pub fn set_sr1(&mut self, v: u16) {
        self.sr = (self.sr & 0xffff) | (v as u32) << 16;
    }
}

/// MAME's m_mask_table: the circular-buffer base mask for a length.
fn mask_for_length(i: u16) -> u16 {
    match i {
        i if i > 0x2000 => 0x0000,
        i if i > 0x1000 => 0x2000,
        i if i > 0x0800 => 0x3000,
        i if i > 0x0400 => 0x3800,
        i if i > 0x0200 => 0x3c00,
        i if i > 0x0100 => 0x3e00,
        i if i > 0x0080 => 0x3f00,
        i if i > 0x0040 => 0x3f80,
        i if i > 0x0020 => 0x3fc0,
        i if i > 0x0010 => 0x3fe0,
        i if i > 0x0008 => 0x3ff0,
        i if i > 0x0004 => 0x3ff8,
        i if i > 0x0002 => 0x3ffc,
        i if i > 0x0001 => 0x3ffe,
        _ => 0x3fff,
    }
}

/// 14-bit sign extension (M registers, immediate loads).
pub fn sext14(v: u16) -> i16 {
    ((v << 2) as i16) >> 2
}

/// Which program runs (see the module notes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Program {
    /// Power-on: waiting for a first command.
    PowerOn,
    /// Power-on, a command came: page 1 boots when time moves on.
    Booting,
    /// The sound program, stopped at `Dcs::pc`.
    Running,
}

/// SPORT1 autobuffered output (MAME m_size, m_incs, m_ireg).
#[derive(Clone, Copy, Default)]
struct Dac {
    on: bool,
    size: u16,
    incs: u16,
    ireg: usize,
    base: u16,
}

pub struct Dcs {
    // ------------------------------------------------------------ registers
    pub c: Core,
    pub alt: Core,
    pub i: [u16; 8],
    pub m: [i16; 8],
    pub l: [u16; 8],
    lmask: [u16; 8],
    pub base: [u16; 8],
    pub astat: u16,
    pub mstat: u16,
    mstat_prev: u16,
    astat_clear: u16,
    pub sstat: u16,
    pub cntr: u16,
    pub px: u8,
    pub imask: u16,
    pub icntl: u16,
    pub ifc: u16,
    pub loop_addr: u32,
    loop_condition: u8,
    pub pc_stack: [u32; 16],
    pub cntr_stack: [u16; 4],
    pub stat_stack: [[u16; 3]; 4],
    pub loop_stack: [u32; 4],
    pub pc_sp: usize,
    pub cntr_sp: usize,
    pub stat_sp: usize,
    pub loop_sp: usize,
    /// FLAG_OUT, FL0-FL2 (not connected on the DCS board).
    pub flags: [u8; 4],
    /// IRQ2 latched (a command byte the program has not taken).
    irq2: bool,
    // --------------------------------------------------------------- memory
    /// Sound ROMs, one byte per 16-bit word (decomp tools/prep_snd.py).
    rom: Vec<u8>,
    /// Program RAM as data: 0-3FF internal, 800-1FFF external (24 bits).
    pub pm: Vec<u32>,
    /// Internal data RAM 0000-07FF.
    pub dm: Vec<u16>,
    /// IRAM 3800-39FF.
    pub iram: Vec<u16>,
    pub control: [u16; 32],
    bank: usize,
    // ---------------------------------------------------------------- board
    program: Program,
    /// Where the program is stopped (a yield point).
    pub pc: u32,
    /// The input latch (the last byte from the main CPU).
    pub input: u16,
    /// The output latch, if full.
    pub output: Option<u16>,
    dac: Dac,
    /// Samples played and not yet taken.
    samples: Vec<i16>,
    /// Halves decoded (statistics).
    pub halves: u64,
    /// SYSCONTROL bit 9 was written: the program reboots the board.
    pub reboot: bool,
}

impl Dcs {
    /// `rom`: the sound ROM image (4 MiB, one byte per ROM word).
    pub fn new(rom: Vec<u8>) -> Self {
        let mut d = Dcs {
            c: Core::default(),
            alt: Core::default(),
            i: [0; 8],
            m: [0; 8],
            l: [0; 8],
            lmask: [0x3fff; 8],
            base: [0; 8],
            astat: 0,
            mstat: 0,
            mstat_prev: 0,
            astat_clear: 0,
            sstat: 0x55,
            cntr: 0,
            px: 0,
            imask: 0,
            icntl: 0,
            ifc: 0,
            loop_addr: 0xffff,
            loop_condition: 0,
            pc_stack: [0; 16],
            cntr_stack: [0; 4],
            stat_stack: [[0; 3]; 4],
            loop_stack: [0; 4],
            pc_sp: 0,
            cntr_sp: 0,
            stat_sp: 0,
            loop_sp: 0,
            flags: [0; 4],
            irq2: false,
            rom,
            pm: vec![0; 0x2000],
            dm: vec![0; 0x800],
            iram: vec![0; 0x200],
            control: [0; 32],
            bank: 0,
            program: Program::PowerOn,
            pc: 0,
            input: 0,
            output: None,
            dac: Dac::default(),
            samples: vec![],
            halves: 0,
            reboot: false,
        };
        d.reset();
        d
    }

    /// The board reset (main CPU I/O word 1 bit 4): the power-on program.
    pub fn reset(&mut self) {
        self.control = [0; 32];
        self.bank = 0;
        self.dac = Dac::default();
        self.irq2 = false;
        self.output = None;
        self.program = Program::PowerOn;
        self.cpu_reset();
    }

    /// MAME device_reset (registers not listed keep their values).
    fn cpu_reset(&mut self) {
        for n in 0..8 {
            self.update_l(n);
        }
        self.loop_addr = 0xffff;
        self.loop_condition = 0;
        self.mstat = 0;
        self.update_mstat();
        self.sstat = 0x55;
        self.pc_sp = 0;
        self.cntr_sp = 0;
        self.stat_sp = 0;
        self.loop_sp = 0;
        self.flags = [0; 4];
        self.imask = 0;
    }

    /// A command came at power-on: the reboot into page 1 happens now.
    pub fn boot_if_pending(&mut self) {
        if self.program == Program::Booting {
            self.boot_page1();
        }
    }

    /// Reboot into ROM page 1 (the sound program): boot words into
    /// internal program RAM, then run from 0 to the first yield.
    fn boot_page1(&mut self) {
        self.load_page1();
        self.pc = dcs_prog::RESET;
        self.resume();
    }

    /// Boot ROM page 1 into internal program RAM and reset the CPU (the
    /// program then starts at 0, which jumps to RESET).
    pub fn load_page1(&mut self) {
        let src = &self.rom[0x1000..0x2000];
        let n = (src[3] as usize + 1) * 8;
        for k in 0..n {
            self.pm[k] = (src[4 * k] as u32) << 16 | (src[4 * k + 1] as u32) << 8 | src[4 * k + 2] as u32;
        }
        self.control[SYSCONTROL] = 0;
        self.reboot = false;
        self.cpu_reset();
        self.program = Program::Running;
    }

    /// The samples played and not yet taken by `render`.
    pub fn pending_samples(&mut self) -> &mut Vec<i16> {
        &mut self.samples
    }

    // ---------------------------------------------------------------- host

    /// A byte from the main CPU (the latch at 01680000).
    pub fn write_latch(&mut self, b: u8) {
        self.input = b as u16;
        match self.program {
            Program::PowerOn | Program::Booting => self.program = Program::Booting,
            Program::Running => {
                self.irq2 = true;
                self.take_irq();
            }
        }
    }

    /// The main CPU reads the output latch (auto-ack).
    pub fn read_latch(&mut self) -> u16 {
        self.output.take().unwrap_or(0)
    }

    /// The main CPU polls the latch status (bit 11: input empty, bit 10:
    /// output empty). An answer the program owes comes after its next
    /// pass (it reads its command queue before each decode), so with the
    /// output empty and a command queued, time moves on by a half buffer.
    pub fn status(&mut self) -> u16 {
        self.boot_if_pending();
        if self.output.is_none() && self.program == Program::Running && self.queue_pending() {
            self.half();
        }
        0x0800 | if self.output.is_none() { 0x0400 } else { 0 }
    }

    /// Commands queued (04B1 != 04B2) and not yet run by the main loop.
    fn queue_pending(&self) -> bool {
        self.dm[0x4b1] != self.dm[0x4b2]
    }

    /// Append `n` samples to `out`.
    pub fn render(&mut self, out: &mut Vec<i16>, n: usize) {
        self.boot_if_pending();
        while self.samples.len() < n {
            if self.program != Program::Running || !self.dac.on {
                self.samples.resize(n, 0);
                break;
            }
            self.half();
        }
        out.extend(self.samples.drain(..n));
    }

    /// One half buffer: the DAC plays the half I7 is in and moves on (MAME
    /// dcs_irq), then the program runs to its next yield.
    pub fn half(&mut self) {
        self.boot_if_pending();
        let d = self.dac;
        if d.on {
            let mut reg = self.i[d.ireg] as i32;
            let incs = d.incs.max(1) as i32;
            for _ in 0..d.size as i32 / (2 * incs) {
                let s = self.read_dm(reg as u16 & 0x3fff) as i16;
                self.samples.push(s);
                reg += incs;
            }
            let base = self.base[d.ireg] as i32;
            if reg >= base + d.size as i32 {
                reg = base;
            }
            self.set_i(d.ireg, reg as u16);
        }
        self.halves += 1;
        self.take_irq();
        self.resume();
    }

    /// Run the program from its yield point to the next.
    fn resume(&mut self) {
        let pc = self.pc;
        self.pc = dcs_prog::run(self, pc);
        self.after_run();
    }

    /// A reboot (SYSCONTROL bit 9) boots the current bank's page.
    fn after_run(&mut self) {
        if self.pc == dcs_prog::REBOOT {
            if self.bank == 1 {
                self.boot_page1();
            } else {
                self.reboot = false;
                self.cpu_reset();
                self.program = Program::PowerOn;
                self.dac.on = false;
            }
        }
    }

    /// IRQ2 if latched and unmasked: the handler runs to its RTI.
    fn take_irq(&mut self) {
        if !self.irq2 || self.program != Program::Running {
            return;
        }
        let level = if self.icntl & 4 != 0 { self.irq2 } else { true };
        if !level || self.imask & 0x20 == 0 {
            return;
        }
        let mut pc = self.pc;
        self.generate_irq2(&mut pc);
        self.pc = dcs_prog::run(self, pc);
        self.after_run();
    }

    /// MAME generate_irq for IRQ2: `pc` is where execution would go next.
    pub fn generate_irq2(&mut self, pc: &mut u32) {
        self.irq2 = false;
        self.pc_push(*pc);
        self.stat_push();
        *pc = 0x0004;
        // IRQ2 is the highest priority: nesting or not, all are masked.
        self.imask &= !0x3f;
    }

    /// After a write to IMASK/ICNTL/IFC or a status pop: an interrupt due
    /// now is taken before the next instruction. True if it was.
    pub fn check_irqs(&mut self, pc: &mut u32) -> bool {
        if self.irq2 && self.imask & 0x20 != 0 {
            self.generate_irq2(pc);
            return true;
        }
        false
    }

    // -------------------------------------------------------------- memory

    #[inline]
    pub fn read_dm(&mut self, a: u16) -> u16 {
        let a = a as usize & 0x3fff;
        match a {
            0x0000..=0x07ff => self.dm[a],
            0x0800..=0x1fff => (self.pm[a] >> 8) as u16,
            0x2000..=0x2fff => 0xff00 | *self.rom.get(self.bank * 0x1000 + a - 0x2000).unwrap_or(&0xff) as u16,
            0x3400..=0x3403 => self.input,
            0x3800..=0x39ff => self.iram[a - 0x3800],
            0x3fe0..=0x3fff => self.control[a - 0x3fe0],
            _ => 0,
        }
    }

    #[inline]
    pub fn write_dm(&mut self, a: u16, d: u16) {
        let a = a as usize & 0x3fff;
        match a {
            0x0000..=0x07ff => self.dm[a] = d,
            0x0800..=0x1fff => self.pm[a] = (d as u32) << 8 | (self.pm[a] & 0xff),
            0x3000 => {
                let banks = (self.rom.len() / 0x1000).max(1);
                self.bank = (d as usize & 0x7ff) % banks;
            }
            0x3400..=0x3403 => self.output = Some(d),
            0x3800..=0x39ff => self.iram[a - 0x3800] = d,
            0x3fe0..=0x3fff => {
                self.control[a - 0x3fe0] = d;
                if a - 0x3fe0 == SYSCONTROL && d & 0x0200 != 0 {
                    self.control[SYSCONTROL] = 0;
                    self.reboot = true;
                }
                if a - 0x3fe0 == SYSCONTROL && d & 0x0800 == 0 {
                    self.dac.on = false;
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub fn read_pm(&mut self, a: u16) -> u32 {
        let a = a as usize & 0x3fff;
        match a {
            0x0000..=0x03ff | 0x0800..=0x1fff => self.pm[a],
            0x3000..=0x3003 => (self.input as u32) << 8,
            _ => 0,
        }
    }

    #[inline]
    pub fn write_pm(&mut self, a: u16, d: u32) {
        let a = a as usize & 0x3fff;
        match a {
            0x0000..=0x03ff | 0x0800..=0x1fff => self.pm[a] = d,
            0x3000..=0x3003 => self.output = Some((d >> 8) as u16),
            _ => {}
        }
    }

    // --------------------------------------------------------------- status

    pub fn update_mstat(&mut self) {
        if (self.mstat ^ self.mstat_prev) & MSTAT_BANK != 0 {
            std::mem::swap(&mut self.c, &mut self.alt);
        }
        self.astat_clear = if self.mstat & MSTAT_STICKYV != 0 {
            !(CFLAG | NFLAG | ZFLAG)
        } else {
            !(CFLAG | VFLAG | NFLAG | ZFLAG)
        };
        self.mstat_prev = self.mstat;
    }

    pub fn set_mstat(&mut self, v: u16) {
        self.mstat = v & 0x7f;
        self.update_mstat();
    }

    /// Mode control: (set bits, clear bits).
    pub fn mode(&mut self, set: u16, clear: u16) {
        self.mstat = (self.mstat | set) & !clear;
        self.update_mstat();
    }

    // --------------------------------------------------------------- stacks

    pub fn pc_push(&mut self, v: u32) {
        if self.pc_sp < 16 {
            self.pc_stack[self.pc_sp] = v;
            self.pc_sp += 1;
            self.sstat &= !PC_EMPTY;
        } else {
            self.sstat |= PC_OVER;
        }
    }

    pub fn pc_pop(&mut self) -> u32 {
        if self.pc_sp > 0 {
            self.pc_sp -= 1;
            if self.pc_sp == 0 {
                self.sstat |= PC_EMPTY;
            }
        }
        self.pc_stack[self.pc_sp]
    }

    pub fn pc_top(&self) -> u32 {
        self.pc_stack[self.pc_sp.saturating_sub(1)]
    }

    pub fn cntr_push(&mut self) {
        if self.cntr_sp < 4 {
            self.cntr_stack[self.cntr_sp] = self.cntr;
            self.cntr_sp += 1;
            self.sstat &= !COUNT_EMPTY;
        } else {
            self.sstat |= COUNT_OVER;
        }
    }

    pub fn cntr_pop(&mut self) {
        if self.cntr_sp > 0 {
            self.cntr_sp -= 1;
            if self.cntr_sp == 0 {
                self.sstat |= COUNT_EMPTY;
            }
        }
        self.cntr = self.cntr_stack[self.cntr_sp];
    }

    /// CNTR = v (pushes the old count).
    pub fn set_cntr(&mut self, v: u16) {
        self.cntr_push();
        self.cntr = v & 0x3fff;
    }

    /// DO `end` UNTIL `cond`; `ret` is the loop's first instruction.
    pub fn do_loop(&mut self, end: u32, cond: u8, ret: u32) {
        if self.loop_sp < 4 {
            self.loop_stack[self.loop_sp] = end << 4 | cond as u32;
            self.loop_sp += 1;
            self.loop_addr = end;
            self.loop_condition = cond;
            self.sstat &= !LOOP_EMPTY;
        } else {
            self.sstat |= LOOP_OVER;
        }
        self.pc_push(ret);
    }

    pub fn loop_pop(&mut self) {
        if self.loop_sp > 0 {
            self.loop_sp -= 1;
            if self.loop_sp == 0 {
                self.loop_addr = 0xffff;
                self.loop_condition = 0;
                self.sstat |= LOOP_EMPTY;
            } else {
                let v = self.loop_stack[self.loop_sp - 1];
                self.loop_addr = v >> 4;
                self.loop_condition = (v & 15) as u8;
            }
        }
    }

    /// At the last instruction of the innermost loop: where execution goes
    /// after it (the loop's start, or `next` once the loop is done).
    #[inline]
    pub fn loop_end(&mut self, next: u32) -> u32 {
        if self.cond(self.loop_condition) {
            self.pc_top()
        } else {
            self.loop_pop();
            self.pc_pop();
            next
        }
    }

    pub fn stat_push(&mut self) {
        if self.stat_sp < 4 {
            self.stat_stack[self.stat_sp] = [self.mstat, self.imask, self.astat];
            self.stat_sp += 1;
            self.sstat &= !STATUS_EMPTY;
        } else {
            self.sstat |= STATUS_OVER;
        }
    }

    /// Pops MSTAT, IMASK, ASTAT (callers then check interrupts).
    pub fn stat_pop(&mut self) {
        if self.stat_sp > 0 {
            self.stat_sp -= 1;
            if self.stat_sp == 0 {
                self.sstat |= STATUS_EMPTY;
            }
        }
        let [m, i, a] = self.stat_stack[self.stat_sp];
        self.mstat = m;
        self.update_mstat();
        self.imask = i;
        self.astat = a;
    }

    // ----------------------------------------------------------- conditions

    #[inline(always)]
    pub fn cond(&mut self, c: u8) -> bool {
        let a = self.astat;
        let az = a & ZFLAG != 0;
        let an = a & NFLAG != 0;
        let av = a & VFLAG != 0;
        let ac = a & CFLAG != 0;
        match c {
            0 => az,
            1 => !az,
            2 => !((an ^ av) | az),
            3 => (an ^ av) | az,
            4 => an ^ av,
            5 => !(an ^ av),
            6 => av,
            7 => !av,
            8 => ac,
            9 => !ac,
            10 => a & SFLAG != 0,
            11 => a & SFLAG == 0,
            12 => a & MVFLAG != 0,
            13 => a & MVFLAG == 0,
            14 => {
                // CE: counter expired
                self.cntr = self.cntr.wrapping_sub(1);
                if (self.cntr as i16) > 0 {
                    true
                } else {
                    self.cntr_pop();
                    false
                }
            }
            _ => true,
        }
    }

    // ------------------------------------------------------------ registers

    pub fn set_i(&mut self, n: usize, v: u16) {
        self.i[n] = v & 0x3fff;
        self.base[n] = self.i[n] & self.lmask[n];
    }

    pub fn set_m(&mut self, n: usize, v: u16) {
        self.m[n] = sext14(v);
    }

    pub fn set_l(&mut self, n: usize, v: u16) {
        self.l[n] = v & 0x3fff;
        self.update_l(n);
    }

    fn update_l(&mut self, n: usize) {
        self.lmask[n] = mask_for_length(self.l[n] & 0x3fff);
        self.base[n] = self.i[n] & self.lmask[n];
    }

    pub fn set_se(&mut self, v: u16) {
        self.c.se = v as i8 as u16;
    }

    pub fn set_sb(&mut self, v: u16) {
        self.c.sb = ((v << 11) as i16 >> 11) as u16;
    }

    pub fn set_astat(&mut self, v: u16) {
        self.astat = v & 0xff;
    }

    /// IMASK = v; true if that let an interrupt in.
    pub fn set_imask(&mut self, v: u16, pc: &mut u32) -> bool {
        self.imask = v & 0x3f;
        self.check_irqs(pc)
    }

    pub fn set_icntl(&mut self, v: u16, pc: &mut u32) -> bool {
        self.icntl = v & 0x1f;
        self.check_irqs(pc)
    }

    /// IFC: clear (bit 5) or force (bit 11) IRQ2; the others are lines
    /// the board does not use.
    pub fn set_ifc(&mut self, v: u16, pc: &mut u32) -> bool {
        self.ifc = v;
        if v & 0x20 != 0 {
            self.irq2 = false;
        }
        if v & 0x800 != 0 {
            self.irq2 = true;
        }
        self.check_irqs(pc)
    }

    /// TX0/TX1: a write to TX1 starts autobuffered DAC output (MAME
    /// sound_tx_callback).
    pub fn set_tx(&mut self, port: u8, _v: u16) {
        if port != 1 {
            return;
        }
        let c = self.control;
        if c[SYSCONTROL] & 0x0800 != 0 && c[S1_AUTOBUF] & 0x0002 != 0 {
            let ireg = (c[S1_AUTOBUF] as usize >> 9) & 7;
            let mreg = ((c[S1_AUTOBUF] as usize >> 7) & 3) | (ireg & 4);
            let source = self.i[ireg] & !0xf;
            self.dac = Dac { on: true, size: self.l[ireg], incs: self.m[mreg] as u16, ireg, base: source };
            self.set_i(ireg, source);
        } else {
            self.dac.on = false;
        }
    }

    pub fn sstat(&self) -> u16 {
        self.sstat
    }

    // ---------------------------------------------------------------- DAGs

    /// Post-modify: returns the address, then I += M (circular).
    #[inline(always)]
    pub fn dag(&mut self, n: usize, mreg: usize) -> u16 {
        let base = self.base[n] as i32;
        let addr = self.i[n];
        let l = self.l[n] as i32;
        let mut i = (addr as i32 + self.m[mreg] as i32) & 0x3fff;
        if i < base {
            i += l;
        } else if i >= base + l {
            i -= l;
        }
        self.i[n] = i as u16;
        addr
    }

    /// DAG1 (I0-I3): bit-reversed while MSTAT bit 1 is set.
    #[inline(always)]
    pub fn dag1(&mut self, n: usize, mreg: usize) -> u16 {
        let a = self.dag(n, mreg);
        if self.mstat & MSTAT_REVERSE != 0 {
            (a & 0x3fff).reverse_bits() >> 2
        } else {
            a
        }
    }

    pub fn pm_read(&mut self, n: usize, mreg: usize) -> u16 {
        let a = self.dag(n, mreg);
        let v = self.read_pm(a);
        self.px = v as u8;
        (v >> 8) as u16
    }

    pub fn pm_write(&mut self, n: usize, mreg: usize, v: u16) {
        let a = self.dag(n, mreg);
        let w = ((v as u32) << 8 | self.px as u32) & 0xff_ffff;
        self.write_pm(a, w);
    }

    // ----------------------------------------------------------------- ALU

    #[inline(always)]
    fn nz(&mut self, r: i32) {
        self.astat &= self.astat_clear;
        self.astat |= ((r >> 14) & 0x02) as u16;
        self.astat |= ((r & 0xffff) == 0) as u16;
    }

    #[inline(always)]
    fn nzv(&mut self, s: i32, d: i32, r: i32) {
        self.nz(r);
        self.astat |= (((s ^ d ^ r ^ (r >> 1)) >> 13) & 0x04) as u16;
    }

    #[inline(always)]
    fn nzvc(&mut self, s: i32, d: i32, r: i32) {
        self.nzv(s, d, r);
        self.astat |= ((r >> 13) & 0x08) as u16;
    }

    #[inline(always)]
    fn nzvc_sub(&mut self, s: i32, d: i32, r: i32) {
        self.nzv(s, d, r);
        self.astat |= ((!r >> 13) & 0x08) as u16;
    }

    fn carry(&self) -> i32 {
        ((self.astat & CFLAG) >> 3) as i32
    }

    /// The ALU result as AR takes it: saturated in saturation mode.
    #[inline(always)]
    pub fn sat(&self, r: u16) -> u16 {
        if self.mstat & MSTAT_SATURATE != 0 && self.astat & VFLAG != 0 {
            if self.astat & CFLAG != 0 { 0x8000 } else { 0x7fff }
        } else {
            r
        }
    }

    /// PASS y
    pub fn pass(&mut self, y: u16) -> u16 {
        let y = y as i32;
        self.nz(y);
        y as u16
    }
    /// y + 1
    pub fn inc(&mut self, y: u16) -> u16 {
        let y = y as i32;
        let r = y + 1;
        self.nz(r);
        if y == 0x7fff {
            self.astat |= VFLAG;
        } else if y == 0xffff {
            self.astat |= CFLAG;
        }
        r as u16
    }
    /// x + y + C
    pub fn addc(&mut self, x: u16, y: u16) -> u16 {
        let (x, y) = (x as i32, y as i32 + self.carry());
        let r = x + y;
        self.nzvc(x, y, r);
        r as u16
    }
    /// x + y
    pub fn add(&mut self, x: u16, y: u16) -> u16 {
        let (x, y) = (x as i32, y as i32);
        let r = x + y;
        self.nzvc(x, y, r);
        r as u16
    }
    /// NOT y
    pub fn not_y(&mut self, y: u16) -> u16 {
        let r = y as i32 ^ 0xffff;
        self.nz(r);
        r as u16
    }
    /// -y
    pub fn neg(&mut self, y: u16) -> u16 {
        let y = y as i32;
        let r = -y;
        self.nz(r);
        if y == 0x8000 {
            self.astat |= VFLAG;
        }
        if y == 0 {
            self.astat |= CFLAG;
        }
        r as u16
    }
    /// x - y + C - 1
    pub fn subc(&mut self, x: u16, y: u16) -> u16 {
        let (x, y) = (x as i32, y as i32);
        let r = x - y + self.carry() - 1;
        self.nzvc_sub(x, y, r);
        r as u16
    }
    /// x - y
    pub fn sub(&mut self, x: u16, y: u16) -> u16 {
        let (x, y) = (x as i32, y as i32);
        let r = x - y;
        self.nzvc_sub(x, y, r);
        r as u16
    }
    /// y - 1
    pub fn dec(&mut self, y: u16) -> u16 {
        let y = y as i32;
        let r = y - 1;
        self.nz(r);
        if y == 0x8000 {
            self.astat |= VFLAG;
        } else if y == 0 {
            self.astat |= CFLAG;
        }
        r as u16
    }
    /// y - x
    pub fn rsub(&mut self, x: u16, y: u16) -> u16 {
        let (x, y) = (x as i32, y as i32);
        let r = y - x;
        self.nzvc_sub(y, x, r);
        r as u16
    }
    /// y - x + C - 1
    pub fn rsubc(&mut self, x: u16, y: u16) -> u16 {
        let (x, y) = (x as i32, y as i32);
        let r = y - x + self.carry() - 1;
        self.nzvc_sub(y, x, r);
        r as u16
    }
    /// NOT x
    pub fn not_x(&mut self, x: u16) -> u16 {
        let r = x as i32 ^ 0xffff;
        self.nz(r);
        r as u16
    }
    pub fn and(&mut self, x: u16, y: u16) -> u16 {
        let r = (x & y) as i32;
        self.nz(r);
        r as u16
    }
    pub fn or(&mut self, x: u16, y: u16) -> u16 {
        let r = (x | y) as i32;
        self.nz(r);
        r as u16
    }
    pub fn xor(&mut self, x: u16, y: u16) -> u16 {
        let r = (x ^ y) as i32;
        self.nz(r);
        r as u16
    }
    /// ABS x
    pub fn abs(&mut self, x: u16) -> u16 {
        let x = x as i32;
        let r = if x & 0x8000 != 0 { -x } else { x };
        self.astat &= self.astat_clear;
        self.astat &= !SFLAG;
        if x == 0 {
            self.astat |= ZFLAG;
        }
        if x == 0x8000 {
            self.astat |= NFLAG | VFLAG;
        }
        if x & 0x8000 != 0 {
            self.astat |= SFLAG;
        }
        r as u16
    }

    /// DIVS y, x
    pub fn divs(&mut self, x: u16, y: u16) {
        let (x, y) = (x as u32, y as u32);
        let temp = x ^ y;
        self.astat = (self.astat & !QFLAG) | ((temp >> 10) as u16 & QFLAG);
        self.c.af = ((y << 1) | (self.c.ay0 as u32 >> 15)) as u16;
        self.c.ay0 = ((self.c.ay0 as u32) << 1 | (temp >> 15)) as u16;
    }

    /// DIVQ x
    pub fn divq(&mut self, x: u16) {
        let x = x as i32;
        let af = self.c.af as i32;
        let res = if self.astat & QFLAG != 0 { af + x } else { af - x };
        let temp = (res ^ x) as u32;
        self.astat = (self.astat & !QFLAG) | ((temp >> 10) as u16 & QFLAG);
        self.c.af = ((res << 1) as u32 | (self.c.ay0 as u32 >> 15)) as u16;
        self.c.ay0 = ((self.c.ay0 as u32) << 1 | ((!temp >> 15) & 1)) as u16;
    }

    // ----------------------------------------------------------------- MAC

    /// x * y with the operands signed (true) or unsigned, shifted left one
    /// in fractional mode (32-bit wraparound, as MAME).
    #[inline(always)]
    pub fn mul(&self, xs: bool, ys: bool, x: u16, y: u16) -> i32 {
        let x = if xs { x as i16 as i32 } else { x as i32 };
        let y = if ys { y as i16 as i32 } else { y as i32 };
        let shift = if self.mstat & MSTAT_INTEGER != 0 { 0 } else { 1 };
        x.wrapping_mul(y).wrapping_shl(shift)
    }

    pub fn mr(&self) -> i64 {
        self.c.mr as i64
    }

    /// The (RND) rounding of a product sum.
    pub fn rnd(res: i64, t: i32) -> i64 {
        let mut res = res.wrapping_add(0x8000);
        if t & 0xffff == 0x8000 {
            res &= !0x10000;
        }
        res
    }

    /// MR = res (sets MV).
    #[inline(always)]
    pub fn set_mr_res(&mut self, res: i64) {
        let t = (res >> 31) & 0x1ff;
        self.astat &= !MVFLAG;
        if t != 0 && t != 0x1ff {
            self.astat |= MVFLAG;
        }
        self.c.mr = res as u64;
    }

    /// MF = res
    #[inline(always)]
    pub fn set_mf_res(&mut self, res: i64) {
        self.c.mf = ((res as u32) >> 16) as u16;
    }

    /// IF MV SAT MR
    pub fn sat_mr(&mut self) {
        if self.astat & MVFLAG != 0 {
            if self.c.mr2() & 0x80 != 0 {
                self.c.set_mr(2, 0xffff);
                self.c.set_mr(1, 0x8000);
                self.c.set_mr(0, 0x0000);
            } else {
                self.c.set_mr(2, 0x0000);
                self.c.set_mr(1, 0x7fff);
                self.c.set_mr(0, 0xffff);
            }
        }
    }

    // ------------------------------------------------------------- shifter

    /// Shift function `f` (0-11: LSHIFT/ASHIFT/NORM, HI/LO, OR) of `x` by
    /// `sc`, into SR.
    #[inline(always)]
    pub fn shift(&mut self, f: u8, x: u16, sc: i8) {
        let (xs, xu) = (x as i16 as i32, x as i32);
        let sc = sc as i32;
        let res: u32 = match f {
            0 | 1 => {
                let x = xu << 16;
                if sc > 0 {
                    if sc < 32 { x.wrapping_shl(sc as u32) as u32 } else { 0 }
                } else if sc > -32 {
                    (x as u32) >> -sc
                } else {
                    0
                }
            }
            2 | 3 => {
                if sc > 0 {
                    if sc < 32 { xu.wrapping_shl(sc as u32) as u32 } else { 0 }
                } else if sc > -32 {
                    (xu >> -sc) as u32
                } else {
                    0
                }
            }
            4..=7 => {
                let x = if f < 6 { xs << 16 } else { xs };
                if sc > 0 {
                    if sc < 32 { x.wrapping_shl(sc as u32) as u32 } else { 0 }
                } else if sc > -32 {
                    (x >> -sc) as u32
                } else {
                    (x >> 31) as u32
                }
            }
            8 | 9 => {
                let x = xs << 16;
                if sc > 0 {
                    let x = (((x as u32) >> 1) | (((self.astat & CFLAG) as u32) << 28)) as i32;
                    x.wrapping_shr((sc - 1) as u32) as u32
                } else if sc > -32 {
                    x.wrapping_shl(-sc as u32) as u32
                } else {
                    0
                }
            }
            _ => {
                if sc > 0 {
                    if sc < 32 { (xu >> sc) as u32 } else { 0 }
                } else if sc > -32 {
                    xu.wrapping_shl(-sc as u32) as u32
                } else {
                    0
                }
            }
        };
        if f & 1 != 0 {
            self.c.sr |= res;
        } else {
            self.c.sr = res;
        }
    }

    fn exp_hi(&mut self, xs: i32) -> i32 {
        if xs < 0 {
            self.astat |= SSFLAG;
            (xs as u32).leading_ones() as i32 - 16 - 1
        } else {
            self.astat &= !SSFLAG;
            (xs as u32).leading_zeros() as i32 - 16 - 1
        }
    }

    /// SE = EXP x (HI)
    pub fn exp(&mut self, x: u16) {
        let r = self.exp_hi(x as i16 as i32);
        self.c.se = (-r) as u16;
    }

    /// SE = EXP x (HIX)
    pub fn exp_hix(&mut self, x: u16) {
        let xs = x as i16 as i32;
        if self.astat & VFLAG != 0 {
            self.c.se = 1;
            if xs < 0 {
                self.astat &= !SSFLAG;
            } else {
                self.astat |= SSFLAG;
            }
        } else {
            self.exp(x);
        }
    }

    /// SE = EXP x (LO)
    pub fn exp_lo(&mut self, x: u16) {
        if self.c.se as i16 == -15 {
            let xs = x as i16 as i32;
            let v = if self.astat & SSFLAG != 0 { !xs } else { xs };
            let r = ((v & 0xffff) as u32).leading_zeros() as i32 - 1;
            self.c.se = (-r) as u16;
        }
    }

    /// SB = EXPADJ x
    pub fn expadj(&mut self, x: u16) {
        let xs = x as i16 as i32;
        let v = if xs < 0 { !xs } else { xs };
        let r = (v as u32).leading_zeros() as i32 - 16 - 1;
        if r < -(self.c.sb as i16 as i32) {
            self.c.sb = (-r) as u16;
        }
    }

    /// The program ran on without reaching a yield point.
    #[cold]
    pub fn runaway(&self, pc: u32) -> ! {
        panic!("DCS: no yield after 200M blocks, at {pc:04X}")
    }

    /// The program reached an address the translation does not cover.
    #[cold]
    pub fn lost(&self, pc: u32) -> ! {
        panic!("DCS: no translation for program address {pc:04X}")
    }
}
