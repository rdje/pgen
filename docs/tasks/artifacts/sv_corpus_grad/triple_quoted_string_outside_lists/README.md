# A 1800-2023 triple-quoted string outside an argument list (`SV-CORPUS-GRAD.13c.2v.50`)

Found 2026-11-13, while release `1.0.20` was being prepared. Ledger `SVPP-0040` (the preprocessor parser) and `SVPP-0041`
(the preprocessing service). Open; scheduled for svpp release `1.0.21`.

## What it is

1800-2023 §5.9 adds the triple-quoted string: three quotation marks open it, the next three close it, and a line end or
a quotation mark inside it is an ordinary character. §22.5.1 says of it:

- "A newline character that is not contained in a triple-quoted string literal or in a block comment and is not
  preceded by a backslash shall end the macro text" (`docs/systemverilog/2023/md/section-22-compiler-directives.md:174`);
- "Newline characters within a triple-quoted sting literal used in a macro will not terminate the macro definition",
  with an example (`:212`);
- "Macro substitution and argument substitution shall not occur within string literals";
- "the use of " or """ always starts a string literal and shall have a corresponding terminating delimiter. Any
  characters embedded inside this string literal, including `, become part of the string in the replaced macro text".

Release `1.0.20` gave that reading to a macro's argument list and to a formal's default value, in the grammar and in
the service's scanner of lists. Everywhere else the service still reads a string by switching a flag at each single
quotation mark, one line at a time, and the grammar's macro text has no triple-quoted lexeme. Three quotation marks
are then an empty string and an opening quotation mark, which gives the right answer only while the triple-quoted
string holds no quotation mark of its own and stays on one line.

## The texts and what the released pipeline does with them

`run.sh [probe] [profile]` reads every text of `texts/` with the preprocessor grammar's own parser, and then through the
preprocess-then-parse pipeline under each reader of the service. `readings_1_0_19.txt` is its output on release
`1.0.19`'s probe (`5c6784ee34f1`) under `sv_2023`.

| text | what the standard says | release `1.0.19` under `sv_2023` |
|---|---|---|
| `f1_standard_example_macro_text_across_lines.sv` | the standard's own example: the macro is defined, its text is the four-line string | the parser refuses the file; both readers refuse the define (`the macro text is split across a string literal`) |
| `f1_macro_text_string_across_two_lines.sv` | the same on two lines | the same |
| `f2_argument_inside_string_with_a_quote.sv` | `` `G(ZZ) `` is `"""a "b" c"""`: no substitution inside a string literal | both readers write `"""a "ZZ" c"""`, and the parser accepts it |
| `f3_usage_inside_text_string_with_a_quote.sv` | the text is unchanged: `` `M `` is inside a string literal | both readers write `"""a "1" b"""` |
| `f3_usage_inside_macro_text_string_with_a_quote.sv` | the same, in macro text | both readers write `"""a "1" b"""` |
| `f3_usage_on_second_line_of_text_string.sv` | the text is unchanged | both readers expand `` `M `` on the string's second line |
| `f4_line_comment_opener_inside_macro_text_string.sv` | `` `C `` is `"""a " // b"""` | both readers write `"""a "`: the rest was cut as a comment, and the parser refuses the result |
| `f4_block_comment_inside_macro_text_string.sv` | `` `D `` is `"""a " /* b */ c"""` | both readers refuse the define |
| `f5_directive_line_inside_text_string.sv` | the text is unchanged: the second line is inside the string | the tree reader keeps it; the stage reader reads the line as a `` `define `` and the string loses it |
| `list_comma_inside_actual_string_with_a_quote.sv` | one actual | both readers refuse (`E_SVPP_EXTRA_MACRO_ARGUMENT`). **Closed by `1.0.20`** (ledger `SVPP-0038`): this one is an argument list |
| `ok_formal_inside_string_no_inner_quote.sv` | no substitution inside the string | right, by the flag's accident: the string holds no quotation mark |
| `ok_usage_inside_text_string_no_inner_quote.sv` | the text is unchanged | right, for the same reason |

Three of these pass with a string literal whose content the preprocessor changed. Nothing reports it.

## The corpus

`TRIPLE-QUOTE-CENSUS: corpus files=16336 files_with_three_quotes=4 lines_with_three_quotes=11
define_lines_with_three_quotes=2 define_lines_left_open=0` (a scan of the raw bytes, 2026-11-13). The four files are
Verilator's `t_display_qqq.v`, `t_parse_eof_qqq_bad.v`, `t_preproc_eof_qqq_bad.v` and `t_preproc.v`. No corpus define
holds a triple-quoted string with a quotation mark inside it or one that crosses a line, so no corpus reading shows
the defect. It was found by running the standard's own example.

## On release `1.0.21` (probe `db66ebc471d4`, 2026-11-17)

`readings_1_0_21.txt`: every row reads as the standard says; the leaf's release block names them.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

Recorded here before the files left Git. `readings_1_0_20.txt` (release `1.0.20`'s probe `f6ac2abe97db`, `sv_2023`) is quoted
nowhere above and has no totals line. Counted from it: the parser alone accepts 10 of the 12 texts; of the 24 rows of the
pipeline, 16 end with exit code 0, 6 with exit code 3 (`preprocess_failed`) and 2 with exit code 1. The same counts from
`readings_1_0_19.txt`: 10 of 12; 14, 8 and 2. From `readings_1_0_21.txt`: 12 of 12; 22, 0 and 2.
