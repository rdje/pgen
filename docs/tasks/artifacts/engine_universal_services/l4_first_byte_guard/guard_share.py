#!/usr/bin/env python3
"""ENGINE-UNIVERSAL-SERVICES.121 L4 — how many FAILING regex attempts the emitted first-byte guard refuses.

Joins a trace aggregate (agg_trace.py: per pattern, matched attempts and failed attempts keyed by the first byte under the
cursor, EOF = -1) with the guard table the GENERATOR emitted into a regenerated parser (`PGEN_REGEX_PATTERNS` +
`PGEN_REGEX_FIRST_BYTES`, read off generated/<grammar>_parser.rs — the shipped derivation, not a re-implementation).

A failing attempt is REFUSED by the guard when its slot is guarded and the byte is outside the set (or EOF). Every
matched attempt must have its first byte inside the set — the attempt's position is not in the trace's success line, so
that half of the soundness check is the corpus lanes' (moved=0), not this script's. Prints one summary line and the top
patterns by failed attempts. Exit 2 when a traced pattern is missing from the parser's table (a stale join).
"""
import json
import re
import sys


def rust_str(lit: str) -> str:
    # The table holds Rust string literals; the patterns use only \\, \" and plain characters.
    out, i = [], 0
    while i < len(lit):
        c = lit[i]
        if c == "\\" and i + 1 < len(lit):
            n = lit[i + 1]
            out.append({"\\": "\\", '"': '"', "n": "\n", "t": "\t", "r": "\r", "0": "\0"}.get(n, "\\" + n))
            i += 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


def table(parser_rs: str):
    src = open(parser_rs, encoding="utf-8").read()
    pm = re.search(r"const PGEN_REGEX_PATTERNS: \[&'static str; (\d+)usize\] = \[(.*?)\];\n", src, re.S)
    fm = re.search(r"const PGEN_REGEX_FIRST_BYTES: \[Option<\[u64; 4\]>; (\d+)usize\] = \[(.*?)\];\n", src, re.S)
    if not pm or not fm:
        sys.exit(f"!! {parser_rs}: the pattern table or the first-byte table is missing (regenerated with L4?)")
    pats = [rust_str(m) for m in re.findall(r'"((?:[^"\\]|\\.)*)"', pm.group(2))]
    rows = []
    for item in re.finditer(r"Some\s*\(\s*\[([^\]]*)\]\s*\)|None", fm.group(2)):
        if item.group(0) == "None":
            rows.append(None)
        else:
            words = [int(w.strip().removesuffix("u64")) for w in item.group(1).split(",") if w.strip()]
            assert len(words) == 4, item.group(0)
            rows.append(words)
    assert len(pats) == int(pm.group(1)) == len(rows), (len(pats), pm.group(1), len(rows))
    return dict(zip(pats, rows))


def main() -> int:
    agg = json.load(open(sys.argv[1]))
    guard = table(sys.argv[2])
    missing = sorted((set(agg["matched"]) | set(agg["failed"])) - set(guard))
    if missing:
        print(f"!! {len(missing)} traced patterns are not in {sys.argv[2]}'s table: {missing[:3]}")
        return 2
    failed_total = refused_total = unguarded_fail = 0
    per = []
    for pattern, by_byte in agg["failed"].items():
        words = guard[pattern]
        f = sum(by_byte.values())
        r = 0
        if words is not None:
            for key, n in by_byte.items():
                b = int(key)
                if b < 0 or not (words[b >> 6] >> (b & 63)) & 1:
                    r += n
        else:
            unguarded_fail += f
        failed_total += f
        refused_total += r
        per.append((f, r, words is not None, pattern))
    matched_total = sum(agg["matched"].values())
    attempts = failed_total + matched_total
    guarded_slots = sum(1 for w in guard.values() if w is not None)
    print(f"GUARD-SHARE: source={agg['source']} slots={len(guard)} guarded={guarded_slots} attempts={attempts} "
          f"failed={failed_total} refused_by_guard={refused_total} ({100.0 * refused_total / max(failed_total, 1):.1f} % of "
          f"the failures, {100.0 * refused_total / max(attempts, 1):.1f} % of the attempts) failed_on_unguarded={unguarded_fail}")
    for f, r, g, pattern in sorted(per, reverse=True)[:12]:
        shown = pattern if len(pattern) <= 60 else pattern[:57] + "..."
        print(f"   failed={f:>8} refused={r:>8} {'guarded  ' if g else 'UNGUARDED'} {shown}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
