#!/usr/bin/env bash
# The regex parser's performance guardrail for a release (the standing rule since RGX-0078): the candidate's
# `regex_perf_probe` against a preserved base probe, on the PCRE2 oracle's patterns, in interleaved sweeps
# base1 -> cand1 -> base2 -> cand2 under the memory guard. The form of docs/tasks/artifacts/rgx0089_backspace/run_ab_0089.sh,
# with its three constants as arguments (REGEX-PCRE2-FIDELITY ROUTED-IN-5, part 3, 2026-11-22: the oracle has 2,309 cells
# since part 2, so a floor measured on 2,189 cells is no custody reference any more; adjudicate.py holds the two base
# sweeps to each other instead).
#
#   run_ab.sh BASE_PROBE CAND_PROBE OUT_DIR
#     BASE_PROBE  a preserved probe (preserved_probes/regex_perf_probe_<tag>_<sha8>): its sha256 must begin with <sha8>
#     CAND_PROBE  the candidate, built after grammars/regex.ebnf and generated/regex_parser.rs:
#                 (cd rust && CARGO_TARGET_DIR=target/regex_perf_build cargo build --release \
#                      --features "generated_parsers mimalloc_perf" --bin regex_perf_probe)
#     OUT_DIR     where the four sweeps and custody.txt go (under rust/target: local outputs, never tracked)
# Then: python3 adjudicate.py OUT_DIR [--expected-flips LINE,LINE,…]
set -euo pipefail

SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ROOT=$(cd "$SCRIPT_DIR/../../../../.." && pwd)
[ $# -eq 3 ] || { echo "usage: run_ab.sh BASE_PROBE CAND_PROBE OUT_DIR" >&2; exit 2; }
BASE="$1"; CAND="$2"; OUT="$3"
CORPUS="$ROOT/regex_corpus_bundle/corpus/pcre2/canonical/pcre2_compile_oracle_cases.jsonl"
GUARD=("$ROOT/scripts/run_with_memory_guard.sh" --budget-mb 12288 --floor-pct 10 --timeout-s 7200)

sha256() { shasum -a 256 "$1" | awk '{print $1}'; }
for f in "$BASE" "$CAND" "$CORPUS"; do [ -f "$f" ] || { echo "REFUSE: missing $f" >&2; exit 2; }; done
base_sha=$(sha256 "$BASE")
want=$(basename "$BASE" | sed 's/.*_//')
[[ "$base_sha" == "$want"* ]] || { echo "REFUSE: base sha $base_sha does not begin with the name's $want" >&2; exit 2; }
for src in "$ROOT/grammars/regex.ebnf" "$ROOT/generated/regex_parser.rs"; do
    [[ "$CAND" -nt "$src" ]] || { echo "REFUSE: the candidate probe is older than $src" >&2; exit 2; }
done
case "$OUT" in "$ROOT"/rust/target/*|rust/target/*) ;; *) echo "REFUSE: OUT_DIR must be under rust/target" >&2; exit 2 ;; esac
mkdir -p "$OUT"
{
    echo "base=$BASE"
    echo "base_sha=$base_sha"
    echo "candidate_sha=$(sha256 "$CAND")"
    echo "candidate_regex_artifact_sha=$(sha256 "$ROOT/generated/regex_parser.rs")"
    echo "corpus_sha=$(sha256 "$CORPUS")"
    echo "corpus_cells=$(grep -c . "$CORPUS")"
    echo "started_at=$(date '+%Y-%m-%d %H:%M:%S')"
} > "$OUT/custody.txt"

snapshot() {
    ps aux | awk '$3 > 50 {print $2, $3, $11}' >> "$OUT/load_snapshots.txt"
    echo "--- $1 $(date '+%Y-%m-%d %H:%M:%S')" >> "$OUT/load_snapshots.txt"
}
sweep() {
    local probe=$1 tag=$2
    snapshot "before_$tag"
    "${GUARD[@]}" -- caffeinate -i "$probe" --corpus-jsonl "$CORPUS" --out-jsonl "$OUT/corpus_${tag}.jsonl" \
        > "$OUT/corpus_${tag}_stdout.txt" 2>&1
    snapshot "after_$tag"
    echo "sweep $tag: $(grep -c . "$OUT/corpus_${tag}.jsonl") rows"
}
: > "$OUT/load_snapshots.txt"
sweep "$BASE" base1
sweep "$CAND" cand1
sweep "$BASE" base2
sweep "$CAND" cand2
echo "completed_at=$(date '+%Y-%m-%d %H:%M:%S')" >> "$OUT/custody.txt"
echo "REGEX-PERF-AB: COMPLETE out=$OUT"
