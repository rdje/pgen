# Walking the AST

This chapter is a walker for the tree this parser builds, for a downstream consumer reading the AST-dump JSON.

> **Every Rust block on this page is compiled and run.** A script copies the blocks from one test module, `rust/src/families/systemverilog/svpp_book_calls.rs`, which the family's tests build against the parser and run on a source that holds one line of every item kind. The doctrine `SVPP-CONTRACT-REFERENCE` refuses a commit in which this page and that file differ. Through release `1.0.16` the code here was typed by hand and described the tree of several releases earlier: it listed ten of the eighteen item kinds, read an `` `elsif `` condition from a `condition` field that release `1.0.9` replaced by `macro`, and its text helper returned the white space before a name instead of the name.

## The dual-shape walker

The tree mixes two shapes. A **typed shape** is a JSON object, tagged `kind` (or `type` at the root). An **envelope** is a JSON array: a list of items, or a token `[layout, "text"]`. A walker therefore dispatches on the JSON value's own kind first. The generic walk below visits every node and collects each `kind` it meets:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-generic -->
```rust
/// Every `kind` in a tree, in document order: the generic walk.
/// An object is a typed shape, an array is a list or a token, a string is text.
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
        _ => {} // a string is text; nothing else needs a visit
    }
}
```
<!-- END DERIVED svpp_contract_reference.py -->

It needs no knowledge of the grammar, and it reaches every nested conditional, fragment and atom.

## Why the unknown-shape fallback matters

A release can add a `kind`. Release `1.0.8` added eight item kinds, and `1.0.11` added two kinds of default atom. A walker that panics on a kind it does not name breaks at such a release. A walker that silently ignores it loses text without saying so. The dispatcher of the next section does neither: its last arm records the unknown kind and goes on, and the test behind this page asserts that the record is empty on a source holding every kind. When a release adds a kind, that assertion fails here before it can fail in a consumer.

Recommendation: record what you skip. Hard-fail on an unknown kind only if you pin a schema version and your own tests hold every kind of that schema (see [Schema Versioning](schema-versioning.md)).

## Dispatching the `pp_item` list

Every parse roots at `{ "type": "systemverilog_preprocessor_file", "items": [ ... ] }`. An item is `{kind, body}`, one of eighteen kinds. Inside a conditional group a nineteenth can appear: `malformed_directive`, a line that does not parse and is kept whole.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-dispatch -->
```rust
/// What this example collects while it walks.
#[derive(Debug, Default)]
struct Seen {
    defines: Vec<String>,
    includes: Vec<String>,
    conditions: Vec<String>,
    unknown_kinds: Vec<String>,
}

fn walk_file(root: &serde_json::Value, seen: &mut Seen) {
    // The root is the only object tagged with `type`.
    assert_eq!(root["type"], "systemverilog_preprocessor_file");
    walk_items(&root["items"], seen);
}

fn walk_items(items: &serde_json::Value, seen: &mut Seen) {
    for item in items.as_array().into_iter().flatten() {
        walk_item(item, seen);
    }
}

fn walk_item(item: &serde_json::Value, seen: &mut Seen) {
    let body = &item["body"]; // every kind carries one since release 1.0.11
    match item["kind"].as_str().unwrap_or("") {
        "define" => seen.defines.push(define_summary(body)),
        "include" => seen.includes.push(include_target(&body["path"])),
        "conditional" => walk_conditional(body, seen),
        // {name, comment}
        "undef" => {}
        // {unit, precision, comment}, or {macro, comment}
        "timescale" => {}
        // {nettype, comment}
        "default_nettype" => {}
        // {comment}
        "celldefine" | "endcelldefine" | "resetall" | "undefineall" | "nounconnected_drive" | "end_keywords" => {}
        // {drive, comment}
        "unconnected_drive" => {}
        // {name, expressions, comment}
        "pragma" => {}
        // {number, filename, level}
        "line" => {}
        // {version, comment}
        "begin_keywords" => {}
        // {text, end}: a line that is not a directive
        "non_directive_line" => {}
        // {kind: "blank", text}
        "blank_line" => {}
        // {text, end}: inside a conditional group only, a line that does not parse, kept whole
        "malformed_directive" => {}
        // A kind a later release adds: note it and go on.
        other => seen.unknown_kinds.push(other.to_string()),
    }
}
```
<!-- END DERIVED svpp_contract_reference.py -->

