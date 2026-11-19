#!/usr/bin/env bash
# rust/scripts/sv_external_corpus_conformance_gate.sh — the SystemVerilog external-corpus CONFORMANCE gate
# (DONE-BAR.3b, 2026-09-03). Leg 3 of the DONE-BAR bar is *"an officially-recognized third-party corpus,
# PASSING"* — and DONE-BAR.1 measured that the only gate reading this family's corpus was a TRIAGE gate,
# which is not a conformance gate. This one is:
#   1. it RE-MEASURES the vendored third-party corpus under the family's declared corpus roots —
#      stimuli/sv/subs (23 vendored suites) and stimuli/sv/uvm — through stimuli/run_external_corpus.sh,
#      both lanes (sv_2017 and verilog_2005), into a SCRATCH state dir (never the canonical outputs);
#   2. it ADJUDICATES the fresh outcomes against the answer keys (stimuli/sv/adjudicate_external_corpus.py);
#   3. it COMPARES the fresh adjudication with the CANONICAL one (stimuli/sv/corpus_conformance_compare.py):
#      any regression of the recorded answer-key agreement FAILS the gate (exit 1);
#   4. it records `full_pass` — zero unexplained divergences, and every row adjudicated under its DECLARED
#      reading (the preprocess→parse pipeline's re-adjudication for a row the raw lane defers to it; the
#      PERMANENT classes of both lanes named and held under their ceilings, never demanded — DONE-BAR.3f,
#      2026-10-08) — in summary.json, beside `burnable_no_verdict` (what still stands between the corpus and
#      the bar) and `full_pass_raw_lane` (the pre-.3f bit, `no_verdict == 0` on the raw lane, which was
#      unreachable by construction: 716 permanent + 4 933 pipeline-only rows). That bit, not the exit code,
#      is what the DONE-BAR register's leg3_surface pass_query reads. ⛔ A green exit is "no regression"; it
#      is NOT "the corpus passes". Conflating the two is the silent relabelling DONE-BAR exists to stop.
# State: rust/target/sv_external_corpus_conformance_gate/{summary.txt,summary.json,comparison.json,work,logs}
# ⛔ REPO-HYGIENE.3 slice (j) (2026-11-19, `PGEN-REPO-HYGIENE-0054`): THE KEY IS A LOCAL OUTPUT. Since `-0023` the last
# release chain's two answer-key manifests, its lane reports and its adjudication memo are written on the host that
# ran the chain and are not in Git: a clone, the push mirror's export and the hosted CI have none. This gate read the
# manifests with `require_file` (exit 2) and copied the memo with `cp`, so on every such checkout the SystemVerilog
# family-status stage went red before it measured anything. Five things changed, and nothing else:
#   - the comparison with the last release's key is EVALUATED when both manifests are there and NOT EVALUATED when
#     neither is and the index does not hold them; then the gate asserts the fresh run alone, the summary says so by
#     name, `no_regression` is null (never true) and the exit code is 0. One manifest of the two, an empty one, or an
#     absent one the index still tracks is a broken host: exit 2;
#   - an absent memo is an empty memo (every row adjudicated from nothing: slower, same verdicts);
#   - the lanes are run with EXPLICIT binding parameters. The runner adopts an omitted parameter from the lane report
#     it is about to replace, and without that report falls back to its own defaults: a 20 s timeout and the DEBUG
#     probe, which is not the binary this gate proved. The values below are the ones the release ceremony passes
#     (`scripts/svpp_release_ceremony.sh`: `stimuli/run_external_corpus.sh "$lane" 60 8 0`, the release probe); the
#     self-test holds the two scripts to one another, and where a report exists the runner refuses a difference;
#   - the verilog_2005 lane is LIST-DRIVEN: the runner reads its files from `v2005_lane_files.tsv`, a list the
#     adjudicator derives from the sv lane's outcomes, and that list is a local output too. The first run of this gate
#     in a tracked-files-only copy of the tree (2026-11-19) stopped there: `lane list not found … (run the adjudicator
#     first)`. The gate now does what that message says, everywhere: it adjudicates its own sv lane once to derive the
#     list in its state directory and hands the runner that path (`PGEN_CORPUS_LANE_LIST`, `-0056`). It reads no lane
#     list from the canonical directory and writes nothing there. (`-0054` placed the derived list in the canonical
#     directory and removed it after, on the claim that the runner could not be edited outside a release chain
#     because its bytes key the lane reports. They do not: a report's identity rows name the probe, the grammar,
#     the generated parser and the two dumps. The claim was mine and unchecked.)
#   - the DECLARED reading needs the pipeline's re-adjudication table, a local output as well. Without it the reader
#     of record says so and `full_pass` is false, but it still printed the sv_2017 lane's permanent and burnable
#     counts as 0, and the summary's totals were the verilog_2005 lane's alone (33 and 14 where the release host
#     reads 717 and 1,137: measured in the same copy of the tree). The summary now withholds every count that
#     reading produces when it was not evaluated, and names the reading's state.
set -euo pipefail
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"
STATE_DIR="${PGEN_SV_EXTERNAL_CORPUS_CONFORMANCE_STATE_DIR:-$RUST_DIR/target/sv_external_corpus_conformance_gate}"
CORPUS_ROOTS="stimuli/sv/subs stimuli/sv/uvm"
KEY_DIR="$ROOT_DIR/stimuli/sv/characterization"
PROBE="$RUST_DIR/target/release/parseability_probe"
RUNNER="$ROOT_DIR/stimuli/run_external_corpus.sh"
ADJUDICATOR="$ROOT_DIR/stimuli/sv/adjudicate_external_corpus.py"
COMPARE="$ROOT_DIR/stimuli/sv/corpus_conformance_compare.py"
CEREMONY="$ROOT_DIR/scripts/svpp_release_ceremony.sh"
LANE_TIMEOUT_S=60
LANE_JOBS=8
LANE_MAX_FILES=0
NOT_EVALUATED_WHY="the last release chain's answer-key manifests are local outputs this checkout does not have (a release chain writes them: stimuli/run_external_corpus.sh sv, sv2005)"

