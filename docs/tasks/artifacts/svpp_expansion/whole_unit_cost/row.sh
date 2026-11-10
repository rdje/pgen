#!/usr/bin/env bash
# One corpus row under one reader, with the lane's context, on the pinned release probe.
# Prints one TSV line: reader  verdict  user_s  sys_s  real_s  instructions  cycles  peak_footprint_bytes  pp_bytes  file
# Usage: row.sh <stage|tree> <profile> <repo-relative file> [tag]
# PGEN_WHOLE_UNIT_OUT (scratch directory), PGEN_WHOLE_UNIT_CONTEXT (the lane's context rows), PGEN_ROW_PROBE (the probe).
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../.." && pwd)"
cd "$ROOT"
reader="$1"
profile="$2"
file="$3"
tag="${4:-row}"
OUT="${PGEN_WHOLE_UNIT_OUT:-rust/target/svpp93/p14}"
PROBE="${PGEN_ROW_PROBE:-rust/target/release/parseability_probe}"
CTX="${PGEN_WHOLE_UNIT_CONTEXT:-rust/target/svpp93/context_rows.tsv}"
mkdir -p "$OUT"
[ -f "$CTX" ] || { echo "row.sh: no context rows at $CTX (see README.md)" >&2; exit 2; }

args=()
while IFS=$'\t' read -r _rel flag value; do
  args+=("$flag" "$value")
done < <(grep -F "${file}	" "$CTX" || true)

pp="$OUT/${tag}_${reader}.pp.sv"
rm -f "$pp"
/usr/bin/time -l -p sh -c 'o="$1"; e="$2"; shift 2; exec "$@" >"$o" 2>"$e"' sh \
  "$OUT/${tag}_${reader}.out" "$OUT/${tag}_${reader}.err" \
  "$PROBE" --parse systemverilog "$file" --preprocess --profile "$profile" \
  --expander "$reader" --emit-preprocessed "$pp" ${args[@]+"${args[@]}"} \
  2>"$OUT/${tag}_${reader}.time" || true

verdict="$(grep -ohE 'parse_full (passed|rejected)|preprocess[a-z_ ]*(failed|refused)' \
  "$OUT/${tag}_${reader}.out" "$OUT/${tag}_${reader}.err" | head -1 | tr ' ' '_')"
[ -n "$verdict" ] || verdict="NO_VERDICT_LINE"
t() { awk -v k="$1" '$1==k {print $2}' "$OUT/${tag}_${reader}.time"; }
c() { awk -v k="$1" 'index($0,k) {print $1}' "$OUT/${tag}_${reader}.time"; }
ppb="-"
[ -f "$pp" ] && ppb="$(wc -c <"$pp" | tr -d ' ')"
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$reader" "$verdict" "$(t user)" "$(t sys)" "$(t real)" \
  "$(c 'instructions retired')" "$(c 'cycles elapsed')" "$(c 'peak memory footprint')" "$ppb" "$file"
