#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.50 — how the preprocess-then-parse pipeline reads a 1800-2023 triple-quoted string outside an
# argument list, under each of the service's two readers. One line per text and reader: the probe's exit code and last
# line, and the expanded text with its line ends shown as `~`.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2023]
# Scratch: PGEN_TQS_OUT (default rust/target/svpp_tqs). The probe's exit code: 0 passed, 1 the parser refused the expanded
# text, 3 the preprocessor refused.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../.." && pwd)"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2023}"
OUT="${PGEN_TQS_OUT:-rust/target/svpp_tqs}"
REL="${HERE#"$ROOT"/}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
# the preprocessor grammar's own parser, with no expansion: does it accept the text?
for text in "$REL"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  "$PROBE" --parse systemverilog_preprocessor "$text" --profile "$PROFILE" >"$OUT/$name.parser.log" 2>&1
  printf 'TRIPLE-QUOTED-PARSER: text=%s rc=%s %s\n' "$name" "$?" "$(tail -n 1 "$OUT/$name.parser.log" | sed -e "s#$ROOT/##g" -e "s#$REL/texts/##g" | cut -c1-110)"
done
for text in "$REL"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  for reader in tree stage; do
    rm -f "$OUT/$name.$reader.txt"
    "$PROBE" --parse systemverilog "$text" --profile "$PROFILE" --preprocess --expander "$reader" \
      --emit-preprocessed "$OUT/$name.$reader.txt" >"$OUT/$name.$reader.log" 2>&1
    rc=$?
    last="$(tail -n 1 "$OUT/$name.$reader.log" | sed -e "s#$ROOT/##g" -e "s#$REL/texts/##g" | cut -c1-280)"
    expanded=""
    [ -f "$OUT/$name.$reader.txt" ] && expanded="$(grep -v '^$' "$OUT/$name.$reader.txt" | tr '\n' '~' | cut -c1-120)"
    printf 'TRIPLE-QUOTED: text=%s reader=%s rc=%s %s | expanded: %s\n' "$name" "$reader" "$rc" "$last" "$expanded"
  done
done
