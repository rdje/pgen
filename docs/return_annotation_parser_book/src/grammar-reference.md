# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/return_annotation.ebnf`, the grammar this parser is generated from, so a downstream consumer
can see everything the parser offers: each rule, each profile-gated form and each typed AST shape. The chapters before it explain the shapes a consumer meets; this page is exhaustive and explains nothing it cannot derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** by
`scripts/report_grammar_reference.sh return_annotation --write` from the grammar's raw AST, which is what the code generator reads.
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

<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh return_annotation --markdown -->

## At a glance

| fact | value |
|---|---|
| grammar file | [`grammars/return_annotation.ebnf`](https://github.com/rdje/pgen/blob/main/grammars/return_annotation.ebnf) |
| grammar bytes (sha256) — tier 1 compares this with the file | `2bc4b8cf7ca8cb51d7f9056d58b769cde26b7c59afff38636238128a93c61652` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `44ef9139d3af7b835fa1c5013503fcaeed73a848b3b2eaa336dcf681cecd6ad4` |
| rules | 33 |
| first rule | [`return_annotation`](#return_annotation) |
| rules marked `@entry: true` | [`return_annotation`](#return_annotation) |
| `@default_profile` | — (the grammar declares none) |
| profiles a rule is gated to (`@profiles`) | — (no rule is profile-gated) |
| profile-gated rules | 0 |
| rules with a return annotation (`->`) | 19 |
| `->` annotations written in the grammar | 19: 12 `return_object`, 2 `return_array`, 5 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 11 |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `array` | `type` | [`array_literal`](#array_literal) |
| `array_access` | `type` | [`array_access_expression`](#array_access_expression) |
| `extraction` | `type` | [`extraction_expression`](#extraction_expression) |
| `flat_spread` | `type` | [`flat_spread_expression`](#flat_spread_expression) |
| `matched_text` | `type` | [`matched_text_reference`](#matched_text_reference) |
| `null` | `type` | [`null_literal`](#null_literal) |
| `object` | `type` | [`object_literal`](#object_literal) |
| `positional` | `type` | [`positional_reference`](#positional_reference) |
| `property_access` | `type` | [`property_access_expression`](#property_access_expression) |
| `spread` | `type` | [`spread_expression`](#spread_expression) |
| `string` | `type` | [`string_literal`](#string_literal) |

## Every rule, in grammar order

Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the grammar writes as several statements shows each statement, in order.

### `return_annotation`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: the default envelope (no `->` annotation)

```ebnf
@entry: true
return_annotation := arrow expression
                  | arrow
                  | expression
```

### `arrow`

- live under: every profile (no `@profiles` gate)
- referenced by: [`return_annotation`](#return_annotation)
- emits: the default envelope (no `->` annotation)

```ebnf
arrow := "->"
```

### `expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`return_annotation`](#return_annotation), [`primary_expression`](#primary_expression), [`spreadable_expression`](#spreadable_expression), [`array_access_expression`](#array_access_expression), [`accessor_base`](#accessor_base), [`object_property`](#object_property), [`array_element`](#array_element), [`parenthesized`](#parenthesized)
- emits: the default envelope (no `->` annotation)

```ebnf
expression := flat_spread_expression
           | spread_expression
           | extraction_expression
           | property_access_expression
           | array_access_expression
           | primary_expression
```

### `primary_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression`](#expression)
- emits: a typed shape (return_scalar)

```ebnf
primary_expression := object_literal
                   | array_literal
                   | matched_text_reference
                   | positional_reference
                   | string_literal
                   | number_literal
                   | boolean_literal
                   | null_literal
                   | identifier
                   | "(" expression ")" -> $2
```

### `extraction_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression`](#expression), [`spreadable_expression`](#spreadable_expression)
- emits: a typed shape (return_object)

```ebnf
extraction_expression := positional_reference "::" extraction_target spread_suffix? -> {
    type: "extraction",
    base: $1,
    target: $3,
    spread: $4
}
```

### `extraction_target`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extraction_expression`](#extraction_expression)
- emits: the default envelope (no `->` annotation)

```ebnf
extraction_target := positive_integer
                  | "first"
                  | "last"
```

### `positive_integer`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extraction_target`](#extraction_target)
- emits: the default envelope (no `->` annotation)

```ebnf
@transform: str::parse::<usize>().unwrap_or(1)
positive_integer := /[1-9][0-9]*/
```

### `flat_spread_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression`](#expression)
- emits: a typed shape (return_object)

```ebnf
flat_spread_expression := spreadable_expression "**" -> {type: "flat_spread", base: $1}
```

### `spread_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression`](#expression)
- emits: a typed shape (return_object)

```ebnf
spread_expression := spreadable_expression "*" -> {type: "spread", base: $1}
```

### `spreadable_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`flat_spread_expression`](#flat_spread_expression), [`spread_expression`](#spread_expression)
- emits: a typed shape (return_scalar)

```ebnf
spreadable_expression := extraction_expression
                      | positional_reference
                      | property_access_expression
                      | array_access_expression
                      | "(" expression ")" -> $2
```

### `spread_suffix`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extraction_expression`](#extraction_expression)
- emits: a typed shape (return_scalar)

```ebnf
spread_suffix := "*" -> "true"
```

### `property_access_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression`](#expression), [`spreadable_expression`](#spreadable_expression), [`accessor_base`](#accessor_base)
- emits: a typed shape (return_object)

```ebnf
property_access_expression := accessor_base "." identifier -> {type: "property_access", base: $1, property: $3}
```

### `array_access_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression`](#expression), [`spreadable_expression`](#spreadable_expression), [`accessor_base`](#accessor_base)
- emits: a typed shape (return_object)

```ebnf
array_access_expression := accessor_base "[" expression "]" -> {type: "array_access", base: $1, index: $3}
```

### `accessor_base`

- live under: every profile (no `@profiles` gate)
- referenced by: [`property_access_expression`](#property_access_expression), [`array_access_expression`](#array_access_expression)
- emits: a typed shape (return_scalar)

```ebnf
accessor_base := positional_reference
              | property_access_expression
              | array_access_expression
              | "(" expression ")" -> $2
```

### `positional_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expression`](#primary_expression), [`extraction_expression`](#extraction_expression), [`spreadable_expression`](#spreadable_expression), [`accessor_base`](#accessor_base)
- emits: a typed shape (return_object)

```ebnf
positional_reference := "$" integer -> {type: "positional", index: $2}
```

### `matched_text_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expression`](#primary_expression)
- emits: a typed shape (return_object)

```ebnf
matched_text_reference := "$" "text" -> {type: "matched_text"}
```

### `string_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expression`](#primary_expression), [`property_key`](#property_key)
- emits: a typed shape (return_object)

```ebnf
string_literal := ("\"" string_content_double "\"" | "'" string_content_single "'") -> {type: "string", value: $2}
```

### `string_content_double`

- live under: every profile (no `@profiles` gate)
- referenced by: [`string_literal`](#string_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
string_content_double := /[^"]*/
```

### `string_content_single`

- live under: every profile (no `@profiles` gate)
- referenced by: [`string_literal`](#string_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
string_content_single := /[^']*/
```

### `number_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expression`](#primary_expression)
- emits: the default envelope (no `->` annotation)

```ebnf
number_literal := float
               | integer
```

### `float`

- live under: every profile (no `@profiles` gate)
- referenced by: [`number_literal`](#number_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
@transform: str::parse::<f64>().unwrap_or(0.0)
float := /[-+]?[0-9]+\.[0-9]+(?:[eE][-+]?[0-9]+)?/
```

### `integer`

- live under: every profile (no `@profiles` gate)
- referenced by: [`positional_reference`](#positional_reference), [`number_literal`](#number_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
@transform: str::parse::<i64>().unwrap_or(0)
integer := /[-+]?[0-9]+/
```

### `boolean_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expression`](#primary_expression)
- emits: the default envelope (no `->` annotation)

```ebnf
boolean_literal := "true"
                | "false"
```

### `null_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expression`](#primary_expression)
- emits: a typed shape (return_object)

```ebnf
null_literal := "null" -> {type: "null"}
```

### `identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expression`](#primary_expression), [`property_access_expression`](#property_access_expression), [`property_key`](#property_key)
- emits: the default envelope (no `->` annotation)

```ebnf
identifier := /[a-zA-Z_][a-zA-Z0-9_]*/
```

### `object_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expression`](#primary_expression)
- emits: a typed shape (return_object)

```ebnf
object_literal := "{" object_properties? "}" -> {type: "object", properties: $2}
```

### `object_properties`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_literal`](#object_literal)
- emits: a typed shape (return_array)

```ebnf
object_properties := object_property ("," object_property)* -> [$1, $2::2*]
```

### `object_property`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_properties`](#object_properties)
- emits: a typed shape (return_object)

```ebnf
object_property := property_key ":" expression -> {key: $1, value: $3}
```

### `property_key`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_property`](#object_property)
- emits: the default envelope (no `->` annotation)

```ebnf
property_key := identifier
             | string_literal
```

### `array_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expression`](#primary_expression)
- emits: a typed shape (return_object)

```ebnf
array_literal := "[" array_elements? "]" -> {type: "array", elements: $2}
```

### `array_elements`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_literal`](#array_literal)
- emits: a typed shape (return_array)

```ebnf
array_elements := array_element ("," array_element)* -> [$1, $2::2*]
```

### `array_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_elements`](#array_elements)
- emits: the default envelope (no `->` annotation)

```ebnf
array_element := expression
```

### `parenthesized`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_scalar)

```ebnf
parenthesized := "(" expression ")" -> $2
```

<!-- END DERIVED -->
