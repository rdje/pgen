#!/usr/bin/env python3
"""CLOSED-LOOP-STRESS: does a grammar's generator write text its own generated parser refuses?

The family's closure gates read the loop at ONE pinned seed and about 700 samples, so a disagreement that occurs once in
several thousand samples is invisible until a grammar edit moves the stream onto it (SV-CORPUS-GRAD.13c.2v.22, release
1.0.11: one refused sample turned the pinned closure surface false, after 2 h 43 min of chain). This runs the same filter
over many more samples: `ast_pipeline GRAMMAR --generate-stimuli --validate-parseability` at the grammar's full entry rule,
once per seed, and shows where the parser stopped on each refused sample.

  python3 closed_loop_stress.py [--grammar G] [--count 4000] [--seeds 1,2,3,4] [--profile P] [--bin B] [--probe P] [--out DIR]
                                [--max-depth N] [--require-no-dead-branch] [--reread]
  python3 closed_loop_stress.py --self-test

Prints one row per refused sample and `CLOSED-LOOP-STRESS: grammar=… profile=… samples=N refused=R`. Exit 1 if R > 0.

WHAT THE SAMPLES REACH (SV-CORPUS-GRAD.13c.2v.40, 2026-11-12). When an alternative the generator picked cannot be completed
inside its depth budget, it writes a sibling instead and says nothing. At the default budget, from the file entry, every
attempt at a 1800-2023 parenthesized condition ended that way: `refused=0 of 48,000` was a statement about text that held
none. So each seed also writes the generator's own branch record (`--coverage-output`), and the summary line carries
`branches_succeeded=S of T`, `dead_branches=D` and `untested_fallbacks=N` (both defined below), each such branch
printed with the generator's reason. `--max-depth N` sets the budget; `--require-no-dead-branch` makes D > 0 an exit 1. The
GENERATOR reads the grammar file at run time and the PARSER is the one compiled into the binary, so a grammar edit that
only declares generation (`@sample`, `[>! … ]`) can be screened before the rebuild. The reading names a run's bytes; it
is an instrument, not a gate: the pinned gates remain the contract.

WHAT A DEAD BRANCH IS, AND WHAT AN UNTESTED FALLBACK IS (SV-CORPUS-GRAD.13c.2v.43, 2026-11-12). The first definition, "picked
in some seed and completed in none", stopped on one pick in 48,000 samples: at depth 40 `p_macro_usage_arguments::root#1` was
picked once and failed, at the one place where the rule's first alternative had failed too (5,143 picks, 5,142 completed).
That rule is declared `@branch_policy: ordered`. For such a rule the generator tries the alternatives in the grammar's order
(`SemanticBranchPolicy::Ordered => (0..candidate_indices.len())`, `rust/src/ast_pipeline/stimuli_generator.rs`), so a later
alternative is picked only where every earlier one has just failed: where the budget is spent. Its failure there says the
budget ran out at that place. It does not say the alternative is out of the budget's reach. Under the default policy the first
pick is drawn at random, so an alternative picked and never completed did get its own tries.
  - UNTESTED FALLBACK: picked, never completed, in a rule the grammar declares ordered, with an earlier alternative of the
    same group picked too, and no more picks than the least-failing of those earlier alternatives has failures. Counted as
    `untested_fallbacks=N` and printed. It does not stop a run. It is in no sample: the same standing as a branch never
    picked, and a question for a directed gate, not for this one.
  - DEAD: every other branch picked and never completed. So in an ordered rule too: its first picked alternative, and a
    later one picked more often than an earlier one failed (it was then tried where that earlier one was not a candidate).
  - THE POLICY IS READ FROM THE GRAMMAR FILE (`@branch_policy: ordered | first | first_match` before a rule, the spellings
    `SemanticBranchPolicy::parse` takes). `priority_first` also fixes the order and is NOT read: a fallback under it reads
    DEAD, which stops the run and gets it read.
  - REJECTED, AND WHY. A test on counts alone (a branch is spared when its picks fit inside each sibling's failures) spared
    four branches of the 1800-2023 condition at depth 28, picked 136 to 2,480 times: under the default policy the generator
    drops alternatives from a group at the last depth level, so sibling failures do not bound anything there.
`--reread` reads the records a previous run left in `--out` and runs no binary: the same summary, by today's definition.
"""
import argparse, json, os, re, subprocess, sys, tempfile
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "..", ".."))

