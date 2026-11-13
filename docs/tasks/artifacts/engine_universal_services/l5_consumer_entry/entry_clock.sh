#!/usr/bin/env bash
# ENGINE-UNIVERSAL-SERVICES.121 L5 — the same files read through the svpp grammar's two entries, in each of the
# test binaries named: `file` (the entry rule once per file) and `items` (pp_item once per item, the expander's
# loop). One process per reading, read three ways from /usr/bin/time -l. Rounds alternate binary and mode.
# Prints one TSV line per run:
#   round  binary  mode  tiled  not_tiled  items  bytes  parse_ms  cpu_s  cycles  instructions  digest
# PGEN_SVPP_ENTRY_DIGEST=1 in the environment turns the item digest on (a value check, not a clocked run).
# PGEN_L5_MODES names the modes read (default "file items"). "once once_speculated" reads the expander's single
# reading in its two forms (SVPP-EXPANSION.9.3(d) part 3, step 2): a conditional's optional pieces and keywords
# told from the text ahead, or taken from the grammar's rules through the parser's speculative entry.
# Usage: entry_clock.sh <rounds> <out.tsv> <profile> <list> <repeat> <name=test binary> [<name=test binary> ...]
# The list holds one path per line: repo-relative under stimuli/, absolute otherwise.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../.." && pwd)"
rounds="$1"; out="$2"; profile="$3"; list="$4"; repeat="$5"
shift 5
SCRATCH="${PGEN_L5_OUT:-$ROOT/rust/target/svpp93/l5}"
mkdir -p "$SCRATCH"
cd "$ROOT/rust/target/engine_mini/rust" || exit 2
{
  printf '# profile %s rounds %s repeat %s list %s (%s files)\n' "$profile" "$rounds" "$repeat" "$(basename "$list")" \
    "$(grep -c . "$list")"
  for pair in "$@"; do
    printf '# binary %s sha256 %s\n' "${pair%%=*}" "$(shasum -a 256 "${pair#*=}" | cut -c1-12)"
  done
  printf '# load %s\n' "$(sysctl -n vm.loadavg | tr -d '{}' | awk '{print $1"/"$2"/"$3}')"
} >"$out"
for round in $(seq 1 "$rounds"); do
  for pair in "$@"; do
    name="${pair%%=*}"; bin="${pair#*=}"
    for mode in ${PGEN_L5_MODES:-file items}; do
      PGEN_SVPP_ENTRY_LIST="$list" PGEN_SVPP_ENTRY_PROFILE="$profile" PGEN_SVPP_ENTRY_MODE="$mode" \
        PGEN_SVPP_ENTRY_REPEAT="$repeat" /usr/bin/time -l -p sh -c 'o="$1"; shift; exec "$@" >"$o" 2>&1' sh \
        "$SCRATCH/entry_run.out" "$bin" clock_entry --ignored --nocapture --test-threads 1 2>"$SCRATCH/entry_run.time"
      line="$(grep -o 'SVPP-ENTRY-CLOCK.*' "$SCRATCH/entry_run.out" | head -1)"
      f() { printf '%s\n' "$line" | tr ' ' '\n' | awk -F= -v k="$1" '$1==k {print $2}'; }
      printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$round" "$name" "$mode" \
        "$(f tiled)" "$(f not_tiled)" "$(f items)" "$(f bytes)" "$(f parse_ms)" \
        "$(awk '$1=="user" {u=$2} $1=="sys" {s=$2} END {printf "%.2f", u + s}' "$SCRATCH/entry_run.time")" \
        "$(awk 'index($0,"cycles elapsed") {print $1}' "$SCRATCH/entry_run.time")" \
        "$(awk 'index($0,"instructions retired") {print $1}' "$SCRATCH/entry_run.time")" "$(f digest)" >>"$out"
    done
  done
done
printf '# load %s\n' "$(sysctl -n vm.loadavg | tr -d '{}' | awk '{print $1"/"$2"/"$3}')" >>"$out"
echo "entry_clock: wrote $out"
