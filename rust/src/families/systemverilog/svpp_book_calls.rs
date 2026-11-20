//! The Rust the `systemverilog_preprocessor` parser book shows, compiled and run (`SV-CORPUS-GRAD.13c.2v.37`).
//!
//! Every region between `// BOOK-SNIPPET-BEGIN <name>` and `// BOOK-SNIPPET-END <name>` is a derived block of kind
//! `snippet` in the book, rendered from this file each time the book is built (`scripts/mdbook_derived_blocks.py` runs
//! `scripts/svpp_contract_reference.py block`; REPO-HYGIENE.3 item 9), so the book and this file cannot differ, and the
//! doctrine `SVPP-CONTRACT-REFERENCE` refuses a commit whose book names a region this file no longer has. So the code a
//! consumer copies from the book is code this file compiled, and each test below runs it on the parser of this build.
//!
//! `pgen` is this crate under the name a consumer links it by: the paths inside the regions are a consumer's own.
//!
//! Until release `1.0.16` the book's Rust was typed by hand and run by nothing. Four things in it were wrong: the
//! quickstart named a profile this family refuses; the examples read the tree at the top of `dump_json`, where the
//! parser's node for the entry rule stands, the tree being its `content.Json` (their first assertion failed on the
//! first run of this file); their name lookup returned the white space before the name; and the walker read a
//! conditional's `condition` field, which release `1.0.9` replaced.
use crate as pgen;

// BOOK-SNIPPET-BEGIN walk-token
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
// BOOK-SNIPPET-END walk-token

// BOOK-SNIPPET-BEGIN walk-generic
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
// BOOK-SNIPPET-END walk-generic

// BOOK-SNIPPET-BEGIN walk-dispatch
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
// BOOK-SNIPPET-END walk-dispatch

// BOOK-SNIPPET-BEGIN walk-include
/// What an `include` names: `{kind: "quoted" | "angle", text}`, or `{kind: "macro", body: {name, arguments}}`.
fn include_target(path: &serde_json::Value) -> String {
    let token = match path["kind"].as_str() {
        Some("macro") => &path["body"]["name"],
        _ => &path["text"],
    };
    token_text(token).unwrap_or("?").to_string()
}
// BOOK-SNIPPET-END walk-include

// BOOK-SNIPPET-BEGIN walk-define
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
// BOOK-SNIPPET-END walk-define

// BOOK-SNIPPET-BEGIN walk-conditional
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
// BOOK-SNIPPET-END walk-conditional

// BOOK-SNIPPET-BEGIN walk-fixture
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
// BOOK-SNIPPET-END walk-fixture

#[test]
fn the_quickstart_call_parses_and_the_spelling_the_book_used_to_show_is_refused() {
    // BOOK-SNIPPET-BEGIN quickstart-parse
    use pgen::embedding_api::{parse_grammar_profile_named, ParseStatus};

    let outcome = parse_grammar_profile_named(
        "systemverilog_preprocessor",
        "sv_2017",
        "`define WIDTH 8\n`define DEPTH 16\n",
    );

    match outcome.status {
        ParseStatus::Success => {
            // For the AST dump, call parse_grammar_profile_ast_dump_named
            // (see Public API Surface).
        }
        ParseStatus::Failure => {
            eprintln!("parse failed: {:?}", outcome.diagnostic);
        }
    }
    // BOOK-SNIPPET-END quickstart-parse
    assert_eq!(outcome.status, ParseStatus::Success, "{:?}", outcome.diagnostic);

    // An empty spelling is the family's default profile, IEEE 1800-2017.
    let unnamed = parse_grammar_profile_named("systemverilog_preprocessor", "", "`define WIDTH 8\n");
    assert_eq!(unnamed.status, ParseStatus::Success, "{:?}", unnamed.diagnostic);
    // The book showed "default" through release 1.0.16. It is no profile of this family since 1.0.9.
    let refused = parse_grammar_profile_named("systemverilog_preprocessor", "default", "`define WIDTH 8\n");
    assert_eq!(refused.status, ParseStatus::Failure, "the spelling \"default\" must stay refused or the book may show it again");
}

