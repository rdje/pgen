# Two groups of one name: the texts PCRE2 was asked

Leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, part 3, fifth slice (`PGEN-REGEX-PCRE2-0062`; measured, no release yet).
`dupnames.txt` holds 41 patterns, one per line; each was asked of `pcre2test` 10.48 under default options.

## What they measure

- A second group of a name, in each spelling (`(?<a>…)`, `(?'a'…)`, `(?P<a>…)`) and place (after the first, inside it,
  in another alternative, in a `DEFINE` group): PCRE2's error 143.
- The option `J`: written before the second group, after the first, in a scoped form `(?J:…)`, inside a group that
  closes before the second, unset by `(?-J)`, left alone by `(?^)`.
- A branch reset: the same name in each alternative (accepted), at another number (error 143), after the reset has
  closed (error 143), two names for one number (error 165).
- Controls: two names that differ by case, a reference to the name, the option `n`.

## How the parser reads them

Release `1.1.111` reads 22 of 41 as PCRE2 does: it accepts all 41, and PCRE2 refuses 19. The candidate measured on
2026-12-01 reads 32 of 41 and refuses nothing PCRE2 accepts; it was set aside on its timing (the leaf's record).

The interpreter reads a list with `ast_pipeline grammars/regex.ebnf --interpret-parse FILE`, one pattern per file.
