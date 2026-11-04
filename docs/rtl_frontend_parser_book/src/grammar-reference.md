# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/rtl_frontend.ebnf`, the grammar this parser is generated from, so a downstream consumer
can see everything the parser offers: each rule, each profile-gated form and each typed AST shape. [Top-Level Rules](rules-top-level.md) is the curated companion: it groups the shapes a walker dispatches on and explains them. This page is exhaustive and explains nothing it cannot derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** by
`scripts/report_grammar_reference.sh rtl_frontend --write` from the grammar's raw AST, which is what the code generator reads.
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

<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh rtl_frontend --markdown -->

## At a glance

| fact | value |
|---|---|
| grammar file | [`grammars/rtl_frontend.ebnf`](https://github.com/rdje/pgen/blob/main/grammars/rtl_frontend.ebnf) |
| grammar bytes (sha256) — tier 1 compares this with the file | `d732d894999344a4039f1b7902fa09750b38f604e2d1d7d3110f79d26c51fe39` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `453aefe78e54f0c3b577f33ed1e3a36965d686255ebb108268f1a951e8ef6661` |
| rules | 169 |
| first rule | [`rtl_frontend_file`](#rtl_frontend_file) |
| rules marked `@entry: true` | [`rtl_frontend_file`](#rtl_frontend_file) |
| `@default_profile` | — (the grammar declares none) |
| profiles a rule is gated to (`@profiles`) | — (no rule is profile-gated) |
| profile-gated rules | 0 |
| rules with a return annotation (`->`) | 74 |
| `->` annotations written in the grammar | 157: 149 `return_object`, 6 `return_array`, 2 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 70 |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `always` | `kind` | [`procedural_block`](#procedural_block) |
| `always_comb` | `kind` | [`procedural_block`](#procedural_block) |
| `always_ff` | `kind` | [`procedural_block`](#procedural_block) |
| `always_latch` | `kind` | [`procedural_block`](#procedural_block) |
| `assignment` | `kind` | [`statement`](#statement), [`always_ff_statement`](#always_ff_statement) |
| `at_paren_star` | `kind` | [`always_star_event`](#always_star_event) |
| `bare_star` | `kind` | [`always_star_event`](#always_star_event) |
| `based` | `kind` | [`literal`](#literal) |
| `binop_chain` | `type` | [`logical_or_expr`](#logical_or_expr), [`logical_and_expr`](#logical_and_expr), [`bit_or_expr`](#bit_or_expr), [`bit_xor_expr`](#bit_xor_expr), [`bit_and_expr`](#bit_and_expr), [`equality_expr`](#equality_expr), [`relational_expr`](#relational_expr), [`shift_expr`](#shift_expr), [`additive_expr`](#additive_expr), [`multiplicative_expr`](#multiplicative_expr) |
| `bit` | `kind` | [`builtin_data_type`](#builtin_data_type) |
| `block` | `kind` | [`generate_body`](#generate_body), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement) |
| `blocking` | `kind` | [`assignment_operator`](#assignment_operator) |
| `builtin` | `kind` | [`data_type`](#data_type), [`enum_base_type`](#enum_base_type) |
| `byte` | `kind` | [`builtin_data_type`](#builtin_data_type), [`struct_union_field_name`](#struct_union_field_name) |
| `concat` | `kind` | [`assignment_target`](#assignment_target) |
| `concatenation` | `kind` | [`primary_expr`](#primary_expr) |
| `continuous_assign` | `kind` | [`module_item`](#module_item), [`generate_item`](#generate_item) |
| `decimal` | `kind` | [`literal`](#literal) |
| `enum` | `kind` | [`data_type`](#data_type) |
| `generate_for` | `kind` | [`generate_item`](#generate_item) |
| `generate_if` | `kind` | [`generate_item`](#generate_item) |
| `generate_region` | `kind` | [`module_item`](#module_item) |
| `genvar` | `kind` | [`module_item`](#module_item), [`generate_item`](#generate_item) |
| `identifier` | `kind` | [`struct_union_field_name`](#struct_union_field_name) |
| `if` | `kind` | [`statement`](#statement), [`always_ff_statement`](#always_ff_statement) |
| `import` | `kind` | [`module_item`](#module_item), [`generate_item`](#generate_item) |
| `index` | `kind` | [`signal_path_op`](#signal_path_op) |
| `inout` | `kind` | [`port_direction`](#port_direction), [`port_direction_token`](#port_direction_token) |
| `input` | `kind` | [`port_direction`](#port_direction), [`port_direction_token`](#port_direction_token) |
| `int` | `kind` | [`builtin_data_type`](#builtin_data_type) |
| `integer` | `kind` | [`builtin_data_type`](#builtin_data_type) |
| `literal` | `kind` | [`primary_expr`](#primary_expr) |
| `localparam` | `kind` | [`parameter_flavor`](#parameter_flavor) |
| `logic` | `kind` | [`builtin_data_type`](#builtin_data_type) |
| `longint` | `kind` | [`builtin_data_type`](#builtin_data_type) |
| `member` | `kind` | [`signal_path_op`](#signal_path_op) |
| `module` | `kind` | [`design_item`](#design_item) |
| `module_instantiation` | `kind` | [`module_item`](#module_item), [`generate_item`](#generate_item) |
| `named` | `kind` | [`parameter_override_list`](#parameter_override_list), [`parameter_override`](#parameter_override), [`port_connection_list`](#port_connection_list), [`port_connection`](#port_connection), [`data_type`](#data_type), [`enum_base_type`](#enum_base_type) |
| `negedge` | `kind` | [`event_edge`](#event_edge) |
| `net` | `kind` | [`module_item`](#module_item), [`generate_item`](#generate_item) |
| `nonblocking` | `kind` | [`assignment_operator`](#assignment_operator) |
| `output` | `kind` | [`port_direction`](#port_direction), [`port_direction_token`](#port_direction_token) |
| `package` | `kind` | [`design_item`](#design_item), [`data_type`](#data_type), [`enum_base_type`](#enum_base_type) |
| `parameter` | `kind` | [`package_item`](#package_item), [`module_item`](#module_item), [`generate_item`](#generate_item), [`parameter_flavor`](#parameter_flavor) |
| `parens` | `kind` | [`primary_expr`](#primary_expr) |
| `posedge` | `kind` | [`event_edge`](#event_edge) |
| `positional` | `kind` | [`parameter_override_list`](#parameter_override_list), [`parameter_override`](#parameter_override), [`port_connection_list`](#port_connection_list), [`port_connection`](#port_connection) |
| `procedural_block` | `kind` | [`module_item`](#module_item), [`generate_item`](#generate_item) |
| `ranged` | `kind` | [`assignment_target`](#assignment_target) |
| `ranged_signal` | `kind` | [`primary_expr`](#primary_expr) |
| `real` | `kind` | [`literal`](#literal) |
| `reg` | `kind` | [`builtin_data_type`](#builtin_data_type) |
| `repetition` | `kind` | [`primary_expr`](#primary_expr) |
| `rtl_frontend_file` | `type` | [`rtl_frontend_file`](#rtl_frontend_file) |
| `semi` | `kind` | [`design_item`](#design_item), [`package_item`](#package_item), [`module_item`](#module_item), [`generate_item`](#generate_item), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement) |
| `shortint` | `kind` | [`builtin_data_type`](#builtin_data_type) |
| `signal` | `kind` | [`assignment_target`](#assignment_target), [`primary_expr`](#primary_expr) |
| `single` | `kind` | [`generate_body`](#generate_body) |
| `struct` | `kind` | [`data_type`](#data_type) |
| `ternary` | `type` | [`conditional_expr`](#conditional_expr) |
| `typed` | `kind` | [`parameter_declaration_head`](#parameter_declaration_head), [`parameter_declaration_tail`](#parameter_declaration_tail) |
| `typed_with_flavor` | `kind` | [`parameter_declaration_tail`](#parameter_declaration_tail) |
| `typedef` | `kind` | [`design_item`](#design_item), [`package_item`](#package_item), [`module_item`](#module_item), [`generate_item`](#generate_item) |
| `unary` | `type` | [`unary_expr`](#unary_expr) |
| `union` | `kind` | [`data_type`](#data_type) |
| `untyped` | `kind` | [`parameter_declaration_head`](#parameter_declaration_head), [`parameter_declaration_tail`](#parameter_declaration_tail) |
| `untyped_with_flavor` | `kind` | [`parameter_declaration_tail`](#parameter_declaration_tail) |
| `wildcard` | `kind` | [`port_connection`](#port_connection) |
| `wire` | `kind` | [`builtin_data_type`](#builtin_data_type) |

## Every rule, in grammar order

Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the grammar writes as several statements shows each statement, in order.

### `rtl_frontend_file`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
@entry: true
rtl_frontend_file := trivia design_item* trivia -> {type: "rtl_frontend_file", items: $2}
```

### `design_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`rtl_frontend_file`](#rtl_frontend_file)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
design_item := typedef_declaration -> {kind: "typedef",  body: $1}
            | package_declaration -> {kind: "package",  body: $1}
            | module_declaration -> {kind: "module",   body: $1}
            | semi -> {kind: "semi"}
```

### `package_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_item`](#design_item)
- emits: a typed shape (return_object)

```ebnf
package_declaration := kw_package identifier semi package_item* kw_endpackage -> {name: $2, items: $4}
```

### `package_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_declaration`](#package_declaration)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
package_item := typedef_declaration -> {kind: "typedef", body: $1}
             | parameter_declaration_statement -> {kind: "parameter", body: $1}
             | semi -> {kind: "semi"}
```

### `module_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_item`](#design_item)
- emits: a typed shape (return_object)

```ebnf
module_declaration := kw_module identifier import_declaration* (hash lparen (parameter_declaration_sequence)? rparen)? import_declaration* (lparen (port_list)? rparen)? semi module_item* kw_endmodule -> {name: $2, imports_pre: $3, parameters: $4, imports_post: $5, ports: $6, items: $8}
```

### `module_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_declaration`](#module_declaration)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
module_item := parameter_declaration_statement -> {kind: "parameter",           body: $1}
            | import_declaration -> {kind: "import",              body: $1}
            | typedef_declaration -> {kind: "typedef",             body: $1}
            | genvar_declaration -> {kind: "genvar",              body: $1}
            | module_instantiation -> {kind: "module_instantiation", body: $1}
            | net_declaration -> {kind: "net",                 body: $1}
            | continuous_assign -> {kind: "continuous_assign",   body: $1}
            | procedural_block -> {kind: "procedural_block",    body: $1}
            | generate_region -> {kind: "generate_region",     body: $1}
            | semi -> {kind: "semi"}
```

### `generate_region`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_item`](#module_item)
- emits: a typed shape (return_object)

```ebnf
generate_region := kw_generate generate_item* kw_endgenerate -> {items: $2}
```

### `generate_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_region`](#generate_region), [`generate_body`](#generate_body)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
generate_item := parameter_declaration_statement -> {kind: "parameter",           body: $1}
              | import_declaration -> {kind: "import",              body: $1}
              | typedef_declaration -> {kind: "typedef",             body: $1}
              | genvar_declaration -> {kind: "genvar",              body: $1}
              | module_instantiation -> {kind: "module_instantiation", body: $1}
              | net_declaration -> {kind: "net",                 body: $1}
              | continuous_assign -> {kind: "continuous_assign",   body: $1}
              | procedural_block -> {kind: "procedural_block",    body: $1}
              | generate_if -> {kind: "generate_if",         body: $1}
              | generate_for -> {kind: "generate_for",        body: $1}
              | semi -> {kind: "semi"}
```

### `generate_if`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_item`](#generate_item)
- emits: a typed shape (return_object)

```ebnf
generate_if := kw_if lparen rtl_expr rparen generate_body (kw_else generate_body)? -> {cond: $3, then_body: $5, else_body: $6}
```

### `generate_for`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_item`](#generate_item)
- emits: a typed shape (return_object)

```ebnf
generate_for := kw_for lparen (kw_genvar)? identifier equals rtl_expr semi rtl_expr semi identifier equals rtl_expr rparen generate_body -> {genvar: $3, init_var: $4, init_value: $6, condition: $8, step_var: $10, step_value: $12, body: $14}
```

### `generate_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_if`](#generate_if), [`generate_for`](#generate_for)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
generate_body := kw_begin (colon identifier)? generate_item* kw_end -> {kind: "block",  label: $2, items: $3}
              | generate_item -> {kind: "single", body: $1}
```

### `parameter_declaration_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_item`](#package_item), [`module_item`](#module_item), [`generate_item`](#generate_item)
- emits: a typed shape (return_object)

```ebnf
parameter_declaration_statement := parameter_declaration_sequence semi -> {body: $1}
```

### `parameter_declaration_sequence`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_declaration`](#module_declaration), [`parameter_declaration_statement`](#parameter_declaration_statement)
- emits: a typed shape (return_array)

```ebnf
parameter_declaration_sequence := parameter_declaration_group (comma parameter_declaration_group)* -> [$1, $2::2*]
```

### `parameter_declaration_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_declaration_sequence`](#parameter_declaration_sequence)
- emits: a typed shape (return_object)

```ebnf
parameter_declaration_group := parameter_declaration_head (comma parameter_declaration_tail)* -> {head: $1, tail: $2}
```

### `parameter_declaration_head`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_declaration_group`](#parameter_declaration_group)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
parameter_declaration_head := parameter_flavor &(data_type identifier) data_type identifier (equals rtl_expr)? -> {kind: "typed",   flavor: $1, data_type: $3, name: $4, default: $5}
                           | parameter_flavor identifier (equals rtl_expr)? -> {kind: "untyped", flavor: $1, name: $2, default: $3}
```

### `parameter_declaration_tail`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_declaration_group`](#parameter_declaration_group)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
parameter_declaration_tail := parameter_flavor &(data_type identifier) data_type identifier (equals rtl_expr)? -> {kind: "typed_with_flavor",   flavor: $1, data_type: $3, name: $4, default: $5}
                           | parameter_flavor identifier (equals rtl_expr)? -> {kind: "untyped_with_flavor", flavor: $1, name: $2, default: $3}
                           | &(data_type identifier) data_type identifier (equals rtl_expr)? -> {kind: "typed",   data_type: $2, name: $3, default: $4}
                           | identifier (equals rtl_expr)? -> {kind: "untyped", name: $1, default: $2}
```

### `parameter_flavor`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_declaration_head`](#parameter_declaration_head), [`parameter_declaration_tail`](#parameter_declaration_tail)
- emits: a typed shape (return_object)

```ebnf
parameter_flavor := kw_parameter -> {kind: "parameter"}
                 | kw_localparam -> {kind: "localparam"}
```

### `port_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_declaration`](#module_declaration)
- emits: a typed shape (return_array)

```ebnf
port_list := port_group (comma port_group)* -> [$1, $2::2*]
```

### `port_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_list`](#port_list)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
port_group := port_direction &(data_type packed_range? port_item) data_type packed_range? port_item (comma !port_direction_token port_item)* -> {direction: $1, data_type: $3, packed_range: $4, ports: [$5, $6::3*]}
           | port_direction packed_range? port_item (comma !port_direction_token port_item)* -> {direction: $1, data_type: [], packed_range: $2, ports: [$3, $4::3*]}
```

### `port_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_group`](#port_group)
- emits: a typed shape (return_object)

```ebnf
port_item := identifier unpacked_dimension* -> {name: $1, dims: $2}
```

### `port_direction`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_group`](#port_group)
- emits: a typed shape (return_object)

```ebnf
port_direction := kw_input -> {kind: "input"}
               | kw_output -> {kind: "output"}
               | kw_inout -> {kind: "inout"}
```

### `port_direction_token`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_group`](#port_group)
- emits: a typed shape (return_object)

```ebnf
port_direction_token := kw_input -> {kind: "input"}
                     | kw_output -> {kind: "output"}
                     | kw_inout -> {kind: "inout"}
```

### `import_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_declaration`](#module_declaration), [`module_item`](#module_item), [`generate_item`](#generate_item)
- emits: a typed shape (return_object)

```ebnf
import_declaration := kw_import identifier scope_resolution (star | identifier) semi -> {package: $2, member: $4}
```

### `typedef_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_item`](#design_item), [`package_item`](#package_item), [`module_item`](#module_item), [`generate_item`](#generate_item)
- emits: a typed shape (return_object)

```ebnf
typedef_declaration := kw_typedef data_type packed_range? identifier semi -> {data_type: $2, packed_range: $3, name: $4}
```

### `genvar_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_item`](#module_item), [`generate_item`](#generate_item)
- emits: a typed shape (return_array)

```ebnf
genvar_declaration := kw_genvar identifier (comma identifier)* semi -> [$2, $3::2*]
```

### `module_instantiation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_item`](#module_item), [`generate_item`](#generate_item)
- emits: a typed shape (return_object)

```ebnf
module_instantiation := identifier (hash lparen (parameter_override_list)? rparen)? instance_item (comma instance_item)* semi -> {module_name: $1, parameters: $2, instances: [$3, $4::2*]}
```

### `instance_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_instantiation`](#module_instantiation)
- emits: a typed shape (return_object)

```ebnf
instance_item := identifier unpacked_dimension? lparen (port_connection_list)? rparen -> {name: $1, dims: $2, connections: $4}
```

### `parameter_override_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_instantiation`](#module_instantiation)
- emits: a typed shape (return_object)

```ebnf
parameter_override_list := &dot parameter_override (comma &dot parameter_override)* -> {kind: "named",      items: [$2, $3::3*]}
                        | !dot parameter_override (comma !dot parameter_override)* -> {kind: "positional", items: [$2, $3::3*]}
```

### `parameter_override`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_override_list`](#parameter_override_list)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
parameter_override := dot identifier lparen rtl_expr rparen -> {kind: "named",     name: $2, value: $4}
                   | rtl_expr -> {kind: "positional", value: $1}
```

### `port_connection_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`instance_item`](#instance_item)
- emits: a typed shape (return_object)

```ebnf
port_connection_list := &dot port_connection (comma &dot port_connection)* -> {kind: "named",      items: [$2, $3::3*]}
                     | !dot port_connection (comma !dot port_connection)* -> {kind: "positional", items: [$2, $3::3*]}
```

### `port_connection`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_connection_list`](#port_connection_list)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
port_connection := dot star -> {kind: "wildcard"}
                | dot identifier lparen (value_expr)? rparen -> {kind: "named",      name: $2, value: $4}
                | value_expr -> {kind: "positional", value: $1}
```

### `net_declaration`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_item`](#module_item), [`generate_item`](#generate_item)
- emits: a typed shape (return_object)

```ebnf
net_declaration := data_type packed_range? net_item (comma net_item)* semi -> {data_type: $1, packed_range: $2, items: [$3, $4::2*]}
```

### `net_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`net_declaration`](#net_declaration)
- emits: a typed shape (return_object)

```ebnf
net_item := identifier unpacked_dimension* -> {name: $1, dims: $2}
```

### `continuous_assign`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_item`](#module_item), [`generate_item`](#generate_item)
- emits: a typed shape (return_object)

```ebnf
continuous_assign := kw_assign assignment_target equals value_expr semi -> {lvalue: $2, value: $4}
```

### `procedural_block`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_item`](#module_item), [`generate_item`](#generate_item)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
procedural_block := kw_always_comb statement -> {kind: "always_comb",  statement: $2}
                 | kw_always_latch statement -> {kind: "always_latch", statement: $2}
                 | kw_always_ff event_control_list always_ff_statement -> {kind: "always_ff",    event_control: $2, statement: $3}
                 | kw_always always_star_event statement -> {kind: "always",       event: $2, statement: $3}
```

### `always_star_event`

- live under: every profile (no `@profiles` gate)
- referenced by: [`procedural_block`](#procedural_block)
- emits: a typed shape (return_object)

```ebnf
always_star_event := at lparen star rparen -> {kind: "at_paren_star"}
                  | star -> {kind: "bare_star"}
```

### `event_separator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`event_control_list`](#event_control_list)
- emits: the default envelope (no `->` annotation)

```ebnf
event_separator := comma
                | kw_or
```

### `event_control_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`procedural_block`](#procedural_block)
- emits: a typed shape (return_array)

```ebnf
event_control_list := at lparen event_control_item (event_separator event_control_item)* rparen -> [$3, $4::2*]
```

### `event_control_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`event_control_list`](#event_control_list)
- emits: a typed shape (return_object)

```ebnf
event_control_item := event_edge? rtl_expr -> {edge: $1, expr: $2}
```

### `event_edge`

- live under: every profile (no `@profiles` gate)
- referenced by: [`event_control_item`](#event_control_item)
- emits: a typed shape (return_object)

```ebnf
event_edge := kw_posedge -> {kind: "posedge"}
           | kw_negedge -> {kind: "negedge"}
```

### `statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`procedural_block`](#procedural_block), [`statement`](#statement)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
statement := semi -> {kind: "semi"}
          | kw_begin (colon identifier)? statement* kw_end -> {kind: "block",      label: $2, items: $3}
          | kw_if lparen rtl_expr rparen statement (kw_else statement)? -> {kind: "if",         cond: $3, then_body: $5, else_body: $6}
          | assignment_target assignment_operator value_expr semi -> {kind: "assignment", lvalue: $1, operator: $2, value: $3}
```

### `always_ff_statement`

- live under: every profile (no `@profiles` gate)
- referenced by: [`procedural_block`](#procedural_block), [`always_ff_statement`](#always_ff_statement)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
always_ff_statement := semi -> {kind: "semi"}
                    | kw_begin (colon identifier)? always_ff_statement* kw_end -> {kind: "block",      label: $2, items: $3}
                    | kw_if lparen rtl_expr rparen always_ff_statement (kw_else always_ff_statement)? -> {kind: "if",         cond: $3, then_body: $5, else_body: $6}
                    | assignment_target always_ff_assignment_operator value_expr semi -> {kind: "assignment", lvalue: $1, operator: $2, value: $3}
```

### `always_ff_assignment_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`always_ff_statement`](#always_ff_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
always_ff_assignment_operator := less_equal
```

### `assignment_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`statement`](#statement)
- emits: a typed shape (return_object)

```ebnf
assignment_operator := equals -> {kind: "blocking"}
                    | less_equal -> {kind: "nonblocking"}
```

### `assignment_target`

- live under: every profile (no `@profiles` gate)
- referenced by: [`continuous_assign`](#continuous_assign), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`assignment_target`](#assignment_target)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
assignment_target := lbrace assignment_target (comma assignment_target)+ rbrace -> {kind: "concat",  items: [$2, $3::2*]}
                  | ranged_signal_reference -> {kind: "ranged",  body: $1}
                  | signal_reference -> {kind: "signal",  body: $1}
```

### `value_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_connection`](#port_connection), [`continuous_assign`](#continuous_assign), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement)
- emits: the default envelope (no `->` annotation)

```ebnf
value_expr := rtl_expr
```

### `rtl_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_if`](#generate_if), [`generate_for`](#generate_for), [`parameter_declaration_head`](#parameter_declaration_head), [`parameter_declaration_tail`](#parameter_declaration_tail), [`parameter_override`](#parameter_override), [`event_control_item`](#event_control_item), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`value_expr`](#value_expr), [`primary_expr`](#primary_expr), [`repetition_expr`](#repetition_expr), [`concatenation_expr`](#concatenation_expr), [`ranged_signal_reference`](#ranged_signal_reference), [`signal_path_op`](#signal_path_op), [`enum_item`](#enum_item), [`packed_range`](#packed_range)
- emits: the default envelope (no `->` annotation)

```ebnf
rtl_expr := conditional_expr
```

### `conditional_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`rtl_expr`](#rtl_expr), [`conditional_expr`](#conditional_expr)
- emits: a typed shape (return_object, return_scalar)

```ebnf
conditional_expr := logical_or_expr question conditional_expr colon conditional_expr -> {type: "ternary",  condition: $1, then_expr: $3, else_expr: $5}
                 | logical_or_expr -> $1
```

### `logical_or_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`conditional_expr`](#conditional_expr)
- emits: a typed shape (return_object)

```ebnf
logical_or_expr := logical_and_expr (logical_or logical_and_expr)* -> {type: "binop_chain", level: "logical_or",   lhs: $1, rest: $2}
```

### `logical_and_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_or_expr`](#logical_or_expr)
- emits: a typed shape (return_object)

```ebnf
logical_and_expr := bit_or_expr (logical_and bit_or_expr)* -> {type: "binop_chain", level: "logical_and",  lhs: $1, rest: $2}
```

### `bit_or_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`logical_and_expr`](#logical_and_expr)
- emits: a typed shape (return_object)

```ebnf
bit_or_expr := bit_xor_expr (bit_or bit_xor_expr)* -> {type: "binop_chain", level: "bit_or",       lhs: $1, rest: $2}
```

### `bit_xor_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bit_or_expr`](#bit_or_expr)
- emits: a typed shape (return_object)

```ebnf
bit_xor_expr := bit_and_expr (bit_xor bit_and_expr)* -> {type: "binop_chain", level: "bit_xor",      lhs: $1, rest: $2}
```

### `bit_and_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bit_xor_expr`](#bit_xor_expr)
- emits: a typed shape (return_object)

```ebnf
bit_and_expr := equality_expr (bit_and equality_expr)* -> {type: "binop_chain", level: "bit_and",      lhs: $1, rest: $2}
```

### `equality_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bit_and_expr`](#bit_and_expr)
- emits: a typed shape (return_object)

```ebnf
equality_expr := relational_expr (equality_op relational_expr)* -> {type: "binop_chain", level: "equality",    lhs: $1, rest: $2}
```

### `relational_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`equality_expr`](#equality_expr)
- emits: a typed shape (return_object)

```ebnf
relational_expr := shift_expr (relational_op shift_expr)* -> {type: "binop_chain", level: "relational",  lhs: $1, rest: $2}
```

### `shift_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`relational_expr`](#relational_expr)
- emits: a typed shape (return_object)

```ebnf
shift_expr := additive_expr (shift_op additive_expr)* -> {type: "binop_chain", level: "shift",        lhs: $1, rest: $2}
```

### `additive_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`shift_expr`](#shift_expr)
- emits: a typed shape (return_object)

```ebnf
additive_expr := multiplicative_expr (additive_op multiplicative_expr)* -> {type: "binop_chain", level: "additive",     lhs: $1, rest: $2}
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
relational_op := less_equal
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

```ebnf
unary_expr := plus unary_expr -> {type: "unary", op: "plus",        expr: $2}
           | minus unary_expr -> {type: "unary", op: "minus",       expr: $2}
           | bang unary_expr -> {type: "unary", op: "logical_not", expr: $2}
           | tilde unary_expr -> {type: "unary", op: "bit_not",     expr: $2}
           | primary_expr -> $1
```

### `primary_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`unary_expr`](#unary_expr)
- emits: a typed shape (return_object)

```ebnf
@branch_policy: priority_first
primary_expr := repetition_expr -> {kind: "repetition",    body: $1}
             | concatenation_expr -> {kind: "concatenation", body: $1}
             | ranged_signal_reference -> {kind: "ranged_signal", body: $1}
             | signal_reference -> {kind: "signal",        body: $1}
             | literal -> {kind: "literal",       body: $1}
             | lparen rtl_expr rparen -> {kind: "parens",        expr: $2}
```

### `repetition_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object)

```ebnf
repetition_expr := lbrace rtl_expr lbrace rtl_expr (comma rtl_expr)* rbrace rbrace -> {count: $2, items: [$4, $5::2*]}
```

### `concatenation_expr`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expr`](#primary_expr)
- emits: a typed shape (return_array)

```ebnf
concatenation_expr := lbrace rtl_expr (comma rtl_expr)+ rbrace -> [$2, $3::2*]
```

### `ranged_signal_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`assignment_target`](#assignment_target), [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object)

```ebnf
ranged_signal_reference := scoped_identifier signal_path_op* lbrack rtl_expr colon rtl_expr rbrack -> {name: $1, path: $2, msb: $4, lsb: $6}
```

### `signal_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`assignment_target`](#assignment_target), [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object)

```ebnf
signal_reference := scoped_identifier signal_path_op* -> {name: $1, path: $2}
```

### `scoped_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`ranged_signal_reference`](#ranged_signal_reference), [`signal_reference`](#signal_reference)
- emits: a typed shape (return_array)

```ebnf
scoped_identifier := identifier (scope_resolution identifier)* -> [$1, $2::2*]
```

### `signal_path_op`

- live under: every profile (no `@profiles` gate)
- referenced by: [`ranged_signal_reference`](#ranged_signal_reference), [`signal_reference`](#signal_reference)
- emits: a typed shape (return_object)

```ebnf
signal_path_op := dot identifier -> {kind: "member", name: $2}
               | lbrack rtl_expr rbrack -> {kind: "index",  index: $2}
```

### `data_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_declaration_head`](#parameter_declaration_head), [`parameter_declaration_tail`](#parameter_declaration_tail), [`port_group`](#port_group), [`typedef_declaration`](#typedef_declaration), [`net_declaration`](#net_declaration), [`struct_union_field`](#struct_union_field)
- emits: a typed shape (return_object)

```ebnf
data_type := enum_type -> {kind: "enum",     body: $1}
          | union_type -> {kind: "union",    body: $1}
          | struct_type -> {kind: "struct",   body: $1}
          | builtin_data_type -> {kind: "builtin",  body: $1}
          | package_qualified_type -> {kind: "package",  body: $1}
          | named_data_type -> {kind: "named",    body: $1}
```

### `package_qualified_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`data_type`](#data_type), [`enum_base_type`](#enum_base_type)
- emits: a typed shape (return_object)

```ebnf
package_qualified_type := identifier scope_resolution identifier -> {package: $1, name: $3}
```

### `named_data_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`data_type`](#data_type), [`enum_base_type`](#enum_base_type)
- emits: the default envelope (no `->` annotation)

```ebnf
named_data_type := identifier
```

### `builtin_data_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`data_type`](#data_type), [`enum_base_type`](#enum_base_type)
- emits: a typed shape (return_object)

```ebnf
builtin_data_type := kw_bit -> {kind: "bit"}
                  | kw_byte -> {kind: "byte"}
                  | kw_shortint -> {kind: "shortint"}
                  | kw_int -> {kind: "int"}
                  | kw_integer -> {kind: "integer"}
                  | kw_longint -> {kind: "longint"}
                  | kw_logic -> {kind: "logic"}
                  | kw_reg -> {kind: "reg"}
                  | kw_wire -> {kind: "wire"}
```

### `enum_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`data_type`](#data_type)
- emits: a typed shape (return_object)

```ebnf
enum_type := kw_enum (enum_base_type)? packed_range? lbrace enum_item (comma enum_item)* (comma)? rbrace -> {base: $2, packed_range: $3, items: [$5, $6::2*]}
```

### `enum_base_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`enum_type`](#enum_type)
- emits: a typed shape (return_object)

```ebnf
enum_base_type := builtin_data_type -> {kind: "builtin", body: $1}
               | package_qualified_type -> {kind: "package", body: $1}
               | named_data_type -> {kind: "named",   body: $1}
```

### `enum_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`enum_type`](#enum_type)
- emits: a typed shape (return_object)

```ebnf
enum_item := identifier (equals rtl_expr)? -> {name: $1, value: $2}
```

### `union_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`data_type`](#data_type)
- emits: a typed shape (return_object)

```ebnf
union_type := kw_union (kw_packed)? lbrace struct_union_field* rbrace -> {packed: $2, fields: $4}
```

### `struct_type`

- live under: every profile (no `@profiles` gate)
- referenced by: [`data_type`](#data_type)
- emits: a typed shape (return_object)

```ebnf
struct_type := kw_struct (kw_packed)? lbrace struct_union_field* rbrace -> {packed: $2, fields: $4}
```

### `struct_union_field`

- live under: every profile (no `@profiles` gate)
- referenced by: [`union_type`](#union_type), [`struct_type`](#struct_type)
- emits: a typed shape (return_object)

```ebnf
struct_union_field := data_type packed_range? struct_union_field_name (comma struct_union_field_name)* semi -> {data_type: $1, packed_range: $2, names: [$3, $4::2*]}
```

### `struct_union_field_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`struct_union_field`](#struct_union_field)
- emits: a typed shape (return_object)

```ebnf
struct_union_field_name := identifier -> {kind: "identifier", body: $1}
                        | kw_byte -> {kind: "byte"}
```

### `packed_range`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_group`](#port_group), [`typedef_declaration`](#typedef_declaration), [`net_declaration`](#net_declaration), [`enum_type`](#enum_type), [`struct_union_field`](#struct_union_field), [`unpacked_dimension`](#unpacked_dimension)
- emits: a typed shape (return_object)

```ebnf
packed_range := lbrack rtl_expr colon rtl_expr rbrack -> {msb: $2, lsb: $4}
```

### `unpacked_dimension`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_item`](#port_item), [`instance_item`](#instance_item), [`net_item`](#net_item)
- emits: the default envelope (no `->` annotation)

```ebnf
unpacked_dimension := packed_range
```

### `literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`primary_expr`](#primary_expr)
- emits: a typed shape (return_object)

```ebnf
literal := based_integer -> {kind: "based",   text: $1}
        | decimal_integer -> {kind: "decimal", text: $1}
        | real_number -> {kind: "real",    body: $1}
```

### `based_integer`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: the default envelope (no `->` annotation)

```ebnf
based_integer := trivia /[0-9][0-9_]*'[sS]?[bBoOdDhH][0-9a-fA-FxXzZ?_]+/
```

### `decimal_integer`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: the default envelope (no `->` annotation)

```ebnf
decimal_integer := trivia /[0-9][0-9_]*/
```

### `real_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: the default envelope (no `->` annotation)

```ebnf
real_number := trivia /[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9][0-9_]*)?/
            | trivia /[0-9][0-9_]*([eE][+-]?[0-9][0-9_]*)/
```

### `identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_declaration`](#package_declaration), [`module_declaration`](#module_declaration), [`generate_for`](#generate_for), [`generate_body`](#generate_body), [`parameter_declaration_head`](#parameter_declaration_head), [`parameter_declaration_tail`](#parameter_declaration_tail), [`port_item`](#port_item), [`import_declaration`](#import_declaration), [`typedef_declaration`](#typedef_declaration), [`genvar_declaration`](#genvar_declaration), [`module_instantiation`](#module_instantiation), [`instance_item`](#instance_item), [`parameter_override`](#parameter_override), [`port_connection`](#port_connection), [`net_item`](#net_item), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`scoped_identifier`](#scoped_identifier), [`signal_path_op`](#signal_path_op), [`package_qualified_type`](#package_qualified_type), [`named_data_type`](#named_data_type), [`enum_item`](#enum_item), [`struct_union_field_name`](#struct_union_field_name)
- emits: the default envelope (no `->` annotation)

```ebnf
identifier := non_keyword_identifier
```

### `non_keyword_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`identifier`](#identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
non_keyword_identifier := !kw_always !kw_always_comb !kw_always_ff !kw_always_latch !kw_assign !kw_begin !kw_bit !kw_byte !kw_else !kw_end !kw_endgenerate !kw_endmodule !kw_endpackage !kw_enum !kw_for !kw_generate !kw_genvar !kw_if !kw_import !kw_inout !kw_input !kw_int !kw_integer !kw_localparam !kw_logic !kw_longint !kw_module !kw_negedge !kw_or !kw_output !kw_package !kw_packed !kw_parameter !kw_posedge !kw_reg !kw_shortint !kw_struct !kw_typedef !kw_union !kw_wire simple_identifier
```

### `simple_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
simple_identifier := trivia /[A-Za-z_][A-Za-z0-9_$]*/
```

### `trivia`

- live under: every profile (no `@profiles` gate)
- referenced by: [`rtl_frontend_file`](#rtl_frontend_file), [`based_integer`](#based_integer), [`decimal_integer`](#decimal_integer), [`real_number`](#real_number), [`simple_identifier`](#simple_identifier), [`kw_module`](#kw_module), [`kw_endmodule`](#kw_endmodule), [`kw_package`](#kw_package), [`kw_endpackage`](#kw_endpackage), [`kw_import`](#kw_import), [`kw_typedef`](#kw_typedef), [`kw_parameter`](#kw_parameter), [`kw_localparam`](#kw_localparam), [`kw_genvar`](#kw_genvar), [`kw_assign`](#kw_assign), [`kw_generate`](#kw_generate), [`kw_endgenerate`](#kw_endgenerate), [`kw_if`](#kw_if), [`kw_else`](#kw_else), [`kw_for`](#kw_for), [`kw_begin`](#kw_begin), [`kw_end`](#kw_end), [`kw_always`](#kw_always), [`kw_always_comb`](#kw_always_comb), [`kw_always_ff`](#kw_always_ff), … and 55 more
- emits: the default envelope (no `->` annotation)

```ebnf
trivia := (line_comment | block_comment)*
```

### `line_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`trivia`](#trivia)
- emits: the default envelope (no `->` annotation)

```ebnf
line_comment := /\/\/[^\r\n]*/
```

### `block_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`trivia`](#trivia)
- emits: the default envelope (no `->` annotation)

```ebnf
block_comment := /\/\*([^*]|\*+[^*\/])*\*+\//
```

### `kw_module`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_declaration`](#module_declaration), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_module := trivia /module\b/
```

### `kw_endmodule`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_declaration`](#module_declaration), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_endmodule := trivia /endmodule\b/
```

### `kw_package`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_declaration`](#package_declaration), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_package := trivia /package\b/
```

### `kw_endpackage`

- live under: every profile (no `@profiles` gate)
- referenced by: [`package_declaration`](#package_declaration), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_endpackage := trivia /endpackage\b/
```

### `kw_import`

- live under: every profile (no `@profiles` gate)
- referenced by: [`import_declaration`](#import_declaration), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_import := trivia /import\b/
```

### `kw_typedef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`typedef_declaration`](#typedef_declaration), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_typedef := trivia /typedef\b/
```

### `kw_parameter`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_flavor`](#parameter_flavor), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_parameter := trivia /parameter\b/
```

### `kw_localparam`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_flavor`](#parameter_flavor), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_localparam := trivia /localparam\b/
```

### `kw_genvar`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_for`](#generate_for), [`genvar_declaration`](#genvar_declaration), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_genvar := trivia /genvar\b/
```

### `kw_assign`

- live under: every profile (no `@profiles` gate)
- referenced by: [`continuous_assign`](#continuous_assign), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_assign := trivia /assign\b/
```

### `kw_generate`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_region`](#generate_region), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_generate := trivia /generate\b/
```

### `kw_endgenerate`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_region`](#generate_region), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_endgenerate := trivia /endgenerate\b/
```

### `kw_if`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_if`](#generate_if), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_if := trivia /if\b/
```

### `kw_else`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_if`](#generate_if), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_else := trivia /else\b/
```

### `kw_for`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_for`](#generate_for), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_for := trivia /for\b/
```

### `kw_begin`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_body`](#generate_body), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_begin := trivia /begin\b/
```

### `kw_end`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_body`](#generate_body), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_end := trivia /end\b/
```

### `kw_always`

- live under: every profile (no `@profiles` gate)
- referenced by: [`procedural_block`](#procedural_block), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_always := trivia /always\b/
```

### `kw_always_comb`

- live under: every profile (no `@profiles` gate)
- referenced by: [`procedural_block`](#procedural_block), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_always_comb := trivia /always_comb\b/
```

### `kw_always_ff`

- live under: every profile (no `@profiles` gate)
- referenced by: [`procedural_block`](#procedural_block), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_always_ff := trivia /always_ff\b/
```

### `kw_always_latch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`procedural_block`](#procedural_block), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_always_latch := trivia /always_latch\b/
```

### `kw_posedge`

- live under: every profile (no `@profiles` gate)
- referenced by: [`event_edge`](#event_edge), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_posedge := trivia /posedge\b/
```

### `kw_negedge`

- live under: every profile (no `@profiles` gate)
- referenced by: [`event_edge`](#event_edge), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_negedge := trivia /negedge\b/
```

### `kw_or`

- live under: every profile (no `@profiles` gate)
- referenced by: [`event_separator`](#event_separator), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_or := trivia /or\b/
```

### `kw_input`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_direction`](#port_direction), [`port_direction_token`](#port_direction_token), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_input := trivia /input\b/
```

### `kw_output`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_direction`](#port_direction), [`port_direction_token`](#port_direction_token), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_output := trivia /output\b/
```

### `kw_inout`

- live under: every profile (no `@profiles` gate)
- referenced by: [`port_direction`](#port_direction), [`port_direction_token`](#port_direction_token), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_inout := trivia /inout\b/
```

### `kw_struct`

- live under: every profile (no `@profiles` gate)
- referenced by: [`struct_type`](#struct_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_struct := trivia /struct\b/
```

### `kw_union`

- live under: every profile (no `@profiles` gate)
- referenced by: [`union_type`](#union_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_union := trivia /union\b/
```

### `kw_enum`

- live under: every profile (no `@profiles` gate)
- referenced by: [`enum_type`](#enum_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_enum := trivia /enum\b/
```

### `kw_packed`

- live under: every profile (no `@profiles` gate)
- referenced by: [`union_type`](#union_type), [`struct_type`](#struct_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_packed := trivia /packed\b/
```

### `kw_bit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`builtin_data_type`](#builtin_data_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_bit := trivia /bit\b/
```

### `kw_byte`

- live under: every profile (no `@profiles` gate)
- referenced by: [`builtin_data_type`](#builtin_data_type), [`struct_union_field_name`](#struct_union_field_name), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_byte := trivia /byte\b/
```

### `kw_shortint`

- live under: every profile (no `@profiles` gate)
- referenced by: [`builtin_data_type`](#builtin_data_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_shortint := trivia /shortint\b/
```

### `kw_int`

- live under: every profile (no `@profiles` gate)
- referenced by: [`builtin_data_type`](#builtin_data_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_int := trivia /int\b/
```

### `kw_integer`

- live under: every profile (no `@profiles` gate)
- referenced by: [`builtin_data_type`](#builtin_data_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_integer := trivia /integer\b/
```

### `kw_longint`

- live under: every profile (no `@profiles` gate)
- referenced by: [`builtin_data_type`](#builtin_data_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_longint := trivia /longint\b/
```

### `kw_logic`

- live under: every profile (no `@profiles` gate)
- referenced by: [`builtin_data_type`](#builtin_data_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_logic := trivia /logic\b/
```

### `kw_reg`

- live under: every profile (no `@profiles` gate)
- referenced by: [`builtin_data_type`](#builtin_data_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_reg := trivia /reg\b/
```

### `kw_wire`

- live under: every profile (no `@profiles` gate)
- referenced by: [`builtin_data_type`](#builtin_data_type), [`non_keyword_identifier`](#non_keyword_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
kw_wire := trivia /wire\b/
```

### `scope_resolution`

- live under: every profile (no `@profiles` gate)
- referenced by: [`import_declaration`](#import_declaration), [`scoped_identifier`](#scoped_identifier), [`package_qualified_type`](#package_qualified_type)
- emits: the default envelope (no `->` annotation)

```ebnf
scope_resolution := trivia "::"
```

### `dot`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_override_list`](#parameter_override_list), [`parameter_override`](#parameter_override), [`port_connection_list`](#port_connection_list), [`port_connection`](#port_connection), [`signal_path_op`](#signal_path_op)
- emits: the default envelope (no `->` annotation)

```ebnf
dot := trivia "."
```

### `hash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_declaration`](#module_declaration), [`module_instantiation`](#module_instantiation)
- emits: the default envelope (no `->` annotation)

```ebnf
hash := trivia "#"
```

### `lparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_declaration`](#module_declaration), [`generate_if`](#generate_if), [`generate_for`](#generate_for), [`module_instantiation`](#module_instantiation), [`instance_item`](#instance_item), [`parameter_override`](#parameter_override), [`port_connection`](#port_connection), [`always_star_event`](#always_star_event), [`event_control_list`](#event_control_list), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`primary_expr`](#primary_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
lparen := trivia "("
```

### `rparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`module_declaration`](#module_declaration), [`generate_if`](#generate_if), [`generate_for`](#generate_for), [`module_instantiation`](#module_instantiation), [`instance_item`](#instance_item), [`parameter_override`](#parameter_override), [`port_connection`](#port_connection), [`always_star_event`](#always_star_event), [`event_control_list`](#event_control_list), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`primary_expr`](#primary_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
rparen := trivia ")"
```

### `lbrace`

- live under: every profile (no `@profiles` gate)
- referenced by: [`assignment_target`](#assignment_target), [`repetition_expr`](#repetition_expr), [`concatenation_expr`](#concatenation_expr), [`enum_type`](#enum_type), [`union_type`](#union_type), [`struct_type`](#struct_type)
- emits: the default envelope (no `->` annotation)

```ebnf
lbrace := trivia "{"
```

### `rbrace`

- live under: every profile (no `@profiles` gate)
- referenced by: [`assignment_target`](#assignment_target), [`repetition_expr`](#repetition_expr), [`concatenation_expr`](#concatenation_expr), [`enum_type`](#enum_type), [`union_type`](#union_type), [`struct_type`](#struct_type)
- emits: the default envelope (no `->` annotation)

```ebnf
rbrace := trivia "}"
```

### `lbrack`

- live under: every profile (no `@profiles` gate)
- referenced by: [`ranged_signal_reference`](#ranged_signal_reference), [`signal_path_op`](#signal_path_op), [`packed_range`](#packed_range)
- emits: the default envelope (no `->` annotation)

```ebnf
lbrack := trivia "["
```

### `rbrack`

- live under: every profile (no `@profiles` gate)
- referenced by: [`ranged_signal_reference`](#ranged_signal_reference), [`signal_path_op`](#signal_path_op), [`packed_range`](#packed_range)
- emits: the default envelope (no `->` annotation)

```ebnf
rbrack := trivia "]"
```

### `comma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`parameter_declaration_sequence`](#parameter_declaration_sequence), [`parameter_declaration_group`](#parameter_declaration_group), [`port_list`](#port_list), [`port_group`](#port_group), [`genvar_declaration`](#genvar_declaration), [`module_instantiation`](#module_instantiation), [`parameter_override_list`](#parameter_override_list), [`port_connection_list`](#port_connection_list), [`net_declaration`](#net_declaration), [`event_separator`](#event_separator), [`assignment_target`](#assignment_target), [`repetition_expr`](#repetition_expr), [`concatenation_expr`](#concatenation_expr), [`enum_type`](#enum_type), [`struct_union_field`](#struct_union_field)
- emits: the default envelope (no `->` annotation)

```ebnf
comma := trivia ","
```

### `colon`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_body`](#generate_body), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`conditional_expr`](#conditional_expr), [`ranged_signal_reference`](#ranged_signal_reference), [`packed_range`](#packed_range)
- emits: the default envelope (no `->` annotation)

```ebnf
colon := trivia ":"
```

### `semi`

- live under: every profile (no `@profiles` gate)
- referenced by: [`design_item`](#design_item), [`package_declaration`](#package_declaration), [`package_item`](#package_item), [`module_declaration`](#module_declaration), [`module_item`](#module_item), [`generate_item`](#generate_item), [`generate_for`](#generate_for), [`parameter_declaration_statement`](#parameter_declaration_statement), [`import_declaration`](#import_declaration), [`typedef_declaration`](#typedef_declaration), [`genvar_declaration`](#genvar_declaration), [`module_instantiation`](#module_instantiation), [`net_declaration`](#net_declaration), [`continuous_assign`](#continuous_assign), [`statement`](#statement), [`always_ff_statement`](#always_ff_statement), [`struct_union_field`](#struct_union_field)
- emits: the default envelope (no `->` annotation)

```ebnf
semi := trivia ";"
```

### `question`

- live under: every profile (no `@profiles` gate)
- referenced by: [`conditional_expr`](#conditional_expr)
- emits: the default envelope (no `->` annotation)

```ebnf
question := trivia "?"
```

### `at`

- live under: every profile (no `@profiles` gate)
- referenced by: [`always_star_event`](#always_star_event), [`event_control_list`](#event_control_list)
- emits: the default envelope (no `->` annotation)

```ebnf
at := trivia "@"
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

### `less_equal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`always_ff_assignment_operator`](#always_ff_assignment_operator), [`assignment_operator`](#assignment_operator), [`relational_op`](#relational_op)
- emits: the default envelope (no `->` annotation)

```ebnf
less_equal := trivia "<="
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
- referenced by: [`import_declaration`](#import_declaration), [`port_connection`](#port_connection), [`always_star_event`](#always_star_event), [`multiplicative_op`](#multiplicative_op)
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

### `equals`

- live under: every profile (no `@profiles` gate)
- referenced by: [`generate_for`](#generate_for), [`parameter_declaration_head`](#parameter_declaration_head), [`parameter_declaration_tail`](#parameter_declaration_tail), [`continuous_assign`](#continuous_assign), [`assignment_operator`](#assignment_operator), [`enum_item`](#enum_item)
- emits: the default envelope (no `->` annotation)

```ebnf
equals := trivia "="
```

<!-- END DERIVED -->