#[test]
fn the_helper_the_book_showed_returned_the_layout_before_the_name() {
    // Through release 1.0.16 the book read a name with this helper: the first string it reaches.
    fn extract_text(node: &serde_json::Value) -> Option<String> {
        match node {
            serde_json::Value::String(text) => Some(text.clone()),
            serde_json::Value::Array(items) => items.iter().find_map(extract_text),
            _ => None,
        }
    }
    // The `name` of `define FOO 1`, as the parser builds it (the single-define test reads the same value).
    let name = serde_json::json!([[" "], "FOO"]);
    assert_eq!(extract_text(&name).as_deref(), Some(" "), "the first string of a token is its layout");
    assert_eq!(token_text(&name), Some("FOO"));
}

#[test]
fn the_single_define_example_reads_the_tree_it_shows() {
    // BOOK-SNIPPET-BEGIN single-define
    use pgen::embedding_api::{
        parse_grammar_profile_ast_dump_named, AstDumpOptions, ParseStatus,
    };

    /// The text of a token: a token is the list `[layout, "text"]`.
    fn token_text(token: &serde_json::Value) -> Option<&str> {
        token.get(1)?.as_str()
    }

    let outcome = parse_grammar_profile_ast_dump_named(
        "systemverilog_preprocessor",
        "sv_2017",
        "`define FOO 1\n",
        &AstDumpOptions { pretty: true, max_ast_bytes: None },
    );

    // The AST-dump schema version this code was written for (the contract's
    // Schema Versioning table). It is not a field of AstDumpPayload: the
    // library publishes the one its parser writes, compared below.
    const SVPP_AST_SCHEMA_VERSION: u32 = 14;

    match outcome.status {
        ParseStatus::Success => {
            let dump = outcome.ast_dump.expect("Success carries an AST dump");
            assert!(!dump.truncated, "dump_json would hold the truncation envelope");
            // Refuse a library whose parser writes another schema (embedding API 2.4.0).
            let published = pgen::embedding_api::parser_embedding_api_contract();
            let identity = &published.family_contracts["systemverilog_preprocessor"];
            assert_eq!(identity.ast_dump_schema_version, SVPP_AST_SCHEMA_VERSION);

            // AstDumpPayload exposes dump_json/truncated/full_bytes/emitted_bytes.
            // dump_json is the parser's node for the entry rule,
            // {content: {Json: <the tree>}, rule_name, span}: the tree is inside it.
            let node: serde_json::Value =
                serde_json::from_str(&dump.dump_json).expect("dump_json is valid JSON");
            assert_eq!(node["rule_name"], "systemverilog_preprocessor_file");
            assert_eq!(node["span"]["start"], 0);
            assert_eq!(node["span"]["end"], 14); // the bytes the entry rule read
            let root = &node["content"]["Json"];
            assert_eq!(root["type"], "systemverilog_preprocessor_file");

            let item = &root["items"][0];
            assert_eq!(item["kind"], "define");

            let define = &item["body"];

            // `name` is a token, [layout, "text"]: the text is its second element.
            assert_eq!(define["name"][0][0], " ");
            assert_eq!(token_text(&define["name"]), Some("FOO"));

            // A macro with no formal list has `formals: []`, never null/missing.
            assert!(define["formals"].as_array().unwrap().is_empty());

            // `body` is the typed macro_body { fragments: [...] }.
            let fragments = define["body"]["fragments"].as_array().unwrap();
            assert_eq!(fragments.len(), 1);
            assert_eq!(fragments[0]["kind"], "text");
            // A fragment's body is the list [layout, text].
            assert_eq!(fragments[0]["body"][1], "1");

            // `end` is the string that ends the directive (since 1.0.11).
            assert_eq!(define["end"], "\n");
        }
        ParseStatus::Failure => {
            eprintln!("parse failed: {:?}", outcome.diagnostic);
        }
    }
    // BOOK-SNIPPET-END single-define
    assert!(matches!(outcome.status, ParseStatus::Success), "{:?}", outcome.diagnostic);
}

