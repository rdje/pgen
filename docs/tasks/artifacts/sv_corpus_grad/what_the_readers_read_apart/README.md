# Three texts the parser and the two readers read apart

Leaf `SV-CORPUS-GRAD.13c.2v.72`; ledger `SVPP-0073`, `SVPP-0074`, `SVPP-0075`.

Found by the readers' test of white space of svpp `1.0.28`
(`a_form_feed_reads_as_a_space_and_the_readers_agree_on_every_other_character`, `rust/src/families/systemverilog/expander/harness.rs`).
That test puts a character at each place where white space may stand. On the characters that are no white space, the
preprocessing service's two readers parted in ten places, and in none because of white space: the character is ordinary
text there, and the readers part on that text. These are the texts with the character taken out.

## The standards

- IEEE 1800-2017 §22.6 Syntax 22-5 and IEEE 1364-2005 §19.4 Syntax 19-5: `` `ifdef text_macro_identifier ``.
- IEEE 1800-2023 §22.6: `` `ifdef ifdef_condition ``, an `ifdef_macro_expression`: a name, a parenthesised expression, and
  the operators `!`, `&&`, `||`, `->`, `<->`.
- IEEE 1800 §5.6.1 and IEEE 1364-2005 §3.7.1: an escaped identifier holds "any of the printable ASCII characters … (the
  decimal values 33 through 126)".

## The texts

`run.sh` writes every text itself, with `printf`, so each byte is in the script: `\v` is the vertical tab (0x0B), `\001`
the byte 0x01.

| text | wanted | entry |
|---|---|---|
| c0 control: `` `ifdef X `` … `` `endif `` | accepted | |
| c1 `` `ifdef +X `` … `` `endif `` | refused under every edition | `SVPP-0073` |
| c2 `` `ifdef (X) `` … `` `endif `` | refused under 1364-2005 and 1800-2017; accepted under 1800-2023 | `SVPP-0073` |
| c3 `` `define ZERO ``, then `` `ifdef ( ZERO ) `` around the line `module m;` | refused under 1364-2005 and 1800-2017; accepted under 1800-2023, the group kept | `SVPP-0073` |
| n1 in a block the compiler ignores, `` `\ ``, a vertical tab, `x` | refused | `SVPP-0074` |
| n2 the same with the byte 0x01 | refused | `SVPP-0074` |
| d0 control: `` `define M 1 `` on its own line, the macro used on the next | accepted | |
| d1 `` `define M 1 `` after `wire w;` on one line, the macro used on the next | accepted | `SVPP-0075` |

In c3 the group holds the module's header. A reader that skips the group leaves `endmodule` alone, which the SystemVerilog
parser refuses, so the text is accepted only where the condition is evaluated.

Each text is read by the preprocessor parser alone and by each reader of the preprocessing service followed by the
SystemVerilog parser, under `verilog_2005`, `sv_2017` and `sv_2023`.

## The readings on svpp `1.0.27` with service `1.1.11` (release probe `8e14affe776e`, 2026-11-21)

`READ-APART-TOTAL: readings=72 as_wanted=49`.

- c1, c2 and c3 (`SVPP-0073`): the older reader passes c1 under every edition, and c2 and c3 under 1364-2005 and 1800-2017,
  with the warning `W_SVPP_INVALID_CONDITIONAL_SYMBOL`; it reads the argument as a name that is not defined. Under 1800-2023
  it skips the group of c3, which the default reader keeps. The parser alone and the default reader read all three as wanted.
- n1 and n2 (`SVPP-0074`): the parser alone and the default reader accept both; the older reader refuses them.
- d1 (`SVPP-0075`): the older reader reads no define and refuses the usage as an undefined macro. The parser alone and the
  default reader read it; so do Verilator 5.054 and Icarus 13.0.

The build of svpp `1.0.28` with service `1.1.12` reads the same 23 rows apart: that release changes none of the three.

## The readings files are not in Git

What a run prints is written under the scratch directory (default `rust/target/svpp_what_the_readers_read_apart`); re-run the
runner to read it: `bash docs/tasks/artifacts/sv_corpus_grad/what_the_readers_read_apart/run.sh [probe] [scratch directory]`.
