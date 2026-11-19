#!/usr/bin/env bash
# scripts/check_flow_integrity.sh
#
# DOCTRINE `FLOW-INTEGRITY` (structural) — CI-PARITY-GATE-ROT.8.
#
#   The gate flow must not drift or rot again — so the invariants that hold it together are
#   enforced on EVERY COMMIT, not only when somebody runs the gate that contains them.
#
# ⭐⭐ WHY THIS EXISTS, AND IT IS AN UNCOMFORTABLE MEASUREMENT. The `CI-PARITY-GATE-ROT` campaign
# repaired the flow and mechanized each repair — but MEASURED afterwards, **four of the five new
# invariants lived inside `ci_workflow_local_gate`**, which the reachability inventory classifies as
# OPERATOR tier: it runs when a human asks. The flow was fixed with checks that could themselves
# rot, which is the very failure the campaign existed to end. Only `GATE-REACHABILITY` was in the
# AUTOMATIC tier (the pre-commit driver).
#
# ⇒ This check moves those invariants into the automatic tier. It is deliberately cheap — file reads
# and greps, no cargo, no build, no network — so it can run on every commit without anyone weighing
# whether it is worth it. A check nobody minds running is a check that keeps running.
#
# ⛔ DERIVED, NOT HAND-LISTED. The workflow roster, the hand-off consumer set, and both forbidden
# shapes are re-read from the repository on every run. Exactly TWO inputs are written down —
# `rust/test_data/grammar_quality/flow_integrity_register_v0.json` — because they are human
# DECISIONS nothing can re-derive: which workflows were MEASURED not to need generated parsers, and
# which hand-off consumers do not yet verify what they are handed.
#
# ⛔ ONE SOURCE FOR THE RULES. `ci_workflow_local_gate.sh` reads the exemption set from that same
# register rather than keeping its own copy. Two lists that must agree are two lists that can
# disagree — `CI-PARITY-GATE-ROT.1` found twelve assertions rotted exactly that way.
#
# What it enforces, each traced to an incident:
#   1. regeneration coverage      — 14 of 15 workflows could not build (`.4`)
#   2. timeout floor              — the flagship budgeted 60 min for a 143-min job (`.4`/`.6`)
#   3. one home for the recipe    — it was about to be copy-pasted into ten more files (`.4`)
#   4. PREPARE stays on           — the identical default eroded once before (`GENERATED-LINT-CORRECTNESS.3`)
#   5. no standalone-default hand-offs — consumed a 3-day-old artifact as current proof (`.7`)
#   6. no requires-a-defect assertions — a gate that passed only when the parser FAILED (`.5`)
#   7. hand-off provenance ratchet — coverage may only improve (`.7`)
#   8. the doctrine roster keeps an AUTOMATIC lane, through the DRIVER — the one auto-running
#      workflow named 5 enforcers individually, so 8 of 13 doctrines had no automatic lane and a
#      doctrine added tomorrow silently got none (`.15`)
#   9. a guard tests the artifact it READS — 6 sites guarded on summary.txt then jq-read
#      summary.json, so a mid-run death buried the real cause under a missing-file error (`.14`)
#  10. the SHIPPING generation recipe is QUIET — it carried `--debug --trace`, so every parser
#      build asked the generator to narrate itself: 6.89 GB per regeneration, locally and
#      streamed into the Actions log of the 11 workflows that reach the recipe (`.31`)
#  11. every EBNF→json rule is guarded against make 3.81's WHOLE-SECOND mtime comparison — a
#      prerequisite rewritten in the same second as its target is invisible, so the rule is skipped
#      at exit 0 and the build consumes a STALE artifact. Measured (`.32`): 5 of 10 families exposed
#      on the grammar→json edge and 10 of 10 on the json→parser edge (`.32` (d))
#  12. the owned `ast_pipeline` path is written only at its FULL feature set — the bootstrap wrote
#      it with `ebnf_dual_run` alone, so every warm-tree regenerate refused in 15 s (`.30`)
#
# Usage:
#   bash scripts/check_flow_integrity.sh            # gate mode
#   bash scripts/check_flow_integrity.sh --report   # verbose, shows every invariant's state
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"; cd "$ROOT"

exec python3 - "$@" <<'PYEOF'
import json, os, re, subprocess, sys, glob

ROOT = os.getcwd()
REGISTER = "rust/test_data/grammar_quality/flow_integrity_register_v0.json"
REPORT = "--report" in sys.argv
ACTION = ".github/actions/regenerate-parsers"
MAKE_TARGET = "regenerate_generated_parsers"
PARITY_GATE = "rust/scripts/ci_workflow_local_gate.sh"

