//! The Rust the `systemverilog` parser book shows, compiled and run (`SV-CORPUS-GRAD.13c.2v.38`).
//!
//! `pgen` is this crate under the name a consumer links it by: the paths inside the marked regions are a
//! consumer's own. The regions are the text of three blocks of the book (its quickstart call, its minimal-module
//! example and the schema-pin pattern of its walker page): the book renders them into its pages each time it is built
//! (`scripts/mdbook_derived_blocks.py`; REPO-HYGIENE.3 item 9), and the doctrine `SVPP-CONTRACT-REFERENCE` refuses a
//! commit whose page names a region this file no longer has, or in which the schema they pin is not the contract's.
//! The book's other Rust is not compiled yet (the leaf above).
//!
//! Run as the book showed it through SystemVerilog release `1.0.246`, the first region failed: it read the tree
//! at the top of `dump_json`, where the parser's node for the entry rule stands. The tree is its `content.Json`.
use crate as pgen;

#[test]
fn the_quickstart_call_parses() {
    // BOOK-SNIPPET-BEGIN quickstart-parse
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
    // BOOK-SNIPPET-END quickstart-parse
    assert_eq!(outcome.status, ParseStatus::Success, "{:?}", outcome.diagnostic);
    assert!(outcome.diagnostic.is_none(), "the book says a successful outcome carries no diagnostic");
}

#[test]
fn the_minimal_module_example_reads_the_tree_it_shows() {
    // BOOK-SNIPPET-BEGIN minimal-module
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
    const SV_AST_SCHEMA_VERSION: u32 = 35;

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
    // BOOK-SNIPPET-END minimal-module
    assert!(matches!(outcome.status, ParseStatus::Success), "{:?}", outcome.diagnostic);
}

#[test]
fn the_schema_pin_pattern_reads_the_tree() {
    use pgen::embedding_api::{parse_grammar_profile_ast_dump_named, AstDumpOptions, NamedGrammarAstDumpOutcome, ParseStatus};

    fn walk(root: &serde_json::Value) {
        assert_eq!(root["type"], "systemverilog_file");
    }

    fn read(outcome: NamedGrammarAstDumpOutcome) -> Result<(), Box<dyn std::error::Error>> {
        // BOOK-SNIPPET-BEGIN schema-pin
        // The AST-dump schema version this walker was written for (from the contract):
        const SV_AST_SCHEMA_VERSION: u32 = 35;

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
        // BOOK-SNIPPET-END schema-pin
        Ok(())
    }

    let outcome = parse_grammar_profile_ast_dump_named(
        "systemverilog",
        "sv_2017",
        "module m; endmodule\n",
        &AstDumpOptions { pretty: false, max_ast_bytes: None },
    );
    assert_eq!(outcome.status, ParseStatus::Success, "{:?}", outcome.diagnostic);
    read(outcome).expect("the pattern reads the tree");
}

// BOOK-SNIPPET-BEGIN walk-generic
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
// BOOK-SNIPPET-END walk-generic

// BOOK-SNIPPET-BEGIN walk-wrappers
/// Follow `body` through the wrappers (`description`, `package_item`, `declaration`) to the first
/// shape whose kind ends in `_declaration`.
fn declared(mut node: &serde_json::Value) -> Option<&serde_json::Value> {
    loop {
        if node["kind"].as_str().is_some_and(|kind| kind.ends_with("_declaration")) {
            return Some(node);
        }
        node = node.get("body")?;
    }
}
// BOOK-SNIPPET-END walk-wrappers

// BOOK-SNIPPET-BEGIN walk-name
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
// BOOK-SNIPPET-END walk-name

// BOOK-SNIPPET-BEGIN walk-units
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
// BOOK-SNIPPET-END walk-units

// BOOK-SNIPPET-BEGIN walk-fixture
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
// BOOK-SNIPPET-END walk-fixture

