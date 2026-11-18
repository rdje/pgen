# The tokens of macro text beside a macro string, a paste, a block comment and a string literal

Leaf `SV-CORPUS-GRAD.13c.2v.52` (release `1.0.21`), ledger `SVPP-0044`, `SVPP-0046`, `SVPP-0047`, `SVPP-0048`.

Seven texts, each a define and one usage. They were written on 2026-11-16 from the differences the readers' differential
found (`TOOLBOX.md` §1.5m); each is the shortest text of its class made into a module that should parse.

| text | what it holds | what the standard says |
|---|---|---|
| `f1_comment_after_a_macro_string_that_nothing_closes` | `` `define O(x) `"x // c `` | a `` `" `` that nothing closes opens no macro string; the comment is no part of the macro's text (§22.5.1) |
| `f2_block_comment_opener_inside_a_macro_string` | `` `define G(x) `"x/*.sv`" `` | between two `` `" `` stands the body of a string literal: `/*` there is two characters |
| `f3_comment_after_a_paste_then_a_string` | ``` `define P(a) $display(a , ``"b"); // c ``` | a paste is one token; the quotation mark after it opens the string `"b"`; the comment is cut |
| `f4_string_left_open_after_a_paste` | ``` `define P(a) a , ``"b ``` | the macro text is split across a string literal: refused (§22.5.1) |
| `f5_formal_named_in_a_block_comment` | `` `define F(p) p /* the p */ ``, used as `` `F("x*/y") `` | a comment is white space (§5.4): the formal's name in it is no use of the formal |
| `f6_formal_after_a_string_that_ends_in_a_backtick` | `` `define TICKED(p) {"`", p} `` | "the \" starts a string literal whose last character is `` ` `` and is terminated by the \" of `` `" ``" (§22.5.1); the formal after it is replaced |
| `ok_macro_string_then_comment` | `` `define URL(x) `"http://x/y`" // c `` | the control: read right before and after |

`run.sh [probe] [profile] [scratch directory]` runs each text through the preprocess-then-parse pipeline under both readers
of the service and prints one `MACRO-TEXT-TOKENS:` line per text and reader, then the total. It creates its scratch
directory and removes nothing.

`census.py` (from the repository root) counts the shapes over every `` `define `` of the SystemVerilog corpus and prints one
`MACRO-TEXT-TOKEN-CENSUS:` line.

## The rows the release moves

`declared_movers_1_0_21.tsv` is the table release `1.0.21`'s chain ran with (`scripts/sv_rekey_movers.py --declared-movers`):
six rows.

- One file under each of three profiles moves its verdict: sv2v's `test/core/no_default_param.sv`, `fail` to `pp_fail`.
  Its define leaves a string literal open (`f4` above), and it is refused at the define where the parser refused its
  expansion.
- Three OpenTitan packages under `sv_2017` keep their verdict and the source line and column of their refusal, and
  are refused at another byte of the expanded text (by 10, 15 and 18): the formal of UVM's `uvm_field_utils_begin(T)`
  is named in a block comment (`f5` above) and is no longer replaced there. `scripts/sv_rekey_mover_text.py` reads
  each as `text_moved_inside_block_comments_only`. The chain's third run stopped on these three, which the table
  did not name then, and was resumed with them named: `REKEY-MOVERS: DECLARED-ONLY declared=9` on the pipeline
  readings (four lane rows under `sv_2017`, one under each 2023 profile, three library units), `declared=1` on the
  tables.

## Readings

- On the probe of svpp `1.0.20` with service `1.1.2` (`e036275d0fe2`), `readings_service_1_1_2_sv_2017.txt`: `MACRO-TEXT-TOKENS-TOTAL: profile=sv_2017 texts=7 readings_that_keep_a_comment=4 readings_with_a_formal_left_as_written=2 readings_the_preprocessor_refuses=2 readings_the_parser_refuses=6`. Under `sv_2023` the last count is `4`: that edition drops a block comment when the macro is defined, so `f5` reads right.
- The corpus, 2026-11-16: `MACRO-TEXT-TOKEN-CENSUS: corpus files=16336 defines=8157 paste_then_quote=6 paste_then_quote_then_line_comment=0 formal_named_in_a_block_comment=8 string_that_ends_in_a_backtick=5 string_that_ends_in_a_backtick_then_a_formal=0 macro_string_nothing_closes=2 macro_string_nothing_closes_then_a_line_comment=0 backslash_before_a_token_character=6 define_line_that_ends_with_two_backslashes=0 comment_opener_right_after_a_backslash=0`.

## On release `1.0.21` (probe `db66ebc471d4`, 2026-11-17)

`readings_1_0_21_sv_2017.txt`, `readings_1_0_21_sv_2023.txt`: `MACRO-TEXT-TOKENS-TOTAL: profile=sv_2017 texts=7 readings_that_keep_a_comment=0 readings_with_a_formal_left_as_written=0 readings_the_preprocessor_refuses=2 readings_the_parser_refuses=0`; `MACRO-TEXT-TOKENS-TOTAL: profile=sv_2023 texts=7 readings_that_keep_a_comment=0 readings_with_a_formal_left_as_written=0 readings_the_preprocessor_refuses=2 readings_the_parser_refuses=0`.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

Recorded here before the files left Git, and quoted nowhere above: on preprocessing service `1.1.2`'s probe (`e036275d0fe2`),
`readings_service_1_1_2_sv_2023.txt` read
`MACRO-TEXT-TOKENS-TOTAL: profile=sv_2023 texts=7 readings_that_keep_a_comment=4 readings_with_a_formal_left_as_written=2 readings_the_preprocessor_refuses=2 readings_the_parser_refuses=4`.
