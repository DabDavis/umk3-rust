#!/usr/bin/env python3
"""ADSP-2105 instruction decoder (the DCS sound CPU), shared by adsp2rs.py.

decode(op) -> Insn with a text form and the facts the translator needs
(control flow, register reads/writes are emitted by adsp2rs itself).
Encodings follow the decomp's rust/adsp2100 interpreter (a port of MAME's
ADSP-21xx core).

Usage: adsp2dis.py PM.bin [START END]   (PM.bin: 24-bit big-endian words)
"""
import sys

REG0 = ["AX0", "AX1", "MX0", "MX1", "AY0", "AY1", "MY0", "MY1",
        "SI", "SE", "AR", "MR0", "MR1", "MR2", "SR0", "SR1"]
REG1 = ["I0", "I1", "I2", "I3", "M0", "M1", "M2", "M3", "L0", "L1", "L2", "L3", "?", "?", "?", "?"]
REG2 = ["I4", "I5", "I6", "I7", "M4", "M5", "M6", "M7", "L4", "L5", "L6", "L7", "?", "?", "?", "?"]
REG3 = ["ASTAT", "MSTAT", "SSTAT", "IMASK", "ICNTL", "CNTR", "SB", "PX",
        "RX0", "TX0", "RX1", "TX1", "IFC", "OWRCNTR", "?", "TOPPCSTACK"]
REGS = [REG0, REG1, REG2, REG3]
COND = ["EQ", "NE", "GT", "LE", "LT", "GE", "AV", "NOT AV",
        "AC", "NOT AC", "NEG", "POS", "MV", "NOT MV", "NOT CE", ""]
ALU_X = ["AX0", "AX1", "AR", "MR0", "MR1", "MR2", "SR0", "SR1"]
ALU_Y = ["AY0", "AY1", "AF", "0"]
MAC_X = ["MX0", "MX1", "AR", "MR0", "MR1", "MR2", "SR0", "SR1"]
MAC_Y = ["MY0", "MY1", "MF", "0"]
SHF_X = ["SI", "SI", "AR", "MR0", "MR1", "MR2", "SR0", "SR1"]
DUAL_DX = ["AX0", "AX1", "MX0", "MX1"]
DUAL_PY = ["AY0", "AY1", "MY0", "MY1"]


def bits(op, s, n):
    return (op >> s) & ((1 << n) - 1)


def sext(v, n):
    v &= (1 << n) - 1
    return v - (1 << n) if v >> (n - 1) else v


def alu_text(op):
    x, y, f = ALU_X[bits(op, 8, 3)], ALU_Y[bits(op, 11, 2)], bits(op, 13, 4)
    return ["{y}", "{y} + 1", "{x} + {y} + C", "{x} + {y}", "NOT {y}", "-{y}", "{x} - {y} + C - 1", "{x} - {y}",
            "{y} - 1", "{y} - {x}", "{y} - {x} + C - 1", "NOT {x}", "{x} AND {y}", "{x} OR {y}", "{x} XOR {y}",
            "ABS {x}"][f].format(x=x, y=y)


def mac_text(op):
    x, y, f = MAC_X[bits(op, 8, 3)], MAC_Y[bits(op, 11, 2)], bits(op, 13, 4)
    if f == 0:
        return None
    mode = {1: "(RND)", 2: "(RND)", 3: "(RND)", 4: "(SS)", 5: "(SU)", 6: "(US)", 7: "(UU)",
            8: "(SS)", 9: "(SU)", 10: "(US)", 11: "(UU)", 12: "(SS)", 13: "(SU)", 14: "(US)", 15: "(UU)"}[f]
    if f in (1, 4, 5, 6, 7):
        return f"{x} * {y} {mode}"
    if f in (2, 8, 9, 10, 11):
        return f"MR + {x} * {y} {mode}"
    return f"MR - {x} * {y} {mode}"


def compute_text(op):
    """ALU/MAC part of a multifunction instruction (bits 17-18)."""
    k = bits(op, 17, 2)
    if k in (0, 2):
        t = mac_text(op)
        return None if t is None else ("MR = " if k == 0 else "MF = ") + t
    return ("AR = " if k == 1 else "AF = ") + alu_text(op)


