# The Perl extended class `(?[ … ])`: the instrument and the candidate that was measured and set aside

Leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, part 3, second slice (in progress since 2026-11-23). Nothing here changes
the parser: release `1.1.108` reads the extended class as before.

## The standard

PCRE2 10.47, `pcre2pattern`, section PERL EXTENDED CHARACTER CLASSES (vendored:
`regex_corpus_bundle/third_party/upstream/pcre2/pcre2-10.47/doc/html/pcre2pattern.html`). Inside `(?[ … ])` there is an
expression of atoms, operators and parentheses; space and tab are ignored everywhere; the atoms are escapes, POSIX
classes and nested ordinary classes; "Character literals and ranges may not appear outside a nested ordinary character
class"; the binary operators are `&`, `|`, `+`, `-`, `^` and the one prefix operator is `!`.

Release `1.1.108` reads the body as a free run of characters, escapes and bracket pairs. Of the oracle's 40 one-line
patterns that hold `(?[` it gives PCRE2's verdict on 11.

## Files

| file | what it is |
|---|---|
| `shape_harness.py` | for each pattern: PCRE2's verdict, the interpreter's verdict on two grammars, and whether the trees are identical where both accept; no compile |
| `edge_cases.txt` | 76 patterns written by hand |
| `escapes.txt` | 75 escapes, asked where an operand may stand and inside a nested class |
| `lookahead_candidate.diff` | the first candidate grammar, as a diff against release `1.1.108`'s grammar |

No file here is written by a command. The harness stores no verdict: it asks `pcre2test` on every run. Its scratch
files go under `rust/target/regex_extended_class_harness`.

## Commands

```sh
A=docs/tasks/artifacts/regex_pcre2_fidelity/extended_class
python3 $A/shape_harness.py OLD.ebnf NEW.ebnf $A/edge_cases.txt
python3 $A/shape_harness.py OLD.ebnf NEW.ebnf - --from-oracle '(?['
python3 $A/shape_harness.py OLD.ebnf NEW.ebnf $A/escapes.txt --template '(?[{}])' --template '(?[[{}]])'
python3 $A/shape_harness.py OLD.ebnf NEW.ebnf $A/edge_cases.txt --profile relaxed
```

To read the first candidate again: `git show 7d05c0a36:grammars/regex.ebnf > old.ebnf`, apply
`lookahead_candidate.diff` to a copy, and give both files to the harness.

## The first candidate, and why it is set aside

It keeps the tree builder of `1.1.108` untouched and puts PCRE2's expression grammar in a lookahead before it; a second
alternative builds only what the old builder refuses and PCRE2 accepts.

Read on the interpreter (2026-11-23):

| list | agrees with PCRE2 | accepted before and after | trees identical | newly accepted | newly refused |
|---|---|---|---|---|---|
| the oracle's 40 patterns, default profile | 34 | 7 | 7 | 1 | 21 |
| `edge_cases.txt`, default profile | 76 | 39 | 39 | 9 | 24 |
| the oracle's 40 patterns, `relaxed` | not the question | 28 | 28 | 1 | 0 |
| `edge_cases.txt`, `relaxed` | not the question | 63 | 63 | 9 | 0 |

The six oracle patterns left belong to two other classes: an unknown escape (`\j`, three patterns) and PCRE2's limit
of 15 nested levels (three patterns).

Then it was generated and built, and the certificate was read (`ast_pipeline grammars/regex.ebnf
--report-certificate-coverage --count 40 --seed N --grammar-profile P`):

| profile | seed 0 | seed 7 | seed 42 |
|---|---|---|---|
| `pcre2` | `UNKNOWN=0`, `sample_parse_failures=1` | `UNKNOWN=0`, `sample_parse_failures=1` | `UNKNOWN=0`, `sample_parse_failures=0` |
| `relaxed` | `UNKNOWN=0`, `sample_parse_failures=0` | the same | the same |

The two refused samples hold `(?[i\b[]])` and `(?[])`. The stimuli generator writes a sample from the rules on the
parsing path, and that path is still the free run; the lookahead refuses what the generator drew. A grammar is
certified with `UNKNOWN=0` and `sample_parse_failures=0` (`scripts/report_grammar_certification.sh`), so this candidate
would take the regex grammar's certification away at seed 0. It is not released.

The leaf records what the return-annotation language can splice, which is what lets PCRE2's grammar stand on the
parsing path and still return the flat body of today.