require_tool() { command -v "$1" >/dev/null 2>&1 || { echo "error: required tool '$1' not found" >&2; exit 2; }; }
require_file() { [[ -s "$1" ]] || { echo "error: required file missing or empty: $1" >&2; exit 2; }; }
# Is a path of the key in the INDEX? (0 tracked, 1 a local output.) One answer for every reader: scripts/local_output.py.
key_is_tracked() { python3 "$ROOT_DIR/scripts/local_output.py" is-tracked "$1"; }
# present | absent | broken:<why>. Never a guess: both manifests there and non-empty, or neither there and neither tracked.
key_state() {
    local f present=0 absent=0 why=""
    for f in "$KEY_DIR/adjudication_manifest.tsv" "$KEY_DIR/adjudication_manifest_v2005.tsv"; do
        if [[ -s "$f" ]]; then present=$((present + 1))
        elif [[ -e "$f" ]]; then why="$f is empty"
        elif key_is_tracked "$f"; then why="$f is tracked and absent from the tree: a broken checkout"
        else absent=$((absent + 1)); fi
    done
    if [[ -n "$why" ]]; then echo "broken:$why"
    elif [[ $present -eq 2 ]]; then echo present
    elif [[ $absent -eq 2 ]]; then echo absent
    else echo "broken:one of the two answer-key manifests is under $KEY_DIR and the other is not"; fi
}
# DONE-BAR.5i (2026-10-19): the release probe is KEPT when the published path holds one that carries the generated
# SystemVerilog parser, and BUILT HERE when it does not. Two rules meet at this line and both hold:
#   - `.5h`'s — a gate PROVES the binary it measures with, never `-x` alone. The push mirror's export has no
#     `target/release` at all (its jobs build debug binaries on demand, CI's checkout builds nothing), so the old
#     `-x`-or-refuse line made the SV family-status stage red in the mirror from the day this gate joined it
#     (2026-09-03, `.3b`) — after the 2026-08-25 push, unseen until the 2026-10-19 push.
#   - `SV-CORPUS-GRAD.53`'s — a ceremony's MEASURED binary is kept, not re-derived. The published release probe is the
#     ceremony's lowmem copy; cargo's own `deps/` copy differs byte for byte, and cargo RE-UPLIFTS on every build of a
#     unit, fresh or not (`scripts/sv_ceremony_binaries.sh`, role `pipeline`, measured). An unconditional `cargo build`
#     here would swap the identity every canonical lane report names ("parse binary") — the `1.0.252` defect, again.
#   The proof is the probe's own `--parser-fingerprint` (`.parsers.systemverilog`), which a feature-less build lacks.
#   The build is the ceremony's lowmem release configuration (LTO off, 64 codegen units — the published probe's own
#   build; ≈8 GB peak instead of 12, what a 7 GB CI runner and the 14 GB guard budget carry); verdicts do not depend on it.
probe_carries_sv() {
    [[ -x "$1" ]] || return 1
    [[ -n "$("$1" --parser-fingerprint 2>/dev/null | jq -r '.parsers.systemverilog // empty' 2>/dev/null || true)" ]]
}

gate_main() {
local WORK_DIR="$STATE_DIR/work" LOG_DIR="$STATE_DIR/logs"
local SUMMARY_TXT="$STATE_DIR/summary.txt" SUMMARY_JSON="$STATE_DIR/summary.json" COMPARISON_JSON="$STATE_DIR/comparison.json"
local KEY_MANIFEST="$KEY_DIR/adjudication_manifest.tsv" KEY_MANIFEST_V2005="$KEY_DIR/adjudication_manifest_v2005.tsv"
local KEY_MEMO="$KEY_DIR/store_gate_cache.tsv" KEY_STATE MEMO_SEED
local LANE_LIST_SOURCE="derived from this run's sv lane and handed to the runner (work/v2005_lane_files.tsv)"
require_tool jq; require_tool python3; require_tool shasum
require_file "$RUNNER"; require_file "$ADJUDICATOR"; require_file "$COMPARE"
KEY_STATE="$(key_state)"
case "$KEY_STATE" in
    present) echo "==> answer key: present under ${KEY_DIR#"$ROOT_DIR"/} — the fresh run is compared with the last release chain's" ;;
    absent)  echo "==> answer key: ABSENT (a local output, not in the index) — the comparison is NOT EVALUATED; the fresh run is asserted alone" ;;
    *)       echo "error: the answer key is neither whole nor absent: ${KEY_STATE#broken:}" >&2; exit 2 ;;
esac
if probe_carries_sv "$PROBE"; then
    echo "==> release probe kept: $PROBE ($(shasum -a 256 "$PROBE" | cut -c1-16)…) carries the generated SystemVerilog parser"
else
    echo "==> release probe absent or feature-less at $PROBE — building it (lowmem release profile, --features generated_parsers)"
    mkdir -p "$LOG_DIR"
    (cd "$RUST_DIR" && CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64 \
        cargo build --release --features generated_parsers --bin parseability_probe >"$LOG_DIR/build_release_parseability_probe.log" 2>&1) \
        || { echo "error: cargo build --release --features generated_parsers --bin parseability_probe failed (log: $LOG_DIR/build_release_parseability_probe.log)" >&2; exit 2; }
    probe_carries_sv "$PROBE" || { echo "error: $PROBE still does not carry the generated SystemVerilog parser after the build (log: $LOG_DIR/build_release_parseability_probe.log)" >&2; exit 2; }
    echo "    built: $PROBE ($(shasum -a 256 "$PROBE" | cut -c1-16)…)"
