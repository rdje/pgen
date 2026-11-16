#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.52 — what the preprocess-then-parse pipeline does with a `" macro string (or a string) that spans
# two lines of a macro's text, under each reader of the service. One line per text and reader: the probe's exit code and
# the expanded text, a line end written `~`.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017]
# Exit codes of the probe: 0 passed, 1 the parser refused the expanded text, 3 the preprocessor refused, 101 a panic.
# Scratch: PGEN_MSLINES_OUT (default rust/target/svpp_macro_string_lines).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${PGEN_MSLINES_OUT:-rust/target/svpp_macro_string_lines}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
kept=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  for reader in tree stage; do
    rm -f "$OUT/$name.$reader.out"
    "$PROBE" --parse systemverilog "$text" --profile "$PROFILE" --preprocess --expander "$reader" --emit-preprocessed "$OUT/$name.$reader.out" >"$OUT/$name.$reader.log" 2>&1
    rc=$?
    if [ -f "$OUT/$name.$reader.out" ]; then
      expanded="$(tr '\n' '~' < "$OUT/$name.$reader.out" | cut -c1-150)"
      grep -q '//' "$OUT/$name.$reader.out" && case "$name" in f1_*|f3_*|f4_*) kept=$((kept + 1));; esac
    else
      expanded="(none) $(tail -n 1 "$OUT/$name.$reader.log" | sed -e "s#$ROOT/##g" | cut -c1-150)"
    fi
    printf 'MACRO-STRING-LINES: text=%s reader=%s rc=%s expanded=%s\n' "$name" "$reader" "$rc" "$expanded"
  done
done
echo "MACRO-STRING-LINES-TOTAL: profile=$PROFILE texts=$(ls "$HERE"/texts/*.sv | wc -l | tr -d ' ') readings_that_keep_a_comment=$kept"
