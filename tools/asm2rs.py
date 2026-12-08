#!/usr/bin/env python3
# asm2rs.py MODULE NAME...: draft Rust rewrites of decomp functions, from the decomp's
# build/umk3_l12.asm and build/umk3_l12.flow.asm (UMK3_DECOMP, default ../umk3).
# Output: "//> MODULE" sections; "//@ ADDR name" lines are the entries to register in FUNCS.
# Blocks = function start + loc_ labels. A label referenced from outside the function
# (process_sleep resume, pstk return, ...) is an entry: pub fn NAME_b/_c.., registered.
# Untranslated instructions are emitted as `unimplemented!("XXX ...")` (grep XXX).
import sys, re, glob
import os
_here = os.path.dirname(os.path.abspath(__file__))
D = os.environ.get('UMK3_DECOMP', os.path.join(_here, '..', '..', 'umk3'))
B = os.path.join(D, 'build') + '/'
P = os.path.join(_here, '..', 'port', 'src', 'funcs') + '/'

raw = {}
for l in open(B + 'umk3_l12.asm'):
    m = re.match(r'^([0-9A-F]{8}): ((?:[0-9A-F]{4} )+)\s+(\S+)\s*(.*)$', l.rstrip())
    if m:
        raw[int(m.group(1), 16)] = (len(m.group(2).split()), m.group(3), m.group(4).strip())

# flow.asm: labels, refs, instruction order
lines = []  # (kind, ...)
for l in open(B + 'umk3_l12.flow.asm'):
    l = l.rstrip()
    m = re.match(r'^([A-Za-z_0-9?]+):\s*(?:;\s*refs:\s*(.*))?$', l)
    if m:
        lines.append(('L', m.group(1), m.group(2) or ''))
        continue
    m = re.match(r'^([0-9A-F]{8}):\s+(.*)$', l)
    if m and ' DW ' not in l and not m.group(2).startswith('DW'):
        lines.append(('I', int(m.group(1), 16), m.group(2).split(';')[0].strip(), m.group(2)))
# ASM2RS_ENTRIES=ADDR,..: make these addresses entries too (return addresses the native
# trampoline reaches, e.g. after a call into the main loop or a sleeping function).
_force = {int(x, 16) for x in os.environ.get('ASM2RS_ENTRIES', '').replace(',', ' ').split()}
# The instruction after an EXGPC (a register-linkage call: the callee returns with EXGPC
# to it) starts a block, which becomes an entry.
_prev = None
for x in lines:
    if x[0] == 'I':
        if _prev is not None and _prev[0] == 'I' and re.match(r'EXGPC\b', _prev[2]):
            _force.add(x[1])
    _prev = x
if _force:
    _l2 = []
    for x in lines:
        if x[0] == 'I' and x[1] in _force and not (_l2 and _l2[-1][0] == 'L'):
            _l2.append(('L', f'loc_{x[1]:08X}', '...'))
        elif x[0] == 'I' and x[1] in _force and _l2 and _l2[-1][0] == 'L':
            _l2[-1] = ('L', _l2[-1][1], _l2[-1][2] + ' ...')
        _l2.append(x)
    lines = _l2
sym = {}  # label -> addr
for i, x in enumerate(lines):
    if x[0] == 'L' and i + 1 < len(lines) and lines[i + 1][0] == 'I':
        sym[x[1]] = lines[i + 1][1]
symall = dict(sym)
for l in open(os.path.join(D, 'symbols.txt')):
    mm = re.match(r'^([0-9A-F]{8})\s+(\w+)', l)
    if mm:
        symall.setdefault(mm.group(2), int(mm.group(1), 16))
name_at = {v: k for k, v in sym.items() if not k.startswith('loc_')}

# rewrites: addr -> (module, fn, pub)
rw = {}
for f in glob.glob(P + '*.rs'):
    mod = f.split('/')[-1][:-3]
    s = open(f).read()
    pubs = set(re.findall(r'pub fn (\w+)', s))
    for a, n in re.findall(r'f!\(0x([0-9A-F_]+), (\w+)\)', s):
        rw[int(a.replace('_', ''), 16)] = (mod, n, n in pubs)


# Called with an inline table after the CALLA; they never return to the call site.
NORETURN_INLINE = {'switch_inline', 'jump_random_inline', 'jump_inline_table'}


def hx(v):
    v &= 0xFFFFFFFF
    if v > 0xFFFF:
        return f'0x{v >> 16:04X}_{v & 0xFFFF:04X}'
    return f'0x{v:X}'