fi
local root
for root in $CORPUS_ROOTS; do
    [[ -d "$ROOT_DIR/$root" ]] && [[ -n "$(ls -A "$ROOT_DIR/$root" 2>/dev/null)" ]] || { echo "error: corpus root $root is absent or empty (submodules not checked out) — this gate cannot run, and says so" >&2; exit 2; }
done

rm -rf "$WORK_DIR"; mkdir -p "$WORK_DIR/characterization" "$LOG_DIR"
# SV-CORPUS-GRAD.53: this gate re-measures the lanes with whatever binary sits at the release path WHEN IT RUNS (built
# above only when none carries the parser — DONE-BAR.5i), so
# its adjudication memo lives BESIDE its scratch manifest - seeded from the canonical memo so agreeing rows stay hits -
# and never the canonical file: release 1.0.252 committed 54 sv_2017 rows of the memo (tracked then) that this gate had
# measured against a rebuilt probe (`b7ce38c4...`) the lane report does not name (`6af036ea...`). The adjudicator resolves the same
# sibling path on its own when --store-gate-cache is omitted; it is passed here so the gate's intent is explicit.
if [[ -s "$KEY_MEMO" ]]; then
    cp "$KEY_MEMO" "$WORK_DIR/store_gate_cache.tsv"; MEMO_SEED="seeded from the last release chain's memo"
else
    MEMO_SEED="empty (the last release chain's memo is a local output this checkout does not have)"
fi
echo "==> adjudication memo: $MEMO_SEED"
: >"$SUMMARY_TXT"
run_logged() {
    local label="$1"; shift; local log_file="$LOG_DIR/${label}.log"
    echo "==> ${label}"
    if "$@" >"$log_file" 2>&1; then echo "    ok (${log_file})"; else echo "error: stage '$label' failed (log: $log_file)" >&2; tail -n 40 "$log_file" >&2 || true; return 1; fi
}
local started_at; started_at="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
# 1. re-measure both lanes into scratch, under the binding parameters (explicit: see slice (j) above)
local C="$WORK_DIR/characterization"
# EVERY path the adjudicator reads or writes is named here, in the state directory. An argument left out takes the
# adjudicator's default, which is the canonical file: until `-0056` the five sv2023 arguments were left out, so on the
# release host every run of this gate adjudicated the canonical sv2023 dump against its own scratch sv lane and WROTE
# the canonical `adjudication_manifest_sv2023.tsv` and its summary (their mtime moved with each run of 2026-11-19; the
# bytes stayed the release record's, `b5c6488e…`, because nothing had changed). This gate measures two lanes: there
# is no sv2023 dump in its state directory, and the adjudicator skips that lane by its own rule.
adjudicate() { # $1 = the stage's name. Without the sv2005 outcomes it writes the sv manifest and the lane list, and stops there.
    run_logged "$1" python3 "$ADJUDICATOR" \
        --results "$C/results.tsv" --positions "$C/positions.tsv" --report "$C/characterization.md" \
        --results-v2005 "$C/results_v2005.tsv" --positions-v2005 "$C/positions_v2005.tsv" --report-v2005 "$C/characterization_v2005.md" \
        --out-manifest "$WORK_DIR/adjudication_manifest.tsv" --out-manifest-v2005 "$WORK_DIR/adjudication_manifest_v2005.tsv" \
        --out-summary "$WORK_DIR/adjudication_summary.md" --out-summary-v2005 "$WORK_DIR/adjudication_summary_v2005.md" \
        --out-lane-list "$WORK_DIR/v2005_lane_files.tsv" \
        --results-sv2023 "$C/results_sv2023.tsv" --positions-sv2023 "$C/positions_sv2023.tsv" --report-sv2023 "$C/characterization_sv2023.md" \
        --out-manifest-sv2023 "$WORK_DIR/adjudication_manifest_sv2023.tsv" --out-summary-sv2023 "$WORK_DIR/adjudication_summary_sv2023.md" \
        --store-gate-cache "$WORK_DIR/store_gate_cache.tsv"
}
run_logged "corpus_sv"     env PGEN_CORPUS_OUT_DIR="$WORK_DIR/characterization" PGEN_PARSE_PROBE_BIN="$PROBE" bash "$RUNNER" sv     "$LANE_TIMEOUT_S" "$LANE_JOBS" "$LANE_MAX_FILES"
# the verilog_2005 lane's files: derived from THIS run's sv lane, in the state directory, and handed to the runner
adjudicate "adjudicate_lane_list"
require_file "$WORK_DIR/v2005_lane_files.tsv"
run_logged "corpus_sv2005" env PGEN_CORPUS_OUT_DIR="$WORK_DIR/characterization" PGEN_PARSE_PROBE_BIN="$PROBE" PGEN_CORPUS_LANE_LIST="$WORK_DIR/v2005_lane_files.tsv" bash "$RUNNER" sv2005 "$LANE_TIMEOUT_S" "$LANE_JOBS" "$LANE_MAX_FILES"
# 2. adjudicate the fresh outcomes against the answer keys
adjudicate "adjudicate"
# 3. compare with the last release chain's adjudication — the exit code is the regression bit. With no key the fresh
#    manifests are read against THEMSELVES: the same reader computes `full_pass` and the counts from the fresh run, and
#    its regression fields (0 by construction) are withheld from the summary below, never published as a finding.
local left="$KEY_MANIFEST" left_v2005="$KEY_MANIFEST_V2005" compare_rc
if [[ "$KEY_STATE" != present ]]; then left="$WORK_DIR/adjudication_manifest.tsv"; left_v2005="$WORK_DIR/adjudication_manifest_v2005.tsv"; fi
set +e
python3 "$COMPARE" --canonical "$left" --fresh "$WORK_DIR/adjudication_manifest.tsv" \
    --canonical-v2005 "$left_v2005" --fresh-v2005 "$WORK_DIR/adjudication_manifest_v2005.tsv" \
    --readjudication "$KEY_DIR/pipeline_readjudication.tsv" \
    --out "$COMPARISON_JSON" >"$LOG_DIR/compare.log" 2>&1
