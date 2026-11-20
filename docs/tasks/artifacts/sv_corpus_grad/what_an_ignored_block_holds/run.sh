#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.66 items 8 and 9 (ledger SVPP-0065) — what a conditional block the compiler IGNORES may hold, as each
# reader of the preprocessing service reads it. The standard, in each edition's words:
#   IEEE 1800-2017 22.6  "Any group of lines that the compiler ignores shall still follow the SystemVerilog lexical
#                         conventions for white space, comments, numbers, strings, identifiers, keywords, and operators."
#   IEEE 1800-2023 22.6  "Any block_of_text that the compiler ignores shall still follow the SystemVerilog lexical
#                         conventions as specified in Clause 5."
#   IEEE 1364-2005 19.4  "Any group of lines that the compiler ignores shall still follow the Verilog HDL lexical
#                         conventions for white space, comments, numbers, strings, identifiers, keywords, and operators."
# A string literal is contained in a single line (1800 5.9, 1364-2005 3.6), so a quotation mark that nothing closes on its
# line breaks the conventions, compiled or ignored.
# Six texts; the last line of each, or the first branch, is source text the compiler reads.
#   i1..i4  a block the compiler ignores holds a line that opens a string literal and does not close it: on a line of text
#           (i1), in a define (i2), in the `else branch of a defined name (i3), in the `elsif branch after a taken `ifndef
#           (i4). The standard's reading is a refusal. Since the block is not compiled, its define is not processed, and
#           the reason is the lexical conventions (22.6 / 19.4), not the clause on macro text (22.5.1 / 19.3.1):
#           `.13c.2v.66` item 8 decides that the service, which evaluates the condition, names the lexical clause here.
#   c1      control: the same define with its string closed, in an ignored block: accepted.
#   c2      control: the split define in a block the compiler reads: refused by the clause on macro text.
# One line per text and reader: the probe's exit code, whether the verdict is the standard's, and whether the refusal's
# message names the clause that holds (the lexical clause for an ignored block, the clause on macro text for a compiled one).
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017] [scratch directory]
# Exit codes of the probe: 0 passed, 1 the parser refused the expanded text, 3 the preprocessor refused, 101 a panic.
# The scratch directory (default rust/target/svpp_what_an_ignored_block_holds/<profile>) is created; nothing in it is removed.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${3:-rust/target/svpp_what_an_ignored_block_holds/$PROFILE}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
# the clause each kind of text must name, in the profile's own edition
case "$PROFILE" in
  verilog_2005) LEXICAL='§19.4'; MACRO_TEXT='§19.3.1' ;;
  *) LEXICAL='§22.6'; MACRO_TEXT='§22.5.1' ;;
esac
wanted() {
  case "$1" in
    i*) printf '%s' "refused:$LEXICAL" ;;
    c1_*) printf '%s' 'accepted' ;;
    c2_*) printf '%s' "refused:$MACRO_TEXT" ;;
  esac
}
verdicts=0; verdicts_ok=0; clauses=0; clauses_ok=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"
  rel="${text#"$ROOT"/}"
  want="$(wanted "$name")"
  for reader in tree stage; do
    log="$OUT/$name.$reader.log"
    "$PROBE" --parse systemverilog "$rel" --profile "$PROFILE" --preprocess --expander "$reader" \
      --emit-preprocessed "$OUT/$name.$reader.sv" >"$log" 2>&1
    rc=$?
    verdicts=$((verdicts + 1))
    case "$want" in
      accepted) verdict=no; [ "$rc" = 0 ] && verdict=yes; clause=n/a ;;
      refused:*)
        verdict=no; [ "$rc" = 3 ] && verdict=yes
        clauses=$((clauses + 1))
        clause=no
        # the message's own clause, before the quoted offending text (`got '...'`)
        message="$(grep -m1 'preprocess_failed' "$log" | sed "s/; got '.*//")"
        [ "$verdict" = yes ] && printf '%s' "$message" | grep -qF "${want#refused:}" && clause=yes
        [ "$clause" = yes ] && clauses_ok=$((clauses_ok + 1)) ;;
    esac
    [ "$verdict" = yes ] && verdicts_ok=$((verdicts_ok + 1))
    printf 'IGNORED-BLOCK: text=%s reader=%s rc=%s verdict_as_the_standard_reads=%s clause_named=%s wanted=%s\n' \
      "${name%%_*}" "$reader" "$rc" "$verdict" "$clause" "$want"
  done
done
printf 'IGNORED-BLOCK-TOTAL: profile=%s readings=%s verdicts_as_the_standard_reads=%s refusals_wanted=%s refusals_naming_the_clause_that_holds=%s\n' \
  "$PROFILE" "$verdicts" "$verdicts_ok" "$clauses" "$clauses_ok"
