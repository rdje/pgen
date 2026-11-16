# The examples the standards print under their compiler-directive clause (`SV-CORPUS-GRAD.13c.2v.50`, owed item 5)

Started 2026-11-13, first read 2026-11-16 on svpp release `1.0.20`.

## Why

A clause's own examples are the one set of texts that covers the clause on purpose. The corpus does not: of its 16,336
files, 4 hold three quotation marks in a row. On 2026-11-13 the example 1800-2023 prints under §22.5.1 for a
triple-quoted string in a macro definition turned out to be refused, five weeks after the sentence above it was first
quoted in a leaf. This directory makes the examples a population that is run.

## What is here

| file | what it holds |
|---|---|
| `examples_1800_2023.txt` | 44 blocks: every example of IEEE 1800-2023 clause 22 up to §22.14.1, with what the standard says of each. Its header explains the cells. 40 are the standard's text; 4 are marked `adapted` (an ellipsis left out, a usage that names the wrong macro, an all-ASCII twin of one) |
| `examples_1800_2017.txt` | the 30 of those that IEEE 1800-2017 prints line for line, with that file's line numbers. Derived |
| `examples_1364_2005.txt` | the 6 that IEEE 1364-2005 clause 19 prints line for line. Derived |
| `run.py` | reads an examples file with the preprocessor grammar's own parser and through the pipeline under each reader of the service; one `CLAUSE22:` line per example and reader, and a total |
| `readings_1_0_20_sv_2023.txt`, `readings_1_0_20_sv_2017.txt`, `readings_1_0_20_verilog_2005.txt` | `run.py`'s output on release `1.0.20`'s probe (`f6ac2abe97db`) |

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

## Not done

- 14 of the 44 examples are in 1800-2017 in another form (another macro name, a shorter comment example, no escaped macro
  name) or are new in 1800-2023. The 2017 forms are not transcribed.
- 1364-2005 clause 19 has its own examples beyond the 6 shared ones. Not transcribed.
- §22.14.2 onward (the keyword tables) has no example text. The examples of §22.14.1 are in, three of them adapted.
- `oracle=implied` marks 7 examples whose result the standard gives as a rule and not as text; the result written is mine.
