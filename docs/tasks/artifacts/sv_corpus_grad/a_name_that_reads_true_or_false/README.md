# A declared name that reads `true` or `false`

Leaf `ENGINE-UNIVERSAL-SERVICES.151`; ledger `SV-0140` (SystemVerilog) and `REGEX-0166` (regex, with its own list in
`docs/tasks/artifacts/regex_pcre2_fidelity/duplicate_names/truth_word_names.txt`).

IEEE 1800-2017 §5.6: "Identifiers shall be case sensitive." (`docs/systemverilog/2017/md/section-1024-characters-if-an-identifier-exceeds-the-implementation-specific-length-limit-an-error-shall-be-reported.md:23`).

`run.sh [probe] [scratch directory]` holds ten texts, writes each to the scratch directory and reads it under `sv_2017` and
`sv_2023`. The `t` texts use names that read `true` or `false`; the `c` texts are the same with names that read nothing.

| text | what it holds | wanted |
|---|---|---|
| t01, c01 | a type declared `True`, used as `true` | refused |
| t02, c02 | a type declared `false`, used as `FALSE` | refused |
| t03, c03 | a class declared `True`, used as `TRUE` | refused |
| t04 | a type declared `true` and used so | accepted |
| t05 | a type `True` beside a variable `true`, which is assigned | accepted |
| t06 | a type `True` beside a package `true`, whose function is called | accepted |
| t07 | a type `True` beside a parameter `true`, used as the size of a cast | accepted |

Release `1.0.254` (2026-12-15): `TRUTH-WORD-NAME-TOTAL: readings=20 as_wanted=14`. The six are t01, t02 and t03.
