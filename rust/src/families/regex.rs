//! The regex family's hooks (`ENGINE-UNIVERSAL-SERVICES.112` slice 2). This module may name its
//! own family and nothing else; the engine reaches it only through `HOOKS`.
//!
//! Two facts of this family the registry's template used to carry as a hand-copied helper set:
//! (1) a regex parse names the stack it may need and runs on the caller's thread where that much is
//! left, on a thread of [`STACK_BYTES`] otherwise (`stack_need`) — the regex grammar's recursion
//! depth on nested groups exceeds a default thread stack; (2) an ACCEPTED parse
//! is then held to the PCRE2 compile contract (`regex_compile_validation`,
//! `REGEX-PCRE2-FIDELITY`): a contract failure is an oracle disagreement reported with the
//! family's own message and no invented byte offset (`CORPUS-GRAD-ALL.2.0`). Since release
//! 1.1.116 the contract reads the pattern as the profile's grammar read it: the hook receives
//! the resolved profile, and this module, which may name it, hands the validator its reading.
//!
//! Slice 3 moved the rest of the family's facts here from the embedding API: the nesting ceiling
//! (`PGEN-RGX-0085`), the stack a parse needs on its caller's thread, the
//! downstream contract identity (`CONTRACT`) and the convenience entry points (`embed`).

use super::{FamilyContract, FamilyHooks, StackNeed};
use crate::regex_compile_validation::{RegexProfileReading, validate_regex_compile_contract_as};

/// The dedicated worker stack a deep regex parse runs on (the value the registry and the embedding
/// API have always used).
pub const STACK_BYTES: usize = 64 * 1024 * 1024;
/// `PGEN-RGX-0085`: the parenthesis nesting depth PCRE2 and Rust-`regex` both refuse beyond; an
/// input past it is refused BEFORE a parser is built.
pub const MAX_NESTING_DEPTH: usize = 250;
/// The most a parse of a flat pattern uses on its thread, its AST dump included, and the most each further opening
/// adds: MEASURED (`ENGINE-UNIVERSAL-SERVICES.152`), published in `rust/docs/EMBEDDING_API_CONTRACT.md` and held by the
/// test `a_parse_stays_within_the_stack_it_names`. A build without optimisation needs far more. Read on 2026-12-16 over 6,881
/// texts and 422 nested forms: 28 KB and 9 KB in release, 170 KB and 84 KB in debug; each constant leaves half as much again.
pub const CALLER_STACK_BASE_BYTES: usize = if cfg!(debug_assertions) { 256 * 1024 } else { 64 * 1024 };
pub const CALLER_STACK_BYTES_PER_OPENING: usize = if cfg!(debug_assertions) { 128 * 1024 } else { 16 * 1024 };

/// This family's downstream contract identity (`docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md`
/// carries the same pair; the ledger drift test holds them equal).
pub const INTEGRATION_CONTRACT_VERSION: &str = "1.1.123";
pub const PARSER_RELEASE_VERSION: &str = "1.1.120";
pub const AST_DUMP_SCHEMA_VERSION: u32 = 1;

pub fn contract() -> Option<FamilyContract> {
    Some(FamilyContract {
        integration_contract_version: INTEGRATION_CONTRACT_VERSION.to_string(),
        parser_release_version: PARSER_RELEASE_VERSION.to_string(),
        ast_dump_schema_version: AST_DUMP_SCHEMA_VERSION,
        generated_backend_required_feature: "generated_parsers".to_string(),
        generated_backend_required_artifact: "generated/regex_parser.rs".to_string(),
        generated_backend_env_override: "PGEN_REGEX_PARSER_PATH".to_string(),
        frontend_json_artifact: "generated/regex.json".to_string(),
        frontend_json_role: "PGEN-generated frontend normalization and provenance artifact; not a stable downstream runtime input or AST contract".to_string(),
    })
}

