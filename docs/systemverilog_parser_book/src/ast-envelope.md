# AST Envelope Structure

The PGEN SystemVerilog parser produces a JSON AST through `parse_grammar_profile_ast_dump_named`. This chapter documents the top-level structure of that JSON.

## The envelope

The AST-dump host entry points (the generic
`parse_grammar_profile_ast_dump*` family and the named-result form
`parse_grammar_profile_ast_dump_named`) return — on success — an
`AstDumpPayload`, defined in `rust/src/embedding_api.rs` (the
authoritative API contract is `rust/docs/EMBEDDING_API_CONTRACT.md`). It
is a **canonical-JSON payload string plus truncation metadata** — it has
**exactly four fields**:

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api AstDumpPayload -->
```rust
pub struct AstDumpPayload {
    pub dump_json: String,
    pub truncated: bool,
    pub full_bytes: usize,
    pub emitted_bytes: usize,
}
```
<!-- END DERIVED svpp_contract_reference.py -->

- `dump_json`: canonical (key-sorted) JSON, the parser's node for the entry rule.
- `truncated`: true when `max_ast_bytes` was exceeded; `dump_json` then holds the truncation envelope and not the tree.
- `full_bytes`: the byte length of the whole encoded tree, before any truncation.
- `emitted_bytes`: the byte length placed in `dump_json`.

`dump_json` is a **JSON string you must parse** (e.g.
`serde_json::from_str`). What it parses to is the parser's node for the
entry rule, not the tree itself:

```json
{ "content": { "Json": { "type": "systemverilog_file", "source_text": [ ] } },
  "rule_name": "systemverilog_file",
  "span": { "start": 0, "end": 19 } }
```

