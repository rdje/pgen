#!/usr/bin/env python3
"""SVPP-TARGET-DRIVE: under one profile, does STEERED generation complete every branch the engine calls reachable, and does the
parser accept every sample it then writes?

WHY (SV-CORPUS-GRAD.13c.2v.44, 2026-11-12). The random stress (`closed_loop_stress.py`) never writes a later alternative of a
rule the grammar declares `@branch_policy: ordered`, nor anything reachable only through one: the generator takes such a rule's
first alternative wherever it completes. Under each of the four profiles that is every reachable branch the stress never picks
(18 or 19 of them: a malformed directive inside a conditional group, and the second form of a usage's arguments). The family's
quality gate does steer generation at each branch, and completes them all, under the DEFAULT profile only. Nothing steered
generation under `sv_2023`, `sv_2023_tolerant` or `verilog_2005`. This does, with the engine's own two services (and see WHAT
IT DOES NOT SHOW, below, before reading its count as the parser's):

  1. the reach report:  ast_pipeline GRAMMAR --generate-stimuli --count 1 --grammar-profile P --gap-report-json gap.json
  2. the target drive:  ast_pipeline GRAMMAR --generate-stimuli --grammar-profile P --target-report-input gap.json
                        --validate-parseability --coverage-output coverage.json --parseability-report-json report.json

and reads three things from what they wrote: every branch the report calls reachable was completed; no branch it calls
unreachable was completed (the report and the generator would then disagree); the parser refused no sample.

  python3 target_drive.py --profile P [--grammar G] [--bin B] [--out DIR] [--seed 3] [--max-attempts 6000]
  python3 target_drive.py --reread --profile P --out DIR      the same verdict from a stored run, no binary
  python3 target_drive.py --self-test

Prints `SVPP-TARGET-DRIVE: grammar=… profile=… branches=T completed=C report_reachable=R reachable_not_completed=N
unreachable_but_completed=U samples_accepted=A parser_rejections=X generation_errors=E out=DIR`.
EXIT 0 clean; 1 a finding (N, U, X or E above zero, or no sample accepted: an empty drive proves nothing); 2 refused (a binary
failed, a file is missing, or the two reports do not describe the same branches).

What it is not: a count of refused RANDOM samples (the stress is), and not a proof about text no branch names. The parser is
the one compiled into the binary; the generator reads the grammar file.

WHAT IT DOES NOT SHOW, MEASURED THE DAY IT WAS WRITTEN: that the parser READ each construct. The drive counts a branch
completed when the generator finished it, also in a helper probe written from a sub-rule, which is not a file-level sample
(`alternate_entry_attempts` in the report: 87 to 145 a profile, 12 to 20 of them refused as files and kept for their
coverage). And text written from a later alternative of an ordered rule is read by the parser through the earlier
alternative wherever that one matches. The steered samples of all four profiles, parsed by the release probe, hold NO
malformed-directive item. So this step proves the generator's reach equals the reach report's, and that every steered
file-level sample parses. What generation cannot put before the parser is pinned by the bank and counted by
`malformed_directive_census.py`.
"""
import argparse, json, os, shutil, subprocess, sys, tempfile
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "..", ".."))

class Refused(Exception):
    pass

def verdict(gap, coverage, report):
    """The counts of the summary line and the branches behind N and U, from the three files' contents."""
    summary = gap["summary"]
    gone = {(t["group_key"], t["branch_index"]) for t in gap["unreachable_branch_debt"]}
    if len(gone) != summary["unreachable_branches"]:
        raise Refused(f"the reach report lists {len(gone)} unreachable branches and its summary says {summary['unreachable_branches']}")
    done = {(group, i): rec["success_counts"][i] for group, rec in coverage["branch_groups"].items() for i in range(rec["total_branches"])}
    if len(done) != summary["total_branches"] or not gone <= set(done):
        raise Refused(f"the drive's record holds {len(done)} branches and the reach report {summary['total_branches']}: not the same grammar or profile")
    left = sorted(b for b, n in done.items() if not n and b not in gone)
    wrong = sorted(b for b in gone if done[b])
    counts = report["summary"]
    return {"branches": len(done), "completed": sum(1 for n in done.values() if n), "report_reachable": len(done) - len(gone),
            "reachable_not_completed": len(left), "unreachable_but_completed": len(wrong), "samples_accepted": counts["accepted"],
            "parser_rejections": counts["parser_rejections"], "generation_errors": counts["generation_errors"]}, left, wrong

