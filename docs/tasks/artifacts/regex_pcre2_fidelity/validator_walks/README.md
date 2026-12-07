# Text the compile-contract validator misread: the patterns it was asked

Leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, part 3, tenth slice (`PGEN-REGEX-PCRE2-0072`, regex release `1.1.116`,
ledger `REGEX-0138`, `REGEX-0139`, `REGEX-0142` and `REGEX-0143`).
Four lists, one pattern per line; each pattern was asked of the pinned `pcre2test` 10.47
(`rust/target/routed_in_5/pcre2_1047_build/pcre2test`) under default options on 2026-12-07.

The released parser is the generated parser followed by the compile-contract validator
(`rust/src/regex_compile_validation.rs`). The validator reads the pattern's bytes. Until release `1.1.115` each of
its five checks walked the bytes with its own list of what to step over, so a bracket or a parenthesis inside text
that is no pattern was read as a class or a group. Release `1.1.116` gives the five checks one reader of a pattern's
items, and the validator reads a class as the active profile's grammar read it.

- `extended_class_blanks.txt` (28): a class nested in an extended class `(?[…])`, with a space or a tab around the
  hyphen of a range and at its ends. PCRE2 ignores an unescaped space and tab there; a newline and an escaped space
  are members. One line holds a tab character. The pattern with a newline in the class is in the validator's unit
  tests, since a list holds one pattern per line.
- `text_that_is_no_pattern.txt` (98): a bracket or a parenthesis inside a comment `(?#…)`, the name of a verb
  `(*MARK:…)`, the string of a callout `(?C"…")` in each of its eight delimiters, a class that begins with its closing
  bracket, the grouping parenthesis of an extended class, and a parenthesis after a backslash.
- `lookbehind.txt` (84): the length of a lookbehind. A possessive or lazy mark after a bounded quantifier, a
  lookahead nested in the lookbehind, a lookbehind nested in another, the nine spellings of a lookbehind, braces that
  hold no counts, and calls of a group.
- `nested_class_by_profile.txt` (30): a class nested in an extended class with a blank beside the hyphen of a range,
  where the two profiles read differently, and its controls.

The columns count the patterns a release reads as PCRE2 does (accepted where PCRE2 compiles, refused where it does
not), under the default profile `pcre2` and under `relaxed`.

| List | Patterns | PCRE2 compiles | `1.1.115`, default | `1.1.116`, default | `1.1.115`, `relaxed` | `1.1.116`, `relaxed` |
|---|---|---|---|---|---|---|
| `extended_class_blanks.txt` | 28 | 16 | 22 | 28 | 20 | 25 |
| `text_that_is_no_pattern.txt` | 98 | 66 | 51 | 98 | 50 | 97 |
| `lookbehind.txt` | 84 | 52 | 57 | 75 | 57 | 75 |
| `nested_class_by_profile.txt` | 30 | 7 | 25 | 30 | 10 | 11 |

Release `1.1.116` refuses no pattern of the four lists that PCRE2 compiles, under either profile.

**What it still accepts where PCRE2 refuses, under both profiles**: nine patterns of `lookbehind.txt`.

- Seven are an unbounded lookbehind in a spelling the validator does not judge: `(*plb:a*)b`, `(*nlb:a+)b`,
  `(*positive_lookbehind:a*)b`, `(*negative_lookbehind:a{2,})b`, `(*naplb:a*)b`,
  `(*non_atomic_positive_lookbehind:a+)b` and `(?<*a*)b` (PCRE2's error 125). Ledger `REGEX-0143`, open: refusing
  them changes what a consumer's public command accepts, and the consumer reviews that change first.
- `(?<=(?-1)a)(b)` (error 115) and `(?<=(?1)a)(b*)` (error 125) need the group that is called: the relative
  reference and the length of a called group are the oracle's open classes `references_and_names` and
  `lookbehind_length`.

**What `relaxed` alone accepts where PCRE2 refuses**, before this release and after it: 19 patterns of
`nested_class_by_profile.txt`, 3 of `extended_class_blanks.txt` and one of `text_that_is_no_pattern.txt`
(`(?[ (?[ [a] ]) ])`). The profile `relaxed` reads an extended class as the free run of release `1.1.108`. A blank
in a nested class is a member there, so `(?[[z - a]])` holds `z`, a range from a space to a space, and `a`, and
nothing in it is out of order. `relaxed` has accepted these since release `1.1.109`, and release `1.1.116` keeps each
verdict. `relaxed` refuses nothing the default profile accepts: a pattern whose classes its own reading refuses is
read once more as the default profile reads it, so `(?[[a- z]])` is accepted under both. One reading serves the whole
pattern: `(?[ [a- z] & [z - b] ])`, whose first class is in order as PCRE2 reads it and whose second as `relaxed`
reads it, is refused under both, as PCRE2 refuses it.

One valid pattern is left out of the lists because release `1.1.116` still refuses it: `(?<=(?+1)a)(b)`. The
validator reads the sign of `(?+1)` as a quantifier. Reading it as a sign accepts line 4615 of the oracle,
`(?<=\bABQ(3(?+7)))`, which PCRE2 refuses with error 115 (the group does not exist). Both are settled together when
relative references are counted (`ENGINE-UNIVERSAL-SERVICES.135`); ledger `REGEX-0142` keeps the pattern.

The interpreter reads a pattern with `ast_pipeline grammars/regex.ebnf --interpret-parse FILE`, one pattern per file;
the released parser with `parseability_probe --parse regex FILE`, and `--profile relaxed` after the file for that
profile.
