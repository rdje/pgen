# Worked Example: Minimal Module

A "what does the AST actually look like" walkthrough for the simplest possible SystemVerilog input.

## Input

```systemverilog
module m; endmodule
```

(Note the trailing newline — the parser typically requires it for EOF handling on the final construct.)

## Reproducing the dump

```bash
printf 'module m; endmodule\n' > rust/target/minimal.sv
rust/target/release/parseability_probe \
    --parse-dump-ast-pretty systemverilog rust/target/minimal.sv rust/target/minimal.json --profile sv_2017
```

## The tree

The dump is the parser's node for the entry rule, `{content: {Json: <the tree>}, rule_name, span}`
([AST Envelope](ast-envelope.md)). The tree, under `sv_2017`:

```json
{
  "source_text": [
    {
      "body": {
        "body": {
          "body": {
            "end_label": [],
            "header": {
              "attributes": [],
              "imports": [],
              "keyword": {
                "kind": "module"
              },
              "lifetime": [],
              "name": {
                "body": "m"
              },
              "parameters": [],
              "ports": []
            },
            "items": [],
            "kind": "ansi",
            "timeunits": []
          },
          "kind": "sv_2017"
        },
        "kind": "module_declaration"
      },
      "kind": "description"
    }
  ],
  "type": "systemverilog_file"
}
```

Read from the outside in:

- The root, tagged `type: "systemverilog_file"`, holds `source_text`: a list with one item per top-level item of the source. Here it has one.
- The item is a `description` whose `body` is a `module_declaration`.
- Under it comes the edition the rule was read under, `sv_2017`, then the form of the header: `ansi`, the form whose port list is part of the header.
- `header` holds the keyword (`module`), the name as `{body: "m"}`, and an empty list for each thing this module does not have: attributes, imports, a lifetime, parameters, ports.
- `items` is the module's body, empty here. `end_label` and `timeunits` are empty too.

An object's fields are sorted by name, which is why `kind` comes after `body`.

> Until 2026-11-11 this page showed no tree the parser builds: a "pre-annotation" block whose values were placeholders
> (`<calibrated_after_first_run>`) and a "hypothetical post-slice shape" with fields `items`, `name` and `ports` on a
> `description`. The tree above is the release probe's, and the book's replay gate compares it with the parser's dump at
> every commit that has the probe (`SV-CORPUS-GRAD.13c.2v.38`).

## Walker code for this input

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: minimal-module -->
```rust
use pgen::embedding_api::{
    parse_grammar_profile_ast_dump_named, AstDumpOptions, ParseStatus,
};

let outcome = parse_grammar_profile_ast_dump_named(
    "systemverilog",
    "sv_2017",
    "module m; endmodule\n",
    &AstDumpOptions { pretty: true, max_ast_bytes: None },
);

// The AST-dump schema version this code was written for (the contract's
// Schema Versioning table). It is not a field of AstDumpPayload: the
// library publishes the one its parser writes, compared below.
const SV_AST_SCHEMA_VERSION: u32 = 34;

match outcome.status {
    ParseStatus::Success => {
        let ast_dump = outcome.ast_dump.expect("Success outcome carries AST dump");
        assert!(!ast_dump.truncated, "dump_json would hold the truncation envelope");
        // Refuse a library whose parser writes another schema (embedding API 2.4.0).
        let published = pgen::embedding_api::parser_embedding_api_contract();
        let identity = &published.family_contracts["systemverilog"];
        assert_eq!(identity.ast_dump_schema_version, SV_AST_SCHEMA_VERSION);

        // AstDumpPayload exposes dump_json/truncated/full_bytes/emitted_bytes.
        // dump_json is the parser's node for the entry rule,
        // {content: {Json: <the tree>}, rule_name, span}: the tree is inside it.
        let node: serde_json::Value = serde_json::from_str(&ast_dump.dump_json)
            .expect("dump_json is valid JSON");
        assert_eq!(node["rule_name"], "systemverilog_file");
        // `span` is the byte range the entry rule read; here the last newline is not in it.
        assert_eq!(node["span"]["start"], 0);
        assert_eq!(node["span"]["end"], 19);
        let root = &node["content"]["Json"];
        assert_eq!(root["type"], "systemverilog_file");
        println!("AST root: {}", serde_json::to_string_pretty(root).unwrap());
    }
    ParseStatus::Failure => {
        eprintln!("parse failed: {:?}", outcome.diagnostic);
    }
}
```
<!-- END DERIVED svpp_contract_reference.py -->

## Why this example is the canonical first-test

The minimal module is the canonical first-test for SV parser integration because:

- **It exercises `systemverilog_file → description → module_declaration`** — three layers of the top-level dispatch.
- **It has no statements, ports, or parameters** — so the AST tree is shallow enough to reason about by hand.
- **It is in the integration contract manifest** as `minimal_module` — drift here surfaces immediately.

If your downstream integration cannot parse this input successfully, the integration is broken upstream of any SV-specific concern. Start here when triaging.
