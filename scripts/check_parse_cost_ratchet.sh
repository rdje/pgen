#!/usr/bin/env bash
# scripts/check_parse_cost_ratchet.sh
#
# DOCTRINE `PARSE-COST-RATCHET` (structural + deterministic-oracle) — ENGINE-UNIVERSAL-SERVICES.20
# acceptance (d), under the 2026-08-14 ruling C.
#
#   A cost nothing measures is a cost that grows.
#
# ⛔ THE DEFECT THIS CLOSES — MEASURED, NOT HYPOTHETICAL. `.17` slice 9 shipped the guarded
# left-recursion admission, and the repository could not say what it had cost. EVERY gate here was
# GREEN across it: the generated lint, the two-sided repro ratchet, the corpus pass/fail count, and
# all registered doctrines. Nothing in the tree measured parse cost at all, so nothing could report
# that it had moved. What the change DID cost, on the metric this gate binds: **+10.59 % rule
# entries** (`docs/tasks/artifacts/engine_universal_services/guard_ab_entries.txt`).
#
# ⛔⛔ AND THE NUMBER THAT COMMISSIONED THIS GATE IS REFUTED, WHICH ARGUES FOR IT RATHER THAN
# AGAINST IT (`ENGINE-UNIVERSAL-SERVICES.20` slice 5 / `.26`, 2026-08-16). This header used to say
# the admission cost **+24.3 % parse time**. It is not reproducible from the raw data of the runs
# that produced it — seven estimator × era combinations put ARM2/ARM1 in [0.9909, 1.0433] — and the
# mechanism was a fixed-arm-order measurement artifact. A wall-clock figure nobody could re-derive
# was carried for three sessions, through five slices and a director-facing ruling, and was wrong
# by ~20 points. That is the case for a ratchet keyed on numbers a reader can re-derive.
#
# ⭐⭐ TWO TIERS, AND THE CHEAP ONE IS SOUND RATHER THAN A SHORTCUT.
#
#   TIER 1 (every run, ~2 s) — IDENTITY, on everything this gate PUBLISHES, in five arms:
#     (1) BASELINE IDENTITY. Re-hash the four inputs the baseline names: the grammar, the
#       generated parser, the instrument, and a digest over the sampled corpus files themselves.
#       The binding metric is an exact function of exactly those inputs (verified: deterministic
#       across repeated release runs, and byte-identical between the debug and release probes).
#       ⇒ if none of them moved, the measurement CANNOT have moved. This is a proof, not a
#       sampling heuristic — and when it fails it does not guess, it demands a re-measure.
#     (2) THE LR-FAMILY CLASSIFIER (`--verify-families`, ~0.1 s). Every generated parser's
#       declared `_lr` rule names must be classified by the shipped predicate.
#     (3) THE PUBLISHED FAMILY SHARE (`--verify-family-share`, ~1 s). The corpus-wide LR-family
#       share is re-hashed against the canonical derivation, and its raw counts must reproduce it.
#     (4) CO-PUBLICATION. Every designated live surface must carry that derived share, so it
#       cannot be quoted anywhere in the repository after it has gone stale.
#     (5) THE PROBE FINGERPRINT (`--verify-probe-fingerprint`, ~0.02 s). The four identity rows
#       are all SOURCES; the thing that produces the numbers is an untracked build artifact.
#       `rust/build.rs` now hashes every generated parser it resolves and the probe reports which
#       one it embeds, so this arm can ask the question the identity table could not. ⛔ At TIER 1
#       a mismatch is a NOTE, not a breach: this tier computes no measurement, so a stale probe
#       misleads nobody here. It becomes a REFUSAL at tier 2, which does.
#
#   TIER 2 (on demand, ~2.5 min) — THE RATCHET ITSELF. Re-run the instrument into a SCRATCH
#     directory and compare. Entries/committed/memo-hits must not RISE. Wall clock is reported
#     against a wide band and never fails the gate. ⛔ PRE-FLIGHTED on arm 5: a probe embedding a
#     different parser REFUSES before one file is measured.
#
# ⛔ ARMS 2-4 WERE ON DEMAND UNTIL `ENGINE-UNIVERSAL-SERVICES.21` ACCEPTANCE (f), AND THAT IS THE
# DEFECT (f) CLOSES. `--verify-families` rode tier 2, so it ran when an operator chose to
# re-measure and never on a commit; the family share was a hand-carried constant referenced only
# by the file that defined it and guarded by a comment reading *"re-derive it, do not edit this
# line"*. `.21` slice 1 had replaced a WRONG unwatched number with a RIGHT unwatched number —
# `docs/CLAIM_VERIFICATION.md` §6 names that as an anti-pattern in its own right. All three now
# ride the every-run tier, because they cost seconds and the thing they guard rots in silence.
#
# ⛔ WHY THE PARSER HASH IS THE TRIPWIRE AND NOT AN INCONVENIENCE. `generated/
# systemverilog_parser.rs` changes exactly when the parser's behaviour can change. Making the
# baseline stale on that event is what forces the re-measure at the moment the cost could have
# moved — instead of at some later moment nobody schedules. That is the direct fix for the
# `SV-CORPUS-GRAD.13i` finding: six tracked oracles carried a self-describing "instrument
# identity" block, only ONE was gate-checked, and four were measurably stale.
#
# ⛔ THE SAMPLE-INPUT DIGEST IS NOT REDUNDANT WITH THE PARSER HASH. The corpora are git
# SUBMODULES. A submodule bump changes what is measured without touching one byte of PGEN, so a
# parser hash alone would report a fresh baseline over a corpus that had changed underneath it.
#
# ⛔⛔ AND NONE OF THE FOUR IS THE EXECUTABLE — WHICH IS THE HOLE ARM 5 CLOSES
# (`ENGINE-UNIVERSAL-SERVICES.24`). All four rows are SOURCES. The numbers are produced by
# `rust/target/release/parseability_probe`, an untracked build artifact nothing hashed and nothing
# tied to the parser it was compiled from. `.20` slice 4 built one from a guard-suppressed
# experimental arm and this gate printed *"the measurement cannot have moved"* while `nm … |
# grep -c _lr_guard` read 0 against a pinned parser declaring 6. ⭐ The gap fails in the PASSING
# direction, which is why it is closed rather than documented: on four sampled files that wrong
# binary reports 762,345 rule entries where the shipped one reports 11,240,430, and a FALL is not
# a breach here — it is a note inviting a rebaseline that would lower the ratchet permanently to a
# number no real parser produces.
#
# ⚠️ HONEST LIMIT, stated rather than discovered later (DOCTRINE_ENFORCEMENT.md §3). The binding
# metric observes the PROTOCOL graph; a production parse with no diagnostic consumer runs the FUSED
# `cascade_*` graph, which ticks no per-rule counters. And a counter counts EVENTS — a rise in the
# cost PER event is invisible to it on any graph. ⭐ That is a PROPERTY of the metric, not a
# measurement of it, which is why it is stated here without a number: it cannot go stale.
#
# ⛔⛔ IT USED TO CARRY A NUMBER — *"at least ~8.9× less sensitive than wall clock"* — AND BOTH OF
# ITS TERMS WERE WRONG (`ENGINE-UNIVERSAL-SERVICES.26`). It was `24.3 / 2.741`: a refuted
# wall-clock numerator, over a denominator that was the wrong quantity independently of that.
# Sensitivity is how much the counter MOVED, not how large the rule family is — and the flip moved
# the binding counters **+10.59 %**, 3.49× larger than the whole family's own entry count. The
# factor is RETIRED, not re-computed: it fails under every reading available (0.41× on the point
# estimate, 1.82× on the most adversarial pairing), and `.20` (b) established that no admissible
# wall-clock figure for the change exists to rebuild it from. ⛔ The share ITSELF is a correctly
# measured live quantity and is unaffected; it stays co-published and gated by arms 3-4.
# ⚠️ It READ 0.681 %/~35× until `.21`, because the classifier that measured it counted only
# `_lr_base`/`_lr_suffix` — no `_lr_seed`, and in a family named for the GUARD, no `_lr_guard` rule
# at all: 75.1 % of the family's entries were uncounted. ⭐ The digits are deliberately NOT
# repeated in this comment: a gate that both publishes a number and checks it is checking itself.
# What binds is STRUCTURAL work, exactly; this gate does not claim to price the fused graph. The
# wall-clock advisory is the only view of the other graph and is machine-dependent, which is
# precisely why it advises and does not bind. Neither metric alone is sufficient, and the report
# says so on every run.
#
# ⚠️ The vendored corpora are submodules, so a hosted checkout without them cannot measure at all.
# That is reported as NOT EVALUATED — loudly, never as a pass
# (docs/decisions/feedback_a_check_that_cannot_run_must_say_so.md).
#
# ⭐ WHAT GIT HOLDS OF THE BASELINE (REPO-HYGIENE.3, 2026-11-19). The baseline's two tables, its page and its
# wall-clock file are what the instrument writes: benchmark outputs, local and ignored. Git holds ONE LINE PER
# ADOPTION in `adopted_baselines.tsv` beside them: the four identity digests, the three binding totals (the ceiling)
# and the sha256 of the three files that are exact functions of the tree. Tier 1 reads the identity from that line,
# so it is evaluated on a checkout that has none of the files. A local file that is not the one the line names is a
# breach: it is not the baseline. Tier 2 compares with the line's totals when the table is absent, and writes an
# absent table when its re-measure IS the adopted one. The rebaseline writes the files and appends the line
# together (scripts/parse_cost_baseline_record.py is the record's one reader).
#
# CONTRACT (DOCTRINE_ENFORCEMENT.md §4): exit code is the verdict (0 holds / 1 breach / 2 refuses);
# explains on stderr; deterministic; does not mutate tracked state (the rebaseline, the deliberate adoption, appends
# one line to the record); path-agnostic.
#
# Usage:
#   bash scripts/check_parse_cost_ratchet.sh                  # tier 1 (identity)
#   PGEN_PARSE_COST_REMEASURE=1 bash scripts/check_parse_cost_ratchet.sh    # + tier 2 (ratchet)
#   PGEN_PARSE_COST_REBASELINE=1 bash scripts/check_parse_cost_ratchet.sh   # promote a new baseline
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"; cd "$ROOT" || exit 2

exec python3 - "$@" <<'PYEOF'
import hashlib, json, os, re, shutil, subprocess, sys, time

ROOT = os.getcwd()
INSTRUMENT = "stimuli/sv/corpus_parse_cost.py"
MANIFEST = "stimuli/sv/parse_cost_sample.tsv"
ART = "docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet"
STATE = os.environ.get("PGEN_PARSE_COST_STATE_DIR", "rust/target/parse_cost_ratchet")
GRAMMAR_FILE = "grammars/systemverilog.ebnf"
GENERATED_PARSER = "generated/systemverilog_parser.rs"
GENERATED_DIR = "generated"
FAMILY_SHARE = f"{ART}/family_share.json"

# ── the CO-PUBLICATION surfaces (`ENGINE-UNIVERSAL-SERVICES.21` acceptance (f)) ─────────────────
#
# ⛔ THE NUMBER'S FAILURE MODE WAS NEVER "somebody edits the constant". It was that ONE figure was
# hand-copied into four documents and went stale in all of them at once, silently, because no
# reader could tell a live claim from a quotation. Gating the constant alone would fix the file
# nobody was reading from. ⇒ every surface that states the bound as a LIVE fact carries the
# derived share, and this gate holds them equal to the artifact — the second leg
# `SV-CORPUS-DENOMINATOR` uses, for the same reason.
#
# ⚠️ `check_parse_cost_ratchet.sh` is deliberately NOT in this list: an assertion about a file
# cannot live inside that file as a literal
# (docs/decisions/reference_self_referential_assertion_is_unsound.md). Its header now cites the
# artifact instead of repeating the digits, which removes the copy rather than checking it.
LIVE_SURFACES = [
    "TOOLBOX.md",
    "DOCTRINE_ENFORCEMENT.md",
    "docs/knowledge/a-deterministic-counter-cannot-see-a-per-entry-cost-rise.md",
    f"{ART}/cost.md",
]
SHARE_ANCHOR_MARK = "Live LR-family share"
# ⛔ ONE VALUE, NOT A PAIR, SINCE `ENGINE-UNIVERSAL-SERVICES.26`. The anchor was
# `share/blind-spot-factor`; the factor is retired because both of its terms were wrong (see the
# honest-limit block above). ⭐ A surface left on the old `2.741/8.9` form does not silently half-
# match: `2.741` is not followed by a closing backtick there, so the paragraph yields NO anchor and
# the call site reports it as MISSING. Failing loudly on the superseded form is the point.
SHARE_TUPLE_RE = re.compile(r"`(\d+\.\d+)`")

# ⛔ ONE PREDICATE, IMPORTED — NOT A SECOND SPELLING (`SV-CORPUS-GRAD.13c.2w`). The containment
# invariant below and the arm toolkit's `containment.py` both call
# `scripts/parse_cost_containment.py`. Coding it twice is exactly
# [[one-metric-name-two-predicates-is-a-contract-defect]], measured in this repository on
# `unreachable_rules` three days ago: one metric name, two implementations, both right about
# different populations, and a contract nobody could adjudicate.
sys.path.insert(0, os.path.join(ROOT, "scripts"))
try:
    import parse_cost_containment as CONTAINMENT
    CONTAINMENT_IMPORT_ERROR = None
except Exception as exc:  # pragma: no cover - a missing module is reported, never silently skipped
    CONTAINMENT, CONTAINMENT_IMPORT_ERROR = None, exc
# REPO-HYGIENE.3 (2026-11-19): the baseline's files are LOCAL OUTPUTS. Git holds one line per adoption
# (`adopted_baselines.tsv`), and that line is what the tree and the local files are held to. One reader of it, shared
# with the emission chain; the tracked-or-local question has one answer too (scripts/local_output.py).
try:
    import parse_cost_baseline_record as BASELINE_RECORD
    from local_output import is_tracked
except Exception as exc:
    print(f"parse-cost-ratchet: REFUSING — the reader of the adoption record could not be imported: {exc}",
          file=sys.stderr)
    sys.exit(2)
RECORD = BASELINE_RECORD.RECORD
BASELINE_FILES = ("entries.tsv", "rule_costs.tsv", "cost.md", "advisory.json")

REMEASURE = os.environ.get("PGEN_PARSE_COST_REMEASURE", "0") == "1"
REBASELINE = os.environ.get("PGEN_PARSE_COST_REBASELINE", "0") == "1"

# ⛔ The advisory band is WIDE on purpose. It is compared across whatever machine happens to run
# it, and this leaf's own history is the argument: the first cost figure recorded here, `~11 %`,
# was wrong because it compared wall clock across "materially faster machine conditions". A tight
# band on a machine-dependent number manufactures false alarms, and a gate that cries wolf is
# a gate people learn to bypass.
ADVISORY_BAND_PCT = 50.0

failures, notes, unevaluated = [], [], []