#[test]
fn the_conditional_example_reads_the_tree_it_shows() {
    // BOOK-SNIPPET-BEGIN conditional
    use pgen::embedding_api::{
        parse_grammar_profile_ast_dump_named, AstDumpOptions, ParseStatus,
    };

    /// The text of a token: a token is the list `[layout, "text"]`.
    fn token_text(token: &serde_json::Value) -> Option<&str> {
        token.get(1)?.as_str()
    }

    let outcome = parse_grammar_profile_ast_dump_named(
        "systemverilog_preprocessor",
        "sv_2017",
        "`ifdef X\n`define A 1\n`else\n`define B 2\n`endif\n",
        &AstDumpOptions { pretty: true, max_ast_bytes: None },
    );

    // The AST-dump schema version this code was written for (the contract's
    // Schema Versioning table). It is not a field of AstDumpPayload: the
    // library publishes the one its parser writes, compared below.
    const SVPP_AST_SCHEMA_VERSION: u32 = 14;

    match outcome.status {
        ParseStatus::Success => {
            let dump = outcome.ast_dump.expect("Success carries an AST dump");
            assert!(!dump.truncated, "dump_json would hold the truncation envelope");
            // Refuse a library whose parser writes another schema (embedding API 2.4.0).
            let published = pgen::embedding_api::parser_embedding_api_contract();
            let identity = &published.family_contracts["systemverilog_preprocessor"];
            assert_eq!(identity.ast_dump_schema_version, SVPP_AST_SCHEMA_VERSION);

            // AstDumpPayload exposes dump_json/truncated/full_bytes/emitted_bytes.
            // dump_json is the parser's node for the entry rule,
            // {content: {Json: <the tree>}, rule_name, span}: the tree is inside it.
            let node: serde_json::Value =
                serde_json::from_str(&dump.dump_json).expect("dump_json is valid JSON");
            assert_eq!(node["rule_name"], "systemverilog_preprocessor_file");
            let root = &node["content"]["Json"];
            assert_eq!(root["type"], "systemverilog_preprocessor_file");

            let cond = &root["items"][0];
            assert_eq!(cond["kind"], "conditional");
            let body = &cond["body"];

            // --- if_branch: {keyword, macro, tail, items} ---
            let ifb = &body["if_branch"];
            // `keyword` is the polarity object: read `ifdef` / `ifndef`
            // from keyword.kind.
            assert_eq!(ifb["keyword"]["kind"], "ifdef");
            // The condition is the `macro` field; for a plain name it is a token.
            assert_eq!(token_text(&ifb["macro"]), Some("X"));
            assert!(ifb["tail"].as_array().unwrap().is_empty());
            let if_items = ifb["items"].as_array().unwrap();
            assert_eq!(if_items.len(), 1);
            assert_eq!(if_items[0]["kind"], "define");
            assert_eq!(token_text(&if_items[0]["body"]["name"]), Some("A"));

            // --- elsif_branches: [] (no `elsif) ---
            assert!(body["elsif_branches"].as_array().unwrap().is_empty());

            // --- else_branch: typed object (present), [] when absent ---
            let elseb = &body["else_branch"];
            assert!(elseb["tail"].as_array().unwrap().is_empty());
            let else_items = elseb["items"].as_array().unwrap();
            assert_eq!(else_items.len(), 1);
            assert_eq!(else_items[0]["kind"], "define");
            assert_eq!(token_text(&else_items[0]["body"]["name"]), Some("B"));
        }
        ParseStatus::Failure => {
            eprintln!("parse failed: {:?}", outcome.diagnostic);
        }
    }
    // BOOK-SNIPPET-END conditional
    assert!(matches!(outcome.status, ParseStatus::Success), "{:?}", outcome.diagnostic);
}

