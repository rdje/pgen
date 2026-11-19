#!/usr/bin/env bash
# scripts/check_sv_corpus_denominator.sh
#
# DOCTRINE `SV-CORPUS-DENOMINATOR` (evidence + structural) — SV-CORPUS-GRAD.13b.
#
#   A defect bar without its denominator beside it is not a claim about the corpus.
#
# The SV graduation bar counts DIVERGENCES (today 318). That answers *how many defects do we know
# about* and is silent on *what fraction of the corpus was asked a question it could answer* — and
# the honest answer is 46.3 % adjudicated, with 4 398 rows (26.9 %) failing inside a deferral
# nobody has looked at (`SV-CORPUS-GRAD.13`/`.13a`). The same bar over a fully adjudicated corpus
# would be a different claim, and only that one supports signoff.
#
# ⭐ WHY THIS IS A DOCTRINE AND NOT A NOTE — IT IS A MEASURED ROT, NOT A HYPOTHETICAL.
# The census instrument landed in `PGEN-SV-CORPUS-GRAD-0202` and its artifact was committed. One
# day later `.13a` re-ran it and the tracked artifact was already WRONG: it published
# `match 5 804` / bar **319** while the manifest at HEAD said `5 805` / **318** (the `.12c.1`
# Latin-1 decoder fix moved one row). Nothing in the repository could see it:
#
#   $ git ls-files 'scripts/*.sh' 'rust/scripts/*.sh' '.github/workflows/*.yml' 'rust/Makefile' \
#       '.githooks/*' | xargs grep -ln corpus_verdict_coverage
#   (none — the instrument was invoked by NOTHING)
#
# ⇒ a number written into a tracked file with no gate behind it is wrong the next time it is
# quoted. This check re-derives it instead.
#
# WHAT IT ASSERTS
#   (1) FRESHNESS — the canonical census tables are byte-identical to a fresh re-run of the
#       instrument. ⛔ The re-run goes to a SCRATCH directory: a check that regenerates the file
#       it then compares always passes.
#   (2) CO-PUBLICATION — every designated LIVE surface carries the derived
#       `adjudicated/routed/no-verdict/dark/axis-2-bar` tuple, so the bar cannot be re-published
#       without its denominator moving with it. A stale anchor fails; so does a bar that moved.
#
# ⛔ THE CLASS→BUCKET MAP IS NOT DUPLICATED HERE. This check INVOKES the instrument rather than
# re-implementing its bucketing — a second copy is a second thing to drift, and the instrument
# already refuses on an adjudication class it has no bucket for.
#
# ⚠️ HONEST LIMIT, stated rather than hidden (DOCTRINE_ENFORCEMENT.md §3). This re-derives the
# published NUMBERS from tracked inputs; it does not re-adjudicate the corpus. Whether a row's
# EXPECTED verdict is right is `.2`/`.3`'s subject, and whether a deferral is honest is `.13c`'s.
# ⚠️ The vendored corpora are git SUBMODULES, so a hosted checkout without them cannot run the
# DARK-half backtick census. In that case the corpus-dependent leg is reported as NOT EVALUATED —
# loudly, never as a pass (`docs/decisions/feedback_a_check_that_cannot_run_must_say_so.md` is the
# founding principle of this tree).
#
# ANCHOR SPELLING (one home): a live surface carries a line containing
#   Live verdict-coverage tuple … `A/R/N/D/B`
# The MARKER is the discriminator, exactly as `check_regex_oracle_anchor_sync.sh` uses bold: an
# era-dated citation of an old number in prose is history and is deliberately out of scope
# (supersede-don't-mutate).
#
# CONTRACT (DOCTRINE_ENFORCEMENT.md §4): exit code is the verdict; explains on stderr;
# deterministic; does not mutate tracked state; path-agnostic; fast (~1 s, no cargo, no network).
#
# Usage:
#   bash scripts/check_sv_corpus_denominator.sh
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"; cd "$ROOT" || exit 1

exec python3 - "$@" <<'PYEOF'
import os, re, shutil, subprocess, sys

ROOT = os.getcwd()
INSTRUMENT = "stimuli/sv/corpus_verdict_coverage.py"
ART = "docs/tasks/artifacts/sv_corpus_grad/verdict_coverage"
SCRATCH = "rust/target/sv_corpus_denominator_gate"
CORPUS_PROBE = "stimuli/sv/subs/opentitan"
LIVE_SURFACES = ["docs/book/src/grammar-wellformedness.md"]

