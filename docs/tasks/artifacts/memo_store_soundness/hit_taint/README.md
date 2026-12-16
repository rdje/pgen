# A result that depends on the store, reached through a memo hit, is cached without its stamp

Evidence of leaf `MEMO-STORE-SOUNDNESS.4` (`docs/tasks/MEMO-STORE-SOUNDNESS.md`). Found on 2026-12-08 while a regex
candidate grammar was read on the interpreter. Six grammars of about twenty rules each, written by hand; they are
inputs, nothing here is a tool's output.

**Measured on the interpreter**, on two builds with the same answers: the one kept at release `1.1.116` of the
regex parser (`rust/target/routed_in_5/g5/bin/ast_pipeline_r116`, built 2026-12-07 16:09 UTC, after the last change to
`rust/src`) and the pinned build of 2026-11-22. The generated parsers were run on 2026-12-16 (below). The kept build of
`1.1.116` was removed on 2026-12-15 (`PGEN-OPS-MEMSAFE-0059`); the six readings below were the same that day on the
generator kept at release `1.1.118`.

## What the grammars show

Each of the first four grammars has two alternatives. The first opens a scope, records the fact `flag: yes`, reads `body` and then needs
a `!`. The second opens a scope, records `flag: no` and reads `body`. The rule `leaf` asks the store which fact is the
latest. On a text without `!` the first alternative fails, its scope and its fact are taken back, and the second
alternative reads `body` at the same position under the other fact.

| Grammar | Text | Right answer | The interpreter returns |
| --- | --- | --- | --- |
| `value.ebnf` | `a` | second alternative, `mid2 mid OFF` | second alternative, `mid2 mid ON` (**wrong value**) |
| `value_control.ebnf` | `a` | second alternative, `mid OFF` | second alternative, `mid OFF` |
| `verdict.ebnf` | `ab` | refused: the language is `a` and `ab!` | **accepted** |
| `verdict_control.ebnf` | `ab` | refused | refused |
| `verdict.ebnf`, `verdict_control.ebnf` | `a`, `ab!` | accepted | accepted |
| `failure.ebnf` | `a` | accepted, by the second alternative | **refused** |
| `failure_control.ebnf` | `a` | accepted | accepted |
| `failure.ebnf`, `failure_control.ebnf` | `a?` | accepted, by the first alternative | accepted |

**On a generated parser (measured 2026-12-16 with the parse-harness driver, commit `e091e03ea`).** `value.ebnf`,
`verdict.ebnf` and `failure.ebnf` answer right there (the controls were not run): a generated parser gives no memo to a rule that is neither recursive nor carries a directive. The same two shapes with `mid` and
`mid2` recursive, as the nested constructs of a real grammar are, answer wrong there as in the interpreter:

| Grammar | Text | Right answer | Interpreter | Generated parser |
| --- | --- | --- | --- | --- |
| `verdict_recursive.ebnf` | `ab` | refused | **accepted** | **accepted** |
| `failure_recursive.ebnf` | `a` | accepted | **refused** | **refused** |

So the defect shows three ways: a tree that holds a value of the alternative that failed, a text outside the language
accepted, and a text of the language refused.

A grammar and its control differ in one rule. In the grammar, `body = &mid mid2` and `mid2 = mid`: `mid` is read
twice at one position, the second time through `mid2`. In the control, `body = &mid mid`: no rule stands between.

The failure form turns it round. Its first alternative records `flag: no` and asks, in two negative lookaheads, that
neither `mid` nor `mid2` can be read; under that fact both fail. Its second alternative records `flag: yes` and reads
`mid2`, which can now be read. In the control both places read `mid` itself.

## Why (read in `rust/src/parse_harness_interpreter.rs`, function `memoized_call`)

A cached result that asked the store carries a stamp, the store's write epoch, and is answered again only while the
store has that epoch. The engine learns that a rule asked the store from one counter: the number of predicates
evaluated while the rule's body ran.

In the first alternative `mid` is read once inside the lookahead. Its body evaluates a predicate, so its result is
cached with a stamp. Then `mid2` reads `mid` at the same position and the store has not moved: the cached result is
answered. No predicate is evaluated during `mid2`'s body, the counter does not move, and `mid2`'s result is cached
**without a stamp**, as if it did not depend on the store. After the first alternative is taken back, the second reads
`mid2` at the same position and gets that result, computed under the other fact.

A failure goes the same way. `mid` fails under `flag: no` and its failure is kept with a stamp. `mid2` then meets that
kept failure, fails without a predicate evaluated, and its own failure goes into the table of failures that carry no
stamp. That table is asked first and for the rest of the parse, so `mid2` at that position is refused whatever the
store says afterwards.

## Run it

```bash
mkdir -p rust/target/hit_taint
printf 'a' > rust/target/hit_taint/a.txt
printf 'ab' > rust/target/hit_taint/ab.txt
D=docs/tasks/artifacts/memo_store_soundness/hit_taint
I=$(ls -t rust/target/routed_in_5/g5/bin/ast_pipeline_r* | head -n 1)   # the newest kept generator, or a build of the tree: cargo build --bin ast_pipeline
$I $D/value.ebnf --interpret-parse rust/target/hit_taint/a.txt \
    --interpret-parse-ast-json rust/target/hit_taint/value.json          # the tree holds ON
$I $D/value_control.ebnf --interpret-parse rust/target/hit_taint/a.txt \
    --interpret-parse-ast-json rust/target/hit_taint/value_control.json  # the tree holds OFF
$I $D/verdict.ebnf --interpret-parse rust/target/hit_taint/ab.txt          # accepted=true
$I $D/verdict_control.ebnf --interpret-parse rust/target/hit_taint/ab.txt  # accepted=false
$I $D/failure.ebnf --interpret-parse rust/target/hit_taint/a.txt           # accepted=false
$I $D/failure_control.ebnf --interpret-parse rust/target/hit_taint/a.txt   # accepted=true
```

## Where it was met

A regex candidate read a class nested in an extended class twice in one parse, once with the fact "a blank in a class
means nothing" recorded in a scope of a lookahead and once without it. The second reading returned results of the
first: `(?[[z - a]])` was refused under the profile `relaxed`, which accepts it. That candidate was dropped for one
that reads no fact there (leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`). Whether a released parser returns such a result
on a real input has not been measured: it is the leaf's second step.