#[test]
fn the_walker_reads_the_design_units() {
    // BOOK-SNIPPET-BEGIN walk-entry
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
    // BOOK-SNIPPET-END walk-entry

    // What the page says of the tree, held here: one object carries `type`, and the wrappers it names exist.
    fn typed(node: &serde_json::Value, out: &mut Vec<String>) {
        match node {
            serde_json::Value::Object(fields) => {
                if let Some(tag) = fields.get("type").and_then(|tag| tag.as_str()) {
                    out.push(tag.to_string());
                }
                fields.values().for_each(|value| typed(value, out));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|item| typed(item, out)),
            _ => {}
        }
    }
    let mut tags = Vec::new();
    typed(root, &mut tags);
    assert_eq!(tags, ["systemverilog_file"], "the root is the only object tagged `type`");
    let mut seen = Vec::new();
    kinds(root, &mut seen);
    for wrapper in ["description", "package_item", "declaration"] {
        assert!(seen.iter().any(|kind| kind == wrapper), "the tree holds the wrapper `{wrapper}`");
    }
    // Since release 1.0.256 (schema 35) no node records the edition it was read under.
    for edition in ["sv_2017", "sv_2023", "verilog_2005"] {
        assert!(!seen.iter().any(|kind| kind == edition), "the tree holds no edition wrapper `{edition}`");
    }
}

#[test]
fn the_convenience_entry_points_return_the_typed_outcomes() {
    // BOOK-SNIPPET-BEGIN convenience
    use pgen::embedding_api::{AstDumpOptions, GrammarAstDumpOutcome, GrammarParseOutcome, ParseStatus};
    use pgen::families::systemverilog::embed::{
        parse_systemverilog_2017, parse_systemverilog_2017_ast_dump, parse_systemverilog_2023,
        parse_systemverilog_2023_ast_dump,
    };

    // Parse only. The outcome is the typed one: its grammar and profile are resolved values.
    let parsed: GrammarParseOutcome = parse_systemverilog_2017("module m; endmodule\n");
    assert_eq!(parsed.status, ParseStatus::Success);
    assert_eq!(parsed.grammar.as_str(), "systemverilog");
    assert_eq!(parsed.profile.as_str(), "sv_2017");
    let parsed_2023: GrammarParseOutcome = parse_systemverilog_2023("module m; endmodule\n");
    assert_eq!(parsed_2023.profile.as_str(), "sv_2023");

    // Parse and dump the tree.
    let options = AstDumpOptions::default();
    let dumped: GrammarAstDumpOutcome = parse_systemverilog_2017_ast_dump("module m; endmodule\n", &options);
    assert!(dumped.ast_dump.is_some());
    let dumped_2023: GrammarAstDumpOutcome = parse_systemverilog_2023_ast_dump("module m; endmodule\n", &options);
    assert_eq!(dumped_2023.status, ParseStatus::Success);
    // BOOK-SNIPPET-END convenience
}

#[test]
fn the_generic_entry_points_resolve_a_family_and_a_profile() {
    // BOOK-SNIPPET-BEGIN generic
    use pgen::embedding_api::{parse_grammar_profile, GrammarFamily, ParseStatus};
    use std::str::FromStr;

    let family = GrammarFamily::from_str("systemverilog").expect("the build holds this parser");
    let profile = family.profile("sv_2017").expect("a profile or an alias the grammar declares");
    let outcome = parse_grammar_profile(family, profile, "module m; endmodule\n");
    assert_eq!(outcome.status, ParseStatus::Success);

    // A spelling the grammar does not declare is a diagnostic.
    let refused = family.profile("sv_1999").expect_err("no such profile");
    assert_eq!(refused.code, "E_UNSUPPORTED_PROFILE");
    // BOOK-SNIPPET-END generic
}

#[test]
fn the_contract_metadata_names_the_backend_and_the_stable_codes() {
    // BOOK-SNIPPET-BEGIN availability
    let published = pgen::embedding_api::parser_embedding_api_contract();
    // The build holds this family's parser.
    assert_eq!(published.generated_backends.get("systemverilog"), Some(&true));
    // The diagnostic codes that stay stable across patch and minor releases.
    assert_eq!(
        published.stable_diagnostic_codes,
        [
            "E_BACKEND_UNAVAILABLE",
            "E_INPUT_TOO_LARGE",
            "E_INVALID_ARGUMENT",
            "E_INVALID_LIMITS",
            "E_PARSE_FAILURE",
            "E_UNSUPPORTED_PROFILE",
        ]
    );
    // BOOK-SNIPPET-END availability
}
