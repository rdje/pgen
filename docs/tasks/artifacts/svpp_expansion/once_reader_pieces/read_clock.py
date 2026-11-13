#!/usr/bin/env python3
"""SVPP-EXPANSION.9.3(d) part 3, step 3 - the rule, written before the clock ran, applied to the clock's tables.

Per list, two columns: parse_ms (the parse alone, in process) and instructions retired (the process's counter, which a
loaded host does not move). A column's spread on a list is the larger of the two forms' (max - min) over the rounds. The
speculative form is "slower beyond the clock's own spread" on a list when its median exceeds the prediction's median by
more than the spread, in either column. The reader takes the speculative form only if that holds on none of the lists.

argv: the directory that holds clock_plain.tsv, clock_uvm_macros.tsv and clock_uvm_src.tsv (default: this directory)."""
import os
import statistics
import sys

where = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__))
slower_somewhere = False
for name in ("plain", "uvm_macros", "uvm_src"):
    lines = open(os.path.join(where, f"clock_{name}.tsv"), encoding="utf-8").read().splitlines()
    rows = [line.split("\t") for line in lines if not line.startswith("#")]
    by = {}
    for row in rows:
        by.setdefault(row[2], []).append((int(row[7]), int(row[10])))
    print(f"{name}: {' '.join(line for line in lines if line.startswith('# load'))}")
    for col, label in ((0, "parse_ms"), (1, "instructions")):
        pred = [v[col] for v in by["once"]]
        spec = [v[col] for v in by["once_speculated"]]
        mp, ms = statistics.median(pred), statistics.median(spec)
        spread = max(max(pred) - min(pred), max(spec) - min(spec))
        slower = ms - mp > spread
        slower_somewhere |= slower
        print(f"  {label}: predicted median {mp:,} (min {min(pred):,} max {max(pred):,}), speculated median {ms:,} "
              f"(min {min(spec):,} max {max(spec):,}), difference {ms - mp:+,} ({100 * (ms - mp) / mp:+.2f} %), spread {spread:,} "
              f"-> {'SLOWER beyond the spread' if slower else 'within the spread'}")
print("DECISION:", "the prediction stays (the speculative form is slower beyond the spread on at least one list and column)"
      if slower_somewhere else "the reader takes the speculative form (no slower beyond the spread on any list, in either column)")
