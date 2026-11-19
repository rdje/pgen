#!/usr/bin/env bash
# scripts/check_corpus_key_integrity.sh
#
# DOCTRINE `CORPUS-KEY-INTEGRITY` — CORPUS-KEY-AUDIT.1(e).
#
#   The corpus ANSWER KEY is an instrument, so it is checked like one — and the instrument
#   that checks it is checked too.
#
# ⛔ THE DEFECT THIS CLOSES — MEASURED, NOT HYPOTHETICAL. The adjudication manifests decide what
# counts as a parser defect, and every published SV number rests on them. Two failures in three
# days showed the key itself can be wrong, in the direction nothing reports:
#   * `SV-CORPUS-GRAD.13e.3`(a) — two files using the SAME operator (`~&` as a binary) carried
#     OPPOSITE expectations; the difference was an `iverilog` flag the key never read.
#   * `SV-0068` — three rows keyed `must_accept` for text IEEE 1364-2005 cannot derive sat at
#     `match`, the STRONGEST verdict in the file, for the whole campaign. ⛔ An expectation error
#     in the ACCEPT direction produces no flag at all, so residual burn-down can never find it.
#
# ⛔⛔ AND THE FIRST CENSUS BUILT TO CATCH THAT WAS ITSELF WRONG, TWICE, INSIDE ONE COMMIT
# (CORPUS-KEY-AUDIT.1(a)): it attributed every golden message to a row's single verdict — a 100 %
# false-positive rate, 2 of 2 — and its message regex required a literal `error:`/`sorry:` tag while
# iverilog emits its bare parse refusal UNTAGGED (`./ivltests/br_gh79.v:6: syntax error`), so the
# most parse-relevant class was absent from the vocabulary its headline was measured over. ⇒ this
# doctrine checks the CENSUS before it trusts the census's verdict, which is what tier A1 is for.
#
# ⭐⭐ TWO TIERS, BECAUSE THEY NEED DIFFERENT THINGS TO BE PRESENT.
#
#   A1 INSTRUMENT ALIVE (always, corpus-INDEPENDENT, ~0.1 s) — the census's own `--self-test` must
#     run its full arm set with zero failures. The arms are synthetic, so this tier binds on every
#     commit including a clone with no submodules. It is the tier that would have caught the
#     founding extractor blindness, because one arm pins the untagged `syntax error` class.
#     ⛔ An arm COUNT floor is enforced: a self-test that runs zero arms and prints `failed=0` is a
#     control that cannot fail, which is worse than no control (see the `--self-test` arms below).
#
#   A4 PROVENANCE CLASSIFIED (corpus-INDEPENDENT — it reads the canonical manifests, not the vendored
#     corpora) — the provenance census's self-test must pass, its published `provenance.md` must be
#     byte-identical to a fresh derivation, and its UNMATCHED RESIDUAL must not RISE above the
#     pinned ceiling. ⛔ That ceiling is the rot-catcher: a rise means the manifests gained a basis
#     SHAPE nobody classified, so the published trust bound silently stopped covering the whole
#     population. The fix is to ENUMERATE the new shapes — never to widen a rule until the number
#     falls, which is exactly how the first cut turned 623 tool-testimony rows into clause cites.
#
#   A5 PARITY AGREEMENT (corpus-INDEPENDENT, 0.1 s — SV-CORPUS-GRAD.54) — the sv_2023 lane's carry-over must
#     AGREE with the production-parity artifact it reads: `production_parity.py --check` re-derives the
#     artifact from the tracked sv_2017 manifest and the two in-repo Annex A texts, holds parity.tsv /
#     parity.md to it, and then requires every row it decides IDENTICAL to read `CARRIES OVER` in the
#     canonical sv_2023 manifest (no `re-read is owed` row may be IDENTICAL). ⛔ WHY: the adjudicator reads
#     the artifact that reads the manifest the adjudicator wrote, so a NEW 2017 clause pin needs two
#     passes (adjudicate → parity → adjudicate); PGEN-SV-CORPUS-GRAD-0439 stopped after one and published
#     three rows as owed beside an artifact saying IDENTICAL — nothing compared the pair. The red control
#     replays exactly that pair from git history (`b9084e85c`), so the refusal is observed, not assumed.
#
#   A2/A3 KEY CLEAN + PUBLISHED ARTIFACT CURRENT (corpus-DEPENDENT, 0.24 s) — the census must report
#     zero contradictory message classes and zero key-integrity findings, AND the tracked
#     `census.md` must be byte-identical to a fresh derivation. ⭐ A3 exists because a derived
#     artifact nobody re-derives rots silently: `SV-CORPUS-DENOMINATOR` was founded on exactly that,
#     its artifact measured stale ONE DAY after landing.
#
# ⛔ The vendored corpora are git submodules. When they are absent this reports A2/A3 as
# NOT EVALUATED, LOUDLY — never as a pass, and never as a failure that would block every commit in a
# fresh clone (the posture `GRAMMAR-CERT-CURRENCY` and `GENERATED-REPRODUCIBILITY` already take for
# the untracked `generated/` tree).
#
# CONTRACT (DOCTRINE_ENFORCEMENT.md §4): exit code is the verdict (0 holds / 1 breach / 2 cannot
# run); explains on stderr; deterministic; MUTATES NOTHING — the census is driven with `--md`
# pointing at a scratch file so the canonical page is never written by this gate.
#
# Usage:
#   bash scripts/check_corpus_key_integrity.sh              # the doctrine
#   A6 RAW TWO-EDITION CENSUS CURRENT (SV-CORPUS-GRAD.58d) — docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.py
#     --check: the sv_2017 × sv_2023 verdict census of the RAW lane equals a fresh derivation. It records the sv_2017
#     manifest's digest, so every key re-derivation leaves it stale unless it is re-run AFTER the adjudicator; its own
#     `--check` said STALE at PGEN-SV-CORPUS-GRAD-0449's chain and no gate ran it, while IDENTITY-CARRIERS deferred the
#     mismatch to THIS script — which named the sv2023_lane/ directory for the parity tool and never opened the census
#     (SV-CORPUS-GRAD.58a). The raw dumps it joins are .gitignored: absent, the arm is NOT EVALUATED, loudly, never a pass.
#
#   bash scripts/check_corpus_key_integrity.sh --self-test  # prove every refusal fires
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"; cd "$ROOT" || exit 2

