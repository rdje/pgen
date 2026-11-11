# Quickstart for Downstream Consumers

A minimal "compile this, walk that" recipe for embedding the PGEN SystemVerilog parser. Read [Build Recipe](build-recipe.md) and [Public API Surface](public-api.md) for the long-form versions of each step.

> See also: [`parseability_probe` CLI Reference](../../reference/PARSEABILITY_PROBE.md) — canonical reference for the verification tool used in CI / bug-repro flows.

## 1. Cold-clone build

```bash
git clone https://github.com/rdje/pgen.git
cd pgen
make -C rust SHELL=/bin/bash regenerate_generated_parsers
```

This writes every family's parser into `generated/`, `generated/systemverilog_parser.rs` among them. It is
the step the project's CI runs on a cold clone.

## 2. Build with the generated parser

```bash
cd rust && cargo build --release --features generated_parsers
```

A build with that feature compiles in the parsers under `generated/`. The profile is an argument of the call, not a
feature. `PGEN_SYSTEMVERILOG_PARSER_PATH` names another file for the build to compile in place of
`generated/systemverilog_parser.rs` ([Build Recipe](build-recipe.md)).

## 3. Parse and walk

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: quickstart-parse -->
```rust
use pgen::embedding_api::{parse_grammar_profile_named, ParseStatus};

let outcome = parse_grammar_profile_named(
    "systemverilog",
    "sv_2017",
    "module m; endmodule\n",
);

match outcome.status {
    ParseStatus::Success => {
        // Outcome's `diagnostic` is None on success.
        // For the AST dump, call `parse_grammar_profile_ast_dump_named`
        // (see Public API Surface).
    }
    ParseStatus::Failure => {
        eprintln!("parse failed: {:?}", outcome.diagnostic);
    }
}
```
<!-- END DERIVED svpp_contract_reference.py -->

For typed AST output, use `parse_grammar_profile_ast_dump_named` instead. The AST dump is the JSON shape this book documents per-rule.

## 4. Write the AST walker

See [Walking the AST](walking-the-ast.md) for a walker that reads each design unit's kind and name. The generic walk it starts from visits every typed shape:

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

## 5. Track the contract version

Pin your downstream code to the parser-release version recorded in `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity". When you bump to a new PGEN version, scan the [Changelog Index](changelog-index.md) for shape-change rows that affect the rules you consume.
