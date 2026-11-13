#!/usr/bin/env bash
# SVPP-EXPANSION.9.3(d) part 3, step 2 — the single reading's two forms on the entry clock's three lists, in ONE release
# test binary of the mini tree: `once` tells a conditional's optional pieces and keywords from the text ahead (the form
# the expander runs), `once_speculated` takes them from the grammar's rules through the parser's speculative entry.
# First a digest run (a value check, not clocked), then the clocked rounds. Read the result with read_clock.py.
# Usage: run_clock.sh <test binary> [rounds, default 5]      scratch and output: PGEN_PIECES_OUT (default rust/target/svpp93/pieces)
# The lists are the entry clock's (../../engine_universal_services/l5_consumer_entry/README.md, under rust/target/svpp93/l5).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../.." && pwd)"
BIN="${1:?the release test binary (two_readings.sh build prints its path)}"
ROUNDS="${2:-5}"
OUT="${PGEN_PIECES_OUT:-$ROOT/rust/target/svpp93/pieces}"
CLOCK="$ROOT/docs/tasks/artifacts/engine_universal_services/l5_consumer_entry/entry_clock.sh"
LISTS="$ROOT/rust/target/svpp93/l5"
mkdir -p "$OUT"
export PGEN_L5_OUT="$OUT" PGEN_L5_MODES="once once_speculated"
echo "binary $(shasum -a 256 "$BIN" | cut -c1-12) load $(sysctl -n vm.loadavg)"
for list in plain uvm_macros uvm_src; do
  PGEN_SVPP_ENTRY_DIGEST=1 bash "$CLOCK" 1 "$OUT/digest_$list.tsv" sv_2023 "$LISTS/$list.list" 1 cand="$BIN" >/dev/null
  awk -F'\t' -v L="$list" '!/^#/ {print "DIGEST", L, $3, "tiled=" $4, "not_tiled=" $5, "items=" $6, $12}' "$OUT/digest_$list.tsv"
done
for list in plain uvm_macros uvm_src; do
  bash "$CLOCK" "$ROUNDS" "$OUT/clock_$list.tsv" sv_2023 "$LISTS/$list.list" 3 cand="$BIN" >/dev/null
done
echo "CLOCK-DONE: python3 $HERE/read_clock.py $OUT"
