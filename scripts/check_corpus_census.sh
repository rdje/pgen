#!/usr/bin/env bash
# scripts/check_corpus_census.sh
#
# DOCTRINE `CORPUS-CENSUS-CURRENCY` (evidence + structural) — DONE-BAR-VISIBILITY.3b (`raw_parse`,
# vhdl) and `.3c` (`oracle_expectation`, regex).
#
#   A corpus pass rate nobody re-derives is a number about a tree that no longer exists.
#
# ⭐ WHY THIS IS A DOCTRINE AND NOT A NOTE — IT IS A MEASURED ROT, NOT A HYPOTHETICAL.
# `stimuli/vhdl/characterization/characterization.md` (TRACKED when this doctrine was founded; a local output since REPO-HYGIENE.3) carries, in its own words:
#
#     "Re-hash these three inputs; if any hash differs from the row below, this report no longer
#      describes your tree and the honest act is to re-measure, not to quote."
#
# Nothing in the repository re-hashed them. Measured 2026-08-30, at the moment this doctrine was
# written: the recorded generated-parser digest was `a90ae37b…` while the tree carried
# `48a5d294…`, and a re-measure moved the census from 4 335 / 9 385 (31.6 %) to
# 4 370 / 9 350 (31.9 %) — 35 rows, every one of them fail→pass and not one pass→fail, over 418
# commits of which 72 touched `rust/src` and ZERO touched `grammars/vhdl.ebnf`. So the published
# VHDL pass rate had been wrong for 22 days, in the flattering direction, on a 56-second
# measurement, because no instrument asked it to re-run. That is `CORPUS-GRAD-ALL.2.1`'s own
# closing sentence — *"nothing asked it to"* — still true one campaign later.
#
# WHAT IT ASSERTS, per family declared in `corpus_census` of
# `rust/test_data/grammar_quality/family_status_block_v0.json` with `checked_by` naming this file.
# Each arm is blind to what the next one sees, which is why there are five:
#
#   (1) STRUCTURE — the report carries the tables this doctrine reads, in the shape it reads them.
#       A missing table REFUSES; it is not silently scored zero.
#   (2) ARITHMETIC — pass+fail+timeout+crash = files, on the totals row AND on every sub-corpus
#       row; the sub-corpus column sums equal the totals row; each published pass-rate equals its
#       own row's quotient. This is the arm that catches a HAND-EDITED number, which is not
#       hypothetical either: `LIVE-MEANS-LIVE.1a` measured 25 of 61 hand-maintained fields wrong.
#   (3) GRAMMAR IDENTITY — the report's declared grammar digest re-hashes equal. HARD FAIL, and
#       affordable by measurement rather than by hope: `grammars/vhdl.ebnf` has moved TWELVE times
#       in the life of this repository, and a grammar edit is exactly the event after which a
#       corpus pass rate must not be quoted until it is re-run.
#       ⭐ KEYED ON THE SEMANTIC DIGEST WHEN THE REPORT CARRIES ONE (`SV-CORPUS-GRAD.13r`). A report
#       may also record a `grammar raw ast` row — sha256 of the EBNF frontend's own `raw_ast`
#       envelope, the ONE definition `check_baseline_identity.sh --digest ebnf_raw_ast` owns and
#       `SV-CONTRACT-CURRENCY` / `PARSE-COST-RATCHET` already key on. When the declaration names
#       that row (`grammar_semantic_identity_row`) and the digester can run here, the verdict is the
#       SEMANTIC comparison: moved ⇒ HARD FAIL exactly as before; equal while the byte row moved ⇒ a
#       NOTE (a comment or whitespace edit, which the frontend strips — the language in the tree IS
#       the language the report describes). ⛔ NOT A LOOSENING: any production, terminal or
#       annotation change moves the envelope. MEASURED on the founding pair — `.13p` (`c4b2fe1b`,
#       a real grammar fix) moved bytes 3dc227b7… → bb4bdc08… AND raw_ast 64151437… → 891b02cb…,
#       so it fails either way; `.13q` (`03ca8d58`, one `#` comment) moved bytes bb4bdc08… →
#       b2ca001f… and left raw_ast 891b02cb… unchanged, and under the byte key it BLOCKED the
#       commit until four corpus runs and two commits had produced byte-identical artifacts.
#       Over the whole SV history 4 of the 11 stale-by-bytes readings were this class (`.13e.6`(c)).
#       Fallbacks, both LOUD: a report with no semantic row, or a tree where the digester cannot
#       run (no debug `ast_pipeline`), is judged on bytes exactly as before, with a NOTE saying the
#       semantic arm was not evaluated — never a silent pass, never a silent skip.
#       ⚠️ HONEST LIMIT (`.3d`): this hashes ONE FILE, so it is complete only for a grammar with no
#       `include(...)`. MEASURED for the shipped customer — `grep -c 'include(' grammars/vhdl.ebnf`
#       is **0** — so there is no blind spot today; a future family whose grammar composes would
#       need the include CLOSURE hashed, not the entry file.
#   (4) DENOMINATOR CURRENCY — the population under each declared sub-corpus is re-derived and held
#       equal to the row that publishes it. A denominator is the half of a pass rate nobody checks;
#       this is the arm that notices a submodule bump.
#       ⛔ THE SOURCE IS DECLARED, BECAUSE NOT EVERY PRODUCER WALKS A DIRECTORY
#       (`SV-CORPUS-GRAD.13m`). `denominator_source` is `filesystem` (the default — the tree is
#       walked, and every entry that predates the field keeps its behaviour byte-for-byte) or
#       `lane_list` (the tracked list the producer reads IS the population). SystemVerilog's
#       `sv2005` lane is the second kind: `stimuli/run_external_corpus.sh:405` reads
#       `v2005_lane_files.tsv`, which `adjudicate_external_corpus.py` derives, and re-counting
#       `stimuli/sv/subs` for it answers a different question than the producer asked. Measured on
#       the lane report, under the lane's OWN `-name '*.v'` extension set, the walk reads
#       360 / 3 799 / 341 against a published 356 / 1 909 / 341 — so the filesystem source breaches
#       2 of 3 suites even under the reading most favourable to it, and the suite where it agrees
#       (`sv2v`, sets IDENTICAL, 341 = 341) agrees by accident of what that suite contains.
#       ⛔ `lane_list` is a RE-DERIVATION, never a skip: an arm that opts out is
#       `GATE-REACHABILITY` wearing a census. It counts the list per suite, holds every published
#       row equal to it two-sided (a suite in one and not the other is a breach in both
#       directions), holds the total equal to the totals row, and then confirms every listed path
#       is a regular file the producer could have been handed.
#   (5) ENGINE STALENESS, ON A DERIVED BUDGET — the generated parser is regenerated from unchanged
#       grammar text whenever the ENGINE moves, so a digest mismatch here is NOT a failure: it is
#       ordinary, frequent, and making it blocking would tax most commits in this repository with
#       a re-measure. `BASELINE-IDENTITY` learned that the hard way — ONE COMMENT LINE in the SV
#       grammar blocked every commit. So this arm counts commits touching the declared engine
#       paths since the census's own recorded HEAD, prints a NOTE inside the budget and FAILS past
#       it. ⛔ THE BUDGET IS THE ONE MEASURED DRIFT EPISODE, NOT A ROUND NUMBER: 72 engine commits
#       produced 35 moved rows (0.26 %), one direction. ⚠️ HONEST LIMIT, stated rather than
#       hidden: that is the size at which drift was DETECTED, not a size proven safe — drift may
#       have crossed earlier and nobody was looking. What the budget buys is a bounded
#       re-measurement cost (~56 s per 72 engine commits) instead of an unbounded silence.
#       ⚠️ SECOND HONEST LIMIT, added by `.3d` under a director challenge: `engine_paths` is a
#       DECLARED set, and a set that is too NARROW undercounts — which delays a NOTE becoming a
#       FAILURE, the permissive direction. It was widened from `rust/src` alone to
#       `rust/src` + `rust/build.rs` + `rust/Cargo.toml` after measuring that the union over the
#       founding window is STILL 72 (those commits are a subset), so the calibration is unchanged
#       and the scope is strictly more conservative. It is still not PROVEN exhaustive.
#
# ==================================================================================================
# THE SECOND KIND — `oracle_expectation` (DONE-BAR-VISIBILITY.3c), and why a census has a KIND
# ==================================================================================================
# A corpus with an ANSWER KEY is not the same measurement as one without, and rendering the two
# through one template publishes fields that do not mean what they say. `regex` has a real key —
# PCRE2 10.47's own recorded compile verdicts — so its share IS a conformance share, where VHDL's is
# raw. Its arms:
#
#   (a) FRESHNESS, byte-for-byte, on `SV-CORPUS-DENOMINATOR`'s shape: the normalizer is re-run into
#       a SCRATCH directory (0.11 s) and the three canonical outputs must be identical to what it
#       produces. ⛔ SCRATCH, never in place — a check that regenerates the file it then compares
#       always passes. ⛔ ONE NAMED EXCLUSION: the summary's `outputs` key, which records WHERE the
#       run wrote. That is a property of the INVOCATION, so a scratch run and a canonical run
#       legitimately differ there and nowhere else. The exclusion is declared in the schema, not
#       hard-coded, and it is the same technique `check_sv_corpus_denominator.sh` uses for its own
#       corpus-dependent column.
#       ⭐ THIS LEG WAS IMPOSSIBLE UNTIL `.3c` FIXED THE PRODUCER: the tracked summary's `outputs`
#       block held ABSOLUTE paths into a foreign checkout, on a different VOLUME from this
#       repository, so the artifact was a function of whose machine ran it and no byte comparison
#       could ever have passed.
#   (b) DENOMINATOR ARITHMETIC — cells + skipped = pattern specs detected, both sides of the oracle
#       detect the same population, and the answer key partitions exactly the emitted cells. ⛔ A
#       DECLINED case is counted, never dropped: 2 of the 2 311 specs are cases the census refused
#       to ask (they fail UTF-8 decoding), and a case nobody asked is not a case that passed.
#       (50 of 2 239 until ROUTED-IN-5, 2026-11-22: the reader found a pattern only on a line that
#       begins with `/` and closes on that line, and a cell asked PCRE2's verdict under the
#       pattern's own modifiers, so a modifier that changes what is compiled declined its case.
#       Each pattern text is asked under PCRE2's default options now.)
#   (b2) THE READER'S OWN SELF-TEST runs first (`--self-test`, 23 checks on texts it writes): the
#       forms the arithmetic above cannot see, a pattern given to the wrong `Failed:` line among them.
#   (c) THE VERDICT ANCHOR HELD AGAINST A RE-DERIVED DENOMINATOR — and this is the whole reason
#       this arm exists rather than deferring to `REGEX-ORACLE-ANCHOR-SYNC`. That doctrine holds the
#       anchor's `cells` field equal to a TRACKED CONSTANT in the ratchet env, and every live anchor
#       equal to every other. Both arms are STORED values: if the upstream corpus moved, the
#       constant and the anchors would still agree with one another and would BOTH be wrong. Here
#       `cells` is re-derived from the normalizer on every run and the anchor is held equal to THAT
#       — a stored number against a re-derived one. The tuple must also close over its own cells.
#   (d) THE DELEGATION IS EXISTENCE-CHECKED. An unchecked reference inside a passing gate's own
#       reasoning is how a dependency rots into a dangling one.
#
# ⚠️ HONEST LIMIT, and the block says it where a reader will see it: the VERDICT half is NOT
# re-executed. Producing it needs a cargo build of the corpus probe and a run over every case —
# measured 80 s and 5.5 GB peak — which is not a per-commit cost. It was re-measured on HEAD for
# `.3c` and read `2189/1879/262/48`, EXACTLY the published anchor; unlike the VHDL census, this one
# was current. (`2309/2143/162/4` since ROUTED-IN-5 corrected the reader and the question, 2026-11-22;
# `2309/2147/161/1` since regex release 1.1.108, the first to close cells of that oracle; `2309/2170/139/0` since 1.1.109; `2309/2173/136/0` since 1.1.110; `2309/2196/113/0` since 1.1.111; `2309/2217/92/0` since 1.1.112; `2309/2254/55/0` since 1.1.114; `2309/2253/56/0` since 1.1.117; `2309/2277/32/0` since 1.1.118; `2309/2285/24/0` since 1.1.119; `2309/2308/1/0` since 1.1.121.)
#
# ⛔ WHY THERE IS NO SECOND ARTIFACT. The obvious design — a machine-readable census JSON beside
# the report — was rejected: two files holding the same counts is a second thing to drift,
# and this doctrine exists because a number drifted. The report IS the census, this gate
# re-derives from it, and `scripts/report_family_status.sh` publishes from the same file, so the
# gate and the book cannot read different numbers.
#
# ⛔ DIGESTS ARE NOT RE-IMPLEMENTED HERE. `scripts/check_baseline_identity.sh --digest bytes FILE`
# is the repository's one definition of a file digest and is called for every hash this gate
# compares. A second implementation is a second thing to disagree.
#
# ⛔⛔ WHAT THE FOUNDING CENSUS COULD NOT SEE, AND WHY IT IS RECORDED HERE RATHER THAN QUIETLY
# FIXED (`.3d`, a DIRECTOR CHALLENGE to the published findings). The census backing *"nothing read
# this report"* grepped the tracked tree for the LITERAL path `stimuli/vhdl/characterization`. The
# corpus runner composes that path as `$ROOT/stimuli/$FAM/characterization`, so a reader of exactly
# that shape is INVISIBLE to the pattern — and there is one: `stimuli/run_external_corpus.sh` reads
# the canonical report back on EVERY run (its provenance reconciliation, lines 215-222), and four
# other tracked scripts read the same identity table. ⇒ *"nothing reads it"* is FALSE and was never
# the claim worth making. What IS true, and is what this doctrine rests on, is narrower and was
# checked directly: the runner takes FIELD 2 of that table row — the PATH — and never field 3, the
# DIGEST. Nothing re-hashed the declared inputs, which is why the report's own instruction was
# unexecutable advice. ⭐ The transferable half: a path-literal grep cannot see a composed path, so
# before trusting such a census, name one reader it would score ZERO on — here, the producer itself.
#
# ⚠️ HONEST LIMIT (DOCTRINE_ENFORCEMENT.md §3). This proves the published census is INTERNALLY
# sound, describes the grammar in this tree, and counts the corpus that is in this tree. It does
# NOT re-run the parse — that is 56 s and a release binary, which is not a per-commit cost — and
# it says nothing about whether a parse-FAIL is the CORRECT outcome: the VHDL corpus has no answer
# key, so its pass rate is RAW, and `characterization.md` says so in its own opening paragraph.
#
# ⚠️ The vendored corpora are git SUBMODULES, so a checkout without them cannot run arm (4). It is
# then reported NOT EVALUATED — loudly, never as a pass
# (`docs/decisions/feedback_a_check_that_cannot_run_must_say_so.md`). Untracked build products
# (`generated/`, `rust/target/`) are treated the same way.
#
# CONTRACT (DOCTRINE_ENFORCEMENT.md §4): exit code is the verdict; explains on stderr;
# deterministic; does not mutate tracked state; path-agnostic; fast (~0.5 s, no cargo, no network).
#
# Usage:
#   bash scripts/check_corpus_census.sh                # every family this gate owns
#   bash scripts/check_corpus_census.sh vhdl           # one family, and print its tuple
#   bash scripts/check_corpus_census.sh regex          # the oracle-expectation kind
#   bash scripts/check_corpus_census.sh --self-test    # drive every refusal arm + a green control
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"; cd "$ROOT" || exit 2

