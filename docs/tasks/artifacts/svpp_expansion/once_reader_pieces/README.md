# The reader of conditionals: predict the next piece, or ask the grammar? (`SVPP-EXPANSION.9.3`(d) part 3)

Measured 2026-11-13 for svpp release `1.0.20`. The leaf is `docs/tasks/SVPP-EXPANSION.md`, `.9.3`(d) part 3.

## What was asked

The expander reads a conditional (`` `ifdef `` … `` `endif ``) piece by piece on one parser
(`conditions::read_items_once`). To choose the next rule it looks at the text ahead. That look repeats four facts of the
grammar: what inline trivia is, where a keyword ends, that a trailing comment opens with `//`, how a line ends. Since
`ENGINE-UNIVERSAL-SERVICES.121` L5 every generated parser offers `speculate`, which runs a rule and puts the parser back
when it fails, so the reader could take those pieces from the grammar instead. Three steps were owed:

1. Is the copy right today? A census at every decision of the reader.
2. What does asking the grammar cost? The two forms in one binary on the entry clock's three lists.
3. The decision, by a rule written before the clock ran.

## Step 1: the census

`harness::the_single_readings_copies_answer_as_the_grammar_does` (a test of the family) and the instrument
`harness::copies_census` (a file list). At every decision the reader makes from the text, the grammar's own rule is asked
through `speculate` at the same byte. Unit: decisions on which the two answers differ. The same run reads each text with
the reader's other form and holds the two to the same items.

| file | what it holds |
|---|---|
| `census_before_the_fix.txt` | the test's lines on release `1.0.19`'s reader: over 24 written and 33,333 enumerated texts, `keyword_differ=5053` of 130,701 under each edition; the comment and line-end decisions read 0 of 60,155 each. All 1,474 texts on which the two forms differ are `only_the_prediction_gave_up`: the grammar's whole reading took the text. On the 1,504 fixture texts, under four profiles: 0 |
| `census_lists.txt` | the instrument's lines after the fix, on the release test binary: the 236 fixtures under four profiles, the 2,943 files of the Verilog-2005 lane, the 12,308-row corpus sample under three profiles. Every `_differ` reads 0 |

The defect: the reader ended a keyword where no letter, digit or `_` follows (`char::is_alphanumeric() || '_'`). The
grammar ends it with the regex `\b`, whose word class is wider and narrower: it holds combining marks, joiners and
connector punctuation, and it does not hold numbers that are no decimal digit (the superscript two). The two sets agree
on every ASCII character. A scan of the 16,336 corpus files, the Verilog-2005 lane and the fixtures for a conditional
keyword directly followed by a byte above 0x7F finds 0 sites (`scan_keyword_then_non_ascii.py`, its output in
`keyword_then_non_ascii.txt`). The reader now asks the regex engine's own table (`conditions::ends_a_keyword`).

## Step 2: the clock

`run_clock.sh <release test binary>` then `read_clock.py <output directory>`. One process per run; rounds alternate the
two forms; `parse_ms` is the parse alone and `instructions` the process's instructions retired, read from
`/usr/bin/time -l`. Build the binary with `../whole_unit_cost/two_readings.sh build` on the mini tree
(`scripts/engine_mini_tree.sh setup systemverilog_preprocessor`).

| file | what it holds |
|---|---|
| `digest_plain.tsv`, `digest_uvm_macros.tsv`, `digest_uvm_src.tsv` | the value check before the clock: the two forms hold the same digest of every item (range, kind, body, and a conditional's branches), the same item count and the same tiled count on each list |
| `clock_plain.tsv`, `clock_uvm_macros.tsv`, `clock_uvm_src.tsv` | five rounds, `sv_2023`, each list read three times per run, binary `7cf69fa75b5c` |
| `reading.txt` | `read_clock.py`'s output on those tables |

The host was not quiet: load 7.8 falling to 6.7, from jobs of other sessions. The instructions column is the one a
loaded host does not move, and its spread between rounds is 0.06 % to 0.18 %.

| list | parse time, predicted → asked | instructions, predicted → asked |
|---|---|---|
| `plain` (1 file) | 454 → 507 ms, +11.67 % | +9.66 % |
| `uvm_macros` (16 files) | 111 → 118 ms, +6.31 % (inside the seconds' spread of 23 ms) | +6.36 % |
| `uvm_src` (170 files) | 781 → 868 ms, +11.14 % | +10.18 % |

The asking form as built: per item one `pp_if_keyword` through `speculate`; inside a group, when that fails, one
`conditional_keyword` (put back either way); `conditional_tail` and `newline` through `speculate` after a directive;
the closing keyword by `kw_elsif`, `kw_else`, `kw_endif` in turn. Another construction of it was not tried.

## Step 3: the decision

The rule is the docstring of `read_clock.py`. The asking form is slower beyond the spread on all three lists in the
instructions column and on two in the seconds. **The prediction stays**, with step 1's fix. The asking form stays in the
family's tests as the second reading the census holds the first one to, and the census runs at every build of the
family.
