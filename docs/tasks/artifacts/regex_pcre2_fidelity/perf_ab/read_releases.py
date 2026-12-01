#!/usr/bin/env python3
"""Two RELEASES compared on run_ab.sh's four sweeps: a reading, not a gate.

Leaf RGX-0078.9, item 2 (the July probe of release 1.1.106 against a later release, PGEN-RGX-0078-0220).

WHY. `adjudicate.py` judges a candidate against its parent: a verdict that moves must be declared, and the geomean is
held to a ceiling. Two releases months apart differ in verdicts by design (each release since has refused what PCRE2
refuses), so that judgement has no meaning between them. This script reads the same four sweeps and prints, per run:
  - custody, as adjudicate.py holds it (the two base sweeps within its bound), and how far the candidate's two sweeps part;
  - the pooled geomean (per cell, the lower of a side's two sweeps) over ALL cells;
  - the cells whose verdict differs between the two probes, counted and set aside, and the geomean over the others;
  - those others split three ways: the patterns that hold a backslash, those that hold `(?`, those that hold neither
    (a pattern with both is in the first two);
  - the count of same-verdict cells more than 5 % slower and more than 5 % faster, and the slowest cell.
It refuses nothing and exits 0: read custody before the numbers, and read several runs.

USAGE
    bash run_ab.sh BASE_PROBE CAND_PROBE OUT_DIR        (once per run, OUT_DIR under rust/target)
    python3 read_releases.py OUT_DIR [OUT_DIR …]
Prints one `REGEX-PERF-RELEASES:` line per OUT_DIR.
"""
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
ORACLE = ROOT / "regex_corpus_bundle/corpus/pcre2/canonical/pcre2_compile_oracle_cases.jsonl"


def load_adjudicator():
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location("adjudicate", HERE / "adjudicate.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def read(adj, cases, out_dir: Path) -> str:
    b1, c1, b2, c2 = (adj.load(out_dir / f"corpus_{tag}.jsonl") for tag in ("base1", "cand1", "base2", "cand2"))
    if not (set(b1) == set(b2) == set(c1) == set(c2)):
        return f"REGEX-PERF-RELEASES: {out_dir.name} the four sweeps do not hold the same cells"
    geo = adj.geomean
    pct = lambda before, after: (after / before - 1) * 100
    sweep = lambda rows: geo([int(row["min_ns"]) for row in rows.values()])
    ids = sorted(b1, key=adj.line_of)
    base_apart, cand_apart = pct(sweep(b1), sweep(b2)), pct(sweep(c1), sweep(c2))
    base = {i: min(int(b1[i]["min_ns"]), int(b2[i]["min_ns"])) for i in ids}
    cand = {i: min(int(c1[i]["min_ns"]), int(c2[i]["min_ns"])) for i in ids}
    moved = {i for i in ids if b1[i]["actual_parse"] != c1[i]["actual_parse"]}
    same = [i for i in ids if i not in moved]
    newly_refused = sum(1 for i in moved if c1[i]["actual_parse"] != "ok")

    def part(keep):
        chosen = [i for i in same if keep(cases[i]["pattern"])]
        return f"{len(chosen)} ({pct(geo([base[i] for i in chosen]), geo([cand[i] for i in chosen])):+.2f}%)"

    slow = max(ids, key=lambda i: cand[i])
    all_base, all_cand = geo(list(base.values())), geo(list(cand.values()))
    same_base, same_cand = geo([base[i] for i in same]), geo([cand[i] for i in same])
    return (f"REGEX-PERF-RELEASES: {out_dir.name} custody={'ok' if abs(base_apart) <= adj.BASE_SWEEPS_AGREE_PCT else 'REFUSED'} "
            f"base_sweeps_apart={base_apart:+.2f}% cand_sweeps_apart={cand_apart:+.2f}% cells={len(ids)} "
            f"all={all_base:.2f}->{all_cand:.2f}ns ({pct(all_base, all_cand):+.2f}%) "
            f"verdict_moved={len(moved)} (refused_by_candidate={newly_refused} accepted_by_candidate={len(moved) - newly_refused}) "
            f"same_verdict={len(same)} {same_base:.2f}->{same_cand:.2f}ns ({pct(same_base, same_cand):+.2f}%) "
            f"backslash={part(lambda p: chr(92) in p)} group_syntax={part(lambda p: '(?' in p)} "
            f"neither={part(lambda p: chr(92) not in p and '(?' not in p)} "
            f"slower_5pct={sum(1 for i in same if cand[i] > base[i] * 1.05)} faster_5pct={sum(1 for i in same if cand[i] < base[i] * 0.95)} "
            f"slowest=line_{adj.line_of(slow)} {base[slow]}->{cand[slow]}ns")


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    adj = load_adjudicator()
    cases = {}
    for line in ORACLE.read_text(encoding="utf-8").split("\n"):
        if line.strip():
            row = json.loads(line)
            cases[row["id"]] = row
    for arg in sys.argv[1:]:
        print(read(adj, cases, Path(arg)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
