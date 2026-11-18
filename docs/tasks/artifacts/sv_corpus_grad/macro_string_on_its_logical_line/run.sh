#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.56 (ledger SVPP-0052) — a macro string and the line ends of its define, as each reader of the
# preprocessing service reads them. Eight texts; in each a `define holds a `" and a line end, and the last line uses the
# macro in source text (`x `M y`). One line per text and reader: the probe's exit code, whether the reading is the
# standard's, and the expanded text (a line end written `~`) or the refusal.
# The standard's reading is one per edition (the README's table): either the text the macro expands to, or a refusal by
# the preprocessor (exit code 3) that holds the words of the README's last column. The texts are no modules: where the
# preprocessor expands one, the SystemVerilog parser refuses the expanded text (exit code 1), and the reading is judged by
# the text the service wrote.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017] [scratch directory]
# Exit codes of the probe: 0 passed, 1 the parser refused the expanded text, 3 the preprocessor refused, 101 a panic.
# The scratch directory (default rust/target/svpp_macro_string_on_its_logical_line/<profile>) is created; nothing in it is removed.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${3:-rust/target/svpp_macro_string_on_its_logical_line/$PROFILE}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
case "$PROFILE" in sv_2023|sv_2023_tolerant) EDITION=2023 ;; *) EDITION=2017 ;; esac
LONE='a macro-string or paste token'
# Since preprocessing service 1.1.7 (SV-CORPUS-GRAD.13c.2v.64, ledger SVPP-0061) a define that leaves a macro string open is
# refused where it is read, with the sentence on macro text split across a string literal; through 1.1.6 its usage was
# refused, as a token that stands alone. Either is a refusal by the preprocessor, the standard's reading of these texts.
SPLIT='the macro text is split across a string literal'
# the standard's reading of a text under this edition: `text:` and what the expanded text holds, or `refused:` and words
# of the refusal
wanted() {
  case "$1:$EDITION" in
    s1_*:2017) printf '%s' 'refused:a block comment opened in the macro text is not closed before the text ends' ;;
    s2_*:2017) printf '%s' 'refused:the macro text is split across a string literal' ;;
    s1_*:2023|s2_*:2023|s3_*|s4_*|v4_*) printf '%s' "refused:$LONE" ;;
    v1_*:2017) printf '%s' 'text:x "" " " y' ;;
    v1_*:2023) printf '%s' 'text:x """ " y' ;;
    v2_*:2017) printf '%s' 'text:x "q" "q" y' ;;
    v2_*:2023) printf '%s' 'text:x "q""q" y' ;;
    v3_*:2017) printf '%s' 'text:x "a" "b" y' ;;
    v3_*:2023) printf '%s' 'text:x "a""b" y' ;;
  esac
}
as_wanted=0; readings=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  rel="${text#"$ROOT"/}"
  want="$(wanted "$name")"
  for reader in tree stage; do
    out="$OUT/$name.$reader.$(date +%s).$$.out"
    "$PROBE" --parse systemverilog "$rel" --profile "$PROFILE" --preprocess --expander "$reader" --emit-preprocessed "$out" >"$out.log" 2>&1
    rc=$?
    if [ -f "$out" ]; then
      shown="$(tr '\n' '~' < "$out" | cut -c1-80)"
    else
      shown="(refused) $(tail -n 1 "$out.log" | sed -e "s#$ROOT/##g" -e 's#^preprocess_failed[^:]*: ##' | cut -c1-120)"
    fi
    holds=no
    case "$want" in
      refused:*) [ "$rc" = 3 ] && { grep -qF -- "${want#refused:}" "$out.log" || { [ "${want#refused:}" = "$LONE" ] && grep -qF -- "$SPLIT" "$out.log"; }; } && holds=yes ;;
      text:*) [ -f "$out" ] && grep -qF -- "${want#text:}" "$out" && holds=yes ;;
    esac
    [ "$holds" = yes ] && as_wanted=$((as_wanted + 1)); readings=$((readings + 1))
    printf 'ACROSS-LINES: text=%s reader=%s rc=%s as_the_standard_reads=%s wanted=%s read=%s\n' "${name%%_*}" "$reader" "$rc" "$holds" "$want" "$shown"
  done
done
echo "ACROSS-LINES-TOTAL: profile=$PROFILE texts=$(ls "$HERE"/texts/*.sv | wc -l | tr -d ' ') readings=$readings readings_as_the_standard_reads=$as_wanted"