def fail(msg):
    failures.append(msg)


def sha256_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


# ── the identity reader, as a pure function so it can carry ground truth ────────────────────────
IDENT_ROW = re.compile(r"^\|\s*([a-z ]+?)\s*\|\s*`([^`]+)`\s*\|\s*`([0-9a-f]{64})`\s*\|\s*$")


def read_identity(text):
    """Every `| label | \\`path\\` | \\`sha256\\` |` row of the baseline's identity table.

    ⛔ Anchored on a 64-hex-digit third cell rather than on "a row in the identity section".
    A section-scoped reader silently returns nothing when the heading is renamed, and returning
    nothing would read as "no identity to check" — a miss in the passing direction, which is the
    failure shape this whole tree exists to remove.
    """
    out = {}
    for line in text.splitlines():
        m = IDENT_ROW.match(line)
        if m:
            out[m.group(1).strip()] = (m.group(2), m.group(3))
    return out


def share_anchors(text):
    """Every `share/factor` tuple inside a PARAGRAPH carrying the live-share MARKER.

    ⛔ Marker-scoped for the same reason `check_sv_corpus_denominator.sh` is: this bound has an
    ERA — it was published as `0.681/35.7` before `.21` corrected the classifier — and a
    historical citation is history, not a stale live claim (supersede-don't-mutate). Only a
    paragraph that declares itself live is read.
    ⚠️ Paragraph-scoped rather than line-scoped, because the book and TOOLBOX wrap their prose, so
    the marker and the tuple legitimately land on different lines. ALL tuples in a marker
    paragraph are returned, so an unrelated number sharing it fails loudly instead of being
    silently averaged into agreement.
    """
    out = []
    for para in re.split(r"\n[ \t]*\n", text):
        if SHARE_ANCHOR_MARK not in para:
            continue
        out.extend(m.group(1) for m in SHARE_TUPLE_RE.finditer(para))
    return out



def _net_of_retired_work_verdict(base_rules, new_rules, edges, declared, d_committed, base_edges=None):
    """PURE verdict for `declared_alternatives_net_of_retired_work` (SV-CORPUS-GRAD.3.37), so the
    self-check can drive it with dicts and both arms are ground truth. Returns (holds, detail);
    RAISES on a row that would turn the acceptance into a waiver (a declared pre-existing
    NONTERMINAL).

    THE SHAPE: a grammar change that ADMITS keyword-terminal alternatives the standard requires
    (A.8.4's `null` primary, the `[ local :: ]` class_qualifier) — tried at every position their
    ordered choice reaches and almost never matched — and, in the SAME tree, RE-SPELLS existing
    paths so that other work retires (a static-only lifetime tries one terminal where `lifetime`
    tried two; a body parameter path moves onto the with-default rules). No single sibling covers
    it: the terminal identities need `committed` flat, containment refuses any fall, and the
    profile-split predicate refuses a rise on a pre-existing name.

    ASSERTS, per rule and over the run:
      (1) every DECLARED pre-existing name is a TERMINAL in the measured grammar's reference graph
          (its only reference is `trivia`) — a nonterminal's rise cannot be waived by declaring it;
      (2) every rule name NEW TO THE GRAMMAR is declared — a rule the BASELINE's reference graph
          already names (`base_edges`) and that merely had zero entries then is a pre-existing rule
          whose first appearance is judged under (4), not a new one (measured: `method_call_body`
          0 -> 3 on the first evaluation, from a sampled file that now stops elsewhere);
      (3) `trivia` rose by at most the sum of the declared terminals' rises — each terminal attempt
          buys one memoized prefix lookup and nothing else;
      (4) every OTHER pre-existing rule whose entries rose is COVERED: the sum of those rises is at
          most the sum of the falls on pre-existing rules — work moved (a re-spelling) or the
          sampled text advanced, and the change retired more than it moved;
      (5) `committed` did not rise over the run — the parser commits no more frames than before.
    ⚠️ HONEST BOUND: like its siblings this explains the SHAPE of a rise, not that the terminal
    attempts were unavoidable. It is the right acceptance only when the admitted alternatives are
    required for the grammar to derive its standard's language and each terminal sits LAST in its
    ordered choice, so it is tried only where every earlier alternative already failed.
    """
    declared = set(declared)
    terminals, nonterminals = [], []
    for r in sorted(declared):
        if r in base_rules:
            refs = [t for t in edges.get(r, []) if t != "trivia"]
            (nonterminals if refs or r not in edges else terminals).append(r)
    if nonterminals:
        raise RuntimeError(f"{nonterminals} pre-existed and are not terminals — `introduced` may "
                           f"name NEW rules and the keyword TERMINALS of the admitted alternatives; "
                           f"declaring a pre-existing nonterminal would waive real work on it")
    known_before = set(base_rules) | (set(base_edges) if base_edges is not None else set())
    undeclared_new = sorted(r for r in new_rules if r not in known_before and r not in declared)
    if undeclared_new:
        return False, (f"{len(undeclared_new)} rule name(s) new to the measurement are not declared "
                       f"as introduced: " + " ".join(undeclared_new[:5]))
    # ENGINE-UNIVERSAL-SERVICES.182: a rule the change RETIRED is absent from the new table (the instrument writes only
    # the rules a run entered), so it reads as 0 here, a fall. It used to be looked up directly and raised KeyError on the
    # first measurement that retired a rule outright (release 1.0.256, `expression_base`), the very work (4) credits.
    d = {r: new_rules.get(r, {}).get("entries", 0) - base_rules.get(r, {}).get("entries", 0)
         for r in (set(base_rules) | set(new_rules)) if r in known_before or r in base_rules}
    term_rise = sum(max(0, d.get(t, 0)) for t in terminals)
    trivia_rise = d.get("trivia", 0)
    if trivia_rise > term_rise:
        return False, (f"`trivia` rose {trivia_rise:+,} but the declared terminals rose only "
                       f"{term_rise:+,} in total — the prefix lookups are not the terminals' own")
    other_rise = sum(v for r, v in d.items() if v > 0 and r not in terminals and r != "trivia")
    falls = sum(-v for v in d.values() if v < 0)
    if other_rise > falls:
        return False, (f"pre-existing rules outside the declared terminals rose {other_rise:+,} "
                       f"in total while the change retired only {falls:,} entries elsewhere — the "
                       f"rise is not covered by moved work")
    if d_committed > 0:
        return False, f"committed rose {d_committed:+,} — the parser commits more frames than before"
    return True, (f"declared terminals {' '.join(terminals)} rose {term_rise:+,} (unmatched attempts), "
                  f"`trivia` {trivia_rise:+,} (their prefix lookups), other pre-existing rises "
                  f"{other_rise:+,} covered by {falls:,} retired entries, committed {d_committed:+,}")


# ── ENGINE-UNIVERSAL-SERVICES.182 — a rise the director's functionality-first ruling defers ──────
#
# The director, 2026-12-15 (verbatim): "the number 1 priority is to get functionality right. speed optimization
# commes as another step. The idea is to keep speed reasonably fast but do not obsess about it now. There will be
# other task-trees just for that." Then: "if the speed repair is quick and resolve the speed degradation fine,
# otherwise do not stress about it, postpone it for later as long as the functionality is ok." And 2026-12-16: "For
# all PGEN parsers, it is functionality first, and speed second with functionality locked."
# (`docs/decisions/feedback_correctness_before_speed.md`.) So a release's speed gate is run and its verdict written in
# the release's record, and a refusal does not stop the release. Every other invariant here EXPLAINS a rise's shape;
# a functional release that moves a hundred rules at once has no one shape, and before this invariant its only
# outcomes were the two this gate was built to remove: keep the functional repair out, or skip the gate.
#
# ⛔ IT IS NOT A WAIVER, for three reasons the gate re-checks on every run:
#   * from/to are exact (as for every row), so the row covers this rise and no other;
#   * the row's leaf must be an OPEN leaf of its tree (`- ID:` / `Status:` form): the rise is owned by work that is
#     still to be done. A leaf closed while the row is live refuses: its owner went away and the cost stayed;
#   * that leaf's own text must record the metric and both integers, so the tree, not only this file, says which
#     rise waits on it.
# ⚠️ HONEST BOUND: it explains nothing about the rise. The attribution it prints (rules introduced and retired, the
# pre-existing rises and falls, how much of the rise sits inside the sub-graph the new rules reach) is a reading for
# the owning leaf, never a condition. When the director lifts the ruling, this invariant is deleted and every live
# row that names it fails.
DEFERRAL_OPEN_STATUSES = ("pending", "todo", "doing", "proposed", "active")


def _leaf_block(tree_text, leaf):
    """The text of leaf `leaf` in a task tree written in the `- ID: \\`LEAF\\`` form, from its ID line to the next ID
    line or `## ` heading; None when the tree has no such leaf."""
    lines = tree_text.split("\n")
    start = next((i for i, line in enumerate(lines) if line.strip() == f"- ID: `{leaf}`"), None)
    if start is None:
        return None
    end = next((j for j in range(start + 1, len(lines))
                if lines[j].lstrip().startswith("- ID: ") or lines[j].startswith("## ")), len(lines))
    return "\n".join(lines[start:end])


def _deferral_verdict(block, metric, frm, to):
    """PURE verdict for `deferred_by_functionality_first`: (holds, detail). `block` is the owning leaf's text, or None
    when its tree has no such leaf."""
    if block is None:
        return False, "the owning leaf is not in its tree, so nothing owns the deferred rise"
    m = re.search(r"^\s*Status:\s*`([a-z-]+)`", block, re.M)
    if not m:
        return False, "the owning leaf has no `Status:` line, so whether it is open cannot be read"
    if m.group(1) not in DEFERRAL_OPEN_STATUSES:
        return False, (f"the owning leaf is `{m.group(1)}`, not open: its owner went away and the cost stayed "
                       f"(promote a baseline that holds, or open the leaf that owns the rise now)")
    if f"`{metric}`" not in block:
        return False, f"the owning leaf does not name the metric `{metric}`"
    for n in (frm, to):
        spelled = (re.escape(f"{n:,}"), re.escape(str(n)))
        if not any(re.search(rf"(?<![\d,]){s}(?![\d,])", block) for s in spelled):
            return False, f"the owning leaf does not record {n:,}, so the tree does not say this rise waits on it"
    return True, f"owned by an open leaf (`{m.group(1)}`) that records `{metric}` {frm:,} -> {to:,}"


def local_state(exists, tracked, digest, wanted):
    """What one local baseline file is, from four facts: is it on disk, does the index hold it, its sha256, and the
    sha256 the record's last line names for it (None: the record names none — advisory.json is wall clock).

      held             on disk and the record's bytes
      not-adopted      on disk and NOT the record's bytes: a breach, it is not the baseline
      unheld           on disk and the record names no digest for it
      absent           not on disk and not in the index: a local output this checkout does not have
      broken-checkout  not on disk and the index holds it: a breach
    """
    if not exists:
        return "broken-checkout" if tracked else "absent"
    if wanted is None:
        return "unheld"
    return "held" if digest == wanted else "not-adopted"