exec python3 - "$@" <<'PYEOF'
import contextlib, io, json, os, re, shutil, stat, subprocess, sys

ROOT = os.getcwd()
# ⛔ THE SCHEMA PATH IS A SEAM, and it is the SAME seam `scripts/report_family_status.sh` reads —
# one variable, not two, so a control that redirects the producer redirects its gate with it. It
# exists so the RED arms can be driven against a CONSTRUCTED declaration pointing at a mutated COPY
# of the real report, instead of mutating the canonical report and hoping the restore runs.
SCHEMA = (os.environ.get("PGEN_FAMILY_STATUS_SCHEMA")
          or "rust/test_data/grammar_quality/family_status_block_v0.json")
SELF = "scripts/check_corpus_census.sh"
DIGESTER = "scripts/check_baseline_identity.sh"
TAG = "corpus-census"

failures, notes, unevaluated = [], [], []


def refuse(msg):
    print(f"{TAG}: REFUSE — {msg}", file=sys.stderr)
    sys.exit(2)


# =================================================================================================
# The report reader. Everything below is a pure function of the report TEXT, so the self-test can
# drive every arm from constructed text without touching the canonical report.
# =================================================================================================
TOTALS_COLS = ("files", "pass", "fail", "timeout", "crash", "rate")
SHA256_RE = re.compile(r"^[0-9a-f]{64}$")


def _cells(line):
    """The cells of one GFM row. Leading and trailing pipes are BOTH optional in GFM, so they are
    stripped rather than counted — reading a trailing-pipe-less row by position is the defect
    TABLE-ARITY-RATCHET pins, and it made this repository's own instrument publish 25 for a
    population of 26."""
    s = line.strip()
    if s.startswith("|"):
        s = s[1:]
    if s.endswith("|"):
        s = s[:-1]
    return [c.strip() for c in s.split("|")]


def _section(text, heading):
    """The body of one `## heading` section, up to the next heading of the same or higher level.

    ⛔ SECTION-SCOPED, NOT DOCUMENT-SCOPED, and that is not cosmetic: `characterization.md` carries
    FOUR tables and three of them have a numeric first column. A document-wide 'first row of six
    numbers' reader finds the deadline-proximity table's rows and calls them totals.

    ⛔ THE HEADING MATCH IS EXACT, NOT A SUFFIX, and the self-test pins it there: the first cut used
    `endswith`, so `## Not Totals` matched `Totals` and a report that had LOST its totals section
    was read as still having one. Caught by the control that renames the heading — which is the
    only reason it is not in the shipped gate."""
    out, taking = [], False
    for line in text.splitlines():
        if re.match(r"^#{1,6}\s", line):
            if taking:
                break
            taking = (line.startswith("## ")
                      and line[3:].strip().lower() == heading.lower())
            continue
        if taking:
            out.append(line)
    return "\n".join(out)


def _rows(body):
    """Data rows of the first table in `body` — header and the `---` separator dropped."""
    rows, seen_sep = [], False
    for line in body.splitlines():
        if "|" not in line:
            if rows:
                break
            continue
        cells = _cells(line)
        if all(re.fullmatch(r":?-{2,}:?", c) for c in cells):
            seen_sep = True
            continue
        if seen_sep:
            rows.append(cells)
    return rows


def _int(cell, where):
    if not re.fullmatch(r"\d+", cell):
        refuse(f"{where}: expected a whole number, found {cell!r}")
    return int(cell)


def _rate(cell, where):
    m = re.fullmatch(r"(\d+(?:\.\d+)?)\s*%", cell)
    if not m:
        refuse(f"{where}: expected a percentage like `31.9%`, found {cell!r}")
    return float(m.group(1))


