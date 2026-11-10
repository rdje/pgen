#!/usr/bin/env bash
# SVPP-EXPANSION.9.3(d) part 3 — does one more conditional nesting level cost the tree reader one more
# reading of the conditional's bytes? The UVM macro headers, concatenated (d0), then wrapped in one, two
# and three more `ifndef groups (d1 .. d3); each read by the stage and by the tree on the release probe.
# Prints one TSV line per run: depth  reader  round  cpu_s  instructions  cycles
# Usage: nesting.sh <rounds> <out.tsv> [profile]
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../.." && pwd)"
cd "$ROOT"
rounds="$1"
out="$2"
profile="${3:-sv_2023}"
OUT="${PGEN_WHOLE_UNIT_OUT:-rust/target/svpp93/p14}"
PROBE="${PGEN_ROW_PROBE:-rust/target/release/parseability_probe}"
mkdir -p "$OUT"
cat stimuli/sv/uvm/uvm-core-2020.3.1/src/macros/*.svh >"$OUT/d0.svh"
for depth in 1 2 3; do
  {
    printf '`ifndef __WRAP%s\n`define __WRAP%s\n' "$depth" "$depth"
    cat "$OUT/d$((depth - 1)).svh"
    printf '\n`endif\n'
  } >"$OUT/d${depth}.svh"
done
{
  printf '# probe_sha256 %s\n' "$(shasum -a 256 "$PROBE" | cut -d' ' -f1)"
  printf '# profile %s rounds %s d0_bytes %s load %s\n' "$profile" "$rounds" "$(wc -c <"$OUT/d0.svh" | tr -d ' ')" \
    "$(sysctl -n vm.loadavg | tr -d '{}' | awk '{print $1"/"$2"/"$3}')"
} >"$out"
for round in $(seq 1 "$rounds"); do
  for depth in 0 1 2 3; do
    for reader in stage tree; do
      /usr/bin/time -l -p sh -c 'exec "$@" >/dev/null 2>&1' sh "$PROBE" --parse systemverilog "$OUT/d${depth}.svh" \
        --preprocess --profile "$profile" --expander "$reader" 2>"$OUT/nesting.time" || true
      printf 'd%s\t%s\t%s\t%s\t%s\t%s\n' "$depth" "$reader" "$round" \
        "$(awk '$1=="user" {u=$2} $1=="sys" {s=$2} END {printf "%.2f", u + s}' "$OUT/nesting.time")" \
        "$(awk 'index($0,"instructions retired") {print $1}' "$OUT/nesting.time")" \
        "$(awk 'index($0,"cycles elapsed") {print $1}' "$OUT/nesting.time")" >>"$out"
    done
  done
done
echo "nesting: wrote $out"
