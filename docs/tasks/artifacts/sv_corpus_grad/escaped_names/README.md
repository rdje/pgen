# A backslash in macro text, an escaped identifier in an actual and in source text, a string literal over a line

Leaf `SV-CORPUS-GRAD.13c.2v.54` (release `1.0.22`), ledger `SVPP-0049`, `SVPP-0050`, `SVPP-0053`, `SVPP-0054`.

Eleven texts, each a module that should parse once it is expanded. They were written on 2026-11-17 from the classes the
readers' differential held open after release `1.0.21` (`TOOLBOX.md` §1.5m) and from reading the service's scanners.

| text | what it holds | what the standard says |
|---|---|---|
| `e01_two_backslashes_at_a_line_end` | `` `define M wire \a\\ `` and, on the next line, `;` | "the newline character shall be immediately preceded by a backslash" (§22.5.1): the second backslash continues the line, the first is a character of the name |
| `e02_a_line_comment_that_ends_in_two_backslashes` | `` `define M wire a; // c \\ `` and, on the next line, `wire b;` | the same sentence; the comment "shall not become part of the substituted text", its backslash with it |
| `e03_quotation_marks_inside_an_escaped_name` | `` `define A(x) wire \"x\" ; `` | an escaped identifier holds "any of the printable ASCII characters" (§5.6.1): the marks open no string literal; the formal is replaced (§22.5.1 exempts string literals only) |
| `e04_two_slashes_inside_an_escaped_name` | `` `define B wire \a//b ; `` | the same: `//` inside the name is no comment |
| `e05_a_block_comment_inside_an_escaped_name` | `` `define C(n) wire \n/**/_x ; `` | the same: `/**/` inside the name is four characters of it |
| `e06_two_slashes_inside_an_escaped_name_of_an_actual` | `` `M(\p//q ) `` | the actual is the identifier `\p//q` |
| `e07_a_quotation_mark_inside_an_escaped_name_in_source_text` | ``wire \a"b ; wire [`W:0] c;`` | the mark is a character of the identifier; the usage after it is one |
| `e08_two_slashes_inside_an_escaped_name_in_source_text` | ``wire \a//b ; wire [`W:0] c;`` | the same for `//` |
| `e09_a_block_comment_opener_inside_an_escaped_name_in_source_text` | `wire \a/* ;`, then a `` `define `` on the next line | the same for `/*`: the next line is a directive |
| `e10_a_string_literal_continued_over_a_line` | `` `define S "FOO \ `` and, on the next line, `BAR (a, b) "` | "A quoted string shall be contained in a single line unless the newline character is immediately preceded by a \ (backslash)" (§5.9): one literal |
| `ok_an_escaped_name_built_with_a_paste` | ``` `define K(n) wire \n``_k ; ``` | the control: the corpus's own shape, read right before and after |

`run.sh [probe] [profile] [scratch directory]` runs each text through the preprocess-then-parse pipeline under both readers
of the service and prints one `ESCAPED-NAMES:` line per text and reader, then the total. It creates its scratch directory
and removes nothing.

`e10` under `sv_2017`: 1800-2017 replaces the backslash and the line end by a line end, so the expanded string literal
holds a line end and the SystemVerilog parser refuses it, before and after this release. What the release changes for
`e10` is the preprocessor parser's tree (one `text` fragment where there were three), which the family's test
`a_string_literal_continued_over_a_line_is_one_fragment_of_the_tree` and a bank case hold.

## Readings

- On the probe of svpp `1.0.21` with service `1.1.3` (`db66ebc471d4`), `readings_1_0_21_sv_2017.txt` and
  `readings_1_0_21_sv_2023.txt`: `ESCAPED-NAMES-TOTAL: profile=sv_2017 texts=11 readings_that_pass=8
  readings_the_preprocessor_refuses=7 readings_the_parser_refuses=7 readings_with_the_actual_cut=2`, and the same counts
  under `sv_2023`.
  - `e03`, `e07`, `e08`: refused by both readers (`e03` as "split across a string literal"; `e07` and `e08` as "an
    internal expansion gap, please report it"). `e09`: refused by the older reader, which read the `` `define `` as comment
    text.
  - `e01`: the default reader ended the define at its first line. `e02`: both readers wrote a backslash back after the
    comment. `e04`: the name was cut at its two slashes. `e05` under `sv_2023`: the comment was dropped from inside the
    name (`\q _x`). All four reach the parser as text it refuses.
  - `e06`: passes, with the identifier cut to `\p`. Nothing reports it.
- On the probe of svpp `1.0.22` with service `1.1.4` (`675d1ee20713`, 2026-11-17), `readings_1_0_22_sv_2017.txt` and `readings_1_0_22_sv_2023.txt`: `ESCAPED-NAMES-TOTAL: profile=sv_2017 texts=11 readings_that_pass=20 readings_the_preprocessor_refuses=0 readings_the_parser_refuses=2 readings_with_the_actual_cut=0`; `ESCAPED-NAMES-TOTAL: profile=sv_2023 texts=11 readings_that_pass=22 readings_the_preprocessor_refuses=0 readings_the_parser_refuses=0 readings_with_the_actual_cut=0`. The two readings the parser refuses under `sv_2017` are `e10`'s.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

The last line of each reading whose line is quoted nowhere else in this page, as it stood when the file left Git:

- `readings_1_0_21_sv_2017.txt`: `ESCAPED-NAMES-TOTAL: profile=sv_2017 texts=11 readings_that_pass=8 readings_the_preprocessor_refuses=7 readings_the_parser_refuses=7 readings_with_the_actual_cut=2`
- `readings_1_0_21_sv_2023.txt`: `ESCAPED-NAMES-TOTAL: profile=sv_2023 texts=11 readings_that_pass=8 readings_the_preprocessor_refuses=7 readings_the_parser_refuses=7 readings_with_the_actual_cut=2`
