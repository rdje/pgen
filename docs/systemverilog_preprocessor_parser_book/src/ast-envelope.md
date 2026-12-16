# AST Envelope Structure

The PGEN sv_preprocessor parser produces a JSON AST through `parse_grammar_profile_ast_dump_named` (grammar `"systemverilog_preprocessor"`). This chapter documents the top-level structure of that JSON.

## The envelope

The AST-dump host entry points (the generic
`parse_grammar_profile_ast_dump*` family and the named-result form
`parse_grammar_profile_ast_dump_named`) return — on success — an
`AstDumpPayload`, defined in `rust/src/embedding_api.rs` (the
authoritative API contract is `rust/docs/EMBEDDING_API_CONTRACT.md`). It
is a **canonical-JSON payload string plus truncation metadata** — it has
**exactly four fields**:

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api AstDumpPayload -->
<!-- END DERIVED svpp_contract_reference.py -->

- `dump_json`: canonical (key-sorted) JSON, the parser's node for the entry rule.
- `truncated`: true when `max_ast_bytes` was exceeded; `dump_json` then holds the truncation envelope and not the tree.
- `full_bytes`: the byte length of the whole encoded tree, before any truncation.
- `emitted_bytes`: the byte length placed in `dump_json`.

`dump_json` is a **JSON string you must parse** (e.g.
`serde_json::from_str`). What it parses to is the parser's node for the
entry rule, not the tree itself:

```json
{ "content": { "Json": { "type": "systemverilog_preprocessor_file", "items": [ ] } },
  "rule_name": "systemverilog_preprocessor_file",
  "span": { "start": 0, "end": 14 } }
```

The `systemverilog_preprocessor_file` **root object** that this book's
per-rule chapters describe is `content.Json`; `rule_name` names the entry
rule and `span` is the byte range it read. (Through `1.0.16` this page
said the string parses to the root object itself. Run as written, the
book's examples then read `Null` at the top-level `type`; they are now
compiled and run, see [Walking the AST](walking-the-ast.md).) There is no
`root` / `schema_version` / `grammar` / `profile` field on
`AstDumpPayload` itself: the AST-dump schema version is pinned from the
contract ([Schema Versioning](schema-versioning.md)), and the grammar and
the profile are the ones the caller named.

**A deep input needs a reader without a depth limit.** `serde_json::from_str`
stops at 128 levels of JSON (`recursion limit exceeded`), and a dump reaches
them at 30 nested conditionals, which the parser
accepts. Make a `serde_json::Deserializer::from_str(&dump_json)`, call
`disable_recursion_limit()` on it (feature `unbounded_depth` of
`serde_json`) and read the value with `serde_json::Value::deserialize`.

When `truncated` is `true`, `dump_json` is **not** the AST — it is a
deterministic truncation diagnostic envelope carrying
`pgen_dump_contract_version` (currently `1`),
`kind: "pgen_ast_dump_truncation"`, `truncated: true`,
`dump_kind: "parser_return_ast"`, `max_bytes`, `full_bytes`, and
`reason`. Consumers must check `truncated` (or, equivalently, the
presence of `pgen_dump_contract_version` / `kind ==
"pgen_ast_dump_truncation"` in the parsed `dump_json`) before treating
`dump_json` as a systemverilog_preprocessor AST. If `max_ast_bytes` is
too small to fit even the diagnostic envelope, the API returns
`E_INVALID_LIMITS`. The downstream integration contract
`docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`
("AST Envelope and pp_item Dispatch") is the authoritative restatement
of this for consumers.

The `content.Json` of the parsed `dump_json` is what this book's per-rule chapters describe.

## The root rule

The sv_preprocessor grammar root is `systemverilog_preprocessor_file`:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: systemverilog_preprocessor_file | prose-read-at: 4dbe515584c2 -->
<!-- END DERIVED svpp_contract_reference.py -->

`systemverilog_preprocessor_file` produces the object `{type: "systemverilog_preprocessor_file", items}`; `items` is the list of zero or more typed `pp_item` objects. (`refused_top_level?` puts nothing in the tree.)

## pp_item dispatch

`pp_item` is the primary top-level dispatcher. It is an 18-kind `kind`-tagged shape covering every preprocessor line form (10 kinds through `1.0.7`; release `1.0.8` added the eight kinds of the seven clause-22 directives the grammar had not derived). Since `1.0.15` the sixteen directive kinds are the alternatives of `pp_directive`, which `pp_item` enters behind one look-ahead:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pp_item pp_directive directive_ahead | prose-read-at: b8e1eaef0e60 -->
<!-- END DERIVED svpp_contract_reference.py -->

