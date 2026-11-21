# How an ignored define is read

`SV-CORPUS-GRAD.13c.2v.68` (svpp `1.0.26`, preprocessing service `1.1.10`). Eleven texts on how a define is read in a block
the compiler ignores, read by the `systemverilog_preprocessor` parser alone and by both readers of the preprocessing service:
`bash run.sh [probe] [profile] [scratch]`. The runner's header lists the texts and the verdict each wants, per edition.

## The standard, and what it leaves open

- IEEE 1800-2017 §22.6: "Any group of lines that the compiler ignores shall still follow the SystemVerilog lexical conventions
  for white space, comments, numbers, strings, identifiers, keywords, and operators." 1800-2023 §22.6: "Any block_of_text that
  the compiler ignores shall still follow the SystemVerilog lexical conventions as specified in Clause 5." 1364-2005 §19.4: as
  1800-2017, for the Verilog HDL.
- IEEE 1800-2017 §22.5.1: "The first newline character not preceded by a backslash shall end the macro text." 1800-2023
  §22.5.1: "A newline character that is not contained in a triple-quoted string literal or in a block comment and is not
  preceded by a backslash shall end the macro text."

§22.6 names only the lexical conventions for an ignored block. It does not say whether a define's own reading holds there:
its continuation, its macro-text tokens (`` `" ``, `` `\`" ``, ```` `` ````), a block comment that carries it under 1800-2023.

## The decision (`PGEN-SV-CORPUS-GRAD-0530`)

An item's extent does not depend on whether its block is compiled. A define in an ignored block extends as it would compiled,
by the edition, and its text is read by the lexical conventions and the edition's macro-text tokens. The common
`` `define BAR(x) \ `` needs it: a backslash before a line end is no identifier, so the continuation is the only reading under
which that line is lexical at all. What makes a compiled define malformed and is no lexical convention is not refused in an
ignored block: under 1364-2005 and 1800-2017 a block comment the text leaves open is an ordinary comment, which may cross lines.

## The witnesses (read 2026-11-20; `X` undefined; rc 0 accepts)

| text | Verilator 5.054 | Icarus 13.0 | the decision |
|---|---|---|---|
| w01 `` `define M `\\ `` then `` `endif `` | 0 | 0 | refused: both tools read the backslash as a name's last character; §22.5.1's sentence decides against both |
| w03 `` `define M `\`"/* `` then `` `endif `` | 1 ("Unterminated string") | 1 (the `` `ifdef `` lacks an `` `endif ``) | refused under IEEE 1800: the escaped quote is a token wherever it stands in a define's text (§22.5.1: "The `` `define `` macro text can also include `` `" ``, `` `\`" ``, and ```` `` ````."), and the block comment after it takes the `` `endif `` (svpp `1.0.27`, ledger `SVPP-0070`; through `1.0.26` accepted, read as a grave accent and an escaped name). Under 1364-2005, which has no such token: accepted, an escaped name that holds `/*` |
| w04 `` `define BAR(x) \ `` then `x` | 0 | 0 | accepted |
| w05 `` `define M a \ `` then two `` `endif `` | 0 (joins) | 1 (does not join) | accepted: the first `` `endif `` is macro text |
| w06 `` `define M a /* b `` then `` `endif */ `` then `` `endif `` | 0 | 0 | accepted: the first `` `endif `` is comment text |

## The readings on svpp `1.0.25` with service `1.1.9` (release probe `bcc36ba11892`, 2026-11-20)

`IGNORED-DEFINE-TOTAL: readings=33 as_wanted=24` under `verilog_2005`, `as_wanted=23` under `sv_2017` and under `sv_2023`. The
parser alone and the default reader accepted w01 and w02 under every edition, and w08 under 1364-2005 (they read a usage of
`` `\` `` and the string `" "`), and refused w07 under the 1800 editions. The older reader accepted w02 (it read `` `\\ `` as an
escaped usage) and refused w03 under 1800-2023, w06 under 1364-2005 and 1800-2017, and w09 under the 1800 editions. The default
reader refused w10 as an undefined macro, `p`, which an ignored block never expands.

## The readings on svpp `1.0.26` with service `1.1.10`

`IGNORED-DEFINE-TOTAL: readings=33 as_wanted=33` under each of `verilog_2005`, `sv_2017` and `sv_2023` (release probe `33be8ff57b36`, 2026-11-21). The parser alone and both readers agree on every text: they refuse w01, w02, w08 and w10 under every edition, and w07 and w09 under 1364-2005 (that edition has no paste and no macro string, so their grave accents begin nothing); they accept c1 and w03 to w06 under every edition, and w07 and w09 under the 1800 editions. Both readers refuse w10 by the clause of a grave accent in a block the compiler ignores, not as an undefined macro.

Read against the verdicts wanted since svpp `1.0.27` (w03 and w07 refused under IEEE 1800, `SVPP-0070`), the same probe reads
`IGNORED-DEFINE-TOTAL: readings=33 as_wanted=33` under `verilog_2005` and `as_wanted=27` under `sv_2017` and `sv_2023`: the
parser alone and both readers accepted w03 and w07 under the 1800 editions.

## The readings on svpp `1.0.27` with service `1.1.11`

`IGNORED-DEFINE-TOTAL: readings=33 as_wanted=33` under each of `verilog_2005`, `sv_2017` and `sv_2023` (release probe `8e14affe776e`, 2026-11-21). The parser alone and both readers agree on every text: they refuse w01, w02, w07, w08 and w10 under every edition, w03 under the 1800 editions (`SVPP-0070`) and w09 under 1364-2005; they accept c1 and w04 to w06 under every edition, w03 under 1364-2005 and w09 under the 1800 editions.

## The readings files are not in Git

What a run prints is written under the scratch directory (default `rust/target/svpp_how_an_ignored_define_is_read/<profile>`);
re-run the runner to read it.
