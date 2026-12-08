#!/usr/bin/env python3
# gaps.py [MODULE] [FRAMES] [MAX]: run the native machine headless (`umk3 run FRAMES`) and, while it
# stops at an address with no rewrite, translate the function containing it with asm2rs.py (that
# address forced as an entry), add it to MODULE (default boot) with the decomp's addfn.py, rebuild,
# and run again. Extra `umk3 run` arguments (--inputs, --poke, --cmos-init) come from GAPS_RUN_ARGS. Stops on a panic, a gap inside a function already rewritten (needs a hand), a
# translation with untranslated instructions (XXX), or after MAX rounds.
import os, re, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.join(here, '..')
D = os.environ.get('UMK3_DECOMP', os.path.join(root, '..', 'umk3'))
# gaps.py --fill MODULE ADDR..: only the translation step, for addresses found another way
# (e.g. constant jump targets that no rewrite registers), no build or run.
fill_only = len(sys.argv) > 1 and sys.argv[1] == '--fill'
if fill_only:
    sys.argv.pop(1)
mod = sys.argv[1] if len(sys.argv) > 1 else 'boot'
frames = sys.argv[2] if len(sys.argv) > 2 else '600'
rounds = int(sys.argv[3]) if len(sys.argv) > 3 and not fill_only else 20
env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':' + os.environ['PATH'])
scratch = os.environ.get('GAPS_DIR', '/tmp')

# function starts: non-loc labels in flow.asm
starts = []
pend = None
for l in open(os.path.join(D, 'build', 'umk3_l12.flow.asm')):
    m = re.match(r'^([A-Za-z_0-9?]+):\s*(?:;.*)?$', l)
    if m:
        pend = m.group(1)
        continue
    m = re.match(r'^([0-9A-F]{8}):', l)
    if m and pend:
        if not pend.startswith('loc_'):
            starts.append((int(m.group(1), 16), pend))
        pend = None
starts.sort()
code = set()
for l in open(os.path.join(D, 'build', 'umk3_l12.flow.asm')):
    m = re.match(r'^([0-9A-F]{8}):\s+(\S+)', l)
    if m and m.group(2) != 'DW':
        code.add(int(m.group(1), 16))


def registered():
    have = {}
    pd = os.path.join(root, 'port', 'src', 'funcs')
    for f in os.listdir(pd):
        if f.endswith('.rs'):
            t = open(os.path.join(pd, f)).read()
            # f!(ADDR, name), specials.rs table rows (name ADDR TABLE), Func { addr, name }
            regs = re.findall(r'f!\(0x([0-9A-F_]+), (\w+)\)', t)
            regs += [(a, n) for n, a in re.findall(r'^\s+(\w+) 0x([0-9A-F_]+) 0x', t, re.M)]
            regs += re.findall(r'addr: 0x([0-9A-F_]+), name: "(\w+)"', t)
            for a, n in regs:
                have[int(a.replace('_', ''), 16)] = n
    return have


def enclosing(a):
    best = None
    for s, n in starts:
        if s <= a:
            best = (s, n)
        else:
            break
    return best


def fill(a):
    '''Translate the function containing `a` with `a` as an entry and add it to `mod`; False if it needs a hand.'''
    if a not in code:
        print(f'{a:08X} is not an instruction (data or mid-instruction): execution went astray, needs a hand')
        return False
    s, name = enclosing(a)
    have = registered()
    f = os.path.join(scratch, f'gap_{a:08X}.rs')
    e = dict(env, ASM2RS_ENTRIES=f'{a:X}')
    if s in have:
        # A return into a function already rewritten: a copy of its blocks from there on,
        # under another name; only the new entries are registered.
        e['ASM2RS_PREFIX'] = re.sub(r'\W', '', name.lower()) + f'_r{a & 0xFFFF:04x}'
        print(f'gap inside registered {name} ({s:08X}) at {a:08X}: copy as {e["ASM2RS_PREFIX"]}')
    t = subprocess.run([sys.executable, os.path.join(here, 'asm2rs.py'), mod, name], env=e, capture_output=True, text=True)
    out_ = '\n'.join(l for l in t.stdout.splitlines() if not (l.startswith('//@ ') and int(l.split()[1], 16) in have))
    open(f, 'w').write(out_ + '\n')
    print(f'translated {name} ({s:08X}) for {a:08X} -> {f}')
    if 'XXX' in out_:
        print('untranslated instructions:')
        print('\n'.join(l for l in out_.splitlines() if 'XXX' in l))
        return False
    if not re.search(r'^//@ ', out_, re.M):
        print('nothing new to register: needs a hand')
        return False
    ad = subprocess.run([sys.executable, os.path.join(D, 'build', 'tmp', 'rs', 'addfn.py'), f], capture_output=True, text=True)
    print(ad.stdout.strip(), ad.stderr.strip())
    return ad.returncode == 0


if fill_only:
    for x in sys.argv[2:]:
        if not fill(int(x, 16)):
            sys.exit(1)
    sys.exit(0)

for r in range(rounds):
    b = subprocess.run(['cargo', 'build', '--release', '-p', 'umk3'], cwd=root, env=env, capture_output=True, text=True)
    if b.returncode:
        print(b.stderr[-4000:])
        sys.exit(1)
    try:
        p = subprocess.run([os.path.join(root, 'target', 'release', 'umk3'), 'run', frames] + os.environ.get('GAPS_RUN_ARGS', '').split(), cwd=root, capture_output=True, text=True, timeout=600)
    except subprocess.TimeoutExpired:
        print('runaway: no stop in 600 s (a loop with no memory access?), needs a hand')
        break
    out = p.stdout + p.stderr
    print(out.strip())
    m = re.search(r'no rewrite at ([0-9A-F]{8})', out)
    if not m:
        break
    a = int(m.group(1), 16)
    if not fill(a):
        break
