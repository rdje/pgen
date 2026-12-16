# The stamp of a remembered reading names the store it left, not the store it read

Evidence of leaf `MEMO-STORE-SOUNDNESS.6` (`docs/tasks/MEMO-STORE-SOUNDNESS.md`). Found on 2026-12-16 reading the memo for
leaf `.5`. Two grammars written by hand; they are inputs, nothing here is a tool's output.

`first` reads nothing. It is allowed only while the fact `seen` is absent, and it records that fact. The text is `a`,
and both grammars ask for two readings of `first` before it, through `once`. The second must fail, so `a` is refused.

| Grammar | The second reading goes through | Text | Right answer | The interpreter returns |
| --- | --- | --- | --- | --- |
| `control.ebnf` | a rule of its own, `once_again` | `a` | refused | refused |
| `shared.ebnf` | the same rule, `once` | `a` | refused | **accepted** |

`lost_answer.ebnf` is the other side of the same stamp. Two alternatives begin with the same nested group, which asks
the store and writes to it; the first is taken back, and the second asks again in the state the first was read in. The
text is `(` n times, `a`, `)y` n times. It is accepted, and the time doubles with each level: 0.2 s at 12, 3.3 s at
16, 13.4 s at 18. With the repair tried in a scratch copy: 0.03 s at each.

These are the interpreter's answers. A generated parser gives no memo to a rule that is neither recursive nor carries a
directive, so it answers `shared.ebnf` right. `shared_recursive.ebnf` and `lost_answer_recursive.ebnf` have what keeps the memo, and
there it fails too (measured the same day with the parse-harness driver, commit `e091e03ea`, debug build): `a` is
accepted; the nested text takes 0.4 s at 12 levels, 5.6 s at 16, 22 s at 18, more than 60 s at 20, and 0.03 s with the repair.
