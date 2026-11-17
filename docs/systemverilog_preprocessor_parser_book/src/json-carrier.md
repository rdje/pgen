# The Json Carrier

This chapter explains how the sv_preprocessor parser carries AST shapes in the JSON dump: the two carrier kinds, how typed shapes and recursive-envelope shapes coexist, the object / array / string / scalar mapping, the absent-optional convention, and the determinism guarantee. It is the conceptual companion to [Top-Level Rules](rules-top-level.md), which enumerates the concrete per-rule shapes, and to [AST Envelope Structure](ast-envelope.md), which documents the outer `AstDumpPayload`.

> **Note:** The sv_preprocessor return-annotation campaign landed in a single comprehensive batch — **SVPP-Slice-1, 64 annotations across 27 rules** — followed by the `1.0.2` `SVPP-0001` correctness fix that lifted the inline `(kw_ifdef | kw_ifndef)` alternation into the named `pp_if_keyword` rule (taking the surface to **66 annotations across 28 rules**), the `1.0.3` POST-SV-AUDIT Category-A fix that corrected `macro_formals` from the raw `{first, rest}` envelope to the clean `[$2, $3::2*]` list (parser release `1.0.3`, schema version `3`; the count stayed **66 / 28** — only `macro_formals`'s annotation form changed `return_object` → `return_array`), the `1.0.5` `condition_text -> $text` addition (schema `4`, **67 / 29**), and the `1.0.7` `SVPP-0004` macro-default balanced-parentheses correction (schema `5`, adding `macro_default_paren_group` + `macro_default_group_atom` — **68 annotations across 31 rules**: 65 `return_object` + 1 `return_array` + 2 `return_scalar`); releases `1.0.8` and `1.0.9` took it to **112 annotations across 60 rules** (95 `return_object` + 3 `return_array` + 14 `return_scalar`), which `1.0.10` leaves unchanged — the count is derived on every release in the [Grammar Reference](grammar-reference.md). Every dispatcher and directive shape is typed; the remaining un-annotated rules (terminal/regex leaves like `identifier`, `macro_name`, `macro_body_text`, `unsigned_number`, `time_unit`, and the keyword/operator tokens) produce the recursive-envelope shape. The authoritative enumeration is `generated/systemverilog_preprocessor_return_annotations.json` (mirrored by the embedded inventory in `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` — same tuples; the contract-embedded copy omits only the cosmetic `raw_text` field).

## Two carrier kinds

Every node in the sv_preprocessor AST dump is carried in one of exactly two shapes.

### Typed shape (rules with a `-> ...` return annotation)

When a rule in `grammars/systemverilog_preprocessor.ebnf` carries a return annotation, the parser emits a typed JSON value derived from that annotation. For sv_preprocessor this takes three sub-forms:

1. **Root object with `type`.** Only `systemverilog_preprocessor_file` carries a `type` discriminator:

   ```json
   { "type": "systemverilog_preprocessor_file", "items": [ /* ... */ ] }
   ```

2. **`kind`-tagged dispatch object.** Every other sv_preprocessor dispatcher uses a `kind` discriminator (no `type`), reflecting the design choice of tightly-scoped per-rule dispatch. For example, `pp_item`:

   ```json
   { "kind": "define", "body": { /* pp_define shape */ } }
   ```

   Since `1.0.11` (schema `8`) every dispatch branch carries a `body`: `` `celldefine `` reads `{ "kind": "celldefine", "body": { "comment": [[], []] } }`, and a punctuation fragment reads `{ "kind": "lparen", "body": [[" "], "("] }`, its layout and its text. (Through `1.0.10` these were bare, `{ "kind": "celldefine" }`, and this page showed them so until `1.0.16`.) A few leaf discriminators are bare by nature: `{ "kind": "ifdef" }`, `{ "kind": "pull0" }`.

3. **Named-field object.** Single-sequence rules emit a flat object of named fields. For example, `pp_define` (real captured shape — see the worked example below):

   ```json
   { "name": [ [ " " ], "FOO" ], "formals": [], "body": { "fragments": [ /* ... */ ] }, "end": "\n" }
   ```

   `name` is `$2` of the `pp_define` sequence, the rule `macro_simple_name`, whose annotation `[$1, $3]` returns the two-element list `[ <layout>, "<text>" ]` rather than a bare string. The text is at index `[1]`. `end` is the string that ends the directive (since `1.0.11`).

There is **no** `binop_chain`-style expression carrier (the grammar is directive/line-oriented, not expression-precedence-oriented). As of release `1.0.7` / schema `5` the 68-annotation surface is **65 `return_object` + 1 `return_array`** (`macro_formals`, since `1.0.3`) **+ 2 `return_scalar`** (`condition_text -> $text` since `1.0.5`; `macro_default_group_atom` since the `1.0.7` `SVPP-0004` fix, which also added the `macro_default_paren_group` `return_object`). At `1.0.11` it was **101 `return_object` + 21 `return_scalar` + 3 `return_array`**, 125 annotations. All of this is history: the present totals are on [Top-Level Rules](rules-top-level.md), where a gate holds them to the inventory. Through `1.0.10`, from `1.0.9`, it was **95 `return_object` + 3 `return_array` + 14 `return_scalar`** — 112 annotations on 60 rules, listed rule by rule in the [Grammar Reference](grammar-reference.md).

### Recursive-envelope shape (rules without annotations)

When a rule has no return annotation, the parser emits a JSON value derived mechanically from the rule's grammar shape:

- A **terminal literal** or **regex literal** produces a JSON string of the matched text.
- A **rule reference** produces whatever shape that rule produces.
- A **sequence** `a b c` produces a JSON array `[<a-shape>, <b-shape>, <c-shape>]`.
- An **alternation** produces the matched branch's shape directly.
- A **quantified rule** (`x*`, `x+`) produces a JSON array of the per-iteration shapes.
- An **optional rule** (`x?`) produces the matched shape if matched, or `[]` if un-matched.

In sv_preprocessor the recursive-envelope shape is what you reach when you descend below the typed surface: `identifier` tokens, the `macro_default_text` runs, `p_unsigned_number`, `p_time_unit`, and the keyword/punctuation token rules. below.) The `body` field of any `{kind, body}` dispatch object is whatever shape the matched sub-rule produces — typed if that sub-rule is itself annotated, envelope otherwise.

> **Rule of thumb — un-annotated leaves are envelopes, not bare strings.** A field bound to an un-annotated rule (most importantly every identifier-valued field: `name`, `macro`, and the `macro_body_fragment` `"text"` atom's `body`, the list `[layout, text]`) surfaces as that rule's **recursive envelope**, not a bare JSON string..) The text is nested inside the envelope, reached by walking to the terminal. Do not assume `obj["name"]` is a string — the worked example below shows the real captured shape, where `name` is `[ [ " " ], "FOO" ]` (the trivia prefix at `[0]`, the identifier text `"FOO"` at `[1]`), not the string `"FOO"`.

## Object / array / string / scalar mapping

| JSON value | Produced by |
|---|---|
| Object `{...}` | A typed return annotation that is an object literal (`{type: "systemverilog_preprocessor_file", ...}`, `{kind: ...}`, `{name: ..., formals: ...}`, etc.). |
| Array `[...]` | A recursive-envelope sequence/quantified shape, **or** an un-matched optional field (`[]`), **or** a typed `return_array` — three on the surface since `1.0.9`: `macro_formal_list` (`macro_formals` until `1.0.17`; the clean flat `macro_formal[]` list, since `1.0.3` / schema `3`), `macro_simple_name` and `pragma_expression_list`, **or** the un-annotated-leaf envelope `[ <prefix>, "<text>" ]`. |
| String `"..."` | A matched terminal or regex leaf reached through an envelope (identifier text, literal text, keyword text). |
| `true` / `false` | A `BooleanLiteral` in a typed annotation. The sv_preprocessor surface (112 annotations at `1.0.10`) uses **no** boolean literals: 95 are object literals, 3 array literals (`macro_formals`, `macro_simple_name`, `pragma_expression_list`) and 14 scalars (five `$text` runs, seven positional pass-throughs such as `ifdef_or -> $1`, and the two `implication_op` strings `"->"` and `"<->"`). |
| Number | A `NumberLiteral` typed transform. Not used by the current sv_preprocessor surface. |
| `null` | A `NullLiteral`. **Not used** by the current sv_preprocessor surface — absent optional fields are carried as the empty array `[]`, never `null` (verified empirically; see below). |

Two sv_preprocessor-specific points consumers must internalize:

- **Absent optionals are `[]`, never `null`.** Verified empirically against the live parser: for the input `` `define MAX`` (a bare define with neither a formal list nor a body), the captured `pp_define` shape is

  ```json
  { "name": [ [ " " ], "MAX" ], "formals": [], "body": [] }
  ```

  A `` `define `` with no formal list has `formals: []`, and one with no text has `body: []`: an absent part is the empty array. Likewise an empty `` `ifdef X`` / `` `endif`` block captures `{ "elsif_branches": [], "else_branch": [] }` and a `pp_if_branch` with no trailing directive text captures `"tail": []`. Test for an empty array, not for `null` or a missing key.

- **The formal list is a clean flat array.** Its rule is `macro_formal_list` (`macro_formals` until `1.0.17`). Since release `1.0.3` / schema `3` it is a flat `macro_formal[]` array; since `1.0.17` a formal after the first also holds `comma`, the comma before it, and the list's parentheses are the `` `define ``'s `formals_open` and `formals_close`. A pragma's expression list is flat the same way. The atom/fragment lists (`condition_expr.atoms`, `macro_default_value.atoms`, `macro_body.fragments`) are likewise plain `x+`-style arrays of typed atom objects. At ≤ release `1.0.2` / schema `2` `macro_formals` instead used the raw `{first: <leading macro_formal>, rest: <raw [[comma, macro_formal], …] iteration>}` separator envelope — a Category-A raw-envelope misuse that forced consumers to descend through the `comma` separator wrap. It was corrected to the flat list in `1.0.3` / schema `3` (POST-SV-AUDIT.2.1, `PGEN-POST-SV-AUDIT-0002`), mirroring the SystemVerilog grammar's slice-58 list flatten; see [Walking the AST](walking-the-ast.md#iterating-the-macro_formal_list-list) and the schema-`3` row of [Schema Versioning](schema-versioning.md).

## Worked example: a single define directive

Input:

```systemverilog
`define FOO 1
```

(`` printf '`define FOO 1\n' ``). This is the real captured output of the live `systemverilog_preprocessor` parser — the `content.Json` of the parsed `AstDumpPayload.dump_json` (there is no `root` field; the string parses to the parser's node `{content: {Json}, rule_name, span}`, see [AST Envelope Structure](ast-envelope.md)):