def parse_report(text, where="report"):
    """The census, as data. REFUSES on a shape it does not recognise rather than scoring what it
    managed to find — a census that silently reads three of ten sub-corpora is worse than none."""
    totals_rows = _rows(_section(text, "Totals"))
    if len(totals_rows) != 1:
        refuse(f"{where}: the `## Totals` section must carry exactly one data row, found "
               f"{len(totals_rows)}")
    if len(totals_rows[0]) != 6:
        refuse(f"{where}: the totals row must carry 6 cells "
               f"(files/pass/fail/timeout/crash/pass-rate), found {len(totals_rows[0])}")
    t = totals_rows[0]
    totals = dict(zip(TOTALS_COLS, [_int(c, f"{where}: totals") for c in t[:5]]
                      + [_rate(t[5], f"{where}: totals pass-rate")]))

    subs = []
    sub_rows = _rows(_section(text, "Per sub-corpus"))
    if not sub_rows:
        refuse(f"{where}: the `## Per sub-corpus` section carries no data row")
    for r in sub_rows:
        if len(r) != 7:
            refuse(f"{where}: sub-corpus row {r[0]!r} must carry 7 cells, found {len(r)}")
        subs.append(dict(name=r[0],
                         **dict(zip(TOTALS_COLS,
                                    [_int(c, f"{where}: sub-corpus {r[0]}") for c in r[1:6]]
                                    + [_rate(r[6], f"{where}: sub-corpus {r[0]} pass-rate")]))))

    identity = {}
    for r in _rows(_section(text, "Instrument identity (what produced this number)")):
        if len(r) != 3:
            refuse(f"{where}: instrument-identity row {r[0]!r} must carry 3 cells "
                   f"(input/path/sha256), found {len(r)}")
        label, path, sha = r[0], r[1].strip("`"), r[2].strip("`")
        if not SHA256_RE.fullmatch(sha):
            refuse(f"{where}: instrument-identity row {label!r} carries {sha!r}, not a sha256")
        identity[label] = (path, sha)
    if not identity:
        refuse(f"{where}: no `## Instrument identity` table — the report cannot say which tree it "
               f"describes, which is the whole question this doctrine asks")

    m = re.search(r"Measured at `HEAD` = `([0-9a-f]+)(\+dirty)?`", text)
    head = m.group(1) if m else None
    return dict(totals=totals, subs=subs, identity=identity, head=head, dirty=bool(m and m.group(2)))


def arithmetic_breaches(census, where="report"):
    """Arm (2). Returns a list of strings; empty means the report agrees with itself."""
    out = []

    def check_row(label, row):
        parts = row["pass"] + row["fail"] + row["timeout"] + row["crash"]
        if parts != row["files"]:
            out.append(f"{where}: {label} — pass+fail+timeout+crash = {parts} but files = "
                       f"{row['files']}; the outcome classes do not partition the row")
        if row["files"]:
            want = 100.0 * row["pass"] / row["files"]
            # One ulp of the published single decimal, so a rounding-mode difference between awk
            # and python is not reported as a defect while a typed number still is.
            if abs(want - row["rate"]) > 0.05 + 1e-9:
                out.append(f"{where}: {label} — publishes {row['rate']}% but "
                           f"{row['pass']}/{row['files']} = {want:.4f}%")

    check_row("totals", census["totals"])
    for s in census["subs"]:
        check_row(f"sub-corpus `{s['name']}`", s)
    for col in ("files", "pass", "fail", "timeout", "crash"):
        got = sum(s[col] for s in census["subs"])
        if got != census["totals"][col]:
            out.append(f"{where}: the sub-corpus rows sum to {got} in column `{col}` while the "
                       f"totals row publishes {census['totals'][col]}")
    return out


# =================================================================================================
# GROUND TRUTH, before any verdict is trusted. An instrument with no ground truth is a confident
# guess (docs/decisions/feedback_instrument_needs_ground_truth.md). Every RED arm is driven, a
# GREEN control is driven, and a MISS refuses rather than reporting a clean tree.
# =================================================================================================
GREEN_REPORT = """# x

## Instrument identity (what produced this number)

| input | repo-root-relative path | sha256 |
|---|---|---|
| grammar | `grammars/x.ebnf` | `ZERODIGEST` |

Measured at `HEAD` = `0123456789abcdef0123456789abcdef01234567` (2026-01-01).

## Deadline proximity and serial re-confirmation

| population | files |
|---|---|
| `timeout` after serial re-confirmation | 0 |

## Totals

| files parsed | pass | fail | timeout | crash | pass-rate |
|---|---|---|---|---|---|
| 100 | 40 | 60 | 0 | 0 | 40.0% |

## Per sub-corpus

| sub-corpus | files | pass | fail | timeout | crash | pass-rate |
|---|---|---|---|---|---|---|
| a | 60 | 30 | 30 | 0 | 0 | 50.0% |
| b | 40 | 10 | 30 | 0 | 0 | 25.0% |
""".replace("ZERODIGEST", "0" * 64)