Every kind has a `body` since `1.0.11` (schema `8`). Through `1.0.10` `"celldefine"`, `"endcelldefine"` and `"blank_line"` had none, so a walker pinned to an older schema must not `unwrap()` it. An `` `include `` names its file in one of three shapes:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-include -->
```rust
/// What an `include` names: `{kind: "quoted" | "angle", text}`, or `{kind: "macro", body: {name, arguments}}`.
fn include_target(path: &serde_json::Value) -> String {
    let token = match path["kind"].as_str() {
        Some("macro") => &path["body"]["name"],
        _ => &path["text"],
    };
    token_text(token).unwrap_or("?").to_string()
}
```
<!-- END DERIVED svpp_contract_reference.py -->

**Re-emitting the source.** Since `1.0.11` the text the tree holds re-emits its bytes: a `non_directive_line` is its `text` joined and then its `end`, a `blank_line` is its `text`, a `define`'s macro text is each fragment's `body` joined and then its `end`. Measured over the corpus under `sv_2017` at that release: 2,044,028 of 2,044,028 text runs exact. A layout is a list of strings: join it. How many strings it holds carries no meaning and has changed between releases.

## Walking the conditional-compilation tree

`pp_conditional` is the one recursive structure. Its body is `{if_branch, elsif_branches, else_branch}`; each branch's `items` is a list of items, so the dispatcher above recurses through `walk_items`. A branch's condition is its `macro` field, in one of three shapes: a token for a plain name; `{kind: "macro_usage", name, arguments}`; or, under the two IEEE 1800-2023 profiles, `{kind: "expression", expression}`, a tree of `binary`, `not`, `group` and `identifier` nodes.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-conditional -->
```rust
fn walk_conditional(conditional: &serde_json::Value, seen: &mut Seen) {
    // if_branch: {keyword, macro, tail, items}
    let if_branch = &conditional["if_branch"];
    let polarity = if_branch["keyword"]["kind"].as_str().unwrap_or("?"); // "ifdef" or "ifndef"
    seen.conditions.push(format!("{polarity} {}", condition_text(&if_branch["macro"])));
    walk_items(&if_branch["items"], seen);

    // elsif_branches: a list of {macro, tail, items}; `[]` when there is none.
    for branch in conditional["elsif_branches"].as_array().into_iter().flatten() {
        seen.conditions.push(format!("elsif {}", condition_text(&branch["macro"])));
        walk_items(&branch["items"], seen);
    }

    // else_branch: {tail, items}; `[]` (never null, never missing) when there is no `else`.
    if conditional["else_branch"].is_object() {
        seen.conditions.push("else".to_string());
        walk_items(&conditional["else_branch"]["items"], seen);
    }
}

/// A condition is a token, a macro usage, or (IEEE 1800-2023) a parenthesized expression.
fn condition_text(condition: &serde_json::Value) -> String {
    match condition["kind"].as_str() {
        None => token_text(condition).unwrap_or("?").to_string(), // an array: the identifier's token
        Some("macro_usage") => token_text(&condition["name"]).unwrap_or("?").to_string(),
        Some("expression") => format!("({})", expression_text(&condition["expression"])),
        Some(other) => format!("<{other}>"),
    }
}