def self_check():
    """GROUND TRUTH, re-run on every invocation (microseconds). Positive controls AND negatives;
    a MISS refuses (exit 2) rather than reporting a clean tree
    (docs/decisions/feedback_instrument_needs_ground_truth.md)."""
    h = "0" * 64
    for facts, want in (((True, False, h, h), "held"), ((True, True, h, h), "held"),
                        ((True, False, "1" * 64, h), "not-adopted"), ((True, False, None, None), "unheld"),
                        ((False, False, None, h), "absent"), ((False, True, None, h), "broken-checkout")):
        if local_state(*facts) != want:
            print(f"parse-cost-ratchet: REFUSING — control: a local baseline file with (exists, tracked, digest, "
                  f"wanted) = {facts} read {local_state(*facts)!r}, wanted {want!r}", file=sys.stderr)
            sys.exit(2)
    cases = [
        (f"| grammar | `grammars/systemverilog.ebnf` | `{h}` |", {"grammar": ("grammars/systemverilog.ebnf", h)}),
        (f"| generated parser | `generated/x.rs` | `{h}` |", {"generated parser": ("generated/x.rs", h)}),
        # a table row that is NOT an identity row must not be absorbed
        ("| rule entries | **416,841,264** | more work |", {}),
        # a truncated / non-hex digest is not a sha256 and must not pass as one
        ("| grammar | `g.ebnf` | `deadbeef` |", {}),
        # prose that merely mentions a hash is not a row
        (f"the sha256 is `{h}` today", {}),
    ]
    misses = 0
    for text, want in cases:
        got = read_identity(text)
        if got != want:
            print(f"parse-cost-ratchet: CONTROL MISSED: {text!r} want={want} got={got}",
                  file=sys.stderr)
            misses += 1
    anchor_cases = [
        (f"x **{SHARE_ANCHOR_MARK} `2.741`** y", ["2.741"]),
        # the marker and the value wrapped onto separate lines of one paragraph
        (f"{SHARE_ANCHOR_MARK} —\nthe share is `2.741` today", ["2.741"]),
        # ⭐ the SAME digits with no marker are an era-dated citation, and must stay invisible
        ("the share was `0.681` before .21 corrected it", []),
        # a marker with no value is a missing anchor, which the call site treats as missing
        (f"{SHARE_ANCHOR_MARK} — pending re-derivation", []),
        # unbackticked digits are prose, not an anchor
        (f"{SHARE_ANCHOR_MARK} 2.741", []),
        # ⛔ THE SUPERSEDED PAIR FORM MUST NOT HALF-MATCH (`.26`). A surface still carrying
        # `2.741/8.9` yields nothing, so it is reported MISSING rather than silently agreeing on
        # its first component — the retired factor cannot ride along unnoticed.
        (f"{SHARE_ANCHOR_MARK} `2.741/8.9`", []),
        # two anchors, both seen — so disagreement fails rather than being averaged
        (f"{SHARE_ANCHOR_MARK} `2.741`\n{SHARE_ANCHOR_MARK} `9.999`", ["2.741", "9.999"]),
        # a paragraph WITHOUT the marker is not read even if it is adjacent to one
        (f"{SHARE_ANCHOR_MARK} `2.741`\n\nelsewhere `1.234` is quoted", ["2.741"]),
    ]
    for text, want in anchor_cases:
        got = share_anchors(text)
        if got != want:
            print(f"parse-cost-ratchet: CONTROL MISSED: {text!r} want={want} got={got}",
                  file=sys.stderr)
            misses += 1
    # ── declared_alternatives_net_of_retired_work: the real shape (positive) and its refusals ──
    edges = {"primary": ["kw_null", "kw_this", "trivia"], "kw_null": ["trivia"], "kw_local": ["trivia"],
             "lifetime": ["kw_static", "kw_automatic"], "kw_automatic": ["trivia"], "trivia": [], "list": ["item"]}
    base = {"kw_null": {"entries": 100, "committed": 1, "memo_hits": 0}, "kw_local": {"entries": 10, "committed": 0, "memo_hits": 0},
            "trivia": {"entries": 1000, "committed": 900, "memo_hits": 500}, "lifetime": {"entries": 80, "committed": 20, "memo_hits": 0},
            "kw_automatic": {"entries": 80, "committed": 0, "memo_hits": 0}, "list": {"entries": 5, "committed": 5, "memo_hits": 0}}
    def new(**over):
        n = {k: dict(v) for k, v in base.items()}
        n["kw_null"]["entries"] = 150; n["kw_local"]["entries"] = 60; n["trivia"]["entries"] = 1090
        n["lifetime"]["entries"] = 0; n["kw_automatic"]["entries"] = 0; n["static_only"] = {"entries": 80, "committed": 20, "memo_hits": 0}
        n["list"]["entries"] = 12          # a small undeclared rise, covered by the 160 retired
        for k, v in over.items(): n.setdefault(k, {"entries": 0, "committed": 0, "memo_hits": 0}).update(v)
        return n
    decl = ["kw_null", "kw_local", "static_only"]
    net_cases = [
        ("positive: terminals + trivia rise, work retired, committed down", new(), decl, -5, True),
        ("trivia rises MORE than the declared terminals", new(trivia={"entries": 1300}), decl, -5, False),
        ("an undeclared pre-existing rule rises beyond the retired work", new(list={"entries": 500}), decl, -5, False),
        ("committed rises over the run", new(), decl, +3, False),
        ("a new rule name left undeclared", new(), ["kw_null", "kw_local"], -5, False),
    ]
    for name, n_rules, declared, dc, want in net_cases:
        got, _detail = _net_of_retired_work_verdict(base, n_rules, edges, declared, dc)
        if got != want:
            print(f"parse-cost-ratchet: CONTROL MISSED: net-of-retired-work `{name}` want={want} got={got}", file=sys.stderr)
            misses += 1
    # a rule the baseline's graph names but that had zero entries then (absent from the base table)
    # is a PRE-EXISTING rule: its first appearance is covered by the falls, not refused as undeclared
    got, _ = _net_of_retired_work_verdict(base, new(old_zero={"entries": 3}), edges, decl, -5, dict(edges, old_zero=["trivia"]))
    if got is not True:
        print("parse-cost-ratchet: CONTROL MISSED: a pre-existing zero-entry rule's first appearance must not read as a new rule", file=sys.stderr); misses += 1
    got, _ = _net_of_retired_work_verdict(base, new(old_zero={"entries": 3}), edges, decl, -5, edges)
    if got is not False:
        print("parse-cost-ratchet: CONTROL MISSED: a rule absent from BOTH the base table and the base graph is new and must be declared", file=sys.stderr); misses += 1
    try:
        _net_of_retired_work_verdict(base, new(), edges, ["kw_null", "lifetime"], -5)
        print("parse-cost-ratchet: CONTROL MISSED: a declared pre-existing NONTERMINAL must refuse", file=sys.stderr); misses += 1
    except RuntimeError:
        pass
    # `.182`: a rule the change retired is ABSENT from the new table, as the instrument writes it, and is a fall
    retired = new(); del retired["lifetime"]
    try:
        got, _ = _net_of_retired_work_verdict(base, retired, edges, decl, -5)
    except Exception as exc:
        got = f"raised {exc!r}"
    if got is not True:
        print(f"parse-cost-ratchet: CONTROL MISSED: a retired rule absent from the new table must read as a fall, got {got}",
              file=sys.stderr); misses += 1
    # ── deferred_by_functionality_first (`.182`): the leaf reader and the verdict, positive and refusing ──
    tree = ("## Task Tree\n\n- ID: `T.1`\n  Status: `done`\n  Goal: x\n\n- ID: `T.2`\n  Status: `pending`\n"
            "  Goal: the `entries` rise 407,894,592 -> 417,806,747 and `memo_hits` 174739392 -> 175248748\n\n"
            "- ID: `T.3`\n  Goal: no status\n\n## Current Frontier\n\n`T.2` 1,000\n")
    if _leaf_block(tree, "T.9") is not None or "407,894,592" not in (_leaf_block(tree, "T.2") or "") \
            or "1,000" in (_leaf_block(tree, "T.2") or "x"):
        print("parse-cost-ratchet: CONTROL MISSED: the leaf reader must find T.2, stop at the next ID or heading, "
              "and find no T.9", file=sys.stderr); misses += 1
    deferral_cases = [
        ("positive: an open leaf naming the metric and both integers (thousands separators)", "T.2", "entries", 407894592, 417806747, True),
        ("positive: plain digits", "T.2", "memo_hits", 174739392, 175248748, True),
        ("a closed leaf", "T.1", "entries", 407894592, 417806747, False),
        ("a leaf with no status", "T.3", "entries", 407894592, 417806747, False),
        ("no such leaf", "T.9", "entries", 407894592, 417806747, False),
        ("the metric not named", "T.2", "committed", 407894592, 417806747, False),
        ("the `to` not recorded", "T.2", "entries", 407894592, 417806748, False),
        ("a number inside a longer one is not recorded", "T.2", "entries", 7894592, 417806747, False),
    ]
    for name, leaf_id, metric, frm, to, want in deferral_cases:
        got, _detail = _deferral_verdict(_leaf_block(tree, leaf_id), metric, frm, to)
        if got != want:
            print(f"parse-cost-ratchet: CONTROL MISSED: deferral `{name}` want={want} got={got}", file=sys.stderr)
            misses += 1
    if misses:
        print(f"parse-cost-ratchet: the identity/anchor readers do not discriminate "
              f"({misses} control(s) missed); refusing", file=sys.stderr)
        sys.exit(2)


self_check()

# ── preconditions ───────────────────────────────────────────────────────────────────────────────
for p in (INSTRUMENT, MANIFEST, RECORD):
    if not os.path.isfile(p):
        print(f"parse-cost-ratchet: REFUSING — required file missing: {p}", file=sys.stderr)
        sys.exit(2)

# ⭐ THE BASELINE'S IDENTITY AND ITS CEILING ARE READ FROM THE RECORD (REPO-HYGIENE.3). They used to be read from
# cost.md and entries.tsv, which the instrument writes: benchmark outputs, out of Git since 2026-11-19. A ratchet whose
# baseline is a local file compares with whatever is on disk; the record's last line is what was ADOPTED.
try:
    adopted = BASELINE_RECORD.last()
except BASELINE_RECORD.RecordError as exc:
    print(f"parse-cost-ratchet: REFUSING — {RECORD} cannot be read as a record of adoptions: {exc}", file=sys.stderr)
    sys.exit(2)
if adopted is None and not REBASELINE:
    print(f"parse-cost-ratchet: REFUSING — {RECORD} holds NO adoption. A ratchet with no adopted baseline has "
          f"nothing to hold the tree to. Adopt a first one:\n"
          f"        make -C rust SHELL=/bin/bash sv_parse_cost_rebaseline", file=sys.stderr)
    sys.exit(2)
ident = ({label: (None, adopted[col]) for label, col in BASELINE_RECORD.IDENTITY.items()} if adopted else {})

# The four files of the local baseline, each held to that line. A present file that is not the adopted one is a
# breach; so is an absent one the index still tracks; an absent local one is named, and what needs it is not evaluated.
baseline_local = {}
for _name in BASELINE_FILES:
    _path = f"{ART}/{_name}"
    _exists = os.path.isfile(_path)
    _wanted = adopted[BASELINE_RECORD.FILES[_name]] if (adopted and _name in BASELINE_RECORD.FILES) else None
    _digest = sha256_of(_path) if (_exists and _wanted) else None
    baseline_local[_name] = local_state(_exists, (not _exists) and is_tracked(ROOT, _path), _digest, _wanted)
    if baseline_local[_name] == "broken-checkout":
        fail(f"{_path} is TRACKED and absent from the tree: a broken checkout, not a local output")
    elif baseline_local[_name] == "not-adopted":
        fail(f"the local {_path} is NOT the adopted baseline: its sha256 is `{_digest[:16]}…` and the last line of "
             f"{RECORD} (adopted {adopted['adopted']}) names `{_wanted[:16]}…`.\n"
             f"      A baseline is adopted by the rebaseline, which writes the file and the record's line together; a "
             f"file that differs was edited, or belongs to another adoption.\n"
             f"      Put the adopted file back (the rebaseline keeps the one it replaced under "
             f"{STATE}/previous_baseline/), or delete this one and re-measure an unmoved tree, which writes it:\n"
             f"        make -C rust SHELL=/bin/bash sv_parse_cost_ratchet")
absent_local = [n for n in BASELINE_FILES if baseline_local[n] == "absent"]
if absent_local:
    unevaluated.append(f"{', '.join(absent_local)} under {ART}: local output(s) this checkout does not have. The "
                       f"identity and the binding totals are read from {RECORD}; what needs the files (accept flips, "
                       f"the per-rule attribution of an accepted rise, the wall-clock advisory) is not evaluated. A "
                       f"re-measure of an unmoved tree writes them: make -C rust SHELL=/bin/bash sv_parse_cost_ratchet")

# The sampled corpus files, from the pinned manifest.
sample = []
with open(MANIFEST, encoding="utf-8") as fh:
    for line in fh:
        line = line.rstrip("\n")
        if line.strip() and not line.startswith("#"):
            parts = line.split("\t")
            if len(parts) == 2:
                sample.append(parts[1])

corpus_present = bool(sample) and all(os.path.isfile(os.path.join(ROOT, f)) for f in sample)

# ── TIER 1: identity ────────────────────────────────────────────────────────────────────────────
def sample_input_digest(files):
    h = hashlib.sha256()
    for rel in files:
        h.update(rel.encode("utf-8"))
        h.update(b"\0")
        with open(os.path.join(ROOT, rel), "rb") as fh:
            for chunk in iter(lambda: fh.read(1 << 20), b""):
                h.update(chunk)
        h.update(b"\0")
    return h.hexdigest()


live = {}
# ⛔⛔ THE GRAMMAR IS KEYED SEMANTICALLY, NOT BY BYTES (`ENGINE-UNIVERSAL-SERVICES.38`).
# The EBNF frontend strips comments, so a comment-only edit moved the file's sha while leaving
# `generated/systemverilog_parser.rs` — and therefore every binding counter — byte-identical.
# Measured 2026-08-20: that made THIS tier fail and BLOCKED EVERY COMMIT, for a change that
# provably cannot move a number. ⭐ And the byte row bought nothing: the parser is keyed by bytes
# just below, and any grammar change able to move a counter necessarily moves the parser — so the
# grammar row could only fire alongside it, or ALONE AND FALSELY.
# ⛔ ONE DEFINITION: this shells out to `check_baseline_identity.sh --digest`, which is also what
# BASELINE-IDENTITY uses, rather than becoming a third in-repo copy of the same hash.
if os.path.isfile(GRAMMAR_FILE):
    _d = subprocess.run([os.path.join(ROOT, "scripts", "check_baseline_identity.sh"),
                         "--digest", "ebnf_raw_ast",
                         os.path.relpath(GRAMMAR_FILE, ROOT)],
                        capture_output=True, text=True)
    if _d.returncode == 0 and re.fullmatch(r"[0-9a-f]{64}", _d.stdout.strip() or ""):
        live["grammar raw ast"] = _d.stdout.strip()
    else:
        unevaluated.append(f"the semantic (raw_ast) digest of {GRAMMAR_FILE} could not be derived "
                           f"— build it with `make -C rust ast_pipeline`")
else:
    unevaluated.append(f"{GRAMMAR_FILE} is absent")
if os.path.isfile(GENERATED_PARSER):
    live["generated parser"] = sha256_of(GENERATED_PARSER)
else:
    unevaluated.append(f"{GENERATED_PARSER} is absent — generated/ is not tracked; regenerate "
                       f"with `make -C rust SHELL=/bin/bash regenerate_generated_parsers`")
# ⛔ THE INSTRUMENT IS AN INPUT TOO (`ENGINE-UNIVERSAL-SERVICES.21`). The BINDING counters are an
# exact function of grammar+parser+inputs and the instrument only reads them — but `entries.tsv`
# also publishes `lr_entries`/`lr_committed` and `cost.md` a family share, and those ARE functions
# of the instrument's classifier. Correcting that classifier staled every published family number
# while this tier reported `fresh`. A baseline's identity must name everything its ARTIFACT
# depends on, not everything its headline metric depends on.
if os.path.isfile(INSTRUMENT):
    live["instrument"] = sha256_of(INSTRUMENT)
else:
    unevaluated.append(f"{INSTRUMENT} is absent — the instrument that produced the baseline")
if corpus_present:
    live["sample inputs"] = sample_input_digest(sample)
else:
    unevaluated.append("the vendored SV corpora are git submodules and the pinned sample is not "
                       "fully checked out here")

# ⛔ A REBASELINE IS THE ACT THAT RESOLVES AN IDENTITY DIVERGENCE, SO IT CANNOT BE BLOCKED BY ONE
# (`ENGINE-UNIVERSAL-SERVICES.21`). Deriving these as hard failures on every path deadlocked the
# only supported way to adopt a NEW identity input: the `instrument` row cannot exist until a
# rebaseline writes it, and the rebaseline refused to write while the row was missing. Under
# `PGEN_PARSE_COST_REBASELINE=1` both conditions are reported as NOTES and the re-measure decides;
# on every other path they stay hard failures, unchanged. ⭐ This is not a relaxation of the gate:
# a rebaseline is an explicit, deliberate, env-gated operator act whose entire purpose is to
# declare "this tree is the new reference", and it still refuses if the RATCHET itself breaches.
def identity_problem(msg):
    (notes if REBASELINE else failures).append(
        (msg + "  [reported as a note: PGEN_PARSE_COST_REBASELINE=1 is set, and adopting the "
                "current tree is what a rebaseline is for]") if REBASELINE else msg)


stale = []
for label, digest in live.items():
    if label not in ident:
        identity_problem(f"the baseline's identity table has no `{label}` row, so that input "
                         f"is unguarded")
        continue
    if ident[label][1] != digest:
        stale.append(label)

if stale:
    identity_problem("the parse-cost BASELINE IS STALE — it no longer describes this tree.\n"
         + "".join(f"        {lbl}: baseline `{ident[lbl][1][:16]}…` vs live `{live[lbl][:16]}…`\n"
                   for lbl in stale)
         + "      The binding metric is an exact function of these inputs, so a change here is a\n"
           "      change in what the parser costs. Re-measure AND re-key — do not edit the number:\n"
           "        make -C rust SHELL=/bin/bash sv_parse_cost_rebaseline\n"
           "      (a re-measure alone, `sv_parse_cost_ratchet`, cannot clear a moved identity: it compares\n"
           "      against this baseline and reports this same breach after its 2.5 min — measured\n"
           "      2026-10-20, CI-PARITY-GATE-ROT.121; the rebaseline re-measures, adopts the live identity\n"
           "      and records the fresh numbers, the deliberate act a moved input calls for)")

