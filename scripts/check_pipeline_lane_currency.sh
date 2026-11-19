#!/usr/bin/env bash
# scripts/check_pipeline_lane_currency.sh
#
# DOCTRINE `PIPELINE-LANE-CURRENCY` (structural, derive-and-diff) — SVPP-EXPANSION.4b.
#
#   The preprocess→parse lane's published numbers are a RENDER of two dumps under a DERIVED context;
#   a copy of any of the three that nobody re-derives is a number about a tree that no longer exists.
#
# WHY A DOCTRINE. `stimuli/sv/characterization/pipeline_characterization.md` is the PUBLISHED claim (a local output since REPO-HYGIENE.3) of
# what the SystemVerilog front end recognises once macros are expanded — the release reading the
# raw lane cannot give (SVPP-EXPANSION.4: 4 157 UVM + OpenTitan rows carry NO verdict in the raw
# answer key). It is produced by `stimuli/sv/pipeline_vs_raw.py` from the lane's dump and the raw
# lane's dump, under the include context `stimuli/sv/pipeline_context.tsv` (+ the per-file rows of
# `pipeline_context_files.tsv`, + the per-file DEFINES of `pipeline_context_defines.tsv` that a file's
# own driver passes — SVPP-EXPANSION.4c.1, + the per-file UNIT PREDECESSORS of `pipeline_context_units.tsv`
# that a file's own harness compiles first — .4c.2, + the include FRAGMENTS of `pipeline_context_fragments.tsv` read as their
# includer compiles them — .4c.6) that `stimuli/sv/pipeline_context.py` DERIVES from the corpus,
# and after the LIBRARY PASS (.6d.1: the design suites' packages parsed in dependency order, exporting their
# facts; its per-package dump `pipeline_library.tsv` and the unit-membership dump `pipeline_library_members.tsv`
# (.6d.2) are summarised in the report and read by the re-adjudication, .gitignored like the lane's). Three
# things can rot independently: the context (a vendored suite gains a header directory and the
# canonical table is not re-derived), the report (a lane re-run whose numbers nobody published), and
# the identity block (already `IDENTITY-CARRIERS`' business — this doctrine does NOT re-check it).
#
# WHAT IT ASSERTS, six arms, each blind to what the others see:
#   (1) CONTEXT — `pipeline_context.py --check`: all five tracked context tables equal a fresh derivation
#       from the tree. Always evaluable (the corpus submodules being absent is itself reported by
#       the tool, per suite, as NOT EVALUATED). HARD on drift.
#   (3) READJUDICATION — `pipeline_readjudication.py --check` (SVPP-EXPANSION.6a): the tracked
#       re-adjudication report + per-row table (the deferred population re-read under the pipeline)
#       equal a fresh render; the same NOT EVALUATED / REFUSED handling as arm (2).
#   (4) REJECTS-OWN-FILE CENSUS — `docs/tasks/artifacts/sv_corpus_grad/rejects_own_file_census/census.py --check`
#       (SVPP-EXPANSION.6e): the tracked census of the rows the parser rejects in their own file was derived
#       from THIS re-adjudication table and THESE dumps — its identity block re-hashes (the re-expansion
#       itself is `--check --full`, run by the lane chain, not here: 20 s of ast_pipeline is not a hook's
#       budget); an absent dump is NOT EVALUATED; a moved input is DRIFT.
#   (2) REPORT — `pipeline_vs_raw.py --check`: the tracked report equals a fresh render of the two
#       dumps on this tree, the `parse binary` digest row and the `Measured at HEAD` line masked (a
#       rebuilt probe and the commit the render ran on are provenance, not staleness — the same
#       reading IDENTITY-CARRIERS gives that label; without the HEAD mask the published report was DRIFT
#       on every commit after the one that published it — SVPP-EXPANSION.5(g)(h)). The dumps are .gitignored,
#       so where either is absent the arm reports NOT EVALUATED, loudly, and passes — a clone that
#       has not run the lanes has nothing to compare, and saying so is the honest verdict.
#   (5) TWO-EDITION CENSUS and (6) TOLERANT CENSUS — `docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py
#       --check` and `… --other sv_2023_tolerant --check` (SV-CORPUS-GRAD.58b): the tracked per-file census of the
#       sv_2017 × sv_2023 readings, and of the sv_2023 × sv_2023_tolerant readings, equal a fresh derivation from the
#       dumps, the re-adjudication table and the sv_2023 answer key they join (rc 1 STALE on drift; an absent dump is
#       NOT EVALUATED, loudly). Adopted because both censuses sat THREE answer-key re-derivations stale at HEAD
#       (PGEN-SV-CORPUS-GRAD-0444 … -0446) with their `expected` column still reading the pre-.57 key — found by
#       SVPP-EXPANSION.4c.3's chain, which re-derived them; IDENTITY-CARRIERS had seen the key row's mismatch and
#       deferred it by BASENAME to an oracle that judges a different `census.md` (routed as .58c). A producer with a
#       `--check` that no gate runs is decoration.
#
# HONEST LIMIT: arm (2) proves the report is the render of the dumps ON DISK; whether those dumps
# were produced by the probe the identity block names is IDENTITY-CARRIERS' (the `parse binary`
# row) and, for the raw dump, CORPUS-CENSUS-CURRENCY's question. The three compose; none re-derives
# another's number.
#
# Exit codes (the §4 contract): 0 holds (incl. NOT EVALUATED, which is printed), 1 breach, 2 refuse
# (a tool missing). `--self-test` drives eight arms — a GREEN control on the real tree, a RED context
# mutation, a RED report mutation, the absent-dump NOT EVALUATED path, a RED re-adjudication edit, a moved
# input only arm (4) sees, and a RED verdict-cell edit in each profile census that only arm (5) / arm (6)
# sees — each on a COPY, restoring every file it touches; a miss exits 7.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
TAG="PIPELINE-LANE-CURRENCY"
CTX_TOOL=stimuli/sv/pipeline_context.py
REPORT_TOOL=stimuli/sv/pipeline_vs_raw.py
READJ_TOOL=stimuli/sv/pipeline_readjudication.py   # SVPP-EXPANSION.6a: the deferred population re-read (arm 3)
CENSUS_TOOL=docs/tasks/artifacts/sv_corpus_grad/rejects_own_file_census/census.py   # SVPP-EXPANSION.6e (arm 4)
PROFILE_CENSUS_TOOL=docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py   # SV-CORPUS-GRAD.58b (arms 5, 6)
[ -f "$CTX_TOOL" ] && [ -f "$REPORT_TOOL" ] && [ -f "$READJ_TOOL" ] && [ -f "$CENSUS_TOOL" ] && [ -f "$PROFILE_CENSUS_TOOL" ] || { echo "$TAG: REFUSE — $CTX_TOOL, $REPORT_TOOL, $READJ_TOOL, $CENSUS_TOOL or $PROFILE_CENSUS_TOOL is missing" >&2; exit 2; }

