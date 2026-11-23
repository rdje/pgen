#!/usr/bin/env python3
"""The verdict of run_ab.sh's four sweeps (the convention of docs/tasks/artifacts/rgx0089_backspace/adjudicate_0089.py).

- The metric is the pooled per-cell MINIMUM (the lower of a side's two sweeps), and the geomean over all cells.
- Custody: the two base sweeps agree within 2.5 % (a host too loaded to measure refuses the run). The floor of record
  (1,004.4 ns) was measured on the oracle's 2,189 cells of 2026-07; the oracle has 2,309 since ROUTED-IN-5 part 2, so
  the base's geomean on the present cells is printed, not held to that floor.
- Verdict flips: a cell whose verdict differs between base and candidate. A release that moves verdicts names the
  cells with --expected-flips (the patterns' first lines); any other flip, or an expected one that did not flip,
  refuses.
- The guardrail, cell by cell. RGX-0078 settled a bound of 425,000 ns on the slowest cell of the 2,189-cell corpus. The
  present corpus holds cells that corpus did not (the oracle's reader could not see them before ROUTED-IN-5 part 1), and
  one of them is over the bound on the probe of the campaign's close. So the bound is held per cell:
    * a cell at or under 425,000 ns on the base must be at or under it on the candidate;
    * a cell already over it on the base ("inherited") may be at most 10 % slower on the candidate.
  Every cell over the bound is printed with both readings; the candidate's slowest cell among the others is printed
  too, the number comparable with the campaign's MAX of record.
- The geomean's move is held to a DECLARED ceiling: +1.0 % unless the release says otherwise with --max-delta-pct, and
  then its record says why. (An early form of release 1.1.108 passed every other check here with +3.0 %, which was
  +12.8 % on the patterns that hold a class: a move that is only printed is a move nobody reads.) Beside it, the count
  of cells more than 5 % and more than 10 % slower or faster, so that a cost concentrated in one kind of pattern shows.

  adjudicate.py OUT_DIR [--expected-flips 913,3444,…] [--max-delta-pct 1.0]
  adjudicate.py --self-test
Prints one line per value and `REGEX-PERF-AB-ADJUDICATION: GREEN|REFUSE …`. EXIT 0 green, 2 refused, 1 a failed
self-test.
"""
import json
import math
import sys
from pathlib import Path

SETTLED_CELL_BOUND_NS = 425_000
INHERITED_SLACK = 1.10
BASE_SWEEPS_AGREE_PCT = 2.5
DEFAULT_MAX_DELTA_PCT = 1.0


def load(path):
    rows = {}
    for line in open(path, encoding="utf-8"):
        if line.strip():
            row = json.loads(line)
            rows[row["id"]] = row
    return rows


def geomean(values):
    return math.exp(sum(math.log(v) for v in values) / len(values))


def line_of(cell_id):
    return int(cell_id.rsplit("_", 1)[1])


