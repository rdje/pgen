# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/json.ebnf`, the grammar this parser is generated from, so a downstream consumer
can see everything the parser offers: each rule, each profile-gated form and each typed AST shape. The chapters before it explain the shapes a consumer meets; this page is exhaustive and explains nothing it cannot derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** by
`scripts/report_grammar_reference.sh json --write` from the grammar's raw AST, which is what the code generator reads.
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
- **emits** — `a typed shape` when an alternative carries a `->` return annotation (an object, an array or a scalar); `the default envelope`
  when none does, the recursive shape described in [AST Envelope Structure](ast-envelope.md).
- **the definition** — rendered back from the raw AST: rule-level annotations (`@…`, and `[>! …]`, the characters that
  may not follow the token) above the rule, each top-level alternative on its own line, an alternative's `->`
  annotation at its end. Comments never reach the raw AST, so the rationale the grammar file gives in comments is in
  the grammar file itself, linked in the first table.

<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh json --markdown -->

## At a glance

| fact | value |
|---|---|
| grammar file | [`grammars/json.ebnf`](https://github.com/rdje/pgen/blob/main/grammars/json.ebnf) |
| grammar bytes (sha256) — tier 1 compares this with the file | `bf1ac3ee547fab914fca383efc1c946fc59600a17df10b8a8483fe13a6f53b04` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `096b21e58e787efa51265ebadefff82e17eaace3c23933cdf803619fc9dbbbe3` |
| rules | 9 (defined by 19 statements: a rule may be written as several `name := …` statements, read as alternatives) |
| first rule | [`json`](#json) |
| rules marked `@entry: true` | [`json`](#json) |
| `@default_profile` | — (the grammar declares none) |
| profiles a rule is gated to (`@profiles`) | — (no rule is profile-gated) |
| profile-gated rules | 0 |
| rules with a return annotation (`->`) | 9 |
| `->` annotations written in the grammar | 19: 11 `return_object`, 4 `return_array`, 4 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 8 |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `array` | `type` | [`array`](#array) |
| `boolean` | `type` | [`value`](#value) |
| `json` | `type` | [`json`](#json) |
| `null` | `type` | [`value`](#value) |
| `number` | `type` | [`value`](#value) |
| `object` | `type` | [`object`](#object) |
| `pair` | `type` | [`pair`](#pair) |
| `string` | `type` | [`value`](#value) |

## Every rule, in grammar order

Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the grammar writes as several statements shows each statement, in order.

### `json`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
@entry: true
json := value -> {type: "json", value: $1}
```

### `value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`json`](#json), [`pair`](#pair), [`elements`](#elements)
- emits: a typed shape (return_object, return_scalar)
- written as 7 statements, read as alternatives in this order

```ebnf
value := object -> $1
value := array -> $1
value := string -> {type: "string", value: $1}
value := number -> {type: "number", value: $1}
value := /\s*true\s*/ -> {type: "boolean", value: true}
value := /\s*false\s*/ -> {type: "boolean", value: false}
value := /\s*null\s*/ -> {type: "null"}
```

### `object`

- live under: every profile (no `@profiles` gate)
- referenced by: [`value`](#value)
- emits: a typed shape (return_object)
- written as 2 statements, read as alternatives in this order

```ebnf
object := /\s*\{\s*\}\s*/ -> {type: "object", members: []}
object := /\s*\{\s*/ members /\s*\}\s*/ -> {type: "object", members: $2}
```

### `members`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object`](#object), [`members`](#members)
- emits: a typed shape (return_array)
- written as 2 statements, read as alternatives in this order

```ebnf
members := pair /\s*,\s*/ members -> [$1, $3*]
members := pair -> [$1]
```

### `pair`

- live under: every profile (no `@profiles` gate)
- referenced by: [`members`](#members)
- emits: a typed shape (return_object)

```ebnf
pair := string /\s*:\s*/ value -> {type: "pair", key: $1, value: $3}
```

### `array`

- live under: every profile (no `@profiles` gate)
- referenced by: [`value`](#value)
- emits: a typed shape (return_object)
- written as 2 statements, read as alternatives in this order

```ebnf
array := /\s*\[\s*\]\s*/ -> {type: "array", elements: []}
array := /\s*\[\s*/ elements /\s*\]\s*/ -> {type: "array", elements: $2}
```

### `elements`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array`](#array), [`elements`](#elements)
- emits: a typed shape (return_array)
- written as 2 statements, read as alternatives in this order

```ebnf
elements := value /\s*,\s*/ elements -> [$1, $3*]
elements := value -> [$1]
```

### `string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`value`](#value), [`pair`](#pair)
- emits: a typed shape (return_scalar)

```ebnf
string := /\s*"[^"]*"\s*/ -> $1
```

### `number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`value`](#value)
- emits: a typed shape (return_scalar)

```ebnf
number := /\s*-?[0-9]+(\.[0-9]+)?\s*/ -> $1
```

<!-- END DERIVED -->
