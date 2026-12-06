#!/usr/bin/env python3
"""STATUS.md from `umk3 natcheck` output: tools/status.py NATCHECK.txt [RUN] > STATUS.md

Lists every rewrite by module with its natcheck counts. RUN describes the run
(default: the bot tower run of the README)."""
import re, sys, pathlib

out = open(sys.argv[1]).read().splitlines()
run = sys.argv[2] if len(sys.argv) > 2 else "umk3 natcheck ... 600000000 --bot (a bot-played Novice tower, ~14700 frames)"
rows = {}
for l in out:
    m = re.match(r'^(\w+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)', l)
    if m:
        rows[m.group(1)] = tuple(int(x) for x in m.groups()[1:])
notcalled = set()
for l in out:
    if l.startswith('not called'):
        notcalled = set(l.split(':', 1)[1].split())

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