CENSUS="docs/tasks/artifacts/corpus_key_audit/key_contradiction_census.py"
ARTIFACT="docs/tasks/artifacts/corpus_key_audit/census.md"
PROV="docs/tasks/artifacts/corpus_key_audit/key_provenance_census.py"
PROV_ARTIFACT="docs/tasks/artifacts/corpus_key_audit/provenance.md"
PARITY="docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/production_parity.py"   # A5 (SV-CORPUS-GRAD.54)
PARITY_TSV="docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/parity.tsv"          # local outputs since PGEN-REPO-HYGIENE-0032:
LANE_TSV="docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.tsv"            # each tool writes its own when it is absent
PARITY_LAG_COMMIT="b9084e85c"   # the pair that lagged one pass (PGEN-SV-CORPUS-GRAD-0439): A5's end-to-end red control
LANE_CENSUS="docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.py"   # A6 (SV-CORPUS-GRAD.58d): the raw two-edition census
# REPO-HYGIENE.3 (2026-11-19): the two lane reports are inputs too (the census reads their identity rows), and local
# outputs of the corpus run since PGEN-REPO-HYGIENE-0008; absent, A6 is NOT EVALUATED like an absent dump, where the census
# used to crash on them (measured with the 15 re-derived files moved aside).
LANE_CENSUS_INPUTS="stimuli/sv/characterization/results.tsv stimuli/sv/characterization/results_sv2023.tsv stimuli/sv/characterization/positions.tsv stimuli/sv/characterization/positions_sv2023.tsv stimuli/sv/characterization/characterization.md stimuli/sv/characterization/characterization_sv2023.md"
MIN_ARMS=5        # the contradiction arm set at adoption
MIN_PROV_ARMS=16  # the provenance arm set at adoption
# ⛔ A CEILING, NOT A TARGET. The provenance classifier leaves 4 rows unmatched and prints all four
# verbatim. A RISE means the manifests gained a basis shape nobody has classified, so the published
# trust bound silently stopped covering the whole population — the one way this census can rot.
# A FALL is fine and is not rebaselined automatically: shrinking it is a deliberate edit here.
MAX_UNCLASSIFIED=4

say() { printf 'corpus-key-integrity: %s\n' "$1" >&2; }

# REPO-HYGIENE.3 (2026-11-19): the three adjudication manifests ARE the answer key this doctrine checks, and the raw
# lane's adjudicator writes every column of them on each run (stimuli/sv/adjudicate_external_corpus.py), so they are
# LOCAL OUTPUTS once their tracking is removed: a fresh checkout has no key to check. One reading, by the index:
#   key_inputs <arm label> <manifest>...   0 every manifest is here
#                                          1 one is absent while the index TRACKS it: a broken checkout, said, a breach
#                                          3 one is absent and not in the index: said NOT EVALUATED by name, never a pass
# HELD and SKIPPED record which arms judged something, so the closing line never claims an arm that read nothing.
M17="stimuli/sv/characterization/adjudication_manifest.tsv"
M05="stimuli/sv/characterization/adjudication_manifest_v2005.tsv"
M23="stimuli/sv/characterization/adjudication_manifest_sv2023.tsv"
HELD=""; SKIPPED=""; WRITTEN=""
# A PUBLISHED artifact of a census (A3's census.md, A4's provenance.md) is what that census writes: a local output once its
# tracking is removed. Absent and not in the index, it is WRITTEN from the run the arm has just made and the arm says so
# (nothing was compared, so nothing is claimed about a previous copy); absent while the index tracks it stays a breach.
#   publish_absent <arm> <artifact> <fresh copy>   0 written (said)   1 tracked and absent (said, a breach)
publish_absent() {
  local arm="$1" artifact="$2" fresh="$3"
  if key_tracked "$artifact"; then say "✗ ($arm) the published artifact is missing: $artifact"; return 1; fi
  mkdir -p "$(dirname "$artifact")" && cp "$fresh" "$artifact" || { say "✗ ($arm) could not write $artifact"; return 1; }
  say "  ($arm) $artifact was absent (a local output of its census): written from this run, not compared"
  WRITTEN="$WRITTEN $arm"
  return 0
}
# The index's answer, with a seam the self-test alone can use: KEY_TRACKED_FORCE is ASSIGNED here, so a value in the
# environment is overwritten and no caller can excuse an absent tracked key by exporting it.
KEY_TRACKED_FORCE=""
key_tracked() {
  case "$KEY_TRACKED_FORCE" in yes) return 0 ;; no) return 1 ;; esac
  python3 scripts/local_output.py is-tracked "$1"
}
key_inputs() {
  local label="$1" f local_absent="" tracked_absent=""; shift
  for f in "$@"; do
    [ -f "$f" ] && continue
    if key_tracked "$f"; then tracked_absent="$tracked_absent $f"; else local_absent="$local_absent $f"; fi
  done
  if [ -n "$tracked_absent" ]; then
    say "✗ ($label) the index tracks the answer key and the tree lacks it:$tracked_absent — a broken checkout"; return 1
  fi
  if [ -n "$local_absent" ]; then
    say "⚠️ NOT EVALUATED ($label) —$local_absent: the answer key is a local output this checkout does not have, so there"
    say "   is no key here to check. The raw lane's adjudicator writes it (stimuli/run_external_corpus.sh sv, sv2005, sv2023). NOT a pass."
    return 3
  fi
  return 0
}

# ---- verdict readers. Kept as pure functions of a SUMMARY LINE so the self-test can drive every
# refusal without fabricating a census. ⛔ Both REFUSE a line they cannot parse: a reader that
# treats an unrecognized line as "no findings" fails in the PASSING direction, which is the whole
# family of defect this lane exists to catch.
field() { printf '%s' "$2" | sed -n "s/.*[[:space:]]$1=\([0-9][0-9]*\).*/\1/p"; }

verdict_from_selftest() {  # <summary line> -> 0 holds / 1 breach
  local line="$1" arms failed
  arms="$(field arms "$line")"; failed="$(field failed "$line")"
  if [ -z "$arms" ] || [ -z "$failed" ]; then
    say "✗ (A1) the census self-test printed no parsable 'arms=N failed=M' summary:"
    say "       ${line:-<no output>}"
    return 1
  fi
  if [ "$failed" -ne 0 ]; then
    say "✗ (A1) the census self-test has $failed failing arm(s) — the instrument is not trustworthy,"
    say "       so its verdict about the key means nothing. Re-run: python3 $CENSUS --self-test"
    return 1
  fi
  if [ "$arms" -lt "$MIN_ARMS" ]; then
    say "✗ (A1) the census self-test runs $arms arm(s), below the $MIN_ARMS pinned at adoption."
    say "       A control set that shrank is coverage lost silently — restore the arm or move this"
    say "       floor deliberately in CORPUS-KEY-AUDIT.1(e)."
    return 1
  fi
  return 0
}