# ── TIER 1, arm 2: the LR-family CLASSIFIER, over every generated parser ────────────────────────
#
# ⛔ MOVED HERE FROM TIER 2 BY `.21` ACCEPTANCE (f). It reads `generated/`, which the baseline
# identity does not enumerate, so it was hung off the on-demand re-measure — and an arm that runs
# only when an operator chooses to re-measure runs approximately never. Measured cost of running
# it on every commit instead: 0.1 s. There was never a cost argument for deferring it, only an
# architectural one, and `GATE-REACHABILITY` is the record of what happens to checks nobody calls.
# ⛔ `generated/` is NOT tracked, so its absence is NOT EVALUATED — never a pass, never a failure
# (docs/decisions/feedback_a_check_that_cannot_run_must_say_so.md).
gen_present = (os.path.isdir(GENERATED_DIR)
               and any(n.endswith(".rs") for n in os.listdir(GENERATED_DIR)))
if gen_present:
    fam = subprocess.run([sys.executable, INSTRUMENT, "--verify-families"],
                         capture_output=True, text=True)
    if fam.returncode != 0:
        fail("the LR-family classifier does not classify every declared `_lr` rule name across "
             "the generated parsers:\n"
             + "".join(f"        {l}\n" for l in (fam.stderr or fam.stdout).strip().splitlines()[:6])
             + "      Re-derive it from the eliminators' emission sites — never from this list.")
else:
    unevaluated.append(f"{GENERATED_DIR}/ holds no generated parser, so the LR-family classifier "
                       f"could not be run over any declared rule names; regenerate with "
                       f"`make -C rust SHELL=/bin/bash regenerate_generated_parsers`")

# ── TIER 1, arm 3: the PUBLISHED FAMILY SHARE ───────────────────────────────────────────────────
#
# The corpus-wide share the blind-spot bound is computed from. Derived by a ~70 s full-corpus
# census into a canonical artifact; re-hashed here against its four recorded inputs in ~1 s.
# REPO-HYGIENE.3: family_share.json is what `--rederive-family-share` writes, a local output. Present, arms 3 and 4
# run as before (its value is held by the instrument's own constant, and the live surfaces are held to it). Absent
# and untracked, both arms are NOT EVALUATED, by name: the census that writes it is not a matter of seconds.
share_state = ("present" if os.path.isfile(FAMILY_SHARE)
               else ("broken-checkout" if is_tracked(ROOT, FAMILY_SHARE) else "absent"))
if share_state == "absent":
    unevaluated.append(f"the published family share and its co-publication (arms 3 and 4): {FAMILY_SHARE} is a local "
                       f"output this checkout does not have; `make -C rust SHELL=/bin/bash sv_parse_cost_family_share` "
                       f"writes it (a full-corpus census, about 70 s)")
share_proc = (subprocess.CompletedProcess([], 0, "", "") if share_state == "absent" else
              subprocess.run([sys.executable, INSTRUMENT, "--verify-family-share"],
                             capture_output=True, text=True))
# CI-PARITY-GATE-ROT.121 — the instrument's own NOT EVALUATED reasons (an absent manifest, an uninitialised corpus)
# are carried into this gate's scope block; before, a rc-0 run's stderr was dropped and a rc-2 cannot-run was a breach.
for _l in (share_proc.stderr or "").splitlines():
    if "NOT EVALUATED — " in _l:
        unevaluated.append("family share: " + _l.split("NOT EVALUATED — ", 1)[1])
if share_proc.returncode != 0:
    fail("the published LR-family share no longer describes this tree:\n"
         + "".join(f"        {l}\n"
                   for l in (share_proc.stderr or share_proc.stdout).strip().splitlines()[:8]))

# ── TIER 1, arm 4: CO-PUBLICATION of that share on every designated live surface ────────────────
derived_share = None
if os.path.isfile(FAMILY_SHARE):
    try:
        with open(FAMILY_SHARE, encoding="utf-8") as fh:
            fs = json.load(fh)
        derived_share = str(fs["corpus_family_share_pct"])
    except (OSError, KeyError, json.JSONDecodeError) as exc:
        fail(f"{FAMILY_SHARE} could not be read for the co-publication check: {exc}")
elif share_state == "broken-checkout":
    fail(f"{FAMILY_SHARE} is TRACKED and absent from the tree: a broken checkout, not a local output. "
         f"Re-derive it:\n"
         f"        make -C rust SHELL=/bin/bash sv_parse_cost_family_share")


# ⛔⛔ ONE OF THESE SURFACES IS WRITTEN BY THE REBASELINE ITSELF, AND THAT IS A DEADLOCK IF IT IS
# TREATED LIKE THE OTHERS. `cost.md` is REGENERATED by tier 2; its anchor therefore cannot be
# correct until a rebaseline copies the fresh report in, and `if REBASELINE and not failures`
# refuses to copy while any failure stands. That is precisely the bootstrap deadlock `.21` slice 1
# found and fixed for the `instrument` identity row — the same shape, one surface over. ⇒ under
# `PGEN_PARSE_COST_REBASELINE=1` a stale anchor in a REGENERATED artifact is a NOTE and the copy
# decides; the hand-written surfaces stay hard failures on every path, unchanged.
REGENERATED_SURFACES = {f"{ART}/cost.md"}


def copublication_problem(surface, msg):
    if REBASELINE and surface in REGENERATED_SURFACES:
        notes.append(msg + "  [note, not a failure: this surface is REGENERATED by the rebaseline "
                           "now running, and refusing here would block the act that fixes it]")
    else:
        fail(msg)


if derived_share:
    for surface in LIVE_SURFACES:
        if (not os.path.isfile(surface) and surface in REGENERATED_SURFACES
                and baseline_local.get(os.path.basename(surface)) == "absent"):
            continue  # the baseline's page is a local output this checkout does not have: said once, below
        if not os.path.isfile(surface):
            copublication_problem(surface, f"designated live surface missing: {surface}")
            continue
        with open(surface, encoding="utf-8") as fh:
            found = share_anchors(fh.read())
        if not found:
            copublication_problem(
                surface,
                f"{surface} carries NO live LR-family-share anchor. Add a paragraph containing "
                f"'{SHARE_ANCHOR_MARK}' and the value `{derived_share}` (corpus-entry share %), "
                f"so the share cannot be quoted here after it has gone stale. ⛔ If this surface "
                f"still carries the pre-`ENGINE-UNIVERSAL-SERVICES.26` pair form "
                f"`{derived_share}/<factor>`, that is what you are seeing: the blind-spot factor "
                f"is RETIRED — both of its terms were wrong — and the anchor is the share alone.")
            continue
        wrong = sorted(set(t for t in found if t != derived_share))
        if wrong:
            copublication_problem(
                surface,
                f"{surface} publishes LR-family share(s) {wrong} but the canonical derivation says "
                f"{derived_share}. Update the anchor, or re-derive if the tree moved.")

# ── TIER 1, arm 5: THE PROBE FINGERPRINT — which parser does the EXECUTABLE embed? ──────────────
#
# ⛔ THE ESCAPE HATCH MUST NOT REACH THE GATE. `PGEN_PARSE_COST_ALLOW_PROBE_MISMATCH=1` exists so
# an operator can deliberately measure an experimental arm; it is stripped from the environment
# here because this is the path whose output becomes the TRACKED reference, and an escape hatch
# that reaches the gate is not an escape hatch, it is a hole.
GATE_ENV = {k: v for k, v in os.environ.items()
            if k != "PGEN_PARSE_COST_ALLOW_PROBE_MISMATCH"}


def probe_fingerprint_check():
    """`(code, message)` — 0 matches / 1 differs / 3 NOT EVALUATED, with the instrument's own text."""
    proc = subprocess.run([sys.executable, INSTRUMENT, "--verify-probe-fingerprint"],
                          capture_output=True, text=True, env=GATE_ENV)
    return proc.returncode, (proc.stderr or proc.stdout).strip()


probe_fp_code, probe_fp_msg = probe_fingerprint_check()
if probe_fp_code == 1:
    # ⛔ A NOTE AND NOT A FAILURE, DELIBERATELY. Tier 1 computes no measurement, so a probe built
    # from another parser cannot mislead anything this tier reports — and failing every commit
    # for a stale untracked build artifact is how a gate teaches people to bypass it. It becomes
    # a hard refusal in tier 2, which is the tier that measures.
    # ⛔ The HEADLINE says "could not be confirmed", not "embeds a different parser". Arm 5 has two
    # distinct negative verdicts — the probe predates the flag, or it embeds another parser — and
    # they call for different acts. The instrument's own line, quoted below, says which.
    notes.append("the probe on disk could NOT be confirmed to embed the parser this baseline "
                 "pins. Tier 1 measures nothing, so nothing here is wrong because of it — but a "
                 "re-measure would be, and tier 2 will REFUSE until it is resolved "
                 "(ENGINE-UNIVERSAL-SERVICES.24):\n"
                 + "".join(f"        {l}\n" for l in probe_fp_msg.splitlines()[:8]))
elif probe_fp_code == 3:
    unevaluated.append("the probe fingerprint could not be checked: no parseability_probe is "
                       "built (it is an untracked build artifact)")
elif probe_fp_code != 0:
    fail(f"`{INSTRUMENT} --verify-probe-fingerprint` exited {probe_fp_code}, which is not one of "
         f"its declared codes (0 matches / 1 differs / 3 not evaluated):\n"
         + "".join(f"        {l}\n" for l in probe_fp_msg.splitlines()[:8]))

# ── TIER 2: the ratchet ─────────────────────────────────────────────────────────────────────────
BINDING = ("entries", "committed", "memo_hits")

# ── ENGINE-UNIVERSAL-SERVICES.36 — the TYPED ACCEPTANCE of an attributed rise ────────────────────
#
# ⛔ This gate's own breach message has always ended "… or record it as irreducible with the
# measurement that proves it (`.20` acceptance)", and there was nowhere to record it: every rise
# failed, and `PGEN_PARSE_COST_REBASELINE=1` refuses while a failure stands. So the only outcomes
# were "eliminate the cost" and "bypass the gate" — the same asymmetry `SV-CORPUS-GRAD.13c.2k`
# found in the repro manifest, where one direction of a claim was expressible and the other was not.
# An instrument that leaves a legitimate outcome unrepresentable teaches people to route around it.
#
# ⛔⛔ AN ACCEPTANCE IS NOT A WAIVER. `accepted_rises.tsv` names the EXACT from/to integers plus an
# INVARIANT that is CODE HERE, and the invariant is re-evaluated against this run's own numbers. A
# row therefore cannot cover a different rise, cannot cover a rise of a different SHAPE without a
# code change carrying its own leaf, and cannot outlive its own justification: if the invariant
# stops holding, the gate fails and says so.
ACCEPTED_RISES = f"{ART}/accepted_rises.tsv"


def _pure_memo_lookups(base_tot, new_tot, ctx):
    """The rise is entirely MEMO LOOKUPS: every added rule entry was served from the memo table
    and none of them committed.

    ⭐ Why this is a real invariant and not a comfortable reading: `entries` counts rule-method
    ENTRIES, and an entry answered by the memo table is counted identically to one that parses.
    So `delta_entries == delta_memo_hits` with `delta_committed == 0` says, exactly, that the
    change asked N more questions the parser had already answered and did no new work. That is
    the converse of this doctrine's founding lesson (a deterministic counter cannot see a
    per-ENTRY cost rise): it also cannot see that a rise is pure cache traffic.
    """
    d_entries = new_tot["entries"] - base_tot["entries"]
    d_memo = new_tot["memo_hits"] - base_tot["memo_hits"]
    d_committed = new_tot["committed"] - base_tot["committed"]
    if d_committed != 0:
        return False, f"committed moved by {d_committed:+,} — real work changed, not just lookups"
    if d_entries != d_memo:
        return False, (f"entries moved {d_entries:+,} but memo hits moved {d_memo:+,} — "
                       f"{d_entries - d_memo:+,} of the added entries were NOT memo hits")
    return True, (f"entries {d_entries:+,} == memo hits {d_memo:+,}, committed flat — "
                  f"{d_entries:,} more cached lookups, zero new parsing work")


def _unmatched_terminal_alternatives(base_tot, new_tot, ctx):
    """The rise is entirely NEW TERMINAL ALTERNATIVES that never matched: each costs its own rule
    body plus one MEMOIZED `trivia` lookup at the same position, and none of them committed.

    ⭐ Why the arithmetic is structural and not numerology. Every keyword terminal in this
    repository's grammars is spelled `kw_X := trivia /re/`, so ADMITTING one more alternative into
    an ordered choice costs, at each position the choice is attempted, exactly two entries: the
    terminal's own body (which always runs — a terminal is tried at most once per position, so it
    takes no memo hit) and one entry for the shared `trivia` prefix, which the FIRST alternative
    already resolved and which is therefore a memo HIT. N alternatives over P positions is
    `2*N*P` entries and `N*P` memo hits. Hence `delta_entries == 2 * delta_memo_hits`.

    ⛔ AND `committed` MUST NOT MOVE, which is what stops this being a licence for speculation:
    it says the added alternatives never actually matched anything in the sample. The day one of
    them does, `committed` moves, this invariant FAILS, and the acceptance correctly stops
    covering the rise — the row cannot outlive its own justification.

    ⚠️ HONEST BOUND: this explains the SHAPE of a rise, not that the rise was unavoidable. It is
    the right acceptance only when the alternatives are required for the grammar to derive its
    standard's language at all, and when eliminating them would change what the parser accepts.
    """
    d_entries = new_tot["entries"] - base_tot["entries"]
    d_memo = new_tot["memo_hits"] - base_tot["memo_hits"]
    d_committed = new_tot["committed"] - base_tot["committed"]
    if d_committed != 0:
        return False, (f"committed moved by {d_committed:+,} — one of the added alternatives now "
                       f"MATCHES, so this is no longer unmatched speculation")
    if d_memo <= 0:
        return False, f"memo hits moved {d_memo:+,} — a terminal alternative always adds a memoized `trivia` lookup"
    if d_entries != 2 * d_memo:
        return False, (f"entries moved {d_entries:+,} but 2 x memo hits is {2 * d_memo:+,} — the rise "
                       f"is not one body plus one memoized trivia lookup per added alternative")
    return True, (f"entries {d_entries:+,} == 2 x memo hits {d_memo:+,}, committed flat — "
                  f"{d_memo:,} added terminal-alternative attempts, none of which matched")


