#!/usr/bin/env bash
# SVPP-EXPANSION.9.3(d) part 3 — whole-unit cost of the tree reader against the stage, on the
# pinned release probe, read three ways per run: user seconds, cycles elapsed, instructions retired.
# One process at a time. Rounds alternate stage / tree / bare so host drift lands on all three.
# Usage: reading.sh <rounds> <out.tsv> <profile> <file>...
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../.." && pwd)"
cd "$ROOT"
rounds="$1"
out="$2"
profile="$3"
shift 3
OUT="${PGEN_WHOLE_UNIT_OUT:-rust/target/svpp93/p14}"
PROBE="${PGEN_ROW_PROBE:-rust/target/release/parseability_probe}"
mkdir -p "$OUT"
ROW="$HERE/row.sh"

used_pct() {
  vm_stat | awk -v mem="$(sysctl -n hw.memsize)" '
    /page size of/ { for (i = 1; i <= NF; i++) if ($i == "of") ps = $(i + 1) }
    /^Anonymous pages:/ { gsub(/[^0-9]/, "", $3); a = $3 }
    /^Pages purgeable:/ { gsub(/[^0-9]/, "", $3); p = $3 }
    /^Pages wired down:/ { gsub(/[^0-9]/, "", $4); w = $4 }
    /^Pages occupied by compressor:/ { gsub(/[^0-9]/, "", $5); c = $5 }
    END { printf "%d", (a - p + w + c) * ps * 100 / mem }'
}
host_line() {
  printf '# host %s load=%s used_pct=%s cargo=%s rustc=%s\n' "$(date '+%Y-%m-%d %H:%M:%S')" \
    "$(sysctl -n vm.loadavg | tr -d '{}' | awk '{print $1"/"$2"/"$3}')" "$(used_pct)" \
    "$(pgrep -x cargo | wc -l | tr -d ' ')" "$(pgrep -x rustc | wc -l | tr -d ' ')"
}
bare() { # bare <pp file> <tag> <origin file>
  local pp="$1" tag="$2" origin="$3" verdict
  /usr/bin/time -l -p sh -c 'o="$1"; e="$2"; shift 2; exec "$@" >"$o" 2>"$e"' sh \
    "$OUT/${tag}_bare.out" "$OUT/${tag}_bare.err" \
    "$PROBE" --parse systemverilog "$pp" --profile "$profile" 2>"$OUT/${tag}_bare.time" || true
  verdict="$(grep -ohE 'parse_full (passed|rejected)' "$OUT/${tag}_bare.out" "$OUT/${tag}_bare.err" | head -1 | tr ' ' '_')"
  [ -n "$verdict" ] || verdict="NO_VERDICT_LINE"
  printf 'bare\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$verdict" \
    "$(awk '$1=="user" {print $2}' "$OUT/${tag}_bare.time")" \
    "$(awk '$1=="sys" {print $2}' "$OUT/${tag}_bare.time")" \
    "$(awk '$1=="real" {print $2}' "$OUT/${tag}_bare.time")" \
    "$(awk 'index($0,"instructions retired") {print $1}' "$OUT/${tag}_bare.time")" \
    "$(awk 'index($0,"cycles elapsed") {print $1}' "$OUT/${tag}_bare.time")" \
    "$(awk 'index($0,"peak memory footprint") {print $1}' "$OUT/${tag}_bare.time")" \
    "$(wc -c <"$pp" | tr -d ' ')" "$origin"
}

{
  printf '# probe_sha256 %s\n' "$(shasum -a 256 "$PROBE" | cut -d' ' -f1)"
  printf '# profile %s rounds %s\n' "$profile" "$rounds"
  host_line
} >"$out"
n=0
for file in "$@"; do
  n=$((n + 1))
  tag="u${n}"
  for round in $(seq 1 "$rounds"); do
    host_line >>"$out"
    "$ROW" stage "$profile" "$file" "$tag" | sed "s/^/${round}	/" >>"$out"
    "$ROW" tree "$profile" "$file" "$tag" | sed "s/^/${round}	/" >>"$out"
    if cmp -s "$OUT/${tag}_stage.pp.sv" "$OUT/${tag}_tree.pp.sv"; then
      printf '# cmp round=%s SAME_PP_BYTES %s\n' "$round" "$file" >>"$out"
    else
      printf '# cmp round=%s DIFFERENT_PP_BYTES %s\n' "$round" "$file" >>"$out"
    fi
    bare "$OUT/${tag}_stage.pp.sv" "$tag" "$file" | sed "s/^/${round}	/" >>"$out"
  done
done
host_line >>"$out"
echo "reading: wrote $out"
