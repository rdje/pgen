# The Json Carrier

This chapter explains how the VHDL parser carries AST shapes in the JSON dump: the two carrier kinds, how typed shapes and recursive-envelope shapes coexist, the object / array / string / scalar mapping, and the determinism guarantee. It is the conceptual companion to [Top-Level Rules](rules-top-level.md), which enumerates the concrete per-rule shapes.

> **Note:** The VHDL return-annotation campaign landed in a single comprehensive batch — VHDL-Slice-1 (249 annotations / 110 rules, parser release `1.0.1`, schema version `1`); the `1.0.2` `VHDL-0001` correctness fix then added the named `adding_operator` / `multiplying_operator` operator rules (256 annotations / 112 rules, schema `2`); the `1.0.3` POST-SV-AUDIT.2.3 Category-A batch corrected 17 list shapes to clean flat arrays with the inventory **unchanged**, bringing the **current** surface to **256 annotations across 112 rules** (parser release `1.0.3`, schema version `3`). Almost every load-bearing rule is typed; the remaining un-annotated rules (terminal/regex leaves and a few utility rules) produce the recursive-envelope shape described in [AST Envelope Structure](ast-envelope.md). The authoritative enumeration is `generated/vhdl_return_annotations.json` (mirrored by the embedded inventory in `rust/test_data/ast_shape_contract/vhdl_v1.json`).

## Two carrier kinds

Every node in the VHDL AST dump is carried in one of exactly two shapes.

### Typed shape (rules with a `-> ...` return annotation)

When a rule in `grammars/vhdl.ebnf` carries a return annotation, the parser emits a typed JSON value derived from that annotation. For VHDL this takes three sub-forms:

1. **Root object with `type`.** Only `vhdl_file` carries a `type` discriminator at the dispatch level:

   ```json
   { "type": "vhdl_file", "design_units": [ /* ... */ ] }
   ```

2. **`kind`-tagged dispatch object.** Most VHDL dispatch rules use a `kind` discriminator (no `type`), reflecting the design choice of tightly-scoped per-rule dispatch. For example, `design_unit`:

   ```json
   { "kind": "entity", "body": { /* entity_declaration shape */ } }
   ```

3. **Named-field object.** Single-sequence rules emit a flat object of named fields. For example, `entity_declaration` for `entity e is end e;` (real captured shape — see [Worked Example: Minimal Entity](examples-minimal-entity.md)):

   ```json
   { "name": [ [], "e" ], "items": [], "end_label": [ [], "e" ] }
   ```

   `name` and `end_label` are `$2` / `$7` of the `entity_declaration`
   sequence, both bound to the **un-annotated** `identifier` rule, so
   they carry that rule's recursive envelope `[ <prefix>, "<text>" ]`
   rather than a bare string. The text is at index `[1]`. When the
   optional trailing label is omitted, `end_label` is `[]`.

