#!/usr/bin/env python3
"""How the regex parser's time grows with the length and the depth of a construct: seven families of patterns at eight
sizes, through two `regex_perf_probe` binaries, side by side.

    scale.py BASE_PROBE CAND_PROBE OUT_DIR

The performance guardrail (run_ab.sh, adjudicate.py) times the PCRE2 oracle's patterns, which are short: a change that
makes a construct quadratic in its length passes it. REGEX-PCRE2-FIDELITY ROUTED-IN-5, part 3 (2026-11-23): a candidate
for the extended class `(?[ … ])` read +1.07 % on the oracle and 800 operands in 5.4 ms where the release before it took
0.045 ms. This reads the growth directly.

Families (n = 5 … 800):
    chain      (?[\\n+\\n+ … \\n])      an extended class of n operands
    leaf       (?[[aaa…a]])            a nested class of n members
    blank      (?[   …   \\n])          n blanks before one operand
    class      [aaa…a]                 an ordinary class of n members, for scale
    nest       (?[((( … \\n … )))])     n parentheses around one operand (PCRE2 refuses more than 14)
    nestchain  (?[\\n+(\\n+( … )))])    n levels, an operand at each
    group      ((( … a … )))           n ordinary groups, for scale

Prints, per family, the minimum time of a parse at each size for the candidate and, in brackets, the base, and the
ratio of n=800 to n=100: about 8 is linear, about 64 quadratic. A size a probe refuses is marked. Nothing is judged:
read the table. OUT_DIR (under rust/target) receives the cases and each probe's rows; nothing here is tracked."""
import json, subprocess, sys
from pathlib import Path

SIZES = (5, 10, 20, 50, 100, 200, 400, 800)
FAMILIES = {
    "chain": lambda n: "(?[" + "\\n+" * (n - 1) + "\\n])",
    "leaf": lambda n: "(?[[" + "a" * n + "]])",
    "blank": lambda n: "(?[" + " " * n + "\\n])",
    "class": lambda n: "[" + "a" * n + "]",
    "nest": lambda n: "(?[" + "(" * n + "\\n" + ")" * n + "])",
    "nestchain": lambda n: "(?[" + "\\n+(" * n + "\\n" + ")" * n + "])",
    "group": lambda n: "(" * n + "a" + ")" * n,
}


def main():
    if len(sys.argv) != 4:
        sys.exit("usage: scale.py BASE_PROBE CAND_PROBE OUT_DIR")
    base, cand, out = sys.argv[1], sys.argv[2], Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)
    cases = out / "cases.jsonl"
    rows = [{"id": f"scale:{kind}:line_{n}", "flavor": "pcre2", "tier": "canonical", "pattern": make(n),
             "expected": {"parse": "ok"}} for n in SIZES for kind, make in FAMILIES.items()]
    cases.write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rows), encoding="utf-8")
    read = {}
    for tag, probe in (("base", base), ("cand", cand)):
        rows_out = out / f"{tag}.jsonl"
        r = subprocess.run([probe, "--corpus-jsonl", str(cases), "--out-jsonl", str(rows_out)], capture_output=True, text=True)
        if r.returncode != 0 or not rows_out.is_file():
            sys.exit(f"SCALE: REFUSED: {probe} did not read the cases (rc={r.returncode}): {(r.stdout + r.stderr)[-300:]}")
        read[tag] = {json.loads(l)["id"]: json.loads(l) for l in rows_out.read_text(encoding="utf-8").split("\n") if l.strip()}
        if set(read[tag]) != {r["id"] for r in rows}:
            sys.exit(f"SCALE: REFUSED: {probe} returned {len(read[tag])} rows for {len(rows)} cases")
    print("minimum time of one parse in µs: candidate [base]; `refused` where a probe does not accept the pattern")
    for kind in FAMILIES:
        cells = []
        for n in SIZES:
            c, b = read["cand"][f"scale:{kind}:line_{n}"], read["base"][f"scale:{kind}:line_{n}"]
            show = lambda row: f"{int(row['min_ns']) / 1000:.1f}" if row["actual_parse"] == "ok" else "refused"
            cells.append(f"n={n}: {show(c)} [{show(b)}]")
        lo, hi = read["cand"][f"scale:{kind}:line_100"], read["cand"][f"scale:{kind}:line_800"]
        growth = f"x{int(hi['min_ns']) / int(lo['min_ns']):.1f}" if lo["actual_parse"] == hi["actual_parse"] == "ok" else "n/a"
        print(f"SCALE {kind:10s} n=100 -> n=800 {growth:>6s} | " + " | ".join(cells))
    print(f"SCALE-DONE families={len(FAMILIES)} sizes={len(SIZES)} out={out}")


if __name__ == "__main__":
    main()
