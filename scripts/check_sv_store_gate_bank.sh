#!/usr/bin/env bash
# scripts/check_sv_store_gate_bank.sh
#
# SV-STORE-GATE-BANK — the `.13w` store-gate explanation bank is RUN, by a gate, every arm it declares.
#
# THE FINDING (SV-CORPUS-GRAD.15, 2026-09-03): the bank docs/tasks/artifacts/sv_corpus_grad/store_gate/probe.sh
# (9 arms then, ~4 s) was RED from PGEN-SV-CORPUS-GRAD-0347 to -0354 — six commits — and only an unrelated
# edit found it, because NOTHING invoked it: git ls-files 'scripts/*.sh' 'rust/scripts/*.sh' 'rust/Makefile'
# '.github/workflows/*.yml' '.githooks/*' | xargs grep -ln 'store_gate/probe.sh' | wc -l → 0. A check nothing
# invokes is indistinguishable from no check (the GATE-REACHABILITY argument). This gate is the invoker.
#
# THE RULE: the bank exits 0 AND its summary line reads `store_gate bank: N/N as declared (fail=0)` with N
# equal to the bank's own DECLARED count, AND no arm line reads FAIL. Three conditions because each can fail
# alone: a bank that exits 0 with a FAIL line (a script whose LAST command succeeded), a bank whose declared
# count drifted from its arm count, a bank that crashed before its summary.
#
# CONTRACT (DOCTRINE_ENFORCEMENT.md §4): exit 0 = the doctrine holds; 1 = a breach (the bank's own output on
# stderr); 2 = REFUSED (the bank is missing). Deterministic: the bank reads tracked artifacts and the release
# probe; it mutates nothing outside rust/target. SCOPE: the bank's LIVE arms parse with
# rust/target/release/parseability_probe; where it is absent (a hosted CI checkout builds nothing) this gate
# evaluates NOTHING, exits 0 SAYING SO on stdout, and the driver's scope note names it — the doctrine binds on
# every clone that has built the probe (E3, the pre-commit hook), which is where the bank went red unseen.
#
# USAGE:
#   bash scripts/check_sv_store_gate_bank.sh              # the doctrine (~10 s with the probe)
#   bash scripts/check_sv_store_gate_bank.sh --self-test  # prove the judge refuses each failure shape
set -u
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2
BANK="docs/tasks/artifacts/sv_corpus_grad/store_gate/probe.sh"
# PGEN_RELEASE_PROBE overrides the probe path — a testability seam so the "not built" path is PROVEN, not asserted.
PROBE="${PGEN_RELEASE_PROBE:-rust/target/release/parseability_probe}"
# REPO-HYGIENE.3 (2026-11-19): the memo the bank's memo arms read (A1's live identity, A7, A9, A10, A11) is a LOCAL
# OUTPUT since PGEN-REPO-HYGIENE-0008, written by the adjudicator. ⛔ Its path is overridable ONLY under the self-test
# pair, so no ordinary run can point the gate at a missing memo to skip the bank.
MEMO="stimuli/sv/characterization/store_gate_cache.tsv"
if [ "${PGEN_STORE_GATE_BANK_SELFTEST:-}" = 1 ] && [ -n "${PGEN_STORE_GATE_BANK_SELFTEST_MEMO:-}" ]; then
  MEMO="$PGEN_STORE_GATE_BANK_SELFTEST_MEMO"
fi
# The two manifests arm A7 reads (the conservation of the store-gate partition) are written whole by the adjudicator
# too, and leave Git with the lane's other tables: the same reading, the same self-test-only override.
MANIFESTS="stimuli/sv/characterization/adjudication_manifest.tsv stimuli/sv/characterization/adjudication_manifest_v2005.tsv"
if [ "${PGEN_STORE_GATE_BANK_SELFTEST:-}" = 1 ] && [ -n "${PGEN_STORE_GATE_BANK_SELFTEST_MANIFESTS:-}" ]; then
  MANIFESTS="$PGEN_STORE_GATE_BANK_SELFTEST_MANIFESTS"
fi
SUMMARY_RE='^store_gate bank: ([0-9]+)/([0-9]+) as declared \(fail=([0-9]+)\)$'

