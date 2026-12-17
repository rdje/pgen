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

## Three more lists, and the check written in the grammar (2026-12-08, `PGEN-REGEX-PCRE2-0080`)

Leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, part 3, eleventh slice (the release that follows `1.1.116`; ledger
`REGEX-0142`, `REGEX-0153` and `REGEX-0154`). Each pattern was asked of the pinned `pcre2test` 10.47 alone, through
its `hex` modifier, without and with UTF mode, on 2026-12-08: the two modes agree on every pattern of the three lists.
In two of the lists `⏎` stands for a newline, since a list holds one pattern per line.

- `lookbehind_wider.txt` (136): the length of a lookbehind, a wider list. Each kind of group inside it, conditions,
  `DEFINE` groups, quotes, classes, verbs and callouts, braces that hold no quantifier, scan-substring groups, calls
  of a group, and a quantifier after an assertion. No pattern of `lookbehind.txt` is repeated.
- `lookbehind_extended_mode.txt` (37): the same under the option `x`. A comment that holds quantifier characters,
  brackets or parentheses; a blank or a comment between an item and its quantifier, and between a quantifier and its
  mark.
- `scan_substring_references.txt` (26): the capture list of a scan-substring group. A group that exists or not, by
  number, by sign and by name; text that is no group; the option `x`.

The released parser, the four columns of the table above:

| List | Patterns | PCRE2 compiles | `1.1.115`, default | `1.1.116`, default | `1.1.115`, `relaxed` | `1.1.116`, `relaxed` |
|---|---|---|---|---|---|---|
| `lookbehind_wider.txt` | 136 | 64 | 93 | 97 | 91 | 95 |
| `lookbehind_extended_mode.txt` | 37 | 28 | 14 | 15 | 14 | 15 |
| `scan_substring_references.txt` | 26 | 12 | 20 | 20 | 20 | 20 |

**What release `1.1.116` refuses where PCRE2 compiles, under both profiles**: 34 patterns of the wider list, 22 of
the extended-mode list, 4 of the scan-substring list.

- The wider list, 32 that every kept release refuses: 3 for the sign of a relative call and 15 for a quantifier after
  a nested lookahead (ledger `REGEX-0142`, its third and fourth form), 9 for braces that hold no quantifier and end
  in a comma, such as `(?<=a{,})b` (its fifth form, new), 5 for a scan-substring group nested in the lookbehind, such
  as `(?<=(*scs:(1)a*))(b)` (its sixth form, new).
- The wider list, 2 that release `1.1.116` refuses and `1.1.113` to `1.1.115` accepted: `(?<=(?(DEFINE)(?<=a*))b)c`
  and the same with a named group that is called. PCRE2 compiles them and does not implement them: it leaves a
  `DEFINE` group inside a lookbehind unread, so the lookbehind inside that group gets no length (ledger `REGEX-0154`;
  the refusal is kept).
- The extended-mode list: 17 are refused by the validator. It reads a pattern's bytes and knows no option, so a
  comment's `*` is a quantifier to it (10 patterns) and a mark after a blank or a comment is a quantifier of its own
  (3): ledger `REGEX-0153`, new. The other 4 are the third and the fourth form of `REGEX-0142` written under `x`.
  5 more are refused by the grammar, which reads the comment's text as pattern text (ledger `REGEX-0140`).
- The scan-substring list: the 4 are refused by the grammar for the same reason (`REGEX-0140`).

**What release `1.1.116` accepts where PCRE2 refuses, under both profiles**: 5 patterns of the wider list (`\X`, a
recursion, a call and a backreference in a lookbehind, the open class `lookbehind_length`; a `DEFINE` group with two
branches, `ENGINE-UNIVERSAL-SERVICES.136`) and 2 of the scan-substring list, where a comment under `x` holds a group
and the capture list refers to it (by name, `REGEX-0140`; by number, `REGEX-0153`). Under `relaxed` alone, 2 more of
the wider list: `(*plb:a**)` and `(*pla:a**)b`, which `relaxed` reads as a verb of an unknown name.

