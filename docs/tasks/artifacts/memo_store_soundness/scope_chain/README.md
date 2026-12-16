# A remembered reading replays the scopes of the place where it was first read

Evidence of leaf `MEMO-STORE-SOUNDNESS.5` (`docs/tasks/MEMO-STORE-SOUNDNESS.md`). Found on 2026-12-16 while a candidate
of the regex grammar counted its open groups (ledger `REGEX-0170`). Two grammars of about fifteen rules, written by
hand; they are inputs, nothing here is a tool's output.

In both, `plain` is `(n.` and `group` is `(n: … )`. `group` opens a scope after its parenthesis; the option word `n`
then records a fact, which lives as long as that scope. `?` is read only where the fact is visible, and a fourth open
group is refused. In `shared.ebnf` the two alternatives read the option word by one rule, `word`, at one position:
`plain` first, with no scope open. `control.ebnf` gives `plain` a copy of that rule, so nothing is shared.

| Text | Right answer | `control.ebnf` | `shared.ebnf` |
| --- | --- | --- | --- |
| `(n:a)`, `(n:?)`, `(n:(n:(n:a)))` | accepted | accepted | accepted |
| `(n:a)?` | refused: the fact ended with its group | refused | **accepted** |
| `(n:(n:(n:(n:a))))` | refused: the fourth group | refused | **accepted** |

The table is the interpreter's. On a generated parser (measured the same day with the parse-harness driver, commit
`e091e03ea`) `shared.ebnf` answers right: such a parser gives no memo to a rule that is neither recursive nor carries a
directive. `shared_directive.ebnf` differs by one directive on `word`; there the generated parser accepts both texts too.

Run one text:

```sh
printf '(n:a)?' > rust/target/scope_chain.txt
GENERATOR docs/tasks/artifacts/memo_store_soundness/scope_chain/shared.ebnf --interpret-parse rust/target/scope_chain.txt
```
