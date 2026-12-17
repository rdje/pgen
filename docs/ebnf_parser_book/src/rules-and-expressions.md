# Rules and Expressions

A rule body is an **expression**: terminals and rule references combined with ordered choice, sequencing,
grouping, and optionals. PGEN compiles a grammar to a **recursive-descent PEG parser** — so the semantics
here are PEG semantics, and ordering matters.

## Rule references (non-terminals)

Naming another rule in a body calls that rule:

```ebnf
statement      := assignment | if_statement | loop_statement
assignment     := lvalue "=" expression ";"
```

A reference to an *undefined* name resolves to a built-in matcher when the name is one of the
`builtin_any_char` family ([Terminals](terminals.md)); otherwise an undefined reference is a grammar defect that
`--lint-grammar` reports.

## Ordered choice (`|`)

`|` is a **branch tournament**, not symmetric alternation — and (a common PEG misconception) *not*
first-match commit by default. The parser tries the alternatives and selects a winner according to the
rule's effective `@branch_policy`:

- **`longest_match` (the default):** every alternative is tried; the one consuming the most input wins
  (ties resolve to the earlier alternative). On `start := "a" | "a" "b"` with input `ab`, the **second**
  alternative wins — the engine's own trace shows `selected branch 2/2`.
- **`ordered`:** classical PEG first-success commit — the first alternative that matches wins and the
  rest are skipped. Only under this policy does `"a" | "a" "b"` strand the `b`.
- **`priority_first`:** the `@priority` list ranks the alternatives; longest-match breaks priority ties.

```ebnf
keyword := "module" | "macromodule" | "module_extern"
```

Ordering still matters as style — **put the more specific alternative first** — but under the default
`longest_match` a shared prefix does *not* make the later alternative unreachable. `--lint-grammar`'s
"ordered-choice shadowing" hard error therefore fires for a fixed-terminal-prefix pair **only on a rule
whose `@branch_policy` is `ordered`** (where the earlier alternative genuinely always wins, and no
`@deterministic_group` rotation is in play). Exact **duplicate** alternatives are flagged too — but
also only where the tie-break provably keeps the earlier twin: `ordered`, or a tournament where the
earlier twin's `@priority` is higher or ties break its way (`left`, the default). Under
`@associativity: right`, a later-higher `@priority`, or a `@deterministic_group` rotation the engine
**selects** the later twin, so no verdict fires; under `@associativity: nonassoc` the tie fails the
whole choice, which is its own distinct "restructure deliberately" finding (removing one duplicate
would change what the rule accepts). See [Codegen Mental Model](codegen-model.md) and the platform
book's [Grammar Well-Formedness](../../book/src/grammar-wellformedness.md) chapter. Each non-last branch
may also carry its **own** inline `-> …` return annotation before the `|`:

```ebnf
sign := "+" -> {kind: "plus"}
      | "-" -> {kind: "minus"}
```

### Multi-clause definition: repeating the header instead of chaining `|`

You may also write each alternative as its **own clause**, repeating the rule name. The clauses
merge into alternatives of a single rule — `start := "a"` followed by `start := "b"` is the same
rule as `start := "a" | "b"`, and `--lint-grammar` counts it as **one** rule:

```ebnf
object := "{" "}"          -> {type: "object", members: []}
object := "{" members "}"  -> {type: "object", members: $2}
```

This is the BNF-style spelling, and it is the better choice when each alternative carries a
substantial return annotation: the annotation sits next to the alternative it shapes instead of
trailing a long `|` chain. Two shipped grammars use it: `grammars/json.ebnf`, whose `object` and
`array` are written exactly as above, one clause for the empty one and one for the one with
content, and `grammars/rtl_const_expr.ebnf`, whose precedence cascade reads naturally one clause
per production.

Selection semantics are identical to `|`: the clauses form one ordered set of alternatives under
the rule's effective `@branch_policy`. Which form you use is a readability choice, not a semantic
one.

> ⛔ **The clauses must live in the SAME file.** Two *different* files defining the same rule name
> is a hard error at load — see [The Include System](includes.md). Repeated headers within one
> file are one definition written across several lines; the same name arriving from two files is
> an ambiguity, and it used to merge silently, with one file quietly adding alternatives to
> another file's rule.

## Sequences

Writing elements one after another matches them in order:

```ebnf
port := direction data_type identifier ";"
```

Each element's result is captured positionally (`$1`, `$2`, …) for the return annotation. By default a
sequence with two or more elements does **not** get an implicit `-> $1` — see
[The Implicit / Passthrough Return Policy](return-policy.md).

## Grouping `( … )`

Parentheses group a sub-expression so a quantifier or choice applies to the whole group:

```ebnf
arg_list := expression ( "," expression )*
term     := ( "+" | "-" ) factor
```

## Optional `[ … ]`

`[ expr ]` is **optional** — equivalent to `( expr )?`. (This is the element-level `[ … ]`; see the
[Terminals](terminals.md) footgun — it is *not* a character class.)

```ebnf
declaration := data_type identifier [ "=" expression ] ";"
# identical to:
declaration := data_type identifier ( "=" expression )? ";"
```

## Quantifiers and lookaheads

Repetition (`?` `*` `+` `{n,m}`) and assertions (`&` `!`) are covered in their own chapters:
[Quantifiers](quantifiers.md) and [Lookaheads](lookaheads.md).

## Precedence and how to override it

From loosest to tightest binding:

1. ordered choice `|`
2. sequence (juxtaposition)
3. quantifier postfix (`?` `*` `+` `{…}`) and lookahead prefix (`&` `!`) on a single element
4. primary element (terminal, rule reference, group, optional)

Use `( … )` to override — e.g. `( a | b )+` repeats the *choice*, whereas `a | b+` is "`a`, or one-or-more
`b`".

## What the notation does not have

The definition of the notation, `grammars/ebnf.ebnf`, ends in a section of proposals. They are no part of the notation, and a
grammar that writes one is refused with the rule and the place. Until 2026-12-16 some of them were skipped in silence, so a rule could
lose half of its body without a word.

| Proposal | Written | What to write instead |
| --- | --- | --- |
| Exception rules | `expr except (…)` | a negative [lookahead](lookaheads.md): `!( … ) expr` |
| Case control | `~"X"`, `~i"X"` | a [regex literal](terminals.md) with its option inside: `/(?i)x/` |
| Named captures | `name:pattern` | the key of a [return annotation](return-annotations.md): `-> {name: $1}` |
| Parametric rules | `rule[param, …]` | one rule for each use |
| Template instantiation | `rule<Type, …>` | one rule for each use |
| Lexer modes | `mode name { … }` | `@open_scope`, and a `@predicate` that asks `in_scope_kind` (see [Semantic Annotations](semantic-annotations.md)) |
| Grammar inheritance | `grammar X extends Y` | [includes](includes.md) |
| Import statements | `import "…" as ns` | [includes](includes.md) |
| Error productions | `error : sync/skip/panic` | nothing: a parser of PGEN stops at the first error |
| Semantic predicates | `{? … ?}` | a [`@predicate`](semantic-annotations.md) annotation |
| Action blocks | `{ … }` | `-> …` and `@…` |
| A sign for "nothing" | `ε` | `?` or `[ … ]`. `epsilon` and `empty` are ordinary rule names |

Two near-misses worth calling out so you reach for the supported mechanism:

- to gate a rule on context, do **not** write a `{? … ?}` semantic predicate — write a `@predicate`
  [semantic annotation](semantic-annotations.md), which the codegen genuinely consumes;
- to compose grammars, do **not** use `extends` / `import` — use the [include system](includes.md).