def shift_text(op, imm):
    x, f = SHF_X[bits(op, 8, 3)], bits(op, 11, 4)
    by = f"BY {sext(op & 0xff, 8)}" if imm else ""
    o = " (OR)" if f & 1 and f < 12 else ""
    hl = "HI" if f in (0, 1, 4, 5, 8, 9) else "LO"
    if f < 4:
        return f"SR = {'SR OR ' if f & 1 else ''}LSHIFT {x} {by} ({hl})"
    if f < 8:
        return f"SR = {'SR OR ' if f & 1 else ''}ASHIFT {x} {by} ({hl})"
    if f < 12:
        return f"SR = {'SR OR ' if f & 1 else ''}NORM {x} ({hl})"
    return ["SE = EXP {x} (HI)", "SE = EXP {x} (HIX)", "SE = EXP {x} (LO)", "SB = EXPADJ {x}"][f - 12].format(x=x)


def dag1(op):
    return f"I{bits(op, 2, 2)},M{bits(op, 0, 2)}"


def dag2(op):
    return f"I{4 + bits(op, 2, 2)},M{4 + bits(op, 0, 2)}"


def cond(op):
    c = COND[op & 15]
    return f"IF {c} " if c else ""


def dis(op):
    """Text of one instruction."""
    g = bits(op, 16, 8)
    if g in (0, 1, 8):
        return "NOP"
    if g == 2:
        if op & 0x8000:
            return "IDLE"
        parts = []
        for name, t, c in (("FLAG_OUT", 4, 5), ("FL0", 6, 7), ("FL1", 8, 9), ("FL2", 10, 11)):
            if op >> c & 1:
                parts.append(f"RESET {name}")
            if op >> t & 1:
                parts.append(f"TOGGLE {name}")
        return cond(op) + ", ".join(parts)
    if g == 3:
        a = bits(op, 4, 12) | bits(op, 2, 2) << 12
        return f"IF {'FLAG_IN' if op & 2 else 'NOT FLAG_IN'} {'CALL' if op & 1 else 'JUMP'} ${a:04X}"
    if g == 4:
        p = []
        if op & 0x10: p.append("POP PC")
        if op & 0x08: p.append("POP LOOP")
        if op & 0x04: p.append("POP CNTR")
        if op & 0x02: p.append("POP STS" if op & 1 else "PUSH STS")
        return ", ".join(p) or "NOP"
    if g == 5:
        return "IF MV SAT MR"
    if g == 6:
        return f"DIVS {ALU_Y[bits(op, 11, 2)]}, {ALU_X[bits(op, 8, 3)]}"
    if g == 7:
        return f"DIVQ {ALU_X[bits(op, 8, 3)]}"
    if g == 9:
        t = bits(op, 2, 3)
        return f"MODIFY (I{t},M{(t & 4) | (op & 3)})"
    if g == 0x0a:
        return cond(op) + ("RTI" if op & 0x10 else "RTS")
    if g == 0x0b:
        return cond(op) + ("CALL" if op & 0x10 else "JUMP") + f" (I{4 + bits(op, 6, 2)})"
    if g == 0x0c:
        p = []
        for name, en, on in (("G_MODE", 3, 2), ("M_MODE", 13, 12), ("TIMER", 15, 14), ("SEC_REG", 5, 4),
                             ("BIT_REV", 7, 6), ("AV_LATCH", 9, 8), ("AR_SAT", 11, 10)):
            if op >> en & 1:
                p.append(("ENA " if op >> on & 1 else "DIS ") + name)
        return ", ".join(p) or "NOP"
    if g == 0x0d:
        return f"{REGS[bits(op, 10, 2)][bits(op, 4, 4)]} = {REGS[bits(op, 8, 2)][bits(op, 0, 4)]}"
    if g == 0x0e:
        return cond(op) + shift_text(op, False)
    if g == 0x0f:
        return shift_text(op, True)
    if g == 0x10:
        return f"{shift_text(op, False)}, {REG0[bits(op, 4, 4)]} = {REG0[bits(op, 0, 4)]}"
    if g in (0x11, 0x12, 0x13):
        mem = {0x11: f"PM({dag2(op)})", 0x12: f"DM({dag1(op)})", 0x13: f"DM({dag2(op)})"}[g]
        r = REG0[bits(op, 4, 4)]
        mv = f"{mem} = {r}" if op & 0x8000 else f"{r} = {mem}"
        return f"{shift_text(op, False)}, {mv}"
    if 0x14 <= g <= 0x17:
        return f"DO ${bits(op, 4, 14):04X} UNTIL {COND[op & 15] or 'FOREVER'}"
    if 0x18 <= g <= 0x1b:
        return cond(op) + f"JUMP ${bits(op, 4, 14):04X}"
    if 0x1c <= g <= 0x1f:
        return cond(op) + f"CALL ${bits(op, 4, 14):04X}"
    if 0x20 <= g <= 0x27:
        k = (g >> 1) & 3
        if k in (0, 2):
            t = mac_text(op)
            return cond(op) + ((("MR = " if k == 0 else "MF = ") + t) if t else "NOP")
        return cond(op) + ("AR = " if k == 1 else "AF = ") + alu_text(op)
    if 0x28 <= g <= 0x2f:
        c = compute_text(op)
        return (c + ", " if c else "") + f"{REG0[bits(op, 4, 4)]} = {REG0[bits(op, 0, 4)]}"
    if 0x30 <= g <= 0x3f:
        return f"{REGS[(g >> 2) & 3][bits(op, 0, 4)]} = ${bits(op, 4, 14):04X}"
    if 0x40 <= g <= 0x4f:
        return f"{REG0[bits(op, 0, 4)]} = ${bits(op, 4, 16):04X}"
    if 0x50 <= g <= 0x7f:
        c = compute_text(op)
        r = REG0[bits(op, 4, 4)]
        mem = f"PM({dag2(op)})" if g < 0x60 else (f"DM({dag1(op)})" if g < 0x70 else f"DM({dag2(op)})")
        write = (g & 0x08) != 0
        mv = f"{mem} = {r}" if write else f"{r} = {mem}"
        return (c + ", " if c else "") + mv
    if 0x80 <= g <= 0x8f:
        return f"{REGS[bits(op, 18, 2)][bits(op, 0, 4)]} = DM(${bits(op, 4, 14):04X})"
    if 0x90 <= g <= 0x9f:
        return f"DM(${bits(op, 4, 14):04X}) = {REGS[bits(op, 18, 2)][bits(op, 0, 4)]}"
    if 0xa0 <= g <= 0xaf:
        return f"DM({dag1(op)}) = ${bits(op, 4, 16):04X}"
    if 0xb0 <= g <= 0xbf:
        return f"DM({dag2(op)}) = ${bits(op, 4, 16):04X}"
    c = ("AR = " + alu_text(op)) if op & 0x20000 else (lambda t: "MR = " + t if t else None)(mac_text(op))
    return (c + ", " if c else "") + \
        f"{DUAL_DX[bits(op, 18, 2)]} = DM({dag1(op)}), {DUAL_PY[bits(op, 20, 2)]} = PM({dag2(op >> 4)})"


