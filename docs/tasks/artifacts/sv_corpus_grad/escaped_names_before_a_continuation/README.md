# An escaped name before a continuation, an escaped usage in a macro string, a formal list's backslash, a cut line's column

Leaves `SV-CORPUS-GRAD.13c.2v.58`, `.13c.2v.60`, `.13c.2v.61` and `.13c.2v.55` (release `1.0.23`), ledger `SVPP-0055`,
`SVPP-0056`, `SVPP-0057`, `SVPP-0051`.

Seven texts. Six are modules that parse once they are expanded as the standard reads them; the seventh is a module the
parser must refuse, and the question is which column the refusal is reported at. They were written on 2026-11-17, the
first four from the one shape ledger `SVPP-0055` named, the others from what those texts showed.

| text | what it holds | what the standard says | the expanded text holds |
|---|---|---|---|
| `c01_a_usage_with_an_escaped_name_before_a_continuation` | `` `define M `\a\ `` and, on the next line, ` + 2` | "the newline character shall be immediately preceded by a backslash" (§22.5.1): that backslash continues the line and is no character of the name `\a` | `w = 1` |
| `c02_the_macros_own_escaped_name_before_a_continuation` | `` `define \a\ `` and, on the next line, `1` | the same sentence, for the name being defined | `wire w = 1` |
| `c03_two_backslashes_after_a_usages_escaped_name` | `` `define M `\a\\ `` and a line after it | the first backslash is a character of the name `\a\` (§5.6.1: any printable character), the second continues the line | `w = 1` |
| `c04_an_escaped_usage_before_a_continuation_inside_a_macro_string` | ``` `define M(p) `"`\a\ ``` and, on the next line, `` p`" `` | the same sentence inside a macro string, and "expansions of embedded macros" (§22.5.1) | `"1  q"` |
| `s01_an_escaped_usage_inside_a_macro_string` | ``` `define M(p) `"`\a p`" ``` | a `` `" `` "indicates that the expansion shall include the quotation mark, substitution of actual arguments, and expansions of embedded macros" (§22.5.1) | `"1 q"` |
| `f01_a_backslash_that_ends_a_line_inside_a_formal_list` | `` `define M(p = `\a\ `` and, on the next line, `) p`, with `\a` defined as 1 and `\a\` as 2 | a formal list is read to its closing parenthesis; the backslash-newline rule is the macro text's, so the backslash is a character of the default's name | `w = 2;` under `sv_2017`; under `sv_2023` the define is refused (§22.2) |
| `m01_a_refusal_in_the_rest_of_a_cut_line` | `module m; /* a` and, on the next line, ` b */ wire 1w;` | not a sentence of the standard: the service's source map names where a byte of the expanded text came from | the refusal is reported at line 2, column 11 |

`run.sh [probe] [profile] [scratch directory]` runs each text through the preprocess-then-parse pipeline under both readers
of the service and prints one `BEFORE-A-CONTINUATION:` line per text and reader, then the total. `as_the_standard_reads`
says whether the expanded text holds the last column's text (for `m01`, whether the probe's refusal names that column).
It creates its scratch directory and removes nothing.

`f01` has two standard readings, one per edition. 1800-2017 has no sentence against a formal list that runs over two
lines, and the text expands. 1800-2023 §22.2 holds a directive to its line ("Unless specified below as supporting
multiple lines, compiler directives shall be all on one line"), and the list is no macro text. So under the profile
`sv_2023` the runner counts as the standard's reading the preprocessor's refusal that names the formal list (exit
code 3), and a reader that passes the text is not counted. The default reader refuses it before and after this release.
The older reader passes it under every edition: the expansion contract's entry (aa), `PGEN-SVPP-EXPANSION-0063`, which
closes when that reader is retired. `sv_2023_tolerant` admits the list, as `sv_2017` does.

## Readings

- On the probe of svpp `1.0.22` with service `1.1.4` (`675d1ee20713`, 2026-11-17), `readings_1_0_22_sv_2017.txt` and
  `readings_1_0_22_sv_2023.txt`: `BEFORE-A-CONTINUATION-TOTAL: profile=sv_2017 texts=7 readings=14
  readings_as_the_standard_reads=4 readings_that_pass=8 readings_the_preprocessor_refuses=4
  readings_the_parser_refuses=2`; under `sv_2023` the same count as the standard reads, 7 that pass and 5 refusals of the
  preprocessor.
  - `c01`, `c02`, `c03`, `c04`: the default reader refuses each (the usage names a macro nobody defined; `c04`'s macro
    string is left open at its line). The older reader reads the first three as the standard does.
  - `c04`, `s01`: both readers write the usage as written inside the string literal they build, `` "`\a q" ``, and the
    probe passes: the parser reads a string.
  - `f01`: under `sv_2017` the default reader writes `w = 1`, the older reader `w = 2`. Under `sv_2023` the default
    reader refuses the define, which is that edition's reading, and the older reader passes it.
  - `m01`: both readers report the refusal at line 2, column 6. The byte stands at column 11.
- On the probe of svpp `1.0.23` with service `1.1.5` (`58d098221195`, 2026-11-18), `readings_1_0_23_sv_2017.txt` and `readings_1_0_23_sv_2023.txt`: `BEFORE-A-CONTINUATION-TOTAL: profile=sv_2017 texts=7 readings=14 readings_as_the_standard_reads=14 readings_that_pass=12 readings_the_preprocessor_refuses=0 readings_the_parser_refuses=2`; `BEFORE-A-CONTINUATION-TOTAL: profile=sv_2023 texts=7 readings=14 readings_as_the_standard_reads=13 readings_that_pass=11 readings_the_preprocessor_refuses=1 readings_the_parser_refuses=2`. Every text is read as the standard reads it under `sv_2017`. The two readings the parser refuses are `m01`'s, reported at column 11. Under `sv_2023` the default reader refuses `f01` (§22.2), which is that edition's reading, and the older reader passes it: the one reading of fourteen that is not the standard's.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

The last line of each reading whose line is quoted nowhere else in this page, as it stood when the file left Git:

- `readings_1_0_22_sv_2017.txt`: `BEFORE-A-CONTINUATION-TOTAL: profile=sv_2017 texts=7 readings=14 readings_as_the_standard_reads=4 readings_that_pass=8 readings_the_preprocessor_refuses=4 readings_the_parser_refuses=2`
- `readings_1_0_22_sv_2023.txt`: `BEFORE-A-CONTINUATION-TOTAL: profile=sv_2023 texts=7 readings=14 readings_as_the_standard_reads=4 readings_that_pass=7 readings_the_preprocessor_refuses=5 readings_the_parser_refuses=2`