def read(p):
    try:
        with open(os.path.join(ROOT, p), encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return ""

def sh(cmd):
    return subprocess.run(["bash", "-c", cmd], cwd=ROOT, capture_output=True, text=True).stdout

def uncommented(text):
    return "\n".join(l for l in text.splitlines() if not l.lstrip().startswith("#"))

fails, notes = [], []
def bad(msg): fails.append(msg)
def note(msg):
    notes.append(msg)

try:
    reg = json.loads(read(REGISTER))
except Exception as exc:
    print(f"flow-integrity: cannot read {REGISTER}: {exc}", file=sys.stderr)
    sys.exit(2)

exempt = {k: v for k, v in reg["regeneration_exempt_workflows"].items() if not k.startswith("_")}
floor = int(reg["workflow_regeneration_timeout_floor_minutes"])
unverified_registered = set(reg["handoff_provenance_ratchet"]["unverified_consumers"])

# --------------------------------------------------------------- the derived workflow roster
workflows = sorted(sh("git ls-files '.github/workflows/*.yml'").split())
if not workflows:
    print("flow-integrity: the workflow roster derivation returned NOTHING — a check that inspects\n"
          "  nothing must refuse, not pass.", file=sys.stderr)
    sys.exit(1)

# --------------------------------------------------------------- (1)(2) regeneration + timeout
need, exempt_seen = [], []
for wf in workflows:
    body = uncommented(read(wf))
    has_step = ACTION in body
    if wf in exempt:
        exempt_seen.append(wf)
        if has_step:
            bad(f"(1) {wf} is a MEASURED-EXEMPT workflow but declares the regeneration step.\n"
                f"    Reason it is exempt: {exempt[wf]}\n"
                f"    A ~236s regeneration bolted onto a job that needs none is a cost regression;\n"
                f"    exemption is asserted in BOTH directions on purpose.")
        continue
    if "make -C rust" not in body:
        continue                       # runs no make gate at all (e.g. memory-architecture-gate)
    need.append(wf)
    if not has_step:
        bad(f"(1) {wf} runs a 'make -C rust' gate but declares no regeneration step.\n"
            f"    generated/ is untracked, so actions/checkout hands this job a tree with no\n"
            f"    generated parsers and any command compiling the crate dies on\n"
            f"      error: couldn't read `src/../../generated/return_annotation_parser.rs`\n"
            f"    fix:  add   uses: {ACTION}   before the gate step, or MEASURE that it needs\n"
            f"          nothing against a tracked-files-only tree and register the exemption.")
        continue
    m = re.search(r"^\s*timeout-minutes:\s*(\d+)", read(wf), re.M)
    if not m:
        bad(f"(2) {wf} declares the regeneration step but no timeout-minutes; price the job.")
    elif int(m.group(1)) < floor:
        bad(f"(2) {wf} budgets timeout-minutes: {m.group(1)}, below the {floor}-minute floor for a\n"
            f"    job that regenerates generated/ first (the step alone measured 236s locally,\n"
            f"    warm, on a fast volume; a hosted runner starts cold).")

for wf in exempt:
    if wf not in workflows:
        bad(f"(1) the register exempts {wf}, which is not a tracked workflow — remove the entry so\n"
            f"    the exemption list cannot hold dead weight.")

# --------------------------------------------------------------- (3) one home for the recipe
if not os.path.isfile(os.path.join(ROOT, f"{ACTION}/action.yml")):
    bad(f"(3) the composite action {ACTION}/action.yml is missing — the regeneration STEP has no home.")
elif f"make -C rust SHELL=/bin/bash {MAKE_TARGET}" not in read(f"{ACTION}/action.yml"):
    bad(f"(3) {ACTION}/action.yml no longer delegates to the '{MAKE_TARGET}' make target.")
if f"{MAKE_TARGET}:" not in read("rust/Makefile"):
    bad(f"(3) rust/Makefile no longer defines '{MAKE_TARGET}' — the RECIPE has no home.")
for wf in workflows:
    if "regex_parser_bootstrap" in uncommented(read(wf)):
        bad(f"(3) {wf} re-inlines the regeneration recipe (it names regex_parser_bootstrap).\n"
            f"    The sequence has exactly one definition, in rust/Makefile's {MAKE_TARGET};\n"
            f"    a copy in a workflow is a second home whose drift nothing can detect.")

# --------------------------------------------------------------- (4) PREPARE stays on by default
# ⚠️ Compare the declared VALUE, never match the literal: an assertion about a file cannot live
# inside that file as a literal, and this check lives outside the file precisely so it can.
m = re.search(r'^PREPARE_RAW="\$\{PGEN_CI_WORKFLOW_LOCAL_PREPARE:-([a-z]+)\}"', read(PARITY_GATE), re.M)
if not m:
    bad("(4) cannot find the PGEN_CI_WORKFLOW_LOCAL_PREPARE default declaration in the parity gate.")
elif m.group(1) != "true":
    bad(f"(4) PGEN_CI_WORKFLOW_LOCAL_PREPARE defaults to '{m.group(1)}', expected 'true'. Without\n"
        f"    preparation 8 of the 11 replays cannot compile the crate, so the parity gate would\n"
        f"    certify a parity it is not testing.")

# --------------------------------------------------------------- (5) no standalone-default hand-offs
# ⚠️ THIS PATTERN WAS TOO NARROW IN ITS FIRST CUT, AND RED-7 CAUGHT IT. It required the
# `${VAR:-$RUST_DIR/target/…}` form and therefore missed the BARE `="$RUST_DIR/target/…"` form —
# which is FOUR of the eight sites the original incident actually had. A check written for a defect
# that cannot see that defect's commonest shape is worse than none: it reports zero and reads as
# proof. Match any value that mentions a standalone target dir at all.
STANDALONE = r'EXISTING_[A-Z_]*STATE_DIR="[^"]*\$RUST_DIR/target/'
hits = [l for l in sh(f"grep -rnE '{STANDALONE}' rust/scripts/*.sh").splitlines() if l.strip()]
for h in hits:
    bad("(5) an EXISTING-artifact hand-off points at a gate's STANDALONE default state dir:\n"
        f"      {h.strip()}\n"
        "    That directory exists only if somebody once ran that gate BY HAND. On a clean tree the\n"
        "    value is non-empty but absent, so the consumer SKIPS the branch that would produce the\n"
        "    artifact; on a developer machine it exists and is STALE. Measured 2026-07-28: a\n"
        "    sota_exit_gate run consumed a THREE-DAY-OLD artifact as current proof.\n"
        "    fix:  pass an empty value (\"not supplied\") or a directory THIS RUN produced.")

# --------------------------------------------------------------- (6) no requires-a-defect assertions
DEFECT_REQ = "expected at least one"
hits = [l for l in sh(f"grep -rn '{DEFECT_REQ}' rust/scripts/*.sh").splitlines()
        if l.strip() and not re.match(r"^[^:]+:\d+:\s*#", l)]
for h in hits:
    bad("(6) an assertion requires a FAILURE to exist in order to pass:\n"
        f"      {h.strip()}\n"
        "    A gate must not depend on the thing it watches being broken. Measured: this shape made\n"
        "    sv_failure_context_contract_gate passable only when the SV parser REJECTED its own\n"
        "    generated sample.\n"
        "    fix:  require the zero to be EARNED — the surface was exercised, the zero is consistent\n"
        "          with zero rejections, and a present excerpt is well-formed.")

# --------------------------------------------------------------- (7) hand-off provenance ratchet
consumers = {os.path.splitext(os.path.basename(p))[0]
             for p in sh("grep -lE 'EXISTING_[A-Z_]+_STATE_DIR=' rust/scripts/*.sh").split()}
verifying = {os.path.splitext(os.path.basename(p))[0]
             for p in sh("grep -lE 'require_supplied_state_dir' rust/scripts/*.sh").split()}
unverified_now = consumers - verifying
new_unverified = sorted(unverified_now - unverified_registered)
graduated = sorted(unverified_registered - unverified_now)
if new_unverified:
    bad("(7) hand-off consumer(s) that do not verify what they are handed, and are not registered:\n"
        + "\n".join(f"      - {c}" for c in new_unverified) + "\n"
        "    A consumer told 'this artifact exists, do not produce it' must prove that hand-off:\n"
        "    present, non-empty, and not older than the run consuming it. Add\n"
        "    require_supplied_state_dir (see rust/scripts/sv_parser_family_status_gate.sh), or\n"
        f"    register the gap in {REGISTER} — the list may only SHRINK.")
if graduated:
    bad("(7) register entr(ies) that now DO verify — remove them so the ratchet keeps its teeth:\n"
        + "\n".join(f"      - {c}" for c in graduated))

# --------------------------------------------------------------- (8) the doctrine automatic lane
# ⭐ THE ROSTER MUST BE INHERITED, NOT RE-TYPED. `.15` measured that the ONE workflow still running
# on push/pull_request executed five registered enforcers BY NAME instead of the registry driver, so
# 8 of the 13 doctrines had no automatic lane at all — and, the part that matters, a doctrine added
# tomorrow silently got none (`ROUTING-EVIDENCE`, shipped hours earlier, was already in exactly that
# position). Naming enforcers freezes the roster at the moment somebody last edited the YAML.
DRIVER = "scripts/check_doctrines.sh"
reg_src = read(DRIVER)
m_reg = re.search(r"(?ms)^DOCTRINES=\(\n(.*?)^\)", reg_src)
enforcers = ([l.strip().strip('"').split("|")[-1]
              for l in m_reg.group(1).splitlines() if l.strip().startswith('"')] if m_reg else [])
if not enforcers:
    print(f"flow-integrity: could not derive the doctrine roster from {DRIVER} — a check that cannot\n"
          "  read its subject must refuse, not pass.", file=sys.stderr)
    sys.exit(1)

def auto_triggered(wf):
    """True iff the workflow's `on:` block declares a trigger no human has to press."""
    blk = re.search(r"(?ms)^on:\n(.*?)(?=^\S|\Z)", uncommented(read(wf)))
    return bool(blk) and bool(re.search(r"^\s{1,4}(push|pull_request|schedule)\s*:", blk.group(1), re.M))

auto_workflows = [wf for wf in workflows if auto_triggered(wf)]
driver_lane = [wf for wf in auto_workflows if DRIVER in uncommented(read(wf))]
for wf in auto_workflows:
    body = uncommented(read(wf))
    named = sorted({e for e in enforcers if e in body})
    if named:
        bad(f"(8) {wf} runs automatically and invokes registered doctrine enforcer(s) BY NAME:\n"
            + "\n".join(f"      - {n}" for n in named) + "\n"
            f"    That freezes the automatic lane at whatever was typed into the YAML. Measured\n"
            f"    2026-07-29: five were named, so 8 of 13 doctrines had NO automatic lane and every\n"
            f"    doctrine added afterwards inherited none.\n"
            f"    fix:  run `bash {DRIVER}` — the registry is the single source of the roster, so a\n"
            f"          new doctrine gets the lane by construction.")
if not driver_lane:
    bad(f"(8) NO automatically-triggered workflow invokes {DRIVER}, so the enforced doctrines have no\n"
        f"    automatic lane — only the local pre-commit hook, which `--no-verify` bypasses. E4 is\n"
        f"    the un-bypassable backstop by design (DOCTRINE_ENFORCEMENT.md §9).\n"
        f"    fix:  give one cheap workflow `on: push` + `pull_request` and have it run the driver\n"
        f"          (it costs ~2 s: no cargo, no build, no network).")

# --------------------------------------------------------------- (9) a guard must test what it reads
# ⭐ MEASURED CLASS, 6 SITES IN ONE FILE (`.14`). The aggregate guarded a block with
# `[[ ! -f "$X_SUMMARY_TXT" ]]` and the else-branch then `jq`-read `$X_SUMMARY_JSON`. A sub-gate that
# dies mid-run leaves a **0-byte** summary.txt, so the guard was FALSE, the else-branch ran, and jq
# died on a file nothing had written — printing a MISSING-FILE error four lines below the real
# cause, which looks exactly like the artifact-hand-off class `.7` fixed and cost this campaign a
# misdirected diagnosis. The correct form (`-s` on BOTH artifacts) was already house style ~4 lines
# away in the same file; these were the outliers.
# ⛔ DEPTH, NOT INDENTATION. The first cut of this scan matched the `else` by indentation and
# reported 5 of the 6 — a nested `if … else … fi` at the same indent re-bound it to the inner block.
# The site it missed runs IMMEDIATELY AFTER the one that crashed, so "all 5 fixed" would have
# reproduced the identical crash one sub-gate later.
GUARD_RE = re.compile(r'\s*if \[\[ ! -f "\$[A-Z0-9_]+_SUMMARY_TXT" \]\]; then')
JSON_READ = re.compile(r'jq [^\n]*"\$[A-Z0-9_]+_SUMMARY_JSON"')
OPENERS = re.compile(r'(if|while|until|for)\b')
CLOSERS = re.compile(r'(fi|esac|done)\b')
# ⚠️ FILESYSTEM GLOB, NOT `git ls-files` — matching invariants (5)/(6)/(7) above. RED-14 caught the
# first cut using the index: a script a developer has written but not yet added was INVISIBLE, and
# the check reported 0 as proof. Same shape as `.4`, where an untracked `action.yml` made 8 probe
# arms reach the right verdict for the wrong reason.
for gate in sorted(glob.glob("rust/scripts/*.sh") + glob.glob("scripts/*.sh")):
    src = read(gate).splitlines()
    for i, line in enumerate(src):
        if not GUARD_RE.match(line):
            continue
        depth, j, else_at = 0, i + 1, None
        while j < len(src):
            s = src[j].strip()
            if OPENERS.match(s) or s.startswith("case "):
                depth += 1
            elif CLOSERS.match(s):
                if depth == 0:
                    break
                depth -= 1
            elif s == "else" and depth == 0:
                else_at = j
            j += 1
        if else_at is None or not JSON_READ.search("\n".join(src[else_at:j])):
            continue
        bad(f"(9) {gate}:{i+1} guards a block by testing summary.txt, then READS summary.json:\n"
            f"      {line.strip()}\n"
            "    The guard tests a DIFFERENT file from the one it protects, and tests EXISTENCE where\n"
            "    it needs CONTENT. A sub-gate that dies mid-run leaves a 0-byte summary.txt, so this\n"
            "    is FALSE, the else-branch runs, and jq dies on a file nothing wrote — burying the\n"
            "    real cause under a missing-file error. Measured 2026-07-29: 6 such sites.\n"
            '    fix:  if [[ ! -s "$X_SUMMARY_TXT" || ! -s "$X_SUMMARY_JSON" ]]; then')

# --------------------------------------------------------------- (10) the shipping recipe is QUIET
# ⭐ MEASURED, AND BY ACCIDENT (`.31`). `RUST_GENERATOR` was defined as
# `… --generate-parser --debug --trace --eliminate-left-recursion`, so EVERY `focus_<family>` and
# every `regenerate_generated_parsers` — the recipe `.4` gave one home, which the composite action
# and the parity gate both call — asked the generator to narrate itself. One full regeneration
# emitted **6 894 576 244 B**; the same sequence quiet emits 14 194 408 B, of which all but
# **4 838 B** is one `ast_pipeline` cargo rebuild both sides paid. On a hosted runner that
# stream goes into the Actions log of the 11 workflows using the action, and a step whose output is
# truncated is a step whose failure evidence may not survive — which is this tree's whole subject.
# ⛔ The flags cannot change an artifact (they reach only `resolve_trace_verbosity`; the
# `PipelineConfig.debug`/`.trace` fields they set are never read), so this is pure cost — and being
# free of consequence is exactly what let it sit unnoticed.
# ⚠️ HONEST BOUND, stated rather than implied: this scans the tracked `Makefile`s — the SHIPPING
# recipe's only home — and NOT `rust/scripts/*.sh`, where a gate capturing a trace on purpose is
# legitimate. The rule is line-scoped: a generator INVOCATION may not carry the flags; a variable
# holding them for an opt-in path, or prose describing them, is untouched.
GEN_FLAGS = ("--debug", "--trace")
makefiles = sorted(sh("git ls-files '*Makefile' 'Makefile'").split())
if not makefiles:
    print("flow-integrity: the Makefile roster derivation returned NOTHING — a check that inspects\n"
          "  nothing must refuse, not pass.", file=sys.stderr)
    sys.exit(1)
noisy_recipe = False
for mf in makefiles:
    for lineno, line in enumerate(read(mf).splitlines(), 1):
        if line.lstrip().startswith("#") or "--generate-parser" not in line:
            continue
        carried = [f for f in GEN_FLAGS
                   if re.search(rf"(?<![\w-]){re.escape(f)}(?![\w-])", line)]
        if not carried:
            continue
        noisy_recipe = True
        bad(f"(10) {mf}:{lineno} invokes the generator with {' '.join(carried)} on the SHIPPING path:\n"
            f"      {line.strip()}\n"
            "    Those flags are debug affordances. On this path they buy nothing an artifact keeps —\n"
            "    they set only the trace verbosity — and cost 6.89 GB of log per regeneration, local\n"
            "    and hosted alike (measured CI-PARITY-GATE-ROT.31; director-ruled 2026-08-14).\n"
            "    fix:  drop them from the recipe. The trace is still one env var away:\n"
            "          PGEN_TRACE_VERBOSITY=debug make -C rust SHELL=/bin/bash focus_<family>")

# --------------------------------------------------------------- (11) every EBNF→json rule is guarded
# ⭐ MEASURED, AND THE MEASUREMENT REFUTED THE ACUTE FIX'S OWN PREMISE (`.32`). GNU Make 3.81 — the
# only make on this host — compares mtimes at WHOLE-SECOND granularity, so a prerequisite rewritten
# in the same second as its target is invisible and the rule is skipped at exit 0. `.32` repaired
# `focus_scratch` and reasoned that the minute-long families were probably safe. The census
# (`docs/tasks/artifacts/ci_parity_gate_rot/make_freshness_window_census.txt`) measured the two edges
# and found 5 of 10 families exposed on grammar→json and **10 of 10 on json→parser**, SystemVerilog
# included: the gap a driver must beat there is the FRONTEND step, and that is 0.006-0.111 s for
# every family in the repository. Slowness protected nobody.
# ⛔ THE POPULATION IS DERIVED FROM THE MAKEFILE, so an eleventh family added tomorrow is covered by
# construction — which is the whole point. A family is covered if its `$(<FAM>_JSON)` is named on a
# guard invocation (the exact-window shape) or on an unconditional `rm` (the stronger `focus_scratch`
# shape). Both are legitimate; a family named by neither is exposed.
GUARD_SCRIPT = "scripts/make_freshness_guard.sh"
if not os.path.isfile(os.path.join(ROOT, GUARD_SCRIPT)):
    bad(f"(11) {GUARD_SCRIPT} is missing — the make-3.81 stale-window guard has no home.")
json_rules, guarded = {}, {}
for mf in makefiles:
    body = read(mf)
    for lineno, line in enumerate(body.splitlines(), 1):
        m = re.match(r"^\$\(([A-Z0-9_]+)_JSON\):\s*\$\(([A-Z0-9_]+)_EBNF\)", line)
        if m:
            json_rules[(mf, m.group(1))] = lineno
    for line in body.splitlines():
        if line.lstrip().startswith("#"):
            continue
        if "make_freshness_guard.sh" in line or "$(FRESHNESS_GUARD)" in line or "rm -f" in line:
            for fam in re.findall(r"\$\(([A-Z0-9_]+)_JSON\)", line):
                guarded.setdefault((mf, fam), line.strip())
for (mf, fam), lineno in sorted(json_rules.items()):
    if (mf, fam) not in guarded:
        bad(f"(11) {mf}:{lineno} — $({fam}_JSON) is generated from $({fam}_EBNF), but no operator\n"
            f"    entry point guards that chain against GNU Make 3.81's whole-second comparison.\n"
            f"    A grammar edited in the same wall-clock second as the previous build wrote\n"
            f"    $({fam}_JSON) is INVISIBLE to make: the rule is skipped at exit 0 and the probe,\n"
            f"    gate or test that follows judges the PREVIOUS grammar. Measured 2026-08-15: a\n"
            f"    pinned 0.8 s collision ran the frontend 0 times and the parser still declared the\n"
            f"    old rules.\n"
            f"    fix:  in the phony entry point that drives this family, before the recursive\n"
            f"          $(MAKE), add\n"
            f"            @$(FRESHNESS_GUARD) --chain $({fam}_EBNF) $({fam}_JSON) $({fam}_PARSER) \\\n"
            f"                --tools $(RUST_EBNF_FRONTEND_BIN) $(RUST_AST_PIPELINE)\n"
            f"          (or `rm -f` both artifacts there, the stronger focus_scratch shape).")

# --------------------------------------------------------------- (12) the owned ast_pipeline path is written FULL
# ⭐ `.30` (fixed 2026-11-03): `.24` slice 2 gave `$(RUST_AST_PIPELINE)` — `rust/target/debug/ast_pipeline` —
# ONE owning rule with the FULL feature set, so "the path's capability is a property of the path". The
# bootstrap then wrote that same path with `--features ebnf_dual_run` alone, three times, 90 lines below
# the comment explaining why it must not: the downgraded binary was the newest file in sight, make skipped
# the owning rule, and every warm-tree `regenerate_generated_parsers` refused in 15 s. A cold clone (CI)
# never saw it, because the owning rule's prerequisites did not exist yet.
# ⛔ DERIVED BOTH WAYS: the owner's feature set is read off the owning rule's own recipe line, and every
# OTHER uncommented `cargo build … --bin ast_pipeline` in a tracked Makefile is a writer of that path
# unless it names its own `--target-dir`. A writer whose features do not include the owner's is the defect.
# An `echo`'d build line is a hint, not a build. ⚠️ SCOPE: tracked Makefiles only — a gate script's own
# narrower build is healed at the regenerate's entry point (the bootstrap removes an under-featured binary
# at the path before Step D), not refused here.
def _features(cmd):
    m = re.search(r'--features\s+(?:"([^"]*)"|\\"([^"\\]*)\\"|(\S+))', cmd)
    if not m:
        return set()
    return set((m.group(1) or m.group(2) or m.group(3) or "").replace(",", " ").split())
owner_features, owner_where, ap_writers, ap_narrow = None, None, 0, []
for mf in makefiles:
    lines = read(mf).splitlines()
    for i, line in enumerate(lines):
        if line.startswith("$(RUST_AST_PIPELINE):"):
            for j in range(i + 1, min(i + 6, len(lines))):
                if re.search(r"cargo build\b.*--bin ast_pipeline\b(?!_)", lines[j]):
                    owner_features, owner_where = _features(lines[j]), f"{mf}:{j + 1}"
                    break
if owner_features is None:
    bad("(12) no tracked Makefile declares a `$(RUST_AST_PIPELINE):` rule whose recipe builds\n"
        "    `--bin ast_pipeline` — the owner of rust/target/debug/ast_pipeline cannot be derived, and a\n"
        "    check that cannot find its subject must refuse, not pass.")
else:
    for mf in makefiles:
        for lineno, line in enumerate(read(mf).splitlines(), 1):
            if f"{mf}:{lineno}" == owner_where:
                continue
            if not re.search(r"cargo build\b.*--bin ast_pipeline\b(?!_)", line):
                continue
            head = line.lstrip().lstrip("@-").lstrip()
            # a make comment, a recipe's `@#` shell comment, or an echo'd hint builds nothing
            if head.startswith("#") or head.startswith("echo") or head.startswith("printf"):
                continue
            if "--target-dir" in line:
                continue
            ap_writers += 1
            missing = owner_features - _features(line)
            if missing:
                ap_narrow.append((mf, lineno, line.strip(), sorted(missing)))
    for mf, lineno, text, missing in ap_narrow:
        bad(f"(12) {mf}:{lineno} writes rust/target/debug/ast_pipeline WITHOUT {', '.join(missing)}:\n"
            f"      {text[:150]}\n"
            f"    That path is OWNED by `$(RUST_AST_PIPELINE)` ({owner_where}), which builds it with\n"
            f"    --features \"{' '.join(sorted(owner_features))}\". A narrower build leaves the newest file in\n"
            f"    sight under-featured: make skips the owning rule and the next consumer runs the wrong binary\n"
            f"    (measured `.30`: every warm-tree regenerate refused at `make regex_parser` in 15 s).\n"
            f"    fix:  build into its own target dir, as $(RUST_EBNF_FRONTEND_BIN)'s rule does:\n"
            f"            cargo build --target-dir target/ebnf_frontend_build --features ebnf_dual_run --bin ast_pipeline")

# --------------------------------------------------------------- (13) the books site
# ⭐ REPO-HYGIENE.3 item 8 (2026-11-19): the built books left Git, and `.github/workflows/books-site.yml` publishes
# them as the repository's Pages site. Five things can rot there without failing anything, so each is held:
#   (a) ONE mdBook version. The docs gate and the site each install it by `cargo install mdbook --version X`; two
#       pins are two versions the day one is bumped, and the site would be built by a tool the gate never checked;
#   (b) the site is built by the tracked builder, into the very directory the Pages artifact uploads;
#   (c) the deployment is the ARTIFACT one. A `gh-pages` branch, or any push, puts built files back into Git,
#       which the rule of 2026-11-18 forbids;
#   (d) write permission (`pages`, `id-token`) belongs to the deploy job alone: the job that runs the
#       repository's scripts holds a read-only token;
#   (e) the builder's own self-test passes (it needs no mdbook: the build is a stub there);
#   (f) the site job regenerates the parsers BEFORE it builds, within the regeneration timeout floor (REPO-HYGIENE.3
#       item 9): each parser book's Grammar Reference is rendered through the debug ast_pipeline, and the builder
#       requires it to render, so a site job without the step fails on every book, and one with it but a short budget
#       times out.
SITE_WF = ".github/workflows/books-site.yml"
DOCS_GATE_WF = ".github/workflows/mdbook-docs-gate.yml"
SITE_BUILDER = "scripts/build_books_site.py"
SITE_OUT = "rust/target/books_site"
SITE_SELF_TEST_FLOOR = 14
MDBOOK_PIN_RE = re.compile(r"cargo install mdbook --version (\S+)")
pins = {wf: MDBOOK_PIN_RE.findall(uncommented(read(wf))) for wf in workflows}
pins = {wf: found for wf, found in pins.items() if found}
pin_values = sorted({value for found in pins.values() for value in found})
site = uncommented(read(SITE_WF))
if SITE_WF not in workflows:
    bad(f"(13) {SITE_WF} is not a tracked workflow: the built books are not in Git and nothing publishes them.")
else:
    if SITE_WF not in pins or DOCS_GATE_WF not in pins:
        bad(f"(13a) {DOCS_GATE_WF} and {SITE_WF} must each install mdBook by `cargo install mdbook --version X`;\n"
            f"    a pin was found in: {', '.join(sorted(pins)) or 'no workflow'}.")
    elif len(pin_values) != 1:
        bad(f"(13a) the workflows pin {len(pin_values)} mdBook versions: "
            + "; ".join(f"{wf} {'/'.join(found)}" for wf, found in sorted(pins.items())) + ".\n"
            f"    The site would be built by a version the docs gate never checked. Pin one.")
    build_cmd = f"python3 {SITE_BUILDER} --out {SITE_OUT}"
    if build_cmd not in site:
        bad(f"(13b) {SITE_WF} no longer runs `{build_cmd}`.")
    if not re.search(r"uses:\s*actions/upload-pages-artifact@v\d+\s*\n\s*with:\s*\n\s*path:\s*" + re.escape(SITE_OUT) + r"\s*(\n|$)", site):
        bad(f"(13b) {SITE_WF} does not upload `{SITE_OUT}` with actions/upload-pages-artifact: what the builder\n"
            f"    writes and what is published must be one directory.")
    if not re.search(r"uses:\s*actions/deploy-pages@v\d+", site):
        bad(f"(13c) {SITE_WF} does not deploy with actions/deploy-pages (the artifact-based deployment).")
    pushes = [word for word in ("git push", "gh-pages", "peaceiris/", "contents: write") if word in site]
    if pushes:
        bad(f"(13c) {SITE_WF} holds {pushes}: a built book must not enter any branch (a generated file is\n"
            f"    never kept in Git).")
    head, found_deploy, deploy = site.partition("\n  deploy:\n")
    if not found_deploy:
        bad(f"(13d) {SITE_WF} has no `deploy:` job.")
    else:
        leaked = [word for word in ("pages: write", "id-token: write") if word in head]
        missing = [word for word in ("pages: write", "id-token: write") if word not in deploy]
        if leaked:
            bad(f"(13d) {SITE_WF} grants {leaked} outside the deploy job: the job that runs the repository's\n"
                f"    scripts must hold a read-only token.")
        if missing:
            bad(f"(13d) {SITE_WF}'s deploy job lacks {missing}: actions/deploy-pages cannot publish without them.")
        if not re.search(r"^permissions:\s*\n  contents: read\s*$", head, re.M):
            bad(f"(13d) {SITE_WF} does not set the workflow's default permissions to `contents: read`.")
    regen_at, build_at = site.find(ACTION), site.find(build_cmd)
    if regen_at < 0 or build_at < 0 or regen_at > build_at:
        bad(f"(13f) {SITE_WF} must use {ACTION} BEFORE `{build_cmd}`: the builder requires every book's Grammar\n"
            f"    Reference to render, and it is read through the debug ast_pipeline that the regeneration builds.")
    m_site = re.search(r"^\s*timeout-minutes:\s*(\d+)", head if found_deploy else site, re.M)
    if not m_site or int(m_site.group(1)) < floor:
        bad(f"(13f) {SITE_WF}'s build job budgets timeout-minutes: {m_site.group(1) if m_site else 'none'}, below the "
            f"{floor}-minute floor\n    for a job that regenerates generated/ first.")
    site_test = subprocess.run([sys.executable, SITE_BUILDER, "--self-test"], cwd=ROOT, capture_output=True, text=True)
    summary = re.search(r"^BOOKS-SITE-SELF-TEST: pass=(\d+) fail=(\d+)$", site_test.stdout, re.M)
    if site_test.returncode != 0 or not summary or summary.group(2) != "0" or int(summary.group(1)) < SITE_SELF_TEST_FLOOR:
        bad(f"(13e) `python3 {SITE_BUILDER} --self-test` exited {site_test.returncode} with "
            f"{summary.group(0) if summary else 'no summary line'} (wanted pass>={SITE_SELF_TEST_FLOOR} fail=0):\n"
            + "\n".join("    " + line for line in (site_test.stdout + site_test.stderr).strip().splitlines()[-8:]))

# --------------------------------------------------------------- report / verdict
if REPORT:
    print("=" * 78)
    print("FLOW INTEGRITY (every figure DERIVED this run)")
    print("=" * 78)
    print(f"tracked workflows                     : {len(workflows)}")
    print(f"  ├─ require the regeneration step    : {len(need)}")
    print(f"  ├─ measured-exempt                  : {len(exempt_seen)}")
    print(f"  └─ run no `make -C rust` gate       : {len(workflows) - len(need) - len(exempt_seen)}")
    print(f"regeneration timeout floor            : {floor} min")
    print(f"standalone-default hand-offs          : 0 required, {len(hits)} found")
    print(f"hand-off consumers                    : {len(consumers)}")
    print(f"  ├─ verify provenance                : {len(verifying & consumers)}")
    print(f"  └─ registered as not yet verifying  : {len(unverified_registered)}")
    print(f"registered doctrines                  : {len(enforcers)}")
    print(f"  ├─ auto-triggered workflows         : {len(auto_workflows)}")
    print(f"  └─ of those, invoking the driver    : {len(driver_lane)}"
          f"  {'(the whole roster has a lane)' if driver_lane else '⛔ NONE'}")
    print(f"tracked Makefiles scanned             : {len(makefiles)}")
    print(f"  ├─ generator invocations w/ --debug|--trace : "
          f"{'⛔ present' if noisy_recipe else '0 (shipping path quiet)'}")
    print(f"  ├─ EBNF→json rules                  : {len(json_rules)}, "
          f"{len([k for k in json_rules if k in guarded])} guarded against make-3.81 whole seconds")
    print(f"  └─ other writers of the owned ast_pipeline path : {ap_writers}, "
          f"{ap_writers - len(ap_narrow)} at the owner's full feature set "
          f"({' '.join(sorted(owner_features or []))}, {owner_where})")
    print("-" * 78)
    if unverified_now:
        print("⚠️  ACCEPTED RISK — these are handed artifacts they do not verify. The ratchet stops")
        print("    the list growing; SHRINKING it is real remaining work, not a closed question:")
        for c in sorted(unverified_now):
            print(f"      - {c}")
        print("-" * 78)

if fails:
    print("flow-integrity: the gate flow has drifted —", file=sys.stderr)
    print("\n".join(fails), file=sys.stderr)
    print("\n  Reference: docs/book/src/gate-flow.md (\"The Gate Flow — Reference\").", file=sys.stderr)
    sys.exit(1)

print(f"flow-integrity: OK ({len(need)} workflow(s) regenerate, {len(exempt_seen)} measured-exempt, "
      f"recipe has one home, PREPARE on, 0 standalone-default hand-offs, 0 requires-a-defect "
      f"assertions, provenance ratchet {len(verifying & consumers)}/{len(consumers)}, "
      f"all {len(enforcers)} doctrines on the automatic lane via the driver, "
      f"0 guards testing an artifact they do not read, "
      f"shipping generation recipe quiet across {len(makefiles)} Makefile(s), "
      f"{len(json_rules)}/{len(json_rules)} EBNF→json rules guarded against make-3.81 whole seconds, "
      f"the owned ast_pipeline path written only at its full feature set by {ap_writers} other build line(s), "
      f"the books site built by {SITE_BUILDER} and deployed as a Pages artifact with mdBook {'/'.join(pin_values)} "
      f"in {len(pins)} workflows)")
PYEOF
