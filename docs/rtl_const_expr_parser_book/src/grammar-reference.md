# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/rtl_const_expr.ebnf`, the grammar this parser is generated from, so a downstream consumer
can see everything the parser offers: each rule, each profile-gated form and each typed AST shape. [Top-Level Rules](rules-top-level.md) is the curated companion: it groups the shapes a walker dispatches on and explains them. This page is exhaustive and explains nothing it cannot derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** by
`scripts/report_grammar_reference.sh rtl_const_expr --write` from the grammar's raw AST, which is what the code generator reads.
It is never edited by hand. The parser book gate checks it in two tiers:

1. **Tier 1** compares the sha256 of the grammar file's bytes with the one the page names. Any edit to the grammar, even a
   comment, makes the page stale, so a grammar change cannot be committed without this page.
2. **Tier 2** runs when the debug `ast_pipeline` binary is present. It re-derives the page and diffs it against what is
   published.

The doctrine and its history are in the leaf `PARSER-BOOK-LOCKSTEP` (`docs/tasks/PARSER-BOOK-LOCKSTEP.md`).

## How to read an entry

- **live under** — the profiles the rule exists in. A rule with no `@profiles` line exists under every profile; a gated
  rule exists only under the profiles it lists.
- **referenced by** — the rules whose definitions name this one. A rule no other rule names is a root.
- **emits** — `a typed shape` when an alternative carries a `->` return annotation (an object, an array or a scalar, see [The Json Carrier](json-carrier.md)); `the default envelope`
  when none does, the recursive shape described in [AST Envelope Structure](ast-envelope.md).
- **the definition** — rendered back from the raw AST: rule-level annotations (`@…`, and `[>! …]`, the characters that
  may not follow the token) above the rule, each top-level alternative on its own line, an alternative's `->`
  annotation at its end. Comments never reach the raw AST, so the rationale the grammar file gives in comments is in
  the grammar file itself, linked in the first table.

<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh rtl_const_expr --markdown -->

## At a glance

