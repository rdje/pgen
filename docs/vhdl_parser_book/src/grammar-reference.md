# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/vhdl.ebnf`, the grammar this parser is generated from, so a downstream consumer
can see everything the parser offers: each rule, each profile-gated form and each typed AST shape. [Top-Level Rules](rules-top-level.md) is the curated companion: it groups the shapes a walker dispatches on and explains them. This page is exhaustive and explains nothing it cannot derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** by
`scripts/report_grammar_reference.sh vhdl --write` from the grammar's raw AST, which is what the code generator reads.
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

<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh vhdl --markdown -->

## At a glance

| fact | value |
|---|---|
| grammar file | [`grammars/vhdl.ebnf`](https://github.com/rdje/pgen/blob/main/grammars/vhdl.ebnf) |
| grammar bytes (sha256) — tier 1 compares this with the file | `5bd5a096926703ee6033b3cea352212860df38379e9c2ac06200cbcce998081b` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `b561581f0f37e70ecf138b4ebbee25162f8f4c803543f2c260c7d582e39e8031` |
| rules | 225 |
| first rule | [`vhdl_file`](#vhdl_file) |
| rules marked `@entry: true` | [`vhdl_file`](#vhdl_file) |
| `@default_profile` | `vhdl_1076_2019` |
| profiles a rule is gated to (`@profiles`) | `vhdl_1076_2019` |
| profile-gated rules | 1 |
| rules with a return annotation (`->`) | 117 |
| `->` annotations written in the grammar | 263: 249 `return_object`, 14 `return_array`, 0 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 106 |

## Profiles

A rule with no `@profiles` line is live under every profile. A gated rule is live only under the profiles it lists; under any other profile the parser behaves as if the rule did not exist.

| profile | gated rules that list it |
|---|---:|
| `vhdl_1076_2019` (the default) | 1 |

| gated rule | live only under |
|---|---|
| [`vhdl_file`](#vhdl_file) | `vhdl_1076_2019` |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `aggregate` | `kind` | [`target`](#target), [`primary`](#primary) |
| `alias` | `kind` | [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item) |
| `and` | `kind` | [`logical_operator`](#logical_operator) |
| `architecture` | `kind` | [`design_unit`](#design_unit) |
| `array` | `kind` | [`type_definition`](#type_definition) |
| `assert` | `kind` | [`concurrent_statement`](#concurrent_statement), [`sequential_statement`](#sequential_statement) |
| `association` | `kind` | [`actual_parameter_element`](#actual_parameter_element) |
| `attribute` | `kind` | [`discrete_range`](#discrete_range) |
| `attribute_name` | `kind` | [`primary`](#primary) |
| `based` | `kind` | [`literal`](#literal) |
| `binop_chain` | `type` | [`expression`](#expression), [`relation`](#relation), [`simple_expression`](#simple_expression), [`term`](#term), [`factor`](#factor) |
| `bit_string` | `kind` | [`literal`](#literal) |
| `block` | `kind` | [`concurrent_statement`](#concurrent_statement) |
| `buffer` | `kind` | [`signal_mode`](#signal_mode), [`view_mode`](#view_mode) |
| `case` | `kind` | [`sequential_statement`](#sequential_statement) |
| `character` | `kind` | [`aggregate_choice`](#aggregate_choice), [`literal`](#literal) |
| `component` | `kind` | [`entity_declarative_item`](#entity_declarative_item), [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`instantiated_unit`](#instantiated_unit) |
| `component_instantiation` | `kind` | [`concurrent_statement`](#concurrent_statement) |
| `concat` | `kind` | [`adding_operator`](#adding_operator) |
| `configuration` | `kind` | [`design_unit`](#design_unit), [`instantiated_unit`](#instantiated_unit) |
| `constant` | `kind` | [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item) |
| `context` | `kind` | [`design_unit`](#design_unit) |
| `context_reference` | `kind` | [`design_unit`](#design_unit), [`context_item`](#context_item) |
| `decimal` | `kind` | [`aggregate_choice`](#aggregate_choice), [`literal`](#literal) |
| `div` | `kind` | [`multiplying_operator`](#multiplying_operator) |
| `downto` | `kind` | [`range_expression`](#range_expression) |
| `elements` | `kind` | [`waveform`](#waveform) |
| `entity` | `kind` | [`design_unit`](#design_unit), [`instantiated_unit`](#instantiated_unit) |
| `enumeration` | `kind` | [`type_definition`](#type_definition) |
| `eq` | `kind` | [`relational_operator`](#relational_operator) |
| `exit` | `kind` | [`sequential_statement`](#sequential_statement) |
| `expression` | `kind` | [`actual_part`](#actual_part), [`choice`](#choice) |
| `file` | `kind` | [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item) |
| `for` | `kind` | [`configuration_item`](#configuration_item), [`generate_statement`](#generate_statement), [`loop_statement`](#loop_statement) |
| `function` | `kind` | [`subprogram_declaration`](#subprogram_declaration), [`subprogram_body`](#subprogram_body) |
| `function_call` | `kind` | [`primary`](#primary) |
| `ge` | `kind` | [`relational_operator`](#relational_operator) |
| `generate` | `kind` | [`concurrent_statement`](#concurrent_statement) |
| `generic` | `kind` | [`entity_declarative_item`](#entity_declarative_item) |
| `gt` | `kind` | [`relational_operator`](#relational_operator) |
| `if` | `kind` | [`generate_statement`](#generate_statement), [`sequential_statement`](#sequential_statement) |
| `in` | `kind` | [`signal_mode`](#signal_mode), [`view_mode`](#view_mode), [`parameter_mode`](#parameter_mode) |
| `index` | `kind` | [`constraint`](#constraint) |
| `infinite` | `kind` | [`loop_statement`](#loop_statement) |
| `inout` | `kind` | [`signal_mode`](#signal_mode), [`view_mode`](#view_mode), [`parameter_mode`](#parameter_mode) |
| `le` | `kind` | [`relational_operator`](#relational_operator) |
| `library` | `kind` | [`design_unit`](#design_unit), [`context_item`](#context_item) |
| `linkage` | `kind` | [`signal_mode`](#signal_mode), [`view_mode`](#view_mode) |
| `literal` | `kind` | [`primary`](#primary) |
| `loop` | `kind` | [`sequential_statement`](#sequential_statement) |
| `lt` | `kind` | [`relational_operator`](#relational_operator) |
| `minus` | `kind` | [`adding_operator`](#adding_operator) |
| `mod` | `kind` | [`multiplying_operator`](#multiplying_operator) |
| `mul` | `kind` | [`multiplying_operator`](#multiplying_operator) |
| `name` | `kind` | [`discrete_range`](#discrete_range), [`target`](#target), [`primary`](#primary), [`aggregate_choice`](#aggregate_choice) |
| `named` | `kind` | [`aggregate_element_association`](#aggregate_element_association) |
| `named_first` | `kind` | [`aggregate`](#aggregate) |
| `nand` | `kind` | [`logical_operator`](#logical_operator) |
| `ne` | `kind` | [`relational_operator`](#relational_operator) |
| `nor` | `kind` | [`logical_operator`](#logical_operator) |
| `not` | `kind` | [`primary`](#primary) |
| `null` | `kind` | [`sequential_statement`](#sequential_statement), [`waveform_element`](#waveform_element) |
| `open` | `kind` | [`actual_part`](#actual_part) |
| `or` | `kind` | [`logical_operator`](#logical_operator) |
| `others` | `kind` | [`choice`](#choice), [`aggregate_choice`](#aggregate_choice) |
| `out` | `kind` | [`signal_mode`](#signal_mode), [`view_mode`](#view_mode), [`parameter_mode`](#parameter_mode) |
| `package` | `kind` | [`design_unit`](#design_unit), [`generic_interface_element`](#generic_interface_element) |
| `package_body` | `kind` | [`design_unit`](#design_unit) |
| `package_instantiation` | `kind` | [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item) |
| `parens` | `kind` | [`primary`](#primary) |
| `physical` | `kind` | [`literal`](#literal) |
| `plus` | `kind` | [`adding_operator`](#adding_operator) |
| `port` | `kind` | [`entity_declarative_item`](#entity_declarative_item) |
| `positional` | `kind` | [`aggregate_element_association`](#aggregate_element_association) |
| `positional_first` | `kind` | [`aggregate`](#aggregate) |
| `procedure` | `kind` | [`subprogram_declaration`](#subprogram_declaration), [`subprogram_body`](#subprogram_body) |
| `procedure_call` | `kind` | [`sequential_statement`](#sequential_statement) |
| `process` | `kind` | [`concurrent_statement`](#concurrent_statement) |
| `range` | `kind` | [`constraint`](#constraint), [`discrete_range`](#discrete_range) |
| `range_expression` | `kind` | [`actual_parameter_element`](#actual_parameter_element) |
| `record` | `kind` | [`type_definition`](#type_definition) |
| `rem` | `kind` | [`multiplying_operator`](#multiplying_operator) |
| `report` | `kind` | [`sequential_statement`](#sequential_statement) |
| `return` | `kind` | [`sequential_statement`](#sequential_statement) |
| `semi` | `kind` | [`design_unit`](#design_unit), [`context_item`](#context_item), [`entity_declarative_item`](#entity_declarative_item), [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`configuration_item`](#configuration_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`concurrent_statement`](#concurrent_statement), [`process_declarative_item`](#process_declarative_item), [`sequential_statement`](#sequential_statement) |
| `signal` | `kind` | [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item) |
| `signal_assignment` | `kind` | [`concurrent_statement`](#concurrent_statement), [`sequential_statement`](#sequential_statement) |
| `string` | `kind` | [`aggregate_choice`](#aggregate_choice), [`literal`](#literal) |
| `subprogram_body` | `kind` | [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item) |
| `subprogram_declaration` | `kind` | [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item) |
| `subtype` | `kind` | [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item) |
| `subtype_box` | `kind` | [`discrete_range`](#discrete_range) |
| `subtype_range` | `kind` | [`discrete_range`](#discrete_range) |
| `to` | `kind` | [`range_expression`](#range_expression) |
| `type` | `kind` | [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item) |
| `unaffected` | `kind` | [`waveform`](#waveform) |
| `use` | `kind` | [`design_unit`](#design_unit), [`context_item`](#context_item), [`entity_declarative_item`](#entity_declarative_item), [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`configuration_item`](#configuration_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item) |
| `value` | `kind` | [`generic_interface_element`](#generic_interface_element), [`waveform_element`](#waveform_element) |
| `variable` | `kind` | [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item) |
| `variable_assignment` | `kind` | [`sequential_statement`](#sequential_statement) |
| `vhdl_file` | `type` | [`vhdl_file`](#vhdl_file) |
| `view` | `kind` | [`package_declarative_item`](#package_declarative_item) |
| `wait` | `kind` | [`sequential_statement`](#sequential_statement) |
| `while` | `kind` | [`loop_statement`](#loop_statement) |
| `xnor` | `kind` | [`logical_operator`](#logical_operator) |
| `xor` | `kind` | [`logical_operator`](#logical_operator) |

## Every rule, in grammar order

Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the grammar writes as several statements shows each statement, in order.

### `vhdl_file`

- live under: `vhdl_1076_2019` only
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
@default_profile: vhdl_1076_2019
@profiles: ["vhdl_1076_2019"]
@entry: true
vhdl_file := design_unit* -> {type: "vhdl_file", design_units: $1}
```

### `design_unit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`vhdl_file`](#vhdl_file)
- emits: a typed shape (return_object)

```ebnf
design_unit := library_clause -> {kind: "library",                   body: $1}
            | use_clause -> {kind: "use",                       body: $1}
            | context_reference_clause -> {kind: "context_reference",         body: $1}
            | entity_declaration -> {kind: "entity",                    body: $1}
            | architecture_body -> {kind: "architecture",              body: $1}
            | package_declaration -> {kind: "package",                   body: $1}
            | package_body -> {kind: "package_body",              body: $1}
            | configuration_declaration -> {kind: "configuration",             body: $1}
            | context_declaration -> {kind: "context",                   body: $1}
            | semi -> {kind: "semi"}
```

### `library_clause`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit), [`context_item`](#context_item)
- emits: a typed shape (return_array)

```ebnf
library_clause := kw_library identifier (comma identifier)* semi -> [$2, $3::2*]
```

### `use_clause`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit), [`context_item`](#context_item), [`entity_declarative_item`](#entity_declarative_item), [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`configuration_item`](#configuration_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item)
- emits: a typed shape (return_array)

```ebnf
use_clause := kw_use selected_name (comma selected_name)* semi -> [$2, $3::2*]
```

### `context_reference_clause`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit), [`context_item`](#context_item)
- emits: a typed shape (return_object)

```ebnf
context_reference_clause := kw_context selected_name semi -> {name: $2}
```

### `context_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit)
- emits: a typed shape (return_object)

```ebnf
context_declaration := kw_context identifier kw_is context_item* kw_end kw_context? identifier? semi -> {name: $2, items: $4, end_label: $7}
```

### `context_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`context_declaration`](#context_declaration)
- emits: a typed shape (return_object)

```ebnf
context_item := library_clause -> {kind: "library",            body: $1}
             | use_clause -> {kind: "use",                body: $1}
             | context_reference_clause -> {kind: "context_reference",  body: $1}
             | semi -> {kind: "semi"}
```

### `selected_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`use_clause`](#use_clause), [`context_reference_clause`](#context_reference_clause), [`package_generic_interface_element`](#package_generic_interface_element), [`package_instantiation_declaration`](#package_instantiation_declaration), [`view_declaration`](#view_declaration), [`alias_declaration`](#alias_declaration), [`configuration_item`](#configuration_item), [`subtype_indication`](#subtype_indication), [`discrete_range`](#discrete_range), [`target`](#target), [`instantiated_unit`](#instantiated_unit), [`sensitivity_list`](#sensitivity_list), [`procedure_call_statement`](#procedure_call_statement), [`primary`](#primary), [`attribute_name`](#attribute_name), [`aggregate_choice`](#aggregate_choice)
- emits: a typed shape (return_array)

```ebnf
selected_name := identifier (dot identifier)* -> [$1, $2::2*]
```

### `identifier_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_interface_element`](#generic_interface_element), [`port_interface_element`](#port_interface_element), [`parameter_interface_element`](#parameter_interface_element), [`signal_declaration`](#signal_declaration), [`constant_declaration`](#constant_declaration), [`variable_declaration`](#variable_declaration), [`file_declaration`](#file_declaration), [`record_element_declaration`](#record_element_declaration)
- emits: a typed shape (return_array)

```ebnf
identifier_list := identifier (comma identifier)* -> [$1, $2::2*]
```

### `entity_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit)
- emits: a typed shape (return_object)

```ebnf
entity_declaration := kw_entity identifier kw_is entity_declarative_item* kw_end kw_entity? identifier? semi -> {name: $2, items: $4, end_label: $7}
```

### `entity_declarative_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entity_declaration`](#entity_declaration)
- emits: a typed shape (return_object)

```ebnf
entity_declarative_item := generic_clause -> {kind: "generic",        body: $1}
                        | port_clause -> {kind: "port",           body: $1}
                        | component_declaration -> {kind: "component",      body: $1}
                        | use_clause -> {kind: "use",            body: $1}
                        | semi -> {kind: "semi"}
```

### `generic_clause`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entity_declarative_item`](#entity_declarative_item), [`package_header`](#package_header), [`component_declaration`](#component_declaration)
- emits: a typed shape (return_object)

```ebnf
generic_clause := kw_generic lparen generic_interface_list rparen semi -> {list: $3}
```

### `generic_interface_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_clause`](#generic_clause)
- emits: a typed shape (return_array)

```ebnf
generic_interface_list := generic_interface_element (semi generic_interface_element)* -> [$1, $2::2*]
```

### `generic_interface_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_interface_list`](#generic_interface_list)
- emits: a typed shape (return_object)

```ebnf
generic_interface_element := identifier_list colon subtype_indication (assign expression)? -> {kind: "value",   names: $1, subtype: $3, default: $4}
                          | package_generic_interface_element -> {kind: "package", body: $1}
```

### `package_generic_interface_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_interface_element`](#generic_interface_element)
- emits: a typed shape (return_object)

```ebnf
package_generic_interface_element := kw_package identifier kw_is kw_new selected_name generic_map_aspect? -> {name: $2, base: $5, map: $6}
```

### `generic_map_aspect`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_generic_interface_element`](#package_generic_interface_element), [`package_instantiation_declaration`](#package_instantiation_declaration), [`component_instantiation_statement`](#component_instantiation_statement)
- emits: a typed shape (return_object)

```ebnf
generic_map_aspect := kw_generic kw_map association_list -> {associations: $3}
```

### `port_clause`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entity_declarative_item`](#entity_declarative_item), [`component_declaration`](#component_declaration)
- emits: a typed shape (return_object)

```ebnf
port_clause := kw_port lparen port_interface_list rparen semi -> {list: $3}
```

### `port_interface_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_clause`](#port_clause)
- emits: a typed shape (return_array)

```ebnf
port_interface_list := port_interface_element (semi port_interface_element)* -> [$1, $2::2*]
```

### `port_interface_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_interface_list`](#port_interface_list)
- emits: a typed shape (return_object)

```ebnf
port_interface_element := identifier_list colon signal_mode subtype_indication (assign expression)? -> {names: $1, mode: $3, subtype: $4, default: $5}
```

### `signal_mode`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_interface_element`](#port_interface_element)
- emits: a typed shape (return_object)

```ebnf
signal_mode := kw_in -> {kind: "in"}
            | kw_out -> {kind: "out"}
            | kw_inout -> {kind: "inout"}
            | kw_buffer -> {kind: "buffer"}
            | kw_linkage -> {kind: "linkage"}
```

### `architecture_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit)
- emits: a typed shape (return_object)

```ebnf
architecture_body := kw_architecture identifier kw_of identifier kw_is architecture_declarative_item* kw_begin concurrent_statement* kw_end kw_architecture? identifier? semi -> {name: $2, entity_name: $4, items: $6, statements: $8, end_label: $11}
```

### `architecture_declarative_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_body`](#architecture_body), [`block_statement`](#block_statement)
- emits: a typed shape (return_object)

```ebnf
architecture_declarative_item := signal_declaration -> {kind: "signal",                   body: $1}
                              | constant_declaration -> {kind: "constant",                 body: $1}
                              | file_declaration -> {kind: "file",                     body: $1}
                              | type_declaration -> {kind: "type",                     body: $1}
                              | subtype_declaration -> {kind: "subtype",                  body: $1}
                              | component_declaration -> {kind: "component",                body: $1}
                              | subprogram_declaration -> {kind: "subprogram_declaration",   body: $1}
                              | subprogram_body -> {kind: "subprogram_body",          body: $1}
                              | package_instantiation_declaration -> {kind: "package_instantiation",    body: $1}
                              | alias_declaration -> {kind: "alias",                    body: $1}
                              | use_clause -> {kind: "use",                      body: $1}
                              | semi -> {kind: "semi"}
```

### `package_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit)
- emits: a typed shape (return_object)

```ebnf
package_declaration := kw_package identifier kw_is package_header? package_declarative_item* kw_end kw_package? identifier? semi -> {name: $2, header: $4, items: $5, end_label: $8}
```

### `package_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit)
- emits: a typed shape (return_object)

```ebnf
package_body := kw_package kw_body identifier kw_is package_body_declarative_item* kw_end kw_package? kw_body? identifier? semi -> {name: $3, items: $5, end_label: $9}
```

### `package_header`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_declaration`](#package_declaration)
- emits: a typed shape (return_object)

```ebnf
package_header := generic_clause -> {generic: $1}
```

### `package_declarative_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_declaration`](#package_declaration)
- emits: a typed shape (return_object)

```ebnf
package_declarative_item := subprogram_declaration -> {kind: "subprogram_declaration",  body: $1}
                         | subprogram_body -> {kind: "subprogram_body",         body: $1}
                         | type_declaration -> {kind: "type",                    body: $1}
                         | subtype_declaration -> {kind: "subtype",                 body: $1}
                         | constant_declaration -> {kind: "constant",                body: $1}
                         | signal_declaration -> {kind: "signal",                  body: $1}
                         | file_declaration -> {kind: "file",                    body: $1}
                         | component_declaration -> {kind: "component",               body: $1}
                         | package_instantiation_declaration -> {kind: "package_instantiation",   body: $1}
                         | view_declaration -> {kind: "view",                    body: $1}
                         | alias_declaration -> {kind: "alias",                   body: $1}
                         | use_clause -> {kind: "use",                     body: $1}
                         | semi -> {kind: "semi"}
```

### `package_body_declarative_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_body`](#package_body)
- emits: a typed shape (return_object)

```ebnf
package_body_declarative_item := subprogram_declaration -> {kind: "subprogram_declaration",  body: $1}
                              | subprogram_body -> {kind: "subprogram_body",         body: $1}
                              | constant_declaration -> {kind: "constant",                body: $1}
                              | signal_declaration -> {kind: "signal",                  body: $1}
                              | file_declaration -> {kind: "file",                    body: $1}
                              | alias_declaration -> {kind: "alias",                   body: $1}
                              | use_clause -> {kind: "use",                     body: $1}
                              | semi -> {kind: "semi"}
```

### `package_instantiation_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item)
- emits: a typed shape (return_object)

```ebnf
package_instantiation_declaration := kw_package identifier kw_is kw_new selected_name generic_map_aspect? semi -> {name: $2, base: $5, map: $6}
```

### `view_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_declarative_item`](#package_declarative_item)
- emits: a typed shape (return_object)

```ebnf
view_declaration := kw_view identifier kw_of selected_name kw_is view_element+ kw_end kw_view semi -> {name: $2, subtype: $4, elements: $6}
```

### `view_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`view_declaration`](#view_declaration)
- emits: a typed shape (return_object)

```ebnf
view_element := identifier colon view_mode semi -> {name: $1, mode: $3}
```

### `view_mode`

- live under: every profile (no `@profiles` gate)
- referenced by: [`view_element`](#view_element)
- emits: a typed shape (return_object)

```ebnf
view_mode := kw_in -> {kind: "in"}
          | kw_out -> {kind: "out"}
          | kw_inout -> {kind: "inout"}
          | kw_buffer -> {kind: "buffer"}
          | kw_linkage -> {kind: "linkage"}
```

### `alias_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item)
- emits: a typed shape (return_object)

```ebnf
alias_declaration := kw_alias identifier kw_is selected_name tick kw_converse semi -> {name: $2, target: $4}
```

### `configuration_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit)
- emits: a typed shape (return_object)

```ebnf
configuration_declaration := kw_configuration identifier kw_of identifier kw_is configuration_item* kw_end kw_configuration? identifier? semi -> {name: $2, entity_name: $4, items: $6, end_label: $9}
```

### `configuration_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`configuration_declaration`](#configuration_declaration)
- emits: a typed shape (return_object)

```ebnf
configuration_item := kw_for selected_name kw_end kw_for semi -> {kind: "for",  target: $2}
                   | use_clause -> {kind: "use",  body: $1}
                   | semi -> {kind: "semi"}
```

### `subprogram_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item)
- emits: a typed shape (return_object)

```ebnf
subprogram_declaration := procedure_specification semi -> {kind: "procedure", spec: $1}
                       | function_specification semi -> {kind: "function",  spec: $1}
```

### `subprogram_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item)
- emits: a typed shape (return_object)

```ebnf
subprogram_body := procedure_specification kw_is subprogram_declarative_item* kw_begin sequential_statement* kw_end kw_procedure identifier? semi -> {kind: "procedure", spec: $1, items: $3, statements: $5, end_label: $8}
                | function_specification kw_is subprogram_declarative_item* kw_begin sequential_statement* kw_end kw_function identifier? semi -> {kind: "function",  spec: $1, items: $3, statements: $5, end_label: $8}
```

### `procedure_specification`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subprogram_declaration`](#subprogram_declaration), [`subprogram_body`](#subprogram_body)
- emits: a typed shape (return_object)

```ebnf
procedure_specification := kw_procedure identifier parameter_list? -> {name: $2, parameters: $3}
```

### `function_specification`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subprogram_declaration`](#subprogram_declaration), [`subprogram_body`](#subprogram_body)
- emits: a typed shape (return_object)

```ebnf
function_specification := kw_impure? kw_function identifier parameter_list? kw_return subtype_indication -> {impure: $1, name: $3, parameters: $4, return_type: $6}
```

### `subprogram_declarative_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subprogram_body`](#subprogram_body)
- emits: a typed shape (return_object)

```ebnf
subprogram_declarative_item := variable_declaration -> {kind: "variable",                body: $1}
                            | file_declaration -> {kind: "file",                    body: $1}
                            | constant_declaration -> {kind: "constant",                body: $1}
                            | type_declaration -> {kind: "type",                    body: $1}
                            | subtype_declaration -> {kind: "subtype",                 body: $1}
                            | subprogram_declaration -> {kind: "subprogram_declaration",  body: $1}
                            | subprogram_body -> {kind: "subprogram_body",         body: $1}
                            | use_clause -> {kind: "use",                     body: $1}
                            | semi -> {kind: "semi"}
```

### `parameter_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`procedure_specification`](#procedure_specification), [`function_specification`](#function_specification)
- emits: a typed shape (return_array)

```ebnf
parameter_list := lparen parameter_interface_element (semi parameter_interface_element)* rparen -> [$2, $3::2*]
```

### `parameter_interface_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_list`](#parameter_list)
- emits: a typed shape (return_object)

```ebnf
parameter_interface_element := identifier_list colon parameter_mode? subtype_indication (assign expression)? -> {names: $1, mode: $3, subtype: $4, default: $5}
```

### `parameter_mode`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_interface_element`](#parameter_interface_element)
- emits: a typed shape (return_object)

```ebnf
parameter_mode := kw_in -> {kind: "in"}
               | kw_out -> {kind: "out"}
               | kw_inout -> {kind: "inout"}
```

### `signal_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item)
- emits: a typed shape (return_object)

```ebnf
signal_declaration := kw_signal identifier_list colon subtype_indication (assign expression)? semi -> {names: $2, subtype: $4, default: $5}
```

### `constant_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item)
- emits: a typed shape (return_object)

```ebnf
constant_declaration := kw_constant identifier_list colon subtype_indication assign expression semi -> {names: $2, subtype: $4, value: $6}
```

### `variable_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item)
- emits: a typed shape (return_object)

```ebnf
variable_declaration := kw_variable identifier_list colon subtype_indication (assign expression)? semi -> {names: $2, subtype: $4, default: $5}
```

### `file_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item)
- emits: a typed shape (return_object)

```ebnf
file_declaration := kw_file identifier_list colon subtype_indication (kw_open expression)? kw_is expression semi -> {names: $2, subtype: $4, open_mode: $5, filename: $7}
```

### `subtype_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item)
- emits: a typed shape (return_object)

```ebnf
subtype_declaration := kw_subtype identifier kw_is subtype_indication semi -> {name: $2, subtype: $4}
```

### `component_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entity_declarative_item`](#entity_declarative_item), [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item)
- emits: a typed shape (return_object)

```ebnf
component_declaration := kw_component identifier kw_is? generic_clause? port_clause? kw_end kw_component? identifier? semi -> {name: $2, generic: $4, port: $5, end_label: $8}
```

### `type_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_declarative_item`](#architecture_declarative_item), [`package_declarative_item`](#package_declarative_item), [`subprogram_declarative_item`](#subprogram_declarative_item), [`process_declarative_item`](#process_declarative_item)
- emits: a typed shape (return_object)

```ebnf
type_declaration := kw_type identifier kw_is type_definition semi -> {name: $2, definition: $4}
```

### `type_definition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`type_declaration`](#type_declaration)
- emits: a typed shape (return_object)

```ebnf
type_definition := enumeration_type_definition -> {kind: "enumeration", body: $1}
                | array_type_definition -> {kind: "array",       body: $1}
                | record_type_definition -> {kind: "record",      body: $1}
```

### `enumeration_type_definition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`type_definition`](#type_definition)
- emits: a typed shape (return_array)

```ebnf
enumeration_type_definition := lparen identifier (comma identifier)* rparen -> [$2, $3::2*]
```

### `array_type_definition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`type_definition`](#type_definition)
- emits: a typed shape (return_object)

```ebnf
array_type_definition := kw_array lparen discrete_range rparen kw_of subtype_indication -> {index_range: $3, element_subtype: $6}
```

### `record_type_definition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`type_definition`](#type_definition)
- emits: a typed shape (return_object)

```ebnf
record_type_definition := kw_record record_element_declaration+ kw_end kw_record -> {elements: $2}
```

### `record_element_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`record_type_definition`](#record_type_definition)
- emits: a typed shape (return_object)

```ebnf
record_element_declaration := identifier_list colon subtype_indication semi -> {names: $1, subtype: $3}
```

### `subtype_indication`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_interface_element`](#generic_interface_element), [`port_interface_element`](#port_interface_element), [`function_specification`](#function_specification), [`parameter_interface_element`](#parameter_interface_element), [`signal_declaration`](#signal_declaration), [`constant_declaration`](#constant_declaration), [`variable_declaration`](#variable_declaration), [`file_declaration`](#file_declaration), [`subtype_declaration`](#subtype_declaration), [`array_type_definition`](#array_type_definition), [`record_element_declaration`](#record_element_declaration), [`discrete_range`](#discrete_range)
- emits: a typed shape (return_object)

```ebnf
subtype_indication := selected_name constraint? -> {type_mark: $1, constraint: $2}
```

### `constraint`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subtype_indication`](#subtype_indication)
- emits: a typed shape (return_object)

```ebnf
constraint := range_constraint -> {kind: "range", body: $1}
           | index_constraint -> {kind: "index", body: $1}
```

### `range_constraint`

- live under: every profile (no `@profiles` gate)
- referenced by: [`constraint`](#constraint)
- emits: a typed shape (return_object)

```ebnf
range_constraint := kw_range range_expression -> {range: $2}
```

### `index_constraint`

- live under: every profile (no `@profiles` gate)
- referenced by: [`constraint`](#constraint)
- emits: a typed shape (return_array)

```ebnf
index_constraint := lparen discrete_range (comma discrete_range)* rparen -> [$2, $3::2*]
```

### `discrete_range`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_type_definition`](#array_type_definition), [`index_constraint`](#index_constraint), [`generate_statement`](#generate_statement), [`loop_statement`](#loop_statement)
- emits: a typed shape (return_object)

```ebnf
discrete_range := range_expression -> {kind: "range",        body: $1}
               | attribute_name -> {kind: "attribute",    body: $1}
               | selected_name -> {kind: "name",         body: $1}
               | subtype_indication kw_range range_expression -> {kind: "subtype_range", subtype: $1, range: $3}
               | subtype_indication kw_range box -> {kind: "subtype_box",   subtype: $1}
```

### `range_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`range_constraint`](#range_constraint), [`discrete_range`](#discrete_range), [`actual_parameter_element`](#actual_parameter_element)
- emits: a typed shape (return_object)

```ebnf
range_expression := expression kw_to expression -> {kind: "to",     low: $1, high: $3}
                 | expression kw_downto expression -> {kind: "downto", high: $1, low: $3}
```

### `concurrent_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_body`](#architecture_body), [`generate_statement`](#generate_statement), [`block_statement`](#block_statement)
- emits: a typed shape (return_object)

```ebnf
concurrent_statement := concurrent_signal_assignment_statement -> {kind: "signal_assignment",      body: $1}
                     | assert_statement -> {kind: "assert",                 body: $1}
                     | process_statement -> {kind: "process",                body: $1}
                     | component_instantiation_statement -> {kind: "component_instantiation", body: $1}
                     | generate_statement -> {kind: "generate",               body: $1}
                     | block_statement -> {kind: "block",                  body: $1}
                     | semi -> {kind: "semi"}
```

### `concurrent_signal_assignment_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`concurrent_statement`](#concurrent_statement)
- emits: a typed shape (return_object)

```ebnf
concurrent_signal_assignment_statement := target lte signal_assignment_rhs semi -> {target: $1, rhs: $3}
```

### `target`

- live under: every profile (no `@profiles` gate)
- referenced by: [`concurrent_signal_assignment_statement`](#concurrent_signal_assignment_statement), [`target`](#target), [`signal_assignment_statement`](#signal_assignment_statement), [`variable_assignment_statement`](#variable_assignment_statement)
- emits: a typed shape (return_object)

```ebnf
target := selected_name actual_parameter_part? -> {kind: "name",      name: $1, params: $2}
       | lparen target (comma target)+ rparen -> {kind: "aggregate", items: [$2, $3::2*]}
```

### `component_instantiation_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`concurrent_statement`](#concurrent_statement)
- emits: a typed shape (return_object)

```ebnf
component_instantiation_statement := identifier colon instantiated_unit generic_map_aspect? port_map_aspect? semi -> {label: $1, unit: $3, generic_map: $4, port_map: $5}
```

### `instantiated_unit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`component_instantiation_statement`](#component_instantiation_statement)
- emits: a typed shape (return_object)

```ebnf
instantiated_unit := selected_name -> {kind: "component",     name: $1}
                  | kw_entity selected_name -> {kind: "entity",        name: $2}
                  | kw_configuration selected_name -> {kind: "configuration", name: $2}
```

### `port_map_aspect`

- live under: every profile (no `@profiles` gate)
- referenced by: [`component_instantiation_statement`](#component_instantiation_statement)
- emits: a typed shape (return_object)

```ebnf
port_map_aspect := kw_port kw_map association_list -> {associations: $3}
```

### `association_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_map_aspect`](#generic_map_aspect), [`port_map_aspect`](#port_map_aspect)
- emits: a typed shape (return_array)

```ebnf
association_list := lparen association_element (comma association_element)* rparen -> [$2, $3::2*]
```

### `association_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`association_list`](#association_list), [`actual_parameter_element`](#actual_parameter_element)
- emits: a typed shape (return_object)

```ebnf
association_element := (identifier arrow)? actual_part -> {formal: $1, actual: $2}
```

### `actual_part`

- live under: every profile (no `@profiles` gate)
- referenced by: [`association_element`](#association_element)
- emits: a typed shape (return_object)

```ebnf
actual_part := expression -> {kind: "expression", body: $1}
            | kw_open -> {kind: "open"}
```

### `generate_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`concurrent_statement`](#concurrent_statement)
- emits: a typed shape (return_object)

```ebnf
generate_statement := (identifier colon)? kw_for identifier kw_in discrete_range kw_generate concurrent_statement* kw_end kw_generate semi -> {kind: "for", label: $1, var: $3, range: $5, statements: $7}
                   | (identifier colon)? kw_if expression kw_generate concurrent_statement* kw_end kw_generate semi -> {kind: "if",  label: $1, condition: $3, statements: $5}
```

### `block_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`concurrent_statement`](#concurrent_statement)
- emits: a typed shape (return_object)

```ebnf
block_statement := identifier colon kw_block (kw_is architecture_declarative_item*)? kw_begin concurrent_statement* kw_end kw_block identifier? semi -> {label: $1, items: $4, statements: $6, end_label: $9}
```

### `process_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`concurrent_statement`](#concurrent_statement)
- emits: a typed shape (return_object)

```ebnf
process_statement := process_label? kw_process sensitivity_clause? kw_is? process_declarative_item* kw_begin sequential_statement* kw_end kw_process identifier? semi -> {label: $1, sensitivity: $3, items: $5, statements: $7, end_label: $10}
```

### `process_label`

- live under: every profile (no `@profiles` gate)
- referenced by: [`process_statement`](#process_statement)
- emits: a typed shape (return_object)

```ebnf
process_label := identifier colon -> {name: $1}
```

### `sensitivity_clause`

- live under: every profile (no `@profiles` gate)
- referenced by: [`process_statement`](#process_statement)
- emits: a typed shape (return_object)

```ebnf
sensitivity_clause := lparen sensitivity_list rparen -> {list: $2}
```

### `sensitivity_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sensitivity_clause`](#sensitivity_clause), [`wait_sensitivity_clause`](#wait_sensitivity_clause)
- emits: a typed shape (return_array)

```ebnf
sensitivity_list := selected_name (comma selected_name)* -> [$1, $2::2*]
```

### `process_declarative_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`process_statement`](#process_statement)
- emits: a typed shape (return_object)

```ebnf
process_declarative_item := variable_declaration -> {kind: "variable",                body: $1}
                         | file_declaration -> {kind: "file",                    body: $1}
                         | constant_declaration -> {kind: "constant",                body: $1}
                         | type_declaration -> {kind: "type",                    body: $1}
                         | subtype_declaration -> {kind: "subtype",                 body: $1}
                         | subprogram_declaration -> {kind: "subprogram_declaration",  body: $1}
                         | subprogram_body -> {kind: "subprogram_body",         body: $1}
                         | use_clause -> {kind: "use",                     body: $1}
                         | semi -> {kind: "semi"}
```

### `sequential_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subprogram_body`](#subprogram_body), [`process_statement`](#process_statement), [`if_statement`](#if_statement), [`case_statement_alternative`](#case_statement_alternative), [`loop_statement`](#loop_statement)
- emits: a typed shape (return_object)

```ebnf
sequential_statement := signal_assignment_statement -> {kind: "signal_assignment",   body: $1}
                     | variable_assignment_statement -> {kind: "variable_assignment", body: $1}
                     | if_statement -> {kind: "if",                  body: $1}
                     | case_statement -> {kind: "case",                body: $1}
                     | loop_statement -> {kind: "loop",                body: $1}
                     | exit_statement -> {kind: "exit",                body: $1}
                     | wait_statement -> {kind: "wait",                body: $1}
                     | assert_statement -> {kind: "assert",              body: $1}
                     | report_statement -> {kind: "report",              body: $1}
                     | null_statement -> {kind: "null"}
                     | return_statement -> {kind: "return",              body: $1}
                     | procedure_call_statement -> {kind: "procedure_call",      body: $1}
                     | semi -> {kind: "semi"}
```

### `signal_assignment_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
signal_assignment_statement := target lte signal_assignment_rhs semi -> {target: $1, rhs: $3}
```

### `variable_assignment_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
variable_assignment_statement := target assign expression semi -> {target: $1, value: $3}
```

### `procedure_call_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
procedure_call_statement := selected_name actual_parameter_part? semi -> {name: $1, params: $2}
```

### `actual_parameter_part`

- live under: every profile (no `@profiles` gate)
- referenced by: [`target`](#target), [`procedure_call_statement`](#procedure_call_statement), [`primary`](#primary), [`attribute_name`](#attribute_name)
- emits: a typed shape (return_array)

```ebnf
actual_parameter_part := lparen actual_parameter_element (comma actual_parameter_element)* rparen -> [$2, $3::2*]
```

### `actual_parameter_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`actual_parameter_part`](#actual_parameter_part)
- emits: a typed shape (return_object)

```ebnf
actual_parameter_element := association_element -> {kind: "association",     body: $1}
                         | range_expression -> {kind: "range_expression", body: $1}
```

### `signal_assignment_rhs`

- live under: every profile (no `@profiles` gate)
- referenced by: [`concurrent_signal_assignment_statement`](#concurrent_signal_assignment_statement), [`signal_assignment_statement`](#signal_assignment_statement)
- emits: a typed shape (return_object)

```ebnf
signal_assignment_rhs := waveform (kw_when expression kw_else waveform (kw_when expression kw_else waveform)*)? -> {value: $1, conditional: $2}
```

### `waveform`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signal_assignment_rhs`](#signal_assignment_rhs)
- emits: a typed shape (return_object)

```ebnf
waveform := kw_unaffected -> {kind: "unaffected"}
         | waveform_element (comma waveform_element)* -> {kind: "elements", elements: [$1, $2::2*]}
```

### `waveform_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`waveform`](#waveform)
- emits: a typed shape (return_object)

```ebnf
waveform_element := kw_null (kw_after expression)? -> {kind: "null",  after: $2}
                 | expression (kw_after expression)? -> {kind: "value", value: $1, after: $2}
```

### `if_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
if_statement := kw_if expression kw_then sequential_statement* (kw_elsif expression kw_then sequential_statement*)* (kw_else sequential_statement*)? kw_end kw_if semi -> {condition: $2, then_body: $4, elsif_branches: $5, else_body: $6}
```

### `case_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
case_statement := kw_case expression kw_is case_statement_alternative+ kw_end kw_case semi -> {value: $2, alternatives: $4}
```

### `case_statement_alternative`

- live under: every profile (no `@profiles` gate)
- referenced by: [`case_statement`](#case_statement)
- emits: a typed shape (return_object)

```ebnf
case_statement_alternative := kw_when choices arrow sequential_statement* -> {choices: $2, body: $4}
```

### `choices`

- live under: every profile (no `@profiles` gate)
- referenced by: [`case_statement_alternative`](#case_statement_alternative)
- emits: a typed shape (return_array)

```ebnf
choices := choice (bar choice)* -> [$1, $2::2*]
```

### `choice`

- live under: every profile (no `@profiles` gate)
- referenced by: [`choices`](#choices)
- emits: a typed shape (return_object)

```ebnf
choice := expression -> {kind: "expression", body: $1}
       | kw_others -> {kind: "others"}
```

### `loop_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
loop_statement := kw_while expression kw_loop sequential_statement* kw_end kw_loop semi -> {kind: "while",   condition: $2, body: $4}
               | kw_for identifier kw_in discrete_range kw_loop sequential_statement* kw_end kw_loop semi -> {kind: "for",     var: $2, range: $4, body: $6}
               | kw_loop sequential_statement* kw_end kw_loop semi -> {kind: "infinite", body: $2}
```

### `exit_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
exit_statement := kw_exit (kw_when expression | identifier (kw_when expression)?)? semi -> {condition_or_label: $2}
```

### `wait_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
wait_statement := kw_wait wait_sensitivity_clause? condition_clause? timeout_clause? semi -> {sensitivity: $2, condition: $3, timeout: $4}
```

### `wait_sensitivity_clause`

- live under: every profile (no `@profiles` gate)
- referenced by: [`wait_statement`](#wait_statement)
- emits: a typed shape (return_object)

```ebnf
wait_sensitivity_clause := kw_on sensitivity_list -> {list: $2}
```

### `condition_clause`

- live under: every profile (no `@profiles` gate)
- referenced by: [`wait_statement`](#wait_statement)
- emits: a typed shape (return_object)

```ebnf
condition_clause := kw_until expression -> {condition: $2}
```

### `timeout_clause`

- live under: every profile (no `@profiles` gate)
- referenced by: [`wait_statement`](#wait_statement)
- emits: a typed shape (return_object)

```ebnf
timeout_clause := kw_for expression -> {timeout: $2}
```

### `assert_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`concurrent_statement`](#concurrent_statement), [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
assert_statement := kw_assert expression (kw_report expression)? (kw_severity expression)? semi -> {condition: $2, report: $3, severity: $4}
```

### `report_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
report_statement := kw_report expression (kw_severity expression)? semi -> {message: $2, severity: $3}
```

### `null_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
null_statement := kw_null semi
```

### `return_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`sequential_statement`](#sequential_statement)
- emits: a typed shape (return_object)

```ebnf
return_statement := kw_return expression? semi -> {value: $2}
```

### `expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_interface_element`](#generic_interface_element), [`port_interface_element`](#port_interface_element), [`parameter_interface_element`](#parameter_interface_element), [`signal_declaration`](#signal_declaration), [`constant_declaration`](#constant_declaration), [`variable_declaration`](#variable_declaration), [`file_declaration`](#file_declaration), [`range_expression`](#range_expression), [`actual_part`](#actual_part), [`generate_statement`](#generate_statement), [`variable_assignment_statement`](#variable_assignment_statement), [`signal_assignment_rhs`](#signal_assignment_rhs), [`waveform_element`](#waveform_element), [`if_statement`](#if_statement), [`case_statement`](#case_statement), [`choice`](#choice), [`loop_statement`](#loop_statement), [`exit_statement`](#exit_statement), [`condition_clause`](#condition_clause), [`timeout_clause`](#timeout_clause), [`assert_statement`](#assert_statement), [`report_statement`](#report_statement), [`return_statement`](#return_statement), [`primary`](#primary), [`aggregate`](#aggregate), … and 1 more
- emits: a typed shape (return_object)

```ebnf
expression := relation (logical_operator relation)* -> {type: "binop_chain", level: "logical",      lhs: $1, rest: $2}
```

### `relation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression`](#expression)
- emits: a typed shape (return_object)

```ebnf
relation := simple_expression (relational_operator simple_expression)? -> {type: "binop_chain", level: "relational",   lhs: $1, rest: $2}
```

### `simple_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relation`](#relation)
- emits: a typed shape (return_object)

```ebnf
simple_expression := (plus | minus)? term (adding_operator term)* -> {type: "binop_chain", level: "additive",     sign: $1, lhs: $2, rest: $3}
```

### `term`

- live under: every profile (no `@profiles` gate)
- referenced by: [`simple_expression`](#simple_expression)
- emits: a typed shape (return_object)

```ebnf
term := factor (multiplying_operator factor)* -> {type: "binop_chain", level: "multiplicative", lhs: $1, rest: $2}
```

### `factor`

- live under: every profile (no `@profiles` gate)
- referenced by: [`term`](#term)
- emits: a typed shape (return_object)

```ebnf
factor := primary (power primary)? -> {type: "binop_chain", level: "power",        lhs: $1, rest: $2}
```

### `primary`

- live under: every profile (no `@profiles` gate)
- referenced by: [`factor`](#factor), [`primary`](#primary)
- emits: a typed shape (return_object)

```ebnf
primary := literal -> {kind: "literal",        body: $1}
        | aggregate -> {kind: "aggregate",      body: $1}
        | attribute_name -> {kind: "attribute_name", body: $1}
        | selected_name actual_parameter_part? -> {kind: "function_call",  name: $1, params: $2}
        | selected_name -> {kind: "name",           body: $1}
        | lparen expression rparen -> {kind: "parens",         expr: $2}
        | kw_not primary -> {kind: "not",            expr: $2}
```

### `attribute_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`discrete_range`](#discrete_range), [`primary`](#primary)
- emits: a typed shape (return_object)

```ebnf
attribute_name := selected_name actual_parameter_part? tick identifier actual_parameter_part? -> {prefix: $1, prefix_params: $2, attribute: $4, attribute_params: $5}
```

### `aggregate`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary`](#primary)
- emits: a typed shape (return_object)

```ebnf
aggregate := lparen aggregate_choice_list arrow expression (comma aggregate_element_association)* rparen -> {kind: "named_first",       first_choices: $2, first_value: $4, rest: [$5::2*]}
          | lparen expression comma aggregate_element_association (comma aggregate_element_association)* rparen -> {kind: "positional_first",  first_value: $2, second: $4, rest: [$5::2*]}
```

### `aggregate_element_association`

- live under: every profile (no `@profiles` gate)
- referenced by: [`aggregate`](#aggregate)
- emits: a typed shape (return_object)

```ebnf
aggregate_element_association := aggregate_choice_list arrow expression -> {kind: "named",      choices: $1, value: $3}
                              | expression -> {kind: "positional", value: $1}
```

### `aggregate_choice_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`aggregate`](#aggregate), [`aggregate_element_association`](#aggregate_element_association)
- emits: a typed shape (return_array)

```ebnf
aggregate_choice_list := aggregate_choice (bar aggregate_choice)* -> [$1, $2::2*]
```

### `aggregate_choice`

- live under: every profile (no `@profiles` gate)
- referenced by: [`aggregate_choice_list`](#aggregate_choice_list)
- emits: a typed shape (return_object)

```ebnf
aggregate_choice := kw_others -> {kind: "others"}
                 | selected_name -> {kind: "name",       body: $1}
                 | decimal_literal -> {kind: "decimal",    body: $1}
                 | character_literal -> {kind: "character",  body: $1}
                 | string_literal -> {kind: "string",     body: $1}
```

### `logical_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`expression`](#expression)
- emits: a typed shape (return_object)

```ebnf
logical_operator := kw_and -> {kind: "and"}
                 | kw_or -> {kind: "or"}
                 | kw_xor -> {kind: "xor"}
                 | kw_nand -> {kind: "nand"}
                 | kw_nor -> {kind: "nor"}
                 | kw_xnor -> {kind: "xnor"}
```

### `relational_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relation`](#relation)
- emits: a typed shape (return_object)

```ebnf
relational_operator := equal -> {kind: "eq"}
                    | slash_equal -> {kind: "ne"}
                    | lt -> {kind: "lt"}
                    | lteq -> {kind: "le"}
                    | gt -> {kind: "gt"}
                    | gteq -> {kind: "ge"}
```

### `adding_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`simple_expression`](#simple_expression)
- emits: a typed shape (return_object)

```ebnf
adding_operator := plus -> {kind: "plus"}
                | minus -> {kind: "minus"}
                | ampersand -> {kind: "concat"}
```

### `multiplying_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`term`](#term)
- emits: a typed shape (return_object)

```ebnf
multiplying_operator := star -> {kind: "mul"}
                     | slash -> {kind: "div"}
                     | kw_mod -> {kind: "mod"}
                     | kw_rem -> {kind: "rem"}
```

### `literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary`](#primary)
- emits: a typed shape (return_object)

```ebnf
literal := physical_literal -> {kind: "physical",     body: $1}
        | decimal_literal -> {kind: "decimal",      body: $1}
        | based_literal -> {kind: "based",        body: $1}
        | bit_string_literal -> {kind: "bit_string",   body: $1}
        | string_literal -> {kind: "string",       body: $1}
        | character_literal -> {kind: "character",    body: $1}
```

### `physical_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: the default envelope (no `->` annotation)

```ebnf
physical_literal := trivia /[0-9][0-9_]*(?:\.[0-9][0-9_]*)?[ \t\r\n]+(?:fs|ps|ns|us|ms|sec|min|hr)\b/
```

### `decimal_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`aggregate_choice`](#aggregate_choice), [`literal`](#literal)
- emits: a typed shape (return_object)

```ebnf
decimal_literal := unsigned_number -> {value: $1}
```

### `based_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: a typed shape (return_object)

```ebnf
based_literal := unsigned_number hash based_value hash -> {base: $1, value: $3}
```

### `based_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`based_literal`](#based_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
based_value := /[0-9A-Fa-f_]+/
```

### `bit_string_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: the default envelope (no `->` annotation)

```ebnf
bit_string_literal := trivia /[0-9]*[bBoOxX]"[0-9A-Fa-f_xXzZ]+"/
```

### `identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`library_clause`](#library_clause), [`context_declaration`](#context_declaration), [`selected_name`](#selected_name), [`identifier_list`](#identifier_list), [`entity_declaration`](#entity_declaration), [`package_generic_interface_element`](#package_generic_interface_element), [`architecture_body`](#architecture_body), [`package_declaration`](#package_declaration), [`package_body`](#package_body), [`package_instantiation_declaration`](#package_instantiation_declaration), [`view_declaration`](#view_declaration), [`view_element`](#view_element), [`alias_declaration`](#alias_declaration), [`configuration_declaration`](#configuration_declaration), [`subprogram_body`](#subprogram_body), [`procedure_specification`](#procedure_specification), [`function_specification`](#function_specification), [`subtype_declaration`](#subtype_declaration), [`component_declaration`](#component_declaration), [`type_declaration`](#type_declaration), [`enumeration_type_definition`](#enumeration_type_definition), [`component_instantiation_statement`](#component_instantiation_statement), [`association_element`](#association_element), [`generate_statement`](#generate_statement), [`block_statement`](#block_statement), … and 5 more
- emits: the default envelope (no `->` annotation)

```ebnf
identifier := trivia /[A-Za-z][A-Za-z0-9_]*/
```

### `unsigned_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`decimal_literal`](#decimal_literal), [`based_literal`](#based_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
unsigned_number := trivia /[0-9]+/
```

### `string_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`aggregate_choice`](#aggregate_choice), [`literal`](#literal)
- emits: the default envelope (no `->` annotation)

```ebnf
string_literal := trivia /"(?:[^"\\]|\\.)*"/
```

### `character_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`aggregate_choice`](#aggregate_choice), [`literal`](#literal)
- emits: the default envelope (no `->` annotation)

```ebnf
character_literal := trivia /'(?:[^'\\]|\\.)'/
```

### `trivia`

- live under: every profile (no `@profiles` gate)
- referenced by: [`physical_literal`](#physical_literal), [`bit_string_literal`](#bit_string_literal), [`identifier`](#identifier), [`unsigned_number`](#unsigned_number), [`string_literal`](#string_literal), [`character_literal`](#character_literal), [`semi`](#semi), [`comma`](#comma), [`colon`](#colon), [`dot`](#dot), [`bar`](#bar), [`lparen`](#lparen), [`rparen`](#rparen), [`box`](#box), [`tick`](#tick), [`arrow`](#arrow), [`assign`](#assign), [`lte`](#lte), [`plus`](#plus), [`minus`](#minus), [`star`](#star), [`slash`](#slash), [`ampersand`](#ampersand), [`power`](#power), [`equal`](#equal), … and 79 more
- emits: the default envelope (no `->` annotation)

```ebnf
trivia := (line_comment)*
```

### `line_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`trivia`](#trivia)
- emits: the default envelope (no `->` annotation)

```ebnf
line_comment := /--[^\n]*(\n|$)/
```

### `semi`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_unit`](#design_unit), [`library_clause`](#library_clause), [`use_clause`](#use_clause), [`context_reference_clause`](#context_reference_clause), [`context_declaration`](#context_declaration), [`context_item`](#context_item), [`entity_declaration`](#entity_declaration), [`entity_declarative_item`](#entity_declarative_item), [`generic_clause`](#generic_clause), [`generic_interface_list`](#generic_interface_list), [`port_clause`](#port_clause), [`port_interface_list`](#port_interface_list), [`architecture_body`](#architecture_body), [`architecture_declarative_item`](#architecture_declarative_item), [`package_declaration`](#package_declaration), [`package_body`](#package_body), [`package_declarative_item`](#package_declarative_item), [`package_body_declarative_item`](#package_body_declarative_item), [`package_instantiation_declaration`](#package_instantiation_declaration), [`view_declaration`](#view_declaration), [`view_element`](#view_element), [`alias_declaration`](#alias_declaration), [`configuration_declaration`](#configuration_declaration), [`configuration_item`](#configuration_item), [`subprogram_declaration`](#subprogram_declaration), … and 31 more
- emits: the default envelope (no `->` annotation)

```ebnf
semi := trivia /;/
```

### `comma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`library_clause`](#library_clause), [`use_clause`](#use_clause), [`identifier_list`](#identifier_list), [`enumeration_type_definition`](#enumeration_type_definition), [`index_constraint`](#index_constraint), [`target`](#target), [`association_list`](#association_list), [`sensitivity_list`](#sensitivity_list), [`actual_parameter_part`](#actual_parameter_part), [`waveform`](#waveform), [`aggregate`](#aggregate)
- emits: the default envelope (no `->` annotation)

```ebnf
comma := trivia /,/
```

### `colon`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_interface_element`](#generic_interface_element), [`port_interface_element`](#port_interface_element), [`view_element`](#view_element), [`parameter_interface_element`](#parameter_interface_element), [`signal_declaration`](#signal_declaration), [`constant_declaration`](#constant_declaration), [`variable_declaration`](#variable_declaration), [`file_declaration`](#file_declaration), [`record_element_declaration`](#record_element_declaration), [`component_instantiation_statement`](#component_instantiation_statement), [`generate_statement`](#generate_statement), [`block_statement`](#block_statement), [`process_label`](#process_label)
- emits: the default envelope (no `->` annotation)

```ebnf
colon := trivia /:/
```

### `dot`

- live under: every profile (no `@profiles` gate)
- referenced by: [`selected_name`](#selected_name)
- emits: the default envelope (no `->` annotation)

```ebnf
dot := trivia /\./
```

### `bar`

- live under: every profile (no `@profiles` gate)
- referenced by: [`choices`](#choices), [`aggregate_choice_list`](#aggregate_choice_list)
- emits: the default envelope (no `->` annotation)

```ebnf
bar := trivia /\|/
```

### `lparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_clause`](#generic_clause), [`port_clause`](#port_clause), [`parameter_list`](#parameter_list), [`enumeration_type_definition`](#enumeration_type_definition), [`array_type_definition`](#array_type_definition), [`index_constraint`](#index_constraint), [`target`](#target), [`association_list`](#association_list), [`sensitivity_clause`](#sensitivity_clause), [`actual_parameter_part`](#actual_parameter_part), [`primary`](#primary), [`aggregate`](#aggregate)
- emits: the default envelope (no `->` annotation)

```ebnf
lparen := trivia /\(/
```

### `rparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_clause`](#generic_clause), [`port_clause`](#port_clause), [`parameter_list`](#parameter_list), [`enumeration_type_definition`](#enumeration_type_definition), [`array_type_definition`](#array_type_definition), [`index_constraint`](#index_constraint), [`target`](#target), [`association_list`](#association_list), [`sensitivity_clause`](#sensitivity_clause), [`actual_parameter_part`](#actual_parameter_part), [`primary`](#primary), [`aggregate`](#aggregate)
- emits: the default envelope (no `->` annotation)

```ebnf
rparen := trivia /\)/
```

### `box`

- live under: every profile (no `@profiles` gate)
- referenced by: [`discrete_range`](#discrete_range)
- emits: the default envelope (no `->` annotation)

```ebnf
box := trivia /<>/
```

### `tick`

- live under: every profile (no `@profiles` gate)
- referenced by: [`alias_declaration`](#alias_declaration), [`attribute_name`](#attribute_name)
- emits: the default envelope (no `->` annotation)

```ebnf
tick := trivia /'/
```

### `arrow`

- live under: every profile (no `@profiles` gate)
- referenced by: [`association_element`](#association_element), [`case_statement_alternative`](#case_statement_alternative), [`aggregate`](#aggregate), [`aggregate_element_association`](#aggregate_element_association)
- emits: the default envelope (no `->` annotation)

```ebnf
arrow := trivia /=>/
```

### `assign`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_interface_element`](#generic_interface_element), [`port_interface_element`](#port_interface_element), [`parameter_interface_element`](#parameter_interface_element), [`signal_declaration`](#signal_declaration), [`constant_declaration`](#constant_declaration), [`variable_declaration`](#variable_declaration), [`variable_assignment_statement`](#variable_assignment_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
assign := trivia /:=/
```

### `lte`

- live under: every profile (no `@profiles` gate)
- referenced by: [`concurrent_signal_assignment_statement`](#concurrent_signal_assignment_statement), [`signal_assignment_statement`](#signal_assignment_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
lte := trivia /<=/
```

### `plus`

- live under: every profile (no `@profiles` gate)
- referenced by: [`simple_expression`](#simple_expression), [`adding_operator`](#adding_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
plus := trivia /\+/
```

### `minus`

- live under: every profile (no `@profiles` gate)
- referenced by: [`simple_expression`](#simple_expression), [`adding_operator`](#adding_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
minus := trivia /-/
```

### `star`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplying_operator`](#multiplying_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
star := trivia /\*/
```

### `slash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplying_operator`](#multiplying_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
slash := trivia /\//
```

### `ampersand`

- live under: every profile (no `@profiles` gate)
- referenced by: [`adding_operator`](#adding_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
ampersand := trivia /&/
```

### `power`

- live under: every profile (no `@profiles` gate)
- referenced by: [`factor`](#factor)
- emits: the default envelope (no `->` annotation)

```ebnf
power := trivia /\*\*/
```

### `equal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_operator`](#relational_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
equal := trivia /=/
```

### `slash_equal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_operator`](#relational_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
slash_equal := trivia /\/=/
```

### `lt`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_operator`](#relational_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
lt := trivia /</
```

### `lteq`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_operator`](#relational_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
lteq := trivia /<=/
```

### `gt`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_operator`](#relational_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
gt := trivia />/
```

### `gteq`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_operator`](#relational_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
gteq := trivia />=/
```

### `hash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`based_literal`](#based_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
hash := trivia /#/
```

### `kw_library`

- live under: every profile (no `@profiles` gate)
- referenced by: [`library_clause`](#library_clause)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_library := trivia /(?i:library)\b/
```

### `kw_use`

- live under: every profile (no `@profiles` gate)
- referenced by: [`use_clause`](#use_clause)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_use := trivia /(?i:use)\b/
```

### `kw_context`

- live under: every profile (no `@profiles` gate)
- referenced by: [`context_reference_clause`](#context_reference_clause), [`context_declaration`](#context_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_context := trivia /(?i:context)\b/
```

### `kw_entity`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entity_declaration`](#entity_declaration), [`instantiated_unit`](#instantiated_unit)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_entity := trivia /(?i:entity)\b/
```

### `kw_architecture`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_body`](#architecture_body)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_architecture := trivia /(?i:architecture)\b/
```

### `kw_configuration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`configuration_declaration`](#configuration_declaration), [`instantiated_unit`](#instantiated_unit)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_configuration := trivia /(?i:configuration)\b/
```

### `kw_package`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_generic_interface_element`](#package_generic_interface_element), [`package_declaration`](#package_declaration), [`package_body`](#package_body), [`package_instantiation_declaration`](#package_instantiation_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_package := trivia /(?i:package)\b/
```

### `kw_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_body`](#package_body)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_body := trivia /(?i:body)\b/
```

### `kw_component`

- live under: every profile (no `@profiles` gate)
- referenced by: [`component_declaration`](#component_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_component := trivia /(?i:component)\b/
```

### `kw_view`

- live under: every profile (no `@profiles` gate)
- referenced by: [`view_declaration`](#view_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_view := trivia /(?i:view)\b/
```

### `kw_alias`

- live under: every profile (no `@profiles` gate)
- referenced by: [`alias_declaration`](#alias_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_alias := trivia /(?i:alias)\b/
```

### `kw_converse`

- live under: every profile (no `@profiles` gate)
- referenced by: [`alias_declaration`](#alias_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_converse := trivia /(?i:converse)\b/
```

### `kw_procedure`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subprogram_body`](#subprogram_body), [`procedure_specification`](#procedure_specification)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_procedure := trivia /(?i:procedure)\b/
```

### `kw_function`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subprogram_body`](#subprogram_body), [`function_specification`](#function_specification)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_function := trivia /(?i:function)\b/
```

### `kw_impure`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_specification`](#function_specification)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_impure := trivia /(?i:impure)\b/
```

### `kw_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`function_specification`](#function_specification), [`return_statement`](#return_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_return := trivia /(?i:return)\b/
```

### `kw_is`

- live under: every profile (no `@profiles` gate)
- referenced by: [`context_declaration`](#context_declaration), [`entity_declaration`](#entity_declaration), [`package_generic_interface_element`](#package_generic_interface_element), [`architecture_body`](#architecture_body), [`package_declaration`](#package_declaration), [`package_body`](#package_body), [`package_instantiation_declaration`](#package_instantiation_declaration), [`view_declaration`](#view_declaration), [`alias_declaration`](#alias_declaration), [`configuration_declaration`](#configuration_declaration), [`subprogram_body`](#subprogram_body), [`file_declaration`](#file_declaration), [`subtype_declaration`](#subtype_declaration), [`component_declaration`](#component_declaration), [`type_declaration`](#type_declaration), [`block_statement`](#block_statement), [`process_statement`](#process_statement), [`case_statement`](#case_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_is := trivia /(?i:is)\b/
```

### `kw_begin`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_body`](#architecture_body), [`subprogram_body`](#subprogram_body), [`block_statement`](#block_statement), [`process_statement`](#process_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_begin := trivia /(?i:begin)\b/
```

### `kw_end`

- live under: every profile (no `@profiles` gate)
- referenced by: [`context_declaration`](#context_declaration), [`entity_declaration`](#entity_declaration), [`architecture_body`](#architecture_body), [`package_declaration`](#package_declaration), [`package_body`](#package_body), [`view_declaration`](#view_declaration), [`configuration_declaration`](#configuration_declaration), [`configuration_item`](#configuration_item), [`subprogram_body`](#subprogram_body), [`component_declaration`](#component_declaration), [`record_type_definition`](#record_type_definition), [`generate_statement`](#generate_statement), [`block_statement`](#block_statement), [`process_statement`](#process_statement), [`if_statement`](#if_statement), [`case_statement`](#case_statement), [`loop_statement`](#loop_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_end := trivia /(?i:end)\b/
```

### `kw_variable`

- live under: every profile (no `@profiles` gate)
- referenced by: [`variable_declaration`](#variable_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_variable := trivia /(?i:variable)\b/
```

### `kw_file`

- live under: every profile (no `@profiles` gate)
- referenced by: [`file_declaration`](#file_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_file := trivia /(?i:file)\b/
```

### `kw_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`file_declaration`](#file_declaration), [`actual_part`](#actual_part)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_open := trivia /(?i:open)\b/
```

### `kw_generic`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_clause`](#generic_clause), [`generic_map_aspect`](#generic_map_aspect)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_generic := trivia /(?i:generic)\b/
```

### `kw_port`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_clause`](#port_clause), [`port_map_aspect`](#port_map_aspect)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_port := trivia /(?i:port)\b/
```

### `kw_map`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generic_map_aspect`](#generic_map_aspect), [`port_map_aspect`](#port_map_aspect)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_map := trivia /(?i:map)\b/
```

### `kw_signal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signal_declaration`](#signal_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_signal := trivia /(?i:signal)\b/
```

### `kw_constant`

- live under: every profile (no `@profiles` gate)
- referenced by: [`constant_declaration`](#constant_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_constant := trivia /(?i:constant)\b/
```

### `kw_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`type_declaration`](#type_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_type := trivia /(?i:type)\b/
```

### `kw_subtype`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subtype_declaration`](#subtype_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_subtype := trivia /(?i:subtype)\b/
```

### `kw_array`

- live under: every profile (no `@profiles` gate)
- referenced by: [`array_type_definition`](#array_type_definition)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_array := trivia /(?i:array)\b/
```

### `kw_record`

- live under: every profile (no `@profiles` gate)
- referenced by: [`record_type_definition`](#record_type_definition)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_record := trivia /(?i:record)\b/
```

### `kw_of`

- live under: every profile (no `@profiles` gate)
- referenced by: [`architecture_body`](#architecture_body), [`view_declaration`](#view_declaration), [`configuration_declaration`](#configuration_declaration), [`array_type_definition`](#array_type_definition)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_of := trivia /(?i:of)\b/
```

### `kw_range`

- live under: every profile (no `@profiles` gate)
- referenced by: [`range_constraint`](#range_constraint), [`discrete_range`](#discrete_range)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_range := trivia /(?i:range)\b/
```

### `kw_to`

- live under: every profile (no `@profiles` gate)
- referenced by: [`range_expression`](#range_expression)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_to := trivia /(?i:to)\b/
```

### `kw_downto`

- live under: every profile (no `@profiles` gate)
- referenced by: [`range_expression`](#range_expression)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_downto := trivia /(?i:downto)\b/
```

### `kw_block`

- live under: every profile (no `@profiles` gate)
- referenced by: [`block_statement`](#block_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_block := trivia /(?i:block)\b/
```

### `kw_process`

- live under: every profile (no `@profiles` gate)
- referenced by: [`process_statement`](#process_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_process := trivia /(?i:process)\b/
```

### `kw_loop`

- live under: every profile (no `@profiles` gate)
- referenced by: [`loop_statement`](#loop_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_loop := trivia /(?i:loop)\b/
```

### `kw_generate`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_statement`](#generate_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_generate := trivia /(?i:generate)\b/
```

### `kw_new`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_generic_interface_element`](#package_generic_interface_element), [`package_instantiation_declaration`](#package_instantiation_declaration)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_new := trivia /(?i:new)\b/
```

### `kw_if`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_statement`](#generate_statement), [`if_statement`](#if_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_if := trivia /(?i:if)\b/
```

### `kw_then`

- live under: every profile (no `@profiles` gate)
- referenced by: [`if_statement`](#if_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_then := trivia /(?i:then)\b/
```

### `kw_elsif`

- live under: every profile (no `@profiles` gate)
- referenced by: [`if_statement`](#if_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_elsif := trivia /(?i:elsif)\b/
```

### `kw_else`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signal_assignment_rhs`](#signal_assignment_rhs), [`if_statement`](#if_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_else := trivia /(?i:else)\b/
```

### `kw_case`

- live under: every profile (no `@profiles` gate)
- referenced by: [`case_statement`](#case_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_case := trivia /(?i:case)\b/
```

### `kw_when`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signal_assignment_rhs`](#signal_assignment_rhs), [`case_statement_alternative`](#case_statement_alternative), [`exit_statement`](#exit_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_when := trivia /(?i:when)\b/
```

### `kw_for`

- live under: every profile (no `@profiles` gate)
- referenced by: [`configuration_item`](#configuration_item), [`generate_statement`](#generate_statement), [`loop_statement`](#loop_statement), [`timeout_clause`](#timeout_clause)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_for := trivia /(?i:for)\b/
```

### `kw_while`

- live under: every profile (no `@profiles` gate)
- referenced by: [`loop_statement`](#loop_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_while := trivia /(?i:while)\b/
```

### `kw_exit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`exit_statement`](#exit_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_exit := trivia /(?i:exit)\b/
```

### `kw_wait`

- live under: every profile (no `@profiles` gate)
- referenced by: [`wait_statement`](#wait_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_wait := trivia /(?i:wait)\b/
```

### `kw_on`

- live under: every profile (no `@profiles` gate)
- referenced by: [`wait_sensitivity_clause`](#wait_sensitivity_clause)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_on := trivia /(?i:on)\b/
```

### `kw_until`

- live under: every profile (no `@profiles` gate)
- referenced by: [`condition_clause`](#condition_clause)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_until := trivia /(?i:until)\b/
```

### `kw_after`

- live under: every profile (no `@profiles` gate)
- referenced by: [`waveform_element`](#waveform_element)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_after := trivia /(?i:after)\b/
```

### `kw_unaffected`

- live under: every profile (no `@profiles` gate)
- referenced by: [`waveform`](#waveform)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_unaffected := trivia /(?i:unaffected)\b/
```

### `kw_assert`

- live under: every profile (no `@profiles` gate)
- referenced by: [`assert_statement`](#assert_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_assert := trivia /(?i:assert)\b/
```

### `kw_report`

- live under: every profile (no `@profiles` gate)
- referenced by: [`assert_statement`](#assert_statement), [`report_statement`](#report_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_report := trivia /(?i:report)\b/
```

### `kw_severity`

- live under: every profile (no `@profiles` gate)
- referenced by: [`assert_statement`](#assert_statement), [`report_statement`](#report_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_severity := trivia /(?i:severity)\b/
```

### `kw_null`

- live under: every profile (no `@profiles` gate)
- referenced by: [`waveform_element`](#waveform_element), [`null_statement`](#null_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_null := trivia /(?i:null)\b/
```

### `kw_others`

- live under: every profile (no `@profiles` gate)
- referenced by: [`choice`](#choice), [`aggregate_choice`](#aggregate_choice)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_others := trivia /(?i:others)\b/
```

### `kw_in`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signal_mode`](#signal_mode), [`view_mode`](#view_mode), [`parameter_mode`](#parameter_mode), [`generate_statement`](#generate_statement), [`loop_statement`](#loop_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_in := trivia /(?i:in)\b/
```

### `kw_out`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signal_mode`](#signal_mode), [`view_mode`](#view_mode), [`parameter_mode`](#parameter_mode)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_out := trivia /(?i:out)\b/
```

### `kw_inout`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signal_mode`](#signal_mode), [`view_mode`](#view_mode), [`parameter_mode`](#parameter_mode)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_inout := trivia /(?i:inout)\b/
```

### `kw_buffer`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signal_mode`](#signal_mode), [`view_mode`](#view_mode)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_buffer := trivia /(?i:buffer)\b/
```

### `kw_linkage`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signal_mode`](#signal_mode), [`view_mode`](#view_mode)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_linkage := trivia /(?i:linkage)\b/
```

### `kw_and`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_operator`](#logical_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_and := trivia /(?i:and)\b/
```

### `kw_or`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_operator`](#logical_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_or := trivia /(?i:or)\b/
```

### `kw_xor`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_operator`](#logical_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_xor := trivia /(?i:xor)\b/
```

### `kw_nand`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_operator`](#logical_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_nand := trivia /(?i:nand)\b/
```

### `kw_nor`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_operator`](#logical_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_nor := trivia /(?i:nor)\b/
```

### `kw_xnor`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_operator`](#logical_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_xnor := trivia /(?i:xnor)\b/
```

### `kw_not`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary`](#primary)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_not := trivia /(?i:not)\b/
```

### `kw_mod`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplying_operator`](#multiplying_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_mod := trivia /(?i:mod)\b/
```

### `kw_rem`

- live under: every profile (no `@profiles` gate)
- referenced by: [`multiplying_operator`](#multiplying_operator)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_rem := trivia /(?i:rem)\b/
```

<!-- END DERIVED -->