The `binop_chain` expression rules combine forms 1 and 3 — they carry both a `type` and a `level` plus the operand fields (see [the expression family](#the-expression-family-binop_chain)).

### Recursive-envelope shape (rules without annotations)

When a rule has no return annotation, the parser emits a JSON value derived mechanically from the rule's grammar shape:

- A **terminal literal** or **regex literal** produces a JSON string of the matched text.
- A **rule reference** produces whatever shape that rule produces.
- A **sequence** `a b c` produces a JSON array `[<a-shape>, <b-shape>, <c-shape>]`.
- An **alternation** produces the matched branch's shape directly.
- A **quantified rule** (`x*`, `x+`) produces a JSON array of the per-iteration shapes.
- An **optional rule** (`x?`) produces the matched shape if matched, or `[]` if un-matched.

In VHDL, the recursive-envelope shape is what you reach when you descend below the typed surface: VHDL identifier tokens, physical / bit-string / string / character literals, and the few utility rules that have no per-rule annotation. The `body` field of any `{kind, body}` dispatch object is whatever shape the matched sub-rule produces — typed if that sub-rule is itself annotated (it usually is), envelope otherwise.

## Object / array / string / scalar mapping

| JSON value | Produced by |
|---|---|
| Object `{...}` | A typed return annotation that is an object literal (`{kind: ...}`, `{name: ..., subtype: ...}`, `{type: "binop_chain", ...}`, etc.). |
| Array `[...]` | A recursive-envelope sequence/quantified shape, **or** an un-matched optional field (`[]`), **or** a clean flat separated-list rule value (schema `3`; the 14 bare-list Category-A rules are top-level arrays), **or** the trailing `rest` iteration of an `aggregate` / `target`-aggregate list. |
| String `"..."` | A matched terminal or regex leaf (identifier text, literal text, keyword text reached through an envelope). |
| `true` / `false` | A `BooleanLiteral` in a typed annotation. VHDL's 263-annotation surface (at `1.0.8`) uses no boolean literals: 249 annotations are object literals and 14 are array literals (counted in the [Grammar Reference](grammar-reference.md)). |
| Number | A `NumberLiteral` typed transform. Not used by the current VHDL surface. |
| `null` | A `NullLiteral`. Not used by the current VHDL surface — absent optional fields are carried as the empty array `[]`, not `null`. |

Two VHDL-specific points consumers must internalize:

- **Absent optionals are `[]`, never `null`.** A `signal_declaration` with no initializer emits `"default": []`. A bare `return;` emits `"value": []`. Test for an empty array, not for `null` or a missing key.
- **Separated lists are clean flat arrays (schema `3`).** As of the `1.0.3` POST-SV-AUDIT.2.3 Category-A batch, separated lists (`identifier_list`, `selected_name`, `association_list`, `library_clause`, `use_clause`, `parameter_list`, `choices`, `enumeration_type_definition`, `generic_interface_list`, `port_interface_list`, `index_constraint`, `sensitivity_list`, `actual_parameter_part`, `aggregate_choice_list`) emit a **clean flat array** of the element type in source order — the canonical extraction-spread `[$F, $R::2*]` idiom (the semantically-irrelevant single-token `,` / `;` / `.` / `|` separator is dropped); the `target` aggregate branch and the two `aggregate` branches carry the cleaned list in `items` / `rest`. At ≤ `1.0.2` / schema `2` these rules emitted the raw `{first: <head>, rest: <iteration-of-the-(sep X)*-tail>}` carrier where `rest` was a recursive-envelope array a consumer had to descend through the separator wrap to read; a schema-`2` consumer must repin to schema `3` and treat the value (or its element field) as a flat array. (The `1.0.3` batch is a clean Category-A shape improvement — no `<invalid_sequence_access>`, no inline alternation — tracked via `docs/POST_SV_AUDIT_LEDGER.md` and the contract, not the bug ledger; see [Schema Versioning](schema-versioning.md).)

## Worked example: a minimal entity

Input:

```vhdl
entity e is end e;
```

Carrier walk:

- The root is the **typed root object** `{ "type": "vhdl_file", "design_units": [ … ] }`.
- `design_units` is a **recursive-envelope array** (the `design_unit*` iteration) with one element.
- That element is a **`kind`-tagged dispatch object** `{ "kind": "entity", "body": { … } }`.
- `body` is the **named-field object** for `entity_declaration`: `{ "name": [ [], "e" ], "items": [], "end_label": [ [], "e" ] }`.
- `name` is the **recursive envelope of the un-annotated `identifier` rule** (`[ <prefix>, "e" ]`), not a bare string — the identifier text is at index `[1]`.
- `items` is an **empty array** (`entity_declarative_item*` matched zero items).
- `end_label` is the same `identifier` envelope when the optional trailing label is present (`[ [], "e" ]`), or `[]` when it is omitted (`entity e is end;`) — never `null`.

The per-rule field names come straight from the live inventory's `normalized_text`; the value shapes above are the real captured output of `generated/vhdl_parser.rs`. See [Worked Example: Minimal Entity](examples-minimal-entity.md) for the pinned end-to-end production AST and the text-extraction rule of thumb.

## The expression family (`binop_chain`)

The five expression-precedence rules (`expression` → `relation` → `simple_expression` → `term` → `factor`) all carry the same `binop_chain` carrier so a single consumer fold handles the whole tree:

```json
{ "type": "binop_chain", "level": "logical", "lhs": <relation-shape>, "rest": [ [ {"kind": "and"}, <relation-shape> ] ] }
```

`lhs` is the leading operand (itself a `binop_chain` of the next-tighter level, bottoming out at a typed `primary`). `rest` is a **clean** array of `[op-envelope, operand]` entries — one per operator, `[]` when none — where the op-envelope is the typed `{kind: …}` object at **every** level (`logical_operator` / `relational_operator` / `adding_operator` / `multiplying_operator`); as of the `1.0.2` `VHDL-0001` fix (schema `2`) it is never `"<invalid_sequence_access>"`. For `simple_expression` there is an additional leading `sign` field (`[]` when no unary `+`/`-`). Consumers fold `rest` left-associatively onto `lhs`, reading the operator from `op-envelope.kind`. The full level/field/operator table is in [Top-Level Rules](rules-top-level.md#family-expressions--the-binop_chain-contract); the fold code is in [Walking the AST](walking-the-ast.md) and the real captured shape is in [Binary Addition](examples-binary-addition.md).

> ⛔ **A known wrong tree, a unary plus** (measured 2026-12-22 on the interpreter and on the released parser,
> `ENGINE-UNIVERSAL-SERVICES.189`). `simple_expression`'s `sign` is `[[], "-"]` for `-a` and `[]` without a sign. For
> `+a` it is a whole `binop_chain` object, `{type: "binop_chain", level: "additive", sign: [[], "+"], lhs:
> "<invalid_sequence_access>", rest: "<invalid_sequence_access>"}`. The engine gives the first alternative of the
> group `(plus | minus)` the rule's own template. Until the repair ships in a VHDL release, read a `sign` that is an
> object as a plus.

## Determinism

The AST dump is **byte-deterministic** for a given input + parser-release version:

- Object keys are emitted in canonical (alphabetical) order.
- Number formatting is canonical.
- No embedded timestamps or hashes.
- Whitespace is configurable via `AstDumpOptions.pretty` (compact vs pretty-printed), but the underlying JSON value is identical.

Re-running the parse on the same input produces an identical JSON value. This is a **hard guarantee** of the schema. Any non-determinism is a bug — report it via `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`.

## Un-annotated-on-purpose rules

Some rules remain un-annotated by design — typically terminal/regex leaves (identifiers, `physical_literal`, `bit_string_literal`, `string_literal`, `character_literal`) and utility rules whose envelope shape is already the most useful representation. Their text is reachable through the recursive-envelope walk from the nearest typed parent (e.g. `literal.kind == "string"` → `body` is the matched string-literal text).

## How to read the annotation text

The `normalized_text` field of each inventory entry is the EBNF `-> ...` clause:

- `$N` — positional reference to the Nth body element (1-indexed).
- `{field: value, ...}` — typed object literal.
- `[v1, v2, ...]` — array literal.
- `"text"` — string literal.

The full annotation-language grammar is `docs/contracts/PGEN_RETURN_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md`. The per-rule shapes those annotations produce are tabulated in [Top-Level Rules](rules-top-level.md).