| fact | value |
|---|---|
| grammar file | [`grammars/rtl_const_expr.ebnf`](https://github.com/rdje/pgen/blob/main/grammars/rtl_const_expr.ebnf) |
| grammar bytes (sha256) — tier 1 compares this with the file | `3910a558101f5fabf4bf2f59f349b68958e71e08500d11748bc2ff0e5b24e239` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `9b0d94a3f8d68894bb9a23251468a109af1b36864d22f1c4823650808a92173f` |
| rules | 48 (defined by 56 statements: a rule may be written as several `name := …` statements, read as alternatives) |
| first rule | [`rtl_const_expr`](#rtl_const_expr) |
| rules marked `@entry: true` | [`rtl_const_expr`](#rtl_const_expr) |
| `@default_profile` | — (the grammar declares none) |
| profiles a rule is gated to (`@profiles`) | — (no rule is profile-gated) |
| profile-gated rules | 0 |
| rules with a return annotation (`->`) | 18 |
| `->` annotations written in the grammar | 26: 19 `return_object`, 0 `return_array`, 7 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 8 |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `based` | `kind` | [`literal`](#literal) |
| `binop_chain` | `type` | [`logical_or_expr`](#logical_or_expr), [`logical_and_expr`](#logical_and_expr), [`bit_or_expr`](#bit_or_expr), [`bit_xor_expr`](#bit_xor_expr), [`bit_and_expr`](#bit_and_expr), [`equality_expr`](#equality_expr), [`relational_expr`](#relational_expr), [`shift_expr`](#shift_expr), [`additive_expr`](#additive_expr), [`multiplicative_expr`](#multiplicative_expr) |
| `decimal` | `kind` | [`literal`](#literal) |
| `identifier` | `type` | [`identifier`](#identifier) |
| `literal` | `type` | [`literal`](#literal) |
| `rtl_const_expr` | `type` | [`rtl_const_expr`](#rtl_const_expr) |
| `ternary` | `type` | [`conditional_expr`](#conditional_expr) |
| `unary` | `type` | [`unary_expr`](#unary_expr) |

## Every rule, in grammar order

Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the grammar writes as several statements shows each statement, in order.

### `rtl_const_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
@entry: true
rtl_const_expr := conditional_expr -> {type: "rtl_const_expr", expr: $1}
```

### `conditional_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`rtl_const_expr`](#rtl_const_expr), [`conditional_expr`](#conditional_expr), [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object, return_scalar)
- written as 2 statements, read as alternatives in this order

```ebnf
conditional_expr := logical_or_expr question conditional_expr colon conditional_expr -> {type: "ternary", condition: $1, then_expr: $3, else_expr: $5}
conditional_expr := logical_or_expr -> $1
```

### `logical_or_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`conditional_expr`](#conditional_expr)
- emits: a typed shape (return_object)

```ebnf
logical_or_expr := logical_and_expr (logical_or logical_and_expr)* -> {type: "binop_chain", level: "logical_or", lhs: $1, rest: $2}
```

### `logical_and_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_or_expr`](#logical_or_expr)
- emits: a typed shape (return_object)

```ebnf
logical_and_expr := bit_or_expr (logical_and bit_or_expr)* -> {type: "binop_chain", level: "logical_and", lhs: $1, rest: $2}
```

### `bit_or_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_and_expr`](#logical_and_expr)
- emits: a typed shape (return_object)

```ebnf
bit_or_expr := bit_xor_expr (bit_or bit_xor_expr)* -> {type: "binop_chain", level: "bit_or", lhs: $1, rest: $2}
```

### `bit_xor_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bit_or_expr`](#bit_or_expr)
- emits: a typed shape (return_object)

```ebnf
bit_xor_expr := bit_and_expr (bit_xor bit_and_expr)* -> {type: "binop_chain", level: "bit_xor", lhs: $1, rest: $2}
```

### `bit_and_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bit_xor_expr`](#bit_xor_expr)
- emits: a typed shape (return_object)

```ebnf
bit_and_expr := equality_expr (bit_and equality_expr)* -> {type: "binop_chain", level: "bit_and", lhs: $1, rest: $2}
```

### `equality_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bit_and_expr`](#bit_and_expr)
- emits: a typed shape (return_object)

```ebnf
equality_expr := relational_expr (equality_op relational_expr)* -> {type: "binop_chain", level: "equality", lhs: $1, rest: $2}
```

### `relational_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`equality_expr`](#equality_expr)
- emits: a typed shape (return_object)

```ebnf
relational_expr := shift_expr (relational_op shift_expr)* -> {type: "binop_chain", level: "relational", lhs: $1, rest: $2}
```

### `shift_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_expr`](#relational_expr)
- emits: a typed shape (return_object)

```ebnf
shift_expr := additive_expr (shift_op additive_expr)* -> {type: "binop_chain", level: "shift", lhs: $1, rest: $2}
```

### `additive_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`shift_expr`](#shift_expr)
- emits: a typed shape (return_object)

```ebnf
additive_expr := multiplicative_expr (additive_op multiplicative_expr)* -> {type: "binop_chain", level: "additive", lhs: $1, rest: $2}
```

### `multiplicative_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`additive_expr`](#additive_expr)
- emits: a typed shape (return_object)

```ebnf
multiplicative_expr := unary_expr (multiplicative_op unary_expr)* -> {type: "binop_chain", level: "multiplicative", lhs: $1, rest: $2}
```

### `equality_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`equality_expr`](#equality_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
equality_op := eqeq
            | ne
```

### `relational_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_expr`](#relational_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
relational_op := le
              | lt
              | ge
              | gt
```

### `shift_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`shift_expr`](#shift_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
shift_op := shl
         | shr
```

### `additive_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`additive_expr`](#additive_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
additive_op := plus
            | minus
```

### `multiplicative_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplicative_expr`](#multiplicative_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
multiplicative_op := star
                  | slash
                  | percent
```

### `unary_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplicative_expr`](#multiplicative_expr), [`unary_expr`](#unary_expr)
- emits: a typed shape (return_object, return_scalar)
- written as 5 statements, read as alternatives in this order

```ebnf
unary_expr := plus unary_expr -> {type: "unary", op: "plus", expr: $2}
unary_expr := minus unary_expr -> {type: "unary", op: "minus", expr: $2}
unary_expr := bang unary_expr -> {type: "unary", op: "logical_not", expr: $2}
unary_expr := tilde unary_expr -> {type: "unary", op: "bit_not", expr: $2}
unary_expr := primary_expr -> $1
```

### `primary_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`unary_expr`](#unary_expr)
- emits: a typed shape (return_scalar)
- written as 3 statements, read as alternatives in this order

```ebnf
primary_expr := literal -> $1
primary_expr := identifier -> $1
primary_expr := lparen conditional_expr rparen -> $2
```

### `literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object)
- written as 2 statements, read as alternatives in this order

```ebnf
literal := based_integer -> {type: "literal", kind: "based", text: $1}
literal := decimal_integer -> {type: "literal", kind: "decimal", text: $1}
```

### `based_integer`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: a typed shape (return_scalar)

```ebnf
based_integer := trivia /[0-9][0-9_]*'[sS]?[bBoOdDhH][0-9a-fA-F_]+/ -> $2
```

### `decimal_integer`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: a typed shape (return_scalar)

```ebnf
decimal_integer := trivia /[0-9][0-9_]*/ -> $2
```

### `identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object)

```ebnf
identifier := trivia /[_A-Za-z][_A-Za-z0-9$]*(?:(?:\.)[_A-Za-z][_A-Za-z0-9$]*|::[_A-Za-z][_A-Za-z0-9$]*)*/ -> {type: "identifier", text: $2}
```

### `trivia`

- live under: every profile (no `@profiles` gate)
- referenced by: [`based_integer`](#based_integer), [`decimal_integer`](#decimal_integer), [`identifier`](#identifier), [`question`](#question), [`colon`](#colon), [`logical_or`](#logical_or), [`logical_and`](#logical_and), [`bit_or`](#bit_or), [`bit_xor`](#bit_xor), [`bit_and`](#bit_and), [`eqeq`](#eqeq), [`ne`](#ne), [`le`](#le), [`lt`](#lt), [`ge`](#ge), [`gt`](#gt), [`shl`](#shl), [`shr`](#shr), [`plus`](#plus), [`minus`](#minus), [`star`](#star), [`slash`](#slash), [`percent`](#percent), [`bang`](#bang), [`tilde`](#tilde), … and 2 more
- emits: the default envelope (no `->` annotation)

```ebnf
trivia := /[ \t\r\n]*/
```

### `question`

- live under: every profile (no `@profiles` gate)
- referenced by: [`conditional_expr`](#conditional_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
question := trivia "?"
```

### `colon`

- live under: every profile (no `@profiles` gate)
- referenced by: [`conditional_expr`](#conditional_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
colon := trivia ":"
```

### `logical_or`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_or_expr`](#logical_or_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
logical_or := trivia "||"
```

### `logical_and`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_and_expr`](#logical_and_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
logical_and := trivia "&&"
```

### `bit_or`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bit_or_expr`](#bit_or_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
bit_or := trivia "|"
```

### `bit_xor`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bit_xor_expr`](#bit_xor_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
bit_xor := trivia "^"
```

### `bit_and`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bit_and_expr`](#bit_and_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
bit_and := trivia "&"
```

### `eqeq`

- live under: every profile (no `@profiles` gate)
- referenced by: [`equality_op`](#equality_op)
- emits: the default envelope (no `->` annotation)

```ebnf
eqeq := trivia "=="
```

### `ne`

- live under: every profile (no `@profiles` gate)
- referenced by: [`equality_op`](#equality_op)
- emits: the default envelope (no `->` annotation)

```ebnf
ne := trivia "!="
```

### `le`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_op`](#relational_op)
- emits: the default envelope (no `->` annotation)

```ebnf
le := trivia "<="
```

### `lt`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_op`](#relational_op)
- emits: the default envelope (no `->` annotation)

```ebnf
lt := trivia "<"
```

### `ge`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_op`](#relational_op)
- emits: the default envelope (no `->` annotation)

```ebnf
ge := trivia ">="
```

### `gt`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_op`](#relational_op)
- emits: the default envelope (no `->` annotation)

```ebnf
gt := trivia ">"
```

### `shl`

- live under: every profile (no `@profiles` gate)
- referenced by: [`shift_op`](#shift_op)
- emits: the default envelope (no `->` annotation)

```ebnf
shl := trivia "<<"
```

### `shr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`shift_op`](#shift_op)
- emits: the default envelope (no `->` annotation)

```ebnf
shr := trivia ">>"
```

### `plus`

- live under: every profile (no `@profiles` gate)
- referenced by: [`additive_op`](#additive_op), [`unary_expr`](#unary_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
plus := trivia "+"
```

### `minus`

- live under: every profile (no `@profiles` gate)
- referenced by: [`additive_op`](#additive_op), [`unary_expr`](#unary_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
minus := trivia "-"
```

### `star`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplicative_op`](#multiplicative_op)
- emits: the default envelope (no `->` annotation)

```ebnf
star := trivia "*"
```

### `slash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplicative_op`](#multiplicative_op)
- emits: the default envelope (no `->` annotation)

```ebnf
slash := trivia "/"
```

### `percent`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplicative_op`](#multiplicative_op)
- emits: the default envelope (no `->` annotation)

```ebnf
percent := trivia "%"
```

### `bang`

- live under: every profile (no `@profiles` gate)
- referenced by: [`unary_expr`](#unary_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
bang := trivia "!"
```

### `tilde`

- live under: every profile (no `@profiles` gate)
- referenced by: [`unary_expr`](#unary_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
tilde := trivia "~"
```

### `lparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expr`](#primary_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
lparen := trivia "("
```

### `rparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expr`](#primary_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
rparen := trivia ")"
```

<!-- END DERIVED -->
