#!/usr/bin/env python3
"""STATUS.md from `umk3 natcheck` output: tools/status.py NATCHECK.txt[,MORE.txt...] [RUN] > STATUS.md

Several outputs (comma-separated) are summed: calls, bad, irq and lost added,
cycles averaged over the calls; a function is "not called" if no run called it.

Lists every rewrite by module with its natcheck counts. RUN describes the run
(default: the bot tower run of the README)."""
import re, sys, pathlib

files = sys.argv[1].split(',')
run = sys.argv[2] if len(sys.argv) > 2 else "umk3 natcheck ... 600000000 --bot (a bot-played Novice tower, ~14700 frames)"
rows = {}
for path in files:
    for l in open(path).read().splitlines():
        m = re.match(r'^(\w+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)$', l)
        if m:
            v = tuple(int(x) for x in m.groups()[1:])
            o = rows.get(m.group(1), (0, 0, 0, 0, 0))
            n = o[0] + v[0]
            cyc = (o[0] * o[4] + v[0] * v[4]) // n if n else 0
            rows[m.group(1)] = (n, o[1] + v[1], o[2] + v[2], o[3] + v[3], cyc)
notcalled = {n for n, r in rows.items() if r[0] == 0}

src = pathlib.Path(__file__).resolve().parent.parent / 'port' / 'src' / 'funcs'
print("# Status\n")
print(f"Checked with `{run}`.\n")
print("calls: times the original ran; bad: mismatches; irq: mismatches in calls an interrupt came into")
print("(the interrupt changed what the original read; not counted as failures); cycles: the original's average.\n")
total = ok = 0
for f in sorted(src.glob('*.rs')):
    if f.name == 'mod.rs':
        continue
    names = re.findall(r'f!\(0x([0-9A-F_]+), (\w+)\)', f.read_text())
    if not names:
        names = re.findall(r'addr: 0x([0-9A-F_]+), name: "(\w+)"', f.read_text())
    if not names:
        names = [(a, n) for n, a in re.findall(r'^\s+(\w+) 0x([0-9A-F_]+) 0x[0-9A-F_]+;$', f.read_text(), re.M)]
    print(f"## {f.stem}\n")
    print("| function | address | calls | bad | irq | cycles |")
    print("|---|---|---:|---:|---:|---:|")
    for addr, n in names:
        total += 1
        r = rows.get(n)
        if r:
            ok += r[1] == 0 and r[0] > 0
            print(f"| {n} | {addr.replace('_','')} | {r[0]} | {r[1]} | {r[2]} | {r[4]} |")
        else:
            print(f"| {n} | {addr.replace('_','')} | not called | | | |")
    print()
print(f"{total} rewrites; {ok} called and matching in this run.")
