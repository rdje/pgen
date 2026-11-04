# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/semantic_annotation.ebnf`, the grammar this parser is generated from, so a downstream consumer
can see everything the parser offers: each rule, each profile-gated form and each typed AST shape. The chapters before it explain the shapes a consumer meets; this page is exhaustive and explains nothing it cannot derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** by
`scripts/report_grammar_reference.sh semantic_annotation --write` from the grammar's raw AST, which is what the code generator reads.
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

<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh semantic_annotation --markdown -->

## At a glance

| fact | value |
|---|---|
| grammar file | [`grammars/semantic_annotation.ebnf`](https://github.com/rdje/pgen/blob/main/grammars/semantic_annotation.ebnf) |
| grammar bytes (sha256) — tier 1 compares this with the file | `3a2bfbca35bc785e3565bfaddb7ed5e6fbbb9ea4ac22111029b819a8d2081b7d` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `1ef95d532f12e90559459716e2e192876088ae783812416e024e146b56cde9a2` |
| rules | 124 |
| first rule | [`semantic_annotation`](#semantic_annotation) |
| rules marked `@entry: true` | [`semantic_annotation`](#semantic_annotation) |
| `@default_profile` | — (the grammar declares none) |
| profiles a rule is gated to (`@profiles`) | — (no rule is profile-gated) |
| profile-gated rules | 0 |
| rules with a return annotation (`->`) | 119 |
| `->` annotations written in the grammar | 124: 72 `return_object`, 2 `return_array`, 50 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 62 |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `absolute_path` | `type` | [`absolute_path`](#absolute_path) |
| `arithmetic` | `type` | [`arithmetic_expression`](#arithmetic_expression), [`additive_comparison_expr`](#additive_comparison_expr) |
| `array` | `type` | [`array_value`](#array_value) |
| `array_type` | `type` | [`array_type`](#array_type) |
| `boolean` | `type` | [`boolean_literal`](#boolean_literal) |
| `comparison` | `type` | [`comparison_expression`](#comparison_expression) |
| `complexity` | `type` | [`complexity_spec`](#complexity_spec) |
| `computed_key` | `type` | [`computed_key`](#computed_key) |
| `computed_property` | `type` | [`computed_property`](#computed_property) |
| `conditional` | `type` | [`conditional_expression`](#conditional_expression) |
| `constraint` | `type` | [`constraint_value`](#constraint_value) |
| `custom_annotation` | `type` | [`custom_annotation`](#custom_annotation) |
| `decimal` | `type` | [`decimal_literal`](#decimal_literal) |
| `destructuring` | `type` | [`destructuring_parameter`](#destructuring_parameter) |
| `exception_spec` | `type` | [`exception_spec`](#exception_spec) |
| `function_call` | `type` | [`function_call`](#function_call) |
| `function_type` | `type` | [`function_type`](#function_type) |
| `generic_type` | `type` | [`generic_type`](#generic_type) |
| `home_path` | `type` | [`home_path`](#home_path) |
| `identifier` | `type` | [`identifier_literal`](#identifier_literal) |
| `integer` | `type` | [`integer_literal`](#integer_literal), [`hexadecimal_literal`](#hexadecimal_literal), [`binary_literal`](#binary_literal), [`octal_literal`](#octal_literal) |
| `intersection_type` | `type` | [`intersection_type`](#intersection_type) |
| `lambda` | `type` | [`lambda_expression`](#lambda_expression) |
| `logical_and` | `type` | [`logical_and_expr`](#logical_and_expr) |
| `logical_not` | `type` | [`logical_not_expr`](#logical_not_expr) |
| `logical_or` | `type` | [`logical_or_expr`](#logical_or_expr) |
| `map` | `type` | [`map_value`](#map_value) |
| `map_entry` | `type` | [`map_entry`](#map_entry) |
| `memory` | `type` | [`memory_spec`](#memory_spec) |
| `multiline_string` | `type` | [`multiline_string`](#multiline_string) |
| `multiplicative` | `type` | [`multiplicative_expr`](#multiplicative_expr) |
| `named` | `type` | [`named_argument`](#named_argument) |
| `named_element` | `type` | [`named_tuple_element`](#named_tuple_element) |
| `null` | `type` | [`null_literal`](#null_literal) |
| `object` | `type` | [`object_value`](#object_value) |
| `optional_type` | `type` | [`optional_type`](#optional_type) |
| `platform_spec` | `type` | [`platform_spec`](#platform_spec) |
| `positional` | `type` | [`positional_argument`](#positional_argument) |
| `power` | `type` | [`power_expr`](#power_expr) |
| `precedence` | `type` | [`precedence_value`](#precedence_value) |
| `primitive_type` | `type` | [`primitive_type`](#primitive_type) |
| `property` | `type` | [`object_property`](#object_property) |
| `qualified_name` | `type` | [`qualified_name`](#qualified_name) |
| `raw_string` | `type` | [`raw_string`](#raw_string) |
| `relative_path` | `type` | [`relative_path`](#relative_path) |
| `rule_reference` | `type` | [`rule_reference`](#rule_reference) |
| `scientific` | `type` | [`scientific_literal`](#scientific_literal) |
| `semantic_annotation` | `type` | [`semantic_annotation`](#semantic_annotation), [`annotation`](#annotation) |
| `semantic_version` | `type` | [`semantic_version`](#semantic_version) |
| `set` | `type` | [`set_value`](#set_value) |
| `shorthand_property` | `type` | [`shorthand_property`](#shorthand_property) |
| `spread` | `type` | [`spread_element`](#spread_element), [`spread_argument`](#spread_argument) |
| `spread_property` | `type` | [`spread_property`](#spread_property) |
| `string` | `type` | [`double_quoted_string`](#double_quoted_string), [`single_quoted_string`](#single_quoted_string) |
| `symbol_reference` | `type` | [`symbol_reference`](#symbol_reference) |
| `template_string` | `type` | [`template_string`](#template_string) |
| `timing` | `type` | [`timing_spec`](#timing_spec) |
| `tuple` | `type` | [`tuple_value`](#tuple_value) |
| `unary` | `type` | [`unary_expr`](#unary_expr) |
| `union_type` | `type` | [`union_type`](#union_type) |
| `url_reference` | `type` | [`url_reference`](#url_reference) |
| `version_range` | `type` | [`version_range`](#version_range) |

## Every rule, in grammar order

Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the grammar writes as several statements shows each statement, in order.

### `semantic_annotation`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
@entry: true
semantic_annotation := "@" /\s*/ annotation_name /\s*/ ":" /\s*/ annotation_value -> {type: "semantic_annotation", name: $3, value: $7}
```

### `annotation`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
annotation := "@" /\s*/ annotation_name /\s*/ ":" /\s*/ annotation_value -> {type: "semantic_annotation", name: $3, value: $7}
```

### `annotation_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`semantic_annotation`](#semantic_annotation), [`annotation`](#annotation)
- emits: a typed shape (return_scalar)

```ebnf
annotation_name := (predefined_annotation | custom_annotation) -> $1
```

### `predefined_annotation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`annotation_name`](#annotation_name)
- emits: a typed shape (return_scalar)

```ebnf
predefined_annotation := "type"
                      | "category"
                      | "kind"
                      | "class"
                      | "interface"
                      | "effect"
                      | "pure"
                      | "side_effect"
                      | "idempotent"
                      | "deterministic"
                      | "throws"
                      | "catches"
                      | "handles"
                      | "propagates"
                      | "precondition"
                      | "postcondition"
                      | "invariant"
                      | "constraint"
                      | "contract"
                      | "precedence"
                      | "associativity"
                      | "binding"
                      | "priority"
                      | "weight"
                      | "left_assoc"
                      | "right_assoc"
                      | "non_assoc"
                      | "scope"
                      | "visibility"
                      | "access"
                      | "binding_time"
                      | "lifetime"
                      | "mutability"
                      | "immutable"
                      | "mutable"
                      | "readonly"
                      | "constant"
                      | "public"
                      | "private"
                      | "protected"
                      | "internal"
                      | "export"
                      | "performance"
                      | "complexity"
                      | "time_complexity"
                      | "space_complexity"
                      | "memory"
                      | "memory_usage"
                      | "cache_behavior"
                      | "optimization"
                      | "inline"
                      | "tail_recursive"
                      | "lazy"
                      | "eager"
                      | "memoized"
                      | "deprecated"
                      | "experimental"
                      | "stable"
                      | "beta"
                      | "alpha"
                      | "tested"
                      | "verified"
                      | "proved"
                      | "coverage"
                      | "quality"
                      | "thread_safe"
                      | "reentrant"
                      | "async"
                      | "sync"
                      | "blocking"
                      | "description"
                      | "summary"
                      | "example"
                      | "usage"
                      | "note"
                      | "warning"
                      | "see_also"
                      | "since"
                      | "version"
                      | "author"
                      | "copyright"
                      | "license"
                      | "todo"
                      | "fixme"
                      | "bug"
                      | "issue"
                      | "feature"
                      | "language"
                      | "dialect"
                      | "target"
                      | "platform"
                      | "architecture"
                      | "runtime"
                      | "framework"
                      | "library"
                      | "dependency"
                      | "requires"
                      | "extension"
                      | "capability"
                      | "standard"
                      | "specification"
                      | "generate"
                      | "emit"
                      | "output"
                      | "format"
                      | "template"
                      | "transform"
                      | "optimize"
                      | "debug"
                      | "trace"
                      | "log"
                      | "profile"
                      | "benchmark"
                      | "role"
                      | "purpose"
                      | "intent"
                      | "pattern"
                      | "strategy"
                      | "principle"
                      | "abstraction"
                      | "implementation"
                      | "protocol" -> $1
```

### `custom_annotation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`annotation_name`](#annotation_name)
- emits: a typed shape (return_object)

```ebnf
custom_annotation := /([a-zA-Z_][a-zA-Z0-9_]*)/ -> {type: "custom_annotation", name: $1}
```

### `annotation_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`semantic_annotation`](#semantic_annotation), [`annotation`](#annotation), [`array_element`](#array_element), [`spread_element`](#spread_element), [`object_property`](#object_property), [`computed_key`](#computed_key), [`computed_property`](#computed_property), [`spread_property`](#spread_property), [`tuple_element`](#tuple_element), [`named_tuple_element`](#named_tuple_element), [`set_element`](#set_element), [`map_entry`](#map_entry), [`conditional_expression`](#conditional_expression), [`positional_argument`](#positional_argument), [`named_argument`](#named_argument), [`spread_argument`](#spread_argument), [`lambda_expression`](#lambda_expression)
- emits: a typed shape (return_scalar)

```ebnf
annotation_value := (primitive_value | structured_value | expression_value | reference_value) -> $1
```

### `primitive_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`annotation_value`](#annotation_value), [`map_key`](#map_key)
- emits: a typed shape (return_scalar)

```ebnf
primitive_value := (string_literal | numeric_literal | boolean_literal | null_literal | identifier_literal) -> $1
```

### `structured_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`annotation_value`](#annotation_value), [`map_key`](#map_key)
- emits: a typed shape (return_scalar)

```ebnf
structured_value := (array_value | object_value | tuple_value | set_value | map_value) -> $1
```

### `expression_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`annotation_value`](#annotation_value)
- emits: a typed shape (return_scalar)

```ebnf
expression_value := (arithmetic_expression | logical_expression | comparison_expression | conditional_expression | function_call | lambda_expression) -> $1
```

### `reference_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`annotation_value`](#annotation_value)
- emits: a typed shape (return_scalar)

```ebnf
reference_value := (type_reference | rule_reference | symbol_reference | path_reference | url_reference) -> $1
```

### `string_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primitive_value`](#primitive_value), [`property_key`](#property_key), [`constraint_expression`](#constraint_expression), [`exception_type`](#exception_type), [`platform_name`](#platform_name)
- emits: a typed shape (return_scalar)

```ebnf
string_literal := (double_quoted_string | single_quoted_string | raw_string | multiline_string | template_string) -> $1
```

### `double_quoted_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`string_literal`](#string_literal)
- emits: a typed shape (return_object)

```ebnf
double_quoted_string := /"([^"\\]|\\.)*"/ -> {type: "string", value: $1, quote_style: "double"}
```

### `single_quoted_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`string_literal`](#string_literal)
- emits: a typed shape (return_object)

```ebnf
single_quoted_string := /'([^'\\]|\\.)*'/ -> {type: "string", value: $1, quote_style: "single"}
```

### `raw_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`string_literal`](#string_literal)
- emits: a typed shape (return_object)

```ebnf
raw_string := /r"([^"]*)"/ -> {type: "raw_string", value: $1}
```

### `multiline_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`string_literal`](#string_literal)
- emits: a typed shape (return_object)

```ebnf
multiline_string := "\"\"\"" multiline_string_content "\"\"\"" -> {type: "multiline_string", value: $2}
```

### `multiline_string_content`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiline_string`](#multiline_string)
- emits: a typed shape (return_scalar)

```ebnf
multiline_string_content := (!"\"\"\"" builtin_any_char)* -> $text
```

### `template_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`string_literal`](#string_literal)
- emits: a typed shape (return_object)

```ebnf
template_string := /`([^`\\]|\\.)*`/ -> {type: "template_string", value: $1}
```

### `numeric_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primitive_value`](#primitive_value), [`primary_expr`](#primary_expr), [`memory_amount`](#memory_amount), [`time_amount`](#time_amount)
- emits: a typed shape (return_scalar)

```ebnf
numeric_literal := (integer_literal | decimal_literal | scientific_literal | hexadecimal_literal | binary_literal | octal_literal) -> $1
```

### `integer_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_literal`](#numeric_literal), [`precedence_level`](#precedence_level)
- emits: a typed shape (return_object)

```ebnf
integer_literal := /([+-]?\d+)/ -> {type: "integer", value: $1, base: 10}
```

### `decimal_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_literal`](#numeric_literal)
- emits: a typed shape (return_object)

```ebnf
decimal_literal := /([+-]?\d*\.\d+)/ -> {type: "decimal", value: $1}
```

### `scientific_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_literal`](#numeric_literal)
- emits: a typed shape (return_object)

```ebnf
scientific_literal := /([+-]?\d+(?:\.\d+)?[eE][+-]?\d+)/ -> {type: "scientific", value: $1}
```

### `hexadecimal_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_literal`](#numeric_literal)
- emits: a typed shape (return_object)

```ebnf
hexadecimal_literal := /(0[xX][0-9a-fA-F]+)/ -> {type: "integer", value: $1, base: 16}
```

### `binary_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_literal`](#numeric_literal)
- emits: a typed shape (return_object)

```ebnf
binary_literal := /(0[bB][01]+)/ -> {type: "integer", value: $1, base: 2}
```

### `octal_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_literal`](#numeric_literal)
- emits: a typed shape (return_object)

```ebnf
octal_literal := /(0[oO][0-7]+)/ -> {type: "integer", value: $1, base: 8}
```

### `boolean_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primitive_value`](#primitive_value)
- emits: a typed shape (return_object)

```ebnf
boolean_literal := ("true" | "false" | "yes" | "no" | "on" | "off" | "enabled" | "disabled" | "active" | "inactive") -> {type: "boolean", value: $1}
```

### `null_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primitive_value`](#primitive_value)
- emits: a typed shape (return_object)

```ebnf
null_literal := ("null" | "nil" | "none" | "undefined" | "void") -> {type: "null", value: $1}
```

### `identifier_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primitive_value`](#primitive_value), [`property_key`](#property_key), [`shorthand_property`](#shorthand_property), [`named_tuple_element`](#named_tuple_element), [`primary_expr`](#primary_expr), [`function_name`](#function_name), [`qualified_name`](#qualified_name), [`named_argument`](#named_argument), [`lambda_parameter`](#lambda_parameter), [`destructuring_parameter`](#destructuring_parameter), [`symbol_reference`](#symbol_reference), [`platform_name`](#platform_name)
- emits: a typed shape (return_object)

```ebnf
identifier_literal := /([a-zA-Z_][a-zA-Z0-9_]*)/ -> {type: "identifier", name: $1}
```

### `array_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`structured_value`](#structured_value)
- emits: a typed shape (return_object)

```ebnf
array_value := "[" /\s*/ (array_element (/\s*/ "," /\s*/ array_element)*)? /\s*/ "]" -> {type: "array", elements: [$3, $4*]}
```

### `array_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_value`](#array_value)
- emits: a typed shape (return_scalar)

```ebnf
array_element := annotation_value
              | spread_element -> $1
```

### `spread_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_element`](#array_element)
- emits: a typed shape (return_object)

```ebnf
spread_element := "..." /\s*/ annotation_value -> {type: "spread", value: $3}
```

### `object_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`structured_value`](#structured_value)
- emits: a typed shape (return_object)

```ebnf
object_value := "{" /\s*/ (object_property (/\s*/ "," /\s*/ object_property)*)? /\s*/ "}" -> {type: "object", properties: [$3, $4*]}
```

### `object_property`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_value`](#object_value)
- emits: a typed shape (return_object)

```ebnf
object_property := (property_key /\s*/ ":" /\s*/ annotation_value) -> {type: "property", key: $1, value: $5}
                | computed_property
                | shorthand_property
                | spread_property
```

### `property_key`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_property`](#object_property)
- emits: a typed shape (return_scalar)

```ebnf
property_key := string_literal
             | identifier_literal
             | computed_key -> $1
```

### `computed_key`

- live under: every profile (no `@profiles` gate)
- referenced by: [`property_key`](#property_key)
- emits: a typed shape (return_object)

```ebnf
computed_key := "[" /\s*/ annotation_value /\s*/ "]" -> {type: "computed_key", expression: $3}
```

### `computed_property`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_property`](#object_property)
- emits: a typed shape (return_object)

```ebnf
computed_property := "[" /\s*/ annotation_value /\s*/ "]" /\s*/ ":" /\s*/ annotation_value -> {type: "computed_property", key: $3, value: $9}
```

### `shorthand_property`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_property`](#object_property)
- emits: a typed shape (return_object)

```ebnf
shorthand_property := identifier_literal -> {type: "shorthand_property", name: $1}
```

### `spread_property`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_property`](#object_property)
- emits: a typed shape (return_object)

```ebnf
spread_property := "..." /\s*/ annotation_value -> {type: "spread_property", value: $3}
```

### `tuple_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`structured_value`](#structured_value)
- emits: a typed shape (return_object)

```ebnf
tuple_value := "(" /\s*/ (tuple_element (/\s*/ "," /\s*/ tuple_element)*)? /\s*/ ")" -> {type: "tuple", elements: [$3, $4*]}
```

### `tuple_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`tuple_value`](#tuple_value)
- emits: a typed shape (return_scalar)

```ebnf
tuple_element := annotation_value
              | named_tuple_element -> $1
```

### `named_tuple_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`tuple_element`](#tuple_element)
- emits: a typed shape (return_object)

```ebnf
named_tuple_element := identifier_literal /\s*/ ":" /\s*/ annotation_value -> {type: "named_element", name: $1, value: $5}
```

### `set_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`structured_value`](#structured_value)
- emits: a typed shape (return_object)

```ebnf
set_value := "#{" /\s*/ (set_element (/\s*/ "," /\s*/ set_element)*)? /\s*/ "}" -> {type: "set", elements: [$3, $4*]}
```

### `set_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`set_value`](#set_value)
- emits: a typed shape (return_scalar)

```ebnf
set_element := annotation_value -> $1
```

### `map_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`structured_value`](#structured_value)
- emits: a typed shape (return_object)

```ebnf
map_value := "{" /\s*/ (map_entry (/\s*/ "," /\s*/ map_entry)*)? /\s*/ "}" -> {type: "map", entries: [$3, $4*]}
```

### `map_entry`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_value`](#map_value)
- emits: a typed shape (return_object)

```ebnf
map_entry := map_key /\s*/ "=>" /\s*/ annotation_value -> {type: "map_entry", key: $1, value: $5}
```

### `map_key`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_entry`](#map_entry)
- emits: a typed shape (return_scalar)

```ebnf
map_key := (primitive_value | structured_value | map_key_expression | map_key_reference) -> $1
```

### `map_key_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_key`](#map_key)
- emits: a typed shape (return_scalar)

```ebnf
map_key_expression := (arithmetic_expression | logical_or_expr | comparison_expression | conditional_expression | function_call) -> $1
```

### `map_key_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_key`](#map_key)
- emits: a typed shape (return_scalar)

```ebnf
map_key_reference := (map_key_type_reference | rule_reference | symbol_reference | path_reference | url_reference) -> $1
```

### `map_key_type_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_key_reference`](#map_key_reference)
- emits: a typed shape (return_scalar)

```ebnf
map_key_type_reference := (generic_type | array_type | optional_type | primitive_type) -> $1
```

### `arithmetic_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_value`](#expression_value), [`map_key_expression`](#map_key_expression), [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object)

```ebnf
arithmetic_expression := multiplicative_expr (additive_op multiplicative_expr)* -> {type: "arithmetic", left: $1, operations: [$2*]}
```

### `multiplicative_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`arithmetic_expression`](#arithmetic_expression), [`additive_comparison_expr`](#additive_comparison_expr)
- emits: a typed shape (return_object)

```ebnf
multiplicative_expr := power_expr (multiplicative_op power_expr)* -> {type: "multiplicative", left: $1, operations: [$2*]}
```

### `power_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplicative_expr`](#multiplicative_expr)
- emits: a typed shape (return_object, return_scalar)

```ebnf
power_expr := unary_expr "**" unary_expr -> {type: "power", base: $1, exponent: $3}
           | unary_expr -> $1
```

### `unary_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`power_expr`](#power_expr)
- emits: a typed shape (return_object)

```ebnf
unary_expr := unary_op? primary_expr -> {type: "unary", operator: $1, operand: $2}
```

### `additive_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`arithmetic_expression`](#arithmetic_expression), [`additive_comparison_expr`](#additive_comparison_expr)
- emits: a typed shape (return_scalar)

```ebnf
additive_op := "+"
            | "-" -> $1
```

### `multiplicative_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplicative_expr`](#multiplicative_expr)
- emits: a typed shape (return_scalar)

```ebnf
multiplicative_op := "*"
                  | "/"
                  | "%"
                  | "//" -> $1
```

### `unary_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`unary_expr`](#unary_expr)
- emits: a typed shape (return_scalar)

```ebnf
unary_op := "+"
         | "-"
         | "!"
         | "~" -> $1
```

### `primary_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`unary_expr`](#unary_expr)
- emits: a typed shape (return_scalar)

```ebnf
primary_expr := numeric_literal
             | qualified_name
             | rule_reference
             | identifier_literal
             | "(" arithmetic_expression ")"
             | function_call -> $1
```

### `logical_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_value`](#expression_value), [`conditional_expression`](#conditional_expression), [`constraint_expression`](#constraint_expression)
- emits: a typed shape (return_scalar)

```ebnf
logical_expression := implication_expr -> $1
```

### `implication_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_expression`](#logical_expression)
- emits: a typed shape (return_scalar)

```ebnf
implication_expr := logical_or_expr (/\s*/ "=>" /\s*/ logical_or_expr)? -> $1
```

### `logical_or_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_key_expression`](#map_key_expression), [`implication_expr`](#implication_expr)
- emits: a typed shape (return_object)

```ebnf
logical_or_expr := logical_and_expr ("||" logical_and_expr)* -> {type: "logical_or", operands: [$1, $2*]}
```

### `logical_and_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_or_expr`](#logical_or_expr)
- emits: a typed shape (return_object)

```ebnf
logical_and_expr := logical_not_expr ("&&" logical_not_expr)* -> {type: "logical_and", operands: [$1, $2*]}
```

### `logical_not_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_and_expr`](#logical_and_expr)
- emits: a typed shape (return_object)

```ebnf
logical_not_expr := "!"? comparison_expression -> {type: "logical_not", negated: $1, operand: $2}
```

### `comparison_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_value`](#expression_value), [`map_key_expression`](#map_key_expression), [`logical_not_expr`](#logical_not_expr)
- emits: a typed shape (return_object, return_scalar)

```ebnf
comparison_expression := additive_comparison_expr comparison_op additive_comparison_expr -> {type: "comparison", left: $1, operator: $2, right: $3}
                      | additive_comparison_expr -> $1
```

### `additive_comparison_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`comparison_expression`](#comparison_expression)
- emits: a typed shape (return_object)

```ebnf
additive_comparison_expr := multiplicative_expr (additive_op multiplicative_expr)* -> {type: "arithmetic", left: $1, operations: [$2*]}
```

### `comparison_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`comparison_expression`](#comparison_expression)
- emits: a typed shape (return_scalar)

```ebnf
comparison_op := "=="
              | "!="
              | "<"
              | ">"
              | "<="
              | ">="
              | "==="
              | "!=="
              | "<=>"
              | "~="
              | "=~"
              | "!~" -> $1
```

### `conditional_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_value`](#expression_value), [`map_key_expression`](#map_key_expression)
- emits: a typed shape (return_object)

```ebnf
conditional_expression := logical_expression /\s*/ "?" /\s*/ annotation_value /\s*/ ":" /\s*/ annotation_value -> {type: "conditional", condition: $1, true_value: $5, false_value: $9}
```

### `function_call`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_value`](#expression_value), [`map_key_expression`](#map_key_expression), [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object)

```ebnf
function_call := function_name /\s*/ "(" /\s*/ (function_argument (/\s*/ "," /\s*/ function_argument)*)? /\s*/ ")" -> {type: "function_call", name: $1, arguments: [$5, $6*]}
```

### `function_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_call`](#function_call)
- emits: a typed shape (return_scalar)

```ebnf
function_name := identifier_literal
              | qualified_name -> $1
```

### `qualified_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expr`](#primary_expr), [`function_name`](#function_name)
- emits: a typed shape (return_object)

```ebnf
qualified_name := identifier_literal (/\s*/ "." /\s*/ identifier_literal)+ -> {type: "qualified_name", parts: [$1, $2*]}
```

### `function_argument`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_call`](#function_call)
- emits: a typed shape (return_scalar)

```ebnf
function_argument := positional_argument
                  | named_argument
                  | spread_argument -> $1
```

### `positional_argument`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_argument`](#function_argument)
- emits: a typed shape (return_object)

```ebnf
positional_argument := annotation_value -> {type: "positional", value: $1}
```

### `named_argument`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_argument`](#function_argument)
- emits: a typed shape (return_object)

```ebnf
named_argument := identifier_literal /\s*/ ":" /\s*/ annotation_value -> {type: "named", name: $1, value: $5}
```

### `spread_argument`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_argument`](#function_argument)
- emits: a typed shape (return_object)

```ebnf
spread_argument := "..." /\s*/ annotation_value -> {type: "spread", value: $3}
```

### `lambda_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_value`](#expression_value)
- emits: a typed shape (return_object)

```ebnf
lambda_expression := "(" /\s*/ lambda_parameter_list /\s*/ ")" /\s*/ "=>" /\s*/ annotation_value -> {type: "lambda", parameters: $3, body: $9}
                  | "(" /\s*/ ")" /\s*/ "=>" /\s*/ annotation_value -> {type: "lambda", parameters: [], body: $7}
                  | lambda_parameter /\s*/ "=>" /\s*/ annotation_value -> {type: "lambda", parameters: [$1], body: $5}
```

### `lambda_parameter_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lambda_expression`](#lambda_expression)
- emits: a typed shape (return_array)

```ebnf
lambda_parameter_list := lambda_parameter lambda_parameter_more* -> [$1, $2*]
```

### `lambda_parameter_more`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lambda_parameter_list`](#lambda_parameter_list)
- emits: a typed shape (return_scalar)

```ebnf
lambda_parameter_more := /\s*/ "," /\s*/ lambda_parameter -> $4
```

### `lambda_parameter`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lambda_expression`](#lambda_expression), [`lambda_parameter_list`](#lambda_parameter_list), [`lambda_parameter_more`](#lambda_parameter_more)
- emits: a typed shape (return_scalar)

```ebnf
lambda_parameter := identifier_literal
                 | destructuring_parameter -> $1
```

### `destructuring_parameter`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lambda_parameter`](#lambda_parameter)
- emits: a typed shape (return_object)

```ebnf
destructuring_parameter := "[" /\s*/ (identifier_literal (/\s*/ "," /\s*/ identifier_literal)*)? /\s*/ "]"
                        | "{" /\s*/ (identifier_literal (/\s*/ "," /\s*/ identifier_literal)*)? /\s*/ "}" -> {type: "destructuring", pattern: $1}
```

### `type_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`reference_value`](#reference_value), [`generic_type`](#generic_type), [`union_type`](#union_type), [`intersection_type`](#intersection_type), [`function_type`](#function_type), [`function_type_parameter_list`](#function_type_parameter_list), [`function_type_parameter_more`](#function_type_parameter_more), [`array_type`](#array_type), [`optional_type`](#optional_type), [`exception_type`](#exception_type)
- emits: a typed shape (return_scalar)

```ebnf
type_reference := primitive_type
               | generic_type
               | union_type
               | intersection_type
               | function_type
               | array_type
               | optional_type -> $1
```

### `primitive_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_key_type_reference`](#map_key_type_reference), [`type_reference`](#type_reference), [`generic_type`](#generic_type)
- emits: a typed shape (return_object)

```ebnf
primitive_type := /([A-Z][a-zA-Z0-9_]*)/ -> {type: "primitive_type", name: $1}
```

### `generic_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_key_type_reference`](#map_key_type_reference), [`type_reference`](#type_reference)
- emits: a typed shape (return_object)

```ebnf
generic_type := primitive_type /\s*/ "<" /\s*/ (type_reference (/\s*/ "," /\s*/ type_reference)*)? /\s*/ ">" -> {type: "generic_type", base: $1, parameters: [$5, $6*]}
```

### `union_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`type_reference`](#type_reference)
- emits: a typed shape (return_object)

```ebnf
union_type := type_reference (/\s*/ "|" /\s*/ type_reference)+ -> {type: "union_type", types: [$1, $2*]}
```

### `intersection_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`type_reference`](#type_reference)
- emits: a typed shape (return_object)

```ebnf
intersection_type := type_reference (/\s*/ "&" /\s*/ type_reference)+ -> {type: "intersection_type", types: [$1, $2*]}
```

### `function_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`type_reference`](#type_reference)
- emits: a typed shape (return_object)

```ebnf
function_type := "(" /\s*/ function_type_parameter_list /\s*/ ")" /\s*/ "=>" /\s*/ type_reference -> {type: "function_type", parameters: $3, return_type: $9}
              | "(" /\s*/ ")" /\s*/ "=>" /\s*/ type_reference -> {type: "function_type", parameters: [], return_type: $7}
```

### `function_type_parameter_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_type`](#function_type)
- emits: a typed shape (return_array)

```ebnf
function_type_parameter_list := type_reference function_type_parameter_more* -> [$1, $2*]
```

### `function_type_parameter_more`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_type_parameter_list`](#function_type_parameter_list)
- emits: a typed shape (return_scalar)

```ebnf
function_type_parameter_more := /\s*/ "," /\s*/ type_reference -> $4
```

### `array_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_key_type_reference`](#map_key_type_reference), [`type_reference`](#type_reference)
- emits: a typed shape (return_object)

```ebnf
array_type := type_reference /\s*/ "[" /\s*/ "]" -> {type: "array_type", element_type: $1}
```

### `optional_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`map_key_type_reference`](#map_key_type_reference), [`type_reference`](#type_reference)
- emits: a typed shape (return_object)

```ebnf
optional_type := type_reference /\s*/ "?" -> {type: "optional_type", base_type: $1}
```

### `rule_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`reference_value`](#reference_value), [`map_key_reference`](#map_key_reference), [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object)

```ebnf
rule_reference := "$" rule_reference_name -> {type: "rule_reference", name: $2}
```

### `rule_reference_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`rule_reference`](#rule_reference)
- emits: a typed shape (return_scalar)

```ebnf
rule_reference_name := /([a-zA-Z_][a-zA-Z0-9_]*(\.[a-zA-Z_][a-zA-Z0-9_]*|\[[0-9]+\])*|[0-9]+(\.[a-zA-Z_][a-zA-Z0-9_]*|\[[0-9]+\])*)/ -> $1
```

### `symbol_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`reference_value`](#reference_value), [`map_key_reference`](#map_key_reference)
- emits: a typed shape (return_object)

```ebnf
symbol_reference := "%" identifier_literal -> {type: "symbol_reference", name: $2}
```

### `path_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`reference_value`](#reference_value), [`map_key_reference`](#map_key_reference)
- emits: a typed shape (return_scalar)

```ebnf
path_reference := absolute_path
               | relative_path
               | home_path -> $1
```

### `absolute_path`

- live under: every profile (no `@profiles` gate)
- referenced by: [`path_reference`](#path_reference)
- emits: a typed shape (return_object)

```ebnf
absolute_path := /\/(([^\s,\]\}\)>\\]|\\.)*([^\s,\]\}\)>=\\]|\\.))?/ -> {type: "absolute_path", path: $1}
```

### `relative_path`

- live under: every profile (no `@profiles` gate)
- referenced by: [`path_reference`](#path_reference)
- emits: a typed shape (return_object)

```ebnf
relative_path := /\.\.?\/(([^\s,\]\}\)>\\]|\\.)*([^\s,\]\}\)>=\\]|\\.))?/ -> {type: "relative_path", path: $1}
```

### `home_path`

- live under: every profile (no `@profiles` gate)
- referenced by: [`path_reference`](#path_reference)
- emits: a typed shape (return_object)

```ebnf
home_path := /~\/(([^\s,\]\}\)>\\]|\\.)*([^\s,\]\}\)>=\\]|\\.))?/ -> {type: "home_path", path: $1}
```

### `url_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`reference_value`](#reference_value), [`map_key_reference`](#map_key_reference)
- emits: a typed shape (return_object)

```ebnf
url_reference := /(https?|ftp|file):\/\/([^\s,\]\}\)>\\]|\\.)*([^\s,\]\}\)>=\\]|\\.)/ -> {type: "url_reference", url: $1}
```

### `precedence_value`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
precedence_value := precedence_level /\s+/ precedence_associativity? -> {type: "precedence", level: $1, associativity: $3}
```

### `precedence_level`

- live under: every profile (no `@profiles` gate)
- referenced by: [`precedence_value`](#precedence_value)
- emits: a typed shape (return_scalar)

```ebnf
precedence_level := integer_literal -> $1
```

### `precedence_associativity`

- live under: every profile (no `@profiles` gate)
- referenced by: [`precedence_value`](#precedence_value)
- emits: a typed shape (return_scalar)

```ebnf
precedence_associativity := "left"
                         | "right"
                         | "none"
                         | "nonassoc" -> $1
```

### `constraint_value`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
constraint_value := constraint_type /\s+/ constraint_expression -> {type: "constraint", constraint_type: $1, expression: $3}
```

### `constraint_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`constraint_value`](#constraint_value)
- emits: a typed shape (return_scalar)

```ebnf
constraint_type := "requires"
                | "ensures"
                | "invariant"
                | "assert"
                | "assume" -> $1
```

### `constraint_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`constraint_value`](#constraint_value)
- emits: a typed shape (return_scalar)

```ebnf
constraint_expression := logical_expression
                      | string_literal -> $1
```

### `performance_value`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_scalar)

```ebnf
performance_value := complexity_spec
                  | memory_spec
                  | timing_spec -> $1
```

### `complexity_spec`

- live under: every profile (no `@profiles` gate)
- referenced by: [`performance_value`](#performance_value)
- emits: a typed shape (return_object)

```ebnf
complexity_spec := "O(" /\s*/ complexity_expr /\s*/ ")" -> {type: "complexity", expression: $3}
```

### `complexity_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`complexity_spec`](#complexity_spec)
- emits: a typed shape (return_scalar)

```ebnf
complexity_expr := /([^)]+)/ -> $1
```

### `memory_spec`

- live under: every profile (no `@profiles` gate)
- referenced by: [`performance_value`](#performance_value)
- emits: a typed shape (return_object)

```ebnf
memory_spec := memory_amount /\s*/ memory_unit? -> {type: "memory", amount: $1, unit: $3}
```

### `memory_amount`

- live under: every profile (no `@profiles` gate)
- referenced by: [`memory_spec`](#memory_spec)
- emits: a typed shape (return_scalar)

```ebnf
memory_amount := numeric_literal -> $1
```

### `memory_unit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`memory_spec`](#memory_spec)
- emits: a typed shape (return_scalar)

```ebnf
memory_unit := "B"
            | "KB"
            | "MB"
            | "GB"
            | "TB"
            | "bytes"
            | "words"
            | "pages" -> $1
```

### `timing_spec`

- live under: every profile (no `@profiles` gate)
- referenced by: [`performance_value`](#performance_value)
- emits: a typed shape (return_object)

```ebnf
timing_spec := time_amount /\s*/ time_unit? -> {type: "timing", amount: $1, unit: $3}
```

### `time_amount`

- live under: every profile (no `@profiles` gate)
- referenced by: [`timing_spec`](#timing_spec)
- emits: a typed shape (return_scalar)

```ebnf
time_amount := numeric_literal -> $1
```

### `time_unit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`timing_spec`](#timing_spec)
- emits: a typed shape (return_scalar)

```ebnf
time_unit := "ns"
          | "μs"
          | "ms"
          | "s"
          | "m"
          | "h"
          | "nanoseconds"
          | "microseconds"
          | "milliseconds"
          | "seconds"
          | "minutes"
          | "hours" -> $1
```

### `version_value`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_scalar)

```ebnf
version_value := semantic_version
              | version_range -> $1
```

### `semantic_version`

- live under: every profile (no `@profiles` gate)
- referenced by: [`version_value`](#version_value), [`version_range`](#version_range)
- emits: a typed shape (return_object)

```ebnf
semantic_version := version_number "." version_number "." version_number version_prerelease? version_build? -> {type: "semantic_version", major: $1, minor: $3, patch: $5, prerelease: $6, build: $7}
```

### `version_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`semantic_version`](#semantic_version)
- emits: the default envelope (no `->` annotation)

```ebnf
version_number := /\d+/
```

### `version_prerelease`

- live under: every profile (no `@profiles` gate)
- referenced by: [`semantic_version`](#semantic_version)
- emits: a typed shape (return_scalar)

```ebnf
version_prerelease := "-" /[a-zA-Z0-9.-]+/ -> $2
```

### `version_build`

- live under: every profile (no `@profiles` gate)
- referenced by: [`semantic_version`](#semantic_version)
- emits: a typed shape (return_scalar)

```ebnf
version_build := "+" /[a-zA-Z0-9.-]+/ -> $2
```

### `version_range`

- live under: every profile (no `@profiles` gate)
- referenced by: [`version_value`](#version_value)
- emits: a typed shape (return_object)

```ebnf
version_range := ">=" semantic_version
              | "<=" semantic_version
              | ">" semantic_version
              | "<" semantic_version
              | "^" semantic_version
              | "~" semantic_version
              | semantic_version ".." semantic_version -> {type: "version_range", operator: $1, version: $2}
```

### `exception_spec`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
exception_spec := "[" /\s*/ (exception_type (/\s*/ "," /\s*/ exception_type)*)? /\s*/ "]" -> {type: "exception_spec", exceptions: [$3, $4*]}
```

### `exception_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`exception_spec`](#exception_spec)
- emits: a typed shape (return_scalar)

```ebnf
exception_type := type_reference
               | string_literal -> $1
```

### `platform_spec`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
platform_spec := "[" /\s*/ (platform_name (/\s*/ "," /\s*/ platform_name)*)? /\s*/ "]" -> {type: "platform_spec", platforms: [$3, $4*]}
```

### `platform_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`platform_spec`](#platform_spec)
- emits: a typed shape (return_scalar)

```ebnf
platform_name := string_literal
              | identifier_literal -> $1
```

### `whitespace`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: the default envelope (no `->` annotation)

```ebnf
whitespace := /\s+/
```

### `line_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: the default envelope (no `->` annotation)

```ebnf
line_comment := "//" /[^\r\n]*/
```

### `block_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: the default envelope (no `->` annotation)

```ebnf
block_comment := "/*" (!"*/" builtin_any_char)* "*/"
```

### `doc_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: the default envelope (no `->` annotation)

```ebnf
doc_comment := "///" /[^\r\n]*/
```

<!-- END DERIVED -->