def self_test():
    misses = []
    # ⛔ THE CONTROL COUNT IS DERIVED, NEVER STORED (`DERIVED_STATE_CONTAINMENT.md` R1/R3). It was a
    # hand-typed `22` — CORRECT when written, and correct is exactly the state a carried number is
    # in right up until it is not: adding a control and updating the sentence are two acts, so the
    # first without the second understates the gate's own coverage and nothing can tell. This slice
    # adds eight, which is the event that would have staled it. Every control registers itself here
    # and the headline counts the register.
    driven = []

    def control(label):
        driven.append(label)

    def want(label, text, predicate):
        control(label)
        # ⛔ THE DRIVEN CONTROL'S OWN STDERR IS SWALLOWED, DELIBERATELY. A refusal prints before it
        # exits, so without this every GREEN run of this gate emitted five REFUSE lines from its
        # own controls — a gate whose passing output reads like a failure is one people learn to
        # ignore. What the control asserts is that the refusal HAPPENED, never its wording.
        try:
            with contextlib.redirect_stderr(io.StringIO()):
                c = parse_report(text, where="control")
                got = arithmetic_breaches(c, where="control")
        except SystemExit:
            got = "REFUSED"
        if not predicate(got):
            misses.append(f"{label}: got {got!r}")

    # GREEN control: the arms must be able to say nothing is wrong, or their silence proves nothing.
    want("green control", GREEN_REPORT, lambda g: g == [])

    # The deadline-proximity table sits BETWEEN identity and totals and has a numeric column; the
    # green control carries it precisely so a document-scoped reader is caught here.
    c = parse_report(GREEN_REPORT, where="control")
    control("section scoping")
    if c["totals"]["files"] != 100 or len(c["subs"]) != 2:
        misses.append(f"section scoping: read totals={c['totals']} subs={len(c['subs'])}")
    control("HEAD reader")
    if c["head"] != "0123456789abcdef0123456789abcdef01234567":
        misses.append(f"HEAD reader: got {c['head']!r}")
    control("identity reader")
    if c["identity"].get("grammar") != ("grammars/x.ebnf", "0" * 64):
        misses.append(f"identity reader: got {c['identity']!r}")

    # RED: the outcome classes stop partitioning the totals row.
    want("totals partition", GREEN_REPORT.replace("| 100 | 40 | 60 | 0 | 0 | 40.0% |",
                                                  "| 100 | 41 | 60 | 0 | 0 | 41.0% |"),
         lambda g: any("do not partition" in x for x in g))
    # RED: a sub-corpus row stops partitioning.
    want("sub-corpus partition", GREEN_REPORT.replace("| a | 60 | 30 | 30 | 0 | 0 | 50.0% |",
                                                      "| a | 60 | 31 | 30 | 0 | 0 | 51.7% |"),
         lambda g: any("sub-corpus `a`" in x and "do not partition" in x for x in g))
    # RED: a hand-typed pass rate that no quotient supports.
    want("typed pass-rate", GREEN_REPORT.replace("| 100 | 40 | 60 | 0 | 0 | 40.0% |",
                                                 "| 100 | 40 | 60 | 0 | 0 | 94.0% |"),
         lambda g: any("publishes 94.0%" in x for x in g))
    # …and the tolerance must be exactly half of the published digit, from both sides. A rounded
    # quotient is legitimate (awk and python may not round a tie the same way); a tenth of a point
    # is not, and a tolerance loose enough to swallow one would swallow a typed number too.
    want("a rounded quotient is tolerated",
         GREEN_REPORT.replace("| 100 | 40 | 60 | 0 | 0 | 40.0% |",
                              "| 99 | 33 | 66 | 0 | 0 | 33.3% |")
                     .replace("| a | 60 | 30 | 30 | 0 | 0 | 50.0% |",
                              "| a | 59 | 23 | 36 | 0 | 0 | 39.0% |")
                     .replace("| b | 40 | 10 | 30 | 0 | 0 | 25.0% |",
                              "| b | 40 | 10 | 30 | 0 | 0 | 25.0% |"),
         lambda g: g == [])
    want("a one-tenth-of-a-point disagreement is NOT tolerated",
         GREEN_REPORT.replace("| 100 | 40 | 60 | 0 | 0 | 40.0% |",
                              "| 100 | 40 | 60 | 0 | 0 | 40.1% |"),
         lambda g: any("publishes 40.1%" in x for x in g))
    # RED: the column sums stop matching the totals row (the arm that catches a dropped row).
    want("column sum", GREEN_REPORT.replace("| b | 40 | 10 | 30 | 0 | 0 | 25.0% |", ""),
         lambda g: any("column `files`" in x for x in g))
    # RED: the shapes this reader must refuse rather than score.
    want("no totals table", GREEN_REPORT.replace("## Totals", "## Not Totals"),
         lambda g: g == "REFUSED")
    want("no sub-corpus table", GREEN_REPORT.replace("## Per sub-corpus", "## Something else"),
         lambda g: g == "REFUSED")
    want("no identity table",
         GREEN_REPORT.replace("## Instrument identity (what produced this number)", "## Nope"),
         lambda g: g == "REFUSED")
    want("identity carries a non-sha",
         GREEN_REPORT.replace("`" + "0" * 64 + "`", "`not-a-digest`"),
         lambda g: g == "REFUSED")
    want("totals row of the wrong arity",
         GREEN_REPORT.replace("| 100 | 40 | 60 | 0 | 0 | 40.0% |", "| 100 | 40 | 60 | 0 | 40.0% |"),
         lambda g: g == "REFUSED")

    # --- arm (4)'s POPULATION, on a real filesystem (SV-CORPUS-GRAD.13j(c)) ------------------------
    #
    # The arms above read a document. Arm (4) reads a DIRECTORY, and the defect it shipped with was
    # a disagreement with the producer about what counts as a file — invisible to any document
    # control, and green for as long as the corpora it happened to be pointed at held no symlink.
    # The tree is built under rust/target (repo-derived, on the repository's own volume) and torn
    # down in the same call.
    probe = os.path.join(ROOT, "rust/target/corpus_census_gate/_selftest_population")
    shutil.rmtree(probe, ignore_errors=True)
    try:
        os.makedirs(os.path.join(probe, "nest"), exist_ok=True)
        with open(os.path.join(probe, "real.sv"), "w", encoding="utf-8") as fh:
            fh.write("module m; endmodule\n")
        with open(os.path.join(probe, "nest", "deep.svh"), "w", encoding="utf-8") as fh:
            fh.write("// header\n")
        with open(os.path.join(probe, "ignored.txt"), "w", encoding="utf-8") as fh:
            fh.write("not a source\n")
        symlink_made = True
        try:
            os.symlink(os.path.join(probe, "real.sv"), os.path.join(probe, "link.sv"))
            os.symlink(os.path.join(probe, "nest"), os.path.join(probe, "linkdir"))
        except (OSError, NotImplementedError):
            symlink_made = False

        exts = (".sv", ".svh", ".v")
        got = count_sources(probe, exts)
        control("population: count_sources")
        if got != 2:
            misses.append(f"population: count_sources read {got}, want 2 "
                          f"(2 regular sources; a .txt, a symlinked source and a symlinked "
                          f"directory must not count)")
        if symlink_made:
            # THE RED CONTROL, and it must be able to fail: the SUFFIX-ONLY reading this arm used
            # to do reads 3 on the very same tree. If it ever reads 2, this control has stopped
            # discriminating and its green above proves nothing.
            suffix_only = sum(1 for dp, _dn, fns in os.walk(probe)
                              for f in fns if f.endswith(exts))
            control("population RED control: the suffix-only reading")
            if suffix_only != 3:
                misses.append(f"population RED control: the suffix-only reading gave "
                              f"{suffix_only}, want 3 — this control can no longer fail")
            # …and the producer's own definition is the oracle, not this gate's opinion of it.
            find = subprocess.run(
                ["find", probe, "-type", "f", "(", "-name", "*.sv", "-o", "-name", "*.svh",
                 "-o", "-name", "*.v", ")"], capture_output=True, text=True)
            n_find = len([x for x in find.stdout.splitlines() if x.strip()])
            control("population: the producer's own `find -type f`")
            if find.returncode == 0 and n_find != got:
                misses.append(f"population: `find -type f` reads {n_find} and count_sources "
                              f"reads {got} on the same tree — the gate and the producer disagree")

        # --- the folded-root override, driven through the REAL resolver -------------------------
        # An override that is only asserted about a dict literal is a control that cannot fail;
        # these call sub_corpus_dir() itself, on both sides of its one branch.
        fold = {"uvm-core": "stimuli/sv/uvm"}
        control("sub_corpus_dirs: the override wins")
        if sub_corpus_dir("stimuli/sv/subs", fold, "uvm-core") != "stimuli/sv/uvm":
            misses.append("sub_corpus_dirs: a declared override did not win over the composed path")
        control("sub_corpus_dirs: an UNlisted sub-corpus still composes")
        if sub_corpus_dir("stimuli/sv/subs", fold, "verible") != os.path.join("stimuli/sv/subs",
                                                                             "verible"):
            misses.append("sub_corpus_dirs: an UNlisted sub-corpus stopped composing from the root")
        control("sub_corpus_dirs: no override map changes nothing")
        if sub_corpus_dir("stimuli/vhdl/subs", {}, "vests") != os.path.join("stimuli/vhdl/subs",
                                                                           "vests"):
            misses.append("sub_corpus_dirs: an entry with NO override map changed behaviour")
        # and the override must actually reach the filesystem the arm walks
        control("sub_corpus_dirs: the resolved path is walkable")
        if not os.path.isdir(sub_corpus_dir("stimuli/sv/subs", fold, "uvm-core")):
            misses.append("sub_corpus_dirs: the resolved uvm-core path is not a directory in this "
                          "tree — the override resolves to somewhere the arm cannot walk")

        # --- arm (4)'s LIST-DRIVEN source, driven through the real arm (SV-CORPUS-GRAD.13m) ------
        #
        # The GREEN report above publishes a=60, b=40, total 100. A lane list saying exactly that,
        # over paths that exist, must produce NO breach; every mutation of it must produce one. The
        # rows point at files this probe tree really holds, so leg (iii) is exercised rather than
        # assumed — and the RED arm for a MISSING path is a row naming a file that was never made.
        c_lane = parse_report(GREEN_REPORT, where="control")
        real = os.path.relpath(os.path.join(probe, "real.sv"), ROOT)

        def lane_file(rows, name="lane.tsv"):
            p = os.path.join(probe, name)
            with open(p, "w", encoding="utf-8") as fh:
                fh.write("suite\trelpath\trepo_path\n")
                for suite in rows:
                    for _ in range(rows[suite]):
                        fh.write(f"{suite}\treal.sv\t{real}\n")
            return os.path.relpath(p, ROOT)

        def lane_want(label, rows, predicate, census=c_lane, mutate=None):
            control(label)
            path = lane_file(rows)
            if mutate:
                mutate(os.path.join(ROOT, path))
            decl = {"denominator_source": "lane_list", "lane_list": path,
                    "report": "control-report"}
            drained = []
            try:
                with contextlib.redirect_stderr(io.StringIO()):
                    got = lane_list_breaches("control", decl, census, "REGEN", drained)
            except SystemExit:
                got = "REFUSED"
            if not predicate(got, drained):
                misses.append(f"{label}: got {got!r} / unevaluated {drained!r}")

        # GREEN: the list agrees with the report, suite for suite and in total.
        lane_want("lane list green control", {"a": 60, "b": 40},
                  lambda g, u: g == [] and u == [])
        # RED — (c)'s own experiment: ADD ONE ROW to a suite and the arm must name that suite.
        lane_want("lane list RED: one extra row", {"a": 61, "b": 40},
                  lambda g, u: any("sub-corpus `a`" in x and "61 row" in x for x in g))
        # RED: a suite the report does not publish at all.
        lane_want("lane list RED: an unpublished suite", {"a": 60, "b": 40, "c": 3},
                  lambda g, u: any("suite `c`" in x for x in g))
        # RED: a suite the report publishes and the list does not carry.
        lane_want("lane list RED: a missing suite", {"a": 60},
                  lambda g, u: any("`b`" in x and "NO row" in x for x in g))
        # RED: a path the producer could not read — leg (iii), with the suite counts left correct
        # so this arm is proven to fire ALONE.
        def _break_one_path(p):
            with open(p, encoding="utf-8") as fh:
                lines = fh.read().splitlines(True)
            lines[1] = lines[1].replace(real, os.path.join(os.path.dirname(real), "gone.sv"))
            with open(p, "w", encoding="utf-8") as fh:
                fh.writelines(lines)
        lane_want("lane list RED: a listed path that is not a file", {"a": 60, "b": 40},
                  lambda g, u: any("not regular files" in x for x in g),
                  mutate=_break_one_path)
        # REFUSE: declared `lane_list` source with no path — a source that names nowhere would
        # otherwise pass for free.
        drained = []
        try:
            with contextlib.redirect_stderr(io.StringIO()):
                got = lane_list_breaches("control", {"denominator_source": "lane_list",
                                                     "report": "control-report"},
                                         c_lane, "REGEN", drained)
        except SystemExit:
            got = "REFUSED"
        control("lane list REFUSE: a `lane_list` source with no path")
        if got != "REFUSED":
            misses.append(f"lane list REFUSE: a `lane_list` source with no path gave {got!r}")
        # FAIL (not refuse): the declared list is absent while the index TRACKS it — a breach, because a
        # census whose population cannot be re-derived is not current.
        _absent = {"denominator_source": "lane_list", "lane_list": "no/such/lane.tsv", "report": "control-report"}
        _real_tracked = globals()["report_is_tracked"]   # lane_list_breaches looks the name up at call time
        drained = []
        globals()["report_is_tracked"] = lambda _path: True
        try:
            with contextlib.redirect_stderr(io.StringIO()):
                got = lane_list_breaches("control", _absent, c_lane, "REGEN", drained)
        finally:
            globals()["report_is_tracked"] = _real_tracked
        control("lane list: an absent declared list the index TRACKS is a BREACH, not a skip")
        if not any("does not exist in this tree" in x for x in got) or drained:
            misses.append(f"lane list absent-tracked arm: got {got!r}, unevaluated {drained!r}")
        # NOT EVALUATED: the same absent list when the index does not hold it (a local output of the lane's run) is
        # named with its producer, breaches nothing, and is never silent.
        drained = []
        with contextlib.redirect_stderr(io.StringIO()):
            got = lane_list_breaches("control", _absent, c_lane, "REGEN-CMD", drained)
        control("lane list: an absent, untracked list is NOT EVALUATED with its producer, and breaches nothing")
        if got or len(drained) != 1 or "local output" not in drained[0] or "REGEN-CMD" not in drained[0]:
            misses.append(f"lane list absent-untracked arm: got {got!r}, unevaluated {drained!r}")
        # The header row is skipped BY POSITION: a list whose every row names suite `suite` must
        # still count 100, not 99 — the reading that drops a header by matching its word.
        path = lane_file({"suite": 100}, name="header_word.tsv")
        per_suite, rows = read_lane_list(os.path.join(ROOT, path), 1, 3)
        control("lane list: the header is skipped by POSITION, not by word")
        if per_suite != {"suite": 100} or len(rows) != 100:
            misses.append(f"lane list header handling: read {per_suite} / {len(rows)} rows, want "
                          f"{{'suite': 100}} / 100")
    finally:
        shutil.rmtree(probe, ignore_errors=True)

    # --- arm (3)'s SEMANTIC-FIRST verdict, every cell, on literals (SV-CORPUS-GRAD.13r) -------------
    # The founding pair is real: `.13q` (comment-only) bytes bb4bdc08 -> b2ca001f, raw_ast 891b02cb
    # unchanged, must be a NOTE; `.13p` (a grammar fix) raw_ast 64151437 -> 891b02cb, must FAIL.
    B0, B1, S0, S1 = "bb4bdc08" + "0" * 56, "b2ca001f" + "0" * 56, "891b02cb" + "0" * 56, "64151437" + "0" * 56
    cells = [
        ("sem: bytes equal -> pass",                       (B0, B0, S0, S0, True),  "pass"),
        ("sem: .13q comment-only -> NOTE, not a breach",   (B0, B1, S0, S0, True),  "note"),
        ("sem: .13p semantics moved -> FAIL",              (B0, B1, S1, S0, True),  "fail"),
        ("sem: recorded but underivable here -> FAIL on bytes", (B0, B1, S0, None, True), "fail"),
        ("sem: declared, report lacks the row -> FAIL on bytes", (B0, B1, None, None, True), "fail"),
        ("sem: undeclared (pre-.13r) bytes moved -> FAIL",  (B0, B1, None, None, False), "fail"),
        ("sem: None never equals None",                    (B0, B1, None, None, True), "fail"),
    ]
    for label, (rb, lb, rs, ls, decl_), want_v in cells:
        control(label)
        got_v, _msg = grammar_identity_verdict(rb, lb, rs, ls, semantic_declared=decl_)
        if got_v != want_v:
            misses.append(f"{label}: got {got_v!r}")
    # ...and the live digester is the ONE definition: it must agree with the identity verifier's own
    # reading of the tracked SV grammar, or the two consumers have forked.
    control("sem: semantic_digest() agrees with check_baseline_identity.sh on the tracked grammar")
    _live = semantic_digest("grammars/systemverilog.ebnf")
    _ref = subprocess.run(["bash", DIGESTER, "--digest", "ebnf_raw_ast", "grammars/systemverilog.ebnf"],
                          capture_output=True, text=True, cwd=ROOT).stdout.strip()
    if _live is not None and _live != _ref:
        misses.append(f"semantic_digest disagrees with the verifier: {_live[:12]} vs {_ref[:12]}")

    # REPO-HYGIENE.3: the oracle census's artifacts are local outputs the normalizer writes in under a second. Absent and
    # not in the index, all three are WRITTEN and say so; absent while tracked, the arm fails. Driven on the real
    # declaration with its artifacts pointed into scratch, so no tracked path is touched.
    if "regex" in owned and owned["regex"].get("kind") == "oracle_expectation":
        _odir = os.path.join(ROOT, "rust", "target", "corpus_census_selftest_oracle")
        shutil.rmtree(_odir, ignore_errors=True); os.makedirs(_odir, exist_ok=True)
        _real = owned["regex"]
        _odecl = dict(_real, scratch_dir=os.path.join(_odir, "scratch"),
                      artifacts={k: os.path.join("rust", "target", "corpus_census_selftest_oracle", os.path.basename(v))
                                 for k, v in _real["artifacts"].items()})
        _saved = (len(failures), len(unevaluated), len(notes))
        control("oracle census: three absent, untracked artifacts are WRITTEN by the normalizer, and the arm says so")
        _got = check_oracle_expectation("selftest_oracle", _odecl)
        _new_f, _new_n = failures[_saved[0]:], notes[_saved[2]:]
        _written = all(os.path.isfile(v) for v in _odecl["artifacts"].values())
        _same = _written and all(
            open(_odecl["artifacts"][k], "rb").read() == open(_real["artifacts"][k], "rb").read()
            for k in ("cases_jsonl", "skips_jsonl") if os.path.isfile(_real["artifacts"][k]))
        if _got is None or _new_f or not _written or not _same or not any("was absent" in n and "written" in n for n in _new_n):
            misses.append(f"oracle absent-untracked: returned {_got!r}, failures {_new_f!r}, written {_written}, "
                          f"equal to the canonical copies {_same}, notes {_new_n!r}")
        del failures[_saved[0]:]; del unevaluated[_saved[1]:]; del notes[_saved[2]:]
        control("oracle census: a written artifact that is then edited is STALE, never rewritten over")
        if _written:   # (when the first control wrote nothing, it has said so; this one needs its files)
            with open(_odecl["artifacts"]["skips_jsonl"], "a", encoding="utf-8") as _fh:
                _fh.write('{"hand": "edited"}\n')
            os.remove(_odecl["artifacts"]["summary_json"])
            check_oracle_expectation("selftest_oracle", _odecl)
            _new_f, _new_u = failures[_saved[0]:], unevaluated[_saved[1]:]
            if not any("STALE" in f for f in _new_f) or os.path.isfile(_odecl["artifacts"]["summary_json"]) \
                    or not any("was not written" in u for u in _new_u):
                misses.append(f"oracle stale-beside-absent: failures {_new_f!r}, unevaluated {_new_u!r}, "
                              f"summary rewritten {os.path.isfile(_odecl['artifacts']['summary_json'])}")
        else:
            misses.append("oracle stale-beside-absent: not driven, the artifacts it edits were never written")
        del failures[_saved[0]:]; del unevaluated[_saved[1]:]; del notes[_saved[2]:]
        control("oracle census: an absent artifact the index still TRACKS is a failure, never written")
        shutil.rmtree(_odir, ignore_errors=True); os.makedirs(_odir, exist_ok=True)
        _real_tracked = globals()["report_is_tracked"]
        globals()["report_is_tracked"] = lambda _path: True
        try:
            _got = check_oracle_expectation("selftest_oracle", _odecl)
        finally:
            globals()["report_is_tracked"] = _real_tracked
        _new_f = failures[_saved[0]:]
        if _got is not None or len(_new_f) != 1 or "tracked census artifact" not in _new_f[0] or os.listdir(_odir):
            misses.append(f"oracle absent-tracked: returned {_got!r}, failures {_new_f!r}, files {os.listdir(_odir)!r}")
        del failures[_saved[0]:]; del unevaluated[_saved[1]:]; del notes[_saved[2]:]
        shutil.rmtree(_odir, ignore_errors=True)

    # REPO-HYGIENE.3: a census report that is a LOCAL OUTPUT and absent is NOT EVALUATED by name (never a pass, never a
    # failure); one the index still tracks and the tree lacks stays a failure. Both branches driven here, and the module's
    # verdict lists put back exactly as they were, so the controls cannot leak into the real run's verdict.
    control("local output: report_is_tracked reads a tracked file as tracked and an absent, untracked one as not")
    if not report_is_tracked("scripts/check_corpus_census.sh") or report_is_tracked("rust/target/no_such_census.md"):
        misses.append("report_is_tracked misreads a tracked or an untracked path")
    _saved = (len(failures), len(unevaluated))
    _decl = {"kind": "raw_parse", "report": "rust/target/no_such_census.md", "regenerate": "bash produce_it.sh"}
    control("local output: an absent, untracked report is NOT EVALUATED with its producer, and fails nothing")
    _got = check_family("selftest_family", _decl)
    _new_u, _new_f = unevaluated[_saved[1]:], failures[_saved[0]:]
    if _got is not None or _new_f or len(_new_u) != 1 or "local output" not in _new_u[0] or "produce_it.sh" not in _new_u[0]:
        misses.append(f"absent untracked report: returned {_got!r}, failures {_new_f!r}, unevaluated {_new_u!r}")
    del failures[_saved[0]:]; del unevaluated[_saved[1]:]
    control("local output: an absent report the index still TRACKS is a failure, never excused")
    _real_tracked = globals()["report_is_tracked"]   # check_family looks the name up at call time
    globals()["report_is_tracked"] = lambda _path: True
    try:
        check_family("selftest_family", _decl)
    finally:
        globals()["report_is_tracked"] = _real_tracked
    _new_u, _new_f = unevaluated[_saved[1]:], failures[_saved[0]:]
    if _new_u or len(_new_f) != 1 or "tracked census report is missing" not in _new_f[0]:
        misses.append(f"absent tracked report: failures {_new_f!r}, unevaluated {_new_u!r}")
    del failures[_saved[0]:]; del unevaluated[_saved[1]:]

    if misses:
        print(f"{TAG}: the reader does not discriminate ({len(misses)} control(s) missed):",
              file=sys.stderr)
        for m in misses:
            print(f"  ✗ {m}", file=sys.stderr)
        sys.exit(2)
    print(f"{TAG}: self-test OK — {len(driven)} controls, every refusal arm and the green control "
          f"observed firing (including arm (4)'s population on a real filesystem and its "
          f"list-driven source, each with its RED control)")


