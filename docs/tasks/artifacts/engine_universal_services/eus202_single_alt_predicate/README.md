# `ENGINE-UNIVERSAL-SERVICES.202`: a guard on a rule with one alternative is dropped

A rule with no choice (no top-level `|`) carries a typedef guard: `lacks_fact_attribute_equals(type_name, …,
declaration_family, typedef)`. A guard that works refuses `in_typedef.txt` (`t x;u x::v;`, furthest position 6, before
`x::`) and accepts `in_other.txt` (`t x;u y::v;`).

```bash
bash docs/tasks/artifacts/engine_universal_services/eus202_single_alt_predicate/run.sh rust/target/debug/ast_pipeline
python3 docs/tasks/artifacts/engine_universal_services/eus202_single_alt_predicate/census.py grammars/*.ebnf grammars/scratch/*.ebnf
```

Read 2026-12-23 on the interpreter (`ast_pipeline` `5241b5d58075`, the `.189` repair's build):

| Grammar | Where the guard is written | `in_typedef.txt` | `in_other.txt` |
| --- | --- | --- | --- |
| `inline_branch.ebnf` | after `:=`, `phase: branch` | accepted (the guard is dropped) | accepted |
| `inline_post.ebnf` | after `:=`, `phase: post` | accepted (the guard is dropped) | accepted |
| `above_branch.ebnf` | the line above the rule, `phase: branch` | accepted (the guard is dropped) | accepted |
| `above_post.ebnf` | the line above the rule, `phase: post` | refused at 6 | accepted |
| `two_alt.ebnf` | after `:=`, `phase: branch`, first of two alternatives | refused at 6 | accepted |

`census.py` lists the rules of a grammar that have no top-level `|` and carry a guard of a dropped form: `phase: branch`
written anywhere (`branch`), or a predicate written at the start of the body, after `:=` (`inline`). It is a text scan:
strings, comments and brackets are skipped, and the annotation lines above a rule are read with it. Checked on the
forms above: it lists `inline_branch`, `inline_post` and `above_branch`, and neither `above_post` nor `two_alt`. It found
none in the 18 tracked grammars, so no released parser holds a dropped guard. The SystemVerilog `1.0.257` candidate had
one (`non_typedef_undeclared_scope`, both forms), found by the pins pre-screen and rewritten as `above_post.ebnf` is.
