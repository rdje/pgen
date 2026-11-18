# A macro string that spans two lines of a macro's text (`SV-CORPUS-GRAD.13c.2v.52`)

Found 2026-11-16 on svpp release `1.0.20`, while the scanners of the preprocessing service were read for
`SV-CORPUS-GRAD.13c.2v.50`. Ledger `SVPP-0043` and, for the second section below, `SVPP-0044`. Open; release `1.0.21`.

## What it is

`strip_line_comments_from_macro_text` (`rust/src/families/systemverilog/preprocessor.rs`) cuts a one-line comment out of a
macro's text. It reads the text a line at a time, and at each line it starts outside every string: its two flags, "inside
a string literal" and "inside a `` `" `` macro string", are set anew per line. Only "inside a block comment" is carried
from one line to the next. So when a macro string is opened on one line of the text and closed on a later one:

- on the later line the closing `` `" `` is read as an opening one, and a `//` comment after it is read as string
  content. **The comment stays in the macro's text** (`f1_*`, `f3_*`). IEEE 1800-2017 §22.5.1: "If a one-line comment
  […] is included in the text, then the comment shall not become part of the substituted text". Every usage then
  comments out the rest of its line;
- on the later line a `//` that stands inside the macro string is read as a comment and cut, with the closing `` `" ``
  behind it. **The text is refused**, with a message about a macro-string token outside macro text (`f2_*`). On one line
  the same text expands (`ok_slashes_inside_one_line`).

Under the 1800-2017 profile a string literal continued by a backslash and a line end shows the first face too (`f4_*`);
under 1800-2023 that continuation joins the two lines before the cut, and the text reads right.

The flags have been set per line since the function was written, on 2026-09-09 (`PGEN-SVPP-EXPANSION-0011`).

The standard's own text has the shape: the `` `""" `` example of 1800-2023 §22.5.1 is a macro string over four lines that
ends `` line4`""" // end of macro ``, and its reading keeps the comment inside the expansion
(`../clause22_examples/`, example `macro_triple_quote_ascii`).

## The texts and the readings

`run.sh [probe] [profile]` prints one `MACRO-STRING-LINES:` line per text and reader with the probe's exit code and the
expanded text (a line end is written `~`), and a total: the readings of `f1_*`, `f3_*` and `f4_*` that still hold a
comment.

| text | what it holds | as the standard says |
|---|---|---|
| `ok_one_line_then_comment` | a macro string on one line, then a comment | `$display("a 1");` |
| `ok_two_lines_no_comment` | a macro string over two lines | `$display("a   1");` (the service writes a space for the line end) |
| `f1_two_lines_then_comment` | the same, then a comment | the same as the line above |
| `ok_slashes_inside_one_line` | `` `"http://x/y`" `` | `$display("http://h/y");` |
| `f2_slashes_inside_second_line` | the same with a continuation after `http:` | `$display("http: //h/y");` |
| `f3_two_lines_then_block_comment_and_string` | a macro string over two lines, a block comment, a string, a comment | no `// d` in the expansion |
| `f4_plain_string_two_lines_then_comment` | a string literal continued over two lines, then a comment | no `// c` in the expansion |

`readings_1_0_20_sv_2017.txt` and `readings_1_0_20_sv_2023.txt` are the output on release `1.0.20`'s probe
(`f6ac2abe97db`): `readings_that_keep_a_comment=6` under `sv_2017` and `4` under `sv_2023`, and `f2_*` refused under
both, by both readers. The readers agree because the function is shared.

A second witness, not an oracle: the host's Verilator 5.050 (`verilator -E -P`) expands `f1_*` to `$display("a   1");`
and `f2_*` to `$display("http: //h/y");`.

## The parser's tree and the service read `//` inside a macro string two ways (ledger `SVPP-0044`)

On ONE line, `` `define URL(x) `"http://x/y`" ``:

- the service expands `` `URL(h) `` to `"http://h/y"`. Its comment cutter skips a `//` that stands between two
  macro-string tokens (`SVPP-EXPANSION.6b.2`(iii), 2026-09-09);
- the preprocessor grammar's own parser reads the `//` as a one-line comment that runs to the line's end and takes the
  closing `` `" `` with it. `fragments.py` prints the macro text's fragments, one `stringize` fragment where the service
  pairs two tokens:

```text
FRAGMENTS: ok_slashes_inside_one_line.sv: define 0: stringize:[' ']'`"' | text:['']'http' | colon:['']':' | text:['']'//x/y`"'
```

`fragments_1_0_20_sv_2017.txt` and `fragments_1_0_20_sv_2023.txt` are `fragments.py`'s output on the released grammar for
four of the texts. The standard says a comment "shall not become part of the substituted text" and that `` `" ``
"overrides the usual lexical meaning of \"" (1800-2017 §22.5.1); it prints no example with `//` inside a macro string.
Which reading is the standard's is not decided yet: leaf `.13c.2v.52` owes the decision and one reading for both. The
host's Verilator 5.050 expands as the service does; Icarus 13.0 (`iverilog -g2012 -E`) writes `$display("http:);`, the
tree's reading.

`SLASHES-IN-MACRO-STRING-CENSUS: corpus files=16336 lines_with_a_macro_string_token=1822
lines_with_slash_slash_inside_an_open_macro_string=0`: no line of the corpus shows the difference.

## The corpus

`MACRO-STRING-ACROSS-LINES-CENSUS: corpus files=16336 defines=8160 multi_line_defines=3318
with_a_macro_string_open_at_a_line_end=0`. No file of the corpus opens a macro string on one line of a define and closes
it on another, so no lane could show this.

## On release `1.0.21` (probe `db66ebc471d4`, 2026-11-17)

`readings_1_0_21_sv_2017.txt`, `readings_1_0_21_sv_2023.txt`: `MACRO-STRING-LINES-TOTAL: profile=sv_2017 texts=7 readings_that_keep_a_comment=0`; `MACRO-STRING-LINES-TOTAL: profile=sv_2023 texts=7 readings_that_keep_a_comment=0`.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

Recorded here before the files left Git, and quoted nowhere above: on preprocessing service `1.1.2`'s probe (`e036275d0fe2`),
`readings_service_1_1_2_sv_2017.txt` read `MACRO-STRING-LINES-TOTAL: profile=sv_2017 texts=7 readings_that_keep_a_comment=6` and
`readings_service_1_1_2_sv_2023.txt` read `MACRO-STRING-LINES-TOTAL: profile=sv_2023 texts=7 readings_that_keep_a_comment=4`.
