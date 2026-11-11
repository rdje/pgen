# Walking the AST

This chapter shows how to walk the tree the SystemVerilog parser dumps. Every Rust block on this page is copied from
`rust/src/families/systemverilog/sv_book_calls.rs`, a test module the family's tests compile and run.

## What the tree is made of

The tree is JSON. Four things appear in it:

- **An object with a `kind` field** is a *typed shape*: a rule's return annotation built it and named its fields. `kind` says which alternative of the rule was read.
- **The root** is the one object tagged `type` instead: `{type: "systemverilog_file", source_text: [...]}`.
- **An array** is a list (a module's items, a header's ports) or an *untyped sequence*: the children of a rule that has no annotation, in the order of the source. An optional element that matched nothing is `[]`.
- **A string** is text the parser matched. A bool, a number or null is a value an annotation wrote.

An object's fields come sorted by name, so their order says nothing about the source. An array keeps the order of the source.

The generic walk visits everything and needs to know no rule:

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

A walker written for one purpose opens the shapes it knows and falls back to this walk for the rest. The fallback matters: a release may add a `kind`, and a walker that stops on a kind it does not know breaks on every such release. Stop on an unknown kind only where you compare schemas first ([Schema-version-aware walking](#schema-version-aware-walking)).

## Wrappers

Many shapes hold one field, `body`, around the shape that carries the content:

- `description` around each design unit at the top level;
- `package_item` and `declaration` around a class or a function declared at the top level;
- the edition a rule was read under, `sv_2017`, `sv_2023` or `verilog_2005`. A rule the editions define differently has one alternative per edition, and the tree records which one was read.

In the source used below, the path from the root's list to the module's header is `description` → `module_declaration` → `sv_2017` → `ansi` → `header`.

Follow `body` until the kind you want:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-wrappers -->
```rust
/// Follow `body` through the wrappers (`description`, `package_item`, `declaration`, and the
/// edition a rule was read under, such as `sv_2017`) to the first shape whose kind ends in
/// `_declaration`.
fn declared(mut node: &serde_json::Value) -> Option<&serde_json::Value> {
    loop {
        if node["kind"].as_str().is_some_and(|kind| kind.ends_with("_declaration")) {
            return Some(node);
        }
        node = node.get("body")?;
    }
}
```
<!-- END DERIVED svpp_contract_reference.py -->

## Names

A name is an object, `{body: "<identifier>"}`, in a field called `name`. A declaration's own name is the `name` field nearest its root. Names further down belong to what it contains: its parameters, its ports, its items.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-name -->
```rust
/// The `name` field nearest a shape's own root, as text. A name is `{body: "<identifier>"}`.
fn nearest_name(node: &serde_json::Value) -> Option<&str> {
    let mut level = vec![node];
    while !level.is_empty() {
        let mut next = Vec::new();
        for shape in level {
            match shape {
                serde_json::Value::Object(fields) => {
                    if let Some(name) = fields.get("name").and_then(|name| name["body"].as_str()) {
                        return Some(name);
                    }
                    next.extend(fields.values());
                }
                serde_json::Value::Array(items) => next.extend(items.iter()),
                _ => {}
            }
        }
        level = next;
    }
    None
}
```
<!-- END DERIVED svpp_contract_reference.py -->

## Putting it together

The design units a source declares:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-units -->
```rust
/// What a source declares at its top level: each declaration's kind and its name.
fn design_units(root: &serde_json::Value) -> Vec<(String, String)> {
    // The root is the only object tagged `type`; every other typed shape carries `kind`.
    assert_eq!(root["type"], "systemverilog_file");
    let mut units = Vec::new();
    for description in root["source_text"].as_array().into_iter().flatten() {
        match declared(description) {
            Some(shape) => {
                let kind = shape["kind"].as_str().unwrap_or_default().to_string();
                units.push((kind, nearest_name(shape).unwrap_or("?").to_string()));
            }
            // A top-level item that declares nothing: keep walking it with `kinds`.
            None => units.push(("?".to_string(), String::new())),
        }
    }
    units
}
```
<!-- END DERIVED svpp_contract_reference.py -->

On this source:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-fixture -->
```rust
/// One declaration of each kind this page's walker opens.
const DESIGN: &str = "package p; typedef int t; endpackage
module m #(parameter W = 8) (input logic [W-1:0] a, output logic b);
  wire w;
  assign b = a[0];
endmodule
interface i; endinterface
program g; endprogram
class c; int x; function void f(); endfunction endclass
function int top_f(int q); return q; endfunction
";
```
<!-- END DERIVED svpp_contract_reference.py -->

the call, and what it reads:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-entry -->
```rust
use pgen::embedding_api::{parse_grammar_profile_ast_dump_named, AstDumpOptions, ParseStatus};

let outcome =
    parse_grammar_profile_ast_dump_named("systemverilog", "sv_2017", DESIGN, &AstDumpOptions::default());
assert_eq!(outcome.status, ParseStatus::Success, "{:?}", outcome.diagnostic);
let dump = outcome.ast_dump.expect("Success carries an AST dump");
let node: serde_json::Value = serde_json::from_str(&dump.dump_json).expect("dump_json is valid JSON");
let root = &node["content"]["Json"];

let units = design_units(root);
let read: Vec<(&str, &str)> = units.iter().map(|(kind, name)| (kind.as_str(), name.as_str())).collect();
assert_eq!(
    read,
    [
        ("package_declaration", "p"),
        ("module_declaration", "m"),
        ("interface_declaration", "i"),
        ("program_declaration", "g"),
        ("class_declaration", "c"),
        ("function_declaration", "top_f"),
    ]
);
```
<!-- END DERIVED svpp_contract_reference.py -->

> Until 2026-11-11 this page showed a walker that dispatched on `type` values `"module"`, `"interface"` and `"class"`,
> and an `extract_identifier` that walked "to the matched terminal text". The tree has neither: `type` is on the root
> alone, and a name is `{body: "<identifier>"}`. The code above is run by the family's tests on the source shown
> (`SV-CORPUS-GRAD.13c.2v.38`).

## Schema-version-aware walking

`AstDumpPayload` has **no** `schema_version` (or `root`) field — the real struct is `dump_json`/`truncated`/`full_bytes`/`emitted_bytes`. The AST-dump schema version is not in the payload. You **pin** it from `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity" as a constant in your consumer. Since embedding API `2.4.0` the library says which schema its parser writes, `parser_embedding_api_contract().family_contracts["systemverilog"].ast_dump_schema_version`: compare the two before you walk, and when they differ read the contract's "Schema Versioning" table for what changed. The shape-contract manifest (`rust/test_data/ast_shape_contract/systemverilog_v1.json`) is the machine-checkable lock that fails CI if the parser drifts from the pinned schema.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: schema-pin -->
```rust
// The AST-dump schema version this walker was written for (from the contract):
const SV_AST_SCHEMA_VERSION: u32 = 34;

// The linked library publishes the schema its parser writes (embedding API
// 2.4.0). A walker written for another schema must not run.
let published = pgen::embedding_api::parser_embedding_api_contract();
let written = published.family_contracts["systemverilog"].ast_dump_schema_version;
if written != SV_AST_SCHEMA_VERSION {
    return Err(format!(
        "this walker reads systemverilog AST schema {SV_AST_SCHEMA_VERSION}; the library writes {written}"
    )
    .into());
}

let payload = outcome.ast_dump.expect("Success carries an AstDumpPayload");
if payload.truncated {
    // dump_json holds the truncation diagnostic envelope, not the AST.
    return Err("systemverilog AST dump truncated".into());
}
// dump_json is the parser's node for the entry rule; the tree is its content.Json.
let node: serde_json::Value = serde_json::from_str(&payload.dump_json)?;
let root = &node["content"]["Json"];

// When the check above refuses, read the contract's Schema Versioning table,
// then update the walker and the constant together.
walk(root);
```
<!-- END DERIVED svpp_contract_reference.py -->

See [Schema Versioning](schema-versioning.md) for what triggers a schema bump and what stays stable within a single schema version.