run_arms() {
  local rc=0 out
  # the tool's VERDICT line (DRIFT or REFUSED), not its last line: the per-suite lines and the derivation's notes go to
  # stdout and the verdict to stderr, so the last line of the two streams joined was a note about one include
  # (measured 2026-11-19: the failure read "fragment …: a tie, not applied" and never said DRIFT)
  out="$(python3 "$CTX_TOOL" --check 2>&1)" || { v="$(printf '%s' "$out" | grep -E '^PIPELINE-CONTEXT: (DRIFT|REFUSED)' | tail -1)"; echo "$TAG: ✗ (1) CONTEXT — ${v:-$(printf '%s' "$out" | tail -1)}" >&2; rc=1; }
  [ $rc -eq 0 ] && echo "$TAG: (1) CONTEXT — $(printf '%s' "$out" | grep -E '^PIPELINE-CONTEXT: (OK|DRIFT|NOT EVALUATED)' | tail -1 | cut -c1-160)"
  out="$(python3 "$REPORT_TOOL" --check 2>&1)"; local r2=$?
  if [ $r2 -ne 0 ]; then echo "$TAG: ✗ (2) REPORT — $(printf '%s' "$out" | grep -E 'DRIFT|REFUSED' | tail -1 | cut -c1-200)" >&2; rc=1
  else echo "$TAG: (2) REPORT — $(printf '%s' "$out" | grep -E '^PIPELINE-VS-RAW: (OK|NOT EVALUATED)' | tail -1 | cut -c1-160)"; fi
  # arm (3) — SVPP-EXPANSION.6a: the canonical re-adjudication report + per-row table equal a fresh render
  out="$(python3 "$READJ_TOOL" --check 2>&1)"; local r3=$?
  if [ $r3 -ne 0 ]; then echo "$TAG: ✗ (3) READJUDICATION — $(printf '%s' "$out" | grep -E 'DRIFT|REFUSED' | tail -1 | cut -c1-200)" >&2; rc=1
  else echo "$TAG: (3) READJUDICATION — $(printf '%s' "$out" | grep -E '^PIPELINE-READJUDICATION: (OK|NOT EVALUATED)' | tail -1 | cut -c1-160)"; fi
  # arm (4) — SVPP-EXPANSION.6e: the rejects-own-file census's identity names the table and dumps on disk
  out="$(python3 "$CENSUS_TOOL" --check 2>&1)"; local r4=$?
  if [ $r4 -ne 0 ]; then echo "$TAG: ✗ (4) REJECTS-OWN-FILE CENSUS — $(printf '%s' "$out" | grep -E 'DRIFT|REFUSED|no tracked' | tail -1 | cut -c1-200)" >&2; rc=1
  else echo "$TAG: (4) REJECTS-OWN-FILE CENSUS — $(printf '%s' "$out" | grep -E '^REJECTS-OWN-FILE-CENSUS: (OK|NOT EVALUATED)' | tail -1 | cut -c1-160)"; fi
  # arms (5), (6) — SV-CORPUS-GRAD.58b: each profile census equals a fresh derivation from the dumps, the
  # re-adjudication table and the sv_2023 answer key it joins (the producer's own derive-and-diff)
  out="$(python3 "$PROFILE_CENSUS_TOOL" --check 2>&1)"; local r5=$?
  if [ $r5 -ne 0 ]; then echo "$TAG: ✗ (5) TWO-EDITION CENSUS — $(printf '%s' "$out" | grep -E 'STALE|REFUSED' | tail -1 | cut -c1-200)" >&2; rc=1
  else echo "$TAG: (5) TWO-EDITION CENSUS — $(printf '%s\n' "$out" | sed -n -E 's/^[^:]*: WRITTEN — (.*) was absent \(a local output\).*/\1 WRITTEN (absent, a local output; not compared); /p' | tail -1)$(printf '%s' "$out" | grep -E '^PIPELINE-SV2023-CENSUS: ' | tail -1 | cut -c1-160)"; fi
  out="$(python3 "$PROFILE_CENSUS_TOOL" --other sv_2023_tolerant --check 2>&1)"; local r6=$?
  if [ $r6 -ne 0 ]; then echo "$TAG: ✗ (6) TOLERANT CENSUS — $(printf '%s' "$out" | grep -E 'STALE|REFUSED' | tail -1 | cut -c1-200)" >&2; rc=1
  else echo "$TAG: (6) TOLERANT CENSUS — $(printf '%s\n' "$out" | sed -n -E 's/^[^:]*: WRITTEN — (.*) was absent \(a local output\).*/\1 WRITTEN (absent, a local output; not compared); /p' | tail -1)$(printf '%s' "$out" | grep -E '^PIPELINE-TOLERANT-CENSUS: ' | tail -1 | cut -c1-160)"; fi
  return $rc
}

