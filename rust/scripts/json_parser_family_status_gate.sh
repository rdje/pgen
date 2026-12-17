#!/usr/bin/env bash
# json_parser_family_status_gate.sh - what the JSON family's status IS, computed from its proofs, beside what the register CLAIMS (JSON-RFC8259.8).
#
# The three legs of the done bar (docs/tasks/DONE-BAR.md), one criterion each or more:
#   leg 1  generator_closure_closed        under both profiles: every sample the generator writes is accepted, no reachable rule or branch is left,
#                                          the certificate is whole for three seeds (lib/family_generator_closure.py)
#   leg 2  standard_rows_right             the texts written from the standards, under both profiles (json_conformance_gate)
#          ledger_open_entries_zero        no open entry of the family in the released-parser bug ledger
#          no_reachable_silent_success     no accepted text hands a placeholder to its consumer
#          acceptance_boundary_held        the table of texts and verdicts in the integration contract is what the parser says (scripts/acceptance_boundary.py)
#   leg 3  external_corpus_conformance     JSONTestSuite whole, asserted by the gate the register names, and that gate is run by CI
# Done: all six. Provisional: all but leg 3. Mostly Done: a red of leg 1 alone. In Progress: a red of leg 2.
#
# Env: PGEN_JSON_FAMILY_STATUS_STATE_DIR; PGEN_JSON_FAMILY_STATUS_SKIP_BUILD=1 reads the binaries that are there.
# Exit 0: computed and claimed status are one. Exit 1: they differ; both are written first. Exit 2: a proof could not be read.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"
STATE_DIR="${PGEN_JSON_FAMILY_STATUS_STATE_DIR:-$RUST_DIR/target/json_parser_family_status_gate}"
WORK_DIR="$STATE_DIR/work"
LOG_DIR="$STATE_DIR/logs"
SUMMARY_TXT="$STATE_DIR/summary.txt"
SUMMARY_JSON="$STATE_DIR/summary.json"
JSON_CONFORMANCE_GATE="$RUST_DIR/scripts/json_conformance_gate.sh"
GENERATOR_CLOSURE="$RUST_DIR/scripts/lib/family_generator_closure.py"
ACCEPTANCE_BOUNDARY="$ROOT_DIR/scripts/acceptance_boundary.py"
AST_PIPELINE_BIN="$RUST_DIR/target/debug/ast_pipeline"
PROBE_BIN="$RUST_DIR/target/debug/parseability_probe"

refuse() { echo "error: json_parser_family_status_gate: $1" >&2; exit 2; }
for tool in jq python3; do command -v "$tool" >/dev/null 2>&1 || refuse "required tool '$tool' is not available in PATH"; done
for file in "$JSON_CONFORMANCE_GATE" "$GENERATOR_CLOSURE" "$ACCEPTANCE_BOUNDARY"; do [[ -f "$file" ]] || refuse "missing '$file'"; done
# shellcheck source=lib/parser_family_status_bar.sh
source "$RUST_DIR/scripts/lib/parser_family_status_bar.sh"
mkdir -p "$WORK_DIR" "$LOG_DIR"
rm -f "$SUMMARY_TXT" "$SUMMARY_JSON"

if [[ "${PGEN_JSON_FAMILY_STATUS_SKIP_BUILD:-0}" != 1 ]]; then
    echo "==> build"
    (cd "$RUST_DIR" && cargo build --features "generated_parsers ebnf_dual_run" --bin ast_pipeline --bin parseability_probe) >"$LOG_DIR/build.log" 2>&1 \
        || { tail -n 40 "$LOG_DIR/build.log" >&2; refuse "the tools do not build (log: $LOG_DIR/build.log)"; }
fi
for binary in "$AST_PIPELINE_BIN" "$PROBE_BIN"; do [[ -x "$binary" ]] || refuse "no executable '$binary'"; done