Each branch produces an object with:

- `kind` — one of: `"define"`, `"undef"`, `"include"`, `"timescale"`, `"default_nettype"`, `"celldefine"`, `"endcelldefine"`, `"resetall"`, `"undefineall"`, `"unconnected_drive"`, `"nounconnected_drive"`, `"pragma"`, `"line"`, `"begin_keywords"`, `"end_keywords"`, `"conditional"`, `"non_directive_line"`, `"blank_line"`.
- `body` — the child shape for that branch, on every branch since `1.0.11`.

A typical consumer dispatch:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-dispatch -->
<!-- END DERIVED svpp_contract_reference.py -->

The catch-all arm is exactly where a walker written against schema `5` meets release `1.0.8`: the eight clause-22
kinds are new values of `kind`, so a walker that treats an unknown kind as unreachable must be updated before it
reads schema-`6` output — one reason `1.0.8` bumped the schema (see [Schema Versioning](schema-versioning.md)).

Schema `7` (release `1.0.9`) adds no `pp_item` kind, but a CONDITIONAL GROUP's items may now hold
`{kind: "malformed_directive", body: {text}}` (a group line that does not parse, recorded whole), an `` `elsif `` branch
is `{macro, tail, items}` (no longer `{condition: {atoms}}`), a condition `macro` may be an object (a macro usage, or
under `sv_2023` an expression) instead of the identifier envelope, and a `non_directive_line` may end mid-line, before a
directive. A walker that matches `pp_item` kinds needs no new arm; one that walks conditional groups or reads
`elsif` conditions does — see [Top-Level Rules](rules-top-level.md).

## Conditional-compilation tree

`pp_conditional` describes the recursive `` `ifdef / `elsif / `else / `endif`` (and `` `ifndef``) chain. The body is a typed shape mirroring the grammar's recursive layout. The `` `ifdef``/`` `ifndef`` polarity is a typed `pp_if_keyword` object — `pp_if_branch.keyword` is `{kind: "ifdef"}` or `{kind: "ifndef"}` as of the `1.0.2` `SVPP-0001` correctness fix (was the malformed `<invalid_sequence_access>` object at `1.0.1` / schema `1`; see [Schema Versioning](schema-versioning.md) and the [Conditional Compilation](examples-conditional.md) worked example). See [Walking the AST](walking-the-ast.md) for the full tree shape.

## macro_body fragment dispatch

`pp_define` bodies (the macro replacement text) are tokenized into a `macro_body_fragment` list with **12** `kind`-tagged kinds: `line_continuation`, `token_paste`, `stringize`, `escaped_quote`, `directive`, `macro_reference`, `text`, `lparen`, `rparen`, `comma`, `question`, `colon`, each `{kind, body}` since `1.0.11`. The separate `macro_default_atom` dispatcher (macro-formal default values) has six `kind`-tagged leaf atoms and three matched pairs, `paren_group`, `square_group` and `curly_group` (`{kind, open, atoms, close}`). The typed surface (125 annotations across 68 rules at `1.0.11`, counted in the [Grammar Reference](grammar-reference.md)) covers all of these; the authoritative per-branch enumeration is in [Top-Level Rules](rules-top-level.md) and the live inventory `generated/systemverilog_preprocessor_return_annotations.json`.

## Two carrier kinds: typed and recursive-envelope

Per-rule, the AST dump produces JSON in one of two shapes:

- **Typed shape** — rules with `-> {...}` annotations (pp_item dispatch, all directive bodies, conditional-compilation tree, macro_body fragments).
- **Recursive-envelope shape** — rules without annotations produce a JSON value derived from grammar shape (sequence → array, alternation → matched-branch shape, etc.).

The typed surface covers all load-bearing dispatchers. Identifier-leaf and whitespace-leaf rules remain envelope-shaped strings.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-generic -->
<!-- END DERIVED svpp_contract_reference.py -->

See [Walking the AST](walking-the-ast.md) for the full walker pattern.

## Determinism

The AST dump is **deterministic** for a given input + parser-release version:

- Object keys are emitted in canonical (alphabetical) order.
- Number formatting is canonical (no trailing zeros for integers, etc.).
- Whitespace is configurable via `AstDumpOptions.pretty` (compact vs pretty-printed) but the underlying JSON value is the same.

Any non-determinism in the dump is a bug — please report via `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`.

## Truncation

If `AstDumpOptions.max_ast_bytes` is set and the encoded JSON exceeds it, the dump is truncated and `truncated: true` is set on the payload. The truncated payload is still valid JSON (the truncation happens at a node boundary). Consumers should check the `truncated` flag and either bail or note the truncation.
