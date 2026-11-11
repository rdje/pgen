//! The `systemverilog_preprocessor` grammar's COMPONENT (`SV-CORPUS-GRAD.13c.2v.39`): the downstream
//! contract identity the embedding API publishes for the parser registered under this name. This module
//! names its own family and nothing else; the engine reaches it only through `HOOKS`.
//!
//! Everything that READS this grammar's tree (the expander, the preprocessing service) lives beside the
//! language whose compilation units it serves, and is not this module's.

use super::{FamilyContract, FamilyHooks};

/// The Contract Identity block of
/// `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`. A release moves the
/// document and these three together; the test below and `SVPP-CONTRACT-REFERENCE` refuse a commit where
/// they differ.
pub const INTEGRATION_CONTRACT_VERSION: &str = "1.0.17";
pub const PARSER_RELEASE_VERSION: &str = "1.0.17";
pub const AST_DUMP_SCHEMA_VERSION: u32 = 9;

/// What the embedding API publishes for this family (`parser_embedding_api_contract().family_contracts`).
pub fn contract() -> Option<FamilyContract> {
    Some(FamilyContract {
        integration_contract_version: INTEGRATION_CONTRACT_VERSION.to_string(),
        parser_release_version: PARSER_RELEASE_VERSION.to_string(),
        ast_dump_schema_version: AST_DUMP_SCHEMA_VERSION,
        generated_backend_required_feature: "generated_parsers".to_string(),
        generated_backend_required_artifact: "generated/systemverilog_preprocessor_parser.rs".to_string(),
        generated_backend_env_override: "PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_PATH".to_string(),
        frontend_json_artifact: "generated/systemverilog_preprocessor.json".to_string(),
        frontend_json_role: "PGEN-generated frontend normalization and provenance artifact; not a stable downstream runtime input or AST contract".to_string(),
    })
}

/// This family's hooks: its contract identity. It declares no pre-check, no pre-parse and no stage.
pub const HOOKS: FamilyHooks = FamilyHooks { contract, ..FamilyHooks::NONE };

#[cfg(test)]
mod tests {
    use super::{AST_DUMP_SCHEMA_VERSION, INTEGRATION_CONTRACT_VERSION, PARSER_RELEASE_VERSION};

    /// The constants this family publishes are its contract document's Contract Identity block.
    #[test]
    fn the_published_identity_is_the_contract_documents() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md");
        let document = std::fs::read_to_string(&path).expect("the contract document is tracked");
        let (contract, release, schema) = crate::families::contract_identity_of(&document);
        assert_eq!(
            (INTEGRATION_CONTRACT_VERSION, PARSER_RELEASE_VERSION, AST_DUMP_SCHEMA_VERSION),
            (contract.as_str(), release.as_str(), schema),
            "the constants and the document's Contract Identity block move together"
        );
    }

    /// The embedding API publishes them for a build that holds this family's parser.
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_preprocessor_parser))]
    #[test]
    fn the_embedding_api_publishes_the_identity() {
        let published = crate::embedding_api::parser_embedding_api_contract();
        assert_eq!(published.generated_backends.get("systemverilog_preprocessor"), Some(&true));
        let identity = published
            .family_contracts
            .get("systemverilog_preprocessor")
            .expect("this family publishes a contract identity");
        assert_eq!(identity.integration_contract_version, INTEGRATION_CONTRACT_VERSION);
        assert_eq!(identity.parser_release_version, PARSER_RELEASE_VERSION);
        assert_eq!(identity.ast_dump_schema_version, AST_DUMP_SCHEMA_VERSION);
        assert_eq!(identity.generated_backend_env_override, "PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_PATH");
    }
}
