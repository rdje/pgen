#!/usr/bin/env python3
"""Summarize reading.sh's TSV: per row and reader the lowest and median of each cost reading,
the tree / stage ratio, and each reader's preprocessing share (reader minus the bare parse of
the same preprocessed bytes)."""
import statistics
import sys
from collections import defaultdict

runs = defaultdict(lambda: defaultdict(list))  # file -> reader -> [(user, cycles, instr, peak, ppb)]
order = []
loads = []
for line in open(sys.argv[1], encoding="utf-8"):
    line = line.rstrip("\n")
    if line.startswith("# host"):
        for tok in line.split():
            if tok.startswith("load="):
                loads.append(float(tok[5:].split("/")[0]))
        continue
    if line.startswith("#") or not line:
        continue
    _round, reader, verdict, user, sys_s, _real, instr, cycles, peak, ppb, path = line.split("\t")
    if verdict != "parse_full_passed":
        sys.exit(f"summarize: a run did not pass: {line}")
    if path not in order:
        order.append(path)
    runs[path][reader].append((float(user) + float(sys_s), int(cycles), int(instr), int(peak), int(ppb)))

print(f"host: 1-minute load over the reading {min(loads):.2f} .. {max(loads):.2f} ({len(loads)} samples)")
print()
head = ("row", "pp bytes", "reader", "n", "cpu s low", "cpu s med", "cycles low (G)", "instr low (G)",
        "instr spread", "peak MB")
print("\t".join(head))
table = {}
for path in order:
    for reader in ("stage", "tree", "bare"):
        r = runs[path][reader]
        cpu = [x[0] for x in r]
        cyc = [x[1] for x in r]
        ins = [x[2] for x in r]
        table[(path, reader)] = (min(cpu), statistics.median(cpu), min(cyc), min(ins))
        spread = (max(ins) - min(ins)) / min(ins) * 100
        print("\t".join([path.rsplit("/", 1)[1], str(r[0][4]), reader, str(len(r)), f"{min(cpu):.2f}",
                         f"{statistics.median(cpu):.2f}", f"{min(cyc) / 1e9:.3f}", f"{min(ins) / 1e9:.3f}",
                         f"{spread:.3f} %", f"{max(x[3] for x in r) / 1048576:.0f}"]))
print()
print("\t".join(("row", "tree/stage cpu low", "tree/stage cpu med", "tree/stage cycles", "tree/stage instr",
                 "pp share stage (cycles)", "pp share tree (cycles)", "tree pp extra cycles (G)")))
for path in order:
    s, t, b = table[(path, "stage")], table[(path, "tree")], table[(path, "bare")]
    pp_s = (s[2] - b[2]) / s[2] * 100
    pp_t = (t[2] - b[2]) / t[2] * 100
    print("\t".join([path.rsplit("/", 1)[1], f"{(t[0] / s[0] - 1) * 100:+.1f} %", f"{(t[1] / s[1] - 1) * 100:+.1f} %",
                     f"{(t[2] / s[2] - 1) * 100:+.1f} %", f"{(t[3] / s[3] - 1) * 100:+.1f} %",
                     f"{pp_s:.1f} %", f"{pp_t:.1f} %", f"{(t[2] - s[2]) / 1e9:.3f}"]))