def _unmatched_lookahead_terminals(base_tot, new_tot, ctx):
    """The rise is entirely NEGATIVE-LOOKAHEAD TERMINALS: a `!kw` guard added to a sequence, which
    at each position it is reached costs the terminal's own body plus one MEMOIZED `trivia` lookup
    and commits nothing.

    ⭐ The arithmetic is the same as `_unmatched_terminal_alternatives` and for the same structural
    reason — every terminal here is `kw_X := trivia /re/`, so one attempt is two entries (the body,
    which always runs, and the shared `trivia` prefix an earlier element already resolved, hence a
    memo HIT). N guards over P reached positions is `2*N*P` entries and `N*P` memo hits.

    ⛔ IT IS A SEPARATE INVARIANT BECAUSE `committed == 0` MEANS SOMETHING WEAKER HERE, and importing
    the other one's name would have imported a guarantee that does not hold. For an added ALTERNATIVE,
    `Δcommitted == 0` says the alternative never matched — the day it does, the acceptance correctly
    expires. A negative lookahead NEVER commits its subject, matched or not: the subject is parsed
    speculatively and rolled back either way. So here `Δcommitted == 0` says something different and
    still worth having: **no rule anywhere committed more or fewer frames**, i.e. the guard changed
    what the parser REFUSES without redirecting the search — which is the failure mode
    [[a-strictness-fix-redirects-the-search-not-just-the-predicate]] names, where a rejection buys
    more speculation elsewhere. That is the property being asserted, and it is asserted about the
    whole run rather than about the guard.

    ⚠️ HONEST BOUND, stated rather than implied: like its sibling this explains the SHAPE of a rise,
    not that the rise was unavoidable. It is the right acceptance only when the guard is what makes
    the grammar derive its standard's language — removing it must be shown to reintroduce a measured
    defect — and when no cheaper spelling exists. ⛔ It cannot see a rise CONFINED to the guard's own
    sub-graph versus one spread across the grammar; three totals cannot express that distinction.
    The per-rule predicate that CAN is `contained_in_introduced_subgraph` below
    (`SV-CORPUS-GRAD.13c.2w`), which reads `rule_costs.tsv` and the measured grammar's own
    reference graph rather than three sums.
    """
    d_entries = new_tot["entries"] - base_tot["entries"]
    d_memo = new_tot["memo_hits"] - base_tot["memo_hits"]
    d_committed = new_tot["committed"] - base_tot["committed"]
    if d_committed != 0:
        return False, (f"committed moved by {d_committed:+,} — the guard REDIRECTED THE SEARCH, "
                       f"which is the one thing this acceptance asserts it did not")
    if d_memo <= 0:
        return False, f"memo hits moved {d_memo:+,} — a lookahead terminal always adds a memoized `trivia` lookup"
    if d_entries != 2 * d_memo:
        return False, (f"entries moved {d_entries:+,} but 2 x memo hits is {2 * d_memo:+,} — the rise "
                       f"is not one body plus one memoized trivia lookup per guard attempt")
    return True, (f"entries {d_entries:+,} == 2 x memo hits {d_memo:+,}, committed flat — "
                  f"{d_memo:,} guard attempts, and no rule committed a different number of frames")


def _baseline_edges(ctx):
    """The BASELINE grammar's reference graph, DERIVED at evaluation time — never read from a stored copy.

    ⛔ THE STORED COPY DRIFTED, AND NOTHING NOTICED (`SV-CORPUS-GRAD.3.38`, 2026-09-06). A tracked
    `rule_graph.json` had been committed once (`PGEN-SV-CORPUS-GRAD-0261`) and, by the ratchet's own
    R1/R3 rule, never promoted again — so the three predicates that read it as `base_edges` were
    reading a graph from grammar `4ebcc61b…` (1 485 rules) against a baseline of `1e2ad24a…` (1 545
    rules): twenty releases and sixty rules stale. Nothing refused because every reader used it only
    as a SUPERSET of known names; the first predicate to need the baseline's TRUE edges — which
    pre-existing rules were re-spelled — reported 117 hosts on a change that re-spelled two. The
    stored file is deleted; this derives the graph from the committed grammar revision whose raw_ast
    digest equals the baseline's recorded digest (`docs/DERIVED_STATE_CONTAINMENT.md` R1/R3: a field
    a command answers exactly is looked up), and REFUSES when no committed revision reproduces it —
    an acceptance evaluated against a guessed baseline graph is worse than none.
    """
    base_digest = ctx.get("base_grammar_digest")
    if not base_digest:
        raise RuntimeError("the baseline records no grammar raw_ast digest, so its reference graph "
                           "cannot be derived")
    scratch = os.path.dirname(ctx["graph"])
    cache = os.path.join(scratch, "baseline_rule_graph.json")
    if os.path.isfile(cache):
        with open(cache, encoding="utf-8") as fh:
            g = json.load(fh)
        if g.get("grammar_raw_ast_sha256") == base_digest:
            return g["edges"]
    revs = subprocess.run(["git", "-C", ROOT, "log", "--format=%H", "-n", "80", "HEAD", "--",
                           GRAMMAR_FILE], capture_output=True, text=True).stdout.split()
    tried = []
    tmp_rel = os.path.relpath(os.path.join(scratch, "baseline_grammar.ebnf"), ROOT)
    for rev in ["HEAD"] + revs:
        shown = subprocess.run(["git", "-C", ROOT, "show", f"{rev}:{GRAMMAR_FILE}"],
                               capture_output=True, text=True)
        if shown.returncode != 0:
            continue
        with open(os.path.join(ROOT, tmp_rel), "w", encoding="utf-8") as fh:
            fh.write(shown.stdout)
        g = CONTAINMENT.derive_graph(tmp_rel)
        tried.append((rev[:12], g["grammar_raw_ast_sha256"][:16]))
        if g["grammar_raw_ast_sha256"] == base_digest:
            g["_derivation"] = (f"the BASELINE grammar's raw_ast rule-reference graph, derived at evaluation "
                                f"time from `git show {rev}:{GRAMMAR_FILE}` (raw_ast {base_digest[:16]}…)")
            g["grammar"] = f"{rev}:{GRAMMAR_FILE}"
            with open(cache, "w", encoding="utf-8") as fh:
                json.dump(g, fh, indent=1, sort_keys=True)
            return g["edges"]
        if len({d for _, d in tried}) >= 12:
            break
    raise RuntimeError(f"no committed revision of {GRAMMAR_FILE} reproduces the baseline's raw_ast digest "
                       f"`{base_digest[:16]}…` (tried {len(tried)}: "
                       + ", ".join(f"{r}={d}…" for r, d in tried[:6]) + ")")


def _contained_in_introduced_subgraph(base_tot, new_tot, ctx):
    """The rise is CONFINED to the sub-graph the change introduced: no accepted derivation got
    dearer, no rule lost entries, and every rule whose entries rose is reachable — in the measured
    GRAMMAR's own reference graph — from one of the rules the acceptance row declares.

    ⛔⛔ WHY IT IS NOT A FOURTH ARITHMETIC IDENTITY. The three invariants above are exact identities
    over `entries`/`memo_hits`/`committed`. The rise this one exists for — `SV-0065`, restoring the
    `randomize_call` alternative IEEE 1800 A.8.2 gives `primary`, without which
    `std::randomize(a,b) with { … }` is unreachable from every expression — measures
    `Δentries +1,917,021`, `Δmemo +1,012,779`, `Δcommitted 0`, i.e. `Δentries/Δmemo = 1.893`. No
    coded identity holds and a fourth identity over the same three numbers would be numerology:
    **three totals cannot distinguish "the added alternative speculates inside its own sub-graph"
    from "the parser now speculates everywhere", and that distinction is the whole question.**

    ⭐ THE EVIDENCE IS PER-RULE AND WAS ALREADY BEING THROWN AWAY. `.13c.2w` (a) made the
    instrument keep it (`rule_costs.tsv`); (b) freezes the reference graph beside the numbers, from
    the grammar the run measured — never from `generated/systemverilog.json`, a floating build
    artifact whose staleness produced a containment verdict computed against the WRONG arm in
    `.13c.2k`.

    ⭐ THE SCOPE LIVES IN THE ROW, so a row cannot silently widen it: `introduced` is a 7th column
    of `accepted_rises.tsv`, the acceptance covers one exact from/to, and this predicate is
    re-derived on every re-measure. Perturbing the declared set changes the verdict, which is what
    the probe's arms fire.

    ⚠️⚠️ HONEST BOUND, IN THE INVARIANT'S OWN DOCSTRING BECAUSE THAT IS WHERE IT WILL BE READ:
    containment says the rise is CONFINED to the construct that caused it. It does NOT say the rise
    was UNAVOIDABLE. `SV-CORPUS-GRAD.13c.2k` is the standing proof that a contained-looking cost can
    still have a strictly cheaper spelling, and no predicate over totals or per-rule counts can see
    that — only another ARM can. So this is the right acceptance exactly when the added construct is
    required for the grammar to derive its standard's language AND the cheaper spellings have been
    built and measured.
    """
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing "
                           f"({os.path.relpath(graph_path, ROOT)}) — re-measure with an instrument "
                           f"that emits it")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    # ⛔ THE GRAPH MUST DESCRIBE THE GRAMMAR THAT WAS MEASURED. It carries the `ebnf_raw_ast`
    # digest tier 1 re-hashes, so this is a re-derivation and not a trusted label.
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(
            f"the reference graph was derived from grammar raw_ast "
            f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
            f"`{ctx['grammar_digest'][:16]}…` — a containment verdict computed against the wrong "
            f"grammar is the `.13c.2k` defect this leaf exists to close")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    d_committed = new_tot["committed"] - base_tot["committed"]
    holds, detail, _facts = CONTAINMENT.containment(
        base_rules, new_rules, graph["edges"], ctx["introduced"], d_committed)
    return holds, detail


def _caller_split_containment(base_tot, new_tot, ctx):
    """A rule shared by several callers is SPLIT BY CALLER (`SV-CORPUS-GRAD.3.31`): the introduced
    rules take over one family of call sites and widen what those sites admit. Work MOVES (the old
    rule's entries and committed fall by exactly what the new rules gain in committed) and the rules
    the new alternatives consult rise. Holds when `committed` is conserved in total, no pre-existing
    rule is accepted more often, the committed the pre-existing rules lost equals what the introduced
    ones gained, and every rule whose ENTRIES rose is reachable from an introduced rule in the
    measured grammar's own reference graph. Fallers are reported, never refused. The predicate and
    its refusal arms live in `scripts/parse_cost_containment.py` (`caller_split_containment`,
    `--self-test`); see its docstring for why the other six invariants cannot cover this shape and
    for the honest bound (confined and moved, not unavoidable)."""
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing "
                           f"({os.path.relpath(graph_path, ROOT)}) — re-measure with an instrument "
                           f"that emits it")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(
            f"the reference graph was derived from grammar raw_ast "
            f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
            f"`{ctx['grammar_digest'][:16]}…` — a caller-split verdict computed against the wrong "
            f"grammar is the `.13c.2k` defect containment exists to close")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    d_committed = new_tot["committed"] - base_tot["committed"]
    holds, detail, _facts = CONTAINMENT.caller_split_containment(
        base_rules, new_rules, graph["edges"], ctx["introduced"], d_committed)
    return holds, detail


def _profile_split_respelling(base_tot, new_tot, ctx):
    """The rise is a RE-SPELLING, not new work: **no rule that already existed got dearer**, and
    the whole delta is the arrival of the rule names the row declares as `introduced` net of the
    retirement of the ones they replace.

    ⛔ WHY THE OTHER FOUR CANNOT COVER IT. `pure_memo_lookups` needs `Δcommitted == 0`; the two
    terminal-shaped identities need the rise to be unmatched alternatives; and
    `contained_in_introduced_subgraph` REFUSES on both of this shape's defining features — it
    rejects `Δcommitted > 0` (*"an accepted derivation got dearer"*) and it rejects ANY rule losing
    entries (*"the change is not purely additive"*). A profile split is precisely a change where
    work MOVES: the old rule's entries fall to zero and a new gated rule picks them up. Both
    predicates are right to refuse it, and neither is describing this.

    ⭐ WHAT THIS ONE ASSERTS INSTEAD, and it is stronger than a total-based identity: **for every
    rule present in BOTH measurements, entries did not rise and committed did not rise.** The
    parser does no more work anywhere it already worked; the only new counts sit on rule names that
    did not exist before, and every one of those must be declared in `introduced`. A rise that
    escapes onto a pre-existing rule fails, which is exactly the "the parser now speculates
    everywhere" outcome the scoped predicate was built to exclude — reached here without needing
    the reference graph, because a rule name that did not exist cannot have been entered before.

    ⚠️⚠️ HONEST BOUND, stated where it will be read: this says the delta is bookkeeping, NOT that
    the split was free of a cheaper spelling. In `SV-CORPUS-GRAD.13e.5` the residue is one extra
    dispatcher entry per occurrence of the split rule — the standing structural cost of this
    repository's `@profiles` idiom, already paid by `data_declaration`, `task_declaration`,
    `tf_port_direction` and every other profile-split pair in the SV grammar. Eliminating it would
    mean abandoning the idiom, not tuning this change. Say so in the row's `why`.
    """
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    introduced = ctx["introduced"]
    if not introduced:
        raise RuntimeError("the profile-split predicate needs the rule names the change "
                           "INTRODUCED; the acceptance row declares none, so the delta is "
                           "unattributed")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    declared = set(introduced)

    # (1) An introduced name must be NEW. A row that lists a pre-existing rule would let this
    #     predicate excuse a genuine rise on it, which is the one thing it must never do.
    not_new = sorted(r for r in declared if r in base_rules)
    if not_new:
        raise RuntimeError(f"{not_new} already existed in the baseline measurement — `introduced` "
                           f"names the rules the split CREATES, and listing an existing rule would "
                           f"turn this acceptance into a waiver for real work on it")

    # (2) No rule present in BOTH may get dearer, on either binding per-rule counter.
    dearer = []
    for r in sorted(set(base_rules) & set(new_rules)):
        for metric in ("entries", "committed"):
            d = new_rules[r].get(metric, 0) - base_rules[r].get(metric, 0)
            if d > 0:
                dearer.append(f"{r} {metric} {d:+,}")
    if dearer:
        return False, (f"{len(dearer)} pre-existing rule counter(s) ROSE — the change is not a "
                       f"re-spelling, the parser does more work where it already worked: "
                       + ", ".join(dearer[:3]))

    # (3) Every rule that is new to the measurement must be declared.
    undeclared = sorted(r for r in new_rules if r not in base_rules and r not in declared)
    if undeclared:
        return False, (f"{len(undeclared)} rule name(s) appear in the measurement and are not "
                       f"declared as introduced, so their entries are unattributed: "
                       + " ".join(undeclared[:5]))

    gained = sum(new_rules[r].get("entries", 0) for r in new_rules if r not in base_rules)
    retired = sorted(r for r in base_rules if r not in new_rules)
    lost = sum(base_rules[r].get("entries", 0) for r in retired)
    return True, (f"re-spelling: 0 pre-existing rule counters rose; {len(declared)} introduced "
                  f"rule(s) gained {gained:+,} entries, {len(retired)} retired rule(s) released "
                  f"{-lost:+,}, net {new_tot['entries'] - base_tot['entries']:+,} on a "
                  f"{base_tot['entries']:,}-entry corpus")