echo "==> json_conformance_gate"
conformance_rc=0
# its own standing place: leg 3 reads the summary where the register says it is
PGEN_JSON_CONFORMANCE_STATE_DIR="$RUST_DIR/target/json_conformance_gate" PGEN_PARSEABILITY_PROBE="$PROBE_BIN" \
    bash "$JSON_CONFORMANCE_GATE" >"$LOG_DIR/json_conformance_gate.log" 2>&1 || conformance_rc=$?
(( conformance_rc <= 1 )) || { tail -n 20 "$LOG_DIR/json_conformance_gate.log" >&2; refuse "json_conformance_gate could not read its banks"; }
conformance_json="$RUST_DIR/target/json_conformance_gate/summary.json"
[[ -s "$conformance_json" ]] || refuse "no summary at '$conformance_json'"
json_rows="$(jq -er '.standard_rows.rows' "$conformance_json")"
json_rows_right="$(jq -er '[.standard_rows.right_rfc_8259, .standard_rows.right_rfc_4627] | min' "$conformance_json")"
json_standard_rows_right=false
[[ "$json_rows" -gt 0 && "$json_rows_right" == "$json_rows" ]] && json_standard_rows_right=true

echo "==> family_generator_closure"
python3 "$GENERATOR_CLOSURE" --self-test >"$LOG_DIR/generator_closure.log" 2>&1 || refuse "the reader of the generator's proof fails its own test (log: $LOG_DIR/generator_closure.log)"
python3 "$GENERATOR_CLOSURE" --pipeline "$AST_PIPELINE_BIN" --grammar "$ROOT_DIR/grammars/json.ebnf" --profile rfc_8259 --profile rfc_4627 \
    --work "$WORK_DIR/generator_closure" --out "$WORK_DIR/generator_closure.json" >>"$LOG_DIR/generator_closure.log" 2>&1 \
    || { tail -n 20 "$LOG_DIR/generator_closure.log" >&2; refuse "the generator's proof could not be read"; }
json_generator_closure_closed="$(jq -r '.closed' "$WORK_DIR/generator_closure.json")"
json_final_targets="$(jq -r '.final_targets' "$WORK_DIR/generator_closure.json")"
json_generator_closure_detail="$(jq -r '.open_points | if length == 0 then "none open" else join("; ") end' "$WORK_DIR/generator_closure.json")"

echo "==> acceptance_boundary"
boundary_rc=0
python3 "$ACCEPTANCE_BOUNDARY" --self-test >"$LOG_DIR/acceptance_boundary.log" 2>&1 || refuse "the reader of the acceptance boundary fails its own test (log: $LOG_DIR/acceptance_boundary.log)"
python3 "$ACCEPTANCE_BOUNDARY" check json --contract "$ROOT_DIR/docs/contracts/PGEN_JSON_PARSER_INTEGRATION_CONTRACT.md" --grammar "$ROOT_DIR/grammars/json.ebnf" \
    --ledger "$ROOT_DIR/docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md" --probe "$PROBE_BIN" >>"$LOG_DIR/acceptance_boundary.log" 2>&1 || boundary_rc=$?
(( boundary_rc <= 1 )) || { tail -n 5 "$LOG_DIR/acceptance_boundary.log" >&2; refuse "the acceptance boundary of the contract could not be read"; }
json_acceptance_boundary_held=false
(( boundary_rc == 0 )) && json_acceptance_boundary_held=true
json_acceptance_boundary_detail="$(tail -n 1 "$LOG_DIR/acceptance_boundary.log")"

echo "==> done_bar"
family_done_bar_leg3 "json" "$STATE_DIR"
json_external_corpus_conformance_pass="$DONE_BAR_LEG3_MET"
json_leg3_detail="$DONE_BAR_LEG3_DETAIL"
family_open_ledger_entries "json"
json_ledger_open_entry_count="$DONE_BAR_LEDGER_OPEN_COUNT"
json_ledger_open_entry_ids="$DONE_BAR_LEDGER_OPEN_IDS"
json_ledger_open_entries_zero=false
[[ "$json_ledger_open_entry_count" == 0 ]] && json_ledger_open_entries_zero=true
family_reachable_silent_success "json" "$STATE_DIR"
json_silent_success_detail="$DONE_BAR_SENTINEL_DETAIL"
json_no_reachable_silent_success=false
[[ "$DONE_BAR_SENTINEL_REACHED_SAMPLES" == 0 && "$DONE_BAR_SENTINEL_CODEGEN_VIOLATIONS" == 0 ]] && json_no_reachable_silent_success=true