if [ "${1:-}" = "--self-test" ]; then
  fails=0
  CTX=stimuli/sv/pipeline_context.tsv; REP=stimuli/sv/characterization/pipeline_characterization.md; DUMP=stimuli/sv/characterization/pipeline_results.tsv
  READJ=stimuli/sv/characterization/pipeline_readjudication.tsv
  C23=docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.md; CTOL=docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_tolerant_lane/census.md
  ROF=docs/tasks/artifacts/sv_corpus_grad/rejects_own_file_census/census.md; READJ_MD=stimuli/sv/characterization/pipeline_readjudication.md
  cp "$ROF" "$ROF.selftest.bak"; cp "$READJ_MD" "$READJ_MD.selftest.bak"
  MAN=stimuli/sv/characterization/adjudication_manifest.tsv; [ -f "$MAN" ] && cp "$MAN" "$MAN.selftest.bak"
  restore_man() { [ -f "$MAN.selftest.bak" ] && mv -f "$MAN.selftest.bak" "$MAN"; return 0; }
  in_index() { git ls-files --error-unmatch -- "$1" >/dev/null 2>&1; }
  cp "$CTX" "$CTX.selftest.bak"; cp "$REP" "$REP.selftest.bak"; cp "$READJ" "$READJ.selftest.bak"; cp "$C23" "$C23.selftest.bak"; cp "$CTOL" "$CTOL.selftest.bak"; [ -f "$DUMP" ] && cp "$DUMP" "$DUMP.selftest.bak"
  restore() { mv -f "$ROF.selftest.bak" "$ROF"; mv -f "$READJ_MD.selftest.bak" "$READJ_MD"; mv -f "$CTX.selftest.bak" "$CTX"; mv -f "$REP.selftest.bak" "$REP"; mv -f "$READJ.selftest.bak" "$READJ"; mv -f "$C23.selftest.bak" "$C23"; mv -f "$CTOL.selftest.bak" "$CTOL"; [ -f "$DUMP.selftest.bak" ] && mv -f "$DUMP.selftest.bak" "$DUMP"; return 0; }
  # one verdict cell of a profile census set back to the pre-.57 reading — the staleness .4c.3 found, reconstructed
  stale_cell() { python3 -c 'import sys,pathlib; p=pathlib.Path(sys.argv[1]); s=p.read_text(); assert "chained_must_accept" in s, "no must-accept cell to edit"; p.write_text(s.replace("chained_must_accept","chained_only",1))' "$1"; }
  trap 'restore; restore_man' EXIT
  # arm A — GREEN control on the real tree
  if run_arms >/dev/null 2>&1; then echo "  PASS A green control (the real tree holds)"; else echo "  FAIL A green control"; fails=$((fails+1)); fi
  # arm B — RED: a context row deleted must be DRIFT
  sed -i.tmp '2d' "$CTX" && rm -f "$CTX.tmp"
  if run_arms >/dev/null 2>&1; then echo "  FAIL B a deleted context row was NOT refused"; fails=$((fails+1)); else echo "  PASS B a deleted context row is refused"; fi
  cp "$CTX.selftest.bak" "$CTX"
  # arm C — RED: a report number edited must be DRIFT (only when the dumps are present)
  if [ -f "$DUMP" ]; then
    python3 - "$REP" <<'PY'