# =================================================================================================
# The live check.
# =================================================================================================
def semantic_digest(path):
    """`check_baseline_identity.sh --digest ebnf_raw_ast <path>` — the ONE definition of the
    frontend-envelope digest — or None when it cannot be derived here (no debug `ast_pipeline`).
    None is a fact the caller must SAY, never a value it may compare."""
    p = subprocess.run(["bash", DIGESTER, "--digest", "ebnf_raw_ast", path],
                       capture_output=True, text=True, cwd=ROOT)
    out = (p.stdout or "").strip().split()
    if p.returncode != 0 or not out or not SHA256_RE.fullmatch(out[0]):
        return None
    return out[0]


def grammar_identity_verdict(rec_bytes, live_bytes, rec_sem, live_sem, *, semantic_declared):
    """Arm (3)'s verdict as a PURE function of four digests (SV-CORPUS-GRAD.13r).

    Returns (verdict, message) with verdict in {"pass", "note", "fail", "unevaluated"}:
      * bytes equal                                  -> pass  (nothing moved; the semantic row is moot)
      * semantic row recorded AND derivable here:
          - semantic equal, bytes moved              -> note  (comment / whitespace only — the frontend
                                                              strips it; the LANGUAGE is unchanged)
          - semantic moved                           -> fail  (a production / terminal / annotation moved)
      * semantic row recorded, NOT derivable here    -> fail on bytes (as before) + the caller reports the
                                                       semantic arm NOT EVALUATED via "unevaluated"
                                                       (returned as fail; message names the limit)
      * no semantic row (declared or not)            -> fail on bytes, exactly the pre-.13r behaviour
    ⛔ A `None` digest never compares equal to anything: None == None must not read as "unchanged".
    """
    if rec_bytes == live_bytes:
        return "pass", "re-hashes equal"
    if rec_sem is not None and live_sem is not None:
        if rec_sem == live_sem:
            return "note", (f"moved by BYTES only (report {rec_bytes[:12]}…, tree {live_bytes[:12]}…) "
                            f"while its semantic digest is unchanged ({live_sem[:12]}…): a comment or "
                            f"whitespace edit the frontend strips — the language in the tree is the "
                            f"language this census describes, so no re-measure is owed (SV-CORPUS-GRAD.13r)")
        return "fail", (f"has MOVED since this census was measured — semantically: raw_ast "
                        f"{rec_sem[:12]}… → {live_sem[:12]}… (bytes {rec_bytes[:12]}… → {live_bytes[:12]}…)")
    if rec_sem is not None and live_sem is None:
        return "fail", (f"has MOVED since this census was measured (bytes {rec_bytes[:12]}… → "
                        f"{live_bytes[:12]}…); the report carries a semantic digest but it could not be "
                        f"derived here (build rust/target/debug/ast_pipeline: `make -C rust ast_pipeline`), "
                        f"so this is judged on BYTES and may be a comment-only edit")
    if semantic_declared and rec_sem is None:
        return "fail", (f"has MOVED since this census was measured (bytes {rec_bytes[:12]}… → "
                        f"{live_bytes[:12]}…); the declaration names a semantic row the report does not "
                        f"carry yet — the next re-measure stamps it")
    return "fail", (f"has MOVED since this census was measured (report: {rec_bytes[:12]}…, tree: "
                    f"{live_bytes[:12]}…)")