verdict_from_provenance() {  # <summary line> -> 0 holds / 1 breach
  local line="$1" rows unc clause
  rows="$(field rows "$line")"; unc="$(field unclassified "$line")"
  clause="$(field clause_cited "$line")"
  if [ -z "$rows" ] || [ -z "$unc" ] || [ -z "$clause" ]; then
    say "✗ (A4) the provenance census printed no parsable summary (rows= / clause_cited= /"
    say "       unclassified=): ${line:-<no output>}"
    return 1
  fi
  if [ "$rows" -eq 0 ]; then
    say "✗ (A4) the provenance census classified ZERO rows."
    return 1
  fi
  if [ "$unc" -gt "$MAX_UNCLASSIFIED" ]; then
    say "✗ (A4) $unc rows match no provenance rule, above the ceiling $MAX_UNCLASSIFIED."
    say "       The manifests gained a basis SHAPE nobody has classified, so the published trust"
    say "       bound no longer covers the whole population. ⛔ ENUMERATE the new shapes and extend"
    say "       the vocabulary — do NOT widen a rule until the number falls (that is how the first"
    say "       cut turned 623 tool-testimony rows into clause cites)."
    return 1
  fi
  say "  (A4) provenance classified over $rows rows ($clause clause-cited, $unc unmatched)"
  return 0
}

verdict_from_census() {  # <summary line> -> 0 holds / 1 breach
  local line="$1" contra integrity rows
  contra="$(field contradictory_classes "$line")"
  integrity="$(field key_integrity_findings "$line")"
  rows="$(field rows "$line")"
  if [ -z "$contra" ] || [ -z "$integrity" ] || [ -z "$rows" ]; then
    say "✗ (A2) the census printed no parsable summary (rows= / contradictory_classes= /"
    say "       key_integrity_findings=): ${line:-<no output>}"
    return 1
  fi
  if [ "$rows" -eq 0 ]; then
    say "✗ (A2) the census scanned ZERO keyed rows. A clean verdict over an empty population is not"
    say "       a clean key — it is an instrument that found nothing to look at."
    return 1
  fi
  local rc=0
  if [ "$contra" -ne 0 ]; then
    say "✗ (A2) $contra upstream message class(es) carry CONTRADICTORY expectations: two rows keyed"
    say "       from the same evidence disagree about must_accept vs must_reject. Adjudicate each"
    say "       against the LRM and route it to SV-CORPUS-GRAD with a clause cite — never relabel."
    rc=1
  fi
  if [ "$integrity" -ne 0 ]; then
    say "✗ (A2) $integrity row(s) quote evidence their own golden does not contain — the key"
    say "       contradicts itself. See the artifact's 'Key integrity' section."
    rc=1
  fi
  [ $rc -eq 0 ] && say "  (A2) key clean over $rows keyed rows (0 contradictions, 0 integrity findings)"
  return $rc
}

# A5: the parity agreement line. REFUSES an unparsable line, a zero-IDENTICAL derivation (a control that cannot
# fail), and any IDENTICAL row the sv_2023 manifest does not carry over.
verdict_from_parity() {
  local line="$1" ident carried owed notc missing
  ident="$(field identical "$line")"; carried="$(field carried_over "$line")"; owed="$(field owed_but_identical "$line")"
  notc="$(field not_carried "$line")"; missing="$(field missing_in_sv2023 "$line")"
  if [ -z "$ident" ] || [ -z "$carried" ] || [ -z "$owed" ] || [ -z "$notc" ] || [ -z "$missing" ]; then
    say "✗ (A5) the parity agreement printed no parsable summary (identical= / carried_over= / owed_but_identical= /"
    say "       not_carried= / missing_in_sv2023=): ${line:-<empty>}"; return 1
  fi
  if [ "$ident" -eq 0 ]; then
    say "✗ (A5) the parity derivation decided ZERO rows IDENTICAL — an agreement over an empty population is a control"
    say "       that cannot fail; the derivation lost its inputs (the sv_2017 manifest or the Annex A texts)"; return 1
  fi
  if [ "$notc" -ne 0 ] || [ "$missing" -ne 0 ] || [ "$owed" -ne 0 ] || [ "$carried" -ne "$ident" ]; then
    say "✗ (A5) $notc IDENTICAL row(s) the sv_2023 manifest does not carry over ($owed still read 're-read is owed',"
    say "       $missing absent from the manifest; $carried of $ident carried). The sv_2023 lane was adjudicated BEFORE the"
    say "       parity artifact learnt its citations — run the adjudicator again (adjudicate -> parity --write -> adjudicate)."
    return 1
  fi
  say "  (A5) parity agreement: $ident IDENTICAL rows, every one carried over in the sv_2023 manifest"
}

