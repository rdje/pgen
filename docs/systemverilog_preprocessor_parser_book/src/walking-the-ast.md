# Walking the AST

This chapter is a walker for the tree this parser builds, for a downstream consumer reading the AST-dump JSON.

> **Every Rust block on this page is compiled and run.** A script copies the blocks from one test module, `rust/src/families/systemverilog/svpp_book_calls.rs`, which the family's tests build against the parser and run on a source that holds one line of every item kind. The doctrine `SVPP-CONTRACT-REFERENCE` refuses a commit in which this page and that file differ. Through release `1.0.16` the code here was typed by hand and described the tree of several releases earlier: it listed ten of the eighteen item kinds, read an `` `elsif `` condition from a `condition` field that release `1.0.9` replaced by `macro`, and its text helper returned the white space before a name instead of the name.

## The dual-shape walker

The tree mixes two shapes. A **typed shape** is a JSON object, tagged `kind` (or `type` at the root). An **envelope** is a JSON array: a list of items, or a token `[layout, "text"]`. A walker therefore dispatches on the JSON value's own kind first. The generic walk below visits every node and collects each `kind` it meets:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-generic -->
<!-- END DERIVED svpp_contract_reference.py -->

It needs no knowledge of the grammar, and it reaches every nested conditional, fragment and atom.

## Why the unknown-shape fallback matters

A release can add a `kind`. Release `1.0.8` added eight item kinds, and `1.0.11` added two kinds of default atom. A walker that panics on a kind it does not name breaks at such a release. A walker that silently ignores it loses text without saying so. The dispatcher of the next section does neither: its last arm records the unknown kind and goes on, and the test behind this page asserts that the record is empty on a source holding every kind. When a release adds a kind, that assertion fails here before it can fail in a consumer.

Recommendation: record what you skip. Hard-fail on an unknown kind only if you pin a schema version and your own tests hold every kind of that schema (see [Schema Versioning](schema-versioning.md)).

## Dispatching the `pp_item` list

Every parse roots at `{ "type": "systemverilog_preprocessor_file", "items": [ ... ] }`. An item is `{kind, body}`, one of eighteen kinds. Inside a conditional group a nineteenth can appear: `malformed_directive`, a line that does not parse and is kept whole.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-dispatch -->
<!-- END DERIVED svpp_contract_reference.py -->