ORDERED = ("ordered", "first", "first_match")

def ordered_rules(grammar_text):
    """The rules a grammar declares `@branch_policy: ordered`: the annotation binds to the next rule head."""
    found, pending = set(), None
    for line in grammar_text.split("\n"):
        note = re.match(r"@branch_policy:\s*\"?([A-Za-z_]+)\"?\s*$", line)
        head = re.match(r"([A-Za-z_][A-Za-z_0-9]*)\s*:=", line)
        if note:
            pending = note.group(1).lower()
        elif head:
            if pending in ORDERED:
                found.add(head.group(1))
            pending = None
    return found

def classify(picked, completed, ordered):
    """{branch: "dead" | "fallback"} for each branch picked and never completed; a branch is (group, index), a group `rule::path`."""
    verdict = {}
    for (group, index), n in picked.items():
        if not n or completed[(group, index)]:
            continue
        earlier = [picked[(group, j)] - completed[(group, j)] for j in range(index) if picked.get((group, j))]
        spared = group.split("::")[0] in ordered and earlier and n <= min(earlier)
        verdict[(group, index)] = "fallback" if spared else "dead"
    return verdict

def self_test() -> int:
    good = bad = 0
    def arm(title, ok):
        nonlocal good, bad
        good, bad = good + bool(ok), bad + (not ok)
        print(f"  {'PASS' if ok else 'FAIL'}  {title}")
    def verdicts(groups, ordered=("o",)):
        picked = {(g, i): p for g, rows in groups.items() for i, (p, _) in enumerate(rows)}
        completed = {(g, i): c for g, rows in groups.items() for i, (_, c) in enumerate(rows)}
        return classify(picked, completed, set(ordered))
    arm("the founding case: an ordered rule's second alternative, picked once where the first failed once, is a fallback",
        verdicts({"o::root": [(5143, 5142), (1, 0)]}) == {("o::root", 1): "fallback"})
    arm("the same counts in a rule that is not ordered are a dead branch",
        verdicts({"r::root": [(5143, 5142), (1, 0)]}) == {("r::root", 1): "dead"})
    arm("the depth-28 shape: picks that fit inside a sibling's failures do not spare a branch of an unordered rule",
        verdicts({"r::root": [(2480, 0), (3915, 363)]}) == {("r::root", 0): "dead"})
    arm("ordered, and the earlier alternative was never picked: the later one had the first try, dead",
        verdicts({"o::root": [(0, 0), (5, 0)]}) == {("o::root", 1): "dead"})
    arm("ordered, a never-picked first alternative (its profile is off) is not the bound of the third",
        verdicts({"o::root": [(0, 0), (100, 97), (3, 0)]}) == {("o::root", 2): "fallback"})
    arm("ordered, one pick more than the earlier alternative's failures: dead",
        verdicts({"o::root": [(100, 97), (4, 0)]}) == {("o::root", 1): "dead"})
    arm("ordered, as many picks as the earlier alternative's failures: fallback",
        verdicts({"o::root": [(100, 97), (3, 0)]}) == {("o::root", 1): "fallback"})
    arm("ordered, a chain of fallbacks",
        verdicts({"o::root": [(100, 95), (5, 2), (3, 0)]}) == {("o::root", 2): "fallback"})
    arm("ordered, the least-failing earlier alternative decides",
        verdicts({"o::root": [(100, 99), (50, 10), (2, 0)]}) == {("o::root", 2): "dead"})
    arm("ordered, the first alternative never completes: it is dead and the second is its fallback",
        verdicts({"o::root": [(9, 0), (9, 0)]}) == {("o::root", 0): "dead", ("o::root", 1): "fallback"})
    arm("ordered, a LATER alternative's failures spare nothing",
        verdicts({"o::root": [(10, 10), (3, 0), (50, 0)]}) == {("o::root", 1): "dead", ("o::root", 2): "dead"})
    arm("an unordered group no alternative of which completes is dead whole",
        verdicts({"r::root": [(835, 0)] * 6}) == {("r::root", i): "dead" for i in range(6)})
    arm("a completed branch and a never-picked branch get no verdict",
        verdicts({"o::root": [(10, 10), (0, 0)], "r::root": [(3, 1), (2, 2)]}) == {})
    arm("the policy is the rule's: it covers a nested group of the rule and no rule whose name only starts the same",
        verdicts({"o::root/seq[1]": [(8, 7), (1, 0)], "ox::root": [(8, 7), (1, 0)]})
        == {("o::root/seq[1]", 1): "fallback", ("ox::root", 1): "dead"})
    grammar = ("# @branch_policy: ordered\nplain := a | b\n@branch_policy: ordered\nfirst_rule := a\n           | b\nafter := a | b\n"
               "@branch_policy: first_match\n@profiles: [\"p\"]\n# a comment between\nsecond_rule := a | b\n"
               "@branch_policy: longest_match\nthird_rule := a | b\n@branch_policy: priority_first\nfourth_rule := a | b\n"
               "@branch_policy: \"ordered\"\nfifth_rule := a | b\n")
    arm("the grammar's ordered rules: the annotation binds to the next rule head only, a comment is not one, three spellings",
        ordered_rules(grammar) == {"first_rule", "second_rule", "fifth_rule"})
    # The whole command on throwaway records, with no binary: --reread.
    import shutil
    base = tempfile.mkdtemp(prefix="closed_loop_selftest_", dir=os.path.join(ROOT, "rust", "target"))
    with open(os.path.join(base, "g.ebnf"), "w") as handle:
        handle.write("@branch_policy: ordered\no := a | b\nr := a | b\n")
    def run(name, groups, rejections=0, seeds="1", extra=(), drop=None):
        out = os.path.join(base, name)
        os.makedirs(out)
        for seed in seeds.split(","):
            record = {g: {"total_branches": len(rows), "selected_counts": [p for p, _ in rows],
                          "success_counts": [c for _, c in rows], "failure_reasons": [{"depth": p - c} if p > c else {} for p, c in rows]}
                      for g, rows in groups.items()}
            json.dump({"branch_groups": record}, open(os.path.join(out, f"seed{seed}.coverage.json"), "w"))
            json.dump({"summary": {"accepted": 100 - rejections, "parser_rejections": rejections}, "counterexamples": []},
                      open(os.path.join(out, f"seed{seed}.json"), "w"))
        if drop:
            os.remove(os.path.join(out, drop))
        r = subprocess.run([sys.executable, os.path.abspath(__file__), "--reread", "--out", out, "--seeds", seeds, "--profile", "p",
                            "--grammar", os.path.join(base, "g.ebnf"), *extra], capture_output=True, text=True)
        return r.returncode, r.stdout
    try:
        rc, text = run("fallback", {"o::root": [(50, 49), (1, 0)]}, extra=("--require-no-dead-branch",))
        arm("reread: an untested fallback is counted, printed and does not stop the run",
            rc == 0 and " samples=100 refused=0 " in text and "branches_succeeded=1 of 2 dead_branches=0 untested_fallbacks=1 " in text
            and "untested fallback o::root#1: picked 1 times" in text)
        rc, text = run("unordered", {"r::root": [(50, 49), (1, 0)]}, extra=("--require-no-dead-branch",))
        arm("reread: the same record under a rule the grammar does not declare ordered stops the run",
            rc == 1 and "dead_branches=1 untested_fallbacks=0 " in text and "dead branch r::root#1: picked 1 times" in text)
        rc, text = run("dead_unasked", {"r::root": [(50, 50), (9, 0)]})
        arm("reread: a dead branch does not stop the run without the flag", rc == 0 and "dead_branches=1 " in text)
        rc, text = run("refused", {"r::root": [(50, 50)]}, rejections=2)
        arm("reread: a refused sample stops the run", rc == 1 and " samples=100 refused=2 " in text)
        rc, text = run("two_seeds", {"o::root": [(50, 49), (1, 0)]}, seeds="1,2", extra=("--require-no-dead-branch",))
        arm("reread: counts add over the seeds before the verdict",
            rc == 0 and " samples=200 " in text and "dead_branches=0 untested_fallbacks=1 " in text and "picked 2 times" in text)
        rc, text = run("missing", {"r::root": [(50, 50)]}, seeds="1,2", drop="seed2.coverage.json")
        arm("reread: a seed whose record is missing is a refusal, not a clean line", rc == 2 and "CLOSED-LOOP-STRESS:" not in text)
    finally:
        shutil.rmtree(base, ignore_errors=True)
    print(f"CLOSED-LOOP-STRESS-SELF-TEST: pass={good} fail={bad}")
    return 1 if bad else 0