run_doctrine() {
  local rc=0 out line tmp
  HELD=""; SKIPPED=""; WRITTEN=""

  # ---- A1 INSTRUMENT ALIVE (corpus-independent; binds on every commit).
  [ -f "$CENSUS" ] || { say "✗ the census is missing: $CENSUS"; return 1; }
  out="$(python3 "$CENSUS" --self-test 2>&1)"
  line="$(printf '%s\n' "$out" | grep -E 'SELF-TEST: .*arms=' | tail -1)"
  verdict_from_selftest "$line" || { printf '%s\n' "$out" >&2; rc=1; }

  [ $rc -eq 0 ] && HELD="$HELD A1"

  # ---- A5 PARITY AGREEMENT (corpus-independent: the two manifests + the two in-repo Annex A texts). The parity
  # script prints BOTH its lines whatever the first says, so a stale artifact and a lagging manifest are named in one run.
  [ -f "$PARITY" ] || { say "✗ the parity derivation is missing: $PARITY"; return 1; }
  local key_rc=0
  key_inputs A5 "$M17" "$M23" || key_rc=$?
  if [ "$key_rc" -eq 1 ]; then rc=1
  elif [ "$key_rc" -eq 3 ]; then SKIPPED="$SKIPPED A5"
  else
    out="$(python3 "$PARITY" --check 2>&1)"; local parity_rc=$?
    if [ "$parity_rc" -eq 2 ]; then
      say "✗ (A5) the parity derivation REFUSED:"; printf '%s\n' "$out" >&2; rc=1
    else
      local a5=0 a5w
      a5w="$(printf '%s\n' "$out" | grep -E '^production-parity: WRITTEN - ' | tail -1)"
      if ! printf '%s\n' "$out" | grep -q '^production-parity: current'; then
        say "✗ (A5) parity.tsv / parity.md are NOT a fresh derivation — re-run: python3 $PARITY --write"; rc=1; a5=1
      fi
      line="$(printf '%s\n' "$out" | grep -E '^PARITY-MANIFEST-AGREEMENT: ' | tail -1)"
      verdict_from_parity "$line" || { printf '%s\n' "$out" | grep -E '^  STALE' | head -10 >&2; rc=1; a5=1; }
      [ "$a5" -eq 0 ] && HELD="$HELD A5"
      # the tool wrote an absent local table or page from its own derivation: the agreement was judged, that file was not compared
      if [ -n "$a5w" ]; then say "  (A5) ${a5w#production-parity: }"; WRITTEN="$WRITTEN A5"; fi
    fi
  fi

  # ---- A6 the RAW TWO-EDITION CENSUS is current (SV-CORPUS-GRAD.58d). Its raw dumps are .gitignored: absent, the arm
  # is NOT EVALUATED, loudly, never a pass.
  [ -f "$LANE_CENSUS" ] || { say "✗ the raw two-edition census is missing: $LANE_CENSUS"; return 1; }
  local lane_missing=0 lane_f
  for lane_f in $LANE_CENSUS_INPUTS; do [ -f "$lane_f" ] || lane_missing=1; done
  if [ "$lane_missing" -eq 1 ]; then
    say "⚠️ NOT EVALUATED (A6) — the raw lane dumps or lane reports are local outputs, absent here (run stimuli/run_external_corpus.sh sv under"
    say "   both profiles). This is a fresh clone, NOT a pass."
    SKIPPED="$SKIPPED A6"
  else
    out="$(python3 "$LANE_CENSUS" --check 2>&1)"; local lane_rc=$?
    line="$(printf '%s\n' "$out" | grep -E '^SV2023-LANE-CENSUS: ' | tail -1)"
    if [ "$lane_rc" -eq 2 ]; then say "✗ (A6) the raw two-edition census REFUSED:"; printf '%s\n' "$out" >&2; rc=1
    elif [ "$lane_rc" -eq 0 ] && [ -z "$line" ] && printf '%s\n' "$out" | grep -q '^sv2023-lane-census: NOT EVALUATED'; then
      say "⚠️ NOT EVALUATED (A6) — $(printf '%s\n' "$out" | grep '^sv2023-lane-census: NOT EVALUATED' | tail -1 | cut -c1-200)"
      SKIPPED="$SKIPPED A6"
    elif verdict_from_lane_census "$line"; then
      HELD="$HELD A6"
      local a6w; a6w="$(printf '%s\n' "$out" | grep -E '^sv2023-lane-census: WRITTEN — ' | tail -1)"
      if [ -n "$a6w" ]; then say "  (A6) ${a6w#sv2023-lane-census: }"; WRITTEN="$WRITTEN A6"; fi
    else rc=1; fi
  fi

  # ---- A2/A3 (corpus-dependent) and A4 read the sv_2017 and verilog_2005 manifests.
  key_rc=0
  key_inputs "A2/A3/A4" "$M17" "$M05" || key_rc=$?
  [ "$key_rc" -eq 1 ] && rc=1
  [ "$key_rc" -eq 3 ] && SKIPPED="$SKIPPED A2 A3 A4"

  # ---- A2/A3. The census REFUSES with exit 2 when the submodules are absent.
  # ⛔ Scratch is REPO-DERIVED, never $TMPDIR: project-owned data stays on the repository's own
  # volume, and rust/target/ is git-ignored (the same choice every other self-test here makes).
  mkdir -p rust/target || return 2
  if [ "$key_rc" -eq 0 ]; then
    tmp="$(mktemp "$ROOT/rust/target/corpus_key_census.XXXXXX")" || return 2
    out="$(python3 "$CENSUS" --md "$tmp" 2>&1)"; local census_rc=$?
    if [ "$census_rc" -eq 2 ]; then
      say "⚠️ NOT EVALUATED (A2/A3) — the vendored corpora are absent (git submodules), so the key"
      say "   cannot be measured. This is a fresh clone, NOT a pass. Populate them with:"
      say "   git submodule update --init --recursive"
      SKIPPED="$SKIPPED A2 A3"
    elif [ "$census_rc" -ne 0 ]; then
      say "✗ (A2) the census exited $census_rc:"; printf '%s\n' "$out" >&2; rc=1
    else
      line="$(printf '%s\n' "$out" | grep -E '^KEY-CONTRADICTION-CENSUS: ' | tail -1)"
      if verdict_from_census "$line"; then HELD="$HELD A2"; else rc=1; fi
      # ---- A3 the PUBLISHED artifact is what a fresh run produces. A derived file nobody re-derives
      # rots, and the rot is invisible precisely because the file looks authoritative.
      if [ ! -f "$ARTIFACT" ]; then
        publish_absent A3 "$ARTIFACT" "$tmp" || rc=1
      elif ! diff -q "$ARTIFACT" "$tmp" >/dev/null 2>&1; then
        say "✗ (A3) $ARTIFACT is NOT what the census produces today — it is stale or hand-edited."
        say "       Re-derive and commit it: python3 $CENSUS"
        diff -u "$ARTIFACT" "$tmp" 2>&1 | head -30 >&2
        rc=1
      else HELD="$HELD A3"; fi
    fi
    rm -f "$tmp"
  fi

  # ---- A4 the PROVENANCE census: the instrument is alive (its self-test, which reads no manifest and binds on every
  # checkout), the artifact is current, and the unmatched residual is under its ceiling. ⛔ Until 2026-11-19 a checkout
  # without the vendored corpora RETURNED above, before this arm: A4 reads the manifests, not the corpora, and it
  # ran on no such checkout while the closing line said "provenance residual within ceiling".
  [ -f "$PROV" ] || { say "✗ the provenance census is missing: $PROV"; return 1; }
  out="$(python3 "$PROV" --self-test 2>&1)"
  line="$(printf '%s\n' "$out" | grep -E 'SELF-TEST: .*arms=' | tail -1)"
  MIN_ARMS="$MIN_PROV_ARMS" verdict_from_selftest_prov "$line" || { printf '%s\n' "$out" >&2; rc=1; }

  if [ "$key_rc" -eq 0 ]; then
    local ptmp a4=0
    ptmp="$(mktemp "$ROOT/rust/target/corpus_key_prov.XXXXXX")" || return 2
    out="$(python3 "$PROV" --md "$ptmp" 2>&1)"; local prov_rc=$?
    if [ "$prov_rc" -eq 0 ]; then
      line="$(printf '%s\n' "$out" | grep -E '^KEY-PROVENANCE-CENSUS: ' | tail -1)"
      verdict_from_provenance "$line" || { rc=1; a4=1; }
      if [ ! -f "$PROV_ARTIFACT" ]; then
        publish_absent A4 "$PROV_ARTIFACT" "$ptmp" || { rc=1; a4=1; }
      elif ! diff -q "$PROV_ARTIFACT" "$ptmp" >/dev/null 2>&1; then
        say "✗ (A4) $PROV_ARTIFACT is NOT what the census produces today — stale or hand-edited."
        say "       Re-derive and commit it: python3 $PROV"
        diff -u "$PROV_ARTIFACT" "$ptmp" 2>&1 | head -20 >&2
        rc=1; a4=1
      fi
    else
      say "✗ (A4) the provenance census exited $prov_rc:"; printf '%s\n' "$out" >&2; rc=1; a4=1
    fi
    [ "$a4" -eq 0 ] && HELD="$HELD A4"
    rm -f "$ptmp"
  fi
  return $rc
}

