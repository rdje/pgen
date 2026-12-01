# The escapes PCRE2 refuses: the texts it was asked

Leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, part 3, sixth slice (`PGEN-REGEX-PCRE2-0063`, regex release `1.1.112`, ledger `REGEX-0126` and `REGEX-0127`).
Five lists, one pattern per line; each pattern was asked of `pcre2test` 10.48 under default options.

- `escapes.txt` (102): `\c`, `\x`, `\o` and `\N` in their forms and without them, in a pattern, a class and an
  extended class, and 25 letters after a backslash in a class.
- `class_letters.txt` (124): each of the 62 letters and digits after a backslash, in a class and in an extended class.
- `atom_letters.txt` (20): the letters PCRE2 refuses and their neighbours, in a pattern.
- `options_and_define.txt` (23): `\N{U+hex}` with and without UTF mode, the option reset `(?^…)`, `DEFINE` groups.
- `code_point_escape.txt` (21): `\N{U+hex}` and its malformed forms in a pattern, a class and an extended class. This
  list was asked twice, without and with UTF mode (`/…/utf`): PCRE2 compiles `\N{U+41}` in UTF mode alone, in all
  three places. The release accepts it in a pattern and in a class, as `1.1.111` did, and refuses it in an extended
  class (ledger `REGEX-0128`, open).

Release `1.1.111` reads 72, 100, 5 and 15 of them as PCRE2 does. Release `1.1.112` reads 101, 124, 18 and 19, and
refuses no pattern PCRE2 accepts. What it still accepts where PCRE2 refuses: `\N{U+41}` outside UTF mode, `\8` and
`\9` (a numbered reference to a group that does not exist) and a `DEFINE` group with two branches (built, measured
and set aside on its price: the leaf's record).

The interpreter reads a pattern with `ast_pipeline grammars/regex.ebnf --interpret-parse FILE`, one pattern per file.