fn expression_text(node: &serde_json::Value) -> String {
    match node["kind"].as_str().unwrap_or("") {
        "identifier" | "macro_usage" => token_text(&node["name"]).unwrap_or("?").to_string(),
        "not" => format!("!{}", expression_text(&node["operand"])),
        "binary" => format!(
            "{} {} {}",
            expression_text(&node["left"]),
            node["operator"].as_str().unwrap_or("?"),
            expression_text(&node["right"]),
        ),
        "group" => format!("({})", expression_text(&node["expression"])),
        other => format!("<{other}>"),
    }
}
```
<!-- END DERIVED svpp_contract_reference.py -->

Since `1.0.17` (schema `9`) the object has a fourth field, `endif`: the `` `endif `` line as `{keyword, tail, end}`, with its comment in `tail`. The three group fields are unchanged, and a walker that reads only them reads the same tree ([Top-Level Rules](rules-top-level.md#family-conditional-compilation-tree-release-109)). This parser evaluates no condition: which group is live is the expansion stage's work ([Preprocessing as a Service](preprocessing-service.md)).

## Walking the atom / fragment lists

A macro body is `{fragments}`, a flat list in source order; each fragment is `{kind, body: [layout, text]}`, over thirteen kinds (twelve through `1.0.20`; `triple_stringize` under the 1800-2023 profiles since `1.0.21`). A formal's default value is `{atoms}`; an atom is a leaf `{kind, body}` or, since `1.0.11`, a group `{kind, open, atoms, close}`, and groups nest. Neither list is a `{first, rest}` chain, and neither is an expression tree.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-define -->
```rust
/// `NAME(formal, formal=default) -> text` for a `define`, rebuilt from the tree.
fn define_summary(define: &serde_json::Value) -> String {
    let mut out = token_text(&define["name"]).unwrap_or("?").to_string();
    // `formals` is `[]` for a macro without a formal list.
    let formals: Vec<String> = define["formals"].as_array().into_iter().flatten().map(formal_summary).collect();
    if !formals.is_empty() {
        out.push_str(&format!("({})", formals.join(", ")));
    }
    out.push_str(" ->");
    // `body` is `[]` for a define with no text, otherwise `{fragments}`.
    for fragment in define["body"]["fragments"].as_array().into_iter().flatten() {
        // A fragment is `{kind, body: [layout, text]}`.
        join_text(&fragment["body"], &mut out);
    }
    out
}

fn formal_summary(formal: &serde_json::Value) -> String {
    let mut out = token_text(&formal["name"]).unwrap_or("?").to_string();
    // `default` is `[]` when the formal has none; otherwise it is `[the "=" token, the value]`,
    // and the value is `{atoms}`, or `[]` for an empty default.
    if let Some(value) = formal["default"].get(1) {
        out.push('=');
        default_text(&value["atoms"], &mut out);
    }
    out
}

/// A default's text. An atom is a leaf `{kind, body}` or a group `{kind, open, atoms, close}`.
fn default_text(atoms: &serde_json::Value, out: &mut String) {
    for atom in atoms.as_array().into_iter().flatten() {
        if atom.get("atoms").is_some() {
            join_text(&atom["open"], out);
            default_text(&atom["atoms"], out);
            join_text(&atom["close"], out);
        } else {
            join_text(&atom["body"], out);
        }
    }
}
```
<!-- END DERIVED svpp_contract_reference.py -->

Joining a fragment's `body` gives its layout and its text, so the loop rebuilds the macro text as written, comments included. The test behind this page reads `` `define ADD(a, b = (1, 2)) a /* c */ + b `` back as `ADD(a, b= (1, 2)) -> a /* c */ + b`.

## Identifier and text extraction

A name, a number, a file name: each is a **token**, the two-element list `[layout, "text"]`. The text is the second element. `` `define FOO 1 `` reads `name` as `[ [ " " ], "FOO" ]` (see [The Json Carrier](json-carrier.md)).

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-token -->
```rust
/// The text of a token. A token is the two-element list `[layout, "text"]`:
/// the white space before it, as a list of runs, and then its text.
fn token_text(token: &serde_json::Value) -> Option<&str> {
    token.get(1)?.as_str()
}

/// Every string under a node, joined in order. On a token, on a fragment's
/// `body` or on a default's atom this is the source text it was read from.
fn join_text(node: &serde_json::Value, out: &mut String) {
    match node {
        serde_json::Value::String(text) => out.push_str(text),
        serde_json::Value::Array(items) => items.iter().for_each(|item| join_text(item, out)),
        _ => {}
    }
}
```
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
```rust
use pgen::embedding_api::{parse_grammar_profile_ast_dump_named, AstDumpOptions, ParseStatus};

let source = EVERY_KIND; // one line of every kind; see the page's last section
let outcome = parse_grammar_profile_ast_dump_named(
    "systemverilog_preprocessor",
    "sv_2023",
    source,
    &AstDumpOptions { pretty: false, max_ast_bytes: None },
);
assert_eq!(outcome.status, ParseStatus::Success, "{:?}", outcome.diagnostic);
let dump = outcome.ast_dump.expect("a successful parse carries its dump");
assert!(!dump.truncated, "a truncated dump_json holds a diagnostic, not the tree");
// dump_json is the parser's node for the entry rule: the tree is its content.
let node: serde_json::Value = serde_json::from_str(&dump.dump_json).expect("dump_json is JSON");
let root = &node["content"]["Json"];

let mut seen = Seen::default();
walk_file(root, &mut seen);

assert_eq!(seen.defines, ["W -> 8", "ADD(a, b= (1, 2)) -> a /* c */ + b"]);
assert_eq!(seen.includes, ["\"f.svh\"", "`P"]);
assert_eq!(seen.conditions, ["ifdef A", "elsif (B && !C)", "else"]);
assert!(seen.unknown_kinds.is_empty(), "the walker met a kind it does not name: {:?}", seen.unknown_kinds);
```
<!-- END DERIVED svpp_contract_reference.py -->

The source it walks:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-fixture -->
```rust
/// One line of every kind the parser builds: the eighteen `pp_item` kinds and, inside a conditional group,
/// a line that does not parse.
const EVERY_KIND: &str = r#"`define W 8
`define ADD(a, b = (1, 2)) a /* c */ + b
`undef W
`include "f.svh"
`include `P(1)
`timescale 1ns / 1ps
`default_nettype none
`celldefine
`endcelldefine
`resetall
`undefineall
`unconnected_drive pull1
`nounconnected_drive
`pragma protect begin
`line 3 "f.sv" 1
`begin_keywords "1800-2017"
`end_keywords
`ifdef A
x
`elsif (B && !C)
`timescale frump
`else

`endif
plain text
"#;
```
<!-- END DERIVED svpp_contract_reference.py -->

See [Schema Versioning](schema-versioning.md) for what triggers a schema bump and what stays stable within a single schema version.
