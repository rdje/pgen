#!/usr/bin/env bash
# json_conformance_gate.sh - the JSON parser against the standards and against the outside suite (JSON-RFC8259.4, .8).
#
# Two banks, read through `parseability_probe`, the way a file reaches the parser (its encoding is read too):
#   rows   rust/test_data/json_conformance/standard_rows.tsv: texts written by hand from the sentences of RFC 8259, ECMA-404 and RFC 4627, each
#          with its verdict under both profiles;
#   suite  json_corpus_bundle/third_party/upstream/JSONTestSuite: a third party's files. The prefix of a name is the verdict: y_ accept, n_ refuse,
#          i_ the implementation's choice; the count of accepted i_ files is pinned, so a change of it is seen.
# The same two banks are tests of the library suite (rust/src/families/json.rs), through the registry.
#
# The gate writes summary.txt and summary.json. `full_pass` in the JSON is what leg 3 of the done bar reads (done_bar_family_register_v0.json).
# Env: PGEN_JSON_CONFORMANCE_STATE_DIR; PGEN_PARSEABILITY_PROBE names a built probe and skips the build.
# Exit 0: every verdict as the banks say. Exit 1: some not. Exit 2: a bank or the probe could not be read.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"
STATE_DIR="${PGEN_JSON_CONFORMANCE_STATE_DIR:-$RUST_DIR/target/json_conformance_gate}"
LOG_DIR="$STATE_DIR/logs"
SUMMARY_TXT="$STATE_DIR/summary.txt"
SUMMARY_JSON="$STATE_DIR/summary.json"
ROWS_READER="$ROOT_DIR/docs/tasks/artifacts/json_rfc8259/read_the_rows.py"
SUITE_READER="$ROOT_DIR/json_corpus_bundle/scripts/run_json_corpus.sh"
# what the two banks hold; a bank that loses a text must not pass for a whole one
ROWS_EXPECTED=264
SUITE_Y_EXPECTED=95
SUITE_N_EXPECTED=188
SUITE_I_ACCEPTED_EXPECTED=21

refuse() { echo "error: json_conformance_gate: $1" >&2; exit 2; }
for tool in jq python3; do command -v "$tool" >/dev/null 2>&1 || refuse "required tool '$tool' is not available in PATH"; done
for file in "$ROWS_READER" "$SUITE_READER"; do [[ -f "$file" ]] || refuse "missing '$file'"; done
mkdir -p "$LOG_DIR"
rm -f "$SUMMARY_TXT" "$SUMMARY_JSON"

probe="${PGEN_PARSEABILITY_PROBE:-}"
if [[ -z "$probe" ]]; then
    probe="$RUST_DIR/target/debug/parseability_probe"
    (cd "$RUST_DIR" && cargo build --features "generated_parsers ebnf_dual_run" --bin parseability_probe) >"$LOG_DIR/build.log" 2>&1 \
        || { tail -n 40 "$LOG_DIR/build.log" >&2; refuse "the probe does not build (log: $LOG_DIR/build.log)"; }
fi
[[ -x "$probe" ]] || refuse "no executable probe at '$probe'"

rows_rc=0
python3 "$ROWS_READER" "$probe" >"$LOG_DIR/rows.log" 2>&1 || rows_rc=$?
(( rows_rc <= 1 )) || { tail -n 20 "$LOG_DIR/rows.log" >&2; refuse "the rows of the standards could not be read (log: $LOG_DIR/rows.log)"; }
PGEN_PARSEABILITY_PROBE="$probe" bash "$SUITE_READER" --tsv "$STATE_DIR/suite.tsv" >"$LOG_DIR/suite.log" 2>&1 \
    || { tail -n 20 "$LOG_DIR/suite.log" >&2; refuse "the suite could not be read (log: $LOG_DIR/suite.log)"; }