def R(r):
    r = r.strip()
    if r == 'SP':
        return 'c.sp'
    if r == 'A15':
        return 'c.sp'
    return f'c.{r[0].lower()}[{int(r[1:])}]'


def num(s):
    s = s.strip()
    neg = s.startswith('-')
    s = s.lstrip('-')
    v = int(s[:-1], 16) if s.endswith('h') else int(s)
    return (-v) & 0xFFFFFFFF if neg else v


def s16(v):
    v &= 0xFFFF
    return v - 0x10000 if v & 0x8000 else v


def regs(lst):
    out = []
    for p in lst.split(','):
        p = p.strip()
        if '-' in p:
            a, b = p.split('-')
            out += [a[0] + str(k) for k in range(int(a[1:]), int(b[1:]) + 1)]
        elif p:
            out.append(p)
    return out


CC = {'EQ': 'Eq', 'Z': 'Eq', 'NE': 'Ne', 'NZ': 'Ne', 'C': 'Lo', 'LO': 'Lo', 'NC': 'Hs', 'HS': 'Hs',
      'LT': 'Lt', 'GE': 'Ge', 'LE': 'Le', 'GT': 'Gt', 'LS': 'Ls', 'HI': 'Hi', 'N': 'Mi', 'NN': 'Pl',
      'P': 'P', 'V': 'Vs', 'NV': 'Vc'}


def addr_expr(base, disp):
    if disp == 0:
        return base
    if disp < 0:
        return f'{base}.wrapping_sub({hx(-disp)})'
    return f'{base} + {hx(disp)}'


def operand(o):
    """memory operand -> (kind, reg, disp)"""
    o = o.strip()
    m = re.match(r'^\*([AB]\d+|SP)\(([0-9A-F]+h)\)$', o)
    if m:
        return ('d', m.group(1), s16(num(m.group(2))))
    m = re.match(r'^\*([AB]\d+|SP)\+$', o)
    if m:
        return ('pi', m.group(1), 0)
    m = re.match(r'^-\*([AB]\d+|SP)$', o)
    if m:
        return ('pd', m.group(1), 0)
    m = re.match(r'^\*([AB]\d+|SP)$', o)
    if m:
        return ('i', m.group(1), 0)
    m = re.match(r'^@([0-9A-F]+h)$', o)
    if m:
        return ('abs', None, num(m.group(1)))
    m = re.match(r'^([AB]\d+|SP)$', o)
    if m:
        return ('r', m.group(1), 0)
    return None


def cname(t):
    n = name_at.get(t)
    return f'  // {n}' if n else ''