ANCHOR_MARK = "Live verdict-coverage tuple"
TUPLE_RE = re.compile(r"\b\d+/\d+/\d+/\d+/\d+\b")

failures = []


def note(msg):
    failures.append(msg)


def anchor_tuples(text):
    """Every tuple inside a PARAGRAPH that carries the live-anchor MARKER. A tuple elsewhere in
    the document is an era-dated citation and is deliberately invisible here.

    ⚠️ Paragraph-scoped, not line-scoped, and that is not cosmetic: the book wraps its prose, so
    the marker and the tuple legitimately land on different lines. A line-scoped reader read the
    anchor as MISSING while it sat two words away — measured on the first run of this check.
    ⇒ ALL tuples in the marker paragraph are returned, so an unrelated number sharing that
    paragraph fails loudly instead of being silently averaged into agreement."""
    out = []
    for para in re.split(r"\n[ \t]*\n", text):
        if ANCHOR_MARK not in para:
            continue
        out.extend(m.group(0) for m in TUPLE_RE.finditer(para))
    return out


# --- GROUND TRUTH, every invocation (microseconds) ----------------------------------------------
# An instrument with no ground truth is a confident guess
# (docs/decisions/feedback_instrument_needs_ground_truth.md). Both the positive control AND the
# negatives are pinned, and a MISS refuses (exit 2) rather than reporting a clean tree.
def absent_verdict(exists, tracked):
    """What this gate does with one published file: compare the copy that is here; a copy the index tracks and the tree
    lacks is a breach; an absent copy the index does not hold is a local output, written from this derivation."""
    return "compare" if exists else ("breach" if tracked else "write")


def self_check():
    # the published-file rule on its three cases (REPO-HYGIENE.3): a wrong cell here REFUSES before anything is derived
    for (exists, tracked), want in (((True, True), "compare"), ((True, False), "compare"),
                                    ((False, True), "breach"), ((False, False), "write")):
        if absent_verdict(exists, tracked) != want:
            print(f"sv-corpus-denominator: REFUSED (2) — control: a published file with exists={exists} tracked={tracked} "
                  f"read {absent_verdict(exists, tracked)!r}, wanted {want!r}", file=sys.stderr)
            sys.exit(2)
    cases = [
        # (text, expected)
        ("x **Live verdict-coverage tuple — `1/2/3/4/5`** y", ["1/2/3/4/5"]),
        # the same digits with no marker = history, must NOT be picked up
        ("the bar rose to `1/2/3/4/5` in 2026", []),
        # marker with no tuple = no anchor (the call site treats that as missing, which it is)
        ("Live verdict-coverage tuple — pending", []),
        # a 4-field tuple is not this tuple
        ("Live verdict-coverage tuple — `1/2/3/4`", []),
        # two anchors, both seen (so disagreement is detectable rather than averaged)
        ("Live verdict-coverage tuple `1/2/3/4/5`\nLive verdict-coverage tuple `9/9/9/9/9`",
         ["1/2/3/4/5", "9/9/9/9/9"]),
    ]
    misses = 0
    for text, want in cases:
        got = anchor_tuples(text)
        if got != want:
            print(f"sv-corpus-denominator: CONTROL MISSED: {text!r} want={want} got={got}",
                  file=sys.stderr)
            misses += 1
    if misses:
        print(f"sv-corpus-denominator: the anchor reader does not discriminate "
              f"({misses} control(s) missed); refusing", file=sys.stderr)
        sys.exit(2)


self_check()

# --- preconditions ------------------------------------------------------------------------------
for p in (INSTRUMENT,):
    if not os.path.isfile(p):
        print(f"sv-corpus-denominator: FAIL — required file missing: {p}", file=sys.stderr)
        sys.exit(1)