rows_value() { # PROFILE FIELD
    local value
    value="$(sed -n "s/^JSON-ROWS: standard=$1 .* $2=\([0-9]*\).*/\1/p" "$LOG_DIR/rows.log")"
    [[ "$value" =~ ^[0-9]+$ ]] || refuse "no '$2' of '$1' in $LOG_DIR/rows.log"
    printf '%s' "$value"
}
suite_count() { awk -F'\t' -v class="$1" -v outcome="$2" '$2 == class && (outcome == "" || $3 == outcome) { n++ } END { print n + 0 }' "$STATE_DIR/suite.tsv"; }

rows_total="$(rows_value rfc_8259 rows)"
right_8259="$(rows_value rfc_8259 right)"
right_4627="$(rows_value rfc_4627 right)"
y_total="$(suite_count y "")"; y_accepted="$(suite_count y accept)"
n_total="$(suite_count n "")"; n_refused="$(suite_count n reject)"
i_total="$(suite_count i "")"; i_accepted="$(suite_count i accept)"; i_refused="$(suite_count i reject)"

full_pass=false
if [[ "$rows_total" == "$ROWS_EXPECTED" && "$right_8259" == "$rows_total" && "$right_4627" == "$rows_total" \
   && "$y_total" == "$SUITE_Y_EXPECTED" && "$y_accepted" == "$y_total" && "$n_total" == "$SUITE_N_EXPECTED" && "$n_refused" == "$n_total" \
   && "$i_accepted" == "$SUITE_I_ACCEPTED_EXPECTED" && $((i_accepted + i_refused)) == "$i_total" ]]; then
    full_pass=true
fi
generated_at_utc="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
jq -n --arg generated_at_utc "$generated_at_utc" --arg state_dir "$STATE_DIR" --arg summary_txt "$SUMMARY_TXT" --arg summary_json "$SUMMARY_JSON" \
    --argjson full_pass "$full_pass" --argjson rows "$rows_total" --argjson right_8259 "$right_8259" --argjson right_4627 "$right_4627" \
    --argjson y "$y_total" --argjson y_ok "$y_accepted" --argjson n "$n_total" --argjson n_ok "$n_refused" \
    --argjson i "$i_total" --argjson i_accepted "$i_accepted" --argjson i_refused "$i_refused" \
    '{gate: "json_conformance_gate", version: 1, generated_at_utc: $generated_at_utc, state_dir: $state_dir, summary_txt: $summary_txt, summary_json: $summary_json,
      full_pass: $full_pass,
      standard_rows: {rows: $rows, right_rfc_8259: $right_8259, right_rfc_4627: $right_4627},
      external_suite: {name: "JSONTestSuite", must_accept: $y, accepted: $y_ok, must_refuse: $n, refused: $n_ok,
                       implementation_defined: $i, implementation_defined_accepted: $i_accepted, implementation_defined_refused: $i_refused}}' >"$SUMMARY_JSON"
line="rows=$rows_total right_rfc_8259=$right_8259 right_rfc_4627=$right_4627 suite_y=$y_accepted/$y_total suite_n=$n_refused/$n_total suite_i_accepted=$i_accepted/$i_total full_pass=$full_pass"
{
    echo "JSON Conformance Gate Summary"
    echo "state_dir: $STATE_DIR"
    echo "generated_at_utc: $generated_at_utc"
    echo "summary_json: $SUMMARY_JSON"
    echo "full_pass: $full_pass"
    echo "result: $line"
} >"$SUMMARY_TXT"
if [[ "$full_pass" != true ]]; then
    echo "JSON-CONFORMANCE: FAILED $line" >&2
    grep -hE 'wrongly=[1-9]' "$LOG_DIR/rows.log" >&2 || true
    awk -F'\t' '($2 == "y" && $3 != "accept") || ($2 == "n" && $3 != "reject") || ($2 == "i" && $3 != "accept" && $3 != "reject")' "$STATE_DIR/suite.tsv" >&2
    exit 1
fi
echo "JSON-CONFORMANCE: OK $line"
