#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.58, .13c.2v.60, .13c.2v.61 and .13c.2v.55 (svpp release 1.0.23; ledger SVPP-0055, SVPP-0056,
# SVPP-0057, SVPP-0051) — an escaped name directly before a backslash-newline, an escaped usage inside a macro string, a
# backslash that ends a line inside a formal list, and a refusal in the rest of a cut line, as the preprocess-then-parse
# pipeline reads them under each reader of the service. One line per text and reader: the probe's exit code, whether the
# expanded text holds what the standard's reading writes (or, for `m01`, whether the refusal is reported at the column
# it stands at), and the expanded text, a line end written `~`.
# One text has two standard readings. `f01` holds a formal list over two lines: 1800-2017 has no sentence against it and
# the text expands; 1800-2023 22.2 holds a directive to one line, so under the profile `sv_2023` the standard's reading is
# the preprocessor's refusal that names the formal list (exit code 3), and a reader that passes the text is not counted.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017] [scratch directory]
# Exit codes of the probe: 0 passed, 1 the parser refused the expanded text, 3 the preprocessor refused, 101 a panic.
# The scratch directory (default rust/target/svpp_escaped_names_before_a_continuation/<profile>) is created; nothing in
# it is removed.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${3:-rust/target/svpp_escaped_names_before_a_continuation/$PROFILE}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
# what each text's expanded text holds under the standard's reading (m01: the origin the refusal is reported at;
# f01 under sv_2023: the words of the refusal)
wanted() {
  case "$1" in
    c01_*|c03_*) printf '%s' 'w = 1' ;;
    c02_*) printf '%s' 'wire w = 1' ;;
    c04_*) printf '%s' '"1  q"' ;;
    s01_*) printf '%s' '"1 q"' ;;
    f01_*) if [ "$PROFILE" = sv_2023 ]; then printf '%s' 'the formal argument list continues on the next line'; else printf '%s' 'w = 2;'; fi ;;
    m01_*) printf '%s' ':2:11]' ;;
  esac
}
passed=0; refused=0; parser_refuses=0; as_wanted=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  rel="${text#"$ROOT"/}"
  for reader in tree stage; do
    out="$OUT/$name.$reader.$(date +%s).$$.out"
    "$PROBE" --parse systemverilog "$rel" --profile "$PROFILE" --preprocess --expander "$reader" --emit-preprocessed "$out" >"$out.log" 2>&1
    rc=$?
    if [ -f "$out" ]; then
      expanded="$(tr '\n' '~' < "$out" | cut -c1-150)"
    else
      expanded="(none) $(tail -n 1 "$out.log" | sed -e "s#$ROOT/##g" | cut -c1-170)"
    fi
    want="$(wanted "$name")"
    holds=no
    case "$name:$PROFILE" in
      m01_*) grep -qF -- "$want" "$out.log" && holds=yes ;;
      f01_*:sv_2023) [ "$rc" = 3 ] && grep -qF -- "$want" "$out.log" && holds=yes ;;
      *) [ -f "$out" ] && grep -qF -- "$want" "$out" && holds=yes ;;
    esac
    [ "$holds" = yes ] && as_wanted=$((as_wanted + 1))
    [ "$rc" = 0 ] && passed=$((passed + 1))
    [ "$rc" = 3 ] && refused=$((refused + 1))
    [ "$rc" = 1 ] && parser_refuses=$((parser_refuses + 1))
    case "$name" in m01_*) expanded="$expanded $(grep -o '\[origin=[^]]*\]' "$out.log" | sed -e "s#$ROOT/##g" | tail -n 1)" ;; esac
    printf 'BEFORE-A-CONTINUATION: text=%s reader=%s rc=%s as_the_standard_reads=%s expanded=%s\n' "$name" "$reader" "$rc" "$holds" "$expanded"
  done
done
echo "BEFORE-A-CONTINUATION-TOTAL: profile=$PROFILE texts=$(ls "$HERE"/texts/*.sv | wc -l | tr -d ' ') readings=$(( $(ls "$HERE"/texts/*.sv | wc -l) * 2 )) readings_as_the_standard_reads=$as_wanted readings_that_pass=$passed readings_the_preprocessor_refuses=$refused readings_the_parser_refuses=$parser_refuses"