def digest(path):
    """The repository's ONE definition of a file digest, called rather than re-implemented."""
    p = subprocess.run(["bash", DIGESTER, "--digest", "bytes", path],
                       capture_output=True, text=True, cwd=ROOT)
    if p.returncode != 0:
        refuse(f"`{DIGESTER} --digest bytes {path}` exited {p.returncode}: "
               f"{(p.stderr or p.stdout).strip()}")
    out = p.stdout.strip().split()
    if not out or not SHA256_RE.fullmatch(out[0]):
        refuse(f"`{DIGESTER} --digest bytes {path}` printed {p.stdout.strip()!r}, not a sha256")
    return out[0]


def check_oracle_expectation(family, decl):
    """`kind: oracle_expectation` — a corpus with an ANSWER KEY, normalized from a vendored
    reference implementation's own test data.

    ⛔ WHAT THIS ARM ADDS THAT `REGEX-ORACLE-ANCHOR-SYNC` DOES NOT, because duplicating a doctrine
    is worse than not having one. That doctrine holds the published verdict tuple's `cells` field
    equal to a TRACKED CONSTANT in the ratchet env, and every live anchor equal to each other. Both
    arms are stored values: if the upstream corpus moved, the constant and the anchors would still
    agree with one another and would BOTH be wrong. This arm re-derives `cells` from the normalizer
    on every run and holds the ANCHOR equal to THAT — a stored number against a re-derived one.

    ⚠️ HONEST LIMIT, and it is the reason the block says so out loud: the VERDICT half
    (match / false-accept / false-reject) is NOT re-executed here. Producing it needs a cargo build
    of the corpus probe and a run over every case — measured 80 s and 5.5 GB peak, which is not a
    per-commit cost. It is anchor-held by `REGEX-ORACLE-ANCHOR-SYNC` and ratchet-bounded by the
    tracked env, and this gate checks that its arithmetic closes against the denominator it is
    published beside."""
    arts = decl["artifacts"]
    # REPO-HYGIENE.3 (2026-11-19): the three artifacts are what the normalizer writes from the vendored test data, in under
    # a second: LOCAL OUTPUTS once their tracking is removed. One that is absent and not in the index is WRITTEN below by
    # the normalizer itself, after the artifacts that are here were compared (rule 1; said in a NOTE, never silently).
    # One absent while the index still TRACKS it is a broken checkout, and stays a failure.
    absent = [(name, path) for name, path in arts.items() if not os.path.isfile(path)]
    for name, path in absent:
        if report_is_tracked(path):
            failures.append(f"{family}: the tracked census artifact `{name}` is missing: {path}")
            return None

    # --- THE READER'S SELF-TEST (ROUTED-IN-5): its forms on texts it writes itself ----------------
    proc = subprocess.run([sys.executable, decl["normalizer"], "--self-test"], capture_output=True, text=True, cwd=ROOT)
    if proc.returncode != 0 or "failed=0" not in proc.stdout:
        failures.append(f"{family}: the census normalizer's self-test did not pass "
                        f"(exit {proc.returncode}): {(proc.stdout or proc.stderr).strip()[-300:]}")
        return None

    # --- FRESHNESS: re-run the normalizer into a SCRATCH directory ------------------------------
    # ⛔ SCRATCH, never in place: a check that regenerates the file it then compares always passes.
    scratch = decl["scratch_dir"]
    shutil.rmtree(scratch, ignore_errors=True)
    os.makedirs(scratch, exist_ok=True)
    fresh = {k: os.path.join(scratch, os.path.basename(v)) for k, v in arts.items()}
    proc = subprocess.run(
        [sys.executable, decl["normalizer"],
         "--output-jsonl", fresh["cases_jsonl"],
         "--summary-json", fresh["summary_json"],
         "--skip-jsonl", fresh["skips_jsonl"]],
        capture_output=True, text=True, cwd=ROOT)
    if proc.returncode != 0:
        failures.append(f"{family}: the census normalizer `{decl['normalizer']}` refused to run "
                        f"(exit {proc.returncode}): {(proc.stderr or proc.stdout).strip()}")
        return None

    def raw(p):
        with open(p, "rb") as fh:
            return fh.read()

    stale_before = len(failures)
    for name in ("cases_jsonl", "skips_jsonl"):
        if os.path.isfile(arts[name]) and raw(arts[name]) != raw(fresh[name]):
            failures.append(f"{family}: the tracked {arts[name]} is NOT what the normalizer "
                            f"produces today — it is STALE. Re-run: {decl['regenerate']}")

    # ⛔ THE ONE NAMED EXCLUSION, on `check_sv_corpus_denominator.sh`'s precedent (it excludes a
    # corpus-dependent column by name rather than skipping the comparison wholesale). `outputs`
    # records WHERE this run wrote, which is a property of the invocation: a scratch run and a
    # canonical run legitimately differ there and nowhere else. Everything outside it is compared.
    excluded = decl["summary_excluded_keys"]

    def summary_without(path):
        with open(path, encoding="utf-8") as fh:
            d = json.load(fh)
        for k in excluded:
            d.pop(k, None)
        return json.dumps(d, sort_keys=True, indent=1)

    if os.path.isfile(arts["summary_json"]) and summary_without(arts["summary_json"]) != summary_without(fresh["summary_json"]):
        failures.append(f"{family}: the tracked {arts['summary_json']} disagrees with a fresh "
                        f"normalizer run outside its {'/'.join(excluded)} key(s) — it is STALE. "
                        f"Re-run: {decl['regenerate']}")
    if absent and len(failures) == stale_before:
        # every artifact that is here equals the fresh run, so the normalizer may write the canonical three: the ones it
        # rewrites hold the bytes just compared, and the summary's `outputs` block names the canonical paths
        proc = subprocess.run(
            [sys.executable, decl["normalizer"], "--output-jsonl", arts["cases_jsonl"],
             "--summary-json", arts["summary_json"], "--skip-jsonl", arts["skips_jsonl"]],
            capture_output=True, text=True, cwd=ROOT)
        if proc.returncode != 0 or any(not os.path.isfile(path) for _, path in absent):
            failures.append(f"{family}: the normalizer could not write the absent local artifact(s) "
                            f"{', '.join(path for _, path in absent)} (exit {proc.returncode})")
            return None
        notes.append(f"{family}: {', '.join(path for _, path in absent)} was absent (a local output of "
                     f"{decl['normalizer']}): written from the vendored test data, not compared")
    elif absent:
        unevaluated.append(f"{family}: {', '.join(path for _, path in absent)} is absent and was not written, because an "
                           f"artifact that is here is stale (above); re-run: {decl['regenerate']}")

    # --- the DENOMINATOR, derived from the FRESH summary ----------------------------------------
    with open(fresh["summary_json"], encoding="utf-8") as fh:
        s = json.load(fh)
    specs_in = s["pattern_specs_detected_input"]
    specs_out = s["pattern_specs_detected_output"]
    cells = s["cases_emitted"]
    skips = sum(s.get("skip_reason_counts", {}).values())
    exp_ok = s["expected_parse_counts"]["ok"]
    exp_fail = s["expected_parse_counts"]["fail"]
    if specs_in != specs_out:
        failures.append(f"{family}: the normalizer detected {specs_in} pattern specs in the input "
                        f"and {specs_out} in the output; the two sides of the oracle disagree "
                        f"about the population before any verdict is compared")
    if cells + skips != specs_in:
        failures.append(f"{family}: {cells} cells + {skips} skipped != {specs_in} pattern specs "
                        f"detected. A skipped case is not gone — it is a row the census DECLINED "
                        f"to ask, and it must still be accounted for in the denominator")
    if exp_ok + exp_fail != cells:
        failures.append(f"{family}: the answer key partitions {exp_ok} + {exp_fail} = "
                        f"{exp_ok + exp_fail} cells, not the {cells} emitted")

    # --- the VERDICT anchor, held against the RE-DERIVED denominator ----------------------------
    anchor = decl["verdict_anchor"]
    if not os.path.isfile(anchor["file"]):
        failures.append(f"{family}: the verdict anchor surface is missing: {anchor['file']}")
        return None
    with open(anchor["file"], encoding="utf-8") as fh:
        found = re.findall(anchor["pattern"], fh.read())
    if not found:
        failures.append(f"{family}: {anchor['file']} carries no current verdict tuple matching "
                        f"{anchor['pattern']!r}; the census has a denominator and no verdicts")
        return None
    if len(set(found)) != 1:
        failures.append(f"{family}: {anchor['file']} carries disagreeing current tuples {set(found)}")
        return None
    a_cells, match, fa, fr = (int(x) for x in found[0].split("/"))
    if a_cells != cells:
        failures.append(
            f"{family}: the published verdict tuple is over {a_cells} cells while the normalizer "
            f"re-derives {cells} today. ⛔ {anchor['held_by']} cannot see this: it holds the anchor "
            f"equal to a TRACKED CONSTANT, so a moved corpus leaves the constant and the anchor "
            f"agreeing with each other and both wrong. Re-run: {decl['regenerate']}")
    if match + fa + fr != a_cells:
        failures.append(f"{family}: the verdict tuple {match} + {fa} + {fr} = {match + fa + fr} "
                        f"does not close over its own {a_cells} cells")

    # The doctrine this arm leans on must EXIST. An unchecked reference in a passing gate's own
    # reasoning is how a dependency rots into a dangling one.
    held_script = anchor["held_by_script"]
    if not os.path.isfile(held_script):
        failures.append(f"{family}: the verdict half is delegated to {held_script}, which does not "
                        f"exist — so nothing holds the anchors equal to each other or to the "
                        f"tracked ratchet bounds")
    unevaluated.append(f"{family}: the VERDICT half is not re-executed here — producing it needs a "
                       f"cargo build of the corpus probe and a run over every case (measured 80 s, "
                       f"5.5 GB peak, `{decl['verdict_producer']}`), which is not a per-commit "
                       f"cost. It is anchor-held by {anchor['held_by']}; this gate re-derives the "
                       f"DENOMINATOR and holds the anchor's cell count equal to it")
    return f"{cells}/{match}/{fa}/{fr}"