#[test]
fn the_walker_names_every_kind_the_parser_builds() {
    // BOOK-SNIPPET-BEGIN walk-entry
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
    // BOOK-SNIPPET-END walk-entry

    // The fixture holds every item kind, so an empty `unknown_kinds` says the dispatcher names them all.
    let mut item_kinds = Vec::new();
    fn items_of(items: &serde_json::Value, out: &mut Vec<String>) {
        for item in items.as_array().into_iter().flatten() {
            out.push(item["kind"].as_str().unwrap_or("?").to_string());
            if item["kind"] == "conditional" {
                let body = &item["body"];
                items_of(&body["if_branch"]["items"], out);
                for branch in body["elsif_branches"].as_array().into_iter().flatten() {
                    items_of(&branch["items"], out);
                }
                items_of(&body["else_branch"]["items"], out);
            }
        }
    }
    items_of(&root["items"], &mut item_kinds);
    item_kinds.sort();
    item_kinds.dedup();
    assert_eq!(
        item_kinds,
        [
            "begin_keywords", "blank_line", "celldefine", "conditional", "default_nettype", "define", "end_keywords",
            "endcelldefine", "include", "line", "malformed_directive", "non_directive_line", "nounconnected_drive", "pragma",
            "resetall", "timescale", "unconnected_drive", "undef", "undefineall",
        ],
        "the fixture no longer holds one line of every kind"
    );

    // The generic walk meets the same kinds and the nested ones (fragment, atom, condition node).
    let mut all_kinds = Vec::new();
    kinds(root, &mut all_kinds);
    for nested in ["text", "paren_group", "comma", "expression", "binary", "not", "identifier", "quoted", "macro", "blank"] {
        assert!(all_kinds.iter().any(|kind| kind == nested), "the generic walk did not meet `{nested}`: {all_kinds:?}");
    }
}

#[test]
fn the_typed_entry_points_resolve_the_family_and_its_profiles() {
    // BOOK-SNIPPET-BEGIN typed
    use pgen::embedding_api::{parse_grammar_profile, GrammarFamily, ParseStatus};
    use std::str::FromStr;

    let family = GrammarFamily::from_str("systemverilog_preprocessor").expect("the build holds this parser");
    assert_eq!(family.default_profile().as_str(), "sv_2017");
    let profile = family.profile("sv_2023").expect("a profile or an alias the grammar declares");
    let outcome = parse_grammar_profile(family, profile, "`define FOO 1\n");
    assert_eq!(outcome.status, ParseStatus::Success);

    // A spelling the grammar does not declare is a diagnostic. "default" is one.
    let refused = family.profile("default").expect_err("no such profile");
    assert_eq!(refused.code, "E_UNSUPPORTED_PROFILE");
    // BOOK-SNIPPET-END typed
}

#[test]
fn the_contract_metadata_names_the_backend_and_the_linked_parser() {
    // BOOK-SNIPPET-BEGIN availability
    let published = pgen::embedding_api::parser_embedding_api_contract();
    // The build holds this family's parser.
    assert_eq!(published.generated_backends.get("systemverilog_preprocessor"), Some(&true));
    // The linked parser's identity (embedding API 2.4.0): the contract's Contract Identity block.
    let identity = &published.family_contracts["systemverilog_preprocessor"];
    println!(
        "contract {} release {} schema {}",
        identity.integration_contract_version, identity.parser_release_version, identity.ast_dump_schema_version
    );
    // BOOK-SNIPPET-END availability
    assert_eq!(identity.generated_backend_required_artifact, "generated/systemverilog_preprocessor_parser.rs");
}

#[test]
fn the_refusal_reading_names_the_clause() {
    // BOOK-SNIPPET-BEGIN refusal-clause
    use pgen::embedding_api::read_grammar_refusal_named;

    let refusal = read_grammar_refusal_named("systemverilog_preprocessor", "sv_2017", "`timescale frump\n")
        .expect("the grammar and the profile are known")
        .expect("the grammar names a clause for this input");
    assert_eq!(refusal.code, "timescale_malformed");
    assert_eq!(refusal.rule, "refused_timescale");
    assert!(refusal.clause.contains("§22.7"));
    // `start..end` are byte offsets of the input.
    assert_eq!((refusal.start, refusal.end), (0, 16));
    // BOOK-SNIPPET-END refusal-clause
}