def main() -> int:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    ap = argparse.ArgumentParser()
    ap.add_argument("--grammar", default="grammars/systemverilog_preprocessor.ebnf")
    ap.add_argument("--count", default="4000")
    ap.add_argument("--seeds", default="1,2,3,4")
    ap.add_argument("--profile")
    ap.add_argument("--bin", default="rust/target/debug/ast_pipeline")
    # SV-CORPUS-GRAD.13c.2v.65 (svpp 1.0.25): a refused sample's position comes from the parser that refused it. With --bin a
    # candidate's pipeline (the mini tree), the fixed default re-parsed with the main tree's probe, which held the released parser:
    # it accepted every one of 140 refused samples and the tool printed furthest=-1 for each. The default is the probe beside --bin.
    ap.add_argument("--probe", help="the parseability_probe that gives a refused sample's position (default: the one beside --bin, else rust/target/debug/parseability_probe)")
    ap.add_argument("--out")
    ap.add_argument("--max-depth")
    ap.add_argument("--require-no-dead-branch", action="store_true")
    ap.add_argument("--reread", action="store_true")
    a = ap.parse_args()
    os.chdir(ROOT)
    if a.probe is None:
        beside = os.path.join(os.path.dirname(a.bin), "parseability_probe")
        a.probe = beside if os.path.isfile(beside) else "rust/target/debug/parseability_probe"
    if a.reread and not a.out:
        print("--reread needs --out, the directory a previous run wrote", file=sys.stderr)
        return 2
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
        if a.reread:
            missing = [f for f in (report, coverage) if not os.path.isfile(f)]
            if missing:
                print(f"seed {seed}: --reread found no {missing[0]}", file=sys.stderr)
                return 2
        else:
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
        for c in ([] if a.reread else d.get("counterexamples", [])):
            if shown == 0:
                print(f"positions from {a.probe}")
            f = os.path.join(out, f"refused{shown}.sv")
            shown += 1
            open(f, "w", newline="").write(c["sample"])
            p = subprocess.run([a.probe, "--parse", family, f, *parse_prof], capture_output=True, text=True)
            m = re.search(r"furthest_position=(\d+)", p.stdout + p.stderr)
            at = int(m.group(1)) if m else -1
            s = c["sample"]
            print(f"seed={seed} {f} furthest={at}\n  before: {s[max(0, at - 100):at]!r}\n  after:  {s[at:at + 50]!r}")
    verdict = classify(picked, completed, ordered_rules(open(a.grammar, encoding="utf-8").read()))
    dead = sorted(branch for branch, kind in verdict.items() if kind == "dead")
    fallbacks = sorted(branch for branch, kind in verdict.items() if kind == "fallback")
    for label, branches in (("dead branch", dead), ("untested fallback", fallbacks)):
        for group, index in branches[:24]:
            why = max(reasons.get((group, index), {"no reason recorded": 0}).items(), key=lambda kv: kv[1])
            print(f"  {label} {group}#{index}: picked {picked[(group, index)]} times, completed 0; most often: {why[0][:150]}")
    print(f"CLOSED-LOOP-STRESS: grammar={family} profile={a.profile or 'default'} samples={samples} refused={refused} "
          f"max_depth={a.max_depth or 'default'} branches_succeeded={sum(1 for n in completed.values() if n)} of {len(completed)} "
          f"dead_branches={len(dead)} untested_fallbacks={len(fallbacks)} out={out}")
    return 1 if refused or (dead and a.require_no_dead_branch) else 0

if __name__ == "__main__":
    sys.exit(main())
