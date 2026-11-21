#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.68 (svpp 1.0.26, preprocessing service 1.1.10) — how a define in a block the compiler IGNORES is read,
# by the parser alone and by each reader of the preprocessing service. The standard, in each edition's words:
#   IEEE 1800-2017 22.6   "Any group of lines that the compiler ignores shall still follow the SystemVerilog lexical
#                          conventions for white space, comments, numbers, strings, identifiers, keywords, and operators."
#   IEEE 1800-2023 22.6   "Any block_of_text that the compiler ignores shall still follow the SystemVerilog lexical
#                          conventions as specified in Clause 5."
#   IEEE 1364-2005 19.4   the 1800-2017 sentence, for the Verilog HDL.
#   IEEE 1800-2017 22.5.1 "The first newline character not preceded by a backslash shall end the macro text."
#   IEEE 1800-2023 22.5.1 "A newline character that is not contained in a triple-quoted string literal or in a block comment
#                          and is not preceded by a backslash shall end the macro text."
# The decision (`.13c.2v.68`, PGEN-SV-CORPUS-GRAD-0530): an item's extent does not depend on whether its block is compiled. A
# define in an ignored block extends as it would compiled, and its text is read by the lexical conventions and the edition's
# macro-text tokens; what makes a compiled define malformed and is no lexical convention is not refused there.
# Each text holds a block whose condition is false (`X` is not defined), then a line the compiler reads.
#   w01  `define M `\\ before an `endif: the last backslash continues the define onto the `endif line; refused everywhere.
#   w02  the same define before a line of text: the grave accent before the continuation begins nothing; refused everywhere.
#   w03  `define M `\`"/* : under IEEE 1800 the escaped quote is a token wherever it stands in a define's text (22.5.1: "The
#        `define macro text can also include `", `\`", and ``"), and the block comment after it takes the `endif: refused
#        (svpp 1.0.27, ledger SVPP-0070; release 1.0.26 read a grave accent and an escaped name, accepted). Under 1364-2005,
#        which has no such token, an escaped name holding the comment opener: accepted.
#   w04  `define BAR(x) \ and its next line: the common continued define; accepted.
#   w05  `define M a \ before two `endif: the first is the define's text; accepted.
#   w06  `define M a /* b, then `endif */, then `endif: the first `endif is comment text; accepted (1364-2005 and 1800-2017
#        end the define inside the comment, which in an ignored block is an ordinary comment).
#   w07  `define M ```\`"`" : under IEEE 1800 a paste, the escaped quote, and a macro string that nothing closes: refused (svpp
#        1.0.27, ledger SVPP-0070; release 1.0.26 read a paste and an escaped usage, accepted); 1364-2005 has no paste token,
#        refused.
#   w08  `define M `\`" " : an escaped name, then a string literal that nothing closes; refused everywhere.
#   w09  `define M `"\p`" : inside a macro string a backslash takes the character after it, accepted under IEEE 1800; 1364-2005
#        has no macro string, refused.
#   w10  x `p` y : a grave accent that begins nothing, refused everywhere, naming the grave accent (no macro is expanded in an
#        ignored block, so no "undefined macro").
#   c1   `define 9 \ and its next line: a malformed define continued, one item of the group; accepted.
# One line per text and reader (`tree`, `stage`, and `parser`, the systemverilog_preprocessor parser alone): the exit code and
# whether the verdict is the one wanted. A refusal of w10 must name the grave accent.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017] [scratch directory]
# Exit codes of the probe: 0 passed, 1 refused by the parser, 3 refused by the preprocessor, 101 a panic.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${3:-rust/target/svpp_how_an_ignored_define_is_read/$PROFILE}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
wanted() {
  case "$1" in
    w01|w02|w07|w08|w10) echo refused ;;
    w03) if [ "$PROFILE" = verilog_2005 ]; then echo accepted; else echo refused; fi ;;
    w09) if [ "$PROFILE" = verilog_2005 ]; then echo refused; else echo accepted; fi ;;
    *) echo accepted ;;
  esac
}
readings=0; as_wanted=0
for text in "$HERE"/texts/*.sv; do
  name="$(basename "$text" .sv)"; id="${name%%_*}"
  rel="${text#"$ROOT"/}"
  want="$(wanted "$id")"
  for reader in tree stage parser; do
    log="$OUT/$name.$reader.log"
    if [ "$reader" = parser ]; then
      "$PROBE" --parse systemverilog_preprocessor "$rel" --profile "$PROFILE" >"$log" 2>&1
    else
      "$PROBE" --parse systemverilog "$rel" --profile "$PROFILE" --preprocess --expander "$reader" >"$log" 2>&1
    fi
    rc=$?
    readings=$((readings + 1))
    ok=no
    case "$want" in
      accepted) [ "$rc" = 0 ] && ok=yes ;;
      refused)
        case "$reader" in parser) [ "$rc" = 1 ] && ok=yes ;; *) [ "$rc" = 3 ] && ok=yes ;; esac
        # w10: the grave accent, never an undefined macro
        if [ "$id" = w10 ] && [ "$reader" != parser ] && ! grep -q 'a backtick that begins no compiler directive' "$log"; then ok=no; fi ;;
    esac
    [ "$ok" = yes ] && as_wanted=$((as_wanted + 1))
    printf 'IGNORED-DEFINE: text=%s reader=%s rc=%s wanted=%s as_wanted=%s\n' "$id" "$reader" "$rc" "$want" "$ok"
  done
done
printf 'IGNORED-DEFINE-TOTAL: profile=%s readings=%s as_wanted=%s\n' "$PROFILE" "$readings" "$as_wanted"
[ "$readings" = "$as_wanted" ]
