#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.70 and .13c.2v.69 (svpp 1.0.27, preprocessing service 1.1.11) — where a string literal, a macro string
# and the escaped quote end, by the parser alone and by each reader of the preprocessing service, under each edition. The
# standard, in each edition's words:
#   IEEE 1800-2017 5.9    "A string literal shall be contained in a single line unless the newline character is immediately
#                          preceded by a \ (backslash)."
#   IEEE 1800-2023 5.9.1  "If a newline character is immediately preceded by \\ (double backslash), the double backslash is
#                          interpreted as an escape sequence ... Therefore, a line continuation sequence requires a third
#                          backslash."
#   IEEE 1364-2005 3.6    "A string is a sequence of characters enclosed by double quotes ("") and contained on a single line."
#   IEEE 1800 22.5.1      "The `define macro text can also include `", `\`", and ``."; the macro text "shall not be split
#                          across" a string literal (1364-2005 19.3.1: Strings).
#   IEEE 1800-2023 22.5.1 a newline "in a block comment" does not end the macro text.
# Every verdict is the preprocessor's own: the defines are not used, and a line of text stands in a block the compiler ignores.
#   t01  `define M "a\\ and  b" on the next line: an escaped backslash and a bare line end, split across the literal; refused.
#   t02  three backslashes: the third continues the literal under IEEE 1800; 1364-2005 continues no string, refused there.
#   t03  one backslash: as t02.
#   t04  an ignored line x = "a\ and  b"; : accepted under IEEE 1800; refused under 1364-2005 (a string on one line).
#   t05  the same with two backslashes: the literal is open at the line end; refused everywhere.
#   t06  `define M `"a\\ and `" on the next line: the macro string closes on the define's logical line or nowhere; refused
#        under IEEE 1800, and under 1364-2005, which has no macro string, the grave accent begins nothing.
#   t07  three backslashes: the macro string goes on; accepted under IEEE 1800, refused under 1364-2005.
#   t08  t06 in a block the compiler ignores; refused everywhere.
#   t09  `define M `\`"abc" : under IEEE 1800 the escaped quote, then a string literal nothing closes; refused. Under 1364-2005 a
#        usage of the macro \`"abc", accepted.
#   t10  an ignored `define M `\`"/* : under IEEE 1800 the token, then a block comment that takes the `endif; refused. Under
#        1364-2005 an escaped name that holds the comment opener, accepted.
#   t11  an ignored `define M `\`"abc" : as t09.
#   t12  `define M `"a`" : a macro string under IEEE 1800, accepted; under 1364-2005 a grave accent that begins nothing, refused.
#   t13  `define M a ` b : a grave accent that begins nothing, refused at the define, the macro unused, everywhere.
#   t14  `define M a /* and no */ after it: under 1364-2005 and 1800-2017 the define ends inside the comment; under 1800-2023 the
#        comment carries the define to the end of the file. Refused everywhere.
#   t15  `define M `\`" : the escaped quote under IEEE 1800, an escaped name under 1364-2005; accepted everywhere.
# One line per text and reader (`tree`, `stage`, and `parser`, the systemverilog_preprocessor parser alone): the exit code and
# whether the verdict is the one wanted.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [profile, default sv_2017] [scratch directory]
# Exit codes of the probe: 0 passed, 1 refused by the parser, 3 refused by the preprocessor, 101 a panic.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
PROFILE="${2:-sv_2017}"
OUT="${3:-rust/target/svpp_how_a_string_crosses_a_line_end/$PROFILE}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12) profile $PROFILE"
wanted() {
  case "$1" in
    t01|t05|t06|t08|t13|t14) echo refused ;;
    t15) echo accepted ;;
    t02|t03|t04|t07|t12) if [ "$PROFILE" = verilog_2005 ]; then echo refused; else echo accepted; fi ;;
    t09|t10|t11) if [ "$PROFILE" = verilog_2005 ]; then echo accepted; else echo refused; fi ;;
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
      refused) case "$reader" in parser) [ "$rc" = 1 ] && ok=yes ;; *) [ "$rc" = 3 ] && ok=yes ;; esac ;;
    esac
    [ "$ok" = yes ] && as_wanted=$((as_wanted + 1))
    printf 'STRING-LINE-END: text=%s reader=%s rc=%s wanted=%s as_wanted=%s\n' "$id" "$reader" "$rc" "$want" "$ok"
  done
done
printf 'STRING-LINE-END-TOTAL: profile=%s readings=%s as_wanted=%s\n' "$PROFILE" "$readings" "$as_wanted"
[ "$readings" = "$as_wanted" ]