def sub_corpus_dir(root, folded, name):
    """Where sub-corpus `name` actually lives.

    `<corpus_root>/<name>` for the common case, overridden by a `sub_corpus_dirs` entry for a
    sub-corpus the producer folds in from elsewhere (SystemVerilog's `uvm-core`, which the runner
    passes as EXTRA_DIRS and which sits at `stimuli/sv/uvm`, not under `stimuli/sv/subs`).
    Module-level so the self-test can drive the resolution rather than restate it.
    """
    return folded.get(name) or os.path.join(root, name)


def count_sources(directory, exts):
    """The PRODUCER's population, re-derived — not a lookalike.

    `stimuli/run_external_corpus.sh:408` collects with
    `find "$SUBS" … -type f \\( -name '*.sv' -o … \\)`, and `-type f` means a REGULAR file.
    A walk that tests only the suffix counts SYMLINKS as well, and then the denominator arm
    reports a moved corpus for a corpus that never moved.

    ⛔ MEASURED, not stylistic (SV-CORPUS-GRAD.13j(c)). Wiring SystemVerilog to this gate for the
    first time, the suffix-only walk breached on two sub-corpora — `friscv` 441 published vs 446
    walked, `opentitan` 3 983 vs 4 015 — a total of 37 rows, and every one of them is a symlink.
    Two independent oracles agree: `find -type l` on the working tree, and git's own mode bits
    (`git ls-files -s | awk '$1=="120000"'`) inside each submodule, both read 5 and 32. The same
    census over the VHDL corpora reads **0**, which is exactly why this arm has been green since
    it shipped — it agreed with the producer by accident of what the corpora happen to contain,
    never by construction. `Surelog` carries 3 more in its index that its sparse checkout does not
    materialise, so the producer and this walk both see 0 there and no breach arises: the disagreement
    is only ever about symlinks that are actually on disk.
    """
    n = 0
    for dirpath, _dirnames, filenames in os.walk(directory):
        for f in filenames:
            if not f.endswith(exts):
                continue
            try:
                if stat.S_ISREG(os.lstat(os.path.join(dirpath, f)).st_mode):
                    n += 1
            except OSError:
                # An unreadable entry is not a file this parser could have been handed either.
                pass
    return n


def read_lane_list(path, suite_col, path_col):
    """The producer's own population for a LIST-DRIVEN lane, re-read from the tracked TSV.

    Returns `(per_suite, rows)` — a `{suite: count}` map and the ordered list of repo-root-relative
    paths, both taken from the same single pass so the two can never describe different files.

    ⛔ THE HEADER ROW IS SKIPPED THE WAY THE PRODUCER SKIPS IT — `tail -n +2`
    (`stimuli/run_external_corpus.sh:405`), i.e. by POSITION and not by matching a header word. A
    reader that dropped rows whose first field equals `suite` would also drop a real suite called
    `suite`, and a reader that dropped none would count the header as a file.
    """
    per_suite, rows = {}, []
    with open(path, encoding="utf-8") as fh:
        for lineno, line in enumerate(fh, start=1):
            if lineno == 1:
                continue                      # the header, by position
            line = line.rstrip("\n")
            if not line.strip():
                continue
            fields = line.split("\t")
            if len(fields) < max(suite_col, path_col):
                refuse(f"{path}:{lineno} has {len(fields)} tab-separated field(s); the lane list "
                       f"is read by column index and a short row cannot be scored")
            per_suite[fields[suite_col - 1]] = per_suite.get(fields[suite_col - 1], 0) + 1
            rows.append(fields[path_col - 1])
    return per_suite, rows


def lane_list_breaches(family, decl, census, regen, unevaluated_out):
    """Arm (4) for a LIST-DRIVEN lane — the tracked list IS the denominator (SV-CORPUS-GRAD.13m).

    Three legs, and the third is the one that keeps this from being a document-only comparison:
      (i)   every published sub-corpus row equals the list's own count for that suite,
      (ii)  the list holds no suite the report does not publish (an added suite would otherwise be
            invisible — the report's rows are the only thing leg (i) iterates),
      (iii) every listed path is a REGULAR FILE, on `count_sources`' definition, because a lane row
            naming a file that is gone is a denominator the producer can no longer reproduce.
    Leg (iii) degrades to NOT EVALUATED when the vendored corpora are absent (submodules), never to
    a pass: an unchecked leg and a clean leg are different facts.
    """
    out = []
    lane_path = decl.get("lane_list")
    if not lane_path:
        refuse(f"'{family}' declares denominator_source `lane_list` and no `lane_list` path. The "
               f"source names WHERE the population comes from; without the path there is nothing "
               f"to re-derive and the arm would silently pass.")
    if not os.path.isfile(lane_path):
        # REPO-HYGIENE.3 (2026-11-19): the list is written by the lane's adjudicator on each run, a LOCAL OUTPUT. Absent
        # and not in the index, the denominator is NOT EVALUATED by name with the command that writes the list: never a
        # pass, never a block. Absent while the index still TRACKS it is a broken checkout, and stays a breach.
        if report_is_tracked(lane_path):
            return [f"{family}: the declared lane list `{lane_path}` does not exist in this tree, so "
                    f"the denominator of {decl['report']} cannot be re-derived at all. Re-derive the "
                    f"lane: {regen}"]
        unevaluated_out.append(f"{family}: the lane list {lane_path} is a local output this checkout does not have, "
                               f"so the denominator of {decl['report']} is not re-derived; it is written by: {regen}")
        return []

    suite_col = decl.get("lane_list_suite_column", 1)
    path_col = decl.get("lane_list_path_column", 3)
    per_suite, rows = read_lane_list(lane_path, suite_col, path_col)

    published = {s["name"]: s["files"] for s in census["subs"]}
    for name, files in sorted(published.items()):
        listed = per_suite.get(name)
        if listed is None:
            out.append(f"{family}: sub-corpus `{name}` publishes {files} files and the lane list "
                       f"`{lane_path}` carries NO row for it — the report and the population it "
                       f"was measured from disagree about which suites exist. Re-measure: {regen}")
        elif listed != files:
            out.append(f"{family}: sub-corpus `{name}` publishes {files} files but the lane list "
                       f"`{lane_path}` holds {listed} row(s) for it — the DENOMINATOR moved, so "
                       f"every share derived from it is about a different corpus. "
                       f"Re-measure: {regen}")
    for name in sorted(set(per_suite) - set(published)):
        out.append(f"{family}: the lane list `{lane_path}` carries {per_suite[name]} row(s) for "
                   f"suite `{name}`, which {decl['report']} does not publish at all — the report "
                   f"is narrower than the population it claims to describe. Re-measure: {regen}")

    total = sum(per_suite.values())
    if total != census["totals"]["files"]:
        out.append(f"{family}: the totals row publishes {census['totals']['files']} files and the "
                   f"lane list `{lane_path}` holds {total} row(s). Re-measure: {regen}")

    # (iii) the listed paths, on the producer's own definition of a file.
    absent = [p for p in rows if not stat.S_ISREG(_lstat_mode(p))]
    if absent:
        root_dirs = sorted({p.split(os.sep)[0] + os.sep + p.split(os.sep)[1]
                            for p in absent if os.sep in p})
        if len(absent) == len(rows):
            unevaluated_out.append(
                f"{family}: the lane-list path arm — none of the {len(rows)} listed files are "
                f"present here ({', '.join(root_dirs) or 'no common root'}); the vendored corpora "
                f"are git submodules")
        else:
            out.append(f"{family}: {len(absent)} of {len(rows)} paths in `{lane_path}` are not "
                       f"regular files in this tree (first: {absent[0]}) — the producer reads that "
                       f"list verbatim, so it could not reproduce this census today. "
                       f"Re-measure: {regen}")
    return out


def _lstat_mode(path):
    """`0` for anything that is not there — a mode no `S_IS*` predicate accepts."""
    try:
        return os.lstat(path).st_mode
    except OSError:
        return 0


def report_is_tracked(path):
    """Does the INDEX hold `path`? A git that cannot answer is read as tracked, so a missing report fails rather than
    being excused on a reading nobody took."""
    try:
        p = subprocess.run(["git", "ls-files", "--error-unmatch", "--", path], capture_output=True, text=True)
    except OSError:
        return True
    if p.returncode == 0:
        return True
    return "did not match any file" not in p.stderr