# judge <bank-path> : 0 = the bank passes every arm it declares; 1 = breach; 2 = cannot inspect
judge() {
  local bank="$1" out rc summary declared n m f
  [ -f "$bank" ] || { echo "sv-store-gate-bank: REFUSED (2) — no bank at $bank" >&2; return 2; }
  out="$(bash "$bank" 2>&1)"; rc=$?
  declared="$(grep -oE '^DECLARED=[0-9]+' "$bank" | head -1 | cut -d= -f2)"
  summary="$(printf '%s\n' "$out" | grep -E '^store_gate bank: ' | tail -1)"
  if [ -z "$summary" ]; then
    printf 'sv-store-gate-bank: FAIL — the bank printed NO summary line (crashed before its last arm?). Output:\n%s\n' "$out" >&2
    return 1
  fi
  n="$(printf '%s' "$summary" | sed -E "s|${SUMMARY_RE}|\\1|")"
  m="$(printf '%s' "$summary" | sed -E "s|${SUMMARY_RE}|\\2|")"
  f="$(printf '%s' "$summary" | sed -E "s|${SUMMARY_RE}|\\3|")"
  if [ "$rc" -ne 0 ] || [ "$f" != "0" ] || [ "$n" != "$m" ] || [ -z "$declared" ] || [ "$m" != "$declared" ] \
     || printf '%s\n' "$out" | grep -qE '^  FAIL  '; then
    printf 'sv-store-gate-bank: FAIL — the bank does not pass every arm it declares (rc=%s, DECLARED=%s, summary: %s). Output:\n%s\n' \
      "$rc" "${declared:-?}" "$summary" "$out" >&2
    printf '  Fix the arm, or the instrument it judges — never the count. See docs/tasks/SV-CORPUS-GRAD.md .13w / .15.\n' >&2
    return 1
  fi
  echo "sv-store-gate-bank: OK ($summary)"
  return 0
}

if [ "${1:-}" = "--self-test" ]; then
  td="$(mktemp -d "$ROOT/rust/target/sv_store_gate_bank_selftest.XXXXXX")"; trap 'rm -rf "$td"' EXIT
  fails=0
  arm() { if [ "$2" -eq 0 ]; then echo "  PASS  $1"; else echo "  FAIL  $1"; fails=$((fails+1)); fi; }
  printf '#!/usr/bin/env bash\nDECLARED=2\necho "  PASS  a"\necho "  PASS  b"\necho "store_gate bank: 2/2 as declared (fail=0)"\nexit 0\n' > "$td/green.sh"
  judge "$td/green.sh" >/dev/null 2>&1; arm "a green bank (2/2, exit 0, no FAIL line) is accepted" $?
  printf '#!/usr/bin/env bash\nDECLARED=2\necho "  PASS  a"\necho "  FAIL  b"\necho "store_gate bank: 1/2 as declared (fail=1)"\nexit 1\n' > "$td/red.sh"
  judge "$td/red.sh" >/dev/null 2>&1; [ $? -eq 1 ]; arm "a bank with a FAIL arm is refused (1)" $?
  printf '#!/usr/bin/env bash\nDECLARED=2\necho "  FAIL  a"\necho "  PASS  b"\necho "store_gate bank: 2/2 as declared (fail=0)"\nexit 0\n' > "$td/lying.sh"
  judge "$td/lying.sh" >/dev/null 2>&1; [ $? -eq 1 ]; arm "a bank that exits 0 while an arm line reads FAIL is refused (1)" $?
  printf '#!/usr/bin/env bash\nDECLARED=3\necho "  PASS  a"\necho "  PASS  b"\necho "store_gate bank: 2/2 as declared (fail=0)"\nexit 0\n' > "$td/drift.sh"
  judge "$td/drift.sh" >/dev/null 2>&1; [ $? -eq 1 ]; arm "a summary whose denominator is not the bank's own DECLARED is refused (1)" $?
  printf '#!/usr/bin/env bash\nDECLARED=2\necho "  PASS  a"\nexit 0\n' > "$td/crash.sh"
  judge "$td/crash.sh" >/dev/null 2>&1; [ $? -eq 1 ]; arm "a bank with no summary line is refused (1)" $?
  judge "$td/none.sh" >/dev/null 2>&1; [ $? -eq 2 ]; arm "a missing bank is REFUSED (2), never passed" $?
  [ -f "$BANK" ] && grep -qE '^DECLARED=[0-9]+' "$BANK"; arm "the real bank exists and declares its arm count" $?
  ne="$(PGEN_RELEASE_PROBE="$td/no_such_probe" bash "$ROOT/scripts/check_sv_store_gate_bank.sh" 2>&1)"; rc=$?
  [ "$rc" -eq 0 ] && [[ "$ne" == *"NOT EVALUATED"* ]]; arm "without the release probe the gate exits 0 SAYING SO (NOT EVALUATED), never judging" $?
  # REPO-HYGIENE.3: an absent LOCAL memo is NOT EVALUATED by name; an absent memo the INDEX still holds is a broken
  # checkout and fails. The second is driven through an ALTERNATE index that holds a path absent from the tree (the real
  # index is never touched).
  if [ -x "$PROBE" ]; then
    nm="$(PGEN_STORE_GATE_BANK_SELFTEST=1 PGEN_STORE_GATE_BANK_SELFTEST_MEMO="$td/no_memo.tsv" bash "$ROOT/scripts/check_sv_store_gate_bank.sh" 2>&1)"; rc=$?
    [ "$rc" -eq 0 ] && [[ "$nm" == *"NOT EVALUATED"*"local output"* ]] && [[ "$nm" != *"OK ("* ]]
    arm "without the memo (a local output) the gate exits 0 SAYING SO (NOT EVALUATED), never judging" $?
    ghost="rust/target/sv_store_gate_bank_selftest_tracked_memo.tsv"; rm -f "$ghost"
    GIT_INDEX_FILE="$td/alt.index" git read-tree HEAD
    GIT_INDEX_FILE="$td/alt.index" git update-index --add --cacheinfo "100644,$(git hash-object -w "$BANK"),$ghost"
    tm="$(GIT_INDEX_FILE="$td/alt.index" PGEN_STORE_GATE_BANK_SELFTEST=1 PGEN_STORE_GATE_BANK_SELFTEST_MEMO="$ghost" bash "$ROOT/scripts/check_sv_store_gate_bank.sh" 2>&1)"; rc=$?
    [ "$rc" -eq 1 ] && [[ "$tm" == *"TRACKED and absent"* ]]
    arm "a memo the index tracks and the tree lacks is a FAILURE (a broken checkout), never excused" $?
    # the manifests arm A7 reads: an absent local one is NOT EVALUATED by name, an absent tracked one is a failure
    nk="$(PGEN_STORE_GATE_BANK_SELFTEST=1 PGEN_STORE_GATE_BANK_SELFTEST_MANIFESTS="$td/no_manifest.tsv" bash "$ROOT/scripts/check_sv_store_gate_bank.sh" 2>&1)"; rc=$?
    [ "$rc" -eq 0 ] && [[ "$nk" == *"NOT EVALUATED"*"no_manifest.tsv is a local output"*"A7"* ]] && [[ "$nk" != *"OK ("* ]]
    arm "without a manifest (a local output) the gate exits 0 SAYING SO (NOT EVALUATED), never judging" $?
    tk="$(GIT_INDEX_FILE="$td/alt.index" PGEN_STORE_GATE_BANK_SELFTEST=1 PGEN_STORE_GATE_BANK_SELFTEST_MANIFESTS="$ghost" bash "$ROOT/scripts/check_sv_store_gate_bank.sh" 2>&1)"; rc=$?
    [ "$rc" -eq 1 ] && [[ "$tk" == *"$ghost is TRACKED and absent"* ]]
    arm "a manifest the index tracks and the tree lacks is a FAILURE (a broken checkout), never excused" $?
    selftest_arms=12
  else
    echo "  SKIP  the two memo arms (no release probe: the gate stops at the probe before the memo)"; selftest_arms=8
  fi
  echo "sv-store-gate-bank self-test: $((selftest_arms-fails))/$selftest_arms (fail=$fails)"
  [ "$fails" -eq 0 ] || exit 1
  exit 0
