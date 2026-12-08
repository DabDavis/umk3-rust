#!/usr/bin/env python3
"""Translate the DCS sound program (ADSP-2105) to Rust: port/src/native/dcs_prog.rs.

Usage: adsp2rs.py [SND.bin] [OUT.rs]
  SND.bin: the decomp's build/umk3_snd.bin (tools/prep_snd.py), default
  $UMK3_DECOMP/build/umk3_snd.bin (UMK3_DECOMP defaults to ../umk3).

What is translated (the program loads itself this way, see dcs.rs):
  - ROM page 1, booted into internal program RAM 0000-03FF;
  - the overlay at program 0800 from bank 2 (0300h words), the code the
    main loop calls;
  - the init overlay at program 0800 from bank 0 + 800h (0200h words),
    called once from 001B before the bank 2 overlay replaces it. Its
    blocks are keyed 10800+ so the two overlays do not collide.

The output is one function, `run(s, pc) -> pc`: a loop over basic blocks
(`match pc`), each instruction written out as Rust on the `Dcs` state
(dcs.rs has the arithmetic). It returns at a yield point (the DAC wait
loops), or REBOOT when the program reboots the board.
Every instruction's semantics follow the decomp's rust/adsp2100 exec().
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from adsp2dis import dis, flow, bits, sext  # noqa: E402

INIT = 0x10000          # key offset of the init overlay's blocks
RESET = 0x0008          # page 1 starts here (vector 0: JUMP 0008)
IRQ2 = 0x0004
YIELDS = [0x0137, 0x013D]  # spins on I7 (the DAC position)
INIT_CALL = 0x001B      # CALL 0800 into the init overlay
JUMP_TABLE = (0x0313, 0x10)  # JUMP (I4) at 01DC: I4 = 0313 + command group < 10h

REG0_R = ["s.c.ax0", "s.c.ax1", "s.c.mx0", "s.c.mx1", "s.c.ay0", "s.c.ay1", "s.c.my0", "s.c.my1",
          "s.c.si", "s.c.se", "s.c.ar", "s.c.mr0()", "s.c.mr1()", "s.c.mr2()", "s.c.sr0()", "s.c.sr1()"]
REG0_W = ["s.c.ax0 = {v};", "s.c.ax1 = {v};", "s.c.mx0 = {v};", "s.c.mx1 = {v};", "s.c.ay0 = {v};",
          "s.c.ay1 = {v};", "s.c.my0 = {v};", "s.c.my1 = {v};", "s.c.si = {v};", "s.set_se({v});",
          "s.c.ar = {v};", "s.c.set_mr0({v});", "s.c.set_mr1({v});", "s.c.set_mr2({v});",
          "s.c.set_sr0({v});", "s.c.set_sr1({v});"]
ALU_X = ["s.c.ax0", "s.c.ax1", "s.c.ar", "s.c.mr0()", "s.c.mr1()", "s.c.mr2()", "s.c.sr0()", "s.c.sr1()"]
ALU_Y = ["s.c.ay0", "s.c.ay1", "s.c.af", "0"]
MAC_X = ["s.c.mx0", "s.c.mx1", "s.c.ar", "s.c.mr0()", "s.c.mr1()", "s.c.mr2()", "s.c.sr0()", "s.c.sr1()"]
MAC_Y = ["s.c.my0", "s.c.my1", "s.c.mf", "0"]
SHF_X = ["s.c.si", "s.c.si", "s.c.ar", "s.c.mr0()", "s.c.mr1()", "s.c.mr2()", "s.c.sr0()", "s.c.sr1()"]
DUAL_DX = ["ax0", "ax1", "mx0", "mx1"]
DUAL_PY = ["ay0", "ay1", "my0", "my1"]


class Insn:
    """One translated instruction: Rust lines, and whether it ends a block
    (it sets `next`)."""

    def __init__(self):
        self.lines = []
        self.ends = False

    def add(self, s):
        self.lines.append(s)


def reg_read(group, r):
    if group == 0:
        return REG0_R[r]
    if group in (1, 2):
        n = (r & 3) + (4 if group == 2 else 0)
        return [f"s.i[{n}]", f"(s.m[{n}] as u16)", f"s.l[{n}]", "0"][r >> 2]
    return {0: "s.astat", 1: "s.mstat", 2: "s.sstat()", 3: "s.imask", 4: "s.icntl", 5: "s.cntr",
            6: "s.c.sb", 7: "(s.px as u16)", 0xf: "(s.pc_pop() as u16)"}.get(r, "0")


def reg_write(ins, group, r, v):
    """Emit a register write of u16 expression v."""
    if group == 0:
        ins.add(REG0_W[r].format(v=v))
        return
    if group in (1, 2):
        n = (r & 3) + (4 if group == 2 else 0)
        k = r >> 2
        if k < 3:
            ins.add([f"s.set_i({n}, {v});", f"s.set_m({n}, {v});", f"s.set_l({n}, {v});"][k])
        return
    if r == 0:
        ins.add(f"s.set_astat({v});")
    elif r == 1:
        ins.add(f"s.set_mstat({v});")
    elif r in (3, 4, 0xc):
        f = {3: "set_imask", 4: "set_icntl", 0xc: "set_ifc"}[r]
        ins.add(f"s.{f}({v}, &mut next);")
        ins.ends = True
    elif r == 5:
        ins.add(f"s.set_cntr({v});")
    elif r == 6:
        ins.add(f"s.set_sb({v});")
    elif r == 7:
        ins.add(f"s.px = {v} as u8;")
    elif r in (9, 0xb):
        ins.add(f"s.set_tx({1 if r == 0xb else 0}, {v});")
    elif r == 0xd:
        ins.add(f"s.cntr = {v} & 0x3fff;")
    elif r == 0xf:
        ins.add(f"s.pc_push({v} as u32 & 0x3fff);")
        ins.ends = True


ALU_FN = ["pass(y)", "inc(y)", "addc(x, y)", "add(x, y)", "not_y(y)", "neg(y)", "subc(x, y)", "sub(x, y)",
          "dec(y)", "rsub(x, y)", "rsubc(x, y)", "not_x(x)", "and(x, y)", "or(x, y)", "xor(x, y)", "abs(x)"]


def alu(ins, op, dest):
    x, y, f = ALU_X[bits(op, 8, 3)], ALU_Y[bits(op, 11, 2)], bits(op, 13, 4)
    call = ALU_FN[f]
    args = []
    if "x" in call.split("(")[1]:
        args.append(f"let x = {x};")
    if "y" in call.split("(")[1]:
        args.append(f"let y = {y};")
    if dest == "ar":
        ins.add("{ " + " ".join(args) + f" let r = s.{call}; s.c.ar = s.sat(r); }}")
    else:
        ins.add("{ " + " ".join(args) + f" s.c.af = s.{call}; }}")


def mac(ins, op, dest):
    f = bits(op, 13, 4)
    if f == 0:
        return
    x, y = MAC_X[bits(op, 8, 3)], MAC_Y[bits(op, 11, 2)]
    if f in (1, 2, 3, 4, 8, 12):
        xs, ys = "true", "true"
    elif f in (5, 9, 13):
        xs, ys = "true", "false"
    elif f in (6, 10, 14):
        xs, ys = "false", "true"
    else:
        xs, ys = "false", "false"
    if f in (1, 4, 5, 6, 7):
        res = "t as i64"
    elif f in (2, 8, 9, 10, 11):
        res = "s.mr().wrapping_add(t as i64)"
    else:
        res = "s.mr().wrapping_sub(t as i64)"
    if f in (1, 2, 3):
        res = f"Dcs::rnd({res}, t)"
    setter = "set_mr_res" if dest == "mr" else "set_mf_res"
    ins.add(f"{{ let t = s.mul({xs}, {ys}, {x}, {y}); let r = {res}; s.{setter}(r); }}")


def compute(ins, op):
    k = bits(op, 17, 2)
    if k == 0:
        mac(ins, op, "mr")
    elif k == 1:
        alu(ins, op, "ar")
    elif k == 2:
        mac(ins, op, "mf")
    else:
        alu(ins, op, "af")


def shift(ins, op, imm):
    f = bits(op, 11, 4)
    x = SHF_X[bits(op, 8, 3)]
    if f < 12:
        sc = f"{sext(op & 0xff, 8)}" if imm else "s.c.se as i8"
        ins.add(f"{{ let x = {x}; s.shift({f}, x, {sc}); }}")
    elif imm:
        return
    else:
        fn = ["exp", "exp_hix", "exp_lo", "expadj"][f - 12]
        ins.add(f"{{ let x = {x}; s.{fn}(x); }}")


def dag1(op):
    return f"s.dag1({bits(op, 2, 2)}, {bits(op, 0, 2)})"


def dag2(op):
    return f"s.dag({4 + bits(op, 2, 2)}, {4 + bits(op, 0, 2)})"


def pm_read(op):
    return f"s.pm_read({4 + bits(op, 2, 2)}, {4 + bits(op, 0, 2)})"


def pm_write(op, v):
    return f"s.pm_write({4 + bits(op, 2, 2)}, {4 + bits(op, 0, 2)}, {v});"


def cond_wrap(ins, c, body):
    """Wrap the lines `body` added to ins in `if s.cond(c)`."""
    if c == 15:
        return
    lines = ins.lines[body:]
    del ins.lines[body:]
    ins.add(f"if s.cond({c}) {{")
    for l in lines:
        ins.add("    " + l)
    ins.add("}")


def translate(op, a, key):
    """Rust for the instruction `op` at program address `a`; `key(t)` maps a
    program address to its block key."""
    ins = Insn()
    g = bits(op, 16, 8)
    c = op & 15
    if g in (0, 1, 8):
        pass
    elif g == 2:
        if op & 0x8000:
            ins.add(f"s.lost({a:#06x}); // IDLE")
        else:
            start = len(ins.lines)
            for n, (t, cl) in enumerate(((4, 5), (6, 7), (8, 9), (10, 11))):
                if op >> cl & 1:
                    ins.add(f"s.flags[{n}] = 0;")
                if op >> t & 1:
                    ins.add(f"s.flags[{n}] ^= 1;")
            cond_wrap(ins, c, start)
    elif g == 3:
        # FLAG_IN is not connected (reads 0)
        if not op & 2:
            if op & 1:
                ins.add("s.pc_push(next);")
            ins.add(f"next = {key(bits(op, 4, 12) | bits(op, 2, 2) << 12):#x};")
        ins.ends = True
    elif g == 4:
        if op & 0x10:
            ins.add("s.pc_pop();")
        if op & 0x08:
            ins.add("s.loop_pop();")
        if op & 0x04:
            ins.add("s.cntr_pop();")
        if op & 0x02:
            if op & 0x01:
                ins.add("s.stat_pop(); s.check_irqs(&mut next);")
            else:
                ins.add("s.stat_push();")
        ins.ends = True
    elif g == 5:
        ins.add("s.sat_mr();")
    elif g == 6:
        ins.add(f"{{ let (x, y) = ({ALU_X[bits(op, 8, 3)]}, {ALU_Y[bits(op, 11, 2)]}); s.divs(x, y); }}")
    elif g == 7:
        ins.add(f"{{ let x = {ALU_X[bits(op, 8, 3)]}; s.divq(x); }}")
    elif g == 9:
        t = bits(op, 2, 3)
        ins.add(f"s.dag({t}, {(t & 4) | (op & 3)});")
    elif g == 0x0a:
        start = len(ins.lines)
        ins.add("next = s.pc_pop();")
        if op & 0x10:
            ins.add("s.stat_pop(); s.check_irqs(&mut next);")
        cond_wrap(ins, c, start)
        ins.ends = True
    elif g == 0x0b:
        start = len(ins.lines)
        if op & 0x10:
            ins.add("s.pc_push(next);")
        ins.add(f"next = s.i[{4 + bits(op, 6, 2)}] as u32{' | INIT' if key(0x800) & INIT else ''};")
        cond_wrap(ins, c, start)
        ins.ends = True
    elif g == 0x0c:
        st, cl = 0, 0
        for flag, en, on in ((0x40, 3, 2), (0x10, 13, 12), (0x20, 15, 14), (0x01, 5, 4), (0x02, 7, 6),
                             (0x04, 9, 8), (0x08, 11, 10)):
            if op >> en & 1:
                if op >> on & 1:
                    st |= flag
                else:
                    cl |= flag
        ins.add(f"s.mode({st:#04x}, {cl:#04x});")
    elif g == 0x0d:
        ins.add(f"let v = {reg_read(bits(op, 8, 2), bits(op, 0, 4))};")
        reg_write(ins, bits(op, 10, 2), bits(op, 4, 4), "v")
        ins.lines = ["{ " + " ".join(ins.lines) + " }"]
    elif g == 0x0e:
        start = len(ins.lines)
        shift(ins, op, False)
        cond_wrap(ins, c, start)
    elif g == 0x0f:
        shift(ins, op, True)
    elif g == 0x10:
        shift(ins, op, False)
        ins.add(f"{{ let v = {REG0_R[bits(op, 0, 4)]}; {REG0_W[bits(op, 4, 4)].format(v='v')} }}")
    elif g in (0x11, 0x12, 0x13):
        r = bits(op, 4, 4)
        if op & 0x8000:
            v = REG0_R[r]
            if g == 0x11:
                ins.add(f"{{ let v = {v}; {pm_write(op, 'v')} }}")
            else:
                ins.add(f"{{ let v = {v}; let a = {dag1(op) if g == 0x12 else dag2(op)}; s.write_dm(a, v); }}")
            shift(ins, op, False)
        else:
            shift(ins, op, False)
            rd = pm_read(op) if g == 0x11 else f"{{ let a = {dag1(op) if g == 0x12 else dag2(op)}; s.read_dm(a) }}"
            ins.add(f"{{ let v = {rd}; {REG0_W[r].format(v='v')} }}")
    elif 0x14 <= g <= 0x17:
        ins.add(f"s.do_loop({key(bits(op, 4, 14)):#x}, {c}, next);")
        ins.ends = True
    elif 0x18 <= g <= 0x1b:
        t = bits(op, 4, 14)
        if t == a:
            ins.add(f"s.lost({a:#06x}); // jump to itself")
        start = len(ins.lines)
        ins.add(f"next = {key(t):#x};")
        cond_wrap(ins, c, start)
        ins.ends = True
    elif 0x1c <= g <= 0x1f:
        t = bits(op, 4, 14)
        k = key(t)
        if a == INIT_CALL:
            k = t | INIT
        start = len(ins.lines)
        ins.add("s.pc_push(next);")
        ins.add(f"next = {k:#x};")
        cond_wrap(ins, c, start)
        ins.ends = True
    elif 0x20 <= g <= 0x27:
        start = len(ins.lines)
        k = (g >> 1) & 3
        if k in (0, 2):
            mac(ins, op, "mr" if k == 0 else "mf")
        else:
            alu(ins, op, "ar" if k == 1 else "af")
        cond_wrap(ins, c, start)
    elif 0x28 <= g <= 0x2f:
        ins.add(f"let t = {REG0_R[bits(op, 0, 4)]};")
        compute(ins, op)
        ins.add(REG0_W[bits(op, 4, 4)].format(v="t"))
        ins.lines = ["{ " + " ".join(ins.lines) + " }"]
    elif 0x30 <= g <= 0x3f:
        v = bits(op, 4, 14)
        if (g >> 2) & 3 == 0:
            v = sext(v, 14) & 0xffff
        reg_write(ins, (g >> 2) & 3, bits(op, 0, 4), f"{v:#06x}")
    elif 0x40 <= g <= 0x4f:
        reg_write(ins, 0, bits(op, 0, 4), f"{bits(op, 4, 16):#06x}")
    elif 0x50 <= g <= 0x7f:
        r = bits(op, 4, 4)
        write = (g & 0x08) != 0
        if g < 0x60:
            if write:
                ins.add(f"{{ let v = {REG0_R[r]}; {pm_write(op, 'v')} }}")
                compute(ins, op)
            else:
                compute(ins, op)
                ins.add(f"{{ let v = {pm_read(op)}; {REG0_W[r].format(v='v')} }}")
        else:
            da = dag1(op) if g < 0x70 else dag2(op)
            if write:
                ins.add(f"{{ let v = {REG0_R[r]}; let a = {da}; s.write_dm(a, v); }}")
                compute(ins, op)
            else:
                compute(ins, op)
                ins.add(f"{{ let a = {da}; let v = s.read_dm(a); {REG0_W[r].format(v='v')} }}")
    elif 0x80 <= g <= 0x8f:
        ins.add(f"let v = s.read_dm({bits(op, 4, 14):#06x});")
        reg_write(ins, bits(op, 18, 2), bits(op, 0, 4), "v")
        ins.lines = ["{ " + " ".join(ins.lines) + " }"]
    elif 0x90 <= g <= 0x9f:
        ins.add(f"{{ let v = {reg_read(bits(op, 18, 2), bits(op, 0, 4))}; s.write_dm({bits(op, 4, 14):#06x}, v); }}")
    elif 0xa0 <= g <= 0xaf:
        ins.add(f"{{ let a = {dag1(op)}; s.write_dm(a, {bits(op, 4, 16):#06x}); }}")
    elif 0xb0 <= g <= 0xbf:
        ins.add(f"{{ let a = {dag2(op)}; s.write_dm(a, {bits(op, 4, 16):#06x}); }}")
    else:
        if op & 0x20000:
            alu(ins, op, "ar")
        else:
            mac(ins, op, "mr")
        ins.add(f"{{ let a = {dag1(op)}; let d = s.read_dm(a); let p = {pm_read(op >> 4)}; "
                f"s.c.{DUAL_DX[bits(op, 18, 2)]} = d; s.c.{DUAL_PY[bits(op, 20, 2)]} = p; }}")
    return ins


def main():
    decomp = os.environ.get("UMK3_DECOMP", os.path.join(os.path.dirname(__file__), "..", "..", "umk3"))
    snd = sys.argv[1] if len(sys.argv) > 1 else os.path.join(decomp, "build", "umk3_snd.bin")
    out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(__file__), "..", "port", "src", "native", "dcs_prog.rs")
    rom = open(snd, "rb").read()

    def boot_page(p):
        src = rom[p * 0x1000:(p + 1) * 0x1000]
        n = (src[3] + 1) * 8
        return [src[4 * k] << 16 | src[4 * k + 1] << 8 | src[4 * k + 2] for k in range(n)]

    def overlay(bank, off, n):
        b = bank * 0x1000 + off
        return [rom[b + 4 * k] << 16 | rom[b + 4 * k + 1] << 8 | rom[b + 4 * k + 2] for k in range(n)]

    main_pm = {}
    for a, w in enumerate(boot_page(1)):
        main_pm[a] = w
    for k, w in enumerate(overlay(2, 0, 0x300)):
        main_pm[0x800 + k] = w
    init_pm = {0x800 + k: w for k, w in enumerate(overlay(0, 0x800, 0x200))}

    def word(key):
        return init_pm[key & 0xffff] if key & INIT else main_pm[key]

    def keyer(src):
        """Block keys for targets of an instruction at key `src`."""
        if src & INIT:
            return lambda t: t | INIT if t >= 0x800 else t
        return lambda t: t

    # Reachability over keys, collecting leaders.
    roots = [RESET, IRQ2] + [JUMP_TABLE[0] + k for k in range(JUMP_TABLE[1])]
    seen, leaders, do_ends = set(), set(roots) | set(YIELDS), set()
    todo = list(roots)
    while todo:
        k = todo.pop()
        while k not in seen:
            seen.add(k)
            op = word(k)
            key = keyer(k)
            f = flow(op)
            ends = False
            if f:
                kind, t, c = f
                if kind in ("jump", "call", "fjump", "fcall", "do"):
                    tk = key(t)
                    if kind == "call" and (k & 0xffff) == INIT_CALL and not k & INIT:
                        tk = t | INIT
                    if kind == "fjump" or kind == "fcall":
                        if op & 2:  # IF FLAG_IN: never taken
                            tk = None
                    if tk is not None:
                        todo.append(tk)
                        leaders.add(tk)
                    if kind == "do":
                        do_ends.add(tk)
                        leaders.add(tk + 1)
                        todo.append(tk + 1)
                ends = True
                if kind in ("jump", "ijump", "ret", "rti", "fjump") and not c and not (kind == "fjump" and op & 2):
                    leaders.add(k + 1)
                    break
            ins = translate(op, k & 0xffff, key)
            if ins.ends:
                ends = True
            if ends:
                leaders.add(k + 1)
            k += 1
    for e in do_ends:
        leaders.add(e + 1)

    # Blocks: from each reached leader to the next leader or a block end.
    blocks = []
    for start in sorted(l for l in leaders if l in seen):
        k = start
        lines = [f"// {start & 0xffff:04X}{' (init overlay)' if start & INIT else ''}"]
        while True:
            op = word(k)
            key = keyer(k)
            ins = translate(op, k & 0xffff, key)
            is_end = k in do_ends
            lines.append(f"// {k & 0xffff:04X}: {dis(op)}")
            needs_next = ins.ends or is_end
            if needs_next:
                if is_end:
                    lines.append(f"let mut next: u32 = if s.loop_addr == {k:#x} {{ s.loop_end({k + 1:#x}) }} else {{ {k + 1:#x} }};")
                else:
                    lines.append(f"let mut next: u32 = {k + 1:#x};")
            lines.extend(ins.lines)
            if needs_next:
                lines.append("pc = next;")
                break
            k += 1
            if k in leaders or k not in seen:
                lines.append(f"pc = {k:#x};")
                break
        blocks.append((start, lines))

    o = []
    o.append("// Generated by tools/adsp2rs.py from the DCS sound program (ROM page 1, overlays")
    o.append("// from banks 0 and 2). Each instruction as the decomp's ADSP-2105 interpreter")
    o.append("// executes it; see dcs.rs. Regenerate rather than edit.")
    o.append("#![allow(unused_mut, unused_assignments, unused_parens, clippy::all)]")
    o.append("")
    o.append("use super::dcs::Dcs;")
    o.append("")
    o.append("/// Key offset of the init overlay's blocks (program 0800+ from bank 0).")
    o.append(f"pub const INIT: u32 = {INIT:#x};")
    o.append(f"pub const RESET: u32 = {RESET:#06x};")
    o.append("/// Returned when the program reboots the board (SYSCONTROL bit 9).")
    o.append("pub const REBOOT: u32 = 0xffff_ffff;")
    o.append(f"/// The DAC wait loops: `run` returns on arriving at one.")
    o.append(f"pub const YIELDS: [u32; {len(YIELDS)}] = [{', '.join(f'{y:#06x}' for y in YIELDS)}];")
    o.append("")
    o.append("/// Blocks after which a run that has not yielded is given up.")
    o.append("const RUNAWAY: u64 = 200_000_000;")
    o.append("")
    o.append("/// Run from `pc` to the next yield point; returns it.")
    o.append("pub fn run(s: &mut Dcs, mut pc: u32) -> u32 {")
    o.append("    let mut first = true;")
    o.append("    let mut blocks = 0u64;")
    o.append("    loop {")
    o.append("        blocks += 1;")
    o.append("        if blocks > RUNAWAY {")
    o.append("            s.runaway(pc);")
    o.append("        }")
    o.append("        if !first && YIELDS.contains(&pc) {")
    o.append("            return pc;")
    o.append("        }")
    o.append("        if s.reboot {")
    o.append("            return REBOOT;")
    o.append("        }")
    o.append("        first = false;")
    o.append("        match pc {")
    for start, lines in blocks:
        o.append(f"            {start:#x} => {{")
        for l in lines:
            o.append("                " + l)
        o.append("            }")
    o.append("            _ => s.lost(pc),")
    o.append("        }")
    o.append("    }")
    o.append("}")
    with open(out, "w") as f:
        f.write("\n".join(o) + "\n")
    n_ins = len(seen)
    print(f"{n_ins} instructions, {len(blocks)} blocks, {len(do_ends)} loop ends -> {out}", file=sys.stderr)


if __name__ == "__main__":
    main()