# REPO-HYGIENE.3 (2026-11-19): the instrument derives the denominator from the two adjudication manifests, and the raw
# lane's adjudicator writes every column of them on each run: LOCAL OUTPUTS once their tracking is removed, so a fresh
# checkout has none. Absent and not in the index: the denominator is NOT EVALUATED by name, no tuple is printed, and
# nothing blocks. Absent while the index still TRACKS one: a broken checkout, a failure. (The instrument was run
# regardless and ended in a traceback, `FileNotFoundError` in read_manifest.)
sys.path.insert(0, os.path.join(ROOT, "scripts"))
from local_output import is_tracked  # noqa: E402
# ...and so is the audit table the instrument splits the `explained` rows by (audit_explained_svpp.py writes it). The
# instrument used to read its absence as zero rows and derive another page; it refuses now, and this gate asks first.
KEY = ("stimuli/sv/characterization/adjudication_manifest.tsv", "stimuli/sv/characterization/adjudication_manifest_v2005.tsv",
       "docs/tasks/artifacts/sv_corpus_grad/explained_svpp_audit/after/audit.tsv")
if os.environ.get("PGEN_SV_DENOMINATOR_SELFTEST") == "1" and os.environ.get("PGEN_SV_DENOMINATOR_SELFTEST_KEY"):
    # the self-test's seam, usable only under the pair: it points the KEY at paths no checkout has
    KEY = tuple(os.environ["PGEN_SV_DENOMINATOR_SELFTEST_KEY"].split(":"))


def key_controls():
    """The key's two readings, driven on every run as CHILDREN of this gate under the self-test pair (a child skips
    them, so there is no recursion). A branch nothing runs rots; these cost two short processes that stop at the key.
      absent and not in the index   -> exit 0, NOT EVALUATED by name, no tuple
      absent and in the index       -> exit 1 (the index is an ALTERNATE one that holds a path the tree lacks, scoped
                                       to that one child; the real index is never written)
    A control that does not behave REFUSES (2): a reader whose branches are unproven publishes nothing."""
    if os.environ.get("PGEN_SV_DENOMINATOR_SELFTEST") == "1":
        return
    me, scratch = "scripts/check_sv_corpus_denominator.sh", "rust/target/sv_corpus_denominator_gate_controls"
    os.makedirs(scratch, exist_ok=True)
    env = dict(os.environ, PGEN_SV_DENOMINATOR_SELFTEST="1", PGEN_SV_DENOMINATOR_SELFTEST_KEY=f"{scratch}/no_such_manifest.tsv")
    p = subprocess.run(["bash", me], env=env, capture_output=True, text=True)
    out = p.stdout + p.stderr
    if p.returncode != 0 or "NOT EVALUATED" not in out or "local output" not in out or "OK (tuple" in out:
        print(f"sv-corpus-denominator: REFUSED (2) — control: an absent, untracked key read rc {p.returncode} and "
              f"{out.strip()[-160:]!r}; wanted exit 0, NOT EVALUATED by name and no tuple", file=sys.stderr)
        sys.exit(2)
    alt, ghost = os.path.join(ROOT, scratch, "alt.index"), f"{scratch}/ghost_manifest.tsv"
    alt_env = dict(os.environ, GIT_INDEX_FILE=alt)
    try:
        blob = subprocess.run(["git", "hash-object", me], capture_output=True, text=True, check=True).stdout.strip()
        subprocess.run(["git", "read-tree", "HEAD"], env=alt_env, check=True, capture_output=True)
        subprocess.run(["git", "update-index", "--add", "--cacheinfo", f"100644,{blob},{ghost}"], env=alt_env, check=True, capture_output=True)
    except (OSError, subprocess.CalledProcessError) as e:
        print(f"sv-corpus-denominator: REFUSED (2) — control: the alternate index could not be built ({e})", file=sys.stderr)
        sys.exit(2)
    p = subprocess.run(["bash", me], env=dict(env, GIT_INDEX_FILE=alt, PGEN_SV_DENOMINATOR_SELFTEST_KEY=ghost), capture_output=True, text=True)
    out = p.stdout + p.stderr
    if p.returncode != 1 or "TRACKED and absent" not in out:
        print(f"sv-corpus-denominator: REFUSED (2) — control: an absent key the index tracks read rc {p.returncode} and "
              f"{out.strip()[-160:]!r}; wanted exit 1, TRACKED and absent", file=sys.stderr)
        sys.exit(2)


