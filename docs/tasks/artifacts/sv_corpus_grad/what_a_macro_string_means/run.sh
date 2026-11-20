#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.64 (ledger SVPP-0060, SVPP-0061; SVPP-0062 rejected) and .13c.2v.65 (SVPP-0063, SVPP-0064) — what a
# macro string means, as each reader of the preprocessing service reads it, and as the preprocessor parser reads it alone.
# Seventeen texts; the last line of each is source text, which uses the macro in all but b6 and b7.
#   a1..a8  what stands INSIDE a macro string: a string literal in it is a string literal (IEEE 1800-2017 22.5.1: "the use
#           of " always starts a string literal"; "Macro substitution and argument substitution shall not occur within
#           string literals"), so a FORMAL named in it is not replaced. a3, a4 and a5 are controls. a7 and a8 are the
#           forms of 1800-2023 (a literal between two `""", a triple-quoted literal between two `"), which 1800-2017
#           reads as other literals with the same text.
#           a2 is a MACRO in such a literal, and the standard does not decide it: read on the macro's text the usage
#           is inside a string literal; "Such usages shall be substituted after the outer macro is substituted", and
#           in the replaced text it stands outside one. The service reads replaced text again, here as everywhere.
#           a2's reading is counted apart, as DECIDED (corrected 2026-11-18: the first runner counted the other
#           reading as the standard's).
#   b1..b7  a macro text that OPENS a string literal and does not close it (22.5.1: "The text specified for macro text
#           shall not be split across the following lexical tokens: ... String literals"). b4 is the standard's own
#           example of that illegal syntax, a control. In b6 and b7 the macro is never used: the define alone is the text.
#           b8 and b9 are the forms of 1800-2023: between two `""" a quotation mark, or three, "always starts a string
#           literal and shall have a corresponding terminating delimiter", and the literal they open ends at the first
#           quotation marks of the last token, so nothing closes the macro string (ledger SVPP-0064).
#           Each b text is also read by the PARSER ALONE (--parse systemverilog_preprocessor, no service): the
#           standard's reading is a refusal there too (ledger SVPP-0063), AT THE DEFINE, and the parser's
#           --read-refusal names the clause (code macro_text_split_across_string, start 0). Through
#           PGEN-SV-CORPUS-GRAD-0523 this runner counted any refusal of the parser alone, so a refusal at the
#           source line that closes the string counted as the standard's reading (b4, b5).
# One line per text, reader and policy: the probe's exit code, whether the reading is the standard's, what was wanted and
# what was read (a line end written `~`). The standard's reading is either a text the expanded output holds, or a refusal
# by the preprocessor (exit code 3). For a refusal the line also says whether its message names the sentence.
# a1 and a6 are read a second and a third time under the service's option for a plain string literal
# (--sv-plain-string-substitution paste_delimited | all): those readings are the OPTION's, not the standard's, and are
# counted apart.
# The texts are no modules: where the preprocessor expands one, the SystemVerilog parser refuses the expanded text
# (exit code 1), and the reading is judged by the text the service wrote.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017] [scratch directory]
# Exit codes of the probe: 0 passed, 1 the parser refused the expanded text, 3 the preprocessor refused, 101 a panic.
# The scratch directory (default rust/target/svpp_what_a_macro_string_means/<profile>) is created; nothing in it is removed.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${3:-rust/target/svpp_what_a_macro_string_means/$PROFILE}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
SENTENCE='split across a string literal'
# the parser's own refusal code for the same sentence (svpp 1.0.25, `macro_text_split_across_string`)
PARSER_CLAUSE='macro_text_split_across_string'
# what is wanted of a text under a policy: `text:` and what the expanded text holds, or `refused`
wanted() {
  case "$1:$2" in
    a1_*:standard|a1_*:paste_delimited) printf '%s' 'text:x "a "p" b" y' ;;
    a1_*:all) printf '%s' 'text:x "a "1" b" y' ;;
    a2_*:standard) printf '%s' 'text:x "a "5" b" y' ;;
    a3_*:standard) printf '%s' 'text:x "a \"1\" b" y' ;;
    a4_*:standard) printf '%s' 'text:x "a 1 b" y' ;;
    a5_*:standard) printf '%s' 'text:x "a p b" y' ;;
    a6_*:standard) printf '%s' 'text:x "a "[p]" b" y' ;;
    a7_*:standard) printf '%s' 'text:x """a "p" b""" y' ;;
    a8_*:standard) printf '%s' 'text:x "a """p""" b" y' ;;
    a6_*:paste_delimited|a6_*:all) printf '%s' 'text:x "a "[1]" b" y' ;;
    b*) printf '%s' 'refused' ;;
  esac
}
standard_ok=0; standard_n=0; refusals=0; named=0; option_ok=0; option_n=0; parser_n=0; parser_ok=0; decided_n=0; decided_ok=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  rel="${text#"$ROOT"/}"
  case "$name" in a1_*|a6_*) policies="standard paste_delimited all" ;; *) policies="standard" ;; esac
  case "$name" in b*)
    "$PROBE" --parse systemverilog_preprocessor "$rel" --profile "$PROFILE" >"$OUT/$name.parser.$(date +%s).$$.log" 2>&1
    rc=$?
    # where the parser refuses, and the clause it names (`--read-refusal`): every b text's define is its first line
    refusal_log="$OUT/$name.refusal.$(date +%s).$$.log"
    "$PROBE" --read-refusal systemverilog_preprocessor "$rel" --profile "$PROFILE" >"$refusal_log" 2>&1
    code="$(sed -n "s/.* code='\([a-z0-9_]*\)'.* start=\([0-9]*\) .*/\1@\2/p" "$refusal_log" | head -n 1)"
    holds=no; [ "$rc" = 1 ] && [ "$code" = "$PARSER_CLAUSE@0" ] && holds=yes
    parser_n=$((parser_n + 1)); [ "$holds" = yes ] && parser_ok=$((parser_ok + 1))
    printf 'MEANS: text=%s reader=parser_alone rc=%s refusal=%s as_the_standard_reads=%s wanted=refused_at_the_define:%s\n' "${name%%_*}" "$rc" "${code:-none}" "$holds" "$PARSER_CLAUSE" ;;
  esac
  for policy in $policies; do
    want="$(wanted "$name" "$policy")"
    for reader in tree stage; do
      out="$OUT/$name.$reader.$policy.$(date +%s).$$.out"
      "$PROBE" --parse systemverilog "$rel" --profile "$PROFILE" --preprocess --expander "$reader" \
        --sv-plain-string-substitution "$policy" --emit-preprocessed "$out" >"$out.log" 2>&1
      rc=$?
      if [ -f "$out" ]; then
        shown="$(tr '\n' '~' < "$out" | cut -c1-80)"
      else
        shown="(refused) $(tail -n 1 "$out.log" | sed -e "s#$ROOT/##g" -e 's#^preprocess_failed[^:]*: ##' | cut -c1-130)"
      fi
      holds=no; names=-
      case "$want" in
        refused)
          if [ "$rc" = 3 ]; then
            holds=yes; refusals=$((refusals + 1)); names=no
            grep -qF -- "$SENTENCE" "$out.log" && { names=yes; named=$((named + 1)); }
          fi ;;
        text:*) [ -f "$out" ] && grep -qF -- "${want#text:}" "$out" && holds=yes ;;
      esac
      if [ "${name%%_*}" = a2 ]; then
        decided_n=$((decided_n + 1)); [ "$holds" = yes ] && decided_ok=$((decided_ok + 1))
        printf 'MEANS: text=%s reader=%s policy=%s rc=%s as_decided=%s wanted=%s read=%s\n' "${name%%_*}" "$reader" "$policy" "$rc" "$holds" "$want" "$shown"
      elif [ "$policy" = standard ]; then
        standard_n=$((standard_n + 1)); [ "$holds" = yes ] && standard_ok=$((standard_ok + 1))
        printf 'MEANS: text=%s reader=%s policy=%s rc=%s as_the_standard_reads=%s names_the_sentence=%s wanted=%s read=%s\n' "${name%%_*}" "$reader" "$policy" "$rc" "$holds" "$names" "$want" "$shown"
      else
        option_n=$((option_n + 1)); [ "$holds" = yes ] && option_ok=$((option_ok + 1))
        printf 'MEANS: text=%s reader=%s policy=%s rc=%s as_the_option_reads=%s wanted=%s read=%s\n' "${name%%_*}" "$reader" "$policy" "$rc" "$holds" "$want" "$shown"
      fi
    done
  done
done
echo "MEANS-TOTAL: profile=$PROFILE texts=$(ls "$HERE"/texts/*.sv | wc -l | tr -d ' ') readings=$standard_n readings_as_the_standard_reads=$standard_ok refusals=$refusals refusals_that_name_the_sentence=$named option_readings=$option_n option_readings_as_the_option_reads=$option_ok parser_alone_readings=$parser_n parser_alone_readings_as_the_standard_reads=$parser_ok decided_readings=$decided_n decided_readings_as_decided=$decided_ok"
