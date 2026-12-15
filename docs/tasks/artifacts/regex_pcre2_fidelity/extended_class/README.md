# The Perl extended class `(?[ … ])`: the instrument, and the two candidates that were measured and set aside

Leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, part 3, second slice (DONE 2026-11-23, `PGEN-REGEX-PCRE2-0058`, regex
release `1.1.109`). The released grammar reads PCRE2's expression; the leaf's record says how. This directory is
the instrument it was measured with, and what was tried before it.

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
| `depth_cases.txt` | 48 patterns around PCRE2's limit of 15 nested levels: k parentheses around an escape, a nested class, a POSIX token |
| `lookahead_candidate.diff` | the first candidate grammar, as a diff against release `1.1.108`'s grammar |

No file here is written by a command. The harness stores no verdict: it asks `pcre2test` on every run. Its scratch
files go under `rust/target/regex_extended_class_harness`.

**The interpreter must be as new as the engine's sources** (since 2026-12-08, `PGEN-REGEX-PCRE2-0082`). The harness
takes the binary named in `PGEN_AST_PIPELINE`, or `rust/target/debug/ast_pipeline`. That second path holds a pinned
older build most of the time: the release chains put it back. An interpreter that does not know a predicate lets it
pass, and the reading looks normal: for a day the 13 deepest rows of `depth_cases.txt` read as accepted that way, on
the released grammar too. So the harness's first line names the binary, its build time and the newest file under
`rust/src`, and when the binary is the older one it reads nothing, prints `SHAPE-HARNESS: NOT READ` and exits 2. A
current binary is kept beside each regex release:

```sh
export PGEN_AST_PIPELINE=$(ls -t rust/target/routed_in_5/g5/bin/ast_pipeline_r* | head -n 1)   # the first line of a reading says whether it is new enough
```

`PGEN_AST_PIPELINE_ALLOW_OLD=1` reads with an older binary on purpose; the first line then says `OLDER THAN THE SOURCES`.

## Commands

```sh
A=docs/tasks/artifacts/regex_pcre2_fidelity/extended_class
python3 $A/shape_harness.py OLD.ebnf NEW.ebnf $A/edge_cases.txt
python3 $A/shape_harness.py OLD.ebnf NEW.ebnf - --from-oracle '(?['
python3 $A/shape_harness.py OLD.ebnf NEW.ebnf $A/escapes.txt --template '(?[{}])' --template '(?[[{}]])'
python3 $A/shape_harness.py OLD.ebnf NEW.ebnf $A/edge_cases.txt --profile relaxed
```

`depth_cases.txt` is a list like the others: `python3 $A/shape_harness.py OLD.ebnf NEW.ebnf $A/depth_cases.txt`. Release
`1.1.109` has PCRE2's verdict on 35 of its 48 patterns; the 13 others nest deeper than PCRE2 allows and were accepted.
Release `1.1.110` (`PGEN-REGEX-PCRE2-0059`) has it on all 48.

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

## The second candidate, and why it is set aside

It is the form the paragraph above announces: PCRE2's expression on the parsing path, written with one flatten-spread
per array. Two parts of variable length (an expression in parentheses, and the operators after it) were joined by
passing the rest of the class to a next rule, depth by depth: 54 rules more than release `1.1.108`, thirty of them one
pair per nesting level.

It was generated, built and certified under both profiles; it had PCRE2's verdict on every list here, the three depth
cells included; every tree of the 1,903 oracle patterns accepted before and after was byte-identical. Then it was timed
(`../perf_ab/`):

| reading | release `1.1.108` | the second candidate | the released form |
|---|---|---|---|
| the oracle's 2,309 patterns, pooled | base | `pooled_delta_pct=+1.066` (ceiling 1.0) | `pooled_delta_pct=-0.649` |
| an extended class of 800 operands | 0.045 ms | 5.4 ms | 0.10 ms |
| a nested class of 800 members | 0.020 ms | 1.47 ms | 0.10 ms |

The 1 % was uniform, on patterns with no class at all: structures sized by the rule count are built for each parse.
The 5.4 ms is the chain: each rule copies what follows it. It is not released.

## The released form

Plain recursion, with two flatten-spreads in one array (`ENGINE-UNIVERSAL-SERVICES.130` made the code generator emit
them): 24 rules more than `1.1.108`. Release `1.1.109` did not count the nesting depth; `1.1.110` does, with three
marker rules and a count of open scopes. The grammar's comment above `extended_class` and the regex book's page
*Anchors, Backreferences, and Misc* describe it.