def adjudicate(b1, c1, b2, c2, expected, max_delta_pct=DEFAULT_MAX_DELTA_PCT):
    """Returns (printed lines, refusals, summary line). No file is read here: the self-test calls it on rows it writes."""
    out, refusals = [], []
    if not (set(b1) == set(b2) == set(c1) == set(c2)):
        return out, ["the four sweeps do not hold the same cells"], "REGEX-PERF-AB-ADJUDICATION: REFUSE the four sweeps do not hold the same cells"
    ids = sorted(b1, key=line_of)
    single = {tag: geomean([int(r["min_ns"]) for r in rows.values()]) for tag, rows in (("base1", b1), ("base2", b2), ("cand1", c1), ("cand2", c2))}
    for tag, value in single.items():
        out.append(f"{tag}_geomean_ns = {value:.2f}")
    drift = (single["base2"] / single["base1"] - 1) * 100
    out.append(f"base1_vs_base2_pct = {drift:+.3f}")
    if abs(drift) > BASE_SWEEPS_AGREE_PCT:
        refusals.append(f"the two base sweeps part by {drift:+.2f} % (more than {BASE_SWEEPS_AGREE_PCT} %)")
    base = {i: min(int(b1[i]["min_ns"]), int(b2[i]["min_ns"])) for i in ids}
    cand = {i: min(int(c1[i]["min_ns"]), int(c2[i]["min_ns"])) for i in ids}
    gb, gc = geomean(list(base.values())), geomean(list(cand.values()))
    delta = (gc / gb - 1) * 100
    out += [f"cells = {len(ids)}", f"pooled_base_geomean_ns = {gb:.2f}", f"pooled_cand_geomean_ns = {gc:.2f}", f"pooled_delta_pct = {delta:+.3f} (declared ceiling {max_delta_pct:+.2f})"]
    if delta > max_delta_pct:
        refusals.append(f"the pooled geomean moves by {delta:+.2f} %, more than the declared ceiling {max_delta_pct:+.2f} %")
    moves = [cand[i] / base[i] for i in ids]
    out.append("cells_slower_by_more_than = 5 %: {}, 10 %: {}; faster_by_more_than = 5 %: {}, 10 %: {}".format(
        sum(m > 1.05 for m in moves), sum(m > 1.10 for m in moves), sum(m < 1 / 1.05 for m in moves), sum(m < 1 / 1.10 for m in moves)))
    unstable = [line_of(i) for i in ids if b1[i]["actual_parse"] != b2[i]["actual_parse"] or c1[i]["actual_parse"] != c2[i]["actual_parse"]]
    flips = {line_of(i) for i in ids if b1[i]["actual_parse"] != c1[i]["actual_parse"]}
    out.append(f"verdict_flips = {len(flips)} {sorted(flips)[:20]}")
    if unstable:
        refusals.append(f"a side's two sweeps disagree on a verdict: lines {unstable[:8]}")
    if flips != expected:
        refusals.append(f"verdict flips are not the expected ones: unexpected {sorted(flips - expected)[:8]}, missing {sorted(expected - flips)[:8]}")
    over = [i for i in ids if cand[i] > SETTLED_CELL_BOUND_NS or base[i] > SETTLED_CELL_BOUND_NS]
    inherited = [i for i in over if base[i] > SETTLED_CELL_BOUND_NS]
    out.append(f"cells_over_settled_bound = {len(over)} (inherited from the base: {len(inherited)}; bound {SETTLED_CELL_BOUND_NS} ns)")
    for i in over:
        move = (cand[i] / base[i] - 1) * 100
        out.append(f"  line {line_of(i)}: base {base[i]} ns, candidate {cand[i]} ns ({move:+.2f} %)")
        if base[i] <= SETTLED_CELL_BOUND_NS:
            refusals.append(f"line {line_of(i)} crosses the settled bound: {base[i]} ns on the base, {cand[i]} ns on the candidate")
        elif cand[i] > base[i] * INHERITED_SLACK:
            refusals.append(f"line {line_of(i)}, over the bound on the base already, is {move:+.2f} % slower on the candidate (more than {(INHERITED_SLACK - 1) * 100:.0f} %)")
    others = [i for i in ids if i not in set(over)]
    other_max = max((cand[i] for i in others), default=0)
    other_base_max = max((base[i] for i in others), default=0)
    if others:
        out.append(f"base_max_ns_of_the_other_cells = {other_base_max} (line {line_of(max(others, key=lambda i: base[i]))})")
        out.append(f"cand_max_ns_of_the_other_cells = {other_max} (line {line_of(max(others, key=lambda i: cand[i]))})")
    summary = (f"REGEX-PERF-AB-ADJUDICATION: {'REFUSE' if refusals else 'GREEN'} cells={len(ids)} flips={len(flips)} "
               f"over_bound={len(over)} inherited={len(inherited)} cand_max_other_ns={other_max} pooled_delta_pct={delta:+.3f}")
    return out, refusals, summary


