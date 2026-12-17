# References to groups: the texts PCRE2 was asked

Leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, part 3, fourth slice (`PGEN-REGEX-PCRE2-0060`, regex release `1.1.111`,
ledger `REGEX-0123` and `REGEX-0124`). The leaf's record says what the release reads and what it does not yet; this
directory holds the texts the rules were measured on. 331 patterns in seven lists.

## The standard

PCRE2 10.47, `pcre2pattern` (vendored:
`regex_corpus_bundle/third_party/upstream/pcre2/pcre2-10.47/doc/html/pcre2pattern.html`):

- BACKREFERENCES: "if the decimal number following the backslash is less than 8, it is always taken as a
  backreference, and causes an error only if there are not that many capture groups in the entire pattern. In other
  words, the group that is referenced need not be to the left of the reference for numbers less than 8."
- "The sequence \g followed by a signed or unsigned number, optionally enclosed in braces, is an absolute or relative
  backreference." "A signed number is a relative reference."
- GROUPS AS SUBROUTINES: "A relative reference such as (?-1) is no different: it is just a convenient way of computing
  an absolute group number." "It is also possible to refer to subsequent capture groups, by writing references such as
  (?+2)."
- CONDITIONAL GROUPS: "The most recently opened capture group (which could be enclosing this condition) can be
  referenced by (?(-1), the next most recent by (?(-2), and so on."

The manual states no rule for a zero, for a number above 65535, for a `\g` that is no reference, or for a name in a
condition that no group has. `pcre2test` answers each: its errors 115 (`reference to non-existent subpattern`), 126
(`a relative value of zero is not allowed`), 161 (`subpattern number is too big`), 157 (`\g is not followed by a
braced, angle-bracketed, or quoted name/number or by a plain number`), 219 (`syntax error in subpattern number (missing
terminator?)`) and 142 (`syntax error in subpattern name (missing terminator?)`). The manual says "less than 8" where
the tool also reads `\8` and `\9` as references (error 115 with no such group): the tool is the witness of what it
compiles, and the texts below hold both digits.

## Files

| file | what it is |
|---|---|
| `numbers.txt` | 116 patterns: a reference by number in each form (`\N`, `\g…`, a call, a condition, a list of groups to return), with the group before it, after it, missing, inside a branch reset |
| `zero_and_lists.txt` | 33 patterns: a relative zero, zero as a group, leading zeros, lists of groups to return, spaces inside the braces |
| `g_syntax.txt` | 36 patterns: the oracle's rows of the class `g_and_name_syntax` and texts around them (a `\g` that is no reference) |
| `condition_names.txt` | 24 patterns: a name in a condition beside the words a condition reads for itself (`DEFINE`, `R`, `VERSION`) |
| `octal.txt` | 32 patterns: the short octal escape beside a reference by one digit (`\18` is the character 1 and a literal 8) |
| `groups_counted.txt` | 59 patterns: every form that opens a numbered group, with a reference to it, and the forms that open none |
| `quote_to_end.txt` | 31 patterns: an unterminated `\Q` at the top level, inside a group, beside a terminated one (since the release the top level alone reads the form, where alone it is valid; no verdict moves) |
| `option_n.txt` | 46 patterns: the option `n` set, unset, reset and scoped, before a reference by number in each form (2026-12-15, read ahead of the release that gives it a rule) |
| `branch_reset_numbers.txt` | 88 patterns: a reference by number beside a branch reset: the alternatives, what follows the group, one inside another, and the constructs that may stand between (2026-12-15, regex release `1.1.119`) |
| `numbers_ahead.txt` | 104 patterns: the number written `+N` in each form, before its group, without one, in and around a branch reset, under the option `n`, and beside texts that hold a parenthesis and no group (the same day) |

No file here is written by a command. Read them with the two-grammar harness of the extended class, which asks
`pcre2test` on every run and stores no verdict:

```
git show <release before>:grammars/regex.ebnf > rust/target/regex_before.ebnf
python3 docs/tasks/artifacts/regex_pcre2_fidelity/extended_class/shape_harness.py \
    rust/target/regex_before.ebnf grammars/regex.ebnf \
    docs/tasks/artifacts/regex_pcre2_fidelity/group_references/numbers.txt --show
```

## What release 1.1.111 reads as PCRE2 does, and what it does not yet

It reads the SYNTAX of a group number (no signed zero; zero only where it is the whole pattern; five significant
digits at most), a name in a condition that must exist, and `\g` as no escape of its own: `g_syntax.txt` 36 of 36,
`condition_names.txt` 24 of 24. `quote_to_end.txt` reads 31 of 31, as release `1.1.110` did.

It does not ask that the group a NUMBER names exists. PCRE2 refuses `\1` with no group, `(a)\2`, `(?1)`, `(?(1)a)`,
`(a)\g{-2}` (error 115); the release accepts them, as every release before it: 40 texts of `numbers.txt`, 4 of
`zero_and_lists.txt` (a fifth text of that list differs the other way: `(?(R&R)a)(?<R>b)`, which PCRE2 compiles and the
release refuses; this page counted it with the four until 2026-12-02, ledger `REGEX-0131`, repaired in release `1.1.115`), 4 of `octal.txt` (two of them `\777` and `\400`, PCRE2's error 151 in its 8-bit mode) and 12 of
`groups_counted.txt`. The check was built and measured before it was set aside: asked once per reference at the end of
the parse, it cost 400 to 750 ns per reference. Owner: `ENGINE-UNIVERSAL-SERVICES.135`, which also holds what a count
of facts cannot say at any price:

- `(a)\g{+1}`, `(a)\g{+2}(b)`, `(a)(?+1)`, `(a)(?(+1)b)`, `(a)(?1(+1))`: `+N` names the Nth group opened after the
  reference.
- Four patterns that open with a branch reset, `(?|(a)|(b))` followed by `\2`, or by `(c)\3`; `(?|(a)(b)|(c))` followed by
  `\3`; `(?|(a)|(b)(c))` followed by `(d)\4`; and the oracle's line 2607: the alternatives of a branch reset share
  their numbers in PCRE2.
- `(?n)(a)\1` and `(?n:(a))\1`: under the option `n` a plain parenthesis does not capture in PCRE2.

## An eighth list, read for the tree: `two_digits_after_shared_numbers.txt` (ledger `REGEX-0125`, open)

Seven patterns that PCRE2 and the parser both accept (`PGEN-REGEX-PCRE2-0061`, 2026-11-30). What is compared is the
node of the two-digit `\N` at the end of each.

- PCRE2's side: `pcre2test` with the pattern modifier `B` prints the compiled form. Its last item is `\x08` or `\x09`
  (an octal escape) for the first five patterns and for the seventh, and `\g{10}` (a backreference) for the sixth.
- The parser's side: `ast_pipeline grammars/regex.ebnf --interpret-parse FILE --interpret-parse-ast-json OUT`. Release
  `1.1.111` returns `{"type":"backreference","kind":"numeric","index":N}` for the first six and an escape of kind
  `octal` for the seventh.

So the first five are read apart: four hold a branch reset, whose alternatives share their numbers in PCRE2, and one
holds the option `n`, under which a plain parenthesis takes no number. The grammar counts every capturing parenthesis
written. The sixth and seventh are controls, ten plain groups and nine: both sides agree on each.

## A ninth list, read for the verdict and for the tree: `r_as_a_name.txt` (ledger `REGEX-0131` and `REGEX-0132`, released in `1.1.115`; `REGEX-0133`, open)

48 patterns (`PGEN-REGEX-PCRE2-0067` and `-0068`, 2026-12-02): a group named like a word a condition reads for itself
(`R`, `R` with digits, `DEFINE`, `VERSION`), tested by a condition in each form.

**The standard** (the same manual, *Checking for pattern recursion*): "If a condition is the string (R), and there is no capture group with the name R, the condition is true if matching is currently in a recursion or subroutine call to the whole pattern or any capture group. If digits follow the letter R, and there is no group with that name, the condition is true if the most recent call is into a group with the given number, which must exist somewhere in the overall pattern." "However, in both cases, if there is a capture group with a matching name, the condition tests for its being set, as described in the section above, instead of testing for recursion. For example, creating a group with the name R1 by adding (?<R1>) to the above pattern completely changes its meaning." And: "If a name preceded by
ampersand follows the letter R, for example: (?(R&name)...) the condition is true if the most recent recursion is into a
group of that name (which must exist within the pattern)."

**The verdicts** (the pinned `pcre2test` 10.47 under default options; the grammar of release `1.1.114` on the
interpreter and the release's generated parser, which read alike): 33 of 48 agree. Of the 15 apart,

- 7 are refused here and compiled by PCRE2 because the name after `R&` is `R`, `R` with digits or `DEFINE`
  (`REGEX-0131`; lines 2 to 7 and line 10);
- 5 are refused here and compiled by PCRE2 because the bare name is `R` with six or more significant digits
  (`REGEX-0132`; lines 28, 29 and 31 to 33);
- 3 are accepted here and refused by PCRE2 with its error 115, a recursion test into a numbered group that does not
  exist (`(?(R1)a)`, `(b)(?(R2)a)`, `(b)(?(R65535)a)`): the check that a numbered group exists,
  `ENGINE-UNIVERSAL-SERVICES.135`.

Release `1.1.115` (`PGEN-REGEX-PCRE2-0070`) repairs both refusals and reads 45 of 48 as PCRE2 does, on the interpreter and through its
generated parser (the three of error 115 are left).

**The trees.** PCRE2's side: `pcre2test` with the pattern modifier `B`; the condition's item is `Capture ref` (a test
that a group is set), `Cond rec` (a recursion test), `Cond false` (`DEFINE`) or `Cond true` (`VERSION`). The parser's
side: `parseability_probe --parse-dump-ast regex FILE OUT`, the `condition` field. Release `1.1.114` returns a
`recursion` value where PCRE2 compiles `Capture ref` for 11 patterns (`REGEX-0133`): `(?<R>b)(?(R)a)`,
`(?(R)a)(?<R>b)`, `(?<R1>b)(?(R1)a)`, `(?(R1)a)(?<R1>b)`, `(?<R2>b)(?(R2)a)`, `(?<R00>b)(?(R00)a)`,
`(?<R65535>b)(?(R65535)a)`, `(?<R065535>b)(?(R065535)a)`, `((?(R1)a+|(?1)b))(?<R1>)` (the manual's example with its
group added; PCRE2 tests group 2), `(?J)(?<R>a)(?<R>b)(?(R)c)` and `(?|(?<R>a)|(?<R>b))(?(R)c)`. Where no group has the
name the two sides agree: `(b)(?(R)a)`, `(b)(?(R1)a)`, `((?(R1)a+|(?1)b))`.

Line numbers count the file's lines, its comment line included.

## A number at and beyond the size of its field (2026-12-17, `PGEN-REGEX-PCRE2-0103`, ledger `REGEX-0172`)

`number_sizes.txt`, 39 patterns: `\NN`, a group named by number in each form, and the version in `(?(VERSION>=N)…)`. Each pattern was asked of eight PCRE2 libraries (10.47 in 8 bits, 10.48 in 8, 16 and 32 bits, each without and with UTF mode); the eight agree on every verdict.
19 compile and 20 are refused (13 with error 161, seven with 179). Release `1.1.120` accepts seven of the 20, and returns a wrong tree for five of the 19: a
number too large for its field became 0, so `\19999999999999999999`, an octal escape and digits, was a reference to group 0. Release
`1.1.121` reads all 39 as PCRE2 does.

## The characters of a group's name (2026-12-17, `PGEN-REGEX-PCRE2-0103`, ledger `REGEX-0152`)

`name_characters.txt`, 91 patterns: a character of 36 kinds above U+007F as the first and as a later character of a name, and references to such
names. Each was asked of the four PCRE2 libraries in UTF mode; without UTF mode a name is ASCII. They agree on 81; the other ten hold a letter or a digit that
Unicode 17.0 added, which 10.48 reads and 10.47 refuses. The grammar reads them. 42 compile in 10.48 and 49 are refused
(errors 142, 144, 162; one 148, one 143). Release `1.1.120` accepts 47 of the 49; release `1.1.121` reads all 91 as 10.48 does. A name of 128
characters of two bytes is left out: the 8-bit library counts bytes and refuses it, the other two accept it, and this grammar counts characters.
