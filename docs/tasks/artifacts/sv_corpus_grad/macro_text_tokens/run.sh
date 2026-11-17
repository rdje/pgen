#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.52 — the tokens of macro text beside a `" macro string, a paste, a block comment and a string
# literal, as the preprocess-then-parse pipeline reads them under each reader of the service (ledger SVPP-0044,
# SVPP-0046, SVPP-0047, SVPP-0048). One line per text and reader: the probe's exit code and the expanded text, a line end
# written `~`.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017] [scratch directory]
# Exit codes of the probe: 0 passed, 1 the parser refused the expanded text, 3 the preprocessor refused, 101 a panic.
# The scratch directory (default rust/target/svpp_macro_text_tokens/<profile>) is created; nothing in it is removed.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${3:-rust/target/svpp_macro_text_tokens/$PROFILE}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
keep=0; unsubstituted=0; refused=0; parser_refuses=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  for reader in tree stage; do
    out="$OUT/$name.$reader.$(date +%s).$$.out"
    "$PROBE" --parse systemverilog "$text" --profile "$PROFILE" --preprocess --expander "$reader" --emit-preprocessed "$out" >"$out.log" 2>&1
    rc=$?
    if [ -f "$out" ]; then
      expanded="$(tr '\n' '~' < "$out" | cut -c1-150)"
      grep -q '// c' "$out" && keep=$((keep + 1))
      grep -q ', p}' "$out" && unsubstituted=$((unsubstituted + 1))
    else
      expanded="(none) $(tail -n 1 "$out.log" | sed -e "s#$ROOT/##g" | cut -c1-150)"
    fi
    [ "$rc" = 3 ] && refused=$((refused + 1))
    [ "$rc" = 1 ] && parser_refuses=$((parser_refuses + 1))
    printf 'MACRO-TEXT-TOKENS: text=%s reader=%s rc=%s expanded=%s\n' "$name" "$reader" "$rc" "$expanded"
  done
done
echo "MACRO-TEXT-TOKENS-TOTAL: profile=$PROFILE texts=$(ls "$HERE"/texts/*.sv | wc -l | tr -d ' ') readings_that_keep_a_comment=$keep readings_with_a_formal_left_as_written=$unsubstituted readings_the_preprocessor_refuses=$refused readings_the_parser_refuses=$parser_refuses"