def check_family(family, decl):
    """Returns the census tuple for `family`, appending to the module-level verdict lists."""
    kind = decl.get("kind")
    if kind == "oracle_expectation":
        return check_oracle_expectation(family, decl)
    if kind != "raw_parse":
        refuse(f"'{family}' declares census kind {kind!r}, which this gate does not implement. A "
               f"kind with no reader must REFUSE rather than be skipped: an unimplemented census "
               f"that reports nothing is indistinguishable from a census that passed.")
    report_path = decl["report"]
    if not os.path.isfile(report_path):
        # REPO-HYGIENE.3 (2026-11-19): a census a corpus run writes is a LOCAL OUTPUT since PGEN-REPO-HYGIENE-0008,
        # untracked and absent from a fresh checkout. Absent there, it is NOT EVALUATED by name with the command that
        # writes it; it never passes and never blocks. A report the index still TRACKS and the tree lacks is a broken
        # checkout, and stays a failure.
        if report_is_tracked(report_path):
            failures.append(f"{family}: the tracked census report is missing: {report_path}")
        else:
            unevaluated.append(f"{family}: {report_path} is a local output this checkout does not have, so its "
                               f"census is not read; it is written by: {decl['regenerate']}")
        return None
    with open(report_path, encoding="utf-8") as fh:
        text = fh.read()

    # (1) + (2) structure and arithmetic — always evaluable, tracked-only.
    census = parse_report(text, where=report_path)
    failures.extend(arithmetic_breaches(census, where=report_path))
    if census["dirty"]:
        notes.append(f"{family}: the census records a DIRTY tree ({census['head']}+dirty), so its "
                     f"recorded HEAD does not identify the state it measured")

    regen = decl["regenerate"]

    # (3) grammar identity — HARD, tracked, and the event after which a pass rate must not be quoted.
    # ⭐ SEMANTIC-FIRST since SV-CORPUS-GRAD.13r: see the header. The verdict is a PURE function of
    # four digests (`grammar_identity_verdict`) so the self-test drives every cell with literals.
    label = decl["grammar_identity_row"]
    if label not in census["identity"]:
        failures.append(f"{family}: {report_path} declares no `{label}` row in its instrument "
                        f"identity table, so nothing pins the language it measured")
    else:
        path, recorded = census["identity"][label]
        if not os.path.isfile(path):
            failures.append(f"{family}: {report_path} names `{path}` as its {label}, and that file "
                            f"does not exist in this tree")
        else:
            sem_label = decl.get("grammar_semantic_identity_row")
            rec_sem = live_sem = None
            if sem_label and sem_label in census["identity"]:
                sem_path, rec_sem = census["identity"][sem_label]
                if sem_path != path:
                    failures.append(f"{family}: {report_path}'s `{sem_label}` row names `{sem_path}` "
                                    f"while its `{label}` row names `{path}` — two identity rows about "
                                    f"different files cannot describe one grammar")
                    rec_sem = None
                else:
                    live_sem = semantic_digest(path)
            verdict, msg = grammar_identity_verdict(recorded, digest(path), rec_sem, live_sem,
                                                    semantic_declared=bool(sem_label))
            text = (f"{family}: the {label} `{path}` {msg}. A corpus pass rate is a statement about a "
                    f"language; re-measure before it is quoted again: {regen}")
            if verdict == "fail":
                failures.append(text)
            elif verdict == "note":
                notes.append(f"{family}: the {label} `{path}` {msg}")
            elif verdict == "unevaluated":
                unevaluated.append(f"{family}: the semantic grammar arm — {msg}")

    # (4) denominator currency — needs the vendored corpora, which are submodules.
    #
    # ⛔⛔ THE POPULATION IS THE PRODUCER'S, AND NOT EVERY PRODUCER WALKS A DIRECTORY
    # (SV-CORPUS-GRAD.13m). `stimuli/run_external_corpus.sh` collects with `find` for the `sv` and
    # `vhdl` lanes and reads a TRACKED LIST for `sv2005` (`:405`, `cut -f3` of
    # `v2005_lane_files.tsv`, which `adjudicate_external_corpus.py` derives). Re-counting that lane
    # from the filesystem asks a different question than the producer answered, and the two do not
    # agree on ANY suite of it — measured 356/1909/341 published against 1266/3799/953 walked. So
    # the SOURCE is DECLARED, exactly as `sub_corpus_dirs` is: `filesystem` (the default, and the
    # behaviour every earlier entry keeps byte-for-byte) or `lane_list`.
    # ⛔ `lane_list` is a RE-DERIVATION, never a skip — an arm that opts out is `GATE-REACHABILITY`
    # wearing a census. It counts the tracked list per suite and holds every count equal to the row
    # that publishes it, then confirms each listed path is a regular file the producer could have
    # been handed.
    source = decl.get("denominator_source", "filesystem")
    if source not in ("filesystem", "lane_list"):
        refuse(f"'{family}' declares denominator_source {source!r}, which this gate does not "
               f"implement. An unimplemented source must REFUSE rather than fall through to the "
               f"filesystem walk: silently answering a different question than the producer asked "
               f"is the defect this field exists to remove.")

    if source == "lane_list":
        failures.extend(lane_list_breaches(family, decl, census, regen, unevaluated))
    else:
        root = decl["corpus_root"]
        exts = tuple(decl["file_extensions"])

        # ⛔ A SUB-CORPUS IS NOT ALWAYS `<corpus_root>/<name>` (SV-CORPUS-GRAD.13j(c)). The producer
        # takes EXTRA_DIRS as well as $SUBS: SystemVerilog folds the pre-submodule uvm-core vendoring
        # (`stimuli/sv/uvm`, plain tracked files, 174 sources) into the bulk universe as sub-corpus
        # `uvm-core`. Composing the path from the name alone puts it under `stimuli/sv/subs/uvm-core`,
        # which does not exist, so the arm reported the corpus's LARGEST folded member NOT EVALUATED —
        # silently narrowing the denominator this arm exists to guard. The override is DATA in the
        # schema, matching BASELINE-IDENTITY's rule that a dependency set is declared, not hard-coded.
        folded = decl.get("sub_corpus_dirs", {})

        def sub_dir(name):
            return sub_corpus_dir(root, folded, name)

        present = [s for s in census["subs"] if os.path.isdir(sub_dir(s["name"]))
                   and os.listdir(sub_dir(s["name"]))]
        if len(present) != len(census["subs"]):
            missing = [s["name"] for s in census["subs"] if s not in present]
            unevaluated.append(f"{family}: the denominator arm — {len(missing)} of "
                               f"{len(census['subs'])} sub-corpora are absent or empty here "
                               f"({', '.join(missing)}); the vendored corpora are git submodules")
        for s in present:
            n = count_sources(sub_dir(s["name"]), exts)
            if n != s["files"]:
                failures.append(
                    f"{family}: sub-corpus `{s['name']}` publishes {s['files']} files but "
                    f"{sub_dir(s['name'])} holds {n} matching {'/'.join(exts)} today — the "
                    f"DENOMINATOR moved, so every share derived from it is about a different corpus. "
                    f"Re-measure: {regen}")

    # (5) engine staleness, on a derived budget.
    plabel = decl["parser_identity_row"]
    ppath, precorded = census["identity"].get(plabel, (None, None))
    if ppath is None:
        failures.append(f"{family}: {report_path} declares no `{plabel}` row, so the engine-drift "
                        f"arm has nothing to read")
    elif not os.path.isfile(ppath):
        unevaluated.append(f"{family}: the engine-drift arm — `{ppath}` is an untracked build "
                           f"product and is absent here")
    elif digest(ppath) == precorded:
        pass
    else:
        budget = decl["engine_staleness_budget_commits"]
        paths = decl["engine_paths"]
        head = census["head"]
        p = subprocess.run(["git", "rev-list", "--count", f"{head}..HEAD", "--"] + paths,
                           capture_output=True, text=True, cwd=ROOT)
        if p.returncode != 0:
            unevaluated.append(f"{family}: the engine-drift budget — the census's recorded HEAD "
                               f"`{head}` is not in this clone")
            return tuple_of(census)
        n = int(p.stdout.strip() or 0)
        msg = (f"{family}: the {plabel} `{ppath}` differs from the census's ({precorded[:12]}… vs "
               f"{digest(ppath)[:12]}…) after {n} commit(s) touching {', '.join(paths)}. The "
               f"grammar is unchanged, so this is ENGINE drift")
        if n > budget:
            failures.append(f"{msg} — past the budget of {budget}, which is the one drift episode "
                            f"this repository has measured (72 engine commits moved 35 of 13 720 "
                            f"rows). Re-measure: {regen}")
        else:
            notes.append(f"{msg}; {budget - n} commit(s) of budget left before this becomes a "
                         f"failure. Re-measure any time: {regen}")
    return tuple_of(census)


def tuple_of(census):
    t = census["totals"]
    return "/".join(str(t[c]) for c in ("files", "pass", "fail", "timeout", "crash"))


# --- drive ---------------------------------------------------------------------------------------
args = [a for a in sys.argv[1:]]
if "--self-test" in args:
    self_test()
    sys.exit(0)

if not os.path.isfile(SCHEMA):
    refuse(f"required file missing: {SCHEMA}")
with open(SCHEMA, encoding="utf-8") as fh:
    schema = json.load(fh)

owned = {f: d for f, d in schema.get("corpus_census", {}).items()
         if d.get("checked_by") == SELF}
if not owned:
    refuse(f"no family in `corpus_census` of {SCHEMA} names {SELF} as its `checked_by`. A gate "
           f"with an empty population reports a clean tree for free, which is the "
           f"GATE-REACHABILITY defect wearing a census.")

wanted = [a for a in args if not a.startswith("-")]
for a in wanted:
    if a not in owned:
        refuse(f"'{a}' is not a family this gate owns ({', '.join(sorted(owned))})")
selected = wanted or sorted(owned)

self_test()

tuples = {}
for family in selected:
    t = check_family(family, owned[family])
    if t:
        tuples[family] = t

for u in unevaluated:
    print(f"{TAG}: NOT EVALUATED — {u}", file=sys.stderr)
for n in notes:
    print(f"{TAG}: NOTE — {n}", file=sys.stderr)

if failures:
    print(f"{TAG}: {len(failures)} breach(es):", file=sys.stderr)
    for f in failures:
        print(f"  ✗ {f}", file=sys.stderr)
    sys.exit(1)

for family in selected:
    if family in tuples:
        print(f"{TAG}[{family}]: OK (tuple {tuples[family]} = {owned[family]['tuple_legend']})")
PYEOF