key_controls()
key_absent = [p for p in KEY if not os.path.isfile(p)]
if key_absent:
    key_tracked = [p for p in key_absent if is_tracked(ROOT, p)]
    if key_tracked:
        print(f"sv-corpus-denominator: FAIL — {', '.join(key_tracked)} is TRACKED and absent from the tree: a broken "
              f"checkout, not a local output", file=sys.stderr)
        sys.exit(1)
    print(f"sv-corpus-denominator: NOT EVALUATED — {', '.join(key_absent)} is a local output this checkout does not have, "
          f"so the denominator and the bar are not re-derived and no tuple is printed; the raw lane's adjudicator writes "
          f"it (stimuli/run_external_corpus.sh sv, sv2005). NOT a pass.", file=sys.stderr)
    sys.exit(0)

# The vendored corpora are submodules; without them the backtick census cannot run.
corpus_present = os.path.isdir(CORPUS_PROBE) and bool(os.listdir(CORPUS_PROBE))

# --- leg 1: re-run the instrument into a SCRATCH directory --------------------------------------
shutil.rmtree(SCRATCH, ignore_errors=True)
os.makedirs(SCRATCH, exist_ok=True)
cmd = [sys.executable, INSTRUMENT, "--outdir", SCRATCH]
if not corpus_present:
    cmd.append("--no-corpus-scan")
proc = subprocess.run(cmd, capture_output=True, text=True)
if proc.returncode != 0:
    print("sv-corpus-denominator: FAIL — the census instrument refused to run:", file=sys.stderr)
    print((proc.stderr or proc.stdout).strip(), file=sys.stderr)
    sys.exit(1)


def read_bytes(p):
    with open(p, "rb") as fh:
        return fh.read()


def strata_without_tick_column(raw):
    """strata.tsv minus its corpus-dependent LAST column, so the freshness comparison still
    binds when the submodules are absent instead of being skipped wholesale. Positional on
    the tail, not on a count: `.13c.1` added a corpus-INDEPENDENT `not_source` column before
    the tick column, and a `[:5]` slice would have silently stopped comparing it."""
    out = []
    for line in raw.decode("utf-8").splitlines():
        out.append("\t".join(line.split("\t")[:-1]))
    return "\n".join(out)


# REPO-HYGIENE.3 (2026-11-19): the four published files (coverage.tsv, strata.tsv, coverage.md, pipeline_coverage.tsv)
# are what the instrument writes: LOCAL OUTPUTS once their tracking is removed. `published` returns the bytes of the
# copy that is here; an absent one the index does not hold is queued and WRITTEN below from this very derivation,
# after every copy that is here was compared and none was stale (rule 1); an absent one the index still TRACKS is a
# broken checkout and a breach.
to_write = []


def published(name):
    path = f"{ART}/{name}"
    what = absent_verdict(os.path.isfile(path), (not os.path.isfile(path)) and is_tracked(ROOT, path))
    if what == "compare":
        return read_bytes(path)
    if what == "breach":
        note(f"{path} is TRACKED and absent from the tree: a broken checkout, not a local output")
    else:
        to_write.append(name)
    return None


# coverage.tsv is scan-independent, so it is compared in BOTH modes.
compared, unevaluated = [], []
for name in ("coverage.tsv",):
    pub = published(name)
    if pub is not None and pub != read_bytes(f"{SCRATCH}/{name}"):
        note(f"the {ART}/{name} on disk is NOT what the instrument produces today — it is STALE. "
             f"Re-run: python3 {INSTRUMENT}")
    if pub is not None:
        compared.append(name)
# SVPP-EXPANSION.6c.1 — the reading UNDER THE PIPELINE: produced only when the re-adjudication table
# exists (it is derived from a .gitignored lane dump, so a clone without the lane reports it NOT
# EVALUATED); when produced, the canonical copy must be fresh and its tuple must sit in the anchor
# paragraph beside the raw one.
pipeline_derived = None
if os.path.isfile(f"{SCRATCH}/pipeline_coverage.tsv"):
    pub = published("pipeline_coverage.tsv")
    if pub is not None and pub != read_bytes(f"{SCRATCH}/pipeline_coverage.tsv"):
        note(f"the {ART}/pipeline_coverage.tsv on disk is NOT what the instrument produces today — it is STALE. "
             f"Re-run: python3 {INSTRUMENT}")
    if pub is not None:
        compared.append("pipeline_coverage.tsv")
    with open(f"{SCRATCH}/pipeline_coverage.tsv", encoding="utf-8") as fh:
        for line in fh:
            if line.startswith("TUPLE\t"):
                pipeline_derived = line.rstrip("\n").split("\t")[2]
    if pipeline_derived is None:
        note("pipeline_coverage.tsv carries no TUPLE row — the instrument's contract moved; refusing to guess")
