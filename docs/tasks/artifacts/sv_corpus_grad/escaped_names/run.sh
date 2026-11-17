#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.54 — a backslash in macro text, an escaped identifier in an actual and in source text, and a
# string literal continued over a line, as the preprocess-then-parse pipeline reads them under each reader of the
# service (ledger SVPP-0049, SVPP-0050, SVPP-0053, SVPP-0054). One line per text and reader: the probe's exit code and
# the expanded text, a line end written `~`.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017] [scratch directory]
# Exit codes of the probe: 0 passed, 1 the parser refused the expanded text, 3 the preprocessor refused, 101 a panic.
# The scratch directory (default rust/target/svpp_escaped_names/<profile>) is created; nothing in it is removed.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${3:-rust/target/svpp_escaped_names/$PROFILE}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
refused=0; parser_refuses=0; cut=0; passed=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  rel="${text#"$ROOT"/}"
  for reader in tree stage; do
    out="$OUT/$name.$reader.$(date +%s).$$.out"
    "$PROBE" --parse systemverilog "$rel" --profile "$PROFILE" --preprocess --expander "$reader" --emit-preprocessed "$out" >"$out.log" 2>&1
    rc=$?
    if [ -f "$out" ]; then
      expanded="$(tr '\n' '~' < "$out" | cut -c1-150)"
      # e06: the escaped identifier of the actual, whole or cut at its two slashes
      case "$name" in e06_*) grep -qF '\p//q' "$out" || cut=$((cut + 1)) ;; esac
    else
      expanded="(none) $(tail -n 1 "$out.log" | sed -e "s#$ROOT/##g" | cut -c1-170)"
    fi
    [ "$rc" = 0 ] && passed=$((passed + 1))
    [ "$rc" = 3 ] && refused=$((refused + 1))
    [ "$rc" = 1 ] && parser_refuses=$((parser_refuses + 1))
    printf 'ESCAPED-NAMES: text=%s reader=%s rc=%s expanded=%s\n' "$name" "$reader" "$rc" "$expanded"
  done
done
echo "ESCAPED-NAMES-TOTAL: profile=$PROFILE texts=$(ls "$HERE"/texts/*.sv | wc -l | tr -d ' ') readings_that_pass=$passed readings_the_preprocessor_refuses=$refused readings_the_parser_refuses=$parser_refuses readings_with_the_actual_cut=$cut"