compare_rc=$?
set -e
# the reader's own lines say "0 regressions" of a manifest read against itself: shown only when a key was compared
if [[ "$KEY_STATE" == present ]]; then cat "$LOG_DIR/compare.log"; else echo "    (the reader's log: $LOG_DIR/compare.log; its regression lines are not findings on this checkout)"; fi
if [[ $compare_rc -eq 2 ]] || [[ ! -s "$COMPARISON_JSON" ]]; then echo "error: the comparison REFUSED (log: $LOG_DIR/compare.log)" >&2; exit 2; fi
# 4. the artifact
sha() { shasum -a 256 "$1" | cut -d' ' -f1; }
local probe_fp key_sha="" key_sha_v2005=""
probe_fp="$("$PROBE" --parser-fingerprint 2>/dev/null | jq -r '.parsers.systemverilog // empty' 2>/dev/null || true)"
if [[ "$KEY_STATE" == present ]]; then key_sha="$(sha "$KEY_MANIFEST")"; key_sha_v2005="$(sha "$KEY_MANIFEST_V2005")"; fi
jq -n \
    --arg gate "sv_external_corpus_conformance_gate" --argjson version 3 \
    --arg started_at_utc "$started_at" --arg generated_at_utc "$(date -u +"%Y-%m-%dT%H:%M:%SZ")" \
    --arg corpus_roots "$CORPUS_ROOTS" --arg key_state "$KEY_STATE" --arg not_evaluated_why "$NOT_EVALUATED_WHY" --arg memo_seed "$MEMO_SEED" --arg lane_list "$LANE_LIST_SOURCE" \
    --arg lane_parameters "timeout_s=$LANE_TIMEOUT_S jobs=$LANE_JOBS max_files=$LANE_MAX_FILES" \
    --arg canonical_manifest_sha256 "$key_sha" --arg fresh_manifest_sha256 "$(sha "$WORK_DIR/adjudication_manifest.tsv")" \
    --arg canonical_manifest_v2005_sha256 "$key_sha_v2005" --arg fresh_manifest_v2005_sha256 "$(sha "$WORK_DIR/adjudication_manifest_v2005.tsv")" \
    --arg probe_sha256 "$(sha "$PROBE")" --arg systemverilog_parser_fingerprint "${probe_fp:-unknown}" \
    --argjson comparison "$(cat "$COMPARISON_JSON")" --argjson regression_exit "$compare_rc" \
    '($key_state == "present") as $evaluated | ($comparison.sv_2017.declared_evaluated == true) as $declared
     | {gate: $gate, version: $version, started_at_utc: $started_at_utc, generated_at_utc: $generated_at_utc,
      corpus_roots: ($corpus_roots | split(" ")), lane_parameters: $lane_parameters, memo: $memo_seed, verilog_2005_lane_list: $lane_list,
      key_state: $key_state, declared_reading: $comparison.sv_2017.declared_reading,
      comparison: (if $evaluated then "evaluated against the last release chain'"'"'s answer-key manifests" else "NOT EVALUATED: " + $not_evaluated_why end),
      canonical_manifest_sha256: (if $evaluated then $canonical_manifest_sha256 else null end), fresh_manifest_sha256: $fresh_manifest_sha256,
      canonical_manifest_v2005_sha256: (if $evaluated then $canonical_manifest_v2005_sha256 else null end), fresh_manifest_v2005_sha256: $fresh_manifest_v2005_sha256,
      probe_sha256: $probe_sha256, systemverilog_parser_fingerprint: $systemverilog_parser_fingerprint,
      regressions_total: (if $evaluated then $comparison.regressions_total else null end),
      improvements_total: (if $evaluated then $comparison.improvements_total else null end),
      no_regression: (if $evaluated then ($regression_exit == 0) else null end), full_pass: $comparison.full_pass,
      full_pass_raw_lane: $comparison.full_pass_raw_lane,
      permanent_no_verdict: (if $declared then $comparison.permanent_no_verdict else null end),
      burnable_no_verdict: (if $declared then $comparison.burnable_no_verdict else null end), full_pass_requires: $comparison.full_pass_requires,
      sv_2017: ($comparison.sv_2017 | del(.regression_rows, .improvement_rows)
                | if $evaluated then . else del(.regressions, .improvements, .canonical_equals_fresh, .observed_pass_to_fail, .observed_fail_to_pass) end
                | if $declared then . else del(.permanent_no_verdict, .permanent_by_class, .burnable_no_verdict, .declared_adjudicated, .declared_routed,
                                                .declared_no_verdict, .declared_bar, .declared_dark, .readjudication_rows, .readjudication_stale, .readjudication_stale_rows) end),
      verilog_2005: ($comparison.verilog_2005 | del(.regression_rows, .improvement_rows)
                | if $evaluated then . else del(.regressions, .improvements, .canonical_equals_fresh, .observed_pass_to_fail, .observed_fail_to_pass) end),
      comparison_json: "rust/target/sv_external_corpus_conformance_gate/comparison.json"}' >"$SUMMARY_JSON"
{
    echo "gate: sv_external_corpus_conformance_gate"
    echo "corpus_roots: $CORPUS_ROOTS"
    echo "lane_parameters: $(jq -r '.lane_parameters' "$SUMMARY_JSON")"
    echo "key_state: $KEY_STATE"
    echo "comparison: $(jq -r '.comparison' "$SUMMARY_JSON")"
    if [[ "$KEY_STATE" == present ]]; then
        echo "no_regression: $([[ $compare_rc -eq 0 ]] && echo true || echo false)"
    else
        echo "no_regression: NOT EVALUATED"
    fi
    echo "full_pass: $(jq -r '.full_pass' "$SUMMARY_JSON")"
    echo "full_pass_raw_lane: $(jq -r '.full_pass_raw_lane' "$SUMMARY_JSON")"
    echo "declared_reading: $(jq -r '.declared_reading' "$SUMMARY_JSON" | cut -c1-200)"
    echo "permanent_no_verdict: $(jq -r '.permanent_no_verdict // "NOT EVALUATED"' "$SUMMARY_JSON")"
    echo "burnable_no_verdict: $(jq -r '.burnable_no_verdict // "NOT EVALUATED"' "$SUMMARY_JSON")"
    echo "regressions_total: $(jq -r '.regressions_total // "NOT EVALUATED"' "$SUMMARY_JSON")"
    echo "improvements_total: $(jq -r '.improvements_total // "NOT EVALUATED"' "$SUMMARY_JSON")"
    local lane k
    for lane in sv_2017 verilog_2005; do
        for k in rows match explained unexplained routed no_verdict; do echo "${lane}_${k}: $(jq -r ".${lane}.${k}" "$SUMMARY_JSON")"; done
        for k in permanent_no_verdict burnable_no_verdict; do echo "${lane}_${k}: $(jq -r ".${lane}.${k} // \"NOT EVALUATED\"" "$SUMMARY_JSON")"; done
        if [[ "$KEY_STATE" == present ]]; then echo "${lane}_observed_pass_to_fail: $(jq -r ".${lane}.observed_pass_to_fail" "$SUMMARY_JSON")"; else echo "${lane}_observed_pass_to_fail: NOT EVALUATED"; fi
    done
    for k in declared_adjudicated declared_routed declared_no_verdict declared_bar readjudication_stale; do echo "sv_2017_${k}: $(jq -r ".sv_2017.${k} // \"NOT EVALUATED\"" "$SUMMARY_JSON")"; done
    echo "canonical_manifest_sha256: $(jq -r '.canonical_manifest_sha256 // "NOT EVALUATED"' "$SUMMARY_JSON")"
    echo "fresh_manifest_sha256: $(jq -r '.fresh_manifest_sha256' "$SUMMARY_JSON")"
    echo "memo: $MEMO_SEED"
    echo "verilog_2005_lane_list: $LANE_LIST_SOURCE"
    echo "summary_json: $SUMMARY_JSON"
} >"$SUMMARY_TXT"
cat "$SUMMARY_TXT"
if [[ "$KEY_STATE" == present ]]; then exit "$compare_rc"; fi
echo "sv-external-corpus-conformance: the comparison with the last release's key is NOT EVALUATED on this checkout; exit 0 says the fresh run completed, and nothing about a regression"
exit 0
}