**The candidate grammar of the eleventh slice, read by the interpreter: the grammar alone, no validator, nothing
built.** The length check is written in the grammar: a fact says whether a position stands in the length of a judged
lookbehind, and an unbounded quantifier asks it. The count is the patterns it reads as PCRE2 does:

| List | Patterns | Candidate, default | Candidate, `relaxed` |
|---|---|---|---|
| `lookbehind.txt` | 84 | 75 | 74 |
| `lookbehind_wider.txt` | 136 | 126 | 115 |
| `lookbehind_extended_mode.txt` | 37 | 37 | 37 |
| `scan_substring_references.txt` | 26 | 18 | 17 |

- It refuses 2 patterns that PCRE2 compiles, the two of `REGEX-0154`, and no other of the 283.
- `lookbehind.txt`: the same 9 as the release, under the default profile (the seven spellings of `REGEX-0143` and two
  calls).
- The wider list, 8 accepted where PCRE2 refuses: the release's 5, and 3 relative calls that the release refuses for
  the sign alone, `(?<=(?+1)a)(b*)`, `(?<=(?+2)a)(b)` and `(?<=\bABQ(3(?+7)))`, as `REGEX-0142` decided on 2026-12-08
  (the relative spelling reads as the absolute one does until the references are counted).
- The scan-substring list, 8 accepted where PCRE2 refuses: a reference by number or by sign to a group that does not
  exist. The grammar judges a reference by name; the validator judges the others, and it stays for them.
- `relaxed` accepts 13 patterns of the four lists that the default profile refuses. Each holds a text `(*name:…)`
  that the default profile refuses, for a class or a length or a quantifier inside it or for a name PCRE2 does not
  know, and `relaxed` reads the same text as a verb of an unknown name. The released parser accepts 2 of the 13
  under `relaxed` and refuses 11, because the validator reads the verb's text as a pattern. Decided with this
  commit: with the checks in the grammar a verb's text is text, so 10 of the 11 become accepted under `relaxed` when
  the lookbehind check (4) and the class check (6) leave the validator, each in the release's table of changed
  verdicts; `(*scs:(0)a)` stays with the capture list's check.
- The tracked harness (`../extended_class/shape_harness.py`), the candidate before the check against the candidate
  with it, on the two lists without a newline: under the default profile 131 patterns are accepted by both and the
  131 trees are identical; under `relaxed` 143, and three trees move to the verb reading.

The lists are read with scratch tools for now (`rust/target/routed_in_5/g15/lb_int.py`, `four.py`, `pc2.py`); the
release's lock test reads them from here.

## The order of a class range (2026-12-08, `PGEN-REGEX-PCRE2-0081`)

`class_range_order.txt`, 153 classes, written for the class check that is to leave the validator (`REGEX-0153`). Five
symbols stand for characters a line cannot hold: `⏎` a newline, `␉` a tab, `␍` CR, `␌` FF, `␋` VT. PCRE2 10.47
answers alike without and with UTF mode on all 153: it compiles 75 and refuses 78 (error 108, and error 150 twice).

| Release | Reads as PCRE2 does, default | `relaxed` |
|---|---|---|
| `1.1.113`, `1.1.114` | 112 | 113 |
| `1.1.115`, `1.1.116` | 120 | 120 |

The 8 that `1.1.115` repaired are ranges with a backslash before a whitespace character at one end (`REGEX-0135`).
The 33 that release `1.1.116` still reads otherwise, alike on the four releases and under both profiles:

- 27 accepted where PCRE2 refuses: 18 ranges that start at the last character of a quoted run of two or more
  (`[\Qaz\E-b]`, `[\Qab\E-\Qcz\E-\Qef\E]`: the validator compares the run's FIRST byte; `REGEX-0147`), 6 under the
  option `xx` (`REGEX-0141`), 3 whose end is a bare blank before the closing bracket (`REGEX-0137`);
- 6 refused where PCRE2 compiles: 3 for that same first byte (`[\Qza\E-b]`, `[\Qza\E\E-\Q\Eb]`, `[\Qa \E-!]`;
  `REGEX-0147`), 3 with a quote that ends in a backslash (`REGEX-0155`).

The candidate grammar alone, on the interpreter, with no check for these ends yet, reads 78 as PCRE2 does under the
default profile: it accepts 72 that PCRE2 refuses and refuses the 3 of `REGEX-0155`. The 72 are the work of the class
check; the list is its reference.

## The class check on the candidate grammar (2026-12-08, `PGEN-REGEX-PCRE2-0082`)

Three more lists and a generator, written while the class check that is to leave the validator (`REGEX-0153`) and the
repairs of `REGEX-0147`, `REGEX-0149` and `REGEX-0155` were put on the candidate grammar. The symbols are those of
`class_range_order.txt`. A line that begins with `# ` names a section and is no pattern.

- `class_range_order_more.txt` (104): plain classes. A class that holds nothing but blanks under `xx`
  (`REGEX-0141`); a bare blank as an end; a quote unit with a backslash at an end; chains, and ends that are no
  literal; a blank last after a quoted run; a quoted run above or below the other end; a hyphen after a finished
  range; a range from the bracket that opens the class, then a second hyphen (`REGEX-0149`); a range from a quoted
  run, then a second hyphen (`REGEX-0147`); an escape with no digit at an end.
- `nested_class_range_order.txt` (87): a class nested in an extended class, as PCRE2 reads it. Its first
  section is ledger `REGEX-0156`.
- `kept_reading_under_relaxed.txt` (66): extended classes that are no PCRE2 expression (a class and a letter, two
  classes with no operator between them), which `relaxed` keeps as the free run of release `1.1.108`. A few rows are
  PCRE2 expressions with a range out of order and stand as controls.
- `gen_kept_reading.py`: the generator of such texts. `python3 gen_kept_reading.py 400 31` and
  `python3 gen_kept_reading.py 600 32 --wide` give the 1,000 texts read on 2026-12-08. Nothing of it is stored.

Each pattern was asked of the pinned `pcre2test` 10.47, of the kept probe of release `1.1.116` under both profiles, and
of the candidate grammar alone on the interpreter (`rust/target/routed_in_5/g5/bin/ast_pipeline_r116`, built 2026-12-07
16:09 UTC, not kept since 2026-12-15). The candidate is a scratch grammar; nothing is built. "As PCRE2" counts the patterns accepted where PCRE2
compiles and refused where it does not.

| List | Patterns | PCRE2 compiles | `1.1.116` as PCRE2, default | candidate as PCRE2, default | `1.1.116` accepts, `relaxed` | candidate accepts, `relaxed` |
|---|---|---|---|---|---|---|
| `class_range_order.txt` | 153 | 75 | 120 | 153 | 96 | 97 |
| `class_range_order_more.txt` | 104 | 47 | 65 | 104 | 54 | 66 |
| `nested_class_range_order.txt` | 87 | 55 | 61 | 87 | 56 | 63 |
| `kept_reading_under_relaxed.txt` | 66 | 0 | 66 | 66 | 33 | 34 |
| `extended_class_blanks.txt` | 28 | 16 | 28 | 28 | 19 | 19 |
| `nested_class_by_profile.txt` | 30 | 7 | 30 | 30 | 26 | 26 |
| `../escapes/backslash_in_a_quote.txt` | 36 | 32 | 24 | 36 | 22 | 33 |
| `../escapes/quote_then_quantifier.txt` | 15 | 15 | 15 | 15 | 15 | 15 |
| the 1,000 generated texts | 1,000 | 1 | 1,000 | 1,000 | 243 | 244 |

**Under the default profile** the candidate reads every row above as PCRE2 does: 519 hand-written rows, of which
release `1.1.116` reads 409 so, and the 1,000 generated texts.

**What release `1.1.116` does with the new rows**, the four kept probes (`1.1.113` to `1.1.116`) alike under both
profiles unless said:

- REFUSED where PCRE2 compiles: a hyphen after a finished range in a nested class, followed by a lower character, a
  class escape or a POSIX class (`(?[[a-c-A]])`; the default profile only; `REGEX-0156`); a range from the bracket that
  opens the class, then a second hyphen (`[]-a-A]`; `REGEX-0149`); a range from a quoted run, then a second hyphen
  (`[\Qab\E-c-a]`; `REGEX-0147`).
- ACCEPTED where PCRE2 refuses: a class of blanks under `xx` (`(?xx)[ ]`, error 106; `REGEX-0141`); a chain that ends
  at a class escape or a POSIX class (`[\Qab\E-\Qcd\E-\d]`, error 150; `REGEX-0147`); that entry's forms inside a
  nested class (`(?[[\Qaz\E-b]])`, error 108).

**Under `relaxed`**, the candidate against release `1.1.116`, by direction:

- No row that the release accepts becomes refused, but rows under `xx` that PCRE2 refuses (`(?xx)[z - a]`,
  `(?xx)[ ]`): the release that applies `xx` reads a pattern as the same pattern without its ignored text, under both
  profiles (decided on 2026-12-08).
- Rows become accepted that PCRE2 compiles: the repairs.
- Rows become accepted that PCRE2 refuses, of two kinds, both decided with this commit. A text whose first class
  holds an opening bracket: nothing is judged after the first closing bracket that closes no class
  (`(?[[a[b]c][z-a]])`, and the one generated text that moved, `(?[[\b[=a=]][\^-Zé\p{Lu}-]])`). And a pattern with two extended
  classes that need different readings of a blank: the reading is chosen per extended class, where the release chose
  one for the whole pattern (`(?[[z - a]x])(?[[a- z]y])`).
- The trees, read with `../extended_class/shape_harness.py` on `class_range_order.txt`: of the 18 rows outside
  `xx` that PCRE2 refuses and the release accepts, 12 return today's tree and 6 another. Each of the
  6 holds a chain; the range that is in order is returned as a range and the range out of order stays
  members. The harness reads a line as it is written, so the rows that hold one of the five symbols are left out of
  these three figures.

The lists are read with scratch tools for now (`rust/target/routed_in_5/g15/cls_int.py` for the verdicts,
`xdiff_owned.py` for PCRE2's compiled code). The release's lock test is to be written from these lists; it does not
exist yet.

## The length of a lookbehind through references (2026-12-17, `PGEN-REGEX-PCRE2-0103`, ledger `REGEX-0161`)

`lookbehind_length.txt`, 190 patterns: the length goes through a group that is called by number or by name, before or after the
lookbehind. Each pattern was asked of eight PCRE2 libraries (10.47 in 8 bits, 10.48 in 8, 16 and 32 bits, each without and with UTF mode); the eight agree on every verdict. 72 compile; 118 are refused (111 with error 125, no longest length; five with 187, longer than the limit;
two with 200). Release `1.1.120` accepts 105 of the 118. Release `1.1.121` refuses the 118 and accepts the 72, with the trees they had.

## A verb that ends the branch of a lookbehind (2026-12-17, `PGEN-REGEX-PCRE2-0103`, ledger `REGEX-0174`)

`lookbehind_ended_by_a_verb.txt`, 234 patterns: `(*ACCEPT)`, `(*FAIL)` or `(*F)` in a lookbehind, alone or with a quantifier, and what stands
behind it. PCRE2 10.47 and 10.48 agree on every verdict: 121 compile, 113 are refused (92 with error 125, 21 with 200). Nothing behind a verb that
stands alone counts for the length, to the end of its alternative; a verb with a quantifier, `{1}` included, ends nothing. Release `1.1.120` refuses 16 of the texts that compile and accepts 42 of the others; release `1.1.121` reads all 234 as PCRE2 does.
