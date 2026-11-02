#!/usr/bin/env python3
"""ENGINE-UNIVERSAL-SERVICES.121 L4 — the FAIL share of every regex terminal, read off a parse trace.

Reads a generated parser's trace on stdin (PGEN_TRACE_VERBOSITY=low or medium, PROTOCOL graph) and counts, per regex
PATTERN, the attempts that matched (`✅ Regex '<p>' matched`, medium and up) and the attempts that failed
(`❌ Regex '<p>' no match at position N (next: '<preview>')`, low and up), the failures keyed by the FIRST BYTE under
the cursor (the preview's first character, UTF-8 encoded; EOF as -1). Writes one JSON document:

  {"source": <label>, "matched": {pattern: n}, "failed": {pattern: {first_byte: n}}}

The first-byte key is what L4's guard decides on, so a later join with the emitted first-set table gives the exact
share of failing attempts the guard rejects before the regex engine runs. Lines are matched by their fixed message
text, which `match_regex_slot` emits (`ast_based_generator.rs`); a line that carries `Regex '` but matches neither
form is COUNTED as unparsed and reported, never dropped silently.
"""
import json
import re
import sys

OK = re.compile(r"✅ Regex '(.*)' matched at position (\d+) \(len (\d+)\)")
NO = re.compile(r"❌ Regex '(.*)' no match at position (\d+) \(next: '(.*)$")


def main() -> int:
    label = sys.argv[1]
    out = sys.argv[2]
    matched: dict[str, int] = {}
    failed: dict[str, dict[int, int]] = {}
    unparsed = 0
    total = 0
    for raw in sys.stdin.buffer:
        if b"Regex '" not in raw:
            continue
        line = raw.decode("utf-8", errors="replace").rstrip("\n")
        total += 1
        m = OK.search(line)
        if m:
            matched[m.group(1)] = matched.get(m.group(1), 0) + 1
            continue
        m = NO.search(line)
        if m:
            preview = m.group(3)
            if preview.startswith("<EOF>"):
                key = -1
            elif preview == "":
                # the preview began with a newline: the trace line ends right after `next: '`
                key = 0x0A
            else:
                key = preview[0].encode("utf-8")[0]
            per = failed.setdefault(m.group(1), {})
            per[key] = per.get(key, 0) + 1
            continue
        unparsed += 1
    json.dump(
        {"source": label, "regex_lines": total, "unparsed": unparsed, "matched": matched,
         "failed": {p: {str(k): v for k, v in sorted(d.items())} for p, d in failed.items()}},
        open(out, "w"), indent=1, sort_keys=True)
    fails = sum(sum(d.values()) for d in failed.values())
    oks = sum(matched.values())
    print(f"AGG-TRACE: source={label} regex_lines={total} matched={oks} failed={fails} unparsed={unparsed} "
          f"patterns={len(set(matched) | set(failed))}")
    return 0 if unparsed == 0 else 2


if __name__ == "__main__":
    sys.exit(main())