def _host_memo_eviction(base_tot, new_tot, ctx):
    """The rise is the MEMO EVICTION of one host rule (`ENGINE-UNIVERSAL-SERVICES.88`): a change
    re-spelled ONE alternative of a memoized rule, the generator stopped memoizing it (memo hits →
    0, entries and commits unchanged), and the re-entries the memo used to answer now RE-RUN its
    other alternatives — each direct alternative rises by exactly the lost hits, each rule those
    alternatives consult by the lost hits times the re-run count, committed does not move, and
    nothing else that already existed gets dearer. Per-rule and graph-scoped, evaluated in
    `scripts/parse_cost_containment.py` (`host_memo_eviction`, `--self-test` fires its arms).

    ⛔ Measured founding case (`SV-CORPUS-GRAD.13o`): gating `edge_identifier`'s `edge` alternative
    to the SystemVerilog profiles cost `kw_posedge` +52, `kw_negedge` +52, `trivia` +104 entries
    while `edge_identifier` fell from 52 memo hits to 0 — under BOTH spellings that were built.
    `profile_split_respelling` and `contained_in_introduced_subgraph` are right to refuse that
    (pre-existing siblings rose; the replaced terminal lost entries), and neither describes it.
    ⚠️ Attributed, not proven unavoidable: whether the generator's memo policy should survive a
    profile-conditional alternative is the engine leaf's question, and the row's `why` says so.
    """
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing "
                           f"({os.path.relpath(graph_path, ROOT)}) — re-measure with an instrument "
                           f"that emits it")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(
            f"the reference graph was derived from grammar raw_ast "
            f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
            f"`{ctx['grammar_digest'][:16]}…` — an eviction verdict computed against the wrong "
            f"grammar is the `.13c.2k` defect the containment leaf exists to close")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    d_committed = new_tot["committed"] - base_tot["committed"]
    holds, detail, _facts = CONTAINMENT.host_memo_eviction(
        base_rules, new_rules, graph["edges"], ctx["introduced"], d_committed)
    return holds, detail




def _advanced_files_only(base_tot, new_tot, ctx):
    """The rise is the cost of text the parser now REACHES in the sampled file(s) the row names — each
    of them flipped to accepted or, still rejected, stopped strictly further than in the baseline — and
    EVERY other sampled file is byte-identical in every cost column (`SV-CORPUS-GRAD.3.34`: a widening
    by one alternative that parses further into a still-rejected fixture). `introduced` carries the
    sample PATHS, not rule names. Honest bound in the predicate's docstring."""
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    base_files = CONTAINMENT.read_entries(ctx["base_entries"])
    new_files = CONTAINMENT.read_entries(ctx["new_entries"])
    holds, detail, _facts = CONTAINMENT.advanced_files_only(base_files, new_files, ctx["introduced"])
    return holds, detail

def _declared_alternatives_net_of_retired_work(base_tot, new_tot, ctx):
    """See `_net_of_retired_work_verdict` — this loads the per-rule measurements and the measured
    grammar's reference graph (re-derived: the graph carries the raw_ast digest tier 1 re-hashes)
    and hands them to the pure verdict."""
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing ({os.path.relpath(graph_path, ROOT)})")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(f"the reference graph was derived from grammar raw_ast "
                           f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
                           f"`{ctx['grammar_digest'][:16]}…`")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    base_edges = _baseline_edges(ctx)
    return _net_of_retired_work_verdict(base_rules, new_rules, graph["edges"], ctx["introduced"],
                                        new_tot["committed"] - base_tot["committed"], base_edges)


def _introduced_wrapper_frames(base_tot, new_tot, ctx):
    """The rise in `committed` sits PURELY on the frames of rules the change INTRODUCED — a lifted
    wrapper (`SV-CORPUS-GRAD.3.41`: `expression_chain_step`, the operand chain's step, lifted out of
    an inline group because the engine types nested alternations with the enclosing rule's
    templates, `ENGINE-UNIVERSAL-SERVICES.96`) commits one frame per commit of the body it wraps,
    while `entries` and `memo_hits` FELL (the grouped rule it retired re-parsed its left operand).
    Holds when every rule new to the measurement is declared, NO pre-existing rule commits more,
    each introduced nonterminal commits at most as often as the rules it wraps, the run's
    `Δcommitted` is exactly the introduced frames net of the commits retired elsewhere, and every
    pre-existing entry rise is covered by the entries the change retired. The predicate and its
    refusal arms live in `scripts/parse_cost_containment.py` (`introduced_wrapper_frames`,
    `--self-test`); its docstring says why the other eight cannot cover this shape and carries the
    honest bound (the wrapper is the `.96` workaround's cost, not proven unavoidable)."""
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing ({os.path.relpath(graph_path, ROOT)})")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(f"the reference graph was derived from grammar raw_ast "
                           f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
                           f"`{ctx['grammar_digest'][:16]}…`")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    base_edges = _baseline_edges(ctx)
    holds, detail, _facts = CONTAINMENT.introduced_wrapper_frames(
        base_rules, new_rules, graph["edges"], ctx["introduced"],
        new_tot["committed"] - base_tot["committed"], base_edges)
    return holds, detail


def _scope_gated_arm(base_tot, new_tot, ctx):
    """ONE arm of a pre-existing rule goes behind a SCOPE (`SV-CORPUS-GRAD.3.38`: IEEE 1800-2017 Annex A
    footnote 20 — the unsized packed dimension `[]` only inside a DPI import declaration). The change
    introduces marker wrappers that open/close the scope around pre-existing terminals, a gated wrapper
    on the arm, and a guard lookahead on the sibling arm that consults a pre-existing memoized rule;
    the HOSTS whose bodies were re-spelled are asked, answered and committed exactly as before. Holds
    when every new rule is declared, the hosts (DERIVED from the two reference graphs) are unchanged
    in all three counters, NO pre-existing rule commits differently in either direction, the run's
    `Δcommitted` is exactly the markers' own frames (each bounded by what it wraps), every pre-existing
    entry rise sits inside the sub-graph reachable from the introduced rules and their hosts and is
    memo-dominated (the work re-done net of memo hits is at most the introduced rules' own entries),
    and every pre-existing entry FALL sits inside the introduced sub-graph and is at most the memo hits
    the introduced rules gained (a memoized wrapper answering in the wrapped rule's place). The
    predicate and its refusal arms live in `scripts/parse_cost_containment.py` (`scope_gated_arm`,
    `--self-test`); its docstring says why the other ten cannot cover this shape and carries the
    honest bound (the wrapper frame is the cost of the rule-level `@predicate` placement, not proven
    unavoidable; the guard has real misses at single-optional packed sites)."""
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing ({os.path.relpath(graph_path, ROOT)})")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(f"the reference graph was derived from grammar raw_ast "
                           f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
                           f"`{ctx['grammar_digest'][:16]}…`")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    base_edges = _baseline_edges(ctx)
    holds, detail, _facts = CONTAINMENT.scope_gated_arm(
        base_rules, new_rules, graph["edges"], ctx["introduced"],
        new_tot["committed"] - base_tot["committed"], base_edges)
    return holds, detail


def _typed_replacement_of_opaque_terminal(base_tot, new_tot, ctx):
    """A construct the baseline consumed with ONE opaque terminal is now DERIVED by typed productions
    (`SV-CORPUS-GRAD.3.39`: the compiler directive, `` /`[^\r\n]*/ `` swallowing the line, becomes the
    thirteen syntax boxes of IEEE 1800-2017 clause 22 / 1364-2005 clause 19), and every position where
    the opaque terminal was tried and failed is guarded by one positive lookahead on the same line
    shape. Holds when every new rule is declared, every pre-existing rule that commits or is entered
    more sits INSIDE the typed sub-graph (reachable from an introduced rule in the measured grammar's
    own reference graph — the tokens the typed derivation now consumes one by one), those consumed
    commits are at most the introduced frames, the run's `Δcommitted` is exactly the introduced frames
    plus the consumed commits net of what was lost elsewhere, the pre-existing entry rises are covered
    by the entries the guard retired, and the pre-existing memo rise is at most the typed attempts. The
    predicate and its refusal arms live in `scripts/parse_cost_containment.py`
    (`typed_replacement_of_opaque_terminal`, `--self-test`); its docstring says why the other eleven
    cannot cover this shape and carries the honest bound (the typed frames are a typed AST's own cost,
    not proven minimal — a one-token name dispatch would retire the remaining attempts)."""
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing ({os.path.relpath(graph_path, ROOT)})")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(f"the reference graph was derived from grammar raw_ast "
                           f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
                           f"`{ctx['grammar_digest'][:16]}…`")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    base_edges = _baseline_edges(ctx)
    holds, detail, _facts = CONTAINMENT.typed_replacement_of_opaque_terminal(
        base_rules, new_rules, graph["edges"], ctx["introduced"],
        new_tot["committed"] - base_tot["committed"], base_edges)
    return holds, detail

def _lookahead_replay_occurrences(base_tot, new_tot, ctx):
    """The rise is an OCCURRENCE-COUNT artefact of a memo replay (`ENGINE-UNIVERSAL-SERVICES.100`,
    `SV-CORPUS-GRAD.3.49`): a change un-gates an alternative and fronts its twin with a lookahead on a
    sibling the engine already memoizes at that position (`!interface_instantiation`), so the guard is a
    pure lookup (entries == memo hits, committed flat on the sibling) and no sampled file changes its
    verdict or furthest — but `committed` counts a replayed subtree and a successful-but-losing branch
    with multiplicity (C3-B), so it rises although no derivation moved. Holds when the row declares the
    introduced rules, the guarded sibling(s) as `!name` and the un-gated alternative(s) as `~name`, the
    sibling is a pure lookup, no file advanced or regressed, every `committed` riser is reachable from a
    guard / un-gated / introduced rule (or is an ancestor of the un-gated rule rising by at most its own
    rise — a losing success is counted on its callers) and every `entries` riser from an introduced /
    un-gated rule (or a loop-continuation try — the continued body loop trying the parent's siblings once
    more — bounded the same way). The
    predicate and its refusal arms live in `scripts/parse_cost_containment.py`
    (`lookahead_replay_occurrences`, `--self-test`); its docstring says why the other twelve cannot cover
    this shape and carries the honest bound (the metric inflates a replay; a work-only counter is owed)."""
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing ({os.path.relpath(graph_path, ROOT)})")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(f"the reference graph was derived from grammar raw_ast "
                           f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
                           f"`{ctx['grammar_digest'][:16]}…`")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    base_files = CONTAINMENT.read_entries(ctx["base_entries"])
    new_files = CONTAINMENT.read_entries(ctx["new_entries"])
    holds, detail, _facts = CONTAINMENT.lookahead_replay_occurrences(
        base_rules, new_rules, graph["edges"], ctx["introduced"], base_files, new_files)
    return holds, detail


def _guarded_typed_reading(base_tot, new_tot, ctx):
    """The rise is a RENAME plus a GUARD'S LOOKUPS (`SV-CORPUS-GRAD.3.60`, `ENGINE-UNIVERSAL-SERVICES.105`): a
    typed reading that used to consume a token it must not (a visible typedef name that is the declarator)
    is copied into a rule its declaration sites now read, with a POSITIVE lookahead admitting the typed arm
    only where a declarator follows — so the introduced reading rises by exactly what the replaced reading
    falls, the guard's subjects (`!name`) and their sub-graph rise in entries / memo hits (one lookup, one
    replay) and in committed (the engine keeps a successful positive lookahead's pushes), no sampled file
    regresses, and the committed rise outside the introduced reading stays within the guards' own entries —
    the clause that refuses the twin-ALTERNATIVE spelling of the same widening (`committed +3.41 %`: the
    tournament derives every alternative, so a twin re-derived each typed declaration it also matched). The
    predicate and its refusal arms live in `scripts/parse_cost_containment.py` (`guarded_typed_reading`,
    `--self-test`); its docstring says why the other thirteen cannot cover this shape and carries the honest
    bound (a cheaper guard is an arm's question; the metric inflates a replay)."""
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing ({os.path.relpath(graph_path, ROOT)})")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(f"the reference graph was derived from grammar raw_ast "
                           f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
                           f"`{ctx['grammar_digest'][:16]}…`")
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    base_files = CONTAINMENT.read_entries(ctx["base_entries"])
    new_files = CONTAINMENT.read_entries(ctx["new_entries"])
    holds, detail, _facts = CONTAINMENT.guarded_typed_reading(
        base_rules, new_rules, graph["edges"], ctx["introduced"], base_files, new_files)
    return holds, detail