class Fn:
    def __init__(self, mod, name):
        self.mod = mod
        self.name = name
        # ASM2RS_PREFIX: another name for the blocks (a second copy of a function already
        # rewritten, made for a new entry into it; blocks already registered are not copied).
        lname = os.environ.get('ASM2RS_PREFIX') or name.lower().replace('?', '_q')
        # collect the function's lines: from label up to next non-loc label
        i = next(k for k, x in enumerate(lines) if x[0] == 'L' and x[1] == name)
        self.items = []
        k = i
        while True:
            x = lines[k]
            if x[0] == 'L' and k != i and not x[1].startswith('loc_'):
                break
            self.items.append(x)
            k += 1
            if k >= len(lines):
                break
        self.next_addr = None
        for x in lines[k:]:
            if x[0] == 'I':
                self.next_addr = x[1]
                break
        self.addrs = set(x[1] for x in self.items if x[0] == 'I')
        ins_ = [x for x in self.items if x[0] == 'I']
        for q, x in enumerate(ins_):
            if x[1] not in raw:
                t = x[2]
                mb = re.search(r'\[(.*)\]', x[3])
                if mb:
                    t = mb.group(1)
                nx = ins_[q + 1][1] if q + 1 < len(ins_) else self.next_addr
                t = re.sub(r'\b([a-z_][A-Za-z_0-9]*)\b', lambda m: f'{symall[m.group(1)]:X}h' if m.group(1) in symall else m.group(1), t)
                parts = t.split(None, 1)
                raw[x[1]] = ((nx - x[1]) // 0x10, parts[0], parts[1].strip() if len(parts) > 1 else '')
        # blocks
        self.blocks = []  # [label, addr, [instrs], entry?]
        for x in self.items:
            if x[0] == 'L':
                self.blocks.append([x[1], None, [], x[2]])
            else:
                if self.blocks[-1][1] is None:
                    self.blocks[-1][1] = x[1]
                self.blocks[-1][2].append(x)
        self.blocks = [b for b in self.blocks if b[1] is not None]
        self.label_fn = {}
        self.skip = set()
        self.entries = []
        letter = 'b'
        for bi, b in enumerate(self.blocks):
            if bi == 0:
                self.label_fn[b[1]] = lname
                self.entries.append((b[1], lname))
                continue
            refs = [int(r, 16) for r in re.findall(r'[0-9A-F]{8}', b[3])]
            ext = any(r not in self.addrs or not re.match(r'(J|DSJ)', raw[r][1]) for r in refs) or '...' in b[3]
            prev = self.blocks[bi - 1][2][-1][1]
            if prev in raw and raw[prev][1] == 'EXGPC':
                ext = True
            if b[1] in rw:
                self.skip.add(b[1])
                m_, f_, p_ = rw[b[1]]
                self.label_fn[b[1]] = f'super::{m_}::{f_}' if p_ and m_ != mod else (f_ if m_ == mod else None)
                if self.label_fn[b[1]] is None:
                    del self.label_fn[b[1]]
                continue
            if ext:
                n = f'{lname}_{letter}'
                letter = chr(ord(letter) + 1)
                while n in sym and letter <= 'z':
                    n = f'{lname}_{letter}'
                    letter = chr(ord(letter) + 1)
                if letter > chr(ord('z') + 1) or n in sym:
                    n = f'{lname}_at_{b[1] & 0xFFFF:04x}'
                self.entries.append((b[1], n))
            else:
                n = f'{lname}_{b[1] & 0xFFFF:04x}'
            self.label_fn[b[1]] = n
        self.ext = {a for a, _ in self.entries}
        self.rets_only = {b[1] for b in self.blocks if len(b[2]) == 1 and raw[b[1]][1] == 'RETS' and not raw[b[1]][2]}

    def goto(self, t):
        if t in self.rets_only:
            return 'return;'
        if t in self.label_fn:
            return f'return {self.label_fn[t]}(c);'
        return f'return super::jump_ptr(c, {hx(t)});{cname(t)}'

    def call(self, t, ret):
        r = rw.get(t)
        if t in self.label_fn and t != self.blocks[0][1]:
            return [f'if c.call({self.label_fn[t]}, {hx(ret)}) {{', '    return;', '}']
        if r and r[2]:
            mod = '' if r[0] == self.mod else f'super::{r[0]}::'
            return [f'if c.call({mod}{r[1]}, {hx(ret)}) {{', '    return;', '}']
        return [f'if super::call_ptr(c, {hx(t)}, {hx(ret)}) {{{cname(t)}', '    return;', '}']

    def emit(self):
        out = [f'//> {self.mod}']
        for a, n in self.entries:
            out.append(f'//@ {a:08X} {n}')
        out.append('')
        for bi, b in enumerate(self.blocks):
            if b[1] in self.skip or (b[1] in self.rets_only and b[1] not in self.ext):
                continue
            fn = self.label_fn[b[1]]
            pub = 'pub ' if b[1] in self.ext else ''
            body, loops = self.block(b, bi)
            if loops:
                body = ['loop {'] + ['    ' + l for l in body] + ['}']
            elif body and body[-1] == 'return;':
                body = body[:-1]
            elif body and body[-1].startswith('return ') and not body[-1].startswith('return;'):
                body[-1] = body[-1][7:]
            out.append(f'{pub}fn {fn}({"c" if body else "_c"}: &mut Ctx) {{')
            out += ['    ' + l if l else '' for l in body]
            out.append('}')
            out.append('')
        return '\n'.join(out)

    def block(self, b, bi):
        ins = b[2]
        out = []
        loops = False
        j = 0
        start = b[1]
        ended = False
        while j < len(ins):
            a = ins[j][1]
            n, mn, ops = raw[a]
            nxt = ins[j + 1][1] if j + 1 < len(ins) else None
            size = (n * 0x10)
            after = a + size
            flow = ins[j][3]
            # GETPC A7; ADDI 60h,A7; MOVE A7,-*A12,1; JA/JR X
            if mn == 'GETPC' and j + 3 < len(ins) and raw[ins[j + 1][1]][1] == 'ADDI' \
                    and raw[ins[j + 2][1]][2] == ops + ',-*A12,1' and raw[ins[j + 3][1]][1] in ('JA', 'JR', 'JAUC', 'JRUC') \
                    and ops == 'A7' and raw[ins[j + 1][1]][2] == '60h,A7':
                t = num(raw[ins[j + 3][1]][2])
                out.append(f'return super::pstk_call(c, {hx(a)}, {hx(t)});{cname(t)}')
                j += 4
                ended = True
                break
            if mn == 'MMFM' and ops == 'A12,A7' and j + 1 < len(ins) and raw[ins[j + 1][1]][1] == 'EXGPC':
                out.append(f'return super::pstk_ret(c, {hx(ins[j + 1][1])});')
                j += 2
                ended = True
                break
            lines_, end = self.one(a, n, mn, ops, after, start, flow)
            if 'continue;' in '\n'.join(lines_):
                loops = True
            out += lines_
            j += 1
            if end:
                ended = True
                break
        if j < len(ins):
            out.append(f'// XXX unreachable after {ins[j][1]:08X}')
        if not ended:
            # fall through to next block / next function
            if bi + 1 < len(self.blocks):
                out.append(self.goto(self.blocks[bi + 1][1]))
            else:
                out.append(self.goto(self.next_addr))
        if loops:
            pass
        return out, loops

    def br(self, t, start):
        if t == start:
            return 'continue;'
        return self.goto(t)

    def one(self, a, n, mn, ops, after, start, flow):
        X = lambda: ([f'unimplemented!("XXX {a:08X} {mn} {ops}");'], False)
        o = [x.strip() for x in re.split(r',(?![^(]*\))', ops)] if ops else []
        short = n == 2
        if mn in ('SETC', 'CLRC'):
            return [f'c.setc({"true" if mn == "SETC" else "false"});'], False
        if mn in ('DIVS', 'DIVU') and int(o[1][1:]) % 2 == 1:
            return [f'{R(o[1])} = c.{mn.lower()}_odd({R(o[0])}, {R(o[1])});'], False
        if mn == 'DIVU':
            nx = o[1][0] + str(int(o[1][1:]) + 1)
            return [f'({R(o[1])}, {R(nx)}) = c.divu_even({R(o[0])}, {R(o[1])}, {R(nx)});'], False
        if mn in ('MPYS', 'MPYU'):
            d = int(o[1][1:])
            t = 'i64' if mn == 'MPYS' else 'u64'
            if d % 2 == 1:
                return [f'{R(o[1])} = c.{mn.lower()}({R(o[0])}, {R(o[1])}) as u32;'], False
            nx = o[1][0] + str(d + 1)
            return [f'let p = c.{mn.lower()}({R(o[0])}, {R(o[1])});', f'{R(o[1])} = (p >> 32) as u32;', f'{R(nx)} = p as u32;'], False
        if mn == 'NOP':
            return [], False
        if mn in ('DINT', 'EINT'):
            # ST's IE: gates the display interrupt the native machine runs inside a rewrite.
            return [f'c.{mn.lower()}();'], False
        # Graphics instructions (gsp.rs).
        if mn == 'LMO':
            return [f'{R(o[1])} = c.lmo({R(o[0])});'], False
        if mn == 'CVXYL':
            return [f'{R(o[1])} = c.cvxyl({R(o[0])});'], False
        if mn == 'DRAV':
            return [f'{R(o[1])} = c.drav({R(o[0])}, {R(o[1])});'], False
        if mn == 'FILL' and ops == 'XY':
            return ['c.fill_xy();'], False
        if mn == 'PIXBLT' and ops == 'B,XY':
            return ['c.pixblt_b_xy();'], False
        m_ = re.match(r'^([AB]\d+),\*([AB]\d+),XY$', ops)
        if mn == 'PIXT' and m_:
            return [f'c.pixt_xy({R(m_.group(2))}, {R(m_.group(1))});'], False
        if mn == 'MODU':
            return [f'{R(o[1])} = c.modu({R(o[0])}, {R(o[1])});'], False
        if mn == 'PUSHST':
            return ['c.push(c.st);'], False
        if mn == 'POPST':
            return ['c.popst();'], False
        if mn == 'GETST':
            return [f'{R(o[0])} = c.st;'], False
        if mn == 'PUTST':
            return [f'c.putst({R(o[0])});'], False
        if mn == 'REV':
            # the CPU's revision: 0008h on the TMS34010
            return [f'{R(o[0])} = 0x8;'], False
        if mn in ('CALLA', 'CALLR'):
            t = num(o[0])
            if name_at.get(t) in NORETURN_INLINE:
                # an inline table follows: the callee pops its address and never comes back
                r = rw.get(t)
                fn_ = (f'super::{r[0]}::{r[1]}' if r[0] != self.mod else r[1]) if r else None
                if fn_:
                    return [f'c.push({hx(after)});', f'return {fn_}(c);'], True
                return [f'c.push({hx(after)});', f'return super::jump_ptr(c, {hx(t)});'], True
            return self.call(t, after), False
        if mn == 'CALL':
            return [f'if super::call_ptr(c, {R(o[0])}, {hx(after)}) {{', '    return;', '}'], False
        if mn in ('JA', 'JR', 'JAUC', 'JRUC'):
            return [self.br(num(o[0]), start)], True
        m = re.match(r'^J[AR](\w+)$', mn)
        if m and m.group(1) in CC:
            return [f'if c.cc(Cc::{CC[m.group(1)]}) {{', '    ' + self.br(num(o[0]), start), '}'], False
        if mn in ('DSJ', 'DSJS'):
            r = R(o[0])
            return [f'{r} = {r}.wrapping_sub(1);', f'if {r} != 0 {{', '    ' + self.br(num(o[1]), start), '}'], False
        if mn == 'RETS':
            if o:
                return X()
            return ['return;'], True
        if mn == 'JUMP':
            return [f'c.jump = Some({R(o[0])});', 'return;'], True
        if mn == 'EXGPC':
            return [f'let r = {R(o[0])};', f'{R(o[0])} = {hx(after)};', 'c.jump = Some(r);', 'return;'], True
        if mn == 'GETPC':
            return [f'{R(o[0])} = {hx(after)};'], False
        if mn in ('MMTM', 'MMFM'):
            rp = o[0]
            rl = regs(','.join(o[1:]))
            if rp == 'SP' and all(r[0] == 'A' for r in rl):
                return [f'c.{mn.lower()}_sp(&[{", ".join(r[1:] for r in rl)}]);'], False
            p = R(rp)
            res = []
            if mn == 'MMTM':
                for r in rl:
                    res += [f'{p} = {p}.wrapping_sub(0x20);', f'{{ let (a, v) = ({p}, {R(r)}); c.wl(a, v); }}']
            else:
                for r in reversed(rl):
                    res += [f'{R(r)} = c.rl({p});', f'{p} = {p}.wrapping_add(0x20);']
            return res, False
        if mn == 'MOVI':
            v = num(o[0])
            if short:
                v = s16(v) & 0xFFFFFFFF
            return [f'{R(o[1])} = c.movi({hx(v)});'], False
        if mn == 'MOVK':
            return [f'{R(o[1])} = c.movk({hx(num(o[0]))});'], False
        if mn == 'CLR':
            return [f'{R(o[0])} = c.clr();'], False
        if mn in ('ADDI', 'SUBI', 'CMPI', 'ANDI', 'ORI', 'XORI', 'ANDNI'):
            v = num(o[0])
            if short and mn in ('ADDI', 'SUBI', 'CMPI'):
                v = s16(v) & 0xFFFFFFFF
            r = R(o[1])
            f = {'ADDI': 'add', 'SUBI': 'sub', 'ANDI': 'and', 'ORI': 'or', 'XORI': 'xor'}.get(mn)
            if mn == 'CMPI':
                return [f'c.cmp({r}, {hx(v)});'], False
            if mn == 'ANDNI':
                return [f'{r} = c.and({r}, !{hx(v)});'], False
            return [f'{r} = c.{f}({r}, {hx(v)});'], False
        if mn in ('ADDK', 'SUBK', 'INC', 'DEC'):
            k = num(o[0]) if len(o) == 2 else 1
            r = R(o[-1])
            f = 'add' if mn in ('ADDK', 'INC') else 'sub'
            return [f'{r} = c.{f}({r}, {hx(k)});'], False
        if mn in ('ADD', 'SUB', 'AND', 'OR', 'XOR', 'ADDC', 'ADDXY', 'SUBXY'):
            d, s = R(o[1]), R(o[0])
            f = mn.lower()
            return [f'{d} = c.{f}({d}, {s});'], False
        if mn == 'ANDN':
            d, s = R(o[1]), R(o[0])
            return [f'{d} = c.and({d}, !{s});'], False
        if mn in ('CMP', 'CMPXY'):
            return [f'c.{mn.lower()}({R(o[1])}, {R(o[0])});'], False
        if mn in ('MOVX', 'MOVY'):
            return [f'{R(o[1])} = c.{mn.lower()}({R(o[0])}, {R(o[1])});'], False
        if mn in ('NEG', 'NOT', 'ABS'):
            r = R(o[0])
            return [f'{r} = c.{mn.lower()}({r});'], False
        if mn in ('SEXT', 'ZEXT'):
            r = R(o[0])
            return [f'{r} = c.{mn.lower()}({r}, {o[1] if len(o) > 1 else 0});'], False
        if mn in ('SLL', 'SRL', 'SRA', 'SLA', 'RL'):
            d = R(o[1])
            f = 'rl_' if mn == 'RL' else mn.lower()
            if o[0].endswith('h') or o[0].isdigit():
                k = hx(num(o[0]))
            elif mn in ('SRL', 'SRA'):
                k = f'{R(o[0])}.wrapping_neg() & 31'
            else:
                k = f'{R(o[0])} & 31'
            return [f'{d} = c.{f}({d}, {k});'], False
        if mn == 'BTST':
            d = R(o[1])
            k = hx(num(o[0])) if o[0].endswith('h') or o[0].isdigit() else f'{R(o[0])} & 31'
            return [f'c.btst({d}, {k});'], False
        if mn == 'EXGF':
            return [f'{R(o[0])} = c.exgf({R(o[0])}, {o[1]});'], False
        if mn == 'SETF':
            return [f'c.setf({num(o[0])}, {"true" if o[1] == "1" else "false"}, {o[2]});'], False
        if mn in ('MOVE', 'MOVB'):
            f = o[2] if (mn == 'MOVE' and len(o) == 3) else None
            if mn == 'MOVE' and f is None:
                if len(o) == 2 and operand(o[0])[0] == 'r' and operand(o[1])[0] == 'r':
                    return [f'{R(o[1])} = c.mov({R(o[0])});'], False
                f = '0'
            s, d = operand(o[0]), operand(o[1])
            if s is None or d is None:
                return X()
            byte = mn == 'MOVB'
            res = []

            def ea(op, pre):
                k, r, disp = op
                if k == 'abs':
                    return hx(disp)
                if k == 'd':
                    return addr_expr(R(r), disp)
                if k == 'i':
                    return R(r)
                if k == 'pi':
                    return R(r)
                if k == 'pd':
                    sz = '8' if byte else f'c.fsize({f})'
                    pre.append(f'{R(r)} = {R(r)}.wrapping_sub({sz});')
                    return R(r)

            post = []

            def inc(op):
                if op[0] == 'pi':
                    sz = '8' if byte else f'c.fsize({f})'
                    post.append(f'{R(op[1])} = {R(op[1])}.wrapping_add({sz});')

            if s[0] == 'r' and d[0] == 'r':
                return [f'{R(o[1])} = c.mov({R(o[0])});'], False
            if d[0] == 'r':
                e = ea(s, res)
                ld = f'c.ldb({e})' if byte else f'c.ld({e}, {f})'
                if s[0] == 'pi':
                    res.append(f'let a = {e};')
                    inc(s)
                    res += post
                    res.append(f'{R(d[1])} = ' + (f'c.ldb(a);' if byte else f'c.ld(a, {f});'))
                    return res, False
                res.append(f'{R(d[1])} = {ld};')
                return res, False
            if s[0] == 'r':
                e = ea(d, res)
                res.append(f'c.stb({e}, {R(s[1])});' if byte else f'c.st_({e}, {f}, {R(s[1])});')
                inc(d)
                return res + post, False
            # memory to memory
            es = ea(s, res)
            res.append(f'let src = {es};')
            inc(s)
            ed = ea(d, res)
            res.append(f'let dst = {ed};')
            inc(d)
            if byte:
                res.append('let v = c.rfs(src, 8);')
                res.append('c.wf(dst, 8, v);')
            else:
                res.append(f'c.mvm(src, dst, {f});')
            return res + post, False
        return X()


mod = sys.argv[1]
for nm in sys.argv[2:]:
    if sym.get(nm) in rw and not os.environ.get('ASM2RS_PREFIX'):
        print('skip (registered)', nm, file=sys.stderr)
        continue
    print(Fn(mod, nm).emit())
