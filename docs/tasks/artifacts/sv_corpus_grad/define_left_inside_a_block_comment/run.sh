#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.62 (ledger SVPP-0058) — a `define whose line ends inside a block comment, as the preprocessor
# parser reads it and as each reader of the preprocessing service reads it. Three readings per text: the parser alone
# (`--parse systemverilog_preprocessor`), then the preprocess-then-parse pipeline under the default reader (`tree`) and
# under the older one (`stage`).
# What the standard says is one per edition. 1364-2005 and 1800-2017 (22.5.1): "The first newline character not preceded
# by a backslash shall end the macro text", and the text "shall not be split across" a comment: the define is refused.
# 1800-2023 (22.5.1): "A newline character that is not contained in a triple-quoted string literal or in a block comment
# and is not preceded by a backslash shall end the macro text": the comment carries the line, and the define is read.
# So `as_the_standard_reads` is, under the profiles verilog_2005 and sv_2017: the parser refuses the text, and a reader
# refuses it with the words of that clause (exit code 3). Under the 1800-2023 profiles: the parser accepts it, and the
# expanded text holds what the last column of the README's table shows.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017] [scratch directory]
# Exit codes of the probe: 0 passed, 1 the parser refused, 3 the preprocessor refused, 101 a panic.
# The scratch directory (default rust/target/svpp_define_left_inside_a_block_comment/<profile>) is created; nothing in
# it is removed.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${3:-rust/target/svpp_define_left_inside_a_block_comment/$PROFILE}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
case "$PROFILE" in verilog_2005|sv_2017) EDITION=older ;; *) EDITION=2023 ;; esac
REFUSAL='a block comment opened in the macro text is not closed before the text ends'
# under the 1800-2023 profiles: what the expanded text holds
wanted() {
  case "$1" in
    t01_*|t03_*) printf '%s' 'w = 1 ' ;;
    t02_*) printf '%s' 'wire w;' ;;
    t04_*) printf '%s' '+ 2;' ;;
  esac
}
as_wanted=0; readings=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  rel="${text#"$ROOT"/}"
  stamp="$(date +%s).$$"
  "$PROBE" --parse systemverilog_preprocessor "$rel" --profile "$PROFILE" >"$OUT/$name.parser.$stamp.log" 2>&1
  rc=$?
  holds=no
  if [ "$EDITION" = older ]; then [ "$rc" = 1 ] && holds=yes; else [ "$rc" = 0 ] && holds=yes; fi
  [ "$holds" = yes ] && as_wanted=$((as_wanted + 1)); readings=$((readings + 1))
  printf 'DEFINE-IN-A-COMMENT: text=%s reading=parser rc=%s as_the_standard_reads=%s\n' "$name" "$rc" "$holds"
  for reader in tree stage; do
    out="$OUT/$name.$reader.$stamp.out"
    "$PROBE" --parse systemverilog "$rel" --profile "$PROFILE" --preprocess --expander "$reader" --emit-preprocessed "$out" >"$out.log" 2>&1
    rc=$?
    if [ -f "$out" ]; then
      expanded="$(tr '\n' '~' < "$out" | cut -c1-120)"
    else
      expanded="(none) $(tail -n 1 "$out.log" | sed -e "s#$ROOT/##g" -e 's#^.*\.sv:[0-9]*: ##' | cut -c1-110)"
    fi
    holds=no
    if [ "$EDITION" = older ]; then
      [ "$rc" = 3 ] && grep -qF -- "$REFUSAL" "$out.log" && holds=yes
    else
      [ -f "$out" ] && grep -qF -- "$(wanted "$name")" "$out" && holds=yes
    fi
    [ "$holds" = yes ] && as_wanted=$((as_wanted + 1)); readings=$((readings + 1))
    printf 'DEFINE-IN-A-COMMENT: text=%s reading=%s rc=%s as_the_standard_reads=%s expanded=%s\n' "$name" "$reader" "$rc" "$holds" "$expanded"
  done
done
echo "DEFINE-IN-A-COMMENT-TOTAL: profile=$PROFILE texts=$(ls "$HERE"/texts/*.sv | wc -l | tr -d ' ') readings=$readings readings_as_the_standard_reads=$as_wanted"
