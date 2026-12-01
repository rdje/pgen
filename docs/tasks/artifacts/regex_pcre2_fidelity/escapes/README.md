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
  three places. Release `1.1.112` accepts it in a pattern and in a class, as `1.1.111` did, and refuses it in an
  extended class (ledger `REGEX-0128`). Release `1.1.113` reads it in all three as one node.
- `code_point_value.txt` (16, added by `PGEN-REGEX-PCRE2-0064`): values at and beyond the limits in `\x{…}`, `\o{…}` and
  `\N{U+…}`. This list was asked eight times: of the pinned 10.47 build (8-bit) and of the host's 10.48 in its 8-bit,
  16-bit and 32-bit libraries (`pcre2test -8`, `-16`, `-32`), each without and with UTF mode. Six texts are valid in
  no library and no mode; release `1.1.112` accepts five of them (ledger `REGEX-0129`). Release `1.1.113` refuses the
  three written with `\N{U+…}`; the two written with `\x{…}` and `\o{…}` are still accepted (the entry is open for them).

The five lists above were asked of 10.48 because that is the host's `pcre2test`; the oracle's record is 10.47's. Asked
again of the pinned 10.47 build (`rust/target/routed_in_5/pcre2_1047_build/pcre2test`) on 2026-12-01: 311 questions
(the last list twice), and no verdict differs.

Release `1.1.111` reads 72, 100, 5 and 15 of them as PCRE2 does. Release `1.1.112` reads 101, 124, 18 and 19, and
refuses no pattern PCRE2 accepts. What it still accepts where PCRE2 refuses: `\N{U+41}` outside UTF mode, `\8` and
`\9` (a numbered reference to a group that does not exist) and a `DEFINE` group with two branches (built, measured
and set aside on its price: the leaf's record).

The interpreter reads a pattern with `ast_pipeline grammars/regex.ebnf --interpret-parse FILE`, one pattern per file.
