# The examples the standards print under their compiler-directive clause (`SV-CORPUS-GRAD.13c.2v.50`, owed item 5)

Started 2026-11-13, first read 2026-11-16 on svpp release `1.0.20`. Whole since `PGEN-SV-CORPUS-GRAD-0515` (2026-11-16):
every example of the three clauses is a block.

## Why

A clause's own examples are the one set of texts that covers the clause on purpose. The corpus does not: of its 16,336
files, 4 hold three quotation marks in a row. On 2026-11-13 the example 1800-2023 prints under §22.5.1 for a
triple-quoted string in a macro definition turned out to be refused, five weeks after the sentence above it was first
quoted in a leaf. This directory makes the examples a population that is run.

## What is here

| file | what it holds |
|---|---|
| `examples_1800_2023.txt` | 45 blocks: every example of IEEE 1800-2023 clause 22 up to §22.14.1, with what the standard says of each. Its header explains the cells. 38 are the standard's text; 7 are marked `adapted` (an ellipsis left out, a usage that names the wrong macro, an all-ASCII twin of one) |
| `examples_1800_2017.txt` | 40 blocks: the 30 that IEEE 1800-2017 prints line for line with 1800-2023 (derived, with that file's line numbers), and from `macro3_one_actual` on the 10 it prints in a form of its own |
| `examples_1364_2005.txt` | 14 blocks: the 6 that IEEE 1364-2005 clause 19 prints line for line with 1800-2023 (derived), and from `include_forms` on the 8 it prints in a form of its own |
| `run.py` | reads an examples file with the preprocessor grammar's own parser and through the pipeline under each reader of the service; one `CLAUSE22:` line per example and reader, and a total |
| `readings_1_0_20_sv_2023.txt`, `readings_1_0_20_sv_2017.txt`, `readings_1_0_20_verilog_2005.txt` | `run.py`'s output on release `1.0.20`'s probe (`f6ac2abe97db`), over the bank as it was then (44, 30 and 6 blocks) |
| `readings_service_1_1_2_sv_2023.txt`, `readings_service_1_1_2_sv_2017.txt`, `readings_service_1_1_2_verilog_2005.txt` | the same on preprocessing service `1.1.2`'s probe (`e036275d0fe2`), over the whole bank |

```bash
D=docs/tasks/artifacts/sv_corpus_grad/clause22_examples
python3 $D/run.py $D/examples_1800_2023.txt --profile sv_2023
python3 $D/run.py $D/examples_1800_2017.txt --profile sv_2017
python3 $D/run.py $D/examples_1364_2005.txt --profile verilog_2005
```

An example is `expands` (the standard prints, or its rule fixes, the expanded text), `legal`, `illegal` (the standard
calls the usage illegal, so the preprocessor refuses), `syntax` (the text names files that do not exist, so only the
parser reads it), and with `+passes` or `refused` where it is a whole description. The comparison of an expanded text
removes comments and white space outside string literals from both sides.

## What release `1.0.20` reads

| edition | examples | readings | as the standard says | not |
|---|---|---|---|---|
| 1800-2023, `sv_2023` | 44 | 88 | 81 | 7, in 4 examples |
| 1800-2017, `sv_2017` | 30 | 60 | 60 | 0 |
| 1364-2005, `verilog_2005` | 6 | 12 | 12 | 0 |

The four examples that do not read as 1800-2023 says:

| example | what happens | owner |
|---|---|---|
| `triple_quoted_macro_text` (§22.5.1, a macro whose text is a four-line triple-quoted string) | the parser refuses the file and both readers refuse the define | `SV-CORPUS-GRAD.13c.2v.50`, ledger `SVPP-0040`, `SVPP-0041` |
| `macro_triple_quote` (§22.5.1, the `` `""" `` example as printed, with its en dash) | the pipeline panics under both readers, exit code 101: a character outside ASCII in macro text | `SV-CORPUS-GRAD.13c.2v.51`, ledger `SVPP-0042` |
| `macro_triple_quote_ascii` (the same with a hyphen) | both readers lose the line ends inside the `` `""" `` and keep the trailing `// end of macro` comment inside the expansion | `SV-CORPUS-GRAD.13c.2v.50`, ledger `SVPP-0041` |
| `ifdef_example_4_expressions` (§22.6 Example 4), under the stage reader | the stage reads `` `ifdef (a && b) `` as one undefined symbol, warns and skips the group; the tree reader evaluates it | `SVPP-EXPANSION.5`(y), open; adjudicated for the tree in `SVPP-EXPANSION.9.3`(b) |

## What preprocessing service `1.1.2` reads, over the whole bank

| edition | examples | readings | as the standard says | not |
|---|---|---|---|---|
| 1800-2023, `sv_2023` | 45 | 90 | 83 | 7, in the same 4 examples |
| 1800-2017, `sv_2017` | 40 | 80 | 80 | 0 |
| 1364-2005, `verilog_2005` | 14 | 28 | 28 | 0 |

The example with the en dash no longer ends the process (`SVPP-0042`, closed). It reads as its ASCII twin does, and both
still differ from the standard (`SVPP-0041`).

## What the bank holds, and what it leaves out

- Of the 14 examples of 1800-2023 that 1800-2017 does not print line for line, 9 stand in 1800-2017 in a form of its own
  (`MACRO3` where 1800-2023 writes an escaped name, `_master`, a space before a semicolon, its four `` `begin_keywords ``
  examples) and are transcribed; 5 are new in 1800-2023 (the comment examples, the two triple-quoted ones with the ASCII
  twin, Example 4 of §22.6).
- 1364-2005's own 7 are transcribed. That standard prints two things wrong, and the blocks say so: the result of its
  `max` example closes a parenthesis too early, and its Example 3 writes two string literals with no comma between them.
- The module with no directive (§22.14.1, whose comment names a directive) is a block in all three files.
- §22.14.2 onward (the keyword tables) has no example text. The examples of §22.14.1 are in, four of them adapted.
- `oracle=implied` marks 6 examples of the 1800-2023 file whose result the standard gives as a rule and not as text; the result
  written is mine.
- No example line is left out. Every line of the three clause files that begins with a grave accent, and every line that
  looks like code, was looked up in the bank. What stands in no block: the directive lists, the syntax boxes' templates,
  prose, the results the standards print, the lines marked `adapted`, and 1364-2005's misprinted result.

## Corrected on 2026-11-16

The first version of this page (`PGEN-SV-CORPUS-GRAD-0514`) said 4 blocks of the 1800-2023 file were `adapted`, 7 were
`implied` and three examples of §22.14.1 were adapted. The file held 6, 6 and four. The line cells of six derived blocks
named a wrong first line (`33-379` for an example that stands at `371-379`): the derivation took the first place each
line stands in the standard's file. The numbers above are counted from the files, and each cell is the smallest window
that holds the block's lines in order.

## On release `1.0.21` (probe `db66ebc471d4`, 2026-11-17)

`readings_1_0_21_*.txt`: `CLAUSE22-TOTAL: profile=sv_2023 examples=45 readings=90 ok=89 differs=1`; `CLAUSE22-TOTAL: profile=sv_2017 examples=40 readings=80 ok=80 differs=0`; `CLAUSE22-TOTAL: profile=verilog_2005 examples=14 readings=28 ok=28 differs=0`. The one example that differs under `sv_2023` is `ifdef_example_4_expressions` (`SVPP-EXPANSION.5`(y)).

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

The last line of each reading whose line is quoted nowhere else in this page, as it stood when the file left Git:

- `readings_1_0_20_sv_2017.txt`: `CLAUSE22-TOTAL: profile=sv_2017 examples=30 readings=60 ok=60 differs=0`
- `readings_1_0_20_sv_2023.txt`: `CLAUSE22-TOTAL: profile=sv_2023 examples=44 readings=88 ok=81 differs=7`
- `readings_1_0_20_verilog_2005.txt`: `CLAUSE22-TOTAL: profile=verilog_2005 examples=6 readings=12 ok=12 differs=0`
- `readings_service_1_1_2_sv_2023.txt`: `CLAUSE22-TOTAL: profile=sv_2023 examples=45 readings=90 ok=83 differs=7`
