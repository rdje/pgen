# A macro string and the line ends of its define

Leaf `SV-CORPUS-GRAD.13c.2v.56`, ledger `SVPP-0052`.

Eight texts. In each a `` `define `` holds a `` `" `` and a line end, and the last line uses the macro in source text
(``x `M y``). They are no modules: where the preprocessor expands the macro, the SystemVerilog parser refuses the expanded
text, and a reading is judged by the text the service wrote.

The rule they test: a macro string closes on its logical line. A logical line is the physical lines that a backslash
joined. A line end that a block comment or a triple-quoted string carried (1800-2023 §22.5.1) is no part of it. The
parser's grammar reads a macro string so (`macro_string_region`, whose fragments cross a line through `line_continuation`
alone), after 1800-2023 §5.9: "A quoted string shall be contained in a single line unless the newline character is
immediately preceded by a \ (backslash)"; a macro string builds a quoted string. A `` `" `` that no token closes on its
logical line stands alone, and the expansion refuses it ("a macro-string or paste token … outside macro text").

| text | the define | the standard's reading under `sv_2017` | under `sv_2023` |
|---|---|---|---|
| `s1_a_block_comment_carried_the_line` | `` `define M `"/* `` and, on the next line, `` `"*/ `` | the define is refused: its line ends inside a block comment (leaf `.13c.2v.62`) | refused: the token stands alone, and the comment over two lines holds the second one |
| `s2_a_triple_quoted_string_carried_the_line` | `` `define M `" a """ x `` and `` y """ b `" `` | the define is refused: its text is split across a string literal | refused: two tokens that stand alone, a triple-quoted string between them |
| `s3_a_block_comment_was_dropped_first` | `` `define M `"/*"""*///`" ``, one line | refused: the token stands alone | refused: the token stands alone, before a block comment and a `//` comment |
| `s4_a_continuation_inside_a_string_joins_two_tokens` | `` `define M `"" ``, a backslash-newline and a quotation mark | refused: the token stands alone, before one string literal continued over the line | the same |
| `v1_a_continued_literal_in_a_macro_string` | `` `define M `""\ `` and `` " `" `` | `x "" " " y` | `x """ " y` |
| `v2_a_continued_literal_between_two_formals` | ``` `define M(p) `"p"\ ``` and ``` "p`" ```, used as `` `M(q) `` | `x "q" "q" y` | `x "q""q" y` |
| `v3_a_continued_literal_between_two_words` | ``` `define M `"a"\ ``` and ``` "b`" ``` | `x "a" "b" y` | `x "a""b" y` |
| `v4_a_continued_literal_then_a_literal_that_holds_the_last_token` | ``` `define M `""\ ``` and ``` ""`" ``` | refused: after the continued literal, `` "`" `` is a string literal, and no token closes the first one | the same |

Two rules of the service stand behind the expanded texts of `v1`, `v2` and `v3`. Under 1800-2017 a continuation is
replaced by a line end, and a line end inside a rendered macro string is written as a space (a string literal is one
line, §5.9). Under 1800-2023 a continuation inside a string literal leaves nothing (§22.5.1: "both the backslash and the
newline characters are omitted").

## The runner

`run.sh [probe] [profile] [scratch directory]` runs each text through the preprocess-then-parse pipeline under both
readers of the service and prints one `ACROSS-LINES:` line per text and reader, then the total. `as_the_standard_reads`:
the expanded text holds the table's text, or the preprocessor refuses (exit code 3) with the words the runner names for
that cell. It creates its scratch directory and removes nothing.

## Readings

- On the probe of svpp `1.0.23` with service `1.1.5` (`58d098221195`, 2026-11-18), `readings_1_0_23_sv_2017.txt` and
  `readings_1_0_23_sv_2023.txt`: `ACROSS-LINES-TOTAL: profile=sv_2017 texts=8 readings=16
  readings_as_the_standard_reads=7`; `ACROSS-LINES-TOTAL: profile=sv_2023 texts=8 readings=16
  readings_as_the_standard_reads=8`.
  - `sv_2017`. `s1`: the default reader writes `x "/* "*/ y`; the older reader refuses the define. `s2`, `s3`, `s4`: both
    refuse, as the standard reads. `v1`, `v3`: both refuse a text that expands. `v2`: both write `x "q""`, a line end and
    ``"q`" y``, one quotation mark too many and a `` `" `` left in the output. `v4`: both write `x "" """ y` for a text
    whose first token stands alone.
  - `sv_2023`. `s1`: both write `x "/* "*/ y`. `s2`: both write `x " a """ x  y """ b " y`. `s3`: both write
    `x " //" y`. `v1`: both refuse a text that expands. `s4`, `v2`, `v3`, `v4`: as the standard reads.
- On the probe of svpp `1.0.24` with service `1.1.6` (`77426d97bbfa`, 2026-11-18), `readings_1_0_24_sv_2017.txt` and `readings_1_0_24_sv_2023.txt`: `ACROSS-LINES-TOTAL: profile=sv_2017 texts=8 readings=16 readings_as_the_standard_reads=16`; `ACROSS-LINES-TOTAL: profile=sv_2023 texts=8 readings=16 readings_as_the_standard_reads=16`. Every reading is the standard's, under both readers.
- On the probe of svpp `1.0.24` with preprocessing service `1.1.7` (`eeebdad524c9`, 2026-11-18), `readings_service_1_1_7_sv_2017.txt` and `readings_service_1_1_7_sv_2023.txt`: `ACROSS-LINES-TOTAL: profile=sv_2017 texts=8 readings=16 readings_as_the_standard_reads=16`; `ACROSS-LINES-TOTAL: profile=sv_2023 texts=8 readings=16 readings_as_the_standard_reads=16`. The texts whose `` `" `` nothing closes are refused at the define since this service release, with the sentence on macro text split across a string literal (leaf `.13c.2v.64`, ledger `SVPP-0061`); through `1.1.6` their usage was refused, as a token that stands alone. The runner counts either as the standard's reading, a refusal by the preprocessor.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

The last line of each reading whose line is quoted nowhere else in this page, as it stood when the file left Git:

- `readings_1_0_23_sv_2017.txt`: `ACROSS-LINES-TOTAL: profile=sv_2017 texts=8 readings=16 readings_as_the_standard_reads=7`
- `readings_1_0_23_sv_2023.txt`: `ACROSS-LINES-TOTAL: profile=sv_2023 texts=8 readings=16 readings_as_the_standard_reads=8`
