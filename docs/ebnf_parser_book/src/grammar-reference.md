# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/ebnf.ebnf`, the grammar this parser is generated from, so a downstream consumer
can see everything the parser offers: each rule, each profile-gated form and each typed AST shape. The chapters before it explain the shapes a consumer meets; this page is exhaustive and explains nothing it cannot derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** by
`scripts/report_grammar_reference.sh ebnf --write` from the grammar's raw AST, which is what the code generator reads.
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
  when none does, the recursive default shape.
- **the definition** — rendered back from the raw AST: rule-level annotations (`@…`, and `[>! …]`, the characters that
  may not follow the token) above the rule, each top-level alternative on its own line, an alternative's `->`
  annotation at its end. Comments never reach the raw AST, so the rationale the grammar file gives in comments is in
  the grammar file itself, linked in the first table.

<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh ebnf --markdown -->

## At a glance

| fact | value |
|---|---|
| grammar file | [`grammars/ebnf.ebnf`](https://github.com/rdje/pgen/blob/main/grammars/ebnf.ebnf) |
| grammar bytes (sha256) — tier 1 compares this with the file | `4c270ad83908a2f636bc1692696fba9bd8ae1ac518833e585d1a766761cec075` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `e9fd580967e99e0901cf3adaeac05af6fdf4e985fb2856df7f22e9a5dc77e199` |
| rules | 138 |
| first rule | [`grammar_file`](#grammar_file) |
| rules marked `@entry: true` | [`grammar_file`](#grammar_file) |
| `@default_profile` | — (the grammar declares none) |
| profiles a rule is gated to (`@profiles`) | — (no rule is profile-gated) |
| profile-gated rules | 0 |
| rules with a return annotation (`->`) | 137 |
| `->` annotations written in the grammar | 137: 87 `return_object`, 7 `return_array`, 43 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 85 |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `action_block` | `type` | [`action_block`](#action_block) |
| `alternation` | `type` | [`alternation`](#alternation) |
| `annotation_key` | `type` | [`annotation_key`](#annotation_key) |
| `arithmetic_expression` | `type` | [`arithmetic_return`](#arithmetic_return) |
| `array_return` | `type` | [`array_return`](#array_return) |
| `binary` | `type` | [`binary_literal`](#binary_literal) |
| `block_comment` | `type` | [`block_comment`](#block_comment) |
| `boolean` | `type` | [`boolean_literal`](#boolean_literal) |
| `bounded_quantifier` | `type` | [`bounded_quantifier`](#bounded_quantifier) |
| `braced_payload` | `type` | [`braced_payload`](#braced_payload) |
| `case_control` | `type` | [`case_control`](#case_control) |
| `character` | `type` | [`normal_character`](#normal_character) |
| `character_class` | `type` | [`character_class`](#character_class) |
| `character_range` | `type` | [`character_range_item`](#character_range_item), [`character_range`](#character_range) |
| `computed_property` | `type` | [`computed_property_return`](#computed_property_return) |
| `conditional_expression` | `type` | [`conditional_return`](#conditional_return) |
| `decimal` | `type` | [`decimal_literal`](#decimal_literal) |
| `documentation_comment` | `type` | [`documentation_comment`](#documentation_comment) |
| `epsilon` | `type` | [`epsilon`](#epsilon) |
| `error_production` | `type` | [`error_production`](#error_production) |
| `escaped_character` | `type` | [`escaped_character`](#escaped_character) |
| `exact` | `type` | [`exact_count`](#exact_count) |
| `exception_rule` | `type` | [`exception_rule`](#exception_rule) |
| `extraction` | `type` | [`extraction_reference`](#extraction_reference) |
| `flatten_reference` | `type` | [`flatten_reference`](#flatten_reference) |
| `function_call` | `type` | [`function_call_return`](#function_call_return) |
| `grammar_file` | `type` | [`grammar_file`](#grammar_file) |
| `grammar_inheritance` | `type` | [`grammar_inheritance`](#grammar_inheritance) |
| `grammar_rule` | `type` | [`grammar_rule`](#grammar_rule) |
| `grouped` | `type` | [`grouped_expression`](#grouped_expression) |
| `hexadecimal` | `type` | [`hexadecimal_literal`](#hexadecimal_literal) |
| `identifier` | `type` | [`identifier_literal`](#identifier_literal) |
| `import` | `type` | [`import_statement`](#import_statement) |
| `include` | `type` | [`include_short_form`](#include_short_form) |
| `include_dir` | `type` | [`include_directories`](#include_directories) |
| `include_file` | `type` | [`include_files`](#include_files) |
| `integer` | `type` | [`integer_literal`](#integer_literal) |
| `lexer_mode` | `type` | [`lexer_mode`](#lexer_mode) |
| `line_comment` | `type` | [`line_comment`](#line_comment) |
| `line_payload` | `type` | [`line_payload`](#line_payload) |
| `literal_return` | `type` | [`literal_return`](#literal_return) |
| `lookahead` | `type` | [`lookahead_assertion`](#lookahead_assertion) |
| `maximum` | `type` | [`max_count`](#max_count) |
| `member_access` | `type` | [`member_access_return`](#member_access_return) |
| `minimum` | `type` | [`min_count`](#min_count) |
| `named_capture` | `type` | [`named_capture`](#named_capture) |
| `named_character` | `type` | [`named_character`](#named_character) |
| `named_reference` | `type` | [`named_reference`](#named_reference) |
| `non_terminal` | `type` | [`non_terminal`](#non_terminal) |
| `null` | `type` | [`null_literal`](#null_literal) |
| `object_return` | `type` | [`object_return`](#object_return) |
| `octal` | `type` | [`octal_literal`](#octal_literal) |
| `optimization_hint` | `type` | [`optimization_hint`](#optimization_hint) |
| `optional` | `type` | [`optional_element`](#optional_element) |
| `panic_mode` | `type` | [`panic_mode`](#panic_mode) |
| `parametric_rule` | `type` | [`parametric_rule`](#parametric_rule) |
| `positional_reference` | `type` | [`positional_reference`](#positional_reference) |
| `probability` | `type` | [`probability_quantifier`](#probability_quantifier) |
| `property` | `type` | [`simple_property`](#simple_property) |
| `property_access` | `type` | [`reference_property_access`](#reference_property_access) |
| `property_access_suffix` | `type` | [`property_access_suffix`](#property_access_suffix) |
| `quantified` | `type` | [`quantified_element`](#quantified_element) |
| `quantified_reference` | `type` | [`quantified_reference`](#quantified_reference) |
| `quoted_string` | `type` | [`double_quoted_string`](#double_quoted_string), [`single_quoted_string`](#single_quoted_string) |
| `range` | `type` | [`range_count`](#range_count) |
| `raw_string` | `type` | [`raw_quoted_string`](#raw_quoted_string) |
| `regex` | `type` | [`regex_pattern`](#regex_pattern) |
| `return_annotation` | `type` | [`return_annotation`](#return_annotation) |
| `rule_definition` | `type` | [`rule_definition`](#rule_definition) |
| `rule_modifier` | `type` | [`rule_modifier`](#rule_modifier) |
| `rule_name` | `type` | [`rule_name`](#rule_name) |
| `rule_operator` | `type` | [`rule_operator`](#rule_operator) |
| `scientific` | `type` | [`scientific_literal`](#scientific_literal) |
| `semantic_annotation` | `type` | [`semantic_annotation`](#semantic_annotation) |
| `semantic_predicate` | `type` | [`semantic_predicate`](#semantic_predicate) |
| `sequence` | `type` | [`sequence`](#sequence) |
| `simple_quantifier` | `type` | [`simple_quantifier`](#simple_quantifier) |
| `skip_to` | `type` | [`skip_to`](#skip_to) |
| `spread_property` | `type` | [`spread_property_return`](#spread_property_return) |
| `spread_reference` | `type` | [`spread_reference`](#spread_reference) |
| `string_return` | `type` | [`string_return`](#string_return) |
| `sync_to` | `type` | [`sync_to`](#sync_to) |
| `template_instantiation` | `type` | [`template_instantiation`](#template_instantiation) |
| `unicode_character` | `type` | [`unicode_character`](#unicode_character) |
| `whitespace` | `type` | [`whitespace`](#whitespace) |

## Every rule, in grammar order

Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the grammar writes as several statements shows each statement, in order.

### `grammar_file`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
@entry: true
grammar_file := (include_directive | semantic_annotation | grammar_rule | comment | whitespace)* -> {type: "grammar_file", elements: [$1*]}
```

### `include_directive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`grammar_file`](#grammar_file)
- emits: a typed shape (return_scalar)

```ebnf
include_directive := (include_files | include_directories | include_short_form) -> $1
```

### `include_files`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_directive`](#include_directive)
- emits: a typed shape (return_object)

```ebnf
include_files := "include_file" "(" string_list ")" -> {type: "include_file", files: $3}
```

### `include_directories`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_directive`](#include_directive)
- emits: a typed shape (return_object)

```ebnf
include_directories := "include_dir" "(" string_list ")" -> {type: "include_dir", directories: $3}
```

### `include_short_form`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_directive`](#include_directive)
- emits: a typed shape (return_object)

```ebnf
include_short_form := ("include" "(" include_item_list ")" | "file" "(" include_item_list ")" | "dir" "(" include_item_list ")") -> {type: "include", form: $1, items: $3}
```

### `include_item_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_short_form`](#include_short_form)
- emits: a typed shape (return_array)

```ebnf
include_item_list := include_item ("," include_item)* -> [$1, $2*]
```

### `include_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_item_list`](#include_item_list)
- emits: a typed shape (return_scalar)

```ebnf
include_item := quoted_string
             | rule_name -> $1
```

### `string_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_files`](#include_files), [`include_directories`](#include_directories)
- emits: a typed shape (return_array)

```ebnf
string_list := quoted_string ("," quoted_string)* -> [$1, $2*]
```

### `grammar_rule`

- live under: every profile (no `@profiles` gate)
- referenced by: [`grammar_file`](#grammar_file), [`lexer_mode`](#lexer_mode)
- emits: a typed shape (return_object)

```ebnf
grammar_rule := annotation_list? rule_definition -> {type: "grammar_rule", annotations: $1, rule: $2}
```

### `annotation_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`grammar_rule`](#grammar_rule)
- emits: a typed shape (return_scalar)

```ebnf
annotation_list := semantic_annotation+ -> $1
```

### `rule_definition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`grammar_rule`](#grammar_rule)
- emits: a typed shape (return_object)

```ebnf
rule_definition := rule_name rule_operator rule_expression return_annotation? -> {type: "rule_definition", name: $1, operator: $2, expression: $3, return_annotation: $4}
```

### `rule_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_item`](#include_item), [`rule_definition`](#rule_definition), [`non_terminal`](#non_terminal), [`named_reference`](#named_reference), [`parametric_rule`](#parametric_rule), [`template_instantiation`](#template_instantiation), [`type_argument`](#type_argument)
- emits: a typed shape (return_object)

```ebnf
rule_name := /([a-zA-Z_][a-zA-Z0-9_]*)/ -> {type: "rule_name", name: $1}
```

### `rule_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`rule_definition`](#rule_definition)
- emits: a typed shape (return_object)

```ebnf
rule_operator := (":=" | "::=" | "=" | ":-") -> {type: "rule_operator", symbol: $1}
```

### `rule_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`rule_definition`](#rule_definition), [`grouped_expression`](#grouped_expression), [`optional_element`](#optional_element), [`exception_rule`](#exception_rule), [`exception_list`](#exception_list), [`sync_to`](#sync_to), [`skip_to`](#skip_to)
- emits: a typed shape (return_scalar)

```ebnf
rule_expression := alternation -> $1
```

### `alternation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`rule_expression`](#rule_expression)
- emits: a typed shape (return_object)

```ebnf
alternation := sequence (return_annotation? "|" sequence)* -> {type: "alternation", alternatives: [$1, $2*]}
```

### `sequence`

- live under: every profile (no `@profiles` gate)
- referenced by: [`alternation`](#alternation)
- emits: a typed shape (return_object)

```ebnf
@stop_at_rule_boundary: true
sequence := sequence_element+ -> {type: "sequence", elements: [$1*]}
```

### `sequence_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequence`](#sequence)
- emits: a typed shape (return_scalar)

```ebnf
sequence_element := (inline_semantic_annotation | quantified_element | primary_element) -> $1
```

### `inline_semantic_annotation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequence_element`](#sequence_element)
- emits: a typed shape (return_scalar)

```ebnf
inline_semantic_annotation := semantic_annotation -> $1
```

### `quantified_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequence_element`](#sequence_element)
- emits: a typed shape (return_object)

```ebnf
quantified_element := primary_element quantifier -> {type: "quantified", element: $1, quantifier: $2}
```

### `primary_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequence_element`](#sequence_element), [`quantified_element`](#quantified_element), [`lookahead_assertion`](#lookahead_assertion), [`named_capture`](#named_capture)
- emits: a typed shape (return_scalar)

```ebnf
primary_element := (terminal | non_terminal | grouped_expression | optional_element | lookahead_assertion | epsilon) -> $1
```

### `quantifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantified_element`](#quantified_element)
- emits: a typed shape (return_scalar)

```ebnf
quantifier := (simple_quantifier | bounded_quantifier | probability_quantifier) -> $1
```

### `simple_quantifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantifier`](#quantifier)
- emits: a typed shape (return_object)

```ebnf
simple_quantifier := ("?" | "*" | "+") -> {type: "simple_quantifier", symbol: $1}
```

### `bounded_quantifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantifier`](#quantifier)
- emits: a typed shape (return_object)

```ebnf
bounded_quantifier := "{" quantifier_bounds "}" -> {type: "bounded_quantifier", bounds: $2}
```

### `quantifier_bounds`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bounded_quantifier`](#bounded_quantifier)
- emits: a typed shape (return_scalar)

```ebnf
quantifier_bounds := (exact_count | min_count | max_count | range_count) -> $1
```

### `exact_count`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantifier_bounds`](#quantifier_bounds)
- emits: a typed shape (return_object)

```ebnf
exact_count := /(\d+)/ -> {type: "exact", count: $1}
```

### `min_count`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantifier_bounds`](#quantifier_bounds)
- emits: a typed shape (return_object)

```ebnf
min_count := /(\d+)/ "," -> {type: "minimum", count: $1}
```

### `max_count`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantifier_bounds`](#quantifier_bounds)
- emits: a typed shape (return_object)

```ebnf
max_count := "," /(\d+)/ -> {type: "maximum", count: $2}
```

### `range_count`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantifier_bounds`](#quantifier_bounds)
- emits: a typed shape (return_object)

```ebnf
range_count := /(\d+)/ "," /(\d+)/ -> {type: "range", min: $1, max: $3}
```

### `probability_quantifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantifier`](#quantifier)
- emits: a typed shape (return_object)

```ebnf
probability_quantifier := "@" /(\d+)/ "%"? -> {type: "probability", percentage: $2}
```

### `terminal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_element`](#primary_element)
- emits: a typed shape (return_scalar)

```ebnf
terminal := (quoted_string | regex_pattern | character_class | character_range | special_character) -> $1
```

### `quoted_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_item`](#include_item), [`string_list`](#string_list), [`terminal`](#terminal), [`literal_return`](#literal_return), [`property_name`](#property_name), [`string_return`](#string_return), [`case_control`](#case_control), [`type_argument`](#type_argument), [`import_statement`](#import_statement), [`optimization_parameter`](#optimization_parameter)
- emits: a typed shape (return_scalar)

```ebnf
quoted_string := (double_quoted_string | single_quoted_string | raw_quoted_string) -> $1
```

### `double_quoted_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_string`](#quoted_string)
- emits: a typed shape (return_object)

```ebnf
double_quoted_string := /"([^"\\]|\\.)*"/ -> {type: "quoted_string", value: $1, quote_style: "double"}
```

### `single_quoted_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_string`](#quoted_string)
- emits: a typed shape (return_object)

```ebnf
single_quoted_string := /'([^'\\]|\\.)*'/ -> {type: "quoted_string", value: $1, quote_style: "single"}
```

### `raw_quoted_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_string`](#quoted_string)
- emits: a typed shape (return_object)

```ebnf
raw_quoted_string := /r"([^"]*)"/ -> {type: "raw_string", value: $1}
```

### `regex_pattern`

- live under: every profile (no `@profiles` gate)
- referenced by: [`terminal`](#terminal)
- emits: a typed shape (return_object)

```ebnf
regex_pattern := "/" regex_content "/" regex_flags? -> {type: "regex", pattern: $2, flags: $3}
```

### `regex_content`

- live under: every profile (no `@profiles` gate)
- referenced by: [`regex_pattern`](#regex_pattern)
- emits: a typed shape (return_scalar)

```ebnf
regex_content := /([^\/\\]|\\.)*/ -> $1
```

### `regex_flags`

- live under: every profile (no `@profiles` gate)
- referenced by: [`regex_pattern`](#regex_pattern)
- emits: a typed shape (return_scalar)

```ebnf
regex_flags := /([gimsuyx]*)/ -> $1
```

### `character_class`

- live under: every profile (no `@profiles` gate)
- referenced by: [`terminal`](#terminal)
- emits: a typed shape (return_object)

```ebnf
character_class := "[" character_class_negation? character_class_content "]" -> {type: "character_class", negated: $2, content: $3}
```

### `character_class_negation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`character_class`](#character_class)
- emits: a typed shape (return_scalar)

```ebnf
character_class_negation := "^" -> true
```

### `character_class_content`

- live under: every profile (no `@profiles` gate)
- referenced by: [`character_class`](#character_class)
- emits: a typed shape (return_scalar)

```ebnf
character_class_content := character_class_item+ -> $1
```

### `character_class_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`character_class_content`](#character_class_content)
- emits: a typed shape (return_scalar)

```ebnf
character_class_item := (character_range_item | escaped_character | normal_character) -> $1
```

### `character_range_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`character_class_item`](#character_class_item)
- emits: a typed shape (return_object)

```ebnf
character_range_item := normal_character "-" normal_character -> {type: "character_range", start: $1, end: $3}
```

### `character_range`

- live under: every profile (no `@profiles` gate)
- referenced by: [`terminal`](#terminal)
- emits: a typed shape (return_object)

```ebnf
character_range := /([a-zA-Z0-9])-([a-zA-Z0-9])/ -> {type: "character_range", start: $1, end: $2}
```

### `special_character`

- live under: every profile (no `@profiles` gate)
- referenced by: [`terminal`](#terminal)
- emits: a typed shape (return_scalar)

```ebnf
special_character := (escaped_character | unicode_character | named_character) -> $1
```

### `escaped_character`

- live under: every profile (no `@profiles` gate)
- referenced by: [`character_class_item`](#character_class_item), [`special_character`](#special_character)
- emits: a typed shape (return_object)

```ebnf
escaped_character := /\\(.)/ -> {type: "escaped_character", character: $1}
```

### `unicode_character`

- live under: every profile (no `@profiles` gate)
- referenced by: [`special_character`](#special_character)
- emits: a typed shape (return_object)

```ebnf
unicode_character := /\\u([0-9a-fA-F]{4})|\\U([0-9a-fA-F]{8})/ -> {type: "unicode_character", codepoint: $1}
```

### `named_character`

- live under: every profile (no `@profiles` gate)
- referenced by: [`special_character`](#special_character)
- emits: a typed shape (return_object)

```ebnf
named_character := ("\\n" | "\\t" | "\\r" | "\\s" | "\\d" | "\\w" | "\\N" | "\\T" | "\\R" | "\\S" | "\\D" | "\\W") -> {type: "named_character", name: $1}
```

### `normal_character`

- live under: every profile (no `@profiles` gate)
- referenced by: [`character_class_item`](#character_class_item), [`character_range_item`](#character_range_item)
- emits: a typed shape (return_object)

```ebnf
normal_character := /([^\[\]\\^-])/ -> {type: "character", value: $1}
```

### `non_terminal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_element`](#primary_element)
- emits: a typed shape (return_object)

```ebnf
non_terminal := rule_name -> {type: "non_terminal", name: $1}
```

### `grouped_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_element`](#primary_element)
- emits: a typed shape (return_object)

```ebnf
grouped_expression := "(" rule_expression ")" -> {type: "grouped", expression: $2}
```

### `optional_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_element`](#primary_element)
- emits: a typed shape (return_object)

```ebnf
optional_element := "[" rule_expression "]" -> {type: "optional", expression: $2}
```

### `epsilon`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_element`](#primary_element)
- emits: a typed shape (return_object)

```ebnf
epsilon := ("ε" | "epsilon" | "empty" | "λ") -> {type: "epsilon"}
```

### `return_annotation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`rule_definition`](#rule_definition), [`alternation`](#alternation)
- emits: a typed shape (return_object)

```ebnf
return_annotation := "->" return_expression -> {type: "return_annotation", expression: $2}
```

### `return_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`return_annotation`](#return_annotation), [`simple_property`](#simple_property), [`computed_property_return`](#computed_property_return), [`spread_property_return`](#spread_property_return), [`arithmetic_return`](#arithmetic_return), [`conditional_return`](#conditional_return), [`function_call_return`](#function_call_return), [`member_access_return`](#member_access_return)
- emits: a typed shape (return_scalar)

```ebnf
return_expression := (scalar_return | array_return | object_return | expression_return | string_return) -> $1
```

### `scalar_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`return_expression`](#return_expression), [`array_element_return`](#array_element_return), [`spread_reference`](#spread_reference)
- emits: a typed shape (return_scalar)

```ebnf
scalar_return := (extraction_reference | reference_property_access | positional_reference | named_reference | literal_return) -> $1
```

### `positional_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`scalar_return`](#scalar_return), [`reference_base`](#reference_base), [`flatten_reference`](#flatten_reference), [`quantified_reference`](#quantified_reference), [`extraction_reference`](#extraction_reference)
- emits: a typed shape (return_object)

```ebnf
positional_reference := "$" /(\d+)/ -> {type: "positional_reference", index: $2}
```

### `named_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`scalar_return`](#scalar_return), [`reference_base`](#reference_base)
- emits: a typed shape (return_object)

```ebnf
named_reference := "$" rule_name -> {type: "named_reference", name: $2}
```

### `literal_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`scalar_return`](#scalar_return)
- emits: a typed shape (return_object)

```ebnf
literal_return := (quoted_string | numeric_literal | boolean_literal | null_literal) -> {type: "literal_return", value: $1}
```

### `reference_property_access`

- live under: every profile (no `@profiles` gate)
- referenced by: [`scalar_return`](#scalar_return)
- emits: a typed shape (return_object)

```ebnf
reference_property_access := reference_base property_access_suffix property_access_suffix* -> {type: "property_access", base: $1, accessors: [$2, $3*]}
```

### `reference_base`

- live under: every profile (no `@profiles` gate)
- referenced by: [`reference_property_access`](#reference_property_access)
- emits: a typed shape (return_scalar)

```ebnf
reference_base := (positional_reference | named_reference) -> $1
```

### `property_access_suffix`

- live under: every profile (no `@profiles` gate)
- referenced by: [`reference_property_access`](#reference_property_access)
- emits: a typed shape (return_object)

```ebnf
property_access_suffix := "." identifier_literal -> {type: "property_access_suffix", property: $2}
```

### `array_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`return_expression`](#return_expression)
- emits: a typed shape (return_object)

```ebnf
array_return := "[" (array_element_return ("," array_element_return)*)? "]" -> {type: "array_return", elements: [$2, $3*]}
```

### `array_element_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_return`](#array_return)
- emits: a typed shape (return_scalar)

```ebnf
array_element_return := (flatten_reference | quantified_reference | object_return | scalar_return | spread_reference) -> $1
```

### `flatten_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_element_return`](#array_element_return)
- emits: a typed shape (return_object)

```ebnf
flatten_reference := positional_reference "**" -> {type: "flatten_reference", reference: $1}
```

### `quantified_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_element_return`](#array_element_return)
- emits: a typed shape (return_object)

```ebnf
quantified_reference := positional_reference quantified_marker -> {type: "quantified_reference", reference: $1, quantifier: $2}
```

### `quantified_marker`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantified_reference`](#quantified_reference)
- emits: a typed shape (return_scalar)

```ebnf
quantified_marker := ("*" | "+" | "?") -> $1
```

### `spread_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_element_return`](#array_element_return)
- emits: a typed shape (return_object)

```ebnf
spread_reference := "..." scalar_return -> {type: "spread_reference", reference: $2}
```

### `extraction_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`scalar_return`](#scalar_return)
- emits: a typed shape (return_object)

```ebnf
extraction_reference := positional_reference "::" extraction_target spread_marker? -> {type: "extraction", base: $1, target: $3, spread: $4}
```

### `extraction_target`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extraction_reference`](#extraction_reference)
- emits: a typed shape (return_scalar)

```ebnf
extraction_target := (extraction_index | "first" | "last") -> $1
```

### `extraction_index`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extraction_target`](#extraction_target)
- emits: the default envelope (no `->` annotation)

```ebnf
extraction_index := /([1-9][0-9]*)/
```

### `spread_marker`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extraction_reference`](#extraction_reference)
- emits: a typed shape (return_scalar)

```ebnf
spread_marker := "*" -> $1
```

### `object_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`return_expression`](#return_expression), [`array_element_return`](#array_element_return)
- emits: a typed shape (return_object)

```ebnf
object_return := "{" (object_property_return ("," object_property_return)*)? "}" -> {type: "object_return", properties: [$2, $3*]}
```

### `object_property_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_return`](#object_return)
- emits: a typed shape (return_scalar)

```ebnf
object_property_return := (simple_property | computed_property_return | spread_property_return) -> $1
```

### `simple_property`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_property_return`](#object_property_return)
- emits: a typed shape (return_object)

```ebnf
simple_property := property_name ":" return_expression -> {type: "property", key: $1, value: $3}
```

### `computed_property_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_property_return`](#object_property_return)
- emits: a typed shape (return_object)

```ebnf
computed_property_return := "[" return_expression "]" ":" return_expression -> {type: "computed_property", key: $2, value: $5}
```

### `spread_property_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`object_property_return`](#object_property_return)
- emits: a typed shape (return_object)

```ebnf
spread_property_return := "..." return_expression -> {type: "spread_property", expression: $2}
```

### `property_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`simple_property`](#simple_property)
- emits: a typed shape (return_scalar)

```ebnf
property_name := (identifier_literal | quoted_string) -> $1
```

### `expression_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`return_expression`](#return_expression)
- emits: a typed shape (return_scalar)

```ebnf
expression_return := (arithmetic_return | conditional_return | function_call_return | member_access_return) -> $1
```

### `arithmetic_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_return`](#expression_return)
- emits: a typed shape (return_object)

```ebnf
arithmetic_return := return_expression arithmetic_operator return_expression -> {type: "arithmetic_expression", left: $1, operator: $2, right: $3}
```

### `arithmetic_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`arithmetic_return`](#arithmetic_return)
- emits: a typed shape (return_scalar)

```ebnf
arithmetic_operator := ("+" | "-" | "*" | "/" | "%" | "**") -> $1
```

### `conditional_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_return`](#expression_return)
- emits: a typed shape (return_object)

```ebnf
conditional_return := return_expression "?" return_expression ":" return_expression -> {type: "conditional_expression", condition: $1, true_value: $3, false_value: $5}
```

### `function_call_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_return`](#expression_return)
- emits: a typed shape (return_object)

```ebnf
function_call_return := function_name_return "(" (return_expression ("," return_expression)*)? ")" -> {type: "function_call", name: $1, arguments: [$3, $4*]}
```

### `function_name_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_call_return`](#function_call_return)
- emits: a typed shape (return_scalar)

```ebnf
function_name_return := identifier_literal -> $1
```

### `member_access_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression_return`](#expression_return)
- emits: a typed shape (return_object)

```ebnf
member_access_return := return_expression "." identifier_literal -> {type: "member_access", object: $1, property: $3}
```

### `string_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`return_expression`](#return_expression)
- emits: a typed shape (return_object)

```ebnf
string_return := quoted_string -> {type: "string_return", value: $1}
```

### `numeric_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal_return`](#literal_return), [`type_argument`](#type_argument), [`optimization_parameter`](#optimization_parameter)
- emits: a typed shape (return_scalar)

```ebnf
numeric_literal := (integer_literal | decimal_literal | scientific_literal | hexadecimal_literal | binary_literal | octal_literal) -> $1
```

### `integer_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_literal`](#numeric_literal)
- emits: a typed shape (return_object)

```ebnf
integer_literal := /([+-]?\d+)/ -> {type: "integer", value: $1}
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
hexadecimal_literal := /(0[xX][0-9a-fA-F]+)/ -> {type: "hexadecimal", value: $1}
```

### `binary_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_literal`](#numeric_literal)
- emits: a typed shape (return_object)

```ebnf
binary_literal := /(0[bB][01]+)/ -> {type: "binary", value: $1}
```

### `octal_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_literal`](#numeric_literal)
- emits: a typed shape (return_object)

```ebnf
octal_literal := /(0[oO][0-7]+)/ -> {type: "octal", value: $1}
```

### `boolean_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal_return`](#literal_return)
- emits: a typed shape (return_object)

```ebnf
boolean_literal := ("true" | "false") -> {type: "boolean", value: $1}
```

### `null_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal_return`](#literal_return)
- emits: a typed shape (return_object)

```ebnf
null_literal := "null" -> {type: "null"}
```

### `identifier_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`property_access_suffix`](#property_access_suffix), [`property_name`](#property_name), [`function_name_return`](#function_name_return), [`member_access_return`](#member_access_return), [`named_capture`](#named_capture), [`rule_modifier`](#rule_modifier), [`parameter_list`](#parameter_list), [`lexer_mode`](#lexer_mode), [`grammar_inheritance`](#grammar_inheritance), [`import_statement`](#import_statement), [`optimization_parameter`](#optimization_parameter)
- emits: a typed shape (return_object)

```ebnf
identifier_literal := /([a-zA-Z_][a-zA-Z0-9_]*)/ -> {type: "identifier", name: $1}
```

### `exception_rule`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
exception_rule := rule_expression "except" exception_list -> {type: "exception_rule", expression: $1, exceptions: $3}
```

### `exception_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`exception_rule`](#exception_rule)
- emits: a typed shape (return_array)

```ebnf
exception_list := "(" rule_expression ("," rule_expression)* ")" -> [$2, $3*]
```

### `lookahead_assertion`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_element`](#primary_element)
- emits: a typed shape (return_object)

```ebnf
lookahead_assertion := lookahead_operator primary_element -> {type: "lookahead", operator: $1, expression: $2}
```

### `lookahead_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookahead_assertion`](#lookahead_assertion)
- emits: a typed shape (return_scalar)

```ebnf
lookahead_operator := ("&" | "!") -> $1
```

### `case_control`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
case_control := case_modifier quoted_string -> {type: "case_control", modifier: $1, string: $2}
```

### `case_modifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`case_control`](#case_control)
- emits: a typed shape (return_scalar)

```ebnf
case_modifier := ("~" | "~i") -> $1
```

### `named_capture`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
named_capture := identifier_literal ":" primary_element -> {type: "named_capture", name: $1, pattern: $3}
```

### `rule_modifier`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
rule_modifier := "@" identifier_literal -> {type: "rule_modifier", name: $2}
```

### `comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`grammar_file`](#grammar_file)
- emits: a typed shape (return_scalar)

```ebnf
comment := (line_comment | block_comment | documentation_comment) -> $1
```

### `line_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`comment`](#comment)
- emits: a typed shape (return_object)

```ebnf
line_comment := (("#" | "//") comment_content) -> {type: "line_comment", content: $2}
```

### `comment_content`

- live under: every profile (no `@profiles` gate)
- referenced by: [`line_comment`](#line_comment), [`documentation_comment`](#documentation_comment)
- emits: a typed shape (return_scalar)

```ebnf
comment_content := /([^\r\n]*)/ -> $1
```

### `block_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`comment`](#comment)
- emits: a typed shape (return_object)

```ebnf
block_comment := "/*" block_comment_content "*/" -> {type: "block_comment", content: $2}
```

### `block_comment_content`

- live under: every profile (no `@profiles` gate)
- referenced by: [`block_comment`](#block_comment), [`documentation_comment`](#documentation_comment)
- emits: a typed shape (return_scalar)

```ebnf
block_comment_content := (!"*/" builtin_any_char)* -> $text
```

### `documentation_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`comment`](#comment)
- emits: a typed shape (return_object)

```ebnf
documentation_comment := ("/**" block_comment_content "*/" | "///" comment_content) -> {type: "documentation_comment", content: $2}
```

### `whitespace`

- live under: every profile (no `@profiles` gate)
- referenced by: [`grammar_file`](#grammar_file)
- emits: a typed shape (return_object)

```ebnf
whitespace := /(\s+)/ -> {type: "whitespace", content: $1}
```

### `semantic_predicate`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
semantic_predicate := "{?" predicate_content "?}" -> {type: "semantic_predicate", condition: $2}
```

### `predicate_content`

- live under: every profile (no `@profiles` gate)
- referenced by: [`semantic_predicate`](#semantic_predicate)
- emits: a typed shape (return_scalar)

```ebnf
predicate_content := (/[^?}]/ | "?" !"}")* -> $text
```

### `action_block`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
action_block := "{" action_content "}" -> {type: "action_block", code: $2}
```

### `action_content`

- live under: every profile (no `@profiles` gate)
- referenced by: [`action_block`](#action_block), [`action_content`](#action_content)
- emits: a typed shape (return_scalar)

```ebnf
action_content := (/[^{}]/ | "{" action_content "}")* -> $text
```

### `parametric_rule`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
parametric_rule := rule_name "[" parameter_list "]" -> {type: "parametric_rule", name: $1, parameters: $3}
```

### `parameter_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parametric_rule`](#parametric_rule)
- emits: a typed shape (return_array)

```ebnf
parameter_list := identifier_literal ("," identifier_literal)* -> [$1, $2*]
```

### `template_instantiation`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
template_instantiation := rule_name "<" type_argument_list ">" -> {type: "template_instantiation", name: $1, arguments: $3}
```

### `type_argument_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`template_instantiation`](#template_instantiation)
- emits: a typed shape (return_array)

```ebnf
type_argument_list := type_argument ("," type_argument)* -> [$1, $2*]
```

### `type_argument`

- live under: every profile (no `@profiles` gate)
- referenced by: [`type_argument_list`](#type_argument_list)
- emits: a typed shape (return_scalar)

```ebnf
type_argument := (rule_name | quoted_string | numeric_literal) -> $1
```

### `lexer_mode`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
lexer_mode := "mode" identifier_literal "{" grammar_rule* "}" -> {type: "lexer_mode", name: $2, rules: $4}
```

### `grammar_inheritance`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
grammar_inheritance := "grammar" identifier_literal "extends" identifier_literal -> {type: "grammar_inheritance", name: $2, parent: $4}
```

### `import_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
import_statement := "import" quoted_string ("as" identifier_literal)? -> {type: "import", path: $2, alias: $4}
```

### `optimization_hint`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
optimization_hint := optimization_directive "(" optimization_parameters? ")" -> {type: "optimization_hint", directive: $1, parameters: $3}
```

### `optimization_directive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`optimization_hint`](#optimization_hint)
- emits: a typed shape (return_scalar)

```ebnf
optimization_directive := ("memoize" | "inline" | "fragment" | "skip" | "channel" | "pushMode" | "popMode" | "more" | "type") -> $1
```

### `optimization_parameters`

- live under: every profile (no `@profiles` gate)
- referenced by: [`optimization_hint`](#optimization_hint)
- emits: a typed shape (return_array)

```ebnf
optimization_parameters := optimization_parameter ("," optimization_parameter)* -> [$1, $2*]
```

### `optimization_parameter`

- live under: every profile (no `@profiles` gate)
- referenced by: [`optimization_parameters`](#optimization_parameters)
- emits: a typed shape (return_scalar)

```ebnf
optimization_parameter := (identifier_literal | quoted_string | numeric_literal) -> $1
```

### `error_production`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
error_production := "error" error_recovery_action? -> {type: "error_production", action: $2}
```

### `error_recovery_action`

- live under: every profile (no `@profiles` gate)
- referenced by: [`error_production`](#error_production)
- emits: a typed shape (return_scalar)

```ebnf
error_recovery_action := ":" (sync_to | skip_to | panic_mode) -> $1
```

### `sync_to`

- live under: every profile (no `@profiles` gate)
- referenced by: [`error_recovery_action`](#error_recovery_action)
- emits: a typed shape (return_object)

```ebnf
sync_to := "sync" rule_expression -> {type: "sync_to", target: $2}
```

### `skip_to`

- live under: every profile (no `@profiles` gate)
- referenced by: [`error_recovery_action`](#error_recovery_action)
- emits: a typed shape (return_object)

```ebnf
skip_to := "skip" rule_expression -> {type: "skip_to", target: $2}
```

### `panic_mode`

- live under: every profile (no `@profiles` gate)
- referenced by: [`error_recovery_action`](#error_recovery_action)
- emits: a typed shape (return_object)

```ebnf
panic_mode := "panic" -> {type: "panic_mode"}
```

### `semantic_annotation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`grammar_file`](#grammar_file), [`annotation_list`](#annotation_list), [`inline_semantic_annotation`](#inline_semantic_annotation)
- emits: a typed shape (return_object)

```ebnf
semantic_annotation := "@" annotation_key ":" annotation_payload -> {type: "semantic_annotation", name: $2, value: $4}
```

### `annotation_key`

- live under: every profile (no `@profiles` gate)
- referenced by: [`semantic_annotation`](#semantic_annotation)
- emits: a typed shape (return_object)

```ebnf
annotation_key := /([a-zA-Z_][a-zA-Z0-9_]*)/ -> {type: "annotation_key", name: $1}
```

### `annotation_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`semantic_annotation`](#semantic_annotation)
- emits: a typed shape (return_scalar)

```ebnf
annotation_payload := (braced_payload | line_payload) -> $1
```

### `braced_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`annotation_payload`](#annotation_payload), [`brace_body`](#brace_body)
- emits: a typed shape (return_object)

```ebnf
braced_payload := "{" brace_body "}" -> {type: "braced_payload", body: $2}
```

### `brace_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`braced_payload`](#braced_payload)
- emits: a typed shape (return_array)

```ebnf
brace_body := (braced_payload | brace_text)* -> [$1*]
```

### `brace_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`brace_body`](#brace_body)
- emits: a typed shape (return_scalar)

```ebnf
brace_text := /([^{}]+)/ -> $1
```

### `line_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`annotation_payload`](#annotation_payload)
- emits: a typed shape (return_object)

```ebnf
line_payload := /([^\r\n]*)/ -> {type: "line_payload", text: $1}
```

<!-- END DERIVED -->