unmet=()
criteria='[]'
criterion() { # NAME MET OBSERVED
    criteria="$(jq -c --arg name "$1" --argjson met "$2" --arg observed "$3" '. + [{criterion: $name, met: $met, observed: $observed}]' <<<"$criteria")"
    [[ "$2" == true ]] || unmet+=("$1 ($3)")
}
criterion generator_closure_closed "$json_generator_closure_closed" "$json_generator_closure_detail"
criterion standard_rows_right "$json_standard_rows_right" "$json_rows_right of $json_rows under both profiles"
criterion ledger_open_entries_zero "$json_ledger_open_entries_zero" "$json_ledger_open_entry_count open: $json_ledger_open_entry_ids"
criterion no_reachable_silent_success "$json_no_reachable_silent_success" "$json_silent_success_detail"
criterion acceptance_boundary_held "$json_acceptance_boundary_held" "$json_acceptance_boundary_detail"
criterion external_corpus_conformance "$json_external_corpus_conformance_pass" "$json_leg3_detail"

json_status="In Progress"
if [[ "$json_standard_rows_right" == true && "$json_ledger_open_entries_zero" == true && "$json_no_reachable_silent_success" == true \
   && "$json_acceptance_boundary_held" == true ]]; then
    json_status="Mostly Done"
    [[ "$json_generator_closure_closed" == true ]] && json_status="Done"
fi
# `Done` without leg 3 is the qualified Provisional
json_status="$(family_apply_done_bar_status "$json_status")"
json_claimed_status="$(claimed_status_for_family "json")"
json_tracker_alignment_ok=false
[[ "$json_status" == "$json_claimed_status" ]] && json_tracker_alignment_ok=true

generated_at_utc="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
jq -n --arg generated_at_utc "$generated_at_utc" --arg state_dir "$STATE_DIR" --arg summary_txt "$SUMMARY_TXT" --arg summary_json "$SUMMARY_JSON" \
    --arg status "$json_status" --arg claimed "$json_claimed_status" --argjson aligned "$json_tracker_alignment_ok" --argjson criteria "$criteria" \
    --slurpfile closure "$WORK_DIR/generator_closure.json" --slurpfile conformance "$conformance_json" \
    '{gate: "json_parser_family_status_gate", version: 1, generated_at_utc: $generated_at_utc, state_dir: $state_dir, summary_txt: $summary_txt, summary_json: $summary_json,
      families: [{family: "json", status: $status, claimed_status: $claimed, tracker_alignment_ok: $aligned, closure_criteria: $criteria}],
      generator_closure: $closure[0], conformance: $conformance[0]}' >"$SUMMARY_JSON"
{
    echo "JSON Parser Family Status Gate Summary"
    echo "state_dir: $STATE_DIR"
    echo "generated_at_utc: $generated_at_utc"
    echo "summary_json: $SUMMARY_JSON"
    echo "json_status: $json_status"
    echo "json_tracker_status: $json_claimed_status"
    echo "json_tracker_alignment_ok: $json_tracker_alignment_ok"
    echo "json_final_targets: $json_final_targets"
    echo "json_unmet_closure_criteria_count: ${#unmet[@]}"
    echo "json_primary_unmet_closure_criterion: ${unmet[0]:-<none>}"
    jq -r '.[] | "json_criterion: \(.criterion) met=\(.met) observed=\(.observed)"' <<<"$criteria"
} >"$SUMMARY_TXT"
cat "$SUMMARY_TXT"
if [[ "$json_tracker_alignment_ok" != true ]]; then
    echo "error: json status: computed '$json_status', the register claims '$json_claimed_status'" >&2
    exit 1
fi
echo "JSON-FAMILY-STATUS: OK status='$json_status' unmet=${#unmet[@]}"
