# Two groups of one name: the texts PCRE2 was asked

Leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, part 3, fifth slice (`PGEN-REGEX-PCRE2-0062`: measured; released in `1.1.114`, `PGEN-REGEX-PCRE2-0066`, ledger `REGEX-0130`).
`dupnames.txt` holds 41 patterns, one per line; each was asked of `pcre2test` 10.48 under default options, and of the pinned 10.47 at release `1.1.114` (the same 41 verdicts).

## What they measure

- A second group of a name, in each spelling (`(?<a>…)`, `(?'a'…)`, `(?P<a>…)`) and place (after the first, inside it,
  in another alternative, in a `DEFINE` group): PCRE2's error 143.
- The option `J`: written before the second group, after the first, in a scoped form `(?J:…)`, inside a group that
  closes before the second, unset by `(?-J)`, left alone by `(?^)`.
- A branch reset: the same name in each alternative (accepted), at another number (error 143), after the reset has
  closed (error 143), two names for one number (error 165).
- Controls: two names that differ by case, a reference to the name, the option `n`.

## How the parser reads them

Releases up to `1.1.113` read 22 of 41 as PCRE2 does: they accept all 41, and PCRE2 refuses 19. Release `1.1.114` reads 32
of 41 and refuses nothing PCRE2 accepts. The nine it still accepts where PCRE2 refuses: five where `J` has ended (with
its group, or by `(?-J)`), two where a group's number under a branch reset decides, two with two names for one number.

`option_j.txt` (2026-12-15, release `1.1.119`, ledger `REGEX-0165`) holds 43 patterns on where `J` is in force: set in a
group and read after it, unset by `(?-J)`, kept through a reset `(?^)`, set in a lookahead, a branch or a conditional.
Release `1.1.119` reads the 43 as PCRE2 does, and 37 of the 41 of `dupnames.txt`: the four left are two groups of one name
at two numbers under a branch reset, and two names for one number.

`truth_word_names.txt` (2026-12-15, ledger `REGEX-0166`, open) holds 28 patterns on groups named `true` and `false`: one name
declared twice, one spelling referred to by another, and controls.

The interpreter reads a list with `ast_pipeline grammars/regex.ebnf --interpret-parse FILE`, one pattern per file.