# The provenance self-test has its own arm floor. A separate wrapper rather than a mutated global,
# because `MIN_ARMS=… verdict_from_selftest` only exports to a COMMAND, not to a shell function.
verdict_from_lane_census() {  # <summary line> -> 0 holds / 1 breach (A6, SV-CORPUS-GRAD.58d)
  local line="$1" rows breaches
  rows="$(field rows "$line")"; breaches="$(field population_breaches "$line")"
  if [ -z "$rows" ] || [ -z "$breaches" ] || ! printf '%s' "$line" | grep -q '^SV2023-LANE-CENSUS: '; then
    say "✗ (A6) the raw two-edition census printed no parsable summary (rows= / population_breaches= / (current)):"
    say "       ${line:-<none>}"; return 1
  fi
  if [ "$rows" -eq 0 ]; then
    say "✗ (A6) the raw two-edition census joined ZERO rows — a current verdict over an empty population is a control that cannot fail"; return 1
  fi
  if [ "$breaches" -ne 0 ]; then say "✗ (A6) the raw two-edition census reports $breaches population breach(es)"; return 1; fi
  if ! printf '%s' "$line" | grep -q ' (current)$'; then
    say "✗ (A6) sv2023_lane/census.md / .tsv are NOT a fresh derivation — the census records the sv_2017 manifest's digest and goes"
    say "       stale with every key re-derivation (SV-CORPUS-GRAD.58a); re-run AFTER the adjudicator: python3 $LANE_CENSUS"; return 1
  fi
  return 0
}

verdict_from_selftest_prov() {
  local line="$1" saved="$MIN_ARMS" rc
  MIN_ARMS="$MIN_PROV_ARMS"; verdict_from_selftest "$line"; rc=$?
  MIN_ARMS="$saved"; return $rc
}

