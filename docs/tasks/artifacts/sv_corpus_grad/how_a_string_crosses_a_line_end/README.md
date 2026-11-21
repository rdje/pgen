# How a string crosses a line end — svpp `1.0.27`, preprocessing service `1.1.11`

Leaves `SV-CORPUS-GRAD.13c.2v.70` and `.13c.2v.69`; ledger `SVPP-0067`, `SVPP-0068`, `SVPP-0069`, `SVPP-0070`, `SVPP-0071`.
Fifteen texts on where a string literal, a macro string and the escaped quote end, under each edition, read by the parser
alone and by each reader of the preprocessing service. Run: `bash run.sh [probe] [profile] [scratch directory]`; the last line
is `STRING-LINE-END-TOTAL: profile=… readings=45 as_wanted=…`, and the runner exits non-zero unless every reading is the one
wanted. Every verdict is the preprocessor's own: no define is used, and each line of text stands in a block the compiler
ignores.

## The sentences

- 1800-2017 §5.9: "A string literal shall be contained in a single line unless the newline character is immediately preceded
  by a \ (backslash)."
- 1800-2023 §5.9.1: "If a newline character is immediately preceded by \\ (double backslash), the double backslash is
  interpreted as an escape sequence representing a single backslash character in the string and not as the first part of a
  line continuation sequence. Therefore, a line continuation sequence requires a third backslash." 1800-2017 has no such
  sentence; its escape `\\` (Table 5-1) reads the same, and so does the grammar's literal of a line of text.
- 1364-2005 §3.6: "A string is a sequence of characters enclosed by double quotes ("") and contained on a single line." Its
  escapes (Table 3-1) hold no backslash-newline.
- 1800-2017 / 1800-2023 §22.5.1: "The `` `define `` macro text can also include `` `" ``, `` `\`" ``, and ```` `` ````."
  1364-2005 has none of these tokens. The macro text "shall not be split across" a string literal (1364-2005 §19.3.1:
  Strings).
- 1800-2023 §22.5.1: a newline "in a block comment" does not end the macro text.

## The texts and the verdicts wanted

| text | `verilog_2005` | `sv_2017`, `sv_2023` |
|---|---|---|
| t01 `` `define M "a\\ `` and ` b"` on the next line | refused | refused: an escaped backslash and a bare line end, split across the literal |
| t02 three backslashes | refused: no string crosses a line | accepted: the third continues the literal |
| t03 one backslash | refused | accepted |
| t04 an ignored line `x = "a\` and ` b";` | refused | accepted |
| t05 the same with two backslashes | refused | refused |
| t06 `` `define M `"a\\ `` and `` `" `` on the next line | refused: the grave accent begins nothing | refused: the macro string closes on the define's logical line or nowhere |
| t07 three backslashes | refused | accepted |
| t08 t06 in an ignored block | refused | refused |
| t09 `` `define M `\`"abc" `` | accepted: a usage of the macro `` \`"abc" `` | refused: the escaped quote, then a literal nothing closes |
| t10 an ignored `` `define M `\`"/* `` | accepted: an escaped name that holds the comment opener | refused: the token, then a block comment that takes the `` `endif `` |
| t11 an ignored `` `define M `\`"abc" `` | accepted | refused |
| t12 `` `define M `"a`" `` | refused: the grave accent begins nothing | accepted: a macro string |
| t13 `` `define M a ` b `` | refused at the define, the macro unused | refused at the define |
| t14 `` `define M a /* `` and no `*/` after it | refused | refused (under 1800-2023 the comment carries the define to the end of the file) |
| t15 `` `define M `\`" `` | accepted: an escaped name | accepted: the escaped quote |

## The readings on svpp `1.0.26` with service `1.1.10` (release probe `33be8ff57b36`, 2026-11-21)

`STRING-LINE-END-TOTAL: readings=45` with `as_wanted=27` under `verilog_2005`, `33` under `sv_2017` and `32` under `sv_2023`.
Under every edition the parser alone and both readers accepted t01, the define whose literal two backslashes carried over the
line end (`SVPP-0068`). Under `verilog_2005` they accepted t02, t03 and t04, a literal continued over a line (`SVPP-0069`), and
both readers refused t09 as split across a string literal (`SVPP-0067`). Under the 1800 editions all three accepted t10 and t11
(`SVPP-0070`). The older reader accepted t06 under every edition and t08 under the 1800 editions: it continued a macro
string over an escaped backslash. Under `verilog_2005` it accepted t07 and t12, reading IEEE 1800's tokens under 1364-2005.
It accepted t13 under every edition, refusing a grave accent that begins nothing only where the macro is used. Under `sv_2023`
it accepted t14 (`SVPP-0071`).

## The readings on svpp `1.0.27` with service `1.1.11`

`STRING-LINE-END-TOTAL: readings=45 as_wanted=45` under each of `verilog_2005`, `sv_2017` and `sv_2023` (release probe `8e14affe776e`, 2026-11-21). The parser alone and both readers agree on every text. They refuse t01, t05, t06, t08, t13 and t14 under every edition. Under 1364-2005 they also refuse t02, t03, t04, t07 and t12 (no string crosses a line end there, and that edition has no macro string), which they accept under the 1800 editions. Under the 1800 editions they also refuse t09, t10 and t11 (the escaped quote is a token, and what follows it is never closed), which they accept under 1364-2005, where the same bytes are an escaped name. They accept t15 under every edition.

## The readings files are not in Git

What a run prints is written under the scratch directory (default `rust/target/svpp_how_a_string_crosses_a_line_end/<profile>`);
re-run the runner to read it.
