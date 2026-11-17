#!/usr/bin/env python3
"""Per rule, over stored certificate runs: how often a forced probe parsed and was read as something else.

Usage (from the repository root):
    python3 docs/tasks/artifacts/sv_corpus_grad/cert_probe_misses/probe_table.py [--rule NAME] DIR [DIR ...]

Each DIR holds `seed<N>.log` files written by `run.sh` (the certificate under `PGEN_CERT_COVERAGE_DEBUG_PROBES=1`). A log
holds one run per configuration: the base configuration's probes stand before its `CERTIFICATE-COVERAGE:` line, the union
configurations' probes before the `CERTIFICATE-COVERAGE-UNION:` line. All the directories given are read as one population.

Prints one row per rule that some run probed three times without a witness, or that no probe witnessed in some run, and one
`CERT-PROBE-MISSES:` line. With `--rule NAME` it also classes that rule's missed probes by the sample's own text: whether a
`//` stands on the line before the rule's `@sample` text, or only layout does.
"""
import argparse
import collections
import glob
import re
import sys

PROBE = re.compile(r"\[[a-z-]+-probe\] rule='([^']+)' parsed=(\w+) witnessed_target=(\w+) sample=(\".*\")\s*$")
UNKNOWN = re.compile(r"UNKNOWN rules \(\d+ of \d+ shown\): \[(.*)\]")


def unescape(debug_string: str) -> str:
    return bytes(debug_string[1:-1], "utf-8").decode("unicode_escape")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--rule")
    ap.add_argument("--sample-text", default="/* c \\\n", help="the opening of the rule's @sample, as the probe writes it")
    ap.add_argument("dirs", nargs="+")
    args = ap.parse_args()

    runs = collections.defaultdict(list)  # rule -> [(misses before a witness, witnessed)]
    left_unknown = collections.Counter()
    classes = collections.Counter()
    logs = sections = base_lines = base_certified = refused = 0
    for d in args.dirs:
        paths = sorted(glob.glob(f"{d}/seed*.log"))
        if not paths:
            print(f"probe_table: {d} holds no seed*.log", file=sys.stderr)
            return 2
        for path in paths:
            logs += 1
            current = {}

            def flush():
                nonlocal sections
                if current:
                    sections += 1
                for rule, (misses, witnessed) in current.items():
                    runs[rule].append((misses, witnessed))
                current.clear()

            for line in open(path, encoding="utf-8", errors="replace"):
                if line.startswith("CERTIFICATE-COVERAGE:"):
                    base_lines += 1
                    base_certified += "fully_certified=true" in line
                    refused += "sample_parse_failures=0" not in line
                if line.startswith("CERTIFICATE-COVERAGE"):
                    flush()
                m = PROBE.search(line)
                if m:
                    entry = current.setdefault(m.group(1), [0, False])
                    if m.group(3) == "true":
                        entry[1] = True
                    elif not entry[1]:
                        entry[0] += 1
                    if args.rule == m.group(1):
                        if m.group(3) == "true":
                            classes["witnessed"] += 1
                        else:
                            sample = unescape(m.group(4))
                            head = sample[: sample.find(args.sample_text)]
                            body = re.sub(r"^`define\s+[A-Za-z_$0-9]+(\([^)]*\))?", "", head)
                            bare = re.sub(r"/\*.*?\*/", "", body)
                            if "//" in bare:
                                classes["missed_after_a_line_comment"] += 1
                            elif bare.strip() == "":
                                classes["missed_after_layout_only"] += 1
                            else:
                                classes["missed_otherwise"] += 1
                u = UNKNOWN.search(line)
                if u:
                    for rule in re.findall(r'"([^"]+)"', u.group(1)):
                        left_unknown[rule] += 1
            flush()

    rows = []
    for rule, lst in runs.items():
        never = sum(1 for _, witnessed in lst if not witnessed)
        worst = max(misses for misses, _ in lst)
        rows.append((never, worst, sum(m for m, _ in lst), len(lst), rule))
    rows.sort(reverse=True)
    print("rule | runs that probed it | probes missed | most misses in one run | runs where no probe witnessed it | runs left UNKNOWN")
    three = none = 0
    for never, worst, missed, probed, rule in rows:
        if worst >= 3 or never:
            three += worst >= 3
            none += never > 0
            print(f"{rule} | {probed} | {missed} | {worst} | {never} | {left_unknown.get(rule, 0)}")
    if args.rule:
        total = sum(classes.values())
        print(f"CERT-PROBE-CLASSES: rule={args.rule} probes={total} " + " ".join(f"{k}={classes.get(k, 0)}" for k in (
            "witnessed", "missed_after_a_line_comment", "missed_after_layout_only", "missed_otherwise")))
    print(f"CERT-PROBE-MISSES: logs={logs} base_runs={base_lines} base_fully_certified={base_certified} runs_with_a_refused_sample={refused} "
          f"runs_with_probes={sections} rules_probed={len(runs)} rules_with_three_misses_in_a_run={three} "
          f"rules_no_probe_witnessed_in_some_run={none} rules_left_unknown={len(left_unknown)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