def _reached_files_and_contained_guards(base_tot, new_tot, ctx):
    """A widening that ALSO guards a pre-existing site everywhere (`SV-CORPUS-GRAD.27`,
    `ENGINE-UNIVERSAL-SERVICES.110`): sampled files ADVANCE (accepted no → yes, or furthest strictly
    forward), the change's new readings FIRE in others (a rule new to the measurement committed —
    the instrument's per-file `new_rule_commits`), and every file pays the guard's lookups. The
    REACHED set (advanced ∪ fired ∪ marked — `reach_markers.tsv` names the pre-existing rules whose
    ENTRY marks a file the change can reach when its guards fire by refusing or its parse rolls back) is DERIVED from this
    run's per-file numbers; a per-leaf subset
    artifact (`reached_subsets/<leaf>/{manifest.tsv,base_rule_costs.tsv,new_rule_costs.tsv}`)
    carries the per-rule costs of exactly those files under both parsers and is bound to the run
    twice (file list = derived set; per-rule sums = per-file sums on every metric, both parsers) —
    REFUSED otherwise; subtracting it from the whole sample leaves the files the change did not
    reach, on which every rule NOT reachable from `introduced` must do no more work (entries and
    committed byte-identical, memo hits not fallen). The predicate and its refusal arms live in `scripts/parse_cost_containment.py`
    (`reached_files_and_contained_guards`, `--self-test`); its docstring says why the other
    fourteen cannot cover this shape, what its first evaluation caught, and its honest bound."""
    if CONTAINMENT is None:
        raise RuntimeError(f"scripts/parse_cost_containment.py could not be imported "
                           f"({CONTAINMENT_IMPORT_ERROR}), so this acceptance cannot be evaluated")
    graph_path = ctx["graph"]
    if not os.path.isfile(graph_path):
        raise RuntimeError(f"the measured grammar's reference graph is missing "
                           f"({os.path.relpath(graph_path, ROOT)}) — re-measure with an instrument "
                           f"that emits it")
    with open(graph_path, encoding="utf-8") as fh:
        graph = json.load(fh)
    if ctx["grammar_digest"] and graph.get("grammar_raw_ast_sha256") != ctx["grammar_digest"]:
        raise RuntimeError(
            f"the reference graph was derived from grammar raw_ast "
            f"`{str(graph.get('grammar_raw_ast_sha256'))[:16]}…` but this tree's is "
            f"`{ctx['grammar_digest'][:16]}…` — a containment verdict computed against the wrong "
            f"grammar is the `.13c.2k` defect this leaf exists to close")
    leaf = ctx.get("leaf")
    if not leaf:
        raise RuntimeError("the acceptance row carries no leaf id, so the reached-subset artifact "
                           "cannot be located")
    sub = os.path.join(ROOT, ART, CONTAINMENT.REACHED_SUBSETS_DIR, leaf)
    manifest = os.path.join(sub, "manifest.tsv")
    if not os.path.isfile(manifest):
        raise RuntimeError(f"no reached-subset artifact for `{leaf}` at "
                           f"{os.path.relpath(sub, ROOT)}/manifest.tsv — the predicate is per-file AND "
                           f"per-rule and the whole-sample tables cannot stand in for it")
    paths = []
    with open(manifest, encoding="utf-8") as fh:
        for n, line in enumerate(fh, 1):
            line = line.rstrip("\n")
            if not line.strip() or line.startswith("#"):
                continue
            c = line.split("\t")
            if len(c) != 2:
                raise RuntimeError(f"{os.path.relpath(manifest, ROOT)}:{n}: expected `tier\\tpath`, got "
                                   f"{len(c)} field(s)")
            paths.append(c[1])
    base_files = CONTAINMENT.read_entries(ctx["base_entries"])
    new_files = CONTAINMENT.read_entries(ctx["new_entries"])
    base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
    new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
    # ⛔ A REACH MARKER MUST PRE-EXIST AND EXIST: a new rule is already `new_rule_commits`, and a name the
    # measured grammar lacks would mark nothing while reading as a declared reach.
    markers_path = os.path.join(ROOT, ART, CONTAINMENT.REACH_MARKERS_FILE)
    if os.path.isfile(markers_path):
        known = set(graph["edges"]) | {r for refs in graph["edges"].values() for r in refs}
        with open(markers_path, encoding="utf-8") as fh:
            for n, line in enumerate(fh, 1):
                line = line.rstrip("\n")
                if not line.strip() or line.startswith("#"):
                    continue
                c = line.split("\t")
                if len(c) != 3:
                    raise RuntimeError(f"{os.path.relpath(markers_path, ROOT)}:{n}: expected rule<TAB>leaf<TAB>why, got {len(c)} field(s)")
                if c[0] not in known:
                    raise RuntimeError(f"reach marker `{c[0]}` ({c[1]}) names no rule in the measured grammar's reference graph")
                if c[0] not in base_rules:
                    raise RuntimeError(f"reach marker `{c[0]}` ({c[1]}) is not in the BASELINE per-rule table — a marker must be a pre-existing rule; a new rule is already counted by `new_rule_commits`")
    base_sub = CONTAINMENT.read_rule_costs(os.path.join(sub, "base_rule_costs.tsv"))
    new_sub = CONTAINMENT.read_rule_costs(os.path.join(sub, "new_rule_costs.tsv"))
    holds, detail, _facts = CONTAINMENT.reached_files_and_contained_guards(
        base_files, new_files, base_rules, new_rules, paths, base_sub, new_sub,
        graph["edges"], ctx["introduced"])
    return holds, detail


def _deferred_by_functionality_first(base_tot, new_tot, ctx):
    """A rise the director's functionality-first ruling defers to an OPEN leaf that records it
    (`ENGINE-UNIVERSAL-SERVICES.182`; the ruling and why this is not a waiver: above `_leaf_block`). Holds when the
    row's leaf is open in its tree and its text names the metric and both integers. The per-rule attribution is
    printed as a reading for that leaf and decides nothing."""
    leaf, metric = ctx.get("leaf"), ctx.get("metric")
    if not leaf or metric not in BINDING:
        raise RuntimeError("the row names no leaf, or the gate passed no metric, so the owner cannot be read")
    tree_path = os.path.join(ROOT, "docs", "tasks", leaf.split(".", 1)[0] + ".md")
    if not os.path.isfile(tree_path):
        raise RuntimeError(f"the owning leaf's tree {os.path.relpath(tree_path, ROOT)} does not exist")
    with open(tree_path, encoding="utf-8") as fh:
        block = _leaf_block(fh.read(), leaf)
    holds, detail = _deferral_verdict(block, metric, base_tot[metric], new_tot[metric])
    if not holds or CONTAINMENT is None:
        return holds, detail
    try:
        base_rules = CONTAINMENT.read_rule_costs(ctx["base_rule_costs"])
        new_rules = CONTAINMENT.read_rule_costs(ctx["new_rule_costs"])
        introduced = sorted(r for r in new_rules if r not in base_rules)
        retired = sorted(r for r in base_rules if r not in new_rules)
        delta = {r: new_rules[r][metric] - base_rules[r][metric] for r in base_rules if r in new_rules}
        rises = {r: v for r, v in delta.items() if v > 0}
        reading = (f"; the reading for the leaf: {len(introduced)} rule(s) new to the measurement "
                   f"({sum(new_rules[r][metric] for r in introduced):+,}), {len(retired)} retired "
                   f"({-sum(base_rules[r][metric] for r in retired):+,}), pre-existing rules "
                   f"{sum(rises.values()):+,} up and {sum(v for v in delta.values() if v < 0):+,} down")
        if os.path.isfile(ctx["graph"]):
            with open(ctx["graph"], encoding="utf-8") as fh:
                reach = CONTAINMENT.reachable(json.load(fh)["edges"], introduced)
            outside = {r: v for r, v in rises.items() if r not in reach}
            reading += (f", of the rise {sum(outside.values()):+,} on {len(outside)} rule(s) outside the sub-graph "
                        f"the new rules reach")
        return holds, detail + reading
    # The verdict above is already decided on the leaf alone; a table this reading cannot read changes nothing it
    # decided, so it is said in the detail rather than turned into a pass or a refusal.
    except (CONTAINMENT.Refused, OSError, KeyError, ValueError) as exc:
        return holds, detail + f"; no per-rule reading ({exc!r})"

INVARIANTS = {
    "declared_alternatives_net_of_retired_work": _declared_alternatives_net_of_retired_work,
    "pure_memo_lookups": _pure_memo_lookups,
    "unmatched_terminal_alternatives": _unmatched_terminal_alternatives,
    "unmatched_lookahead_terminals": _unmatched_lookahead_terminals,
    "contained_in_introduced_subgraph": _contained_in_introduced_subgraph,
    "profile_split_respelling": _profile_split_respelling,
    "host_memo_eviction": _host_memo_eviction,
    "caller_split_containment": _caller_split_containment,
    "advanced_files_only": _advanced_files_only,
    "introduced_wrapper_frames": _introduced_wrapper_frames,
    "scope_gated_arm": _scope_gated_arm,
    "typed_replacement_of_opaque_terminal": _typed_replacement_of_opaque_terminal,
    "lookahead_replay_occurrences": _lookahead_replay_occurrences,
    "guarded_typed_reading": _guarded_typed_reading,
    "reached_files_and_contained_guards": _reached_files_and_contained_guards,
    "deferred_by_functionality_first": _deferred_by_functionality_first,
}

# ⛔ WHICH INVARIANTS TAKE A SCOPE, AND THE CHECK IS TWO-SIDED. A containment row with no
# `introduced` set cannot be evaluated; a row naming a set for an invariant that ignores it reads as
# a scoped acceptance and is not one. Both REFUSE, so the column can never become decoration.
INVARIANTS_TAKING_INTRODUCED = {"contained_in_introduced_subgraph", "declared_alternatives_net_of_retired_work",
                                "reached_files_and_contained_guards",
                                "profile_split_respelling",
                                "host_memo_eviction", "caller_split_containment",
                                "advanced_files_only", "introduced_wrapper_frames",
                                "scope_gated_arm", "typed_replacement_of_opaque_terminal",
                                "lookahead_replay_occurrences", "guarded_typed_reading"}
NO_INTRODUCED = "-"


def load_accepted_rises():
    """Rows of `accepted_rises.tsv`, keyed by (metric, from, to). Refuses on an unknown invariant
    or a malformed row rather than skipping it — a row this gate cannot evaluate must not read as
    an acceptance."""
    path = os.path.join(ROOT, ACCEPTED_RISES)
    if not os.path.exists(path):
        return {}, []
    rows, problems = {}, []
    with open(path, encoding="utf-8") as fh:
        header = None
        for lineno, raw in enumerate(fh, 1):
            line = raw.rstrip("\n")
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            fields = line.split("\t")
            if header is None:
                header = fields
                want = ["metric", "from", "to", "invariant", "leaf", "why", "introduced"]
                if header[:7] != want:
                    problems.append(f"{ACCEPTED_RISES}:{lineno} unexpected header {header[:7]}, "
                                    f"expected {want}")
                    return {}, problems
                continue
            if len(fields) < 7:
                problems.append(f"{ACCEPTED_RISES}:{lineno} has {len(fields)} field(s), expected 7")
                continue
            metric, frm, to, invariant, leaf, why, introduced = fields[:7]
            if metric not in BINDING:
                problems.append(f"{ACCEPTED_RISES}:{lineno} unknown metric `{metric}`")
                continue
            if invariant not in INVARIANTS:
                problems.append(f"{ACCEPTED_RISES}:{lineno} names invariant `{invariant}`, which "
                                f"is not coded in this gate — accepting a rise of a NEW SHAPE is a "
                                f"code change with its own task leaf")
                continue
            if not leaf.strip():
                problems.append(f"{ACCEPTED_RISES}:{lineno} names no owning leaf")
                continue
            # ⛔ THE SCOPE COLUMN IS TWO-SIDED (`SV-CORPUS-GRAD.13c.2w` (c)). A scoped invariant
            # with no scope cannot be evaluated, and an unscoped invariant carrying one reads as a
            # narrower acceptance than the gate will actually apply. Both refuse.
            scope = [] if introduced.strip() in ("", NO_INTRODUCED) else introduced.split()
            if invariant in INVARIANTS_TAKING_INTRODUCED and not scope:
                problems.append(f"{ACCEPTED_RISES}:{lineno} accepts under `{invariant}`, which is "
                                f"scoped, but declares no `introduced` rule set — the scope of the "
                                f"rise would be whatever this gate guessed")
                continue
            if invariant not in INVARIANTS_TAKING_INTRODUCED and scope:
                problems.append(f"{ACCEPTED_RISES}:{lineno} declares introduced={scope} for "
                                f"`{invariant}`, which ignores it — a row must not carry a scope "
                                f"its invariant never applies (write `{NO_INTRODUCED}`)")
                continue
            try:
                rows[(metric, int(frm), int(to))] = (invariant, leaf, why, scope)
            except ValueError:
                problems.append(f"{ACCEPTED_RISES}:{lineno} from/to are not integers")
    return rows, problems



def totals_of(tsv_path):
    """Sum the binding columns of an entries.tsv. Refuses on an unexpected header rather than
    unpacking positionally — a consumer that outlives its producer's schema is gate-flow failure
    §7.8, and a positional read of a renamed column fails SILENTLY with a plausible number."""
    with open(tsv_path, encoding="utf-8") as fh:
        header = fh.readline().rstrip("\n").split("\t")
        want = ["sub_corpus", "tier", "path", "accepted", "entries", "committed", "memo_hits",
                "lr_entries", "lr_committed"]
        # SV-CORPUS-GRAD.3.34: the instrument appends `furthest` (a rejected parse's furthest position);
        # a baseline written before it is still readable — the column is OPTIONAL here, never positional.
        # ENGINE-UNIVERSAL-SERVICES.110: `new_rule_commits` (per-file commits of rules the baseline
        # table does not know) — OPTIONAL here too, read by name, never positionally.
        if header not in (want, want + ["furthest"], want + ["furthest", "new_rule_commits"],
                          want + ["furthest", "new_rule_commits", "reach_marker_entries"]):
            print(f"parse-cost-ratchet: REFUSING — {tsv_path} header is {header}, expected {want}. "
                  f"The instrument's schema moved; fix this reader rather than trusting a "
                  f"positional unpack.", file=sys.stderr)
            sys.exit(2)
        idx = {name: i for i, name in enumerate(header)}
        tot = {k: 0 for k in BINDING}
        rows = {}
        for line in fh:
            if not line.strip():
                continue
            c = line.rstrip("\n").split("\t")
            for k in BINDING:
                tot[k] += int(c[idx[k]])
            rows[c[idx["path"]]] = (c[idx["accepted"]], int(c[idx["entries"]]))
        return tot, rows


# ⭐ THE RECORD'S CEILING AGAINST ITS OWN TABLE, on every run (REPO-HYGIENE.3). A HELD table sums to the totals of
# the line that names it, by construction. A line whose totals its own table does not sum to was edited: with the
# table absent a re-measure would be compared with those totals, so a raised ceiling must not survive a run that
# can see it. Refused (2), never averaged.
if adopted is not None and baseline_local["entries.tsv"] == "held":
    _held_tot, _ = totals_of(f"{ART}/entries.tsv")
    _off = [k for k in BINDING if _held_tot[k] != adopted[k]]
    if _off:
        print(f"parse-cost-ratchet: REFUSING — the last line of {RECORD} names "
              + ", ".join(f"{k}={adopted[k]:,}" for k in _off)
              + " and the table it names by sha256 sums to "
              + ", ".join(f"{k}={_held_tot[k]:,}" for k in _off) + ". The record's totals were edited.",
              file=sys.stderr)
        sys.exit(2)