else:
    unevaluated.append("the reading under the pipeline: stimuli/sv/characterization/pipeline_readjudication.tsv "
                       "is absent here (the lane dump is .gitignored)")

if corpus_present:
    for name in ("coverage.md", "strata.tsv"):
        pub = published(name)
        if pub is not None and pub != read_bytes(f"{SCRATCH}/{name}"):
            note(f"the {ART}/{name} on disk is NOT what the instrument produces today — it is "
                 f"STALE. Re-run: python3 {INSTRUMENT}")
        if pub is not None:
            compared.append(name)
else:
    pub = read_bytes(f"{ART}/strata.tsv") if os.path.isfile(f"{ART}/strata.tsv") else None
    if pub is not None and (strata_without_tick_column(pub)
                            != strata_without_tick_column(read_bytes(f"{SCRATCH}/strata.tsv"))):
        note(f"the {ART}/strata.tsv on disk disagrees with the instrument on its "
             f"corpus-INDEPENDENT columns — it is STALE. Re-run: python3 {INSTRUMENT}")
    if pub is not None:
        compared.append("strata.tsv (all but the corpus-dependent tick column)")
    unevaluated.append("coverage.md and strata.tsv's DARK-half backtick column: the vendored "
                       f"corpora are submodules and {CORPUS_PROBE} is empty here"
                       + ("" if pub is not None and os.path.isfile(f"{ART}/coverage.md") else
                          "; and a page or table that is absent is not written from a derivation without the corpus scan"))
    to_write = [n for n in to_write if n not in ("coverage.md", "strata.tsv")]

# rule 1: every copy that is here equals this derivation, so the absent local ones are written from it, and said
written = []
if to_write and not failures:
    os.makedirs(ART, exist_ok=True)
    for name in to_write:
        shutil.copyfile(f"{SCRATCH}/{name}", f"{ART}/{name}")
        written.append(name)
elif to_write:
    unevaluated.append(f"{', '.join(to_write)} under {ART} is absent and was not written, because a copy that is here is "
                       f"stale (below); re-run: python3 {INSTRUMENT}")

# --- derive the published tuple from the FRESH artifacts ----------------------------------------
buckets, classes = {}, {}
with open(f"{SCRATCH}/coverage.tsv", encoding="utf-8") as fh:
    fh.readline()
    for line in fh:
        if not line.strip():
            continue
        bucket, cls, rows, _pct = line.rstrip("\n").split("\t")
        buckets[bucket] = buckets.get(bucket, 0) + int(rows)
        classes[cls] = int(rows)

dark = 0
with open(f"{SCRATCH}/strata.tsv", encoding="utf-8") as fh:
    fh.readline()
    for line in fh:
        if not line.strip():
            continue
        dark += int(line.rstrip("\n").split("\t")[4])

bar = (classes.get("divergence:unexplained_rejects_valid", 0)
       + classes.get("divergence:unexplained_accepts_invalid", 0))
derived = "/".join(str(n) for n in (buckets.get("ADJUDICATED", 0), buckets.get("ROUTED", 0),
                                    buckets.get("NO VERDICT", 0), dark, bar))

# --- leg 2: every LIVE surface must carry exactly that tuple ------------------------------------
for surface in LIVE_SURFACES:
    if not os.path.isfile(surface):
        note(f"designated live surface missing: {surface}")
        continue
    with open(surface, encoding="utf-8") as fh:
        found = anchor_tuples(fh.read())
    if not found:
        note(f"{surface} carries NO live denominator anchor. Add a line containing "
             f"'{ANCHOR_MARK}' and the tuple `{derived}` "
             "(adjudicated/routed/no-verdict/dark/axis-2-bar) so the bar is never published "
             "without its denominator.")
        continue
    accepted = {derived} | ({pipeline_derived} if pipeline_derived else set())
    wrong = sorted(set(t for t in found if t not in accepted))
    if wrong:
        note(f"{surface} publishes verdict-coverage tuple(s) {wrong} but the census derives "
             f"{derived}" + (f" and, under the pipeline, {pipeline_derived}" if pipeline_derived else "")
             + ". The bar and its denominator move TOGETHER — update the anchor.")
    if pipeline_derived and pipeline_derived not in found:
        note(f"{surface} publishes the raw tuple but not the reading under the pipeline `{pipeline_derived}` "
             "(SVPP-EXPANSION.6c.1) — the two readings are published together in the anchor paragraph.")

