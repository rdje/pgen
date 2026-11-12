#!/usr/bin/env python3
"""CLOSED-LOOP-STRESS: does a grammar's generator write text its own generated parser refuses?

The family's closure gates read the loop at ONE pinned seed and about 700 samples, so a disagreement that occurs once in
several thousand samples is invisible until a grammar edit moves the stream onto it (SV-CORPUS-GRAD.13c.2v.22, release
1.0.11: one refused sample turned the pinned closure surface false, after 2 h 43 min of chain). This runs the same filter
over many more samples: `ast_pipeline GRAMMAR --generate-stimuli --validate-parseability` at the grammar's full entry rule,
once per seed, and shows where the parser stopped on each refused sample.

  python3 closed_loop_stress.py [--grammar G] [--count 4000] [--seeds 1,2,3,4] [--profile P] [--bin B] [--probe P] [--out DIR]
                                [--max-depth N] [--require-no-dead-branch]

Prints one row per refused sample and `CLOSED-LOOP-STRESS: grammar=… profile=… samples=N refused=R`. Exit 1 if R > 0.

WHAT THE SAMPLES REACH (SV-CORPUS-GRAD.13c.2v.40, 2026-11-12). When an alternative the generator picked cannot be completed
inside its depth budget, it writes a sibling instead and says nothing. At the default budget, from the file entry, every
attempt at a 1800-2023 parenthesized condition ended that way: `refused=0 of 48,000` was a statement about text that held
none. So each seed also writes the generator's own branch record (`--coverage-output`), and the summary line carries
`branches_succeeded=S of T` and `dead_branches=D`: D counts the branches picked in some seed and completed in none, each
printed with the generator's reason. `--max-depth N` sets the budget; `--require-no-dead-branch` makes D > 0 an exit 1. The
GENERATOR reads the grammar file at run time and the PARSER is the one compiled into the binary, so a grammar edit that
only declares generation (`@sample`, `[>! … ]`) can be screened before the rebuild. The reading names a run's bytes; it
is an instrument, not a gate: the pinned gates remain the contract.
"""
import argparse, json, os, re, subprocess, sys, tempfile
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "..", ".."))

def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--grammar", default="grammars/systemverilog_preprocessor.ebnf")
    ap.add_argument("--count", default="4000")
    ap.add_argument("--seeds", default="1,2,3,4")
    ap.add_argument("--profile")
    ap.add_argument("--bin", default="rust/target/debug/ast_pipeline")
    ap.add_argument("--probe", default="rust/target/debug/parseability_probe")
    ap.add_argument("--out")
    ap.add_argument("--max-depth")
    ap.add_argument("--require-no-dead-branch", action="store_true")
    a = ap.parse_args()
    os.chdir(ROOT)
    out = a.out or tempfile.mkdtemp(prefix="closed_loop_", dir="rust/target")
    os.makedirs(out, exist_ok=True)
    family = os.path.splitext(os.path.basename(a.grammar))[0]
    prof = ["--grammar-profile", a.profile] if a.profile else []
    parse_prof = ["--profile", a.profile] if a.profile else []
    depth = ["--max-depth", a.max_depth] if a.max_depth else []
    samples = refused = shown = 0
    picked, completed, reasons = {}, {}, {}
    for seed in a.seeds.split(","):
        report = os.path.join(out, f"seed{seed}.json")
        coverage = os.path.join(out, f"seed{seed}.coverage.json")
        r = subprocess.run([a.bin, a.grammar, "--generate-stimuli", "--count", a.count, "--seed", seed, *prof, *depth,
                            "--validate-parseability", "--enforce-word-boundary-spacing", "--coverage-output", coverage,
                            "--parseability-report-json", report, "--output", report + ".txt"],
                           capture_output=True, text=True)
        if r.returncode:
            print(f"seed {seed}: rc {r.returncode}: {r.stderr[-300:]}", file=sys.stderr)
            return 2
        for group, record in json.load(open(coverage))["branch_groups"].items():
            for index in range(record["total_branches"]):
                branch = (group, index)
                picked[branch] = picked.get(branch, 0) + record["selected_counts"][index]
                completed[branch] = completed.get(branch, 0) + record["success_counts"][index]
                for reason, n in record["failure_reasons"][index].items():
                    reasons.setdefault(branch, {})[reason] = reasons.get(branch, {}).get(reason, 0) + n
        d = json.load(open(report))
        samples += d["summary"]["accepted"] + d["summary"]["parser_rejections"]
        refused += d["summary"]["parser_rejections"]
        for c in d.get("counterexamples", []):
            f = os.path.join(out, f"refused{shown}.sv")
            shown += 1
            open(f, "w", newline="").write(c["sample"])
            p = subprocess.run([a.probe, "--parse", family, f, *parse_prof], capture_output=True, text=True)
            m = re.search(r"furthest_position=(\d+)", p.stdout + p.stderr)
            at = int(m.group(1)) if m else -1
            s = c["sample"]
            print(f"seed={seed} {f} furthest={at}\n  before: {s[max(0, at - 100):at]!r}\n  after:  {s[at:at + 50]!r}")
    dead = sorted(branch for branch, n in picked.items() if n and not completed[branch])
    for group, index in dead[:24]:
        why = max(reasons.get((group, index), {"no reason recorded": 0}).items(), key=lambda kv: kv[1])
        print(f"  dead branch {group}#{index}: picked {picked[(group, index)]} times, completed 0; most often: {why[0][:150]}")
    print(f"CLOSED-LOOP-STRESS: grammar={family} profile={a.profile or 'default'} samples={samples} refused={refused} "
          f"max_depth={a.max_depth or 'default'} branches_succeeded={sum(1 for n in completed.values() if n)} of {len(completed)} "
          f"dead_branches={len(dead)} out={out}")
    return 1 if refused or (dead and a.require_no_dead_branch) else 0

if __name__ == "__main__":
    sys.exit(main())