def load(path):
    if not os.path.isfile(path):
        raise Refused(f"no {path}")
    return json.load(open(path, encoding="utf-8"))

def self_test() -> int:
    good = bad = 0
    def arm(title, ok):
        nonlocal good, bad
        good, bad = good + bool(ok), bad + (not ok)
        print(f"  {'PASS' if ok else 'FAIL'}  {title}")
    base = tempfile.mkdtemp(prefix="target_drive_selftest_", dir=os.path.join(ROOT, "rust", "target"))
    def run(name, done, gone, accepted=40, rejections=0, errors=0, summary_unreachable=None, total=None, drop=None):
        """done: {group: [success counts]}; gone: [(group, index)] the reach report calls unreachable."""
        out = os.path.join(base, name)
        os.makedirs(out)
        branches = sum(len(v) for v in done.values())
        json.dump({"summary": {"total_branches": branches if total is None else total,
                               "unreachable_branches": len(gone) if summary_unreachable is None else summary_unreachable},
                   "unreachable_branch_debt": [{"group_key": g, "branch_index": i} for g, i in gone]}, open(os.path.join(out, "gap.json"), "w"))
        json.dump({"branch_groups": {g: {"total_branches": len(v), "success_counts": v} for g, v in done.items()}},
                  open(os.path.join(out, "coverage.json"), "w"))
        json.dump({"summary": {"accepted": accepted, "parser_rejections": rejections, "generation_errors": errors}},
                  open(os.path.join(out, "report.json"), "w"))
        if drop:
            os.remove(os.path.join(out, drop))
        r = subprocess.run([sys.executable, os.path.abspath(__file__), "--reread", "--profile", "p", "--out", out], capture_output=True, text=True)
        return r.returncode, r.stdout
    try:
        rc, text = run("clean", {"a::root": [3, 1], "b::root": [0, 2]}, [("b::root", 0)])
        arm("every reachable branch completed, nothing refused: clean, and the line holds each count",
            rc == 0 and " profile=p branches=4 completed=3 report_reachable=3 reachable_not_completed=0 unreachable_but_completed=0 "
            "samples_accepted=40 parser_rejections=0 generation_errors=0 " in text)
        rc, text = run("left", {"a::root": [3, 0], "b::root": [0, 2]}, [("b::root", 0)])
        arm("a reachable branch the drive did not complete is a finding, and it is named",
            rc == 1 and "reachable_not_completed=1 " in text and "reachable, not completed: a::root#1" in text)
        rc, text = run("wrong", {"a::root": [3, 1], "b::root": [5, 2]}, [("b::root", 0)])
        arm("a branch the report calls unreachable and the drive completed is a finding, and it is named",
            rc == 1 and "unreachable_but_completed=1 " in text and "called unreachable, completed: b::root#0" in text)
        rc, text = run("refused", {"a::root": [3, 1]}, [], rejections=1)
        arm("one sample the parser refused is a finding", rc == 1 and "parser_rejections=1 " in text)
        rc, text = run("errors", {"a::root": [3, 1]}, [], errors=2)
        arm("a generation error is a finding", rc == 1 and "generation_errors=2 " in text)
        rc, text = run("empty", {"a::root": [3, 1]}, [], accepted=0)
        arm("a drive that had no sample accepted proves nothing: a finding", rc == 1 and "samples_accepted=0 " in text)
        rc, text = run("short_list", {"a::root": [3, 1], "b::root": [0, 2]}, [("b::root", 0)], summary_unreachable=2)
        arm("a reach report whose list and summary disagree is refused, with no summary line", rc == 2 and "SVPP-TARGET-DRIVE:" not in text)
        rc, text = run("other_grammar", {"a::root": [3, 1]}, [], total=9)
        arm("a record and a report of different branch counts are refused", rc == 2 and "SVPP-TARGET-DRIVE:" not in text)
        rc, text = run("foreign_branch", {"a::root": [3, 1]}, [("z::root", 0)], total=2)
        arm("an unreachable branch the record does not hold is refused", rc == 2 and "SVPP-TARGET-DRIVE:" not in text)
        rc, text = run("missing", {"a::root": [3, 1]}, [], drop="coverage.json")
        arm("a missing branch record is refused, not read as clean", rc == 2 and "SVPP-TARGET-DRIVE:" not in text)
        rc, text = run("missing_report", {"a::root": [3, 1]}, [], drop="report.json")
        arm("a missing parseability report is refused, not read as nothing refused", rc == 2 and "SVPP-TARGET-DRIVE:" not in text)
    finally:
        shutil.rmtree(base, ignore_errors=True)
    print(f"SVPP-TARGET-DRIVE-SELF-TEST: pass={good} fail={bad}")
    return 1 if bad else 0