# The gate's own logic on stubs: the three states of the key, the memo, the parameters handed to the runner, and what
# the summary may say in each. No corpus is read and nothing is built: a stub probe, a stub runner that records how
# it was called, and a stub adjudicator that publishes the manifests an arm prepared. The reader of the manifests
# (`corpus_conformance_compare.py`) and `scripts/local_output.py` are the real ones.
self_test() {
    require_tool jq; require_tool python3; require_tool shasum
    local T="$RUST_DIR/target/sv_external_corpus_conformance_gate_selftest" pass=0 fail=0
    rm -rf "$T"; mkdir -p "$T/bin" "$T/corpus_root" "$T/fixtures"
    : >"$T/corpus_root/a_file"
    printf '#!/usr/bin/env bash\n[ "${1:-}" = --parser-fingerprint ] && echo '"'"'{"parsers":{"systemverilog":"stub-fingerprint"}}'"'"'\n' >"$T/bin/probe"
    cat >"$T/bin/runner" <<'STUB'
#!/usr/bin/env bash
echo "argv=$* probe=${PGEN_PARSE_PROBE_BIN-} out=${PGEN_CORPUS_OUT_DIR-}" >>"$SELFTEST_CALLS"
if [ "$1" = sv2005 ]; then
    echo "sv2005 lane list: ${PGEN_CORPUS_LANE_LIST:-<not handed>} $([ -f "${PGEN_CORPUS_LANE_LIST-}" ] && tail -1 "$PGEN_CORPUS_LANE_LIST" | cut -f2 || echo '<none>')" >>"$SELFTEST_CALLS"
    [ -z "${SELFTEST_FAIL_SV2005-}" ] || exit 4
    : >"$PGEN_CORPUS_OUT_DIR/results_v2005.tsv"
fi
STUB
    cat >"$T/bin/adjudicator" <<'STUB'
#!/usr/bin/env python3
import os, shutil, sys
a = dict(zip(sys.argv[1::2], sys.argv[2::2]))
shutil.copy(os.environ["SELFTEST_FRESH"], a["--out-manifest"]); shutil.copy(os.environ["SELFTEST_FRESH_V2005"], a["--out-manifest-v2005"])
memo = a["--store-gate-cache"]
state = os.environ["SELFTEST_STATE_DIR"]
named = ["--results", "--positions", "--report", "--results-v2005", "--positions-v2005", "--report-v2005", "--results-sv2023",
         "--positions-sv2023", "--report-sv2023", "--out-manifest", "--out-manifest-v2005", "--out-manifest-sv2023", "--out-summary",
         "--out-summary-v2005", "--out-summary-sv2023", "--out-lane-list", "--store-gate-cache"]
left_out = [k for k in named if k not in a]
outside = [k for k in named if k in a and not a[k].startswith(state + "/")]
with open(a["--out-lane-list"], "w") as fh:
    fh.write("suite\trelpath\trepo_path\ns\tderived.v\tstimuli/sv/subs/s/derived.v\n")
with open(os.environ["SELFTEST_CALLS"], "a") as fh:
    fh.write("adjudicator: sv2005 outcomes " + ("present" if os.path.isfile(a["--results-v2005"]) else "absent") + "\n")
    fh.write("adjudicator paths: left to a default=" + (",".join(left_out) or "none") + " outside the state directory=" + (",".join(outside) or "none") + "\n")
    fh.write("memo=" + (open(memo).read().strip() if os.path.isfile(memo) else "<none>") + "\n")
STUB
    chmod +x "$T/bin/probe" "$T/bin/runner" "$T/bin/adjudicator"
    local head=$'suite\trelpath\tobserved\texpected\tadjudication\tbasis'
    printf '%s\n' "$head" $'s\ta.sv\tpass\tmust_accept\tmatch\tx' $'s\tb.sv\tfail\tmust_accept\tdivergence:unexplained_rejects_valid\tx' $'s\tc.sv\tpass\tmust_accept\tmatch\tx' >"$T/fixtures/base.tsv"
    printf '%s\n' "$head" $'s\ta.sv\tfail\tmust_accept\tdivergence:unexplained_rejects_valid\tx' $'s\tb.sv\tfail\tmust_accept\tdivergence:unexplained_rejects_valid\tx' $'s\tc.sv\tpass\tmust_accept\tmatch\tx' >"$T/fixtures/worse.tsv"
    printf '%s\n' "$head" $'s\tv.v\tpass\tmust_accept\tmatch\tx' >"$T/fixtures/v2005.tsv"
    export SELFTEST_CALLS="$T/calls.txt"
    arm() { if [ "$2" = 1 ]; then pass=$((pass + 1)); echo "  ✓ $1"; else fail=$((fail + 1)); echo "  ✗ $1"; fi; }
    # run_arm NAME KEY(whole|none|one|empty) MEMO(yes|no) FRESH(base|worse) [tracked] [fail_sv2005] [READJ(yes|no)]
    #   ->  sets RC, OUT, J (summary.json), TXT, KD (the arm's key directory), KD_BEFORE (its listing before the run)
    run_arm() {
        local name="$1" key="$2" memo="$3" fresh="$4" tracked="${5:-}" fail_sv2005="${6:-}" readj="${7:-yes}"
        local kd="$T/$name/key" sd="$T/$name/state"
        mkdir -p "$kd" "$sd"; : >"$SELFTEST_CALLS"
        case "$key" in
            whole) cp "$T/fixtures/base.tsv" "$kd/adjudication_manifest.tsv"; cp "$T/fixtures/v2005.tsv" "$kd/adjudication_manifest_v2005.tsv" ;;
            one)   cp "$T/fixtures/base.tsv" "$kd/adjudication_manifest.tsv" ;;
            empty) : >"$kd/adjudication_manifest.tsv"; cp "$T/fixtures/v2005.tsv" "$kd/adjudication_manifest_v2005.tsv" ;;
        esac
        [ "$memo" = yes ] && echo "the-last-chain's-memo" >"$kd/store_gate_cache.tsv"
        [ "$readj" = yes ] && printf 'suite\trelpath\tverdict\tpipeline_status\traw_class\n' >"$kd/pipeline_readjudication.tsv"
        KD="$kd"; KD_BEFORE="$(ls -la "$kd" | shasum -a 256)"
        # Each arm runs THIS script as a child, in the mode below, so the gate's body runs as it does in production: at
        # the top level, with `set -e` and its EXIT trap. The first form called the function inside `$( )`: bash clears
        # `-e` in a command substitution and does not hand it an EXIT trap, so a stage that failed did not stop the
        # gate there, and the arm that needs it to stop was red on a gate that was right.
        set +e
        OUT="$(SELFTEST_FRESH="$T/fixtures/$fresh.tsv" SELFTEST_FRESH_V2005="$T/fixtures/v2005.tsv" SELFTEST_FAIL_SV2005="$fail_sv2005" \
               SELFTEST_KEY_DIR="$kd" SELFTEST_STATE_DIR="$sd" SELFTEST_BIN="$T/bin" SELFTEST_ROOTS="${T#"$ROOT_DIR"/}/corpus_root" \
               SELFTEST_TRACKED="$tracked" bash "${BASH_SOURCE[0]}" --self-test-child 2>&1)"
        RC=$?
        set -e
        J="$sd/summary.json"; TXT="$sd/summary.txt"
    }
    # `|| true` after each read of a summary: an arm whose gate stopped early has none, and under `set -e` the failed
    # read would end the self-test without its verdict line (a mutant showed it)
    local RC OUT J TXT KD KD_BEFORE q

    run_arm present whole yes base
    q="$(jq -r '[.key_state, (.no_regression|tostring), (.regressions_total|tostring), (.canonical_manifest_sha256|type), (.comparison|startswith("evaluated")|tostring), (.version|tostring), (.sv_2017.canonical_equals_fresh|tostring), (.verilog_2005.canonical_equals_fresh|tostring), ([has("tracked_manifest_sha256"), (.sv_2017|has("tracked_equals_fresh"))]|any|tostring)] | join(" ")' "$J" 2>/dev/null || true)"
    arm "the key present and the fresh run equal to it: exit 0, no_regression true, 0 regressions, the key's digest named; summary version 3, whose keys say canonical and never tracked" "$([ "$RC" = 0 ] && [ "$q" = "present true 0 string true 3 true true false" ] && grep -q '^no_regression: true$' "$TXT" && echo 1 || echo 0)"
    arm "both lanes are run with the binding parameters and the gate's own probe, never the runner's defaults" "$([ "$(grep -c '^argv=' "$SELFTEST_CALLS")" = 2 ] && grep -q "^argv=sv $LANE_TIMEOUT_S $LANE_JOBS $LANE_MAX_FILES probe=$T/bin/probe out=$T/present/state/work/characterization$" "$SELFTEST_CALLS" && grep -q "^argv=sv2005 $LANE_TIMEOUT_S $LANE_JOBS $LANE_MAX_FILES probe=$T/bin/probe " "$SELFTEST_CALLS" && echo 1 || echo 0)"
    arm "the declared reading with the pipeline's table: its counts are numbers, in the summary and in the text" "$([ "$(jq -r '[(.permanent_no_verdict|type), (.burnable_no_verdict|type), (.sv_2017.declared_evaluated|tostring)] | join(" ")' "$J" 2>/dev/null || true)" = "number number true" ] && grep -q -E '^burnable_no_verdict: [0-9]+$' "$TXT" && grep -q -E '^sv_2017_declared_adjudicated: [0-9]+$' "$TXT" && echo 1 || echo 0)"
    arm "the sv2005 lane is handed the list this run derived from its own sv lane: one adjudication before it, one after" "$([ "$(grep -E '^(argv=sv |adjudicator:|sv2005 lane list:)' "$SELFTEST_CALLS" | sed 's/ probe=.*//' | tr '\n' '|')" = "argv=sv 60 8 0|adjudicator: sv2005 outcomes absent|sv2005 lane list: $T/present/state/work/v2005_lane_files.tsv derived.v|adjudicator: sv2005 outcomes present|" ] && grep -q "^verilog_2005_lane_list: derived from this run" "$TXT" && echo 1 || echo 0)"
    arm "the adjudicator is handed every one of its seventeen paths, each in the state directory: none is left to a canonical default" "$([ "$(grep -c '^adjudicator paths: left to a default=none outside the state directory=none$' "$SELFTEST_CALLS")" = 2 ] && echo 1 || echo 0)"
    arm "the canonical directory is read and never written: its listing is the same before and after" "$([ "$(ls -la "$KD" | shasum -a 256)" = "$KD_BEFORE" ] && echo 1 || echo 0)"
    arm "the adjudication memo is seeded from the last chain's when it is there" "$(grep -q "^memo=the-last-chain's-memo$" "$SELFTEST_CALLS" && printf '%s' "$OUT" | grep -q 'adjudication memo: seeded' && echo 1 || echo 0)"

    run_arm regressed whole yes worse
    q="$(jq -r '[.key_state, (.no_regression|tostring), (.regressions_total|tostring)] | join(" ")' "$J" 2>/dev/null || true)"
    arm "RED: a row that matched in the key and no longer does: exit 1, no_regression false, 1 regression" "$([ "$RC" = 1 ] && [ "$q" = "present false 1" ] && grep -q '^no_regression: false$' "$TXT" && echo 1 || echo 0)"

    run_arm absent none no worse "" "" no
    q="$(jq -r '[.key_state, (.no_regression|tostring), (.regressions_total|tostring), (.improvements_total|tostring), (.canonical_manifest_sha256|tostring), (.comparison|startswith("NOT EVALUATED: ")|tostring), ([(.sv_2017, .verilog_2005) | (has("regressions"), has("canonical_equals_fresh"))]|any|tostring), (.sv_2017.unexplained|tostring), (.full_pass|tostring)] | join(" ")' "$J" 2>/dev/null || true)"
    arm "the key absent and untracked: exit 0, the comparison NOT EVALUATED by name, no_regression null and no comparison field at all, in either lane" "$([ "$RC" = 0 ] && [ "$q" = "absent null null null null true false 2 false" ] && echo 1 || echo 0)"
    arm "the same run's text never says true, false or 0 for what was not compared" "$(grep -q '^no_regression: NOT EVALUATED$' "$TXT" && grep -q '^regressions_total: NOT EVALUATED$' "$TXT" && grep -q '^sv_2017_observed_pass_to_fail: NOT EVALUATED$' "$TXT" && ! printf '%s' "$OUT" | grep -q -E '0 regressions|regressions=0|no_regression: (true|false)' && printf '%s' "$OUT" | grep -q 'says the fresh run completed, and nothing about a regression' && echo 1 || echo 0)"
    arm "the fresh run is still asserted: its own counts and full_pass come from the reader of record" "$([ "$(jq -r '[.sv_2017.rows, .sv_2017.match, .verilog_2005.rows] | join(" ")' "$J" 2>/dev/null || true)" = "3 1 1" ] && echo 1 || echo 0)"
    arm "the declared reading without the pipeline's table: its counts are withheld, never the other lane's alone" "$([ "$(jq -r '[(.permanent_no_verdict|tostring), (.burnable_no_verdict|tostring), (.sv_2017|has("burnable_no_verdict")|tostring), (.verilog_2005.burnable_no_verdict|tostring), (.declared_reading|startswith("NOT EVALUATED")|tostring), (.full_pass|tostring)] | join(" ")' "$J" 2>/dev/null || true)" = "null null false 0 true false" ] && grep -q '^burnable_no_verdict: NOT EVALUATED$' "$TXT" && grep -q '^sv_2017_declared_adjudicated: NOT EVALUATED$' "$TXT" && grep -q '^declared_reading: NOT EVALUATED' "$TXT" && echo 1 || echo 0)"
    arm "with no key the canonical directory is still not written: nothing is placed there for the runner" "$([ "$(ls -la "$KD" | shasum -a 256)" = "$KD_BEFORE" ] && grep -q "^sv2005 lane list: $T/absent/state/work/v2005_lane_files.tsv derived.v$" "$SELFTEST_CALLS" && echo 1 || echo 0)"
    arm "an absent memo is an empty one, and the run says so" "$(grep -q '^memo=<none>$' "$SELFTEST_CALLS" && grep -q '^memo: empty' "$TXT" && echo 1 || echo 0)"

    run_arm one_of_two one no base
    arm "RED: one manifest of the two: exit 2 before any lane runs" "$([ "$RC" = 2 ] && printf '%s' "$OUT" | grep -q 'one of the two answer-key manifests' && [ ! -s "$SELFTEST_CALLS" ] && echo 1 || echo 0)"
    run_arm empty_manifest empty no base
    arm "RED: an empty manifest is not an absent one: exit 2" "$([ "$RC" = 2 ] && printf '%s' "$OUT" | grep -q 'adjudication_manifest.tsv is empty' && [ ! -s "$SELFTEST_CALLS" ] && echo 1 || echo 0)"
    run_arm tracked_absent none no base tracked
    arm "RED: absent while the index holds it is a broken checkout: exit 2, never NOT EVALUATED" "$([ "$RC" = 2 ] && printf '%s' "$OUT" | grep -q 'is tracked and absent from the tree' && [ ! -s "$SELFTEST_CALLS" ] && echo 1 || echo 0)"
    run_arm lane_fails whole yes base "" fail
    arm "RED: the sv2005 lane fails: the gate fails there, before any comparison" "$([ "$RC" != 0 ] && grep -q "^sv2005 lane list: " "$SELFTEST_CALLS" && [ "$(grep -c '^adjudicator:' "$SELFTEST_CALLS")" = 1 ] && [ ! -s "$T/lane_fails/state/summary.json" ] && echo 1 || echo 0)"
    run_arm memo_only whole no base
    arm "the key present and the memo absent: the comparison is evaluated on an empty memo" "$([ "$RC" = 0 ] && [ "$(jq -r '.no_regression|tostring' "$J" 2>/dev/null || true)" = true ] && grep -q '^memo=<none>$' "$SELFTEST_CALLS" && echo 1 || echo 0)"

    # The REAL runner and the variable this gate hands it: refused where it would be ignored, and for a canonical run.
    # ⛔ Each call is built so that a runner whose refusal is BROKEN still cannot write a canonical file. The first
    # form of the second arm handed an existing file to a canonical `sv2005` run: the mutant that removed the refusal
    # then RAN that lane on a one-row fixture and overwrote four local outputs of the last release chain under
    # stimuli/sv/characterization/ (2026-11-19 19:34; restored from snapshots, REPO-HYGIENE.3 `-0056`). Now: the list
    # handed in does not exist, so past a broken refusal the runner stops at `lane list not found` (exit 4) before it
    # writes anything; and the family that collects its own files is run REDIRECTED, capped at one file.
    local rr absent_list="$T/no_such_lane_list.tsv"
    set +e
    rr="$(PGEN_CORPUS_OUT_DIR="$T/runner_out" PGEN_CORPUS_LANE_LIST="$absent_list" bash "$ROOT_DIR/stimuli/run_external_corpus.sh" sv "$LANE_TIMEOUT_S" "$LANE_JOBS" 1 2>&1)"; RC=$?
    arm "the runner refuses a lane list for a family that collects its own files (exit 6)" "$([ "$RC" = 6 ] && printf '%s' "$rr" | grep -q 'PGEN_CORPUS_LANE_LIST is read by the list-driven family sv2005 only' && echo 1 || echo 0)"
    rr="$(PGEN_CORPUS_LANE_LIST="$absent_list" bash "$ROOT_DIR/stimuli/run_external_corpus.sh" sv2005 "$LANE_TIMEOUT_S" "$LANE_JOBS" "$LANE_MAX_FILES" 2>&1)"; RC=$?
    arm "the runner refuses a handed lane list for a canonical run (exit 6): the canonical report reads the canonical list" "$([ "$RC" = 6 ] && printf '%s' "$rr" | grep -q 'PGEN_CORPUS_LANE_LIST without PGEN_CORPUS_OUT_DIR' && echo 1 || echo 0)"
    set -e
    # the two scripts that hold the lanes' binding parameters say the same thing
    arm "the release ceremony runs the lanes with the same parameters ($LANE_TIMEOUT_S $LANE_JOBS $LANE_MAX_FILES)" "$(grep -q -F "stimuli/run_external_corpus.sh \"\$lane\" $LANE_TIMEOUT_S $LANE_JOBS $LANE_MAX_FILES;" "$CEREMONY" && echo 1 || echo 0)"
    # no `case` inside `$( )`: bash 3.2 (the system shell of macOS) ends the substitution at a pattern's `)`
    local real; real="$(key_state)"
    arm "on this tree the real key reads present or absent, never broken (it reads: ${real%%:*})" "$( { [ "$real" = present ] || [ "$real" = absent ]; } && echo 1 || echo 0)"
    echo "SV-EXTERNAL-CORPUS-CONFORMANCE-GATE-SELF-TEST: pass=$pass fail=$fail"
    [ "$fail" = 0 ] || { echo "  (the arms' trees are kept for reading: $T)"; return 1; }
    rm -rf "$T"
}

case "${1:-}" in
    --self-test) self_test; exit $? ;;
    --self-test-child)   # one arm of the self-test: the gate's own body on the arm's stubs. Never a measurement.
        KEY_DIR="${SELFTEST_KEY_DIR:?}"; STATE_DIR="${SELFTEST_STATE_DIR:?}"; CORPUS_ROOTS="${SELFTEST_ROOTS:?}"
        PROBE="${SELFTEST_BIN:?}/probe"; RUNNER="$SELFTEST_BIN/runner"; ADJUDICATOR="$SELFTEST_BIN/adjudicator"
        if [[ -n "${SELFTEST_TRACKED-}" ]]; then key_is_tracked() { return 0; }; fi
        echo "==> SELF-TEST ARM: stubs under $SELFTEST_BIN; nothing below is a measurement"
        gate_main ;;
    "") gate_main ;;
    *) echo "usage: sv_external_corpus_conformance_gate.sh [--self-test]" >&2; exit 2 ;;
esac
