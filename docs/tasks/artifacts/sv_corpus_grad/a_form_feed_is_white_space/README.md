# Which characters are white space between tokens

Leaf `SV-CORPUS-GRAD.13c.2v.71` and leaf `ENGINE-UNIVERSAL-SERVICES.129`; ledger `SVPP-0072`, `SV-0139`, `VHDL-0008`.

## The standards

- IEEE 1800-2017 §5.3: "White space shall contain the characters for spaces, tabs, newlines, and formfeeds." IEEE 1364-2005
  §3.2 has the same sentence. IEEE 1800-2023 §5.3 adds the end of file.
- IEEE 1800 §5.6.1: an escaped identifier shall "end with white space".
- IEEE 1076-2019 §15.3: "A separator is either a space character (SPACE or NBSP), a format effector, or the end of a line."
  §15.2: "Format effectors are the ISO/IEC (and ASCII) characters called horizontal tabulation, vertical tabulation, carriage
  return, line feed, and form feed."

So a form feed separates tokens in SystemVerilog and Verilog, and a form feed, a vertical tab and a no-break space separate
lexical elements in VHDL. A vertical tab is no white space in SystemVerilog: §5.3 does not name it.

## The texts

`run.sh` writes every text itself, with `printf`, so each byte is in the script: `\f` is the form feed (0x0C), `\v` the
vertical tab (0x0B), `\302\240` the no-break space in UTF-8. In the table `<FF>` stands for the form feed.

| text | wanted |
|---|---|
| p01 `` `define<FF>M 1 ``, the macro then used in a module | accepted |
| p02 `` `ifdef<FF>X `` … `` `endif `` | accepted |
| p03 `` `timescale 1ns<FF>/<FF>1ps `` | accepted |
| p04 in a block the compiler ignores, `` `\<FF>x `` | refused, as p06: the escaped name would hold no character |
| p05 control: p01 with a space | accepted |
| p06 control: p04 with a space | refused |
| s01 a form feed between a module's items | accepted |
| s02 a form feed between the tokens of a declaration and of an assignment | accepted |
| s03 `wire \abc<FF>;` | accepted: the escaped name ends at the form feed |
| s04 `wire \abc<FF>, d;` | accepted |
| s05 control: a vertical tab between two items | refused |
| s06 control: s01 with spaces | accepted |
| v01 a form feed between VHDL lexical elements | accepted |
| v02 a vertical tab between them | accepted |
| v03 a no-break space between them | accepted |
| v04 control: spaces | accepted |

The `p` texts are read by the preprocessor parser alone and by each reader of the preprocessing service followed by the
SystemVerilog parser, under `verilog_2005`, `sv_2017` and `sv_2023`. The `s` texts are read by the SystemVerilog parser alone
under the same three profiles. The `v` texts are read by the VHDL parser.

## The readings on svpp `1.0.27` with service `1.1.11`, SystemVerilog `1.0.253`, VHDL `1.0.8` (release probe `8e14affe776e`, 2026-11-21)

`WHITE-SPACE-ALL: readings=76 as_wanted=34`.

- `family=systemverilog_preprocessor readings=54 as_wanted=27`, the same under each profile. The parser alone and the default
  reader refuse p01, p02 and p03, and accept p04. The older reader passes p01 and p02; it passes p03 too, and the SystemVerilog
  parser after it refuses the directive. The older reader refuses p04. The two controls read as wanted.
- `family=systemverilog readings=18 as_wanted=6`, the same under each profile: s01 to s04 are refused where the form feed
  stands (s01: `furthest_position=9`). The two controls read as wanted.
- `family=vhdl readings=4 as_wanted=1`: v01, v02 and v03 are refused.

Witnesses, not judges: Verilator 5.054 and Icarus 13.0 accept s02 and a `` `define `` followed by a form feed. No VHDL tool is
installed on the host.

## Where

- The preprocessor grammar's layout inside a directive holds a space and a tab: `space_or_tab := /[ \t]+/`, `inline_trivia_run`,
  `directive_ahead`, `macro_string_ahead`. Its escaped names end at a space, a tab or a line end (`[^ \t\r\n]`), and so does the
  service's `escaped_identifier_end`.
- The SystemVerilog and VHDL parsers take their layout from the engine's generated skipper. Its white space is four bytes for
  every grammar: `matches!(b, b' ' | b'\t' | b'\n' | b'\r')` in `consume_optional_whitespace`, written by
  `rust/src/ast_pipeline/ast_based_generator.rs`, and the same test in the interpreter (`rust/src/parse_harness_interpreter.rs`).
  A grammar has no way to say which characters its language counts as white space.

## The readings files are not in Git

What a run prints is written under the scratch directory (default `rust/target/svpp_a_form_feed_is_white_space`); re-run the
runner to read it: `bash docs/tasks/artifacts/sv_corpus_grad/a_form_feed_is_white_space/run.sh [probe] [scratch directory]`.
