//! The JSON family's module (`JSON-RFC8259.3`): what the family publishes, and the tests that hold its parser to the two
//! standards its profiles are named after. Its grammar decides every verdict; no hook here reads a text.

use super::{FamilyContract, FamilyHooks};

/// The integration contract's version, its document `docs/contracts/PGEN_JSON_PARSER_INTEGRATION_CONTRACT.md`.
pub const INTEGRATION_CONTRACT_VERSION: &str = "1.0.1";
/// The parser's release.
pub const PARSER_RELEASE_VERSION: &str = "1.0.1";
/// The schema of the tree a dump carries.
pub const AST_DUMP_SCHEMA_VERSION: u32 = 1;

fn contract() -> Option<FamilyContract> {
    Some(FamilyContract {
        integration_contract_version: INTEGRATION_CONTRACT_VERSION.to_string(),
        parser_release_version: PARSER_RELEASE_VERSION.to_string(),
        ast_dump_schema_version: AST_DUMP_SCHEMA_VERSION,
        generated_backend_required_feature: "generated_parsers".to_string(),
        generated_backend_required_artifact: "generated/json_parser.rs".to_string(),
        generated_backend_env_override: "PGEN_JSON_PARSER_PATH".to_string(),
        frontend_json_artifact: "generated/json.json".to_string(),
        frontend_json_role: "PGEN-generated frontend normalization and provenance artifact; not a stable downstream runtime input or AST contract".to_string(),
    })
}

pub const HOOKS: FamilyHooks = FamilyHooks { contract, ..FamilyHooks::NONE };

pub mod embed {
    use crate::embedding_api::{self as api, AstDumpOptions, GrammarAstDumpOutcome, GrammarParseOutcome, ParseLimits};
    const FAMILY: &str = "json";
    const RFC_8259: &str = "rfc_8259";
    const RFC_4627: &str = "rfc_4627";
    /// A JSON text of RFC 8259 and ECMA-404: any value.
    pub fn parse_json_rfc_8259(input: &str) -> GrammarParseOutcome { api::parse_grammar_profile_named_typed(FAMILY, RFC_8259, input, &ParseLimits::default()) }
    pub fn parse_json_rfc_8259_ast_dump(input: &str, options: &AstDumpOptions) -> GrammarAstDumpOutcome { api::parse_grammar_profile_ast_dump_named_typed(FAMILY, RFC_8259, input, &ParseLimits::default(), options) }
    /// A JSON text of RFC 4627: an object or an array.
    pub fn parse_json_rfc_4627(input: &str) -> GrammarParseOutcome { api::parse_grammar_profile_named_typed(FAMILY, RFC_4627, input, &ParseLimits::default()) }
    pub fn parse_json_rfc_4627_ast_dump(input: &str, options: &AstDumpOptions) -> GrammarAstDumpOutcome { api::parse_grammar_profile_ast_dump_named_typed(FAMILY, RFC_4627, input, &ParseLimits::default(), options) }
}

#[cfg(all(test, feature = "generated_parsers", has_generated_json_parser))]
mod tests {
    use crate::parser_registry::{parse_sample_with_profile, source_encodings_of};
    use crate::source_text::decode_source_bytes_as;

    /// The verdict on a FILE: its bytes read as the grammar declares, then parsed. A refused encoding is a refusal.
    fn accepts(bytes: Vec<u8>, profile: &str) -> bool {
        let allowed = source_encodings_of("json").expect("the json family is registered");
        decode_source_bytes_as(bytes, allowed)
            .is_ok_and(|decoded| parse_sample_with_profile("json", &decoded.text, Some(profile)) == Some(true))
    }

    /// Every row of the bank: a text, and what each standard says of it, written from the standard's own sentences.
    #[test]
    fn every_row_of_the_standards_bank_gets_its_verdict() {
        let bank = include_str!("../../test_data/json_conformance/standard_rows.tsv");
        let mut read = 0;
        let mut wrong = Vec::new();
        for line in bank.lines().filter(|line| !line.starts_with('#')) {
            let columns: Vec<&str> = line.split('\t').collect();
            let [section, rfc_8259, rfc_4627, text] = columns[..] else { panic!("four columns: {line}") };
            let text: String = serde_json::from_str(text).expect("the text column is a JSON string");
            for (profile, expected) in [("rfc_8259", rfc_8259), ("rfc_4627", rfc_4627)] {
                let expected = match expected { "accept" => true, "refuse" => false, other => panic!("no verdict: {other}") };
                read += 1;
                if accepts(text.clone().into_bytes(), profile) != expected {
                    wrong.push(format!("{section} {profile} {text:?}"));
                }
            }
        }
        println!("JSON-STANDARD-ROWS: verdicts={read} wrong={}", wrong.len());
        assert!(wrong.is_empty() && read == 528, "{read} verdicts, wrong: {wrong:#?}");
    }

    /// JSONTestSuite: the prefix of a file's name is its verdict under RFC 8259. `i_` files are the implementation's choice;
    /// the choice is fixed here, so a change of it is seen.
    #[test]
    fn the_external_suite_is_read_as_its_names_say() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../json_corpus_bundle/third_party/upstream/JSONTestSuite/test_parsing");
        let (mut read, mut chosen, mut wrong) = (0, 0, Vec::new());
        for entry in std::fs::read_dir(root).expect("the vendored suite") {
            let path = entry.expect("a directory entry").path();
            let name = path.file_name().and_then(|name| name.to_str()).expect("a file name").to_string();
            let accepted = accepts(std::fs::read(&path).expect("a suite file"), "rfc_8259");
            read += 1;
            match name.as_bytes()[0] {
                b'y' if !accepted => wrong.push(name),
                b'n' if accepted => wrong.push(name),
                b'i' if accepted => chosen += 1,
                _ => {}
            }
        }
        println!("JSON-TEST-SUITE: files={read} wrong={} implementation_defined_accepted={chosen}", wrong.len());
        assert!(wrong.is_empty() && read == 318, "{read} files, wrong: {wrong:#?}");
        assert_eq!(chosen, 21, "the i_ files that are accepted");
    }
}
