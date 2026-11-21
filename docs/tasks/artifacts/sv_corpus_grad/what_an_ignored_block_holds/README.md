# What an ignored block holds

`SV-CORPUS-GRAD.13c.2v.67` (from `.13c.2v.66` items 8 and 9), ledger `SVPP-0065`. Six texts on what a conditional block the
compiler ignores may hold, read by both readers of the preprocessing service: `bash run.sh [probe] [profile] [scratch]`. The
runner's header lists the texts and what each wants.

## The standard

- IEEE 1800-2017 §22.6: "Any group of lines that the compiler ignores shall still follow the SystemVerilog lexical conventions
  for white space, comments, numbers, strings, identifiers, keywords, and operators."
- IEEE 1800-2023 §22.6: "Any block_of_text that the compiler ignores shall still follow the SystemVerilog lexical conventions as
  specified in Clause 5."
- IEEE 1364-2005 §19.4: "Any group of lines that the compiler ignores shall still follow the Verilog HDL lexical conventions for
  white space, comments, numbers, strings, identifiers, keywords, and operators."

A string literal is contained in a single line (1800 §5.9, 1364-2005 §3.6). So a quotation mark that nothing closes on its line
is illegal in a block the compiler ignores, as in one it reads. In an ignored block a define is not processed, so the reason is
the lexical conventions, not the clause on macro text (1800 §22.5.1, 1364-2005 §19.3.1), which is the reason in a compiled block.

## The readings on svpp `1.0.25` (service `1.1.8`, release probe `447cf517cc9c`, 2026-11-20)

`IGNORED-BLOCK-TOTAL: profile=P readings=12 verdicts_as_the_standard_reads=8 refusals_wanted=10 refusals_naming_the_clause_that_holds=4` under each of `verilog_2005`, `sv_2017` and `sv_2023`. The default reader (`tree`) refuses the four texts whose ignored block holds an open string; the older reader
(`stage`) accepts all four, under every profile (ledger `SVPP-0065`). The two controls read as the standard does on both. Of the
default reader's four refusals, two name the lexical clause (a line of text, i1 and i3) and two the clause on macro text (a
define, i2 and i4): the parser's refusal pass names the define's clause, and the parser cannot know whether the block is
compiled (`.13c.2v.67`'s second item).

## The readings on service `1.1.9` (svpp `1.0.25`, release probe `bcc36ba11892`, 2026-11-20)

12 of 12 verdicts as the standard reads them, and 8 of the 10 wanted refusals naming the clause that holds, under each of `verilog_2005`, `sv_2017` and `sv_2023` (`IGNORED-BLOCK-TOTAL: readings=12 verdicts_as_the_standard_reads=12 refusals_wanted=10 refusals_naming_the_clause_that_holds=8`; 8 of 12 verdicts on service `1.1.8`). The older reader refuses the four texts as the default reader does, and names the rule for an ignored block. The two refusals that do not name the clause that holds are the default reader's, for a define (i2, i4): it names the clause on macro text, which the parser's refusal gives and which holds only for a compiled block (`SV-CORPUS-GRAD.13c.2v.68`).

## The readings on svpp `1.0.26` with service `1.1.10` (release probe 33be8ff57b36)

12 of 12 verdicts as the standard reads them, and 10 of the 10 wanted refusals naming the clause that holds, under each of `verilog_2005`, `sv_2017` and `sv_2023` (`IGNORED-BLOCK-TOTAL: readings=12 verdicts_as_the_standard_reads=12 refusals_wanted=10 refusals_naming_the_clause_that_holds=10`). The two left on `1.1.9` were the default reader's, for a define (i2, i4): inside a conditional the parser now names both readings (`macro_text_split_across_string_in_a_conditional`), the one that holds among them (`SV-CORPUS-GRAD.13c.2v.68`).

## The readings files are not in Git

`readings_<release>_<profile>.txt` beside this file is what a run prints; the commit hook refuses it (generated artifacts stay
out of Git). Re-run the runner to read them.
