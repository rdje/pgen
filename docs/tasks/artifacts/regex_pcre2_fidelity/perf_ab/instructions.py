#!/usr/bin/env python3
"""Instructions retired by `regex_perf_probe`, probe against probe: the reading a timing A/B cannot give.

Leaf ENGINE-UNIVERSAL-SERVICES.134 (reopened and repaired by PGEN-REGEX-PCRE2-0063) and REGEX-PCRE2-FIDELITY ROUTED-IN-5.

WHY. `run_ab.sh` + `adjudicate.py` compare seconds. On this host two sweeps of ONE probe part by 0.2 % to 1.4 %, so a
change of one percent is inside what the instrument cannot tell from the host. The count of instructions a process
retires depends far less on the host's load. On a quiet host two runs of one probe on one corpus agree to about one
part in 100,000; beside other sessions' builds, two runs of a 0.2-second corpus parted by up to 0.4 %. So each count
here is the LOWEST of three runs (load only adds), and the largest spread seen is printed: read a difference against
it. A change that adds work shows as a count that moved; a change that only moved the compiler's layout shows as a
count that did not. It is read BESIDE the A/B, never instead of it: a count says how much work, not how long it takes.

WHAT IT RUNS. Each probe on each corpus under `/usr/bin/time -l` (macOS), with a fixed number of parses per pattern
(`--samples 300 --warmup 30`), three times. The corpora, written into OUT_DIR:
  - the PCRE2 oracle's patterns that hold no backslash, and those that hold one (two files);
  - ten tiny patterns, 1,500 lines each, so that one construct is the whole parse.
The harness around a parse (reading the corpus, the timer, the output) is in every count; it is the same code in two
probes built from one tree, so a DIFFERENCE between two probes is the parser's. A pattern whose verdict differs between
two probes does different work by design: read the tiny patterns, whose verdicts do not move, before the oracle's.

USAGE
    python3 instructions.py OUT_DIR BASE_PROBE CAND_PROBE [CAND_PROBE …]
OUT_DIR is a scratch directory under rust/target. Prints one row per corpus and probe, then
    REGEX-PERF-INSTRUCTIONS: probes=N corpora=M max_repeat_spread_pct=S <probe>:no_backslash=±X%,backslash=±Y% …
and writes OUT_DIR/instructions.json (for each corpus: the parses, and each probe's lowest count).
Exit 0 always when the runs complete; it adjudicates nothing. Exit 2 on a platform without `/usr/bin/time -l`.
"""
import json
import platform
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
ORACLE = ROOT / "regex_corpus_bundle/corpus/pcre2/canonical/pcre2_compile_oracle_cases.jsonl"
SAMPLES, WARMUP, LINES, REPEATS = 300, 30, 1500, 3
TINY = [
    ("letter", "a"),
    ("six_letters", "abcdef"),
    ("shorthand", "\\d"),
    ("class", "[a-z]"),
    ("group", "(a)"),
    ("three_groups", "(a)(b)(c)"),
    ("six_groups", "(a)(b)(c)(d)(e)(f)"),
    ("named_group", "(?<n>a)"),
    ("option", "(?i)a"),
    ("conditional", "(a)(?(1)b|c)"),
]


def write_corpora(out_dir: Path):
    corpora = []
    rows = [json.loads(line) for line in ORACLE.read_text(encoding="utf-8").split("\n") if line.strip()]
    for name, keep in (("oracle_no_backslash", lambda p: "\\" not in p), ("oracle_backslash", lambda p: "\\" in p)):
        selected = [row for row in rows if keep(row["pattern"])]
        path = out_dir / f"{name}.jsonl"
        path.write_text("".join(json.dumps(row, ensure_ascii=False) + "\n" for row in selected), encoding="utf-8")
        corpora.append((name, path, len(selected)))
    for name, pattern in TINY:
        path = out_dir / f"tiny_{name}.jsonl"
        row = {"pattern": pattern, "expected": {"parse": "ok"}, "flavor": "pcre2", "source": "instructions", "tier": "x",
               "compile": {}, "subjects": [], "tags": [], "notes": "", "wrapper": None}
        path.write_text("".join(json.dumps({"id": f"tiny:{name}:line_{k + 1}", **row}) + "\n" for k in range(LINES)),
                        encoding="utf-8")
        corpora.append((f"tiny `{pattern}`", path, LINES))
    return corpora


def instructions(probe: Path, corpus: Path, out_dir: Path) -> int:
    run = subprocess.run(
        ["/usr/bin/time", "-l", str(probe), "--corpus-jsonl", str(corpus), "--out-jsonl", str(out_dir / "_out.jsonl"),
         "--samples", str(SAMPLES), "--warmup", str(WARMUP)],
        capture_output=True, text=True)
    found = re.search(r"^\s*(\d+)\s+instructions retired", run.stderr, re.M)
    if run.returncode != 0 or not found:
        sys.exit(f"instructions.py: {probe} on {corpus.name}: rc={run.returncode}, no count in the output of time -l")
    return int(found.group(1))


def main() -> int:
    if platform.system() != "Darwin" or not Path("/usr/bin/time").is_file():
        print("instructions.py: needs `/usr/bin/time -l` (macOS); on another platform read the count with its own tool")
        return 2
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    out_dir = Path(sys.argv[1])
    out_dir.mkdir(parents=True, exist_ok=True)
    probes = [Path(arg) for arg in sys.argv[2:]]
    for probe in probes:
        if not probe.is_file():
            sys.exit(f"instructions.py: no probe at {probe}")
    corpora = write_corpora(out_dir)
    spread = 0.0
    summary = {probe: {} for probe in probes[1:]}
    record = {"samples": SAMPLES, "warmup": WARMUP, "repeats": REPEATS, "probes": [str(probe) for probe in probes], "corpora": []}
    print(f"instructions retired per parse ({SAMPLES} + {WARMUP} parses of each pattern, the lowest of {REPEATS} runs; the harness is in every count)")
    print(f"base: {probes[0]}")
    for name, path, lines in corpora:
        parses = lines * (SAMPLES + WARMUP)
        counts = []
        for probe in probes:
            runs = [instructions(probe, path, out_dir) for _ in range(REPEATS)]
            spread = max(spread, (max(runs) - min(runs)) / min(runs) * 100)
            counts.append(min(runs))
        record["corpora"].append({"name": name, "parses": parses, "instructions": counts})
        cells = [f"{counts[0] / parses:>10.1f}"]
        for probe, count in zip(probes[1:], counts[1:]):
            delta_pct = (count / counts[0] - 1) * 100
            cells.append(f"{(count - counts[0]) / parses:>+9.1f} ({delta_pct:+.3f} %)")
            if name.startswith("oracle_"):
                summary[probe][name[len("oracle_"):]] = delta_pct
        print(f"  {name:<28} " + " | ".join(cells))
    tail = " ".join(f"{probe.name}:" + ",".join(f"{key}={value:+.3f}%" for key, value in cells.items())
                    for probe, cells in summary.items())
    record["max_repeat_spread_pct"] = spread
    (out_dir / "instructions.json").write_text(json.dumps(record, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"REGEX-PERF-INSTRUCTIONS: probes={len(probes)} corpora={len(corpora)} max_repeat_spread_pct={spread:.4f} {tail}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