self_test() {
  # GROUND TRUTH over trust: a guard nobody has seen refuse is indistinguishable from one that
  # cannot refuse. Every arm drives a real code path of this script.
  local pass=0 fail=0
  arm() { # arm <label> <expect-rc> <fn> <line>
    local label="$1" want="$2" fn="$3" line="$4" rc
    "$fn" "$line" >/dev/null 2>&1; rc=$?
    if [ "$rc" -eq "$want" ]; then printf '  ✅ %s (rc %d)\n' "$label" "$rc"; pass=$((pass+1))
    else printf '  ❌ %s: rc %d, wanted %d\n' "$label" "$rc" "$want"; fail=$((fail+1)); fi
  }
  printf 'corpus-key-integrity --self-test:\n'

  arm "A1 GREEN: a full, passing arm set" 0 verdict_from_selftest \
      "KEY-CONTRADICTION-CENSUS SELF-TEST: arms=$MIN_ARMS failed=0"
  arm "A1 RED: an arm is failing" 1 verdict_from_selftest \
      "KEY-CONTRADICTION-CENSUS SELF-TEST: arms=$MIN_ARMS failed=1"
  arm "A1 RED: the arm set SHRANK below the pinned floor" 1 verdict_from_selftest \
      "KEY-CONTRADICTION-CENSUS SELF-TEST: arms=$((MIN_ARMS-1)) failed=0"
  arm "A1 RED: zero arms reporting success is a control that cannot fail" 1 verdict_from_selftest \
      "KEY-CONTRADICTION-CENSUS SELF-TEST: arms=0 failed=0"
  arm "A1 RED: an unparsable summary REFUSES, never passes" 1 verdict_from_selftest ""

  arm "A2 GREEN: clean key over a real population" 0 verdict_from_census \
      "KEY-CONTRADICTION-CENSUS: rows=499 messages=176 contradictory_classes=0 (naive=2) key_integrity_findings=0"
  arm "A2 RED: a contradictory message class" 1 verdict_from_census \
      "KEY-CONTRADICTION-CENSUS: rows=499 messages=176 contradictory_classes=2 (naive=2) key_integrity_findings=0"
  arm "A2 RED: a basis quoting evidence its golden lacks" 1 verdict_from_census \
      "KEY-CONTRADICTION-CENSUS: rows=499 messages=176 contradictory_classes=0 (naive=2) key_integrity_findings=3"
  arm "A2 RED: a clean verdict over ZERO rows is not a clean key" 1 verdict_from_census \
      "KEY-CONTRADICTION-CENSUS: rows=0 messages=0 contradictory_classes=0 (naive=0) key_integrity_findings=0"
  arm "A2 RED: an unparsable summary REFUSES, never passes" 1 verdict_from_census \
      "KEY-CONTRADICTION-CENSUS: everything is fine"

  arm "A4 GREEN: provenance classified with the residual at its ceiling" 0 verdict_from_provenance \
      "KEY-PROVENANCE-CENSUS: rows=10090 clause_cited=627 tool_testimony=2287 suite_convention=7172 unclassified=$MAX_UNCLASSIFIED trust_bound=9463/10090"
  arm "A4 RED: an unmatched basis SHAPE appeared (residual above the ceiling)" 1 verdict_from_provenance \
      "KEY-PROVENANCE-CENSUS: rows=10090 clause_cited=627 tool_testimony=2287 suite_convention=7172 unclassified=$((MAX_UNCLASSIFIED+1)) trust_bound=9463/10090"
  arm "A4 RED: zero rows classified" 1 verdict_from_provenance \
      "KEY-PROVENANCE-CENSUS: rows=0 clause_cited=0 tool_testimony=0 suite_convention=0 unclassified=0 trust_bound=0/0"
  arm "A4 RED: an unparsable summary REFUSES, never passes" 1 verdict_from_provenance \
      "KEY-PROVENANCE-CENSUS: all good"

  arm "A5 GREEN: every IDENTICAL row carried over" 0 verdict_from_parity \
      "PARITY-MANIFEST-AGREEMENT: identical=97 carried_over=97 owed_but_identical=0 not_carried=0 missing_in_sv2023=0 OK"
  arm "A5 RED: three IDENTICAL rows still read re-read-is-owed (the -0439 shape)" 1 verdict_from_parity \
      "PARITY-MANIFEST-AGREEMENT: identical=97 carried_over=94 owed_but_identical=3 not_carried=3 missing_in_sv2023=0 STALE"
  arm "A5 RED: a row the sv_2023 manifest lacks" 1 verdict_from_parity \
      "PARITY-MANIFEST-AGREEMENT: identical=97 carried_over=96 owed_but_identical=0 not_carried=0 missing_in_sv2023=1 STALE"
  arm "A5 RED: zero IDENTICAL rows is a control that cannot fail" 1 verdict_from_parity \
      "PARITY-MANIFEST-AGREEMENT: identical=0 carried_over=0 owed_but_identical=0 not_carried=0 missing_in_sv2023=0 OK"
  arm "A5 RED: an unparsable summary REFUSES, never passes" 1 verdict_from_parity \
      "PARITY-MANIFEST-AGREEMENT: fine"

  arm "A6 GREEN: the raw two-edition census current over a real population" 0 verdict_from_lane_census \
      "SV2023-LANE-CENSUS: rows=16336 both_pass=10022 both_nonpass=6288 2023_only_pass=26 2017_only_pass=0 population_breaches=0 (current)"
  arm "A6 RED: the census is STALE (the headline without its (current) suffix — the .58a shape)" 1 verdict_from_lane_census \
      "SV2023-LANE-CENSUS: rows=16336 both_pass=10022 both_nonpass=6288 2023_only_pass=26 2017_only_pass=0 population_breaches=0"
  arm "A6 RED: a population breach" 1 verdict_from_lane_census \
      "SV2023-LANE-CENSUS: rows=16336 both_pass=10022 both_nonpass=6288 2023_only_pass=26 2017_only_pass=0 population_breaches=1 (current)"
  arm "A6 RED: zero rows is a control that cannot fail" 1 verdict_from_lane_census \
      "SV2023-LANE-CENSUS: rows=0 both_pass=0 both_nonpass=0 2023_only_pass=0 2017_only_pass=0 population_breaches=0 (current)"
  arm "A6 RED: an unparsable summary REFUSES, never passes" 1 verdict_from_lane_census "SV2023-LANE-CENSUS: fine"

  # A5 end-to-end: the pair that lagged at PGEN-SV-CORPUS-GRAD-0439, replayed from git history through the real
  # derivation — the three rows the artifact decides IDENTICAL while the manifest still reads owed.
  local pdir prc pline
  pdir="$(mktemp -d "$ROOT/rust/target/corpus_key_parity.XXXXXX")" || return 2
  if git show "$PARITY_LAG_COMMIT:stimuli/sv/characterization/adjudication_manifest.tsv" > "$pdir/m17.tsv" 2>/dev/null \
     && git show "$PARITY_LAG_COMMIT:stimuli/sv/characterization/adjudication_manifest_sv2023.tsv" > "$pdir/m23.tsv" 2>/dev/null; then
    pline="$(PGEN_PARITY_MANIFEST="$pdir/m17.tsv" PGEN_PARITY_SV2023_MANIFEST="$pdir/m23.tsv" python3 "$PARITY" --check 2>/dev/null | grep -E '^PARITY-MANIFEST-AGREEMENT: ' | tail -1)"
    PGEN_PARITY_MANIFEST="$pdir/m17.tsv" PGEN_PARITY_SV2023_MANIFEST="$pdir/m23.tsv" python3 "$PARITY" --check >/dev/null 2>&1; prc=$?
    if [ "$prc" -eq 1 ] && printf '%s' "$pline" | grep -q ' owed_but_identical=3 not_carried=3 missing_in_sv2023=0 STALE$'; then
      printf '  ✅ A5 RED end-to-end: the -0439 pair replayed from git reads rc 1, %s\n' "$pline"; pass=$((pass+1))
    else
      printf '  ❌ A5 end-to-end: the -0439 pair scored rc %d, line: %s\n' "$prc" "${pline:-<none>}"; fail=$((fail+1))
    fi
  else
    printf '  ⚠️ A5 end-to-end SKIPPED — %s is not in this clone\x27s history (a shallow clone). Not a pass.\n' "$PARITY_LAG_COMMIT"
  fi
  rm -rf "$pdir"

  # A3 end-to-end: a corrupted published artifact must be caught by the real doctrine path.
  local rc saved
  mkdir -p rust/target || return 2
  saved="$(mktemp "$ROOT/rust/target/census_artifact.XXXXXX")"
  if [ -f "$ARTIFACT" ]; then
    cp "$ARTIFACT" "$saved"
    printf '\nHAND-EDITED LINE THAT NO RUN PRODUCES\n' >> "$ARTIFACT"
    run_doctrine >/dev/null 2>&1; rc=$?
    cp "$saved" "$ARTIFACT"
    if [ "$rc" -eq 1 ]; then printf '  ✅ A3 RED: a hand-edited published artifact is caught (rc 1)\n'; pass=$((pass+1))
    else printf '  ❌ A3: a hand-edited artifact scored rc %d, wanted 1\n' "$rc"; fail=$((fail+1)); fi
    run_doctrine >/dev/null 2>&1; rc=$?
    if [ "$rc" -eq 0 ]; then printf '  ✅ A3 GREEN: the restored artifact passes end-to-end (rc 0)\n'; pass=$((pass+1))
    else printf '  ❌ A3: the restored artifact scored rc %d, wanted 0\n' "$rc"; fail=$((fail+1)); fi
  else
    printf '  ⚠️ A3 arms SKIPPED — %s absent (corpora not populated). Not a pass.\n' "$ARTIFACT"
  fi
  rm -f "$saved"

  # A6 end-to-end: a hand-edited raw two-edition census must be caught by the real doctrine path (the .58a shape:
  # the artifact sat stale behind a deferral and no gate ran its --check).
  local lsaved LANE_MD="docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.md"
  if [ -f "$LANE_MD" ] && [ -f stimuli/sv/characterization/results.tsv ] && [ -f stimuli/sv/characterization/results_sv2023.tsv ]; then
    lsaved="$(mktemp "$ROOT/rust/target/lane_census_artifact.XXXXXX")"; cp "$LANE_MD" "$lsaved"
    printf '\nHAND-EDITED LINE THAT NO RUN PRODUCES\n' >> "$LANE_MD"
    run_doctrine >/dev/null 2>&1; rc=$?
    cp "$lsaved" "$LANE_MD"; rm -f "$lsaved"
    if [ "$rc" -eq 1 ]; then printf '  ✅ A6 RED end-to-end: a hand-edited raw two-edition census is caught (rc 1)\n'; pass=$((pass+1))
    else printf '  ❌ A6 end-to-end: a hand-edited raw two-edition census scored rc %d, wanted 1\n' "$rc"; fail=$((fail+1)); fi
  else
    printf '  ⚠️ A6 end-to-end SKIPPED — the raw dumps or the census artifact are absent. Not a pass.\n'
  fi

  # REPO-HYGIENE.3 (2026-11-19): the manifests are the answer key and a local output of the raw lane's run. key_inputs
  # reads the index: three arms on its three verdicts (the absent path is one no checkout has), then one end to end on
  # the real doctrine path, which reads the verdict the index gives TODAY, so it holds before and after the manifests'
  # tracking is removed.
  local krc
  key_inputs "selftest" "$CENSUS" >/dev/null 2>&1; krc=$?
  if [ "$krc" -eq 0 ]; then printf '  ✅ KEY: every input present reads 0\n'; pass=$((pass+1)); else printf '  ❌ KEY: a present input read %d, wanted 0\n' "$krc"; fail=$((fail+1)); fi
  KEY_TRACKED_FORCE=yes; key_inputs "selftest" "rust/target/no_such_manifest.tsv" >/dev/null 2>&1; krc=$?; KEY_TRACKED_FORCE=""
  if [ "$krc" -eq 1 ]; then printf '  ✅ KEY RED: an absent manifest the index tracks is a breach (rc 1)\n'; pass=$((pass+1)); else printf '  ❌ KEY: an absent tracked manifest read %d, wanted 1\n' "$krc"; fail=$((fail+1)); fi
  key_inputs "selftest" "rust/target/no_such_manifest.tsv" >/dev/null 2>&1; krc=$?
  if [ "$krc" -eq 3 ]; then printf '  ✅ KEY: an absent manifest the index does not hold is NOT EVALUATED (rc 3), never 0\n'; pass=$((pass+1)); else printf '  ❌ KEY: an absent local manifest read %d, wanted 3\n' "$krc"; fail=$((fail+1)); fi
  if [ -f "$M17" ]; then
    local kout
    mv "$M17" "$M17.selftest.gone"
    kout="$(bash "$ROOT/scripts/check_corpus_key_integrity.sh" 2>&1)"; krc=$?   # the whole gate, closing line included
    mv "$M17.selftest.gone" "$M17"
    if python3 scripts/local_output.py is-tracked "$M17"; then
      if [ "$krc" -eq 1 ] && printf '%s' "$kout" | grep -q 'the index tracks the answer key and the tree lacks it'; then
        printf '  ✅ KEY RED end-to-end: the sv_2017 manifest tracked and absent is refused (rc 1)\n'; pass=$((pass+1))
      else printf '  ❌ KEY end-to-end: a tracked, absent manifest scored rc %d\n' "$krc"; fail=$((fail+1)); fi
    else
      if [ "$krc" -eq 0 ] && printf '%s' "$kout" | grep -q 'NOT EVALUATED (A2/A3/A4)' \
         && printf '%s' "$kout" | grep -q '^corpus-key-integrity: OK for what was evaluated — held: A1; NOT EVALUATED: A5 A6 A2 A3 A4 '; then
        printf '  ✅ KEY end-to-end: the sv_2017 manifest absent and local leaves A2 to A6 NOT EVALUATED by name, A1 held, and the closing line says so (rc 0)\n'; pass=$((pass+1))
      else printf '  ❌ KEY end-to-end: an absent local manifest scored rc %d; closing line: %s\n' "$krc" "$(printf '%s' "$kout" | tail -1 | cut -c1-160)"; fail=$((fail+1)); fi
    fi
  else
    printf '  ⚠️ KEY end-to-end SKIPPED — %s is absent here. Not a pass.\n' "$M17"
  fi

  # A published census page that is absent: written when it is a local output, a breach when the index tracks it. One arm
  # reads the index's answer, so it holds before and after the page's tracking is removed.
  if [ -f "$ARTIFACT" ] && [ -f "$M17" ] && [ -f "$M05" ]; then
    local pkeep pout prc
    pkeep="$(mktemp "$ROOT/rust/target/census_artifact_absent.XXXXXX")"; cp "$ARTIFACT" "$pkeep"; rm -f "$ARTIFACT"
    pout="$(bash "$ROOT/scripts/check_corpus_key_integrity.sh" 2>&1)"; prc=$?
    if python3 scripts/local_output.py is-tracked "$ARTIFACT"; then
      if [ "$prc" -eq 1 ] && printf '%s' "$pout" | grep -q '(A3) the published artifact is missing' && [ ! -e "$ARTIFACT" ]; then
        printf '  ✅ A3 RED: a published census page the index tracks and the tree lacks is a breach, and nothing is written (rc 1)\n'; pass=$((pass+1))
      else printf '  ❌ A3: a tracked, absent census page scored rc %d\n' "$prc"; fail=$((fail+1)); fi
    else
      if [ "$prc" -eq 0 ] && cmp -s "$ARTIFACT" "$pkeep" && printf '%s' "$pout" | grep -q '(A3) .* was absent (a local output of its census): written' \
         && printf '%s' "$pout" | grep -q 'WRITTEN, were absent and are not compared: A3;'; then
        printf '  ✅ A3: an absent local census page is written from the run, equal to the original, and the closing line says so (rc 0)\n'; pass=$((pass+1))
      else printf '  ❌ A3: an absent local census page scored rc %d; closing line: %s\n' "$prc" "$(printf '%s' "$pout" | tail -1 | cut -c1-150)"; fail=$((fail+1)); fi
    fi
    cp "$pkeep" "$ARTIFACT"; rm -f "$pkeep"
  else
    printf '  ⚠️ A3 absent-page arm SKIPPED — the page or the manifests are absent here. Not a pass.\n'
  fi

  # The NOT EVALUATED branch rests on the census REFUSING with exit 2 when the corpora are absent.
  # ⛔ That claim is exercised, not assumed: a submodule-less clone is simulated by relocating a COPY
  # of the census so its own `parents[4]` repo-root walk lands somewhere with no vendored corpus.
  # Otherwise the fresh-clone path would be the one branch of this gate nobody has ever seen run.
  local fake
  fake="$(mktemp -d "$ROOT/rust/target/corpus_key_norepo.XXXXXX")" || return 2
  mkdir -p "$fake/a/b/c/d" && cp "$CENSUS" "$fake/a/b/c/d/census.py"
  python3 "$fake/a/b/c/d/census.py" --md "$fake/out.md" >/dev/null 2>&1; rc=$?
  # and on that same corpus-less census the real doctrine path must still run A4, which reads the manifests and not
  # the corpora: until 2026-11-19 it returned before A4 and the closing line claimed the provenance residual anyway.
  local a4out="" a4rc=0 real_census="$CENSUS"
  if [ -f "$M17" ] && [ -f "$M05" ]; then
    CENSUS="$fake/a/b/c/d/census.py"
    a4out="$(run_doctrine 2>&1)"; a4rc=$?
    CENSUS="$real_census"
    if [ "$a4rc" -eq 0 ] && printf '%s' "$a4out" | grep -q 'NOT EVALUATED (A2/A3) — the vendored corpora are absent' \
       && printf '%s' "$a4out" | grep -q '(A4) provenance classified over'; then
      printf '  ✅ A4 without the corpora: A2/A3 are NOT EVALUATED and A4 still judges the manifests (rc 0)\n'; pass=$((pass+1))
    else printf '  ❌ A4 without the corpora: rc %d, and A4 %s\n' "$a4rc" "$(printf '%s' "$a4out" | grep -q '(A4) provenance classified over' && echo ran || echo 'did not run')"; fail=$((fail+1)); fi
  else
    printf '  ⚠️ A4-without-the-corpora SKIPPED — the manifests are absent here. Not a pass.\n'
  fi
  rm -rf "$fake"
  if [ "$rc" -eq 2 ]; then
    printf '  ✅ REFUSAL: the census exits 2 with no vendored corpus (the NOT EVALUATED branch)\n'
    pass=$((pass+1))
  else
    printf '  ❌ REFUSAL: a corpus-less census exited %d, wanted 2 — the fresh-clone branch would\n' "$rc"
    printf '     read as a PASS instead of NOT EVALUATED\n'; fail=$((fail+1))
  fi

  # REPO-HYGIENE.3 (-0032): the sv2023 lane's two tables are local outputs their tools write. One arm each on the real
  # doctrine path, reading the index's answer, so it holds before and after their tracking is removed: tracked and
  # absent is a breach and nothing is written; local and absent is written equal to the original, and said.
  local larm lt lkeep lout lrc lf linputs
  for larm in "A5:$PARITY_TSV" "A6:$LANE_TSV"; do
    lt="${larm#*:}"; larm="${larm%%:*}"; linputs=1
    [ -f "$lt" ] && [ -f "$M17" ] && [ -f "$M23" ] || linputs=0
    if [ "$larm" = A6 ]; then for lf in $LANE_CENSUS_INPUTS; do [ -f "$lf" ] || linputs=0; done; fi
    if [ "$linputs" -eq 1 ]; then
      lkeep="$(mktemp "$ROOT/rust/target/lane_table_absent.XXXXXX")"; cp "$lt" "$lkeep"; rm -f "$lt"
      lout="$(bash "$ROOT/scripts/check_corpus_key_integrity.sh" 2>&1)"; lrc=$?
      if python3 scripts/local_output.py is-tracked "$lt"; then
        if [ "$lrc" -eq 1 ] && printf '%s' "$lout" | grep -q "($larm) .*NOT a fresh derivation" && [ ! -e "$lt" ]; then
          printf '  ✅ %s RED: its table tracked and absent is a breach, and nothing is written (rc 1)\n' "$larm"; pass=$((pass+1))
        else printf '  ❌ %s: a tracked, absent table scored rc %d\n' "$larm" "$lrc"; fail=$((fail+1)); fi
      else
        if [ "$lrc" -eq 0 ] && cmp -s "$lt" "$lkeep" && printf '%s' "$lout" | grep -q "($larm) WRITTEN" \
           && printf '%s' "$lout" | grep -Eq "WRITTEN, were absent and are not compared:[ A-Z0-9]* $larm[ ;]"; then
          printf '  ✅ %s: its absent local table is written by its tool, equal to the original, and the closing line says so (rc 0)\n' "$larm"; pass=$((pass+1))
        else printf '  ❌ %s: an absent local table scored rc %d; closing line: %s\n' "$larm" "$lrc" "$(printf '%s' "$lout" | tail -1 | cut -c1-150)"; fail=$((fail+1)); fi
      fi
      cp "$lkeep" "$lt"; rm -f "$lkeep"
    else
      printf '  ⚠️ %s absent-table arm SKIPPED — the table or its inputs are absent here. Not a pass.\n' "$larm"
    fi
  done
  # ...and never under an overridden manifest: the A5 end-to-end arm above replays manifests from history through the
  # same `--check`, and a table written from those would be read by the adjudicator as today's.
  if [ -f "$PARITY_TSV" ] && [ -f "$M17" ] && [ -f "$M23" ]; then
    lkeep="$(mktemp "$ROOT/rust/target/lane_table_absent.XXXXXX")"; cp "$PARITY_TSV" "$lkeep"; rm -f "$PARITY_TSV"
    PGEN_PARITY_MANIFEST="$M17" python3 "$PARITY" --check >/dev/null 2>&1; lrc=$?
    if [ "$lrc" -eq 1 ] && [ ! -e "$PARITY_TSV" ]; then
      printf '  ✅ A5: under an overridden manifest an absent table is NOT written, and the check reads STALE (rc 1)\n'; pass=$((pass+1))
    else printf '  ❌ A5: under an overridden manifest an absent table scored rc %d and %s\n' "$lrc" "$([ -e "$PARITY_TSV" ] && echo 'WAS WRITTEN' || echo 'was not written')"; fail=$((fail+1)); fi
    cp "$lkeep" "$PARITY_TSV"; rm -f "$lkeep"
  else
    printf '  ⚠️ A5 overridden-manifest arm SKIPPED — the table or the manifests are absent here. Not a pass.\n'
  fi

  printf 'corpus-key-integrity: self-test %d passed, %d failed\n' "$pass" "$fail"
  [ "$fail" -eq 0 ]
}

case "${1:-}" in
  --self-test) self_test; exit $? ;;
  "") run_doctrine || exit 1
      # The closing line names the arms that JUDGED something and the arms that read nothing. A1 = both instruments
      # alive, A2 = key clean, A3/A4 = each published artifact current (A4: residual within its ceiling), A5 = the
      # sv_2023 carry-over agrees with the parity artifact, A6 = the raw two-edition census current.
      if [ -n "$SKIPPED" ] || [ -n "$WRITTEN" ]; then
        echo "corpus-key-integrity: OK for what was evaluated — held:${HELD:- none};${WRITTEN:+ WRITTEN, were absent and are not compared:$WRITTEN;} NOT EVALUATED:${SKIPPED:- none} (each named above with its reason; not a pass for those)"
        exit 0
      fi
      echo "corpus-key-integrity: OK (both censuses self-test alive; key clean; provenance residual within ceiling; both published artifacts current; the sv_2023 carry-over agrees with the parity artifact; the raw two-edition census current)"
      exit 0 ;;
  *)  say "unknown argument: $1"; exit 2 ;;
esac