def main() -> int:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    ap = argparse.ArgumentParser()
    ap.add_argument("--grammar", default="grammars/systemverilog_preprocessor.ebnf")
    ap.add_argument("--profile", required=True)
    ap.add_argument("--bin", default="rust/target/debug/ast_pipeline")
    ap.add_argument("--out")
    ap.add_argument("--seed", default="3")
    ap.add_argument("--max-attempts", default="6000")
    ap.add_argument("--reread", action="store_true")
    a = ap.parse_args()
    os.chdir(ROOT)
    if a.reread and not a.out:
        print("--reread needs --out, the directory a previous run wrote", file=sys.stderr)
        return 2
    out = a.out or tempfile.mkdtemp(prefix="target_drive_", dir="rust/target")
    os.makedirs(out, exist_ok=True)
    gap, coverage, report = (os.path.join(out, name) for name in ("gap.json", "coverage.json", "report.json"))
    if not a.reread:
        steps = (("reach report", [a.bin, a.grammar, "--generate-stimuli", "--count", "1", "--seed", "1", "--grammar-profile", a.profile,
                                   "--output", os.path.join(out, "reach_sample.txt"), "--coverage-output", os.path.join(out, "reach_coverage.json"),
                                   "--gap-report-json", gap, "--gap-report-text", os.path.join(out, "gap.txt")]),
                 ("target drive", [a.bin, a.grammar, "--generate-stimuli", "--seed", a.seed, "--grammar-profile", a.profile,
                                   "--validate-parseability", "--enforce-word-boundary-spacing", "--parseability-report-json", report,
                                   "--target-report-input", gap, "--target-max-attempts", a.max_attempts,
                                   "--output", os.path.join(out, "samples.txt"), "--coverage-output", coverage]))
        for name, command in steps:
            r = subprocess.run(command, capture_output=True, text=True)
            if r.returncode:
                print(f"{name}: rc {r.returncode}: {r.stderr[-300:]}", file=sys.stderr)
                return 2
    try:
        counts, left, wrong = verdict(load(gap), load(coverage), load(report))
    except Refused as why:
        print(f"target_drive: REFUSED - {why}", file=sys.stderr)
        return 2
    for group, index in left[:24]:
        print(f"  reachable, not completed: {group}#{index}")
    for group, index in wrong[:24]:
        print(f"  called unreachable, completed: {group}#{index}")
    family = os.path.splitext(os.path.basename(a.grammar))[0]
    print(f"SVPP-TARGET-DRIVE: grammar={family} profile={a.profile} " + " ".join(f"{k}={v}" for k, v in counts.items()) + f" out={out}")
    finding = (counts["reachable_not_completed"] or counts["unreachable_but_completed"] or counts["parser_rejections"]
               or counts["generation_errors"] or not counts["samples_accepted"])
    return 1 if finding else 0

if __name__ == "__main__":
    sys.exit(main())
