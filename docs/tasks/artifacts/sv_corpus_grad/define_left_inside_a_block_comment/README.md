# A define whose line ends inside a block comment

Leaf `SV-CORPUS-GRAD.13c.2v.62`, ledger `SVPP-0058` (opened 2026-11-18).

Four texts. In each a `` `define `` holds a block comment that is still open at the end of the define's line and closes
on a later line. The first three have nothing after the comment's close; the fourth has text after it and is the
control. Each is a module that parses once the define is read as 1800-2023 reads it.

| text | what it holds | under the 1800-2023 profiles the expanded text holds |
|---|---|---|
| `t01_a_comment_after_the_text_runs_to_the_next_line` | `` `define M 1 /* a comment `` and, on the next line, `that goes on */` | `w = 1 ` |
| `t02_a_comment_alone_runs_to_the_next_line` | `` `define M /* a comment `` and `that goes on */` | `wire w;` |
| `t03_a_comment_runs_over_three_lines` | the first text with one more line inside the comment | `w = 1 ` |
| `t04_text_after_the_comments_close` | `` `define M 1 /* a comment `` and `that goes on */ + 2` | `+ 2;` |

## What the standards say

One reading per edition.

- 1364-2005 §19.3.1 and 1800-2017 §22.5.1: "The first newline character not preceded by a backslash shall end the macro
  text", and the text "shall not be split across" a comment. The define's text ends inside the comment, so the define
  is refused.
- 1800-2023 §22.5.1: "A newline character that is not contained in a triple-quoted string literal or in a block comment
  and is not preceded by a backslash shall end the macro text." The comment carries the line and the define is read.

## The runner

`run.sh [probe] [profile] [scratch directory]` reads each text three ways: with the preprocessor parser alone
(`--parse systemverilog_preprocessor`), then through the preprocess-then-parse pipeline under the service's default
reader (`tree`) and under its older reader (`stage`). It prints one `DEFINE-IN-A-COMMENT:` line per text and reading,
then the total.

`as_the_standard_reads` is, under the profiles `verilog_2005` and `sv_2017`: the parser refuses the text, and a reader
refuses it with the words "a block comment opened in the macro text is not closed before the text ends" (exit code 3).
Under the 1800-2023 profiles: the parser accepts the text, and the expanded text holds the last column above.

It creates its scratch directory and removes nothing.

## Readings

- On the probe of svpp `1.0.23` with service `1.1.5` (`58d098221195`, 2026-11-18), `readings_1_0_23_verilog_2005.txt`,
  `readings_1_0_23_sv_2017.txt` and `readings_1_0_23_sv_2023.txt`:
  `DEFINE-IN-A-COMMENT-TOTAL: profile=verilog_2005 texts=4 readings=12 readings_as_the_standard_reads=6`;
  `DEFINE-IN-A-COMMENT-TOTAL: profile=sv_2017 texts=4 readings=12 readings_as_the_standard_reads=6`;
  `DEFINE-IN-A-COMMENT-TOTAL: profile=sv_2023 texts=4 readings=12 readings_as_the_standard_reads=12`.
  - Under the two older editions, for `t01`, `t02` and `t03`: the parser accepts the text, and its tree holds the
    comment over lines as the define's `end`. The default reader accepts the define and writes the comment, with its
    line ends, where the macro is used; the probe exits 0, because the SystemVerilog parser reads a comment. The older
    reader refuses the define with the clause.
  - `t04`: all three refuse under the older editions.
  - Under `sv_2023` every reading is the standard's.
- On the probe of svpp `1.0.24` with service `1.1.6` (`77426d97bbfa`, 2026-11-18), `readings_1_0_24_verilog_2005.txt`, `readings_1_0_24_sv_2017.txt` and `readings_1_0_24_sv_2023.txt`: `DEFINE-IN-A-COMMENT-TOTAL: profile=verilog_2005 texts=4 readings=12 readings_as_the_standard_reads=12`; `DEFINE-IN-A-COMMENT-TOTAL: profile=sv_2017 texts=4 readings=12 readings_as_the_standard_reads=12`; `DEFINE-IN-A-COMMENT-TOTAL: profile=sv_2023 texts=4 readings=12 readings_as_the_standard_reads=12`. Every reading is the standard's: the parser and both readers refuse the three texts under the two older editions.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.
