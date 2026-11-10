#!/usr/bin/env bash
# SVPP-EXPANSION.9.3(d) part 3 slice B — the tree's two readings (a conditional read once / parsed whole and
# re-read) held equal over a list of files, then clocked, in ONE release test binary of the mini tree
# (scripts/engine_mini_tree.sh setup systemverilog_preprocessor: only the svpp parser compiled, no pinned binary moves).
# Usage: two_readings.sh build
#        two_readings.sh identity <name> <profile> <list> [context rows]   (absolute paths; the list's rows repo-relative)
#        two_readings.sh clock <profile> <list> <rounds> [context rows]
# Scratch output: PGEN_TWO_READINGS_OUT (default rust/target/svpp93/sb).
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../../.." && pwd)"
HERE="${PGEN_TWO_READINGS_OUT:-$ROOT/rust/target/svpp93/sb}"
mkdir -p "$HERE"
M="$ROOT/rust/target/engine_mini"
GUARD="$ROOT/scripts/run_with_memory_guard.sh"
export CARGO_TARGET_DIR="$M/tgt" PGEN_AST_PIPELINE_BIN="$M/tgt/debug/ast_pipeline"
# one binary, two readings: the comparison is inside the binary, so the profile only has to be an optimised one
export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
BINFILE="$HERE/test_binary.path"

case "${1:-}" in
  build)
    cd "$M/rust" || exit 2
    "$GUARD" --budget-mb 8192 --timeout-s 3600 -- cargo test --offline --release \
      --features "generated_parsers ebnf_dual_run" --lib --no-run --message-format=json \
      >"$HERE/build.json" 2>"$HERE/build.err"
    rc=$?
    grep -E 'memory-guard: (completed|BREACH|refus)|^error' "$HERE/build.err" | tail -3
    python3 - "$HERE/build.json" >"$BINFILE" <<'PY'
import json, sys
path = ""
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if row.get("reason") == "compiler-artifact" and row.get("executable") and row.get("target", {}).get("name") == "pgen" \
            and "lib" in row.get("target", {}).get("kind", []):
        path = row["executable"]
print(path)
PY
    echo "build rc=$rc binary=$(cat "$BINFILE")"
    exit $rc
    ;;
  identity)
    name="$2"; profile="$3"; list="$4"; context="${5:-}"
    bin="$(cat "$BINFILE")"; [ -x "$bin" ] || { echo "no test binary: two_readings.sh build"; exit 2; }
    cd "$M/rust" || exit 2
    export PGEN_SVPP_REPLAY_LIST="$list" PGEN_SVPP_REPLAY_PROFILE="$profile" PGEN_SVPP_REPLAY_OUT="$HERE/identity_${name}.tsv"
    if [ -n "$context" ]; then export PGEN_SVPP_REPLAY_CONTEXT="$context"; else unset PGEN_SVPP_REPLAY_CONTEXT; fi
    "$GUARD" --budget-mb 8192 --timeout-s 7200 -- "$bin" replay_fixtures --ignored --nocapture --test-threads 1 \
      >"$HERE/identity_${name}.log" 2>&1
    rc=$?
    grep -E 'SVPP-EXPANDER-(REPLAY|READINGS)|^test result|panicked|memory-guard: (completed|BREACH|refus)' \
      "$HERE/identity_${name}.log" | cut -c1-400
    echo "identity ${name} rc=$rc DIFFER_rows=$(awk -F'\t' 'NR>1 && $3=="DIFFER"' "$HERE/identity_${name}.tsv" | wc -l | tr -d ' ')"
    exit $rc
    ;;
  clock)
    profile="$2"; list="$3"; rounds="$4"; context="${5:-}"
    bin="$(cat "$BINFILE")"; [ -x "$bin" ] || { echo "no test binary: two_readings.sh build"; exit 2; }
    cd "$M/rust" || exit 2
    export PGEN_SVPP_REPLAY_LIST="$list" PGEN_SVPP_REPLAY_PROFILE="$profile" PGEN_SVPP_REPLAY_OUT="$HERE/clock_scratch.tsv"
    if [ -n "$context" ]; then export PGEN_SVPP_REPLAY_CONTEXT="$context"; else unset PGEN_SVPP_REPLAY_CONTEXT; fi
    printf '# load %s\n' "$(sysctl -n vm.loadavg | tr -d '{}' | awk '{print $1"/"$2"/"$3}')"
    for round in $(seq 1 "$rounds"); do
      for reading in whole once; do
        PGEN_SVPP_REPLAY_CLOCK="$reading" /usr/bin/time -l -p sh -c 'o="$1"; shift; exec "$@" >"$o" 2>&1' sh \
          "$HERE/clock_run.out" "$bin" replay_fixtures --ignored --nocapture --test-threads 1 2>"$HERE/clock_run.time"
        printf '%s\t%s\t%s\tcpu_s=%s\tcycles=%s\tinstructions=%s\n' "$round" "$reading" \
          "$(grep -o 'SVPP-EXPANDER-CLOCK.*' "$HERE/clock_run.out" | cut -c1-120)" \
          "$(awk '$1=="user" {u=$2} $1=="sys" {s=$2} END {printf "%.2f", u + s}' "$HERE/clock_run.time")" \
          "$(awk 'index($0,"cycles elapsed") {print $1}' "$HERE/clock_run.time")" \
          "$(awk 'index($0,"instructions retired") {print $1}' "$HERE/clock_run.time")"
      done
    done
    ;;
  *)
    sed -n '2,8p' "${BASH_SOURCE[0]}"; exit 2
    ;;
esac