import sys,re,pathlib
p=pathlib.Path(sys.argv[1]); s=p.read_text()
s=re.sub(r"\| \*\*total\*\* \| (\d+) \|", lambda m: f"| **total** | {int(m.group(1))+1} |", s, count=1)
p.write_text(s)
PY
    if run_arms >/dev/null 2>&1; then echo "  FAIL C an edited report number was NOT refused"; fails=$((fails+1)); else echo "  PASS C an edited report number is refused"; fi
    cp "$REP.selftest.bak" "$REP"
    # arm D — the absent-dump path is NOT EVALUATED and passes
    mv "$DUMP" "$DUMP.selftest.gone"
    # (captured first: `grep -q` closing the pipe after its first match made the third arm's later write
    # a SIGPIPE, and pipefail turned a correct NOT EVALUATED into a FAIL — measured when arm (3) landed)
    d_out="$(run_arms 2>&1)"
    if printf '%s' "$d_out" | grep -q 'NOT EVALUATED'; then echo "  PASS D an absent dump is NOT EVALUATED, loudly"; else echo "  FAIL D an absent dump was not reported"; fails=$((fails+1)); fi
    mv "$DUMP.selftest.gone" "$DUMP"
    # arm E — RED: a re-adjudication verdict edited in the per-row table must be DRIFT (SVPP-EXPANSION.6a)
    sed -i.tmp '2s/\t[a-z_:]*\t\([^\t]*\)$/\tselftest_edited\t\1/' "$READJ" && rm -f "$READJ.tmp"
    if run_arms >/dev/null 2>&1; then echo "  FAIL E an edited re-adjudication verdict was NOT refused"; fails=$((fails+1)); else echo "  PASS E an edited re-adjudication verdict is refused"; fi
    cp "$READJ.selftest.bak" "$READJ"
    # arm F — RED: the census's recorded identity for the re-adjudication table no longer hashes (SVPP-EXPANSION.6e):
    # the table is edited in a way arm (3) does not see (a trailing comment line) so only arm (4) can refuse it
    printf '# selftest\n' >> "$READJ"
    f_out="$(run_arms 2>&1)"
    if printf '%s' "$f_out" | grep -q '(4) REJECTS-OWN-FILE CENSUS — .*DRIFT'; then echo "  PASS F a re-adjudication table the census did not read is refused by arm (4)"; else echo "  FAIL F the census arm did not refuse a moved input"; fails=$((fails+1)); fi
    cp "$READJ.selftest.bak" "$READJ"
    # arms G, H — RED: an `expected` cell of a profile census reading the pre-.57 key (`chained_only` where the key
    # says `chained_must_accept`) is STALE, and only arm (5) — resp. only arm (6) — can see it (SV-CORPUS-GRAD.58b)
    stale_cell "$C23"
    g_out="$(run_arms 2>&1)"
    if printf '%s' "$g_out" | grep -q '(5) TWO-EDITION CENSUS — .*STALE' && ! printf '%s' "$g_out" | grep -q '(6) TOLERANT CENSUS — .*STALE'; then echo "  PASS G an edited two-edition census cell is refused by arm (5) alone"; else echo "  FAIL G the two-edition census arm did not refuse an edited cell (or arm 6 did)"; fails=$((fails+1)); fi
    cp "$C23.selftest.bak" "$C23"
    stale_cell "$CTOL"
    h_out="$(run_arms 2>&1)"
    if printf '%s' "$h_out" | grep -q '(6) TOLERANT CENSUS — .*STALE' && ! printf '%s' "$h_out" | grep -q '(5) TWO-EDITION CENSUS — .*STALE'; then echo "  PASS H an edited tolerant census cell is refused by arm (6) alone"; else echo "  FAIL H the tolerant census arm did not refuse an edited cell (or arm 5 did)"; fails=$((fails+1)); fi
    cp "$CTOL.selftest.bak" "$CTOL"
    # arms I, J, K — REPO-HYGIENE.3 (2026-11-19): the pages are LOCAL OUTPUTS, absent from a fresh checkout. With the
    # dumps here, an absent page that renders in seconds is WRITTEN (rule 1) and equals the original but for the two
    # provenance lines every check masks; one that needs a re-expansion is NOT EVALUATED by name (rule 2).
    unprov() { grep -v -e '^Measured at `HEAD` = ' -e '^| parse binary |' "$1"; }
    rm -f "$REP" "$C23"
    i_out="$(run_arms 2>&1)"; i_rc=$?
    if [ "$i_rc" = 0 ] && printf '%s' "$i_out" | grep -q '(2) REPORT — .*was absent' && printf '%s' "$i_out" | grep -q '(5) TWO-EDITION CENSUS — census.md WRITTEN' \
       && [ "$(unprov "$REP")" = "$(unprov "$REP.selftest.bak")" ] && cmp -s "$C23" "$C23.selftest.bak"; then
      echo "  PASS I an absent report and census page are written from the dumps, equal to the originals"
    else echo "  FAIL I an absent local page was not written, or not as the original (rc=$i_rc)"; fails=$((fails+1)); fi
    cp "$REP.selftest.bak" "$REP"; cp "$C23.selftest.bak" "$C23"
    rm -f "$ROF"
    j_out="$(run_arms 2>&1)"; j_rc=$?
    if [ "$j_rc" = 0 ] && printf '%s' "$j_out" | grep -q '(4) REJECTS-OWN-FILE CENSUS — REJECTS-OWN-FILE-CENSUS: NOT EVALUATED — .*local output' && [ ! -e "$ROF" ]; then
      echo "  PASS J an absent rejects-own-file census is NOT EVALUATED by name, and nothing is written"
    else echo "  FAIL J an absent rejects-own-file census was not named NOT EVALUATED (rc=$j_rc)"; fails=$((fails+1)); fi
    cp "$ROF.selftest.bak" "$ROF"
    rm -f "$READJ_MD"
    k_out="$(run_arms 2>&1)"; k_rc=$?
    if [ "$k_rc" = 0 ] && printf '%s' "$k_out" | grep -q '(3) READJUDICATION — PIPELINE-READJUDICATION: OK — .*was absent' \
       && [ "$(unprov "$READJ_MD")" = "$(unprov "$READJ_MD.selftest.bak")" ]; then
      echo "  PASS K an absent re-adjudication report is written from the dumps, equal to the original"
    else echo "  FAIL K an absent re-adjudication report was not written as the original (rc=$k_rc)"; fails=$((fails+1)); fi
    cp "$READJ_MD.selftest.bak" "$READJ_MD"
    # arm P — REPO-HYGIENE.3 (-0033): the two profile censuses' TABLES are local outputs like their pages. One arm reads
    # the index's answer, so it holds before and after their tracking is removed: tracked and absent, the census reads
    # STALE and writes nothing; local and absent, it is written equal to the original and arm (5) says which file.
    C23T="${C23%.md}.tsv"; cp "$C23T" "$C23T.selftest.bak"; rm -f "$C23T"
    p_out="$(run_arms 2>&1)"; p_rc=$?
    if in_index "$C23T"; then
      if [ "$p_rc" != 0 ] && printf '%s' "$p_out" | grep -q '(5) TWO-EDITION CENSUS — .*STALE' && [ ! -e "$C23T" ]; then
        echo "  PASS P a census table the index tracks and the tree lacks is refused, and nothing is written"
      else echo "  FAIL P a tracked, absent census table was not refused (rc=$p_rc)"; fails=$((fails+1)); fi
    else
      if [ "$p_rc" = 0 ] && printf '%s' "$p_out" | grep -q '(5) TWO-EDITION CENSUS — census.tsv WRITTEN (absent, a local output; not compared)' && cmp -s "$C23T" "$C23T.selftest.bak"; then
        echo "  PASS P an absent local census table is written from the dumps, equal to the original, and arm (5) names it"
      else echo "  FAIL P an absent local census table was not written as the original (rc=$p_rc)"; fails=$((fails+1)); fi
    fi
    mv -f "$C23T.selftest.bak" "$C23T"
    # arms L, M, N — REPO-HYGIENE.3 item 3 (2026-11-19): the lane's TABLES are written whole by their scripts and leave Git
    # like the pages. Each arm removes one and reads the verdict the INDEX decides: a table the index still tracks and
    # the tree lacks is refused (a broken checkout); a table the index does not hold is a local output, WRITTEN where
    # its inputs are at hand (the context from the corpus, the re-adjudication table from the dumps and the manifest)
    # and NOT EVALUATED by name where they are not (nothing here can write the manifest). Both readings are tested by
    # the same arm, so it holds before and after the tables' tracking is removed.
    rm -f "$CTX"
    l_out="$(run_arms 2>&1)"; l_rc=$?
    if in_index "$CTX"; then
      if [ "$l_rc" != 0 ] && printf '%s' "$l_out" | grep -q '(1) CONTEXT — .*tracked and absent'; then echo "  PASS L an absent context table the index tracks is refused"
      else echo "  FAIL L an absent tracked context table was not refused (rc=$l_rc)"; fails=$((fails+1)); fi
    else
      if [ "$l_rc" = 0 ] && printf '%s' "$l_out" | grep -q '(1) CONTEXT — .*were absent (local outputs): written' && cmp -s "$CTX" "$CTX.selftest.bak"; then
        echo "  PASS L an absent local context table is written from the derivation, equal to the original"
      else echo "  FAIL L an absent local context table was not written as the original (rc=$l_rc)"; fails=$((fails+1)); fi
    fi
    cp "$CTX.selftest.bak" "$CTX"
    mv "$MAN" "$MAN.selftest.gone"
    m_out="$(run_arms 2>&1)"; m_rc=$?
    if in_index "$MAN"; then
      if [ "$m_rc" != 0 ] && printf '%s' "$m_out" | grep -q '(2) REPORT — .*REFUSED — tracked input' && printf '%s' "$m_out" | grep -q '(3) READJUDICATION — .*REFUSED — tracked input'; then
        echo "  PASS M an absent manifest the index tracks is refused by arms (2) and (3)"
      else echo "  FAIL M an absent tracked manifest was not refused by both arms (rc=$m_rc)"; fails=$((fails+1)); fi
    else
      if [ "$m_rc" = 0 ] && printf '%s' "$m_out" | grep -q '(2) REPORT — PIPELINE-VS-RAW: NOT EVALUATED — .*local output' \
         && printf '%s' "$m_out" | grep -q '(3) READJUDICATION — PIPELINE-READJUDICATION: NOT EVALUATED — .*local output' && [ ! -e "$MAN" ]; then
        echo "  PASS M an absent local manifest is NOT EVALUATED by name in arms (2) and (3), and nothing is written"
      else echo "  FAIL M an absent local manifest was not named NOT EVALUATED (rc=$m_rc)"; fails=$((fails+1)); fi
    fi
    mv "$MAN.selftest.gone" "$MAN"
    rm -f "$READJ"
    n_out="$(run_arms 2>&1)"; n_rc=$?
    if in_index "$READJ"; then
      if [ "$n_rc" != 0 ] && printf '%s' "$n_out" | grep -q '(3) READJUDICATION — .*DRIFT — .*does not exist'; then echo "  PASS N an absent re-adjudication table the index tracks is refused"
      else echo "  FAIL N an absent tracked re-adjudication table was not refused (rc=$n_rc)"; fails=$((fails+1)); fi
    else
      if [ "$n_rc" = 0 ] && printf '%s' "$n_out" | grep -q '(3) READJUDICATION — PIPELINE-READJUDICATION: OK — .*was absent' && cmp -s "$READJ" "$READJ.selftest.bak" \
         && printf '%s' "$n_out" | grep -q '(4) REJECTS-OWN-FILE CENSUS — REJECTS-OWN-FILE-CENSUS: OK'; then
        echo "  PASS N an absent local re-adjudication table is written from the dumps, equal to the original, and arm (4) reads it"
      else echo "  FAIL N an absent local re-adjudication table was not written as the original (rc=$n_rc)"; fails=$((fails+1)); fi
    fi
    cp "$READJ.selftest.bak" "$READJ"
    # arm O — the manifest AND the re-adjudication table absent: arm (3) cannot write the table without the manifest, so
    # arm (4), which re-hashes the table, must say so by name (a local output) or refuse (a tracked one)
    mv "$MAN" "$MAN.selftest.gone"; rm -f "$READJ"
    o_out="$(run_arms 2>&1)"; o_rc=$?
    if in_index "$READJ"; then
      if [ "$o_rc" != 0 ] && printf '%s' "$o_out" | grep -q '(4) REJECTS-OWN-FILE CENSUS — .*DRIFT — .*pipeline_readjudication.tsv is absent'; then echo "  PASS O an absent re-adjudication table the index tracks is refused by arm (4)"
      else echo "  FAIL O arm (4) did not refuse an absent tracked re-adjudication table (rc=$o_rc)"; fails=$((fails+1)); fi
    else
      if [ "$o_rc" = 0 ] && printf '%s' "$o_out" | grep -q '(4) REJECTS-OWN-FILE CENSUS — REJECTS-OWN-FILE-CENSUS: NOT EVALUATED — .*pipeline_readjudication.tsv is a local output' && [ ! -e "$READJ" ]; then
        echo "  PASS O with the manifest absent too, arm (4) names the absent local re-adjudication table NOT EVALUATED"
      else echo "  FAIL O arm (4) did not name an absent local re-adjudication table (rc=$o_rc)"; fails=$((fails+1)); fi
    fi
    mv "$MAN.selftest.gone" "$MAN"; cp "$READJ.selftest.bak" "$READJ"
  else
    echo "  SKIP C/D/E/F/G/H/I/J/K/L/M/N/O (no dump on this tree — the arms need one to mutate)"
  fi
  echo "$TAG-SELF-TEST: arms=$([ -f "$DUMP" ] && echo 16 || echo 2) failed=$fails"
  [ $fails -eq 0 ] || exit 7
  exit 0