```json
{
  "type": "systemverilog_preprocessor_file",
  "items": [
    {
      "kind": "define",
      "body": {
        "keyword": [ [], "`define" ],
        "name": [ [ " " ], "FOO" ],
        "formals": [],
        "body": {
          "fragments": [
            { "kind": "text", "body": [ [ " " ], "1" ] }
          ]
        },
        "end": "\n"
      }
    }
  ]
}
```

Carrier walk:

- The root is the **typed root object** `{ "type": "systemverilog_preprocessor_file", "items": [ … ] }`.
- `items` is a **recursive-envelope array** (the `pp_item*` iteration) with one element.
- That element is a **`kind`-tagged dispatch object** `{ "kind": "define", "body": { … } }` — the `pp_item` `"define"` branch.
- The outer `body` is the **named-field object** for `pp_define`: `{ "keyword": …, "name": …, "formals": …, "body": …, "end": … }`. `keyword` is the directive's own word as a token (since `1.0.17`; nothing stands before it here, so its layout is `[]`). `end` is the string that ends the directive, here the newline (since `1.0.11`; this page showed the tree without it until `1.0.16`).
- `name` is **not** the bare string `"FOO"`. It is the two-element list the rule `macro_simple_name` returns: `[ [ " " ], "FOO" ]`. The leading `[ " " ]` is the inline-trivia prefix (the space after `` `define``); the identifier text `"FOO"` is at index `[1]`. A robust consumer walks to the terminal string rather than indexing a fixed depth (see [Walking the AST](walking-the-ast.md#identifier-and-text-extraction)).
- `formals` is an **empty array** (`[]`) because the macro has no formal list — the absent-part convention.
- The inner `body` (the `pp_define` `body` field) is the typed `macro_body` object `{ "fragments": [ … ] }`.
- `fragments` is a **recursive-envelope array** (the `macro_body_fragment+` iteration) with one element: `{ "kind": "text", "body": [ [ " " ], "1" ] }` — the `macro_body_fragment` `"text"` branch. Its `body` is the list `[ [ " " ], "1" ]`, the layout before the fragment and then its text; the replacement text `"1"` is at index `[1]`.

The per-rule field names come straight from the live inventory's `normalized_text`; the value shapes above are the real captured output of `generated/systemverilog_preprocessor_parser.rs` for this input. This grounds the rule of thumb: an un-annotated identifier-or-text field is the leaf rule's recursive envelope, not a bare string — confirm structure against the inventory and the live parser, never assume a scalar. See [Single Define](examples-single-define.md) for the end-to-end worked example.

## No expression cascade

A consumer coming from the VHDL or rtl_frontend books should note: there is **no `binop_chain` carrier** here. A macro's default value (`atoms`) and a macro body (`fragments`) are flat lists in source order; since `1.0.11` a default may nest groups (`paren_group`, `square_group`, `curly_group`).

One construct is a parsed tree: the IEEE 1800-2023 condition `` `ifdef ( … ) ``, whose `expression` is built of `{kind: "binary", operator, left, right}`, `{kind: "not", operand}` and `{kind: "group", expression}` nodes ([Top-Level Rules](rules-top-level.md#family-the-1800-2023-condition-expression-sv_2023--sv_2023_tolerant)). This parser evaluates no condition; that is the expansion stage's work.

Through schema `6` an `` `elsif `` condition was `condition_expr`, a flat list of `condition_atom` objects. Release `1.0.9` (schema `7`) removed both rules, and this section described them until `1.0.16`.

## Determinism

The AST dump is **byte-deterministic** for a given input + parser-release version:

- Object keys are emitted in canonical (alphabetical) order.
- Number formatting is canonical.
- No embedded timestamps or hashes.
- Whitespace is configurable via `AstDumpOptions.pretty` (compact vs pretty-printed), but the underlying JSON value is identical.

Re-running the parse on the same input produces an identical JSON value. This is a **hard guarantee** of the schema. Any non-determinism is a bug — report it via `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`.

## Un-annotated-on-purpose rules

Some rules remain un-annotated by design — terminal/regex leaves (`identifier`, `p_identifier`, `bt_identifier`, `p_unsigned_number`, `quoted_string`, `angle_path`, `p_time_unit`, the keyword and punctuation tokens) and the line-oriented literal-text runs (`macro_default_text`, `non_directive_text`, `directive_comment_tail`). Their text is reachable through the recursive-envelope walk from the nearest typed parent (e.g. `include_path.kind == "quoted"` → `text` is the matched quoted-string envelope; `macro_body_fragment.kind == "text"` → `body` is the list `[layout, text]`).

## How to read the annotation text

The `normalized_text` field of each inventory entry is the EBNF `-> ...` clause:

- `$N` — positional reference to the Nth body element (1-indexed).
- `{field: value, ...}` — typed object literal (`annotation_type: "return_object"`, the form of most of this grammar's annotations).
- `[v1, v2, ...]` — array literal.
- `"text"` — string literal.

The full annotation-language grammar is `docs/contracts/PGEN_RETURN_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md`. The per-rule shapes those annotations produce are tabulated in [Top-Level Rules](rules-top-level.md).
