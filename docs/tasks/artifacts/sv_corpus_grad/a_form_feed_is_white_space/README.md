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
| p07 a form feed before `` `define ``, the macro then used | accepted: the directive is read |
| p08 a form feed in a macro's formal list and in its actual list | accepted |
| p09 `` `undef<FF>M `` and `` `line<FF>3 "f.v" 0 `` | accepted |
| p10 `` `define ``, a vertical tab, `M 1` | refused: a vertical tab is no white space |
| p11 `` `define ``, a no-break space, `M 1` | refused |
| p12 `` `undef ``, a vertical tab, `M` | refused |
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

`WHITE-SPACE-ALL: readings=130 as_wanted=61` (the bundle held 76 readings when the entries were opened, and read 34 of them as
wanted; p07 to p12 were added at the release).

- `family=systemverilog_preprocessor readings=108 as_wanted=54`, the same under each profile. The parser alone and the default
  reader refuse p01, p02, p03, p08 and p09, and accept p04. The older reader passes p01, p02, p08 and p09; it passes p03 too,
  and the SystemVerilog parser after it refuses the directive. The older reader refuses p04. Neither reader reads the define of
  p07: the default reader hands the line on and the SystemVerilog parser refuses it, the older reader refuses the usage as
  undefined. The older reader accepts p10, p11 and p12, a vertical tab or a no-break space after the directive's word. The two
  controls read as wanted.
- `family=systemverilog readings=18 as_wanted=6`, the same under each profile: s01 to s04 are refused where the form feed
  stands (s01: `furthest_position=9`). The two controls read as wanted.
- `family=vhdl readings=4 as_wanted=1`: v01, v02 and v03 are refused.

Witnesses, not judges: Verilator 5.054 and Icarus 13.0 accept s02 and a `` `define `` followed by a form feed. No VHDL tool is
installed on the host.

## The readings on svpp `1.0.28` with service `1.1.12`, SystemVerilog `1.0.254`, VHDL `1.0.9`

`WHITE-SPACE-ALL: readings=130 as_wanted=130` (release probe `da7cac08a643`, 2026-11-22).

- `family=systemverilog_preprocessor readings=108 as_wanted=108`, the same under each profile. The parser alone and both
  readers agree on every text: they accept p01, p02, p03, p05, p07, p08 and p09, and refuse p04, p06, p10, p11 and p12.
- `family=systemverilog readings=18 as_wanted=18`, the same under each profile: s01 to s04 and s06 are accepted, and s05, the
  vertical tab, is refused.
- `family=vhdl readings=4 as_wanted=4`: v01 to v04 are accepted.

## Where, through those releases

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