def self_test():
    def sweep(times, verdicts=None):
        verdicts = verdicts or {}
        return {f"t:line_{n}": {"id": f"t:line_{n}", "min_ns": ns, "actual_parse": verdicts.get(n, "ok")} for n, ns in times.items()}

    plain = {1: 1000, 2: 2000, 3: 400_000}
    nest = {**plain, 4: 800_000}
    slow = {1: 1040, 2: 2080, 3: 400_000}
    arms = [
        # name, b1, c1, b2, c2, expected flips, green?, a word the one refusal must hold[, the declared ceiling: an arm
        # that moves one cell of three or four moves the geomean, so it declares a wide ceiling and tests its own rule alone]
        ("equal sweeps are green", sweep(plain), sweep(plain), sweep(plain), sweep(plain), set(), True, ""),
        ("an expected flip is green", sweep(plain), sweep(plain, {2: "fail"}), sweep(plain), sweep(plain, {2: "fail"}), {2}, True, ""),
        ("an unexpected flip refuses", sweep(plain), sweep(plain, {2: "fail"}), sweep(plain), sweep(plain, {2: "fail"}), set(), False, "unexpected [2]"),
        ("an expected flip that did not happen refuses", sweep(plain), sweep(plain), sweep(plain), sweep(plain), {2}, False, "missing [2]"),
        ("a verdict that differs between a side's two sweeps refuses", sweep(plain), sweep(plain, {2: "fail"}), sweep(plain), sweep(plain), {2}, False, "disagree"),
        ("base sweeps that part by more than 2.5 % refuse", sweep(plain), sweep(plain), sweep({1: 1100, 2: 2200, 3: 440_000}), sweep(plain), set(), False, "base sweeps part"),
        ("a cell that crosses the bound refuses", sweep(plain), sweep({**plain, 3: 430_000}), sweep(plain), sweep({**plain, 3: 430_000}), set(), False, "line 3 crosses", 50.0),
        ("the lower of the candidate's two sweeps is the reading", sweep(plain), sweep({**plain, 3: 430_000}), sweep(plain), sweep(plain), set(), True, ""),
        ("an inherited cell within 10 % is green", sweep(nest), sweep({**nest, 4: 870_000}), sweep(nest), sweep({**nest, 4: 870_000}), set(), True, "", 50.0),
        ("an inherited cell more than 10 % slower refuses", sweep(nest), sweep({**nest, 4: 890_000}), sweep(nest), sweep({**nest, 4: 890_000}), set(), False, "line 4, over the bound on the base already", 50.0),
        ("an inherited cell the candidate brings under the bound is green", sweep(nest), sweep({**nest, 4: 300_000}), sweep(nest), sweep({**nest, 4: 300_000}), set(), True, ""),
        ("sweeps that hold different cells refuse", sweep(plain), sweep(nest), sweep(plain), sweep(nest), set(), False, "same cells"),
        ("a geomean move over the ceiling refuses", sweep(plain), sweep(slow), sweep(plain), sweep(slow), set(), False, "more than the declared ceiling +1.00"),
        ("the same move under a declared ceiling of 3 % is green", sweep(plain), sweep(slow), sweep(plain), sweep(slow), set(), True, "", 3.0),
        ("a faster candidate is green", sweep(slow), sweep(plain), sweep(slow), sweep(plain), set(), True, ""),
    ]
    failed = 0
    for name, b1, c1, b2, c2, expected, want_green, word, *ceiling in arms:
        _, refusals, summary = adjudicate(b1, c1, b2, c2, expected, *ceiling)
        green = not refusals
        ok = green == want_green and ("GREEN" in summary) == want_green and (want_green or any(word in r for r in refusals))
        if want_green is False and len(refusals) != 1:
            ok = False
        print(f"  {'ok  ' if ok else 'FAIL'} {name}" + ("" if ok else f" -> {refusals} | {summary}"))
        failed += not ok
    out, _, _ = adjudicate(sweep(nest), sweep(nest), sweep(nest), sweep(nest), set())
    listed = any(line.strip().startswith("line 4: base 800000 ns, candidate 800000 ns") for line in out) and any("cand_max_ns_of_the_other_cells = 400000 (line 3)" in line for line in out)
    print(f"  {'ok  ' if listed else 'FAIL'} an inherited cell is printed with both readings, and the other cells' slowest beside it")
    failed += not listed
    print(f"REGEX-PERF-AB-ADJUDICATION-SELF-TEST: {'OK' if not failed else 'FAIL'} arms={len(arms) + 1} failed={failed}")
    return 1 if failed else 0


def main():
    if "--self-test" in sys.argv:
        return self_test()
    out_dir = Path(sys.argv[1])
    expected = set()
    if "--expected-flips" in sys.argv:
        expected = {int(x) for x in sys.argv[sys.argv.index("--expected-flips") + 1].split(",") if x}
    b1, c1, b2, c2 = (load(out_dir / f"corpus_{tag}.jsonl") for tag in ("base1", "cand1", "base2", "cand2"))
    max_delta = float(sys.argv[sys.argv.index("--max-delta-pct") + 1]) if "--max-delta-pct" in sys.argv else DEFAULT_MAX_DELTA_PCT
    out, refusals, summary = adjudicate(b1, c1, b2, c2, expected, max_delta)
    for line in out:
        print(line)
    for refusal in refusals:
        print(f"  ✗ {refusal}")
    print(summary)
    return 2 if refusals else 0


if __name__ == "__main__":
    sys.exit(main())