tier2_ran = False
if REMEASURE or REBASELINE:
    if not corpus_present:
        unevaluated.append("tier 2 (the ratchet) could not run: the pinned sample is not checked out")
    elif not os.path.isfile(GENERATED_PARSER):
        unevaluated.append("tier 2 (the ratchet) could not run: the generated parser is absent")
    elif probe_fp_code == 1:
        # ⛔ REFUSE BEFORE MEASURING, not after (`ENGINE-UNIVERSAL-SERVICES.24` (b)). Running the
        # instrument first and judging the numbers afterwards is how the wrong binary got measured
        # in the first place: the numbers look plausible, and on this ratchet a FALL reads as an
        # improvement worth promoting.
        fail("tier 2 REFUSES to re-measure: the probe that would produce the numbers cannot be "
             "confirmed to embed the parser this baseline pins.\n"
             + "".join(f"        {l}\n" for l in probe_fp_msg.splitlines()[:8])
             + "      Rebuild the probe and re-run. A measurement taken with the wrong binary "
               "cannot be compared with this baseline, and a FALL here would read as an "
               "improvement worth promoting.")
    elif probe_fp_code == 3:
        unevaluated.append("tier 2 (the ratchet) could not run: no parseability_probe is built")
    elif share_state == "absent":
        unevaluated.append(f"tier 2 (the ratchet) could not run: the page the instrument writes quotes the family "
                           f"share, and {FAMILY_SHARE} is absent here (above)")
    else:
        tier2_ran = True
        scratch = os.path.join(ROOT, STATE, "scratch")
        shutil.rmtree(scratch, ignore_errors=True)
        os.makedirs(scratch, exist_ok=True)
        print("parse-cost-ratchet: re-measuring the pinned sample (~2.5 min) ...", file=sys.stderr)
        proc = subprocess.run([sys.executable, INSTRUMENT, "--outdir", scratch],
                              capture_output=True, text=True, env=GATE_ENV)
        if proc.returncode != 0:
            print("parse-cost-ratchet: REFUSING — the instrument would not run:", file=sys.stderr)
            print((proc.stderr or proc.stdout).strip(), file=sys.stderr)
            sys.exit(2)

        # ⭐ `.21` acceptance (g)'s `--verify-families` USED to run here, and (f) moved it to
        # tier 1 above. The honest limit it carried — *"tier 2 is on demand, so this arm runs when
        # an operator re-measures, NOT on every commit"* — was the whole reason it had to move.

        new_tot, new_rows = totals_of(f"{scratch}/entries.tsv")
        if os.path.isfile(f"{ART}/entries.tsv"):
            base_tot, base_rows = totals_of(f"{ART}/entries.tsv")
        elif adopted is not None:
            # the ceiling is in Git; the table is not here
            base_tot, base_rows = {k: adopted[k] for k in BINDING}, {}
        else:
            base_tot, base_rows = dict(new_tot), {}
            notes.append(f"a FIRST baseline: {RECORD} holds no adoption and there is no table to compare with")
        if adopted is not None and stale and baseline_local["rule_costs.tsv"] == "absent":
            unevaluated.append("the re-measure's `new_rule_commits` column: the baseline per-rule table is absent, so "
                               "the instrument could tell no rule new, and the column reads 0 on a tree that moved")

        # ⭐ An accept-flip is reported SEPARATELY from a cost move. Conflating them is how a
        # correctness change gets read as a performance regression (or hides one): a file that
        # stops parsing does dramatically different work, and that is a `.13`/`.17` question,
        # not a `.20` one.
        flips = [p for p in base_rows if p in new_rows and base_rows[p][0] != new_rows[p][0]]
        if flips:
            notes.append(f"{len(flips)} sampled file(s) CHANGED ACCEPT VERDICT since the baseline "
                         f"(e.g. {flips[0]}). That is a correctness move; the cost comparison "
                         f"below is reported but is no longer like-for-like.")

        accepted, accept_problems = load_accepted_rises()
        for problem in accept_problems:
            fail(f"the accepted-rise record is unusable: {problem}")

        for k in BINDING:
            b, n = base_tot[k], new_tot[k]
            if n > b:
                row = accepted.get((k, b, n))
                if row is None:
                    fail(f"BINDING metric `{k}` ROSE {b:,} -> {n:,} (+{100.0 * (n - b) / b:.2f} %). "
                         f"Costs are REJECTED, not traded — attribute it and eliminate it, or record "
                         f"it as irreducible with the measurement that proves it (`.20` acceptance): "
                         f"one row in {ACCEPTED_RISES} naming this exact from/to plus a coded "
                         f"invariant that explains it.")
                    continue
                invariant, leaf, why, scope = row
                ctx = {"introduced": scope, "leaf": leaf, "metric": k,
                       "base_rule_costs": os.path.join(ROOT, ART, "rule_costs.tsv"),
                       "new_rule_costs": os.path.join(scratch, "rule_costs.tsv"),
                       "base_entries": os.path.join(ROOT, ART, "entries.tsv"),
                       "new_entries": os.path.join(scratch, "entries.tsv"),
                       "graph": os.path.join(scratch, "rule_graph.json"),
                       "grammar_digest": live.get("grammar raw ast"),
                       "base_grammar_digest": ident.get("grammar raw ast", (None, None))[1]}
                try:
                    holds, detail = INVARIANTS[invariant](base_tot, new_tot, ctx)
                except Exception as exc:
                    # ⛔ AN UN-EVALUABLE ACCEPTANCE IS A BREACH, NEVER A PASS. The alternative is a
                    # measured rise that nobody checked reading GREEN, which is the exact shape
                    # this whole doctrine was founded to remove.
                    fail(f"BINDING metric `{k}` ROSE {b:,} -> {n:,} and {ACCEPTED_RISES} accepts "
                         f"it under `{invariant}` ({leaf}) — but that invariant could NOT BE "
                         f"EVALUATED on this measurement: {exc}")
                    continue
                if not holds:
                    fail(f"BINDING metric `{k}` ROSE {b:,} -> {n:,} and {ACCEPTED_RISES} accepts "
                         f"it under `{invariant}` ({leaf}) — but that invariant NO LONGER HOLDS on "
                         f"this measurement: {detail}. The acceptance's own justification is gone; "
                         f"re-attribute the rise, do not re-word the row.")
                    continue
                notes.append(f"BINDING metric `{k}` ROSE {b:,} -> {n:,} "
                             f"(+{100.0 * (n - b) / b:.2f} %) — ACCEPTED as attributed by "
                             f"{ACCEPTED_RISES} under `{invariant}` ({leaf})"
                             + (f", scoped to `{' '.join(scope)}`" if scope else "")
                             + f", and the invariant was RE-DERIVED on this run: {detail}. "
                               f"Why: {why}")
            elif n < b:
                notes.append(f"BINDING metric `{k}` FELL {b:,} -> {n:,} "
                             f"({100.0 * (n - b) / b:+.2f} %) — an improvement. Promote it "
                             f"deliberately so the ratchet tightens: "
                             f"PGEN_PARSE_COST_REBASELINE=1 bash scripts/check_parse_cost_ratchet.sh")

        # advisory, never a failure (without the baseline's own wall-clock file it is not evaluated: said above)
        base_adv = {}
        if os.path.isfile(f"{ART}/advisory.json"):
            with open(f"{ART}/advisory.json", encoding="utf-8") as fh:
                base_adv = json.load(fh)
        with open(f"{scratch}/advisory.json", encoding="utf-8") as fh:
            new_adv = json.load(fh)
        bp, np_ = base_adv.get("total_parse_ms", 0), new_adv.get("total_parse_ms", 0)
        if bp > 0:
            delta = 100.0 * (np_ - bp) / bp
            verdict = "within" if abs(delta) <= ADVISORY_BAND_PCT else "OUTSIDE"
            print(f"parse-cost-ratchet: ADVISORY (does not bind) — floor-adjusted parse wall clock "
                  f"{bp:.0f} ms -> {np_:.0f} ms ({delta:+.1f} %), {verdict} the ±{ADVISORY_BAND_PCT:.0f} % "
                  f"band. Machine-dependent by construction: it is the only view of the FUSED "
                  f"cascade_* graph, which the binding counters cannot see.", file=sys.stderr)

        # rule 1 (REPO-HYGIENE.3): an absent local baseline file is WRITTEN from this re-measure when, and only when,
        # the record's last line names these very bytes, which an unmoved tree gives. Otherwise this measurement is
        # not the baseline, and nothing is written in its name.
        if adopted is not None and absent_local and not REBASELINE:
            _written, _other = [], []
            for name, col in BASELINE_RECORD.FILES.items():
                if baseline_local[name] != "absent":
                    continue
                if sha256_of(os.path.join(scratch, name)) == adopted[col]:
                    os.makedirs(os.path.join(ROOT, ART), exist_ok=True)
                    shutil.copyfile(os.path.join(scratch, name), os.path.join(ROOT, ART, name))
                    _written.append(name)
                else:
                    _other.append(name)
            if (baseline_local["advisory.json"] == "absent" and not _other
                    and all(os.path.isfile(os.path.join(ROOT, ART, n)) for n in BASELINE_RECORD.FILES)):
                shutil.copyfile(os.path.join(scratch, "advisory.json"), os.path.join(ROOT, ART, "advisory.json"))
                _written.append("advisory.json (this host's wall clock; it advises and is held to nothing)")
            if _written:
                notes.append(f"WRITTEN — {', '.join(_written)} under {ART}: absent local baseline file(s), written "
                             f"from this re-measure because their sha256 are the ones the last line of {RECORD} names")
            if _other:
                unevaluated.append(f"{', '.join(_other)} under {ART} was not written: this tree's re-measure is not "
                                   f"the adopted baseline (its sha256 is not the record's), so the adopted file comes "
                                   f"from a re-measure at the adoption's tree")

        if REBASELINE and not failures:
            # ⛔ `rule_graph.json` is DELIBERATELY NOT PROMOTED. It is an exact function of a
            # tracked grammar, and a field a command answers exactly is looked up, never stored
            # (`docs/DERIVED_STATE_CONTAINMENT.md` R1/R3). `rule_costs.tsv` IS promoted: it is a
            # measurement, and nothing but a re-run can produce it.
            # ⛔ And since `SV-CORPUS-GRAD.3.38` the BASELINE's graph is not stored either:
            # `_baseline_edges` derives it from the committed grammar revision whose raw_ast digest
            # the identity table records — the stored copy had drifted sixty rules unnoticed.
            # ⭐ REPO-HYGIENE.3: the four files are local, so an adoption is TWO writes that must agree: the files, and
            # one line of the record naming them. The line is built and validated from the scratch files BEFORE
            # anything is written; and what is replaced is kept, because `git checkout` no longer brings a local
            # baseline back.
            with open(os.path.join(scratch, "cost.md"), encoding="utf-8") as fh:
                _new_ident = read_identity(fh.read())
            try:
                _row = {"adopted": time.strftime("%Y-%m-%d")}
                _row.update({col: _new_ident[label][1] for label, col in BASELINE_RECORD.IDENTITY.items()})
                _row.update({k: new_tot[k] for k in BINDING})
                _row.update({col: sha256_of(os.path.join(scratch, name))
                             for name, col in BASELINE_RECORD.FILES.items()})
                BASELINE_RECORD.format_line(_row)
            except (KeyError, BASELINE_RECORD.RecordError) as exc:
                print(f"parse-cost-ratchet: REFUSING — this measurement cannot be recorded as an adoption ({exc!r}); "
                      f"nothing was written.", file=sys.stderr)
                sys.exit(2)
            _prev = os.path.join(ROOT, STATE, "previous_baseline")
            shutil.rmtree(_prev, ignore_errors=True)
            os.makedirs(_prev, exist_ok=True)
            os.makedirs(os.path.join(ROOT, ART), exist_ok=True)
            for name in BASELINE_FILES:
                if os.path.isfile(os.path.join(ROOT, ART, name)):
                    shutil.copyfile(os.path.join(ROOT, ART, name), os.path.join(_prev, name))
                shutil.copyfile(os.path.join(scratch, name), os.path.join(ROOT, ART, name))
            _appended = BASELINE_RECORD.append(_row)
            print(f"parse-cost-ratchet: REBASELINED — {ART} now holds this measurement (local files; the ones it "
                  f"replaced are in {STATE}/previous_baseline/), and {RECORD} "
                  + ("names it in a NEW last line: commit that line, it is the adoption"
                     if _appended else "already names it in its last line: nothing to commit"),
                  file=sys.stderr)
elif not stale:
    # ⛔ THIS NOTE HAS BEEN WRONG ONCE AND NARROW TWICE, AND THE HISTORY IS THE ARGUMENT FOR
    # KEEPING IT EXACT. It originally read "…so the measurement cannot have moved" — a claim about
    # the whole PIPELINE made by a table that pins four INPUTS. `.20` slice 4 demonstrated the gap
    # live: a release probe built from a guard-suppressed arm, this note printing verbatim, and
    # `nm … | grep -c _lr_guard` reading 0 against a pinned parser declaring 6.
    # `.24` (c) narrowed it to the inputs and NAMED the unpinned executable; `.24` (b) then closed
    # the gap, so the sentence below is the first version that describes a property the gate
    # actually holds — the probe is now fingerprinted (arm 5) and tier 2 refuses on a mismatch.
    # ⛔ It still does not claim the FUSED graph: the binding counters observe the PROTOCOL graph,
    # which is a limit of the metric and not of this check.
    probe_clause = {
        0: ("and the probe that would take the measurement provably embeds that same parser "
            "(arm 5, ENGINE-UNIVERSAL-SERVICES.24)"),
        1: ("⛔ but the probe on disk could NOT be confirmed to embed it — see the note above; "
            "tier 2 will REFUSE until that is resolved"),
        3: ("⚠️ the probe is not built, so arm 5 could not confirm which parser a re-measure "
            "would use; tier 2 would report the same"),
    }.get(probe_fp_code, "⚠️ arm 5 did not return a verdict this reader knows")
    notes.append(f"tier 2 (the re-measure) did not run, and did not need to: every INPUT the "
                 f"binding metric depends on is byte-identical to the baseline's, {probe_clause}. "
                 f"Force a re-measure with PGEN_PARSE_COST_REMEASURE=1.")

# ── verdict ─────────────────────────────────────────────────────────────────────────────────────
for u in unevaluated:
    print(f"parse-cost-ratchet: NOT EVALUATED — {u}", file=sys.stderr)
for n in notes:
    print(f"parse-cost-ratchet: note — {n}", file=sys.stderr)

if failures:
    print(f"parse-cost-ratchet: {len(failures)} breach(es):", file=sys.stderr)
    for f in failures:
        print(f"  ✗ {f}", file=sys.stderr)
    sys.exit(1)

# ⛔ A RE-MEASURE THAT WAS ASKED FOR AND DID NOT RUN IS NOT "HOLDS" (REPO-HYGIENE.3). This path used to end in the OK
# line below, exit 0, and `make sv_parse_cost_ratchet` then printed "parse-cost ratchet holds", which is the line the
# release ceremony's step waits for: a ratchet that compared nothing read as a ratchet that held. With the baseline's
# files local the case is one lost file away, on the development host. Asked and not run is a REFUSAL (2).
if (REMEASURE or REBASELINE) and not tier2_ran:
    print("parse-cost-ratchet: REFUSING — a re-measure was asked for and did not run (the NOT EVALUATED line above says "
          "why). Nothing was compared, so nothing is reported as holding.", file=sys.stderr)
    sys.exit(2)

checked = ", ".join(sorted(live)) or "nothing (see NOT EVALUATED above)"
# read again, not remembered: this run may have written an absent file, or adopted a baseline
_adopted_now = BASELINE_RECORD.last()
_held_now = [n for n, col in BASELINE_RECORD.FILES.items()
             if _adopted_now and os.path.isfile(f"{ART}/{n}") and sha256_of(f"{ART}/{n}") == _adopted_now[col]]
_absent_now = [n for n in BASELINE_FILES if not os.path.isfile(f"{ART}/{n}")]
_local = (f"local baseline: {len(_held_now)} of {len(BASELINE_RECORD.FILES)} file(s) held to the last line of {RECORD}"
          + (f", adopted {_adopted_now['adopted']}" if _adopted_now else "")
          + (f"; absent here: {', '.join(_absent_now)}" if _absent_now else ""))
print(f"parse-cost-ratchet: OK (identity fresh for: {checked}; "
      f"{len(sample)} pinned sample files; {_local})")
PYEOF