Every kind has a `body` since `1.0.11` (schema `8`). Through `1.0.10` `"celldefine"`, `"endcelldefine"` and `"blank_line"` had none, so a walker pinned to an older schema must not `unwrap()` it. An `` `include `` names its file in one of three shapes:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-include -->
<!-- END DERIVED svpp_contract_reference.py -->

**Re-emitting the source.** Since `1.0.11` the text the tree holds re-emits its bytes: a `non_directive_line` is its `text` joined and then its `end`, a `blank_line` is its `text`, a `define`'s macro text is each fragment's `body` joined and then its `end`. Measured over the corpus under `sv_2017` at that release: 2,044,028 of 2,044,028 text runs exact. A layout is a list of strings: join it. How many strings it holds carries no meaning and has changed between releases.

## Walking the conditional-compilation tree

`pp_conditional` is the one recursive structure. Its body is `{if_branch, elsif_branches, else_branch}`; each branch's `items` is a list of items, so the dispatcher above recurses through `walk_items`. A branch's condition is its `macro` field, in one of three shapes: a token for a plain name; `{kind: "macro_usage", name, arguments}`; or, under the two IEEE 1800-2023 profiles, `{kind: "expression", expression}`, a tree of `binary`, `not`, `group` and `identifier` nodes.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-conditional -->
<!-- END DERIVED svpp_contract_reference.py -->

Since `1.0.17` (schema `9`) the object has a fourth field, `endif`: the `` `endif `` line as `{keyword, tail, end}`, with its comment in `tail`. The three group fields are unchanged, and a walker that reads only them reads the same tree ([Top-Level Rules](rules-top-level.md#family-conditional-compilation-tree-release-109)). This parser evaluates no condition: which group is live is the expansion stage's work ([Preprocessing as a Service](preprocessing-service.md)).

## Walking the atom / fragment lists

A macro body is `{fragments}`, a flat list in source order; each fragment is `{kind, body: [layout, text]}`, over thirteen kinds (twelve through `1.0.20`; `triple_stringize` under the 1800-2023 profiles since `1.0.21`). A formal's default value is `{atoms}`; an atom is a leaf `{kind, body}` or, since `1.0.11`, a group `{kind, open, atoms, close}`, and groups nest. Neither list is a `{first, rest}` chain, and neither is an expression tree.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-define -->
<!-- END DERIVED svpp_contract_reference.py -->

Joining a fragment's `body` gives its layout and its text, so the loop rebuilds the macro text as written, comments included. The test behind this page reads `` `define ADD(a, b = (1, 2)) a /* c */ + b `` back as `ADD(a, b= (1, 2)) -> a /* c */ + b`.

## Identifier and text extraction

A name, a number, a file name: each is a **token**, the two-element list `[layout, "text"]`. The text is the second element. `` `define FOO 1 `` reads `name` as `[ [ " " ], "FOO" ]` (see [The Json Carrier](json-carrier.md)).

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-token -->
<!-- END DERIVED svpp_contract_reference.py -->

Do not search a token for "the first string": the first string is the white space. This page's helper did exactly that through `1.0.16`, and returned `" "` for the name above. For a value that may be a token or a typed object, such as a condition, or a directive's parameter that is a macro usage, test for an object first, as `condition_text` does.

## Iterating the `macro_formal_list` list

`pp_define.formals` is a plain array of `{name, default}` objects, `[]` for a macro without a formal list. Iterate it directly, as `define_summary` does above. `default` is `[]` when the formal has none. Otherwise it is the two-element list of the `=` token and the value, and the value is `{atoms}`, or `[]` for an empty default (`a =`).

> History: at release `1.0.2` and before (schema `2`) `formals` was a raw `{first, rest}` envelope. Release `1.0.3` made it the flat list ([Schema Versioning](schema-versioning.md)).

## Avoiding deep recursion

A pathologically deep nest of `` `ifdef`` / `` `elsif`` / `` `else`` blocks produces a deep AST tree (each branch's `items` recurses through `pp_item` → `pp_conditional`). It is much shallower than the VHDL/rtl_frontend expression cascades (there is no per-operator-level descent here), but defensive consumers should still:

1. **Use an explicit stack-based walker** (push children, pop work items in a loop) instead of recursive function calls. Stack depth becomes irrelevant.
2. **Or grow the thread stack** (e.g. the `stacker` crate). PGEN itself uses a large-stack worker internally for the parser; consumers can do the same for traversal.
3. **For pure AST drop**, use a non-recursive drop — `serde_json::Value`'s default `Drop` is recursive and can blow the stack on deeply-nested values. PGEN's test path uses a large-stack worker to avoid this; downstream consumers should consider similar patterns.

## Schema-version-aware walking

`AstDumpPayload` has **no** `schema_version` (or `root`) field: the struct is `dump_json` / `truncated` / `full_bytes` / `emitted_bytes`. The schema version cannot be read from the payload. You **pin** it from `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`, section *Contract Identity*, as a constant in your consumer. Since embedding API `2.4.0` the library says which schema its parser writes, `parser_embedding_api_contract().family_contracts["systemverilog_preprocessor"].ast_dump_schema_version`, so compare the two before you walk: a mismatch means the walker was written for another tree, and the contract's *Schema Versioning* table says what changed. This book's examples pin the constant as `SVPP_AST_SCHEMA_VERSION` and make that comparison ([Single `define`](examples-single-define.md)); a gate holds the constant to the contract.

Putting the pieces together, on a source that holds one line of every kind:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-entry -->
<!-- END DERIVED svpp_contract_reference.py -->

The source it walks:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-fixture -->
<!-- END DERIVED svpp_contract_reference.py -->

See [Schema Versioning](schema-versioning.md) for what triggers a schema bump and what stays stable within a single schema version.
