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

## One more list, read by the direction of each differing row: `punctuation_escapes.txt` (ledger `REGEX-0134` and `REGEX-0135`, released in `1.1.115`; `REGEX-0137`, open)

51 patterns (`PGEN-REGEX-PCRE2-0069`, 2026-12-02): a backslash before an underscore in each position a pattern can
hold one, and a class range with a backslash before a whitespace character. One line holds a tab character (a
backslash before a tab, as the start of a range).

**The standard** (the same manual, *Backslash*): "if it is followed by a character that is not a digit or a letter, it takes away any special meaning that character may have. This use of backslash as an escape character applies both inside and outside character classes." "… it is always safe to precede a non-alphanumeric with backslash to specify that it stands for itself." And, for a class: "Escaping any
non-alphanumeric character in a class turns it into a literal, whether or not it would otherwise be a metacharacter."

**The verdicts** (the pinned `pcre2test` 10.47 under default options; the grammar of release `1.1.114` on the
interpreter): PCRE2 compiles 46 and refuses the last five with its error 108 (a range out of order). Release `1.1.114`
reads 16 of 51 as PCRE2 does. Of the 35 apart,

- 21 are refused here and compiled by PCRE2 because an underscore follows a backslash (`REGEX-0134`);
- 13 are refused here and compiled by PCRE2 because a range starts or ends with a backslash before a whitespace
  character and its other end is one the order check reads (`REGEX-0135`);
- 1 is accepted here and refused by PCRE2: `[!- ]`, a range out of order whose end is a bare space
  (`ENGINE-UNIVERSAL-SERVICES.140`).

The released generated parser was asked for the texts the ledger rows name (the seven kept release probes, `1.1.108`
to `1.1.114`, and the debug probe of `1.1.114` under both profiles): it reads them as the interpreter does.

Release `1.1.115` (`PGEN-REGEX-PCRE2-0070`) repairs both refusals and reads 50 of 51 as PCRE2 does. The one left is `[!- ]`
(ledger `REGEX-0137`, `ENGINE-UNIVERSAL-SERVICES.140`). The grammar alone, on the interpreter, reads 46: it accepts
`[a-\ ]`, `[!-\ ]`, `[\ -\t]` and `[\x21-\ ]`, because its order check does not read a whitespace endpoint, and the
compile-contract validator behind the generated parser refuses those four, as PCRE2 does. The candidate's
pre-flight had read the interpreter alone and announced them as accepted.

**How the two were found.** The pre-flight of release `1.1.115` read every tracked list by the direction of each
differing row. One row differed the wrong way: `\_`, line 47 of `../extended_class/escapes.txt`, there since
2026-11-23. Two sweeps followed on the released parser and `pcre2test`: a backslash before each of the 33 ASCII
punctuation characters (the space included) as an atom, in a class, as both ends of a range and in an extended class,
with `\c` before each of the 95 printable ASCII characters outside and inside a class (322 patterns: the underscore's
six are refused, and the range of the escaped space); then ranges with an escaped punctuation character at the start,
at the end and at both ends (99 patterns: every range that starts with the escaped space is refused).

## A backslash inside a quote (2026-12-08, `PGEN-REGEX-PCRE2-0081`, ledger `REGEX-0155`)

`backslash_in_a_quote.txt`, 36 patterns. PCRE2's manual: "PCRE2 treats a backslash between \Q and \E just like any
other character." Each pattern was asked of the pinned `pcre2test` 10.47 without and with UTF mode (alike on all 36)
and of the kept probes of releases `1.1.113` to `1.1.116` under both profiles (the eight alike on all 36).

| What the releases do | Patterns | Which |
|---|---|---|
| accept, with a tree that is not PCRE2's reading | 15 | the 12 below, and `[\Q\b\E-c]`, `[\Q\a\E-b]`, `[A-\Q\b\E]`, whose range holds the two characters of a unit as one end |
| refuse where PCRE2 compiles | 11 | a quote that runs to the end of the pattern and ends in one backslash (2), and the nine classes that hold two backslashes in a quote |
| accept where PCRE2 refuses (error 108) | 1 | `[\Q\b\E-a]` |
| accept as PCRE2 does, with its reading | 6 | `\Q\$\E`, `\Qa\b\E`, `\Qa\Eb\E`, `\Q\E\\E`, `[\Q\$\E]`, `[\Qa\b\E]` |
| refuse as PCRE2 does (error 108) | 3 | `[a-\Q\\Eb]`, `[b-\Q\a\E]`, `[\Qb\E-a]` |

**The 12 wrong trees outside a class.** The tree of each was written back as a pattern with nothing left to ignore
and compiled by PCRE2 beside the pattern itself (`pcre2test`, its option `B`); the two codes differ on each:

| Pattern | Returned here | Reads as | PCRE2 compiles |
|---|---|---|---|
| `\Q\\E` | an empty quote, an escaped backslash, the letter `E` | `\\E` | the character `\` |
| `\Qa\\E` | the quote `a`, an escaped backslash, `E` | `a\\E` | `a\` |
| `\Q\\\E` | an empty quote, an escaped backslash, a stray `\E` | `\\` | two backslashes |
| `\Q\\\\E` | an empty quote, two escaped backslashes, `E` | `\\\\E` | three backslashes |
| `\Qa\\b\E` | the quote `a`, an escaped backslash, `b`, a stray `\E` | `a\\b` | `a`, two backslashes, `b` |
| `\Q\\a\E` | an empty quote, an escaped backslash, `a`, a stray `\E` | `\\a` | two backslashes, `a` |
| `\Q\\E+`, `\Q\\E+\Qx\E` | the quantifier on the letter `E` | `\\E+` | the quantifier on the backslash |
| `\Q\\Eb`, `a\Q\\Eb\|c` | as the first row, then `b` | `\\Eb` | `\b` as two characters |
| `\Q\\`, `\Qa\\` | the quote read so far and ONE escaped backslash | `\\` | two backslashes |

The four kept probes return one and the same tree for each of the twelve, under both profiles.

**Way around**, checked on five patterns (the same code as PCRE2's on each): write that backslash outside the quote,
`\Qa\E\\` for `\Qa\\E`.

## An empty quote, a stray `\E` and a quantifier (2026-12-16, ledger `REGEX-0167`, RGX's `PGEN-RGX-0096`)

`empty_quote_then_end.txt`, 29 patterns, each asked of `pcre2test` 10.47. An `\E` ends a quote and is never a character of
one, so `\Q\E\E+` has nothing to repeat: error 109. Releases `1.1.117` to `1.1.119` accept ten of the patterns that PCRE2
refuses and return an atom `\` and an atom `E`; release `1.1.116` refuses the ten. The list below held no empty quote.

## A quantifier after a quote (2026-12-08, `PGEN-REGEX-PCRE2-0082`, ledger `REGEX-0155`, part four)

`quote_then_quantifier.txt`, 15 patterns. PCRE2 repeats the LAST character of a quote that a quantifier follows.
PCRE2 10.47 compiles all 15, and the kept probes of releases `1.1.113` to `1.1.116` accept all 15 under both
profiles. Where the quote's last unit is a backslash and a character, the releases give the quantifier to one atom
of the two characters (trees read on `1.1.113` and `1.1.116`, alike):

| Pattern | Returned here | PCRE2 compiles |
|---|---|---|
| `\Qa\b\E+` | `a`, then one atom of `\` and `b`, repeated | `a`, `\`, then `b` repeated |
| `\Q\$\E+` | one atom of `\` and `$`, repeated | `\`, then `$` repeated |
| `\Qab\E+` | `a`, then `b` repeated (right today) | the same |

On the candidate grammar, read by the interpreter: the tree of each of the 15 was written back as a pattern with
nothing left to ignore and compiled by PCRE2 beside the pattern itself, and the two codes are the same on all 15. The
same reading on the 36 patterns of `backslash_in_a_quote.txt`: the same code on the 32 that PCRE2 compiles, and the 4
it refuses are refused.

**A count read again (2026-12-08).** `escapes.txt` holds 102 lines and 99 distinct patterns: `[\c]`, `[\x]` and
`[\N]` stand twice, once among the forms and once among the letters. The figures of this page count lines. The four
lists written on 2026-12-08 held such repeats too when they were first read (17, 110, 69 and 97 lines); the repeated
lines were removed before the lists were committed, and every figure given for them counts distinct patterns.

## A letter escape at the end of a class range (2026-12-17, `PGEN-REGEX-PCRE2-0103`, ledger `REGEX-0136`)

`range_letter_escapes.txt`, 36 patterns: `\a`, `\b`, `\e`, `\f`, `\n`, `\r` and `\t` name a control character, and every other escaped
character is itself. Each pattern was asked of eight PCRE2 libraries (10.47 in 8 bits, 10.48 in 8, 16 and 32 bits, each without and with UTF mode); the eight agree on every verdict. 32 compile and four are refused (error 108, a range out of order). Release `1.1.120` gives
the right verdict on all 36 and a wrong tree on 19: `[\t-z]` is returned as a range that starts at the letter `t`. Release `1.1.121`
returns the escape as the end of the range, as a member of a class always was.

## The name of a property (2026-12-17, `PGEN-REGEX-PCRE2-0103`, ledger `REGEX-0151`)

`property_names.txt`, 231 patterns: the name between the braces of `\p{…}` and `\P{…}`, right, altered and foreign. Each was asked of eight
PCRE2 libraries (10.47 in 8 bits, 10.48 in 8, 16 and 32 bits, each without and with UTF mode). They agree on 220; the other 11 name a
script of Unicode 17.0 (Beria Erfe, Sidetic, Tai Yo, Tolong Siki), which 10.48 reads and 10.47, of Unicode 16.0, refuses. The grammar reads them.
76 compile in 10.48 and 155 are refused (error 147). Release `1.1.120` accepts 153 of the 155; release `1.1.121` reads all 231 as 10.48 does.
The last 20 are the one-word bidirectional classes, `\p{bidiAL}` for `\p{bc:AL}`: PCRE2 has them in its table (`pcre2_ucptables_inc.h`, the 23 rows of type
`PT_BIDICL`) and does not print them with `-LP`, so a list made of what the tool prints lacks them.
`property_tables.txt`, eight patterns that compile, the eighth in 10.48 alone (the eight names of those four scripts, bare and after each key). The seven: the 487 names that stand alone (`pcre2test -LP`, `-LS`, the general categories), the same with white space, hyphens,
underscores, capitals and `^` strewn in, the 336 script names after each of the four keys, the 23 bidirectional classes after each of two.