fi

if [ ! -x "$PROBE" ]; then
  echo "sv-store-gate-bank: NOT EVALUATED — $PROBE is absent and the bank's LIVE arms parse with it; nothing was judged here (the driver's scope note names this). The doctrine binds on every clone that has built the probe."
  exit 0
fi
if [ ! -f "$MEMO" ]; then
  if git ls-files --error-unmatch -- "$MEMO" >/dev/null 2>&1; then
    echo "sv-store-gate-bank: FAIL — $MEMO is TRACKED and absent from the tree: a broken checkout, not a local output" >&2
    exit 1
  fi
  echo "sv-store-gate-bank: NOT EVALUATED — $MEMO is a local output this checkout does not have (untracked since PGEN-REPO-HYGIENE-0008), and five of the bank's arms read it; nothing was judged here. The adjudicator writes it: python3 stimuli/sv/adjudicate_external_corpus.py"
  exit 0
fi
for mf in $MANIFESTS; do
  [ -f "$mf" ] && continue
  if python3 scripts/local_output.py is-tracked "$mf"; then
    echo "sv-store-gate-bank: FAIL — $mf is TRACKED and absent from the tree: a broken checkout, not a local output" >&2
    exit 1
  fi
  echo "sv-store-gate-bank: NOT EVALUATED — $mf is a local output this checkout does not have, and the bank's arm A7 reads it; nothing was judged here. The raw lane's adjudicator writes it (stimuli/run_external_corpus.sh sv, sv2005). NOT a pass."
  exit 0
done
judge "$BANK"