fi

# The closing line names the arms that read nothing (REPO-HYGIENE.3, -0033). It used to read "OK" whatever the arms said,
# and "PIPELINE-LANE-CURRENCY: OK" is the line a release chain's step waits for. An arm that said NOT EVALUATED, or wrote
# the file it was to compare, is listed, and the line no longer begins with the bare word.
unread_arms() {  # the arms' lines on stdin -> "(3) NOT EVALUATED; (5) WRITTEN; "
  sed -n -E -e 's/^[^(]*(\([0-9]\)) .*NOT EVALUATED.*/\1 NOT EVALUATED; /p' -e 's/^[^(]*(\([0-9]\)) .*(WRITTEN|was absent \(a local output).*/\1 WRITTEN; /p' | tr -d '\n'
}
if [ "${1:-}" = "--closing-line-self-test" ]; then
  got="$(printf '%s\n' "$TAG: (1) CONTEXT — PIPELINE-CONTEXT: OK" "$TAG: (2) REPORT — PIPELINE-VS-RAW: OK — a.md was absent (a local output since x): written" \
        "$TAG: (3) READJUDICATION — PIPELINE-READJUDICATION: NOT EVALUATED — t.tsv is a local output" "$TAG: (5) TWO-EDITION CENSUS — census.tsv WRITTEN (absent, a local output; not compared); rows=1" \
        "$TAG: (6) TOLERANT CENSUS — PIPELINE-TOLERANT-CENSUS: rows=1 (current)" | unread_arms)"
  [ "$got" = "(2) WRITTEN; (3) NOT EVALUATED; (5) WRITTEN; " ] && { echo "$TAG-CLOSING-LINE-SELF-TEST: pass=1 fail=0"; exit 0; }
  echo "$TAG-CLOSING-LINE-SELF-TEST: pass=0 fail=1 (read: $got)"; exit 1
fi
ARMS_OUT="$(mktemp "$ROOT/rust/target/pipeline_lane_arms.XXXXXX")" || exit 2
if run_arms > "$ARMS_OUT"; then
  cat "$ARMS_OUT"; UNREAD="$(unread_arms < "$ARMS_OUT")"; rm -f "$ARMS_OUT"
  if [ -n "$UNREAD" ]; then echo "$TAG: HELD for what was evaluated — ${UNREAD}each named above with its reason; not a pass for those"; else echo "$TAG: OK"; fi
  exit 0
else cat "$ARMS_OUT"; rm -f "$ARMS_OUT"; echo "$TAG: ✗ FAIL — the lane's published context or report no longer describes this tree; re-derive (pipeline_context.py --write; run_pipeline_lane.sh all; pipeline_vs_raw.py; the profile censuses: pipeline_sv2023_lane/census.py [--other sv_2023_tolerant])" >&2; exit 1; fi
