//! The Rust the `systemverilog` parser book shows, compiled and run (`SV-CORPUS-GRAD.13c.2v.38`).
//!
//! `pgen` is this crate under the name a consumer links it by: the paths inside the marked regions are a
//! consumer's own. The regions are the text of three blocks of the book (its quickstart call, its minimal-module
//! example and the schema-pin pattern of its walker page): `python3 scripts/svpp_contract_reference.py splice` copies them into
//! the pages, and the doctrine `SVPP-CONTRACT-REFERENCE` refuses a commit in which page and region differ, or in
//! which the schema they pin is not the contract's. The book's other Rust is not compiled yet (the leaf above).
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