def flow(op):
    """(kind, target, conditional) for control flow, else None.
    kinds: jump call ret rti ijump icall do idle fjump fcall"""
    g = bits(op, 16, 8)
    c = (op & 15) != 15
    if g == 2 and op & 0x8000:
        return ("idle", None, False)
    if g == 3:
        return ("fcall" if op & 1 else "fjump", bits(op, 4, 12) | bits(op, 2, 2) << 12, True)
    if g == 0x0a:
        return ("rti" if op & 0x10 else "ret", None, c)
    if g == 0x0b:
        return ("icall" if op & 0x10 else "ijump", 4 + bits(op, 6, 2), c)
    if 0x14 <= g <= 0x17:
        return ("do", bits(op, 4, 14), False)
    if 0x18 <= g <= 0x1b:
        return ("jump", bits(op, 4, 14), c)
    if 0x1c <= g <= 0x1f:
        return ("call", bits(op, 4, 14), c)
    return None


def load_pm(path):
    b = open(path, "rb").read()
    return [b[i] << 16 | b[i + 1] << 8 | b[i + 2] for i in range(0, len(b), 3)]


def main():
    pm = load_pm(sys.argv[1])
    s = int(sys.argv[2], 16) if len(sys.argv) > 2 else 0
    e = int(sys.argv[3], 16) if len(sys.argv) > 3 else len(pm)
    for a in range(s, e):
        print(f"{a:04X}: {pm[a]:06X}  {dis(pm[a])}")


if __name__ == "__main__":
    main()