The `systemverilog_file` **root object** that this book's per-rule
chapters describe is `content.Json`; `rule_name` names the entry rule and
`span` is the byte range it read (for `module m; endmodule` and a newline, 0 to 19: the last newline is not in it). Through release `1.0.246` this page said
the string parses to the root object itself. Run as written, the book's
minimal example then read `Null` at the top-level `type`
(`SV-CORPUS-GRAD.13c.2v.38`); that example is now compiled and run, see
[Minimal Module](examples-minimal-module.md). There is no `root` /
`schema_version` / `grammar` / `profile` field on `AstDumpPayload` itself:
the AST-dump schema version is pinned from the contract
([Schema Versioning](schema-versioning.md)) and, since embedding API
`2.4.0`, compared with the one the library publishes
(`parser_embedding_api_contract().family_contracts["systemverilog"]`,
see [Walking the AST](walking-the-ast.md#schema-version-aware-walking));
the grammar and the profile are the ones the caller named.

When `truncated` is `true`, `dump_json` is **not** the AST — it is a
deterministic truncation diagnostic envelope carrying
`pgen_dump_contract_version` (currently `1`),
`kind: "pgen_ast_dump_truncation"`, `truncated: true`,
`dump_kind: "parser_return_ast"`, `max_bytes`, `full_bytes`, and
`reason`. Consumers must check `truncated` (or, equivalently, the
presence of `pgen_dump_contract_version` / `kind ==
"pgen_ast_dump_truncation"` in the parsed `dump_json`) before treating
`dump_json` as a SystemVerilog AST. If `max_ast_bytes` is too small to
fit even the diagnostic envelope, the API returns `E_INVALID_LIMITS`.
The downstream integration contract
`docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md`
("Contract Identity" + "Schema Versioning") is the authoritative
restatement of this for consumers.

The parsed `dump_json` is what this book's per-rule chapters describe.

## The root rule

The SystemVerilog grammar root is the `systemverilog_file` rule (the
parser-generation default and the embedding-API entry). It is
**typed** — it wraps the `source_text` body:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: systemverilog_file | prose-read-at: 449372a77eeb -->
```ebnf
@profile_alias: { "2017": sv_2017, "ieee1800-2017": sv_2017, "ieee_1800_2017": sv_2017 }
@profile_alias: { "2023": sv_2023, "ieee1800-2023": sv_2023, "ieee_1800_2023": sv_2023 }
@profile_alias: { "1364-2005": verilog_2005, "ieee1364-2005": verilog_2005, "ieee_1364_2005": verilog_2005 }
@branch_policy: priority_first
@priority: [12, 3, 2, 1, 1]
@coverage_target: 4
@critical_path: true
@entry: true
systemverilog_file := trivia source_text trivia
                   -> {type: "systemverilog_file", source_text: $2}
```
<!-- END DERIVED svpp_contract_reference.py -->

```json
{ "type": "systemverilog_file", "source_text": [ /* source_text_item shapes */ ] }
```

Dispatch on `root["type"] == "systemverilog_file"`, then iterate
`root["source_text"]` (a flat array of typed `source_text_item`
shapes, each carrying a `kind` discriminator).

## Two carrier kinds: typed and recursive-envelope

Per-rule, the AST dump produces JSON in one of two shapes:

### Typed shape (rules with return annotations)

When a grammar rule carries a `-> {...}` return annotation, the rule produces a typed JSON object:

```json
{
  "type": "<rule-family>",
  "kind": "<specific-shape>",
  "...": "..."
}
```

Examples (from the regex parser, for shape illustration; SV typed shapes will land per-slice):

```json
{"type": "atom", "kind": "literal", "value": "a"}
{"type": "anchor", "kind": "start_of_line"}
{"type": "escape", "kind": "shorthand", "char": "d"}
```

The annotation campaign (see [Changelog Index](changelog-index.md)) lands these typed shapes one rule at a time.

### Recursive envelope shape (rules without annotations)

When a grammar rule has no return annotation, the rule produces a JSON value derived from its grammar shape:

- A **terminal literal** produces a JSON string of the matched text.
- A **regex literal** produces a JSON string of the matched text.
- A **rule reference** produces whatever shape that rule produces.
- A **sequence** produces a JSON array of the per-element shapes.
- An **alternation** produces the matched branch's shape directly.
- A **quantified rule** (e.g. `expr*`, `expr+`) produces a JSON array of the per-iteration shapes.
- An **optional rule** (`expr?`) produces either the matched shape (if matched) or `[]` (if un-matched).

For a 3-element sequence rule like `a b c`, the envelope shape is `[<a-shape>, <b-shape>, <c-shape>]`.

## Typed shapes and arrays in one tree

The tree holds typed objects, and arrays where a rule has no annotation. One walk reads both:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-generic -->
```rust
/// Every `kind` in a tree: the generic walk. An object is a typed shape, an array is a list
/// (or an untyped sequence), a string is text. An object's fields come sorted by name; an
/// array keeps the order of the source.
fn kinds(node: &serde_json::Value, out: &mut Vec<String>) {
    match node {
        serde_json::Value::Object(fields) => {
            if let Some(kind) = fields.get("kind").and_then(|kind| kind.as_str()) {
                out.push(kind.to_string());
            }
            for value in fields.values() {
                kinds(value, out);
            }
        }
        serde_json::Value::Array(items) => items.iter().for_each(|item| kinds(item, out)),
        _ => {} // a string is text; a bool, a number or null is a value an annotation wrote
    }
}
```
<!-- END DERIVED svpp_contract_reference.py -->

See [Walking the AST](walking-the-ast.md) for a walker that reads names out of the typed shapes.

## Determinism

The AST dump is **deterministic** for a given input + parser-release version:

- Object keys are emitted in canonical (alphabetical) order.
- Number formatting is canonical (no trailing zeros for integers, etc.).
- Whitespace is configurable via `AstDumpOptions.pretty` (compact vs pretty-printed) but the underlying JSON value is the same.

Any non-determinism in the dump is a bug — please report via `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`.

## Truncation

If `AstDumpOptions.max_ast_bytes` is set and the encoded JSON exceeds it, the dump is truncated and `truncated: true` is set on the payload. The truncated payload is still valid JSON (the truncation happens at a node boundary). Consumers should check the `truncated` flag and either bail or note the truncation.
