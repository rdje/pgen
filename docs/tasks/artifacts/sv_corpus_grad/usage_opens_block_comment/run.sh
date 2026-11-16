#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.53 — what the preprocess-then-parse pipeline does with a macro usage whose argument list crosses a line
# inside a block comment, and with the line after it, under each reader of the service. One line per text and reader: the
# probe's exit code and the expanded text, a line end written `~`.
# The total counts the readings that gave no expanded text, and those that expanded the usage written inside a comment.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017]
# Exit codes of the probe: 0 passed, 1 the parser refused the expanded text, 3 the preprocessor refused, 101 a panic.
# Scratch: PGEN_USAGE_COMMENT_OUT (default rust/target/svpp_usage_comment).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${PGEN_USAGE_COMMENT_OUT:-rust/target/svpp_usage_comment}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
refused=0
inside=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  for reader in tree stage; do
    rm -f "$OUT/$name.$reader.out"
    "$PROBE" --parse systemverilog "$text" --profile "$PROFILE" --preprocess --expander "$reader" --emit-preprocessed "$OUT/$name.$reader.out" >"$OUT/$name.$reader.log" 2>&1
    rc=$?
    if [ -f "$OUT/$name.$reader.out" ]; then
      expanded="$(tr '\n' '~' < "$OUT/$name.$reader.out" | cut -c1-150)"
      # the two texts whose comment holds a usage: was it expanded there?
      grep -q '3 + 4 still a comment' "$OUT/$name.$reader.out" && inside=$((inside + 1))
    else
      expanded="(none) $(tail -n 1 "$OUT/$name.$reader.log" | sed -e "s#$ROOT/##g" | cut -c1-150)"
      refused=$((refused + 1))
    fi
    printf 'USAGE-COMMENT: text=%s reader=%s rc=%s expanded=%s\n' "$name" "$reader" "$rc" "$expanded"
  done
done
echo "USAGE-COMMENT-TOTAL: profile=$PROFILE texts=$(ls "$HERE"/texts/*.sv | wc -l | tr -d ' ') readings_with_no_expanded_text=$refused readings_that_expand_a_usage_inside_a_comment=$inside"