# --- the bar's TRUST BOUND is one link away, and the link is CHECKED ------------------------------
# ⛔ CORPUS-KEY-AUDIT.2(b), decided 2026-08-24. This doctrine holds the bar equal to its DENOMINATOR.
# One layer under that sits a different question — what the denominator's expectations REST ON —
# and the answer is uncomfortable: 93.8 % of the SV answer key rests on evidence OUTSIDE the
# standard, both non-clause classes having already produced a measured defect. ⭐ The tuple is NOT
# widened to carry that number: several live surfaces are held equal to it, so a sixth field is a
# contract change for every one of them. Naming the artifact costs nothing and puts a reader of the
# bar one link from its bound. ⛔ The pointer is EXISTENCE-CHECKED rather than printed blind — an
# unchecked path in a passing gate's own success line is how a reference rots into a dangling one,
# which is the whole family of defect this repository's currency doctrines exist to stop.
# ⭐ REPO-HYGIENE.3 (PGEN-REPO-HYGIENE-0051, 2026-11-19): the page is what its census tool writes whole (the release
# chain runs that tool, and CORPUS-KEY-INTEGRITY tier A4 holds the page to it), so it is a LOCAL OUTPUT and follows the
# rule of this gate's other published files: a copy that is here is the link; an absent copy the index still tracks is
# a broken checkout; an absent copy the index does not hold is WRITTEN, by its own tool, from the answer keys this run
# has already required (a fraction of a second). Until then its absence was a breach, and this doctrine runs before
# the one whose tier A4 would have written it: measured with the page moved aside, `1 breach(es)`.
TRUST_BOUND = "docs/tasks/artifacts/corpus_key_audit/provenance.md"
TRUST_BOUND_TOOL = "docs/tasks/artifacts/corpus_key_audit/key_provenance_census.py"
bound_here = os.path.isfile(os.path.join(ROOT, TRUST_BOUND))
bound = absent_verdict(bound_here, (not bound_here) and is_tracked(ROOT, TRUST_BOUND))
if bound == "breach":
    note(f"{TRUST_BOUND} is TRACKED and absent from the tree: a broken checkout, not a local output")
elif bound == "write":
    made = subprocess.run([sys.executable, os.path.join(ROOT, TRUST_BOUND_TOOL)], cwd=ROOT, capture_output=True, text=True)
    if made.returncode == 0 and os.path.isfile(os.path.join(ROOT, TRUST_BOUND)):
        written.append(os.path.basename(TRUST_BOUND) + " (the trust bound, by its census)")
    else:
        said = ((made.stderr or made.stdout).strip().splitlines() or ["no output"])[-1]
        note(f"the bar's trust-bound artifact is missing and its tool did not write it: {TRUST_BOUND} (rc "
             f"{made.returncode}: {said[:160]}). The denominator says how much of the corpus was ASKED a question; "
             f"that artifact says how much of the answer key rests on evidence outside the standard. Re-derive it: "
             f"python3 {TRUST_BOUND_TOOL}")

# --- verdict -------------------------------------------------------------------------------------
if unevaluated:
    for u in unevaluated:
        print(f"sv-corpus-denominator: NOT EVALUATED — {u}", file=sys.stderr)

if failures:
    print(f"sv-corpus-denominator: {len(failures)} breach(es):", file=sys.stderr)
    for f in failures:
        print(f"  ✗ {f}", file=sys.stderr)
    sys.exit(1)

print(f"sv-corpus-denominator: OK (tuple {derived} = adjudicated/routed/no-verdict/dark/bar" + (f"; under the pipeline {pipeline_derived}" if pipeline_derived else "") + f"; "
      f"artifacts fresh: {', '.join(compared) if compared else 'none compared'}"
      + (f"; WRITTEN, were absent local outputs and are not compared: {', '.join(written)}" if written else "")
      + f"; trust bound: {TRUST_BOUND})")
PYEOF
