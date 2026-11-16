#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.51 — what the preprocess-then-parse pipeline does with a character outside ASCII (here U+00E9, two
# bytes in UTF-8) at each place it can stand, under each reader of the service. One line per text and reader: the probe's
# exit code and either the place it panicked or its verdict.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017]
# Exit codes of the probe: 0 passed, 1 the parser refused the expanded text, 3 the preprocessor refused, 101 a panic.
# Scratch: PGEN_NONASCII_OUT (default rust/target/svpp_nonascii).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../.." && pwd)"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${PGEN_NONASCII_OUT:-rust/target/svpp_nonascii}"
REL="${HERE#"$ROOT"/}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
panics=0
# the preprocessor grammar's own parser, with no expansion
for text in "$REL"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  "$PROBE" --parse systemverilog_preprocessor "$text" --profile "$PROFILE" >"$OUT/$name.parser.log" 2>&1
  rc=$?
  [ "$rc" = 101 ] && panics=$((panics + 1))
  printf 'NON-ASCII-PARSER: text=%s rc=%s\n' "$name" "$rc"
done
for text in "$REL"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  for reader in tree stage; do
    "$PROBE" --parse systemverilog "$text" --profile "$PROFILE" --preprocess --expander "$reader" >"$OUT/$name.$reader.log" 2>&1
    rc=$?
    if [ "$rc" = 101 ]; then
      panics=$((panics + 1))
      what="$(grep -o 'panicked at [^:]*:[0-9]*:[0-9]*' "$OUT/$name.$reader.log" | head -n 1 | sed -e "s#$ROOT/##")"
    else
      what="$(tail -n 1 "$OUT/$name.$reader.log" | sed -e "s#$ROOT/##g" -e "s#$REL/texts/##g" | cut -c1-170)"
    fi
    printf 'NON-ASCII: text=%s reader=%s rc=%s %s\n' "$name" "$reader" "$rc" "$what"
  done
done
echo "NON-ASCII-TOTAL: profile=$PROFILE texts=$(ls "$REL"/texts/*.sv | wc -l | tr -d ' ') panics=$panics"