/// The byte offset at which `input` first nests deeper than [`MAX_NESTING_DEPTH`], if it does
/// (escapes and character classes open nothing, as the regex lexer reads them).
pub fn nesting_violation_offset(input: &str) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut depth: usize = 0;
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i += 2;
                continue;
            }
            b'[' => {
                i += 1;
                if i < bytes.len() && bytes[i] == b'^' {
                    i += 1;
                }
                if i < bytes.len() && bytes[i] == b']' {
                    i += 1; // leading `]` is a literal class member (PCRE2)
                }
                while i < bytes.len() && bytes[i] != b']' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'(' => {
                depth += 1;
                if depth > MAX_NESTING_DEPTH {
                    return Some(i);
                }
            }
            b')' => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn pre_check(sample: &str) -> Result<(), String> {
    match nesting_violation_offset(sample) {
        Some(offset) => Err(format!(
            "regex parenthesis nesting exceeds the maximum supported depth of {} at position {} (PGEN-RGX-0085 ceiling; PCRE2 / Rust-`regex` parity)",
            MAX_NESTING_DEPTH, offset
        )),
        None => Ok(()),
    }
}

/// The most `sample` can need. Every construct that nests opens with a `(`, and inside an extended class `(?[…])` with a
/// `[` too, so the count of those characters, wherever they stand and whatever they mean there, is never below the real
/// nesting. (Until release 1.1.119 a scan of the text followed the closings as well: it took a `)` in a quote, a class or
/// a comment for the end of a group, read `(\Q)\E` repeated as one level, and the parse overflowed the caller's stack;
/// ledger REGEX-0169.) The need is never more than the thread it would get instead: groups side by side count too, and a
/// caller with that much left is no worse off than that thread.
fn stack_need(sample: &str) -> StackNeed {
    let classes_nest = sample.contains("(?[");
    let openings = sample.bytes().filter(|byte| *byte == b'(' || (classes_nest && *byte == b'[')).count();
    let need = CALLER_STACK_BASE_BYTES.saturating_add(openings.saturating_mul(CALLER_STACK_BYTES_PER_OPENING));
    StackNeed { on_the_caller: Some(need.min(STACK_BYTES)), reservation: STACK_BYTES }
}

/// The compile contract's reading under the profile a parse ran under. `relaxed` reads a class
/// nested in an extended class as its grammar does (a blank is a member). The default profile,
/// and a call that resolves no profile, read as PCRE2 does.
fn compile_contract_reading(profile: Option<&str>) -> RegexProfileReading {
    match profile {
        Some("relaxed") => RegexProfileReading::RELAXED,
        _ => RegexProfileReading::PCRE2,
    }
}

fn post_parse(sample: &str, profile: Option<&str>) -> Result<(), String> {
    validate_regex_compile_contract_as(sample, compile_contract_reading(profile))
        .map_err(|err| err.message)
}

/// This family's hooks: the stack a parse needs, the PCRE2 compile contract after an
/// accepted one.
pub const HOOKS: FamilyHooks = FamilyHooks {
    pre_check,
    stack_need,
    post_parse,
    contract,
    ..FamilyHooks::NONE
};

/// The convenience entry points this family has always published through the embedding API
/// (`parse_regex_default*`), moved beside the family that owns them (slice 3). Each is one line
/// over the generic, registry-derived API.
pub mod embed {
    use crate::embedding_api::{self as api, AstDumpOptions, GrammarAstDumpOutcome, GrammarParseOutcome, ParseDiagnostic, ParseLimits};
    const FAMILY: &str = "regex";
    const PROFILE: &str = "regex_default";
    pub fn parse_regex_default(input: &str) -> GrammarParseOutcome { api::parse_grammar_profile_named_typed(FAMILY, PROFILE, input, &ParseLimits::default()) }
    pub fn parse_regex_default_with_limits(input: &str, limits: &ParseLimits) -> GrammarParseOutcome { api::parse_grammar_profile_named_typed(FAMILY, PROFILE, input, limits) }
    pub fn parse_regex_default_result(input: &str) -> Result<(), ParseDiagnostic> { api::parse_grammar_profile_named_with_limits_result(FAMILY, PROFILE, input, &ParseLimits::default()) }
    pub fn parse_regex_default_with_limits_result(input: &str, limits: &ParseLimits) -> Result<(), ParseDiagnostic> { api::parse_grammar_profile_named_with_limits_result(FAMILY, PROFILE, input, limits) }
    pub fn parse_regex_default_ast_dump(input: &str, options: &AstDumpOptions) -> GrammarAstDumpOutcome { api::parse_grammar_profile_ast_dump_named_typed(FAMILY, PROFILE, input, &ParseLimits::default(), options) }
    pub fn parse_regex_default_ast_dump_with_limits(input: &str, limits: &ParseLimits, options: &AstDumpOptions) -> GrammarAstDumpOutcome { api::parse_grammar_profile_ast_dump_named_typed(FAMILY, PROFILE, input, limits, options) }
}

/// `REGEX-PCRE2-FIDELITY` `ROUTED-IN-7`, part 4 (ledger REGEX-0169): no pattern ends the host process, on any stack.
#[cfg(all(test, feature = "generated_parsers", has_generated_regex_parser))]
mod caller_stack {
    use super::{embed::parse_regex_default_ast_dump, stack_need};
    use crate::embedding_api::{AstDumpOptions, ParseStatus};

    fn nested(prefix: &str, opening: &str, levels: usize) -> String {
        format!("{prefix}{}a{}", opening.repeat(levels), ")".repeat(levels))
    }

    /// The verdict of the published dump call on a host's thread of `kilobytes`. An overflow ends this test process.
    fn accepted_on(kilobytes: usize, pattern: String) -> bool {
        let host = std::thread::Builder::new().stack_size(kilobytes * 1024);
        let call = move || parse_regex_default_ast_dump(&pattern, &AstDumpOptions::default()).status == ParseStatus::Success;
        host.spawn(call).expect("a host thread").join().expect("the call returns")
    }

    /// Texts whose closings a scan of the text miscounts: a `)` in a class, a quote, a comment.
    const MISCOUNTED: [(&str, &str); 8] = [
        ("", "([)]"),
        ("", r"(\Q)\E"),
        ("(?x)", "(#)\n"),
        ("", r"(?<=\Q)\E"),
        ("", r"(?=\Q)\E"),
        ("", r"(?>\Q)\Ea(?i)b"),
        ("", r"(?(?=a)\Q)\E|"),
        ("", r"((?#\)"),
    ];

    /// RED on release 1.1.119 at 100 levels on 2 MiB (SIGABRT, read 2026-12-16 with a program linked to it).
    #[test]
    fn no_nesting_ends_the_host_process() {
        for kilobytes in [512, 2048, 8192] {
            for (prefix, opening) in MISCOUNTED {
                for levels in [30, 100, 250, 300, 1500, 5000] {
                    accepted_on(kilobytes, nested(prefix, opening, levels));
                }
                assert!(accepted_on(kilobytes, nested(prefix, opening, 100)), "{opening} 100 times is a valid pattern");
            }
            assert!(accepted_on(kilobytes, nested("", "(", 250)), "250 plain groups are within the limit, their dump included");
            assert!(!accepted_on(kilobytes, nested("", "(", 251)), "251 are not");
        }
    }

    /// Ten thousand groups side by side name no more than the thread that they would get instead.
    #[test]
    fn a_need_is_never_more_than_a_thread_of_its_own() {
        let need = |pattern: &str| stack_need(pattern).on_the_caller.expect("a regex parse names its need");
        assert_eq!(need(&"()".repeat(10_001)), super::STACK_BYTES);
        assert_eq!(need("a"), super::CALLER_STACK_BASE_BYTES);
        assert_eq!(need("(a)[b]"), super::CALLER_STACK_BASE_BYTES + super::CALLER_STACK_BYTES_PER_OPENING);
        assert_eq!(need("(?[[a]&[b]])"), super::CALLER_STACK_BASE_BYTES + 4 * super::CALLER_STACK_BYTES_PER_OPENING);
    }

    /// The forms that used the most in the measurement; the last is the widest of the 422.
    const WIDEST: [&str; 10] = ["(", "(?:", "(?i:", "(?>", "(?=", "(?<=", "(?|", "(?<!", "(?(?=a)", "(*plb:"];

    /// The stack named by `stack_need` is enough: each form runs on a host thread that has little more than that, so it
    /// runs there, and the recursion guard, which measures that thread, does not refuse it. A long pattern without a group
    /// needs no more than a short one.
    #[test]
    fn a_parse_stays_within_the_stack_it_names() {
        let long = ["[a-z]", "a|", r"\Qab\E", "a{2,3}?", "[[:alpha:]]"].map(|item| item.repeat(3000));
        let nested = WIDEST.iter().flat_map(|opening| [1, 2, 3, 4, 8, 16, 32].map(|levels| nested("", opening, levels)));
        for pattern in nested.chain(long) {
            let need = stack_need(&pattern).on_the_caller.expect("a regex parse names its need");
            let start: String = pattern.chars().take(24).collect();
            let host = std::thread::Builder::new().stack_size(need + 64 * 1024);
            let call = move || {
                let left = crate::dedicated_parse_stack::calling_thread_stack_left().expect("the system knows this thread's stack");
                assert!(left > need + 32 * 1024, "the call finds its need left, so it runs on this thread ({left} of {need})");
                parse_regex_default_ast_dump(&pattern, &AstDumpOptions::default()).status == ParseStatus::Success
            };
            let accepted = host.spawn(call).expect("a host thread").join().expect("the call returns");
            assert!(accepted, "{start:?}… does not fit in {need} bytes");
        }
    }
}

/// The Rust that the regex contract and the regex book show for the embedding API, compiled and run
/// (`REGEX-PCRE2-FIDELITY` `ROUTED-IN-7`, ledger `REGEX-0168`). `pgen` is this crate under the name a consumer links it by.
///
/// Until 2026-12-16 both documents showed code typed by hand, and the CI gate looked for its names: the fields that
/// embedding API `2.0.0` had moved stood there, held by that gate, and the contract's one example did not compile.
#[cfg(all(test, feature = "generated_parsers", has_generated_regex_parser))]
mod published_calls {
    use crate as pgen;

    // BOOK-SNIPPET-BEGIN identity-and-parse
    use pgen::embedding_api::parser_embedding_api_contract;
    use pgen::families::regex::embed::parse_regex_default_result;

    /// Once, at startup or in a build check: is the regex parser in this binary, and which release is it?
    fn regex_parser_identity() -> Result<(String, String), String> {
        let contract = parser_embedding_api_contract();
        // a family that is not compiled in has no entry in either map
        if contract.generated_backends.get("regex") != Some(&true) {
            return Err("PGEN was built without the generated regex parser".to_string());
        }
        let regex = contract.family_contracts.get("regex").ok_or("the regex family publishes no contract")?;
        Ok((regex.parser_release_version.clone(), regex.integration_contract_version.clone()))
    }

    /// A refusal carries a stable `code` and, where the parser knows it, the place in the pattern.
    fn accepts(pattern: &str) -> bool {
        match parse_regex_default_result(pattern) {
            Ok(()) => true,
            Err(diagnostic) => {
                eprintln!("{} at {:?}: {}", diagnostic.code, diagnostic.location, diagnostic.message);
                false
            }
        }
    }
    // BOOK-SNIPPET-END identity-and-parse

    fn document(path: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
    }

    #[test]
    fn the_published_example_runs() {
        let (release, contract) = regex_parser_identity().expect("the regex parser is compiled in");
        assert_eq!((release.as_str(), contract.as_str()), (super::PARSER_RELEASE_VERSION, super::INTEGRATION_CONTRACT_VERSION));
        assert!(accepts(r"https?://[^\s]+"));
        assert!(!accepts("(a"));
    }

    #[test]
    fn the_contract_and_the_book_show_the_example_that_runs() {
        let source = include_str!("regex.rs");
        let (_, rest) = source.split_once("    // BOOK-SNIPPET-BEGIN identity-and-parse\n").expect("the region begins");
        let (region, _) = rest.split_once("    // BOOK-SNIPPET-END identity-and-parse\n").expect("the region ends");
        let shown: String = region.lines().map(|line| format!("{}\n", line.strip_prefix("    ").unwrap_or(line))).collect();
        for path in ["docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md", "docs/regex_parser_book/src/public-api.md"] {
            assert!(document(path).contains(&format!("```rust\n{shown}```\n")), "{path} does not show the example this file runs");
        }
    }

    /// No document a consumer reads names a field that embedding API `2.0.0` removed. The API's own contract holds the
    /// table from the old names to the new ones and is not asked.
    #[test]
    fn no_published_document_names_a_removed_field() {
        let removed = ["supports_regex_generated_backend", "regex_parser_release_version", "regex_integration_contract_version", "regex_ast_dump_schema_version"];
        for path in [
            "PGEN_USER_GUIDE.md",
            "docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md",
            "docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md",
            "docs/contracts/PGEN_VHDL_PARSER_INTEGRATION_CONTRACT.md",
            "docs/regex_parser_book/src/build-recipe.md",
            "docs/regex_parser_book/src/changelog-index.md",
            "docs/regex_parser_book/src/glossary.md",
            "docs/regex_parser_book/src/public-api.md",
            "docs/regex_parser_book/src/schema-versioning.md",
        ] {
            let text = document(path);
            for name in removed {
                assert!(!text.contains(name), "{path} names `{name}`, which embedding API 2.0.0 removed");
            }
        }
    }
}
